# Native account library

## Rules for changes

Read this section before changing this area: it lists the checks to run and what
must be preserved. It moved here word for word from AGENTS.md, whose index links it.

- For account/password changes, also run the server auth tests,
  `cargo xtask auth-oracle --check` and `cargo xtask auth-interop`. Use the same
  Python/JDK 11 selection as the login oracle. Account clock/entropy adapters
  must remain explicit; do not infer SQL or world-entry parity from these tests.
- For account registration changes (`auth/registry.rs`,
  `crates/protocol/src/registry.rs`, the handshake's opcodes 147, 186 and 36),
  also run `cargo test -p rs09-protocol --lib registry`,
  `cargo test -p rs09-server --test all suite::registry::`,
  `cargo xtask registry-oracle --check` (JDK 11, as the login oracle) and
  `cargo test -p rs09-server --test admission`, and the client's
  `cargo test -p rs09-client --test account_creation` when the wire bytes
  change. Keep AccountRegister's check order (revision, password length,
  password equal to the name, name pattern, then storage) and its reply ids.

## Overview

`rs09-server::auth` implements the pinned account records, in-memory and SQL
storage, development/production authentication rules and BCrypt password format in Rust.
Configured network endpoints use it after packet validation, through separate
bounded workers. Successful account checks stop at the unavailable world-entry
boundary; character ownership, saves and map/entity streaming remain pending.

The transport (runtime.rs) adds one limit the original does not have:
after 10 wrong-password logins from one address in 5 minutes
(`max_failed_logins_per_ip`, `failed_login_window`), that address's logins
are answered `LoginLimitExceeded` (9, the reply the original's address
limit sends) before any password check, until the window ends. Loopback
addresses are not counted. The check runs again after a login waits for
an authentication worker. At most 4,096 addresses are counted at once;
when all of them are inside their window, a new address is not counted
until one ends. `TooManyIncorrectLogins` is not used: the original never
sends it.

## Preserved behavior

`UserAccountInfo` preserves all eighteen ordered fields, initial-reference values,
change indices, Java UTF-16 string/long/Boolean hash codes, default detection and
equality. Equality/hash exclude join date, while change tracking includes it.
Mutable Timestamp handles retain the original reference alias: mutating the
current timestamp also mutates the initial snapshot when they share that object.
Replacing it with another value follows Timestamp equality, including nanos.

In-memory storage keeps exact string keys and shared account identities. A missing
lookup creates a default record under the requested key, sets its UID from that
key's Java string hash, and leaves its username empty. Store recomputes UID from
the record's username; update retains UID. Renaming and updating can leave older
keys referencing the same record. Removing uses the record's current username.
Hash collisions such as Aa/BB preserve separate map records with equal UIDs.
The original empty online-friend/IP query results are retained for this provider.

Map and record locks are separate and short. Password work does not hold either
lock. Hash/equality/default checks avoid per-call record/string copies. Snapshot
handle enumeration releases the map lock before inspecting records; callers need
a stable world phase for a consistent deep snapshot. Tests compare serial and
parallel results for 128 distinct accounts and shared missing-record creation.
This does not prove parallel simulation or world-admission ordering.

Development mode preserves password-ignoring login, optional administrator rights,
case normalization on creation, and its final lookup using the original input
case. Production mode preserves lookup/password/ban/online ordering and response
codes, including invalid stored hashes producing CouldNotLogin. Creation and
password-update mutation side effects remain visible when storage fails.

The pinned default.conf selects development auth and in-memory storage, with
default administrator rights enabled. These also match the initial constants.
The TOML parser's fallback values differ (production/persistence enabled and
default administrator disabled); the separate native configuration library
preserves them and supplies configured endpoints.
Native policy selection is available through `Mode` or `factory::Registry`.
The game's Base37 login names are ASCII. Full default-locale and JDK-version
Unicode lowercasing outside that name path is not yet claimed.

## Account registration

The handshake accepts AccountRegister's three requests, each on its own
connection as the client sends them, and answers each with one
RegistryResponse byte (`rs09_protocol::registry`, `auth::registry`, wired in
`runtime.rs`):

- 147 (date of birth, country): always Success (2), as the original.
- 186 (name check): the name with spaces as underscores, lower case and `|`
  removed must match `[a-z0-9_]{1,12}` (else 22), and `canCreateAccountWith`
  must find it free (else 20).
- 36 (create): the RSA block is read in the original's order: header 10 and
  revision 530 (else 9), password of 5 to 20 characters (else 30), not equal
  to the name (else 33), the name pattern (else 22), then the date of birth
  and country (read, not stored, as the original). A taken name answers 9;
  otherwise `createAccountWith` runs and the reply is Success whatever it
  returned, as the original (the server logs `[accounts] new account NOT
  stored` when storage failed). Production mode stores a BCrypt hash; the
  development mode stores the account but its login ignores passwords.

`cargo xtask registry-oracle` (oracle/registry) runs the complete pinned
AccountRegister and RegistryResponse with the original UserAccountInfo,
ByteBufferUtils, Constants and Login.decryptRSABuffer, over 96 cases
(fixtures/registry): every reply code of the three opcodes, names and
passwords at each boundary, headers, revisions, the check order (a short
password before a bad name, the password compared with the normalized
name), blocks cut at each field, and empty or cut RSA frames. Adapters
record the queued replies and the authenticator's calls over a set of taken
names. `suite::registry::` replays each case through the handshake decoder
and `auth::registry::handle` and compares the reply, the names looked up and
the accounts stored. Where the original's read throws (a buffer that ends
early, an empty RSA integer) it sends nothing, and so does this server.

Differences, all on malformed input or missing services: the handshake
frames each request, so one that ends early (a name with no terminator, a
create whose outer size promises more bytes than arrived: the corpus's
`create_size_only`, where the original answers 9 from the bytes it has)
waits for the rest instead of being read from what arrived; a name check
longer than 64 bytes before its terminator closes the connection; a storage
error during a check answers 20 or 9 rather than throwing; and a server
without an authenticator answers 3. The original answers a successful
create on the next world tick (a submitted pulse); this one answers when the
storage call returns. Registrations are serialized (the availability check
and the store run under one lock), so two creates of one name at once store
one account; the original's check-then-insert does not guarantee that.
`rs09-headless --create-account` sends the name check and the create as the
title screen does (`rs09_net::registry`). Hosted servers turn on production
accounts with `deploy/setup-accounts.sh` ([deploy/README.md](../deploy/README.md)).
Checked end to end on 2026-12-23 against `rs09-server --world` with MariaDB
10.11: create over TCP and WebSocket, a second create of the name refused,
wrong passwords refused, the right one entering the world on Tutorial
Island, and the account kept across a restart. The visual client's create
screens are covered by `crates/client/tests/account_creation.rs` against a
scripted peer.

## Password compatibility

The implementation uses RustCrypto Blowfish primitives with the original BCrypt
framing and parsing rules. It retains `$2a$` verification, UTF-8 encoding, embedded
NUL handling and the effective 72-byte key boundary. The original code's signed
`1 << 31` overflow makes cost 31 skip the repeated expansion loop; the native
compatibility path deliberately matches it. Default hashing remains cost 12.
Malformed input returns typed errors rather than reproducing array exceptions.

`Passwords::default` obtains a fresh sixteen-byte salt from the OS. Explicit salt
sources support deterministic experiments/tests. Hashing is synchronous CPU work;
configured endpoints use bounded worker admission outside the socket threads.
No JVM is part of the account runtime.

## Reproduce checks

```powershell
cargo test -p rs09-server --test all suite::auth::
cargo xtask auth-oracle --check --java-home PATH_TO_JDK_11
cargo xtask auth-interop --java-home PATH_TO_JDK_11
```

Oracle commands require Python 3.10+ and JDK 11. They accept the login oracle's
`--python PATH`, `RS09_PYTHON` and `RS09_ORACLE_JAVA_HOME` options. Kotlin/compiler
and JSON-simple test artifacts are downloaded with pinned size/hash checks.
Runtime account/password APIs use neither Python nor Java.

The 368 cases execute complete original Auth.configure, UserAccountInfo,
in-memory provider, development/production auth and EncryptionManager/BCrypt classes. Explicit
adapters control wall-clock time, hash entropy/cost, player password access and
storage exceptions. SQL configuration fields are observed through an adapter;
SQL execution deliberately throws in this account harness. Tests compare
every observed step: returned values/errors, metadata, hashes, initial/current
arrays, changed fields, provider call order, stored entries and handle aliases.
They also execute a verbatim LoginReadEvent prefix through its authentication
branch, using explicit decoder/world-boundary adapters. Communication and world
entry are outside that prefix.

The `*_with_clock` APIs sample an explicit clock at original operation boundaries.
Creation assigns join date after hashing; production login samples ban expiry
after password verification. Storage samples timestamp defaults when a record is
actually created/read, after SQL query completion. Fixed-time APIs delegate to a
constant clock for deterministic scenarios. Forty elapsed-work traces and 82
admission traces validate expiry, errors, ordering and mutation effects.

`auth-interop` additionally exercises real OS salts at default cost 12: four
native hashes are checked by the original Java implementation and four original
Java hashes are checked by Rust. The credentials are synthetic test data. New
reports go to `runs/auth-interop`; the recorded snapshot is
`parity/auth-interop.json`. Timings are not a game-server capacity measurement.

## Provider factory

`factory::Registry::configure` implements Auth.configure's selection and assignment
order from explicit `Settings`. Each call creates fresh memory or SQL storage.
Production mode configures SQL; development mode leaves it unconfigured even
when persistence is requested, preserving the original error behavior. Missing
production SQL settings fail in argument order after replacing the selected
provider but before replacing the authenticator. An earlier authenticator retains
its earlier storage. Its development administrator policy follows the current
setting, including after failed reconfiguration.

Thirty-three original factory traces compare provider/authenticator identities,
raw connection fields, missing nullable settings, subsequent login/create results
and record mutations. Database port is taken from the address string; the separate
DATABASE_PORT value is unused by this original path. The real SQL comparison
also constructs a factory-selected provider and checks its connection and query
over both transport modes. Credentials are synthetic in fixtures; configuration
types deliberately have no Debug implementation that would print passwords.
General Connector/J URL extensions are not established by these checks. Native
server configuration coverage is described in [configuration.md](configuration.md).

## Remaining work

The SQL provider's database behavior is covered separately in
[sql-storage.md](sql-storage.md). Atomic character ownership/admission,
the daily-account policy, profile save/load,
social communication actions and world entry remain pending. Account-field and
communication metadata setup is covered in [player-metadata.md](player-metadata.md). The native network
server does not accept playable logins yet. These components must be completed
against their original implementations before full login parity is claimed.
