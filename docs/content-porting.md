# Porting content

## Rules for changes

Read this section before changing this area: it lists the checks to run and what
must be preserved. It moved here word for word from AGENTS.md, whose index links it.

- For ported content (world/content, live/ported) or the content kit
  (tools/content_scaffold.py, oracle/content-kit, the dialogue-dsl native.rs
  extension point), follow docs/content-porting.md: lay a port out with
  `cargo xtask content-scaffold dialogue <source>`, fill its cases, port the
  bodies, bind its Host live (refusals, never fabricated success). Each port
  runs `cargo xtask <topic>-oracle --check` with Python/JDK 11 and `cargo test
  -p rs09-server --test all suite::content_<module>::`, plus dialogue_dsl, dialogue,
  plain_dialogue and live_world; a kit change also reruns every content
  oracle and dialogue-dsl-oracle (its 3,600 cases byte-identical) and the
  content_registry test. --check and the replay refuse a corpus with no
  designed cases or a TODO scope. A class enters the live world only when
  listed by hand in content::LIVE_DIALOGUES (content_registry fails while
  its module keeps a "not ported yet" stub); listed classes register in
  scan.initializable order after the other installs, through ClassScanner's
  branch for their type (DIALOGUE: init(), a failure printed, not fatal).

## Overview

How to port one piece of original content (an NPC's dialogue, a listener, an option handler) into the native server
and the live world, checked against the original. The kit makes the common case, a dialogue, a short job:

```
cargo xtask content-scaffold dialogue content/region/misthalin/lumbridge/dialogue/DonieDialogue.kt
```

lays the port out and generates its empty corpus (which shows the source compiles over the kit); the porter writes the
cases and the native bodies, then lists the class for the live world. The first port made with it is Donie
(docs/donie-dialogue.md).

AGENTS.md is binding. This page collects what it asks of every content port; the subsystem bullets there still
apply to the libraries a port runs on.

## What a port is made of

| Piece | Where | Made by |
| --- | --- | --- |
| The oracle: the original source compiled **unchanged** over recording stand-ins, run on JDK 11 | `oracle/<topic>/generate.py` | scaffold |
| The cases: worlds and actions to run | `oracle/<topic>/cases.py` | porter |
| The corpus and its provenance (source hashes, counts, scope) | `fixtures/<topic>/` | the generator |
| The native module: the classes and a `Host` trait of the calls they make outside their library | `crates/server/src/world/content/<area>/<module>.rs` | scaffold, then porter |
| The replay test: the corpus against the native module over a recording host | `crates/server/tests/content_<module>.rs` | scaffold |
| The recording host's answers to the port's services (one shared file: every content test needs every port's answers, since `content::Host` is their union) | `oracle/content-kit/hosts.rs` | scaffold (a block recording each call), then porter |
| Registration for the replay: the module, its Host bound, its class name in the `dialogue_plugin` table | `world/content/mod.rs` | scaffold |
| Registration for the live world: the class name in `content::LIVE_DIALOGUES` | `world/content/mod.rs` | porter, once ported |
| The live world's answers to the port's Host | `crates/server/src/world/live/ported/<module>.rs` | scaffold (refusals), then porter |
| CI: `cargo xtask <topic>-oracle --check` | `oracle/ci.toml` | scaffold |
| The port's document and an AGENTS.md bullet | `docs/<topic>.md`, `AGENTS.md` | scaffold (doc stub), porter |
| A live_world scenario | `crates/server/tests/live_world.rs` | porter |

`cargo xtask <topic>-oracle` needs no xtask edit: any `oracle/<topic>/generate.py` is reachable as `<topic>-oracle`,
and `tools/run_oracles.py` finds its runs/ folder from the generator's `RUN` line.

## The recipe

1. **Pick the class.** Check that nobody has ported it or is porting it. Merged work does not show in open PRs:
   docs/live-world.md (what `rs09-server --world` installs and what it still refuses) and AGENTS.md (one bullet per
   ported library or binding) are the record of what is already there; `git grep -i <name>` in `crates/` finds a
   native port. For work in flight, `gh pr list --repo CodeWithBryan/rustscape` and
   `git grep -i <name> $(git branch -r)`. Read the source and the classes it calls; know which library it runs on
   (the dialogue DSLs, InteractionListeners, an option handler) and that the library is ported.
2. **Scaffold.** `cargo xtask content-scaffold dialogue <source>` (path relative to
   `reference/server/Server/src/main`; `--java-home` for the JDK, `--python` for the interpreter). It prints the files
   it wrote, the outside calls it found, the calls that are already shared services and the player/npc reads the
   dialogue host answers, and runs the generator once: the source must compile unchanged over the kit's stand-ins. If
   it does not, the source names something the stand-ins lack: add it to the kit (below), never to the source. The
   empty corpus is not a port: `--check` and the replay test refuse a corpus without designed cases or a scope that
   says TODO, so the new CI entry and test fail until steps 3 and 4 are done. The call list is a text heuristic: it
   misses calls through a local variable, an implicit `it`, an extension receiver or another call's result, and
   reports library members it does not know; read the source, not just the list.
3. **Write the cases** (`oracle/<topic>/cases.py`). Each case is a world and a list of actions; mark one action per
   case as the `sweep` and the generator adds a case for every recorded call in it failing once in turn. Cover each
   branch, each option, the ends (closing mid-way, continuing after the end), a missing NPC, an unregistered key,
   and every world value the content reads (`serverName`, `settings: None`, `male: False`, attributes). List the
   recorded call names the corpus must reach in `NEEDED_EVENTS`, and write `SCOPE` in generate.py (what the cases
   cover and what they do not; it is hashed with the generator). Then `cargo xtask <topic>-oracle` writes the
   corpus. Read some rows: the original often does something other than what the source suggests at a glance
   (Donie: with no settings the interpreter fails before Donie's own `?: "2009Scape"` is reached).
   - **Event names shared with the core.** A call name in `NEEDED_EVENTS` proves nothing if the dialogue core
     records the same name: the core reads the settings itself for `@servername`. The kit records content's own
     reads under their own names (`GameWorld.settings` for a read from a `content.` class); give any new shared
     stand-in the same treatment before relying on it in `NEEDED_EVENTS`.
   - **No duplicate sweeps.** A failure case is the designed case cut after the swept action; two designed cases
     with the same world and the same actions up to that point give the same failure cases. The generator keeps the
     first and counts distinct ones (`coverage.failedEvents`, by failed call), but sweep where the content itself
     calls out, and not an action the original never gets past (Donie's no-settings case fails in the core before
     her default is shown, so it has no sweep).
4. **Port the bodies** in the native module, in the original's order: every read, every call, every evaluation the
   original repeats (a DialogueLabeller re-runs `addConversation` on every pass, so arguments such as `player!!` or a
   new file are evaluated on every pass). Give each outside call its real signature on the port's `Host` trait,
   or on `content::Services` when other content will need it too (then add its pattern to the scaffold's
   `SHARED_SERVICES`).
5. **Replay.** `cargo test -p rs09-server --test all suite::content_<module>::`. The recording host answers the port's services
   in `oracle/content-kit/hosts.rs` exactly as the oracle's stand-ins do (same recorded name, same values from the
   case). The first difference is printed as a JSON path into the snapshot (`/1/chat: native=1, original=0`).
6. **Bind it live.** Fill `live/ported/<module>.rs` with the live world's answers. A service that needs a system
   without a port refuses with a named error and is listed in docs/live-world.md; never answer with a fabricated
   success. Then add the class to `content::LIVE_DIALOGUES` (the scaffold never does): `Live::install_ported` walks
   `scan.initializable` and initialises the listed classes in that order among themselves, after the world's other
   installs (the original registers every scanned plugin in one pass). As in ClassScanner.definePlugin, a failing
   `init()` is printed and skipped, not fatal. The `content_registry` test fails while a listed class's module still
   has a scaffold stub ("not ported yet"). Until it is listed, Talk-to on the NPC keeps the named not_ported answer.
7. **Prove it live.** Add a scenario to `crates/server/tests/live_world.rs` that does what a player does (log in
   next to the NPC, Talk-to, Continue, choose) and asserts what the client receives. Run it with the cache and the
   template (`RS09_LIVE_SCENARIOS=<name>`); a SKIPPED run establishes nothing.
8. **Document.** Fill `docs/<topic>.md` (what is ported, the cases and counts, how many failure cases fail a call
   of the content itself and how many a call of the library under it, what each service became, what is not
   covered) and add an AGENTS.md bullet naming the suites and the oracle to run and the quirks to keep.
9. **Check.** `cargo fmt --check`, `cargo +1.97.0 clippy --workspace --all-targets -- -D warnings`,
   `cargo xtask <topic>-oracle --check`, the port's test, `content_registry`, the suites of the libraries it runs on
   (for a dialogue: `dialogue_dsl`, `dialogue`, `plain_dialogue`, `live_world`) and `cargo xtask dialogue-dsl-oracle
   --check` if the kit or the dialogue-dsl host changed.

### Files every port edits

Each port adds a line to `world/content/mod.rs` (module, `hosts!` list, `dialogue_plugin`, `LIVE_DIALOGUES`),
`world/content/<area>/mod.rs`, `oracle/content-kit/hosts.rs`, `world/live/ported/mod.rs` and `oracle/ci.toml`.
Porters working in parallel conflict there: keep the one-line-per-port entries (each at its marker), take both sides
when merging, and rerun `content_registry` and the content tests after a merge.

## The dialogue kit

`oracle/content-kit/dialogue.py` builds a dialogue port's oracle on top of the dialogue-dsl oracle instead of
repeating it: the dialogue core and DSLs compiled unchanged, the original text the dialogue-dsl generator inserts, and
its recording stand-ins (Player, NPC, PacketDispatch, InterfaceManager, ...). It adds the topic's sources, its own
stand-ins (`oracle/content-kit/stand-ins/`, which replace a dialogue-dsl stand-in of the same path) and two harness
actions (`DialogueOps.java`):

- `register` (`class`): ClassScanner's DIALOGUE branch, the no-argument constructor then `init()`;
- `openId` (`key`, `npc`): `DialogueInterpreter.open(id, npc)`, what NPCTalkListener does on Talk-to.

Every dialogue-dsl action stays available (`handle` is the Continue packet: `c` the interface, `b` the button;
options are buttons 2 and up; `close`, `input`, `closeEvent`, ...). The world is dialogue-dsl's (`npcs`, `attrs`,
`items`, `male`, `noLocation`, `bank`, ...) plus the kit's `settings` (null: no settings) and `serverName`.

The tutors (docs/combat-tutors.md) added the stand-ins that a player's containers, skills, saved data and ground items need
(Container by kind with `containsItem`/`add`/`freeSlots`, Player's `getBank`/`getEquipment`/`getSkills`/`getSavedData`,
Skills, Skillcape, GlobalData, GroundItem/GroundItemManager, Location.transform, NPCDefinition with its handler map), a
`System` in `content/region/misthalin/lumbridge/dialogue` for the unchanged sources' `currentTimeMillis()` (a class of
the content's own package shadows `java.lang.System`), two actions for NPC option handler plugins: `registerOption`
(class: `newInstance(null)`) and `option` (npc, option: the handler stored under "option:NAME" in the NPC's definition,
then its `handle`; "none" when nothing is stored), and the case key `sweepLast` (only the swept action's last N recorded
calls fail: for an action that repeats one call hundreds of times before the content's own calls). An Item built by a
class initialiser (a static constant) is not recorded: the JVM builds it once per process, before whichever case first
touches the class; the native side builds such constants with `tutors::Host::constant_item`.

The native side mirrors it: `oracle/content-kit/dialogue.rs` replays a corpus over the dialogue-dsl recording host
(`oracle/dialogue-dsl/native.rs`, `evaluate_with`) and handles the kit's actions. The dialogue-dsl fixtures are not
touched: the kit builds in `runs/<topic>-oracle`.

Adding to the kit: a stand-in a content source needs goes in `oracle/content-kit/stand-ins/<path>` (a Kotlin object
for a Kotlin `object` such as GameWorld, so `GameWorld.settings` compiles as against the original); a recorded call
it makes must be answered identically by the native recording host (a shared service: `oracle/content-kit/dialogue.rs`;
a port's own: its block in `oracle/content-kit/hosts.rs`). A changed stand-in changes every dialogue port's provenance: regenerate each and check
their corpora are byte-identical, or explain why not.

## Two conventions in the tree

- **The kit** (this page): new content ports, dialogues first, go through `world/content` (the native module, checked
  against its own JVM corpus) and `world/live/ported` (the live world's answers and the registration through
  `content::LIVE_DIALOGUES`). Use it for every new dialogue port.
- **`world/live/items/*`**: the earlier hand-written live bindings (cooking, smelting, smithing, crafting, fletching,
  herblore, milking, stalls, chests, the item-on-object and item-on-NPC listeners, ...). Each installs a library
  ported elsewhere (`world/cooking`, `world/smithing`, ...) with its own `install_*` call in `boot.rs`; most have a
  recording-host test rather than a JVM corpus (AGENTS.md says which). The kit does not cover them yet: change them as
  their own AGENTS.md bullets say, and do not move one into `world/content` without its own corpus.

## Other content

The scaffold's `generic` kind writes the native module (constants and the outside calls as a `Host` trait, not joined
to `content::Host`), the area registration and the doc stub only: no oracle, test, recording or live answers, or
registration. There is no shared oracle layer for listeners or option handlers yet: write
`oracle/<topic>/generate.py` from the closest existing corpus, using the shared compiler
(`oracle/login/generate.py`: `run`, `read`, `method`, `artifacts`, `SOURCES`) as every generator does. The best
models: `oracle/global-items2` (InteractionListener and option handler content with HashMap-order and generator
draws), `oracle/global-handlers` (registrations and option handlers), and the use-with listeners of #16. A shared
listener layer, built like the dialogue kit on one of those, is the next kit step.

## Rules every port keeps (from AGENTS.md)

- **Unchanged sources.** The reference is never edited; adapters and stand-ins live under `oracle/`. Original text an
  adapter needs is inserted from the pinned source at generation time (the dialogue-dsl `markers()`), not retyped.
- **No defaults for services.** Every call outside the port's library is a required Host method. A host that cannot
  answer refuses; it never fabricates success. Labels and recorded names never select behaviour.
- **Getters, not fields.** An oracle adapter must not expose a public field named like a Kotlin getter property
  (`username` once bypassed `getUsername`): Kotlin would read the field and the corpus would miss the call.
- **Generators stay separate.** RandomFunction.RANDOM, Math.random, ThreadLocalRandom (also Kotlin's `random()`)
  and Collections.shuffle's generator are distinct services with their own draw counts.
- **Identity hashes are inputs.** HashMap/HashSet order that depends on identity hashes is an explicit host input;
  never infer it from a sorted view.
- **Order and quirks are behaviour.** Keep repeated reads, evaluation order, integer wrapping, failure prefixes (what
  a failed call leaves behind) and the original's catch categories.
- **UTF-8 and LF.** Write sources and fixtures with explicit UTF-8 (`encoding='utf-8'`, `newline='\n'`); the
  fixtures are hashed byte for byte and Windows defaults differ.
- **JDK 11 for Kotlin oracles** (`RS09_ORACLE_JAVA_HOME` or `--java-home`); CI checks with JDK 11. Never regenerate a
  committed fixture to work around a toolchain difference.
- **Scope claims.** A port's document says what its corpus establishes and what it does not; a live scenario proves
  the binding, not the whole content.
- **Windows builds:** `CARGO_INCREMENTAL=0 CARGO_BUILD_JOBS=2 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0`
  (AGENTS.md).
