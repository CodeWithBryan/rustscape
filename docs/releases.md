# Releases

`.github/workflows/release.yml` builds two components and publishes each as
its own GitHub release:

| Component | Tag | Assets | "Latest" |
| --- | --- | --- | --- |
| Linux server | `server-YYYY.MM.DD-SHA` | `rs09-server-linux-x86_64.tar.gz`, `.sha256`, `fingerprint.txt` | yes |
| Windows client | `client-YYYY.MM.DD-SHA` | `rs09-client-windows-x86_64.zip`, `.sha256`, `fingerprint.txt` | never |

The date is the day of the run (UTC) and SHA the commit built. A second
release of the same commit on the same day gets `.2`, `.3`, and so on.

## Releasing by hand (the normal way)

Actions > **Release builds** > **Run workflow**:

- **component**: `both`, `server` or `client`.
- **force**: publish even if nothing changed.
- **ref**: the branch, tag or commit to build (default `main`).

Without **force**, a component is published only if its inputs changed
since its last release (below); otherwise its job ends with
`skipped: inputs unchanged`. The command line equivalent is:

```
gh workflow run release.yml --repo CodeWithBryan/rustscape -f component=both
```

Publishing a GitHub release by hand also still works: the workflow builds
the server from that release's tag (or the client, for a `client-` tag) and
attaches it with its `fingerprint.txt`, with no fingerprint check. A
hand-made client release is set back to not "latest".

The GitHub token reaches only the steps that call `gh` (deciding, publishing,
removing a failed draft); the checkout keeps no credentials, so the build
does not see it. The release tag reaches the shell only through an
environment variable.

## Automatic releases (off)

The workflow can also run by itself after **Rust and JVM compatibility**
finishes **successfully** on a push to `main`. It builds the commit that CI
run tested and publishes only the components whose inputs changed. A failed
CI run, a pull request run or a run on another branch never releases.

That trigger is present but **off**. Its jobs run only while the repository
variable `AUTO_RELEASE` is `true`:

- **Turn on:** Settings > Secrets and variables > Actions > Variables > New
  repository variable, name `AUTO_RELEASE`, value `true`. Or
  `gh variable set AUTO_RELEASE --body true --repo CodeWithBryan/rustscape`.
- **Turn off:** delete the variable, or set it to anything else.
  `gh variable delete AUTO_RELEASE --repo CodeWithBryan/rustscape`.

While it is off, every CI completion on main still starts a **Release
builds** run, whose two jobs show as skipped.

## What counts as a change

`tools/release_fingerprint.py` writes a binary's inputs to
`fingerprint.txt`, which every release carries. The server archive also
holds `rs09-ge-dashboard` (docs/ge-dashboard.md) and its unit, so the
server's fingerprint covers both binaries (`extra_packages`):

- every git-tracked file of every local package in the binary's dependency
  closure for its platform (`cargo metadata --filter-platform`, normal and
  build edges), without the packages' `tests/`, `benches/`, `examples/`,
  Markdown, and `src/**/*_tests.rs` files declared only under
  `#[cfg(test)]`, plus files outside a package that its code reads with
  `include_str!`/`include_bytes!` (fixtures/public-chat/huffman.bin for both,
  fixtures/npc-spawns/npc_spawns.json for the client);
- `cargo tree -p PACKAGE --target TARGET -e normal,build` with versions and
  features, so a `Cargo.lock` change counts only if it changes that tree;
- the root `Cargo.toml` without its development, test and bench profiles
  and its member list (`[workspace.package]`, `[workspace.lints]`,
  `[workspace.dependencies]`, `[profile.release]` and `[patch]` all count),
  the toolchain (1.97.0), `release.yml`, `.cargo/config.toml`, and the
  packaging files (the server's `deploy/` files; the client's
  `deploy/client/`, `LICENSE` and `THIRD_PARTY_NOTICES.md`).

Files are identified by git blob id, so line endings in a checkout do not
matter. The comparison is with the fingerprint of the component's **last
release**, not the previous commit: several merges add up to one release,
and a failed publish is retried by the next run. A run on a commit older
than the last release's is skipped. Every page of the release list is read.
Once a component has `server-*` (or `client-*`) tags, its newest release must
be found and carry a readable `fingerprint.txt`; if not, the job fails
without publishing (a run with **force** publishes anyway). Without such
tags (the first release, or only the old `vX.Y.Z` releases) it publishes.

So documentation, CI, tests, oracles, xtask and the headless client never
release anything; a server-only change releases only the server, a
client-only change (including `crates/audio` and `vendor/macroquad`) only
the client; the protocol, cache, net and game-core crates release both.
`python tools/test_release.py` checks these cases (the release jobs run it
first).

Known over-counting: a test module written inside a source file
(`#[cfg(test)] mod tests { ... }`) is part of that file, so changing it
releases the component.

## Release notes

The notes list the first-parent commits on `main` since the component's
last release whose changes touched its inputs, as links to their pull
requests. The first release of a component says so.

## The dev host

`deploy/rs09-update` reads every page of the release list and installs the
newest **server** release (`server-*`, or the hand-made `vX.Y.Z` releases
from before) whose server asset and checksum are both fully uploaded. Client releases, drafts and prereleases are passed over.
The updater installed before this change asks GitHub for the "latest"
release; server releases are marked latest and client releases never are,
so that updater installs the first `server-*` release, which brings the new
updater with it.

## The Windows client

The zip holds `rs09-client.exe` (unsigned), `Play.cmd` and `play.ps1`,
`README.txt`, the licence files and `RELEASE`. It does **not** hold the game
cache. `Play.cmd` connects to `130.12.140.15:43594` (or `-Server HOST:PORT`,
`RS09_SERVER`, or the first line of `server.txt`) with audio muted, and
keeps the cache in `cache\` next to itself:

- first run (no cache): `--update-cache --update-whole-cache`, so the whole
  cache is downloaded from the world server before the title screen;
- later runs: `--update-cache`, so the client checks every group against
  the server and fetches only what differs.

Measured on 2026-11-29 against a local `rs09-server --world` (loopback):
the first run downloaded 68,499 of 68,499 groups (71 MB) in 3.2 s and
reached the title screen 7.8 s after launch; a second run checked the cache
in 0.6 s (240 bytes received) and reached the title in 3.4 s. Over the
internet the first download takes as long as 71 MB does.

No region key file (`xteas.json`) is shipped either. The client logs that it
cannot read the locations of its offline starting regions, which a live
session never shows; in game the server's rebuild messages carry the keys.
