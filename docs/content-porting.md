# Porting content

## Rules for changes

Read this section before changing this area: it lists the checks to run and what
must be preserved. It moved here word for word from AGENTS.md, whose index links it.

- For ported content (world/content, live/ported) or the content kit
  (tools/content_scaffold.py, oracle/content-kit, the dialogue-dsl native.rs
  extension point, crates/server/build.rs, oracle/ci.d,
  tests/content_dialogues.rs and tests/live_dialogues), follow
  docs/content-porting.md: lay a port out with `cargo xtask content-scaffold
  dialogue <source>`, fill its cases, port the bodies, bind its Host live
  (refusals, never fabricated success). A port adds its own files and one
  sorted `pub mod` line: the registry, its replay test and its live
  registration come from its `pub const PORT` (crates/server/build.rs), its
  CI entry is oracle/ci.d/<topic>.toml and its live_world scenario
  tests/live_dialogues/<name>.toml. Each port runs `cargo xtask
  <topic>-oracle --check` with Python/JDK 11 and `cargo test -p rs09-server
  --test all -- suite::content_dialogues:: suite::content_registry::`, plus
  dialogue_dsl, dialogue, plain_dialogue and live_world (a change to the
  shared services, world/content/everyday.rs or live/ported/everyday.rs, also
  runs `suite::content_services::` and live_world's `everyday` scenario); a kit or stand-in
  change also reruns every content oracle (rows byte-identical, provenance
  regenerated where it lists a changed kit file: "Per-port provenance"
  below) and dialogue-dsl-oracle (its 3,600 cases byte-identical).
  --check and the replay refuse a corpus with no designed cases or a TODO
  scope. A class enters the live world only when its `PORT` says `live: true`
  (content_registry fails while its module keeps a "not ported yet" stub);
  live classes register in scan.initializable order after the other
  installs, through ClassScanner's branch for their type (DIALOGUE: init(),
  a failure printed, not fatal). A class the scan does not list but a
  scanned class's `newInstance` defines (`ClassScanner.definePlugin`)
  declares that class as `pub const DEFINED_BY` next to its `PORT`
  (content_registry checks the scanned class instead) and registers when the
  scan reaches it. A dialogue that reaches a named refusal
  (`content::refused`) is closed with DialogueInterpreter.close() and the
  refusal is listed in docs/live-world.md ("Dead ends" below).
- Before handing a port over, run the dialogue explorer on it (recipe step 8, docs/dialogue-explorer.md):
  `RS09_EXPLORE=<topic> cargo test -p rs09-headless --test dialogue_explorer`, with its
  `crates/headless/explore/<topic>.toml`. No path may hang, error or leave a refused dialogue open.
- A listener port (an InteractionListener class: "The listener kit" below) is
  laid out with `cargo xtask content-scaffold listener <source>` and declares
  `pub const LISTENER: content::listener::Port` and `listener()`; build.rs
  generates `content::LISTENERS`, `content::interaction_listener` and its
  replay `suite::content_listeners::<area>::<module>`. It runs `cargo xtask
  <topic>-oracle --check`, `cargo test -p rs09-server --test all --
  suite::content_listeners:: suite::content_registry::`, interaction_listeners
  and its live_world scenario (tests/live_listeners/<name>.toml). Live classes
  register in scan.contentInterfaces order (defineListeners, then
  defineDestinationOverrides) into the world's InteractionListeners registry; a
  failure is logged ("Error loading content") and the scan goes on. A change to
  the listener kit (oracle/content-kit/listener.py, listener-ops,
  listener-helpers, listener-stand-ins, listener.rs, world/content/listener.rs,
  world/live/ported/listeners.rs) reruns every listener oracle (rows
  byte-identical) and the listener scenarios; it must not change a dialogue
  port's provenance (its stand-ins and patches apply to listener builds only).
  A change to the dialogue kit or the dialogue-dsl stand-ins reruns the listener
  oracles too: they build on them.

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

A port adds files of its own. The only shared file it edits is its area's `mod.rs`, with one sorted line; everything
that used to be a shared list is discovered from the port's own files.

| Piece | Where | Made by |
| --- | --- | --- |
| The oracle: the original source compiled **unchanged** over recording stand-ins, run on JDK 11 | `oracle/<topic>/generate.py` | scaffold |
| The cases: worlds and actions to run | `oracle/<topic>/cases.py` | porter |
| The corpus and its provenance (source hashes, counts, scope) | `fixtures/<topic>/` | the generator |
| CI: `cargo xtask <topic>-oracle --check` | `oracle/ci.d/<topic>.toml` (tools/run_oracles.py reads every fragment after `oracle/ci.toml`) | scaffold |
| The native module: the classes, its `pub const PORT` (class, topic, `live`) and, only if it calls something no shared service answers, a `Host` trait of those calls | `crates/server/src/world/content/<area>/<module>.rs` | scaffold, then porter |
| Its declaration: `pub mod <module>;` (rustfmt keeps the list sorted, so parallel ports add lines at different places) | `world/content/<area>/mod.rs` | scaffold |
| The registry (`content::PORTS`, `content::dialogue_plugin`, the union `content::Host`) and the replay test `suite::content_dialogues::<area>::<module>` | generated by `crates/server/build.rs` from each module's `PORT` and `pub trait Host` | nobody |
| Registration for the live world: `live: true` in the module's `PORT` | the module | porter, once ported |
| A live_world scenario: a data file run by `dialogue_scenario` | `crates/server/tests/live_dialogues/<name>.toml` (format in that folder's README.md) | porter (the scaffold prints a template) |
| The port's document, and a row in the index of ported content | `docs/<topic>.md`, `docs/content-index.md` | scaffold (doc stub), porter |
| Only for a port with its own `Host`: the recording host's answers and the live world's answers | a block in `oracle/content-kit/hosts.rs`, `crates/server/src/world/live/ported/<module>.rs` (and its `mod` line) | scaffold (recording and refusing blocks), then porter |

A port's calls outside the dialogue library belong on shared services wherever other content will call them too:
`content::Services` (with the everyday calls listed in "Shared services" below), `lumbridge::tutors::Host` and the
dialogue DSLs' host, which the kit's stand-ins, the recording
hosts (`oracle/content-kit/dialogue.rs`, `oracle/content-kit/hosts.rs`) and the live world (`world/live/talk.rs`,
`world/live/ported/`) already answer. The kit's stand-ins cover every member the plain Lumbridge dialogues of
docs/lumbridge-census.md call, so such a port changes no stand-in and no shared host. A port's own `Host` is the
exception (a call only it makes); it brings back two shared edits (a block in hosts.rs, a module line in
live/ported/mod.rs), so prefer a shared service.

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
5. **Replay.** `cargo test -p rs09-server --test all suite::content_dialogues::<area>::<module>` (the test is generated
   from the module's `PORT`; nothing to write). The recording host answers the port's services
   in `oracle/content-kit/hosts.rs` exactly as the oracle's stand-ins do (same recorded name, same values from the
   case). The first difference is printed as a JSON path into the snapshot (`/1/chat: native=1, original=0`).
6. **Bind it live.** If the port has its own `Host`, fill `live/ported/<module>.rs` with the live world's answers. A
   service that needs a system without a port refuses by name (`content::refused`, "Dead ends" below) and is listed
   in docs/live-world.md; never answer with a fabricated success. Then set `live: true` in the module's `PORT` (the
   scaffold writes `false`): `Live::install_ported` walks `scan.initializable` and initialises the live ports' classes
   in that order among themselves, after the world's other installs (the original registers every scanned plugin in
   one pass). A dialogue class that is not scanned itself but defined from a scanned class's `newInstance`
   (`ClassScanner.definePlugin(new X())`, as DragonSlayer defines Duke Horacio's and WizardTowerPlugin Sedridor's and
   Aubury's) declares `pub const DEFINED_BY: &str = "<the scanned class>"` beside its `PORT`: build.rs lists it in
   `content::DEFINED_BY`, `install_ported` initialises it when the scan reaches that class (only the definition;
   the scanned class's other registrations are not run), and content_registry checks the scanned class is in
   scan.initializable. As in ClassScanner.definePlugin, a failing `init()` is printed and skipped, not fatal. The
   `content_registry` test fails while a live port's module still has a scaffold stub ("not ported yet"), or when a
   port lacks its oracle, fixture or `oracle/ci.d` fragment. Until it is live, Talk-to on the NPC keeps the named
   not_ported answer.
7. **Prove it live.** Add `crates/server/tests/live_dialogues/<name>.toml`: where the character logs in, the NPC, and
   the steps a player takes (Talk-to, Continue, an option), each with the text it must receive and the chatbox it
   arrives on; the full live_world run picks the file up, and `RS09_LIVE_SCENARIOS=<name>` runs it alone. A check the
   format cannot express (a save edit, frames, a second player) is a coded scenario in `live_world.rs`. Run it with
   the cache and the template; a SKIPPED run establishes nothing.
8. **Explore it.** Before handing the port over, walk every branch of it in the live world with the dialogue
   explorer ([dialogue-explorer.md](dialogue-explorer.md)): add `crates/headless/explore/<topic>.toml` (the NPC, and
   one `[[target]]` per state a branch depends on: coins held, a skill level, an attribute, a quest stage, a regular
   player's rights, each with a `reach` or `gains` that proves its branch was reached), then
   `RS09_EXPLORE=<topic> cargo test -p rs09-headless --test dialogue_explorer -- --nocapture`. It logs a fresh
   character in for every path, takes every option and Continue, and fails on a path that hangs, errors, never
   opens or leaves a refused dialogue open (the dead-end rule below), and on a limit hit, a replay that diverged or
   an expectation not met. Read `target/dialogue-explorer/summary.txt`:
   every refusal it lists must be one the port's doc and docs/live-world.md name. Put the summary's line for the
   port in the PR. The scenario of step 7 stays: it checks texts and items, the explorer checks that every branch
   ends.
9. **Document.** Fill `docs/<topic>.md` (what is ported, the cases and counts, how many failure cases fail a call
   of the content itself and how many a call of the library under it, what each service became, what is not
   covered, and a `## Rules for changes` section with the quirks to keep) and add its row to docs/content-index.md.
   AGENTS.md gets no line: its one content rule points here.
10. **Check.** `cargo fmt --check`, `cargo +1.97.0 clippy --workspace --all-targets -- -D warnings`,
   `cargo xtask <topic>-oracle --check`, the port's test, `content_registry`, `python tools/run_oracles.py
   --check-inputs`, the suites of the libraries it runs on
   (for a dialogue: `dialogue_dsl`, `dialogue`, `plain_dialogue`, `live_world`) and `cargo xtask dialogue-dsl-oracle
   --check` if the kit or the dialogue-dsl host changed.

### Files every port edits

One: its area's `mod.rs` (`pub mod <module>;`, sorted), plus its row in docs/content-index.md. The area is the
source's place (the scaffold's `area_of`): `content/region/<kingdom>/<place>/...` is the place (lumbridge), a
kingdom's own `dialogue`/`quest`/`handlers`/`diary` folder is the kingdom (asgarnia), and outside `region` it is the
folder under `content/` (global); a path that fits none stops the scaffold until `--area` names one. So ports of
different places never share a `mod.rs`. Its explorer target (`crates/headless/explore/<topic>.toml`) and live
scenario are files of its own. Two ports collide
there only when their lines land next to each other; take both sides. A port with its own `Host` also edits
`oracle/content-kit/hosts.rs` (its block, at the marker) and `world/live/ported/mod.rs` (`mod <module>;`). A port
that has to change a stand-in, an action, a helper or a shared host changes the provenance of every port that uses
it ("Per-port provenance" below): that belongs in its own PR, not in a wave of parallel ports. A new stand-in, action
or helper file that no other port uses changes no other port's provenance.

## Shared services (what a port gets for free)

A call on this list needs no `Host` of the port's own: `content::Services` (world/content/mod.rs) has the member, the
live world answers it (world/live/ported/everyday.rs, never a fabricated success) and the recording host answers it
from the case (oracle/content-kit/hosts.rs). Counts are files with a dialogue class under `content/` calling the member
(1,110 such files; a text count, so a rough guide).

There are two kinds, and which one a port uses follows the source:

- **ContentAPI functions** (Kotlin content: `addItem(player, ...)`), the `api_*` members and the varp members. Live,
  each runs the **ported ContentAPI body** of world/content_api (checked by content-api-oracle, 1,635 cases) over the
  live binding world/live/ported/content_api.rs; nothing is reimplemented. The recording host records each as one call
  `ContentAPI.<name>`.
- **Calls on another class** (Java content: `player.getInventory().add(item)`, `npc.sendChat(...)`,
  `npc.animate(new Animation(...))`, `player.setAttribute(...)`), the members named after the call. Live, each is the
  library call itself (`inventory::container`, the update masks, the `Animator`, GameAttributes, `Skills`).

| Original call | Member | Live answer | Files |
| --- | --- | --- | --- |
| ContentAPI `addItem`, `removeItem` (an `Item` or an id; the bank falls through to the secondary bank), `addItemOrDrop`, `inInventory`, `amountInInventory`, `inBank`, `amountInBank`, `inEquipment`, `amountInEquipment`, `freeSlots`, `hasSpaceFor` | `api_add_item`, `api_remove_item` (`ItemArg`), ... (`ApiContainer`) | content_api::items over the canonical containers, the item definitions and the ground item manager | addItem 77, removeItem 151, addItemOrDrop 127, inInventory 152, inEquipment 25, freeSlots 28, inBank 8 |
| `Container.add/remove/contains/containsItem/freeSlots/hasSpaceFor/getAmount/get` on the inventory, the active, primary or secondary bank, or the equipment | `container_*` (`content::Container`) | `inventory::container` on the canonical player, through its listeners | add 152, remove 160, contains 163, freeSlots 32, hasSpaceFor 16; bank 42, equipment 34 |
| ContentAPI `hasAnItem(player, ids, checkInactiveBank, checkPOH)` (`.exists()`/`.itemId`) | `api_has_an_item` (the found id or `None`) | content_api::items::has_an_item over the canonical containers (the POH search's `StorageContainer.contains` is refused: the member carries no player); kit stand-in `ContentAPIHasAnItem.kt` (a file of its own) | added for WizardKorvakDialogue |
| ContentAPI `sendChat(entity, message, delay)`; `npc.sendChat(text)` | `api_send_chat`; `send_chat` | content_api::ui / the NPC's ForceChat mask. a player's is the prepared player masks' ForceChat; a delay above -1 queues a script, which the binding refuses | 55 (NPC 12, player 10) |
| ContentAPI `animate(entity, anim, forced)`, `visualize`; `entity.animate`, `forceAnimation`, `graphics`, `visualize` | `api_animate`, `api_visualize`; `animate`, `force_animation`, `graphics`, `visualize` (`Actor`, `Anim`, `Gfx`) | content_api::visuals / the player's or NPC's `Animator` | animate 51 + 45, Animation 71, Graphics 30, visualize 11 |
| ContentAPI `getVarp`, `setVarp`, `getVarbit`, `setVarbit` (with `save`) | `get_varp`, `set_varp`, `get_varbit`, `set_varbit` | content_api::vars (player::variables; the varp packet sent) | setVarbit 31, setVarp 17, getVarbit 11, getVarp 6 |
| ContentAPI `getAttribute(entity, key, default)`, `setAttribute`, `removeAttribute`; `player.getAttribute/setAttribute/removeAttribute` | `api_get_attribute`, `api_set_attribute`, `api_remove_attribute` (`everyday::get_attribute_int/_bool` read typed); `attribute`, `put_attribute`, `remove_attribute_key` (`Attr`: Int, Long, Boolean, String) | content_api::state / the canonical GameAttributes (`"/save:"` saved with the player) | get 203, set 179, remove 57, `/save:` 81 |
| ContentAPI `openInterface`, `closeInterface` | `api_open_interface`, `api_close_interface` | content_api::ui over the interface manager with the world's interface context | 28 + 8 |
| ContentAPI `sendMessage` (split at 86) | `api_send_message` | content_api::ui (`Player.sendMessages`) | 201 |
| ContentAPI `rewardXP`, `getStatLevel`, `getDynLevel`; `skills.addExperience` | `api_reward_xp`, `api_get_stat_level`, `api_get_dyn_level`; `add_experience` | content_api::services / `Skills.addExperience` on the canonical skills | 22, 31, 29 |
| ContentAPI `openNpcShop(player, npc)` | `api_open_npc_shop` | content_api::services over the live shops (`Shops.shopsByNpc`, `Shop.openFor`) | 26 classes blocked by it alone (the dialogue census) |
| `RandomFunction.random(a, b)`, `random(max)`, `RANDOM.nextInt`, `roll(chance)` | `content::random_between/random_below`, `Services::random_next_int`, `everyday::roll` | the world's shared generator | 59 |

Already free before these, through the dialogue library and its hosts: `interpreter.sendItemMessage` and
`sendDoubleItemMessage` (`java_plugin::item/double_item`), `PacketDispatch.sendMessage` (`tutors::dispatch_message`),
`ServerConstants.SERVER_NAME`, `npc.openShop`. `lumbridge::tutors::Host`'s `add_item`, `contains_item`, `free_slots`,
`inventory_contains` and `inventory_remove` are the same calls as the `container_*` members (live, the same code):
they stay for the ports that use them; **new ports use the `container_*` members**.

**Not offered (a port still needs its own service or waits):** a player's `sendChat` (refused live, above);
ContentAPI `sendChat` with a delay (a queued script: refused by the binding); `Container.BoB` (a familiar's burden);
NPC attributes; `RandomFunction.getRandom` (Math.random, a separate generator); graphics at a location
(`sendGraphics`); quest state (the quest framework); `lock`, `teleport` and every other ContentAPI function (the
binding refuses its members by name, "ContentAPI member <name> (not bound live)").

**The kit's stand-ins and the recording host answer alike** (oracle/content-kit: `Container`, `Player`, `NPC`,
`Skills`, `Animation`, `Animator`, `Graphics`, ContentAPI's `Container` and the ContentAPI functions in
`ContentAPIContent.kt` and `ContentAPIShared.kt`, the `kitVar` helper; oracle/content-kit/hosts.rs on the native side). Both answer from a
**model of the containers kept in the case's state, not from the native containers**: that is what a corpus replay
needs, and the native containers are checked live instead, by the ContentAPI binding (`LiveApi`,
world/live/ported/content_api.rs) in live_world's `everyday` scenario and `tests/live_content_api.rs`.

The model: each container's items come from the case (`inventory`, `bankItems` for the primary bank,
`bankSecondary`, `equipment`: id -> amount) and change with every add and remove. A container's size is the
original's (inventory 28, equipment 14, a bank 496). A bank always stacks (`Container.ALWAYS_STACK`); in the inventory
and the equipment an item takes one slot per stack when the case lists its id in `stackable` and one slot per unit
when it lists it in `unstackable` (the original reads the item definition, which the kit does not have), and a size
check of an item the case lists in neither fails. Two case keys bypass the size arithmetic altogether: `room` (the
number of adds that succeed) and `freeSlots` (the answer of every freeSlots). A remove needs the amount, and removing
an id the container does not hold answers false (the original's slot -1). `getAmount(item)` and `getAmount(id)`
answer the container's live amount. `getBank()` is the secondary bank when the case sets `useSecondaryBank`. `worn`
(slot -> [id, amount]) answers the equipment's `get`, `equipSlots` (id -> slot) the definitions (an id it does not
list fails, as the original's `equipment[-1]` does). A skill's level without a case value is a new character's (10
Hitpoints, 1 otherwise). The ContentAPI functions answer from the case's `varps`, `varbits`, `levels`, `skills`,
`npcShops`, `equipSlots`/`worn`, and fail without them.

Recorded names: the `container_*` members `add`, `remove`, `contains`, `containsItem`, `freeSlots`, `hasSpaceFor`,
`getAmount`, `get` with the container's kind (`inventory`, `bank`, `bankSecondary`, `equipment`); `getAmount(item)`
keeps `invAmount` (the player's oid, the item's ref); the entity calls `sendChat`, `animate`, `forceAnimation`,
`graphics`, `visualize` with the player's oid or `["npc", oid]`; the attributes `getAttribute`, `setAttribute`,
`removeAttribute` (keys as given); `addExperience`; the ContentAPI members `ContentAPI.<name>`, except three the
quest kit records alike, `setVarp` and `setVarbit` (the player's oid, the index, the value, `save`) and `statLevel`
(`getStatLevel`, the skill alone), and the two the dialogue-dsl adapter already defines: `sendMessage` (`apiMessage`, unsplit) and `removeItem` of an `Item` from the
inventory (`removeItem`, answered by the case's `remove` flag). The kit's own `removeItem(player, item, container)`
records that too for an `Item` and the inventory, so the call records the same whichever overload Kotlin binds (a
two-argument call binds the adapter's, an explicit container the kit's); an id, or another container, records
`ContentAPI.removeItem`. The three the quest kit shares are in their own stand-in, `ContentAPIShared.kt`: the quest
overlay (oracle/quest-kit/stand-ins) defines them in its ContentAPI.kt, where the original Quest and QuestRepository
(Java) reach them through `ContentAPIKt`, and replaces that file with an empty one. The entity calls compile on a `Player` or an `NPC` receiver; a call through an `Entity`-typed
variable does not compile over the kit yet.

What the stand-ins changed in the corpora: the old Container stand-in recorded `invContains(oid, id, amount)`,
answered from the case's `inventory`, and `invRemove(oid, ref)`, always true. The new one records
`contains(kind, id, amount)` and `remove(kind, id, amount)` (a static constant's ref -1 and a new item's ref became the
item's id and amount: `invRemove(0, -1)` is now `remove("inventory", 995, 1000)` in the candle seller's corpus,
`invRemove(0, 0)` is `remove("inventory", 995, 99000)` in the Woodsman tutor's), and the remove takes the items. Those
two corpora changed by that, and so did Cook's Assistant's, which runs the kit under the quest overlay: its
`invContains(0, id, 1)` became `contains("inventory", id, 1)` (44 events) and its `invRemove(0, ref)`
`remove("inventory", id, 1)` (6 events, for the egg, the bucket of milk and the pot of flour), every answer as before; the candle seller's, the Woodsman tutor's, Harlan's, Nemarti's, Mikasi's and the kit
self-test's cases now declare their items' stackability (`stackable`/`unstackable`), so their rows also carry those
two keys; no other recorded call or answer of any content corpus changed, and every other corpus is byte-identical.

**Proof.** The content_services suite runs every member over the recording host and a test-only probe dialogue
(world/content/probe.rs: not original content, no `PORT`) through its passes. live_world's `everyday` scenario
registers the probe for the Doomsayer (3777, whose DoomsayerDialogue is not ported; Fayeth, 2342, served until
GardenerDialoguePlugin was ported; the probe replaces it in that test world only) through `boot::Options::content_probe` (`rs09-server` never sets it) and checks the give and take, the
varp packet, the NPC's ForceChat and animation, the player's animation, the experience, the game messages, an
`addItemOrDrop` that fills the inventory and drops a bucket, the bank, the equipment read, `openNpcShop` opening the
general store, and the saved attribute.

## Dead ends

A dialogue can reach a system that has no port in the middle of a conversation (Harlan's skillcape purchase,
`Skillcape.purchase`; the Lumbridge Guide's de-iron spell, `Graphics.send` at a location, and its P-Mod room
teleport, `ModeratorZone.teleport`; any quest read through the dialogue host). The rule:

- The live answer is a **named refusal**, `content::refused("<the original call> (<what it needs>)")` (the dialogue
  host's `refuse` builds the same message): never a fabricated success, never a silent default, never a guess at what
  the original would have done.
- The refusal **ends the dialogue cleanly with the original's close**: `Live::end_refused_dialogue` (on the Continue
  packet and on Talk-to's open) calls `DialogueInterpreter.close()`, so the chatbox closes and the plugin finishes,
  as when the player closes it. The rule is general, not a list of cases: it closes the open dialogue on **any**
  error whose message carries `content::REFUSED` ("not ported in the live world: "), whoever raised it: a port's own
  `content::refused`, a shared service's (`content::Services`, `tutors::Host`), or the dialogue hosts' `refuse` in
  world/live/talk.rs (a quest stage, a slayer task, the bank PIN settings, a morphing NPC's shown id, ...). Any other
  error (a ClassCastException, a null, a failing service) is left as it was: logged, the dialogue untouched. Nothing the refused call or the lines after it would have done happens; what the
  dialogue did before it (lines sent, attributes written) stays, like the original's failure prefix. The caller
  still logs the refusal.
- It is **listed in docs/live-world.md** (its refusals paragraph) and in the port's doc, and a live_world scenario
  that reaches it asserts the close (the `lumbridgeguide` scenario's de-iron does).
- The corpus is not affected: the oracle runs the original over its stand-ins, which answer every call. A refusal is
  a live-world answer only.
- A plain dialogue (docs/lumbridge-census.md) has no dead end. A dialogue whose main path needs an unported system
  (a quest stage it always reads, a shop it always opens through a missing system) waits for that system instead of
  being ported around it.

## The dialogue kit

`oracle/content-kit/dialogue.py` builds a dialogue port's oracle on top of the dialogue-dsl oracle instead of
repeating it: the dialogue core and DSLs compiled unchanged, the original text the dialogue-dsl generator inserts, and
its recording stand-ins (Player, NPC, PacketDispatch, InterfaceManager, ...). It adds the topic's sources, its own
stand-ins (`oracle/content-kit/stand-ins/`, which replace a dialogue-dsl stand-in of the same path), harness actions
spliced into the dialogue-dsl `Oracle.act` (`oracle/content-kit/ops/<op>.java`: exactly one `case"<op>":{...}` per
file, no other label and no `default`; spliced as `case"<op>":if(true){...}throw ...;`, so an action that completes
without returning fails rather than falling through into the next) and helpers added to the Oracle class
(`oracle/content-kit/helpers/<name>.java`, named after the method it declares):

- `register` (`class`): ClassScanner's DIALOGUE branch, the no-argument constructor then `init()`;
- `openId` (`key`, `npc`): `DialogueInterpreter.open(id, npc)`, what NPCTalkListener does on Talk-to;
- `openArgs` (`key`, `args`): `DialogueInterpreter.open(id, args...)`, what other content does (CowMilkingPlugin's
  `open(3807, true, true)`). Each argument is a JSON `true`/`false`, integer, string or `null` as itself,
  `{"npc": i}` the case's NPC i, or `{"item": [id, amount]}` a new Item (recorded `newItem`). Natively the booleans,
  ints, strings and NPCs are the dialogue library's `Arg`s; an Item is `content::java_plugin::item_value(item)` (an
  `Arg::Object` named "Item"), which a port casts back with `item_arg`; `bool_arg` and `int_arg` unbox the others
  as Java's casts do (out of range: Index, null: Null, another type: Cast). An NPC index out of range fails (Index)
  while the arguments are built, before the open, after any Item before it; the generator refuses a fraction.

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

A dialogue that defines a ComponentPlugin (ElnockInquisitorDialogue's exchange interface,
docs/elnock-inquisitor-dialogue.md) uses two more actions: `defineComponent` (class: the plugin's no-argument
constructor, then `newInstance(null)`; the kit's ComponentDefinition stand-in records `componentPlugin` and keeps the
plugin per id for the case) and `component` (iface, opcode, button, slot, item: the plugin set on that definition, then
its `handle(player, new Component(iface), ...)`; "none" when none is set). Natively a ported ComponentPlugin is an entry
of `content::component_plugin` (its `newInstance` and `handle`), which the live world's `ClassScanner.definePlugin`
answer and its button dispatch (world/live/buttons.rs) reach. A dialogue class that overrides `init()` overrides
`PluginBody::init` (the base body is `Plugin::base_init`).

The native side mirrors it: `oracle/content-kit/dialogue.rs` replays a corpus over the dialogue-dsl recording host
(`oracle/dialogue-dsl/native.rs`, `evaluate_with`) and handles the kit's actions. The dialogue-dsl fixtures are not
touched: the kit builds in `runs/<topic>-oracle`.

Adding to the kit: a stand-in a content source needs goes in `oracle/content-kit/stand-ins/<path>` (a Kotlin object
for a Kotlin `object` such as GameWorld, so `GameWorld.settings` compiles as against the original); a recorded call
it makes must be answered identically by the native recording host (a shared service: `oracle/content-kit/dialogue.rs`;
a port's own: its block in `oracle/content-kit/hosts.rs`). A new action is `ops/<op>.java` plus its arm in
`dialogue.rs`; a new helper is `helpers/<name>.java`. A changed kit file changes the provenance of the ports that use
it (below): rerun every content oracle, regenerate those whose `--check` reports a provenance difference, and check
their corpora are byte-identical, or explain why not.

GardenerDialoguePlugin (docs/gardener-dialogue-plugin.md) added the farming stand-ins
(`stand-ins/content/global/skill/farming`: FarmingPatch with its constants inserted from the pinned source and
`getPatchFor` recorded, Patch's `plantable`/`isGrown`/`clear` answered from the case's "patches", Plantable,
FarmerPayOptionDialogue recorded at its construction and first handle) and `stand-ins/content/global/dialogue/
KotlinRandom.kt` (Kotlin's `Array.random()` for content in that package, recorded `kotlinRandom` and answered from the
case's "kdraws"; natively a port's own `kotlin_random`, never `random_next_int`). A DialoguePlugin that does not
override `newInstance` gets the base class's reflective one, which prints a failed construction as
`InvocationTargetException` and answers null: natively `Err` from `Plugin::new` becomes
`stack_trace(Binding(content::INVOCATION_TARGET))` and `Ok(None)`.

Death Plateau (docs/death-plateau.md) added three actions for content that defers work: `runTask` (`i`: run the
task the quest overlay's `runTask` kept, Harold's drinks), `attrCall` (key: call the Kotlin function a
`setAttribute` stored, recorded `"fn"`: the dice game's close callback) and `pulse` (`i`: one `pulse()` of a pulse
`GameWorld.Pulser.submit` or `submitWorldPulse` kept, the dice rolls). Natively the kept tasks, functions and pulses are
`oracle/content-kit/hosts.rs`'s per-case store (`run_kept_task`, `call_attribute`, `run_kept_pulse`). The content
kit's `Pulse` stand-in gained the original's no-argument constructor.

### A port's own stand-ins (overlay)

A port (or a family of ports, such as quests) that needs a stand-in no other port should see passes
`overlay=<folder>` to `kit.main`: a folder laid out as `oracle/content-kit/stand-ins/<path>` whose files replace the
kit or dialogue-dsl stand-in of the same path (`ORIGINAL_*` markers work there too); an overlay file that replaces no
stand-in is refused (a new stand-in belongs in the kit, where it costs no port that does not load it). Every overlay
file, and the pinned files inserted into them, is hashed into that port's provenance only. A path names one class,
so there is no choice to make between layers: the kit stand-in of a path already replaces the dialogue-dsl one, and a
port's file replaces whichever is there. Likewise a pinned source the port lists
in its `SOURCES` replaces the stand-in of its path: compiling the original `QuestRepository.java` in place of the
dialogue-dsl stub is listing it. Prefer the shared kit when other content will need the same member.

### The kit's self-test

`oracle/content-kit-selftest` is the kit's own corpus, not a port: the ported magic tutor run through `openArgs`
with every argument kind (with failure sweeps), an overlay replacing the kit's `System` stand-in and the pinned
`content/data/Quests.kt` replacing the kit's Quests stand-in. `suite::content_dialogues::kit_selftest` replays it
natively and checks its provenance lists the replacements, not the kit files they replace;
`suite::content_dialogues::java_plugin_argument_casts` checks `item_arg`, `bool_arg` and `int_arg`. Its CI entry is
`oracle/ci.d/content-kit-selftest.toml`; content_registry accepts it without a `PORT`.

### Per-port provenance

A port's `fixtures/<topic>/provenance.json` hashes the kit files its corpus depends on, not the whole kit, so a kit
change rewrites only the provenance of the ports it can affect and does not collide with ports in flight.
`oracle/content-kit/dialogue.py` (`used_kit`) records, besides the generator, the dialogue-dsl build and the
topic's sources:

- the actions its cases call (`ops/<op>.java`);
- the stand-ins its oracle's JVM initialised: the generator runs the cases with `-Xlog:class+init` and maps each
  initialised class of the build to its source file by package and `SourceFile` attribute, in exact case (a
  stand-in's `package` must match its folder, which the generator checks). Initialised, not loaded: the JVM
  initialises a class exactly when the program first uses it (an instance, a static member, a subclass), so the set
  follows the corpus on every platform and JDK; the verifier and the compilers load classes they never run, and
  differently from machine to machine (GroundItem was loaded on Windows and not on Linux for the same corpus);
- conservatively, the stand-ins another class may have copied at compile time without initialising them: a Java
  stand-in with a compile-time constant (a `static` and `final` primitive or String field in any modifier order, or an
  interface) whose class name appears in an initialised class's source or in another stand-in so included (followed
  to a fixed point), and every Kotlin stand-in with `const` or `inline` anywhere;
- the pinned files whose text is inserted into those stand-ins (`ORIGINAL_METHOD`/`ORIGINAL_LINE`);
- every helper: they are members of the Oracle class, which every run loads, so a helper change (an overload, a
  static initialiser, a shared field) is a change for every port. Helpers are small and change rarely.

Why this keeps the guarantee: the oracle is deterministic, and code that is never run cannot change its output. A
class the JVM did not initialise ran no code; an action no case calls is a `case` never taken (and cannot be fallen
into). What compile time copies out of an uninitialised class is covered by the conservative rule. A kit change that
makes a port use,
call or copy something new changes that port's recomputed provenance, which `--check` refuses until it is
regenerated; a change to a file a port's provenance lists does the same. `dialogue.py` itself, the dialogue-dsl
build and `oracle/login/generate.py` stay in every port's provenance: a change there is a change of the build.
Every content port's CI entry declares `always`, so each runs on every pull request and no input-based skip can
hide a newly used file.

## The listener kit

Content written as an `InteractionListener` (`on(id, NPC, "talk-to") { player, node -> ... }`, scenery and item
options, `onUseWith`, `onEquip`, `setDest`) ports like a dialogue: one command lays it out, the porter writes the cases
and the handler bodies, and the registry, the replay test and the live registration come from the module's own
declaration.

```
cargo xtask content-scaffold listener content/region/misthalin/lumbridge/handlers/FredChestListener.kt
```

The proof ports: BurthorpeBusySoldierListener (Talk-to sends a message; docs/burthorpe-busy-soldier-listener.md),
SawmillListener (Talk-to opens a dialogue by key, an interface, a shop, a destination override;
docs/sawmill-listener.md) and FredChestListener (scenery options replacing the scenery; docs/fred-chest-listener.md).

### What a listener port is made of

| Piece | Where | Made by |
| --- | --- | --- |
| The oracle: the class compiled **unchanged** over the listener kit, on JDK 11 | `oracle/<topic>/generate.py` (calls `oracle/content-kit/listener.py`'s `main`) | scaffold |
| The cases | `oracle/<topic>/cases.py` | porter |
| The corpus and its provenance (`kit: "listener"`) | `fixtures/<topic>/` | the generator |
| CI | `oracle/ci.d/<topic>.toml` | scaffold |
| The native module: `CLASS`, `pub const LISTENER: content::listener::Port` (class, topic, `live`), `listener()`, `define_listeners` (and `define_destination_overrides` when the class has one) and the handlers | `crates/server/src/world/content/<area>/<module>.rs` | scaffold (registrations and refusing stubs), then porter |
| Its declaration | one sorted `pub mod` line in `world/content/<area>/mod.rs` | scaffold |
| The registry (`content::LISTENERS`, `content::interaction_listener`) and the replay test `suite::content_listeners::<area>::<module>` | generated by `crates/server/build.rs` from each module's `LISTENER` | nobody |
| Registration for the live world: `live: true` | the module | porter |
| A live_world scenario | `crates/server/tests/live_listeners/<name>.toml` (format in that folder's README.md) | porter |
| The port's document and its row in docs/content-index.md | `docs/<topic>.md` | scaffold (stub), porter |

### The oracle

`oracle/content-kit/listener.py` builds on the dialogue kit (`dialogue.py`, itself on the dialogue-dsl build), so a
listener that opens a dialogue, sends a message or opens a shop records exactly what a dialogue port records. It
compiles the unchanged InteractionListener.kt, IntType.kt and ContentInterface.kt, and adds, for listener topics only:

- the listener stand-ins (`oracle/content-kit/listener-stand-ins/`): a recording `InteractionListeners` object with
  every member InteractionListener.kt calls (each registration recorded as called, `listen.add`, `listen.addIds`,
  `listen.addOptions`, `listen.addUse`, `listen.addUses`, `listen.addUseAny`, `listen.addEquip`, `listen.addUnequip`,
  `listen.dest`, `listen.destOptions`, `listen.destIds`, with its arguments and the handler's label, and the handler
  kept under the original's key); a `Scenery` node (`sceneryId`, `sceneryLocation` recorded); a `Node` with the
  original's casts; `Location.create` and the original's equality; the ContentAPI members listener content calls that the dialogue kit
  lacks (`replaceScenery`; `hasLevelStat` and `anyInEquipment` as original text and a recording `handleAutowalkDoor`,
  in `ContentAPIDoors.kt`); `SpadeDigListener`. Each replaces a dialogue-dsl or kit stand-in of the same path in listener
  builds only: no dialogue port's provenance changes;
- two patches applied in listener builds only: Item is a Node, and `InterfaceManager.open(component)` (recorded
  "openInterface");
- the listener actions, one per file under the kit's rule (`oracle/content-kit/listener-ops/<op>.java`, each the one
  action `case"op":{...}`, spliced after the kit's own), and the harness helper `Listen`
  (`oracle/content-kit/listener-helpers/Listen.java`, a member of the Oracle class). They live outside the kit's `ops/`
  and `helpers/` so that no dialogue port loads or hashes them:
  - `define` (class): ClassScanner's InteractionListener branch, the no-argument constructor then `defineListeners()`
    and `defineDestinationOverrides()`;
  - `interact` (type, id, option, node): the handler `get(id, type, option) ?: get(option, type)` finds, invoked with
    the player and the node as the listener's arrival does; "none" when nothing is registered;
  - `use` (type, usedId, withId, used, with): the use-with handler (for ITEM, the flipped lookup next, the nodes
    swapped, as `InteractionListeners.run` does);
  - `equip` (id, node, equip) and `dest` (type, id, option, node: the override's [x, y, z]).
  - `at` ([x, y, z] or null): the player's location (`player.rawLocation`).
  - `openFile` (class, args, labeller, npc): a DialogueFile a live-only listener opens, built by reflection from its
    class name and String-or-null constructor arguments and opened with `DialogueLabeller.open(player, file, npc)`
    (labeller true) or `openDialogue(player, file[, npc])`. Natively `content::dialogue_files::file` builds the port
    by class name; each such file's corpus is listed in `content::dialogue_files::CORPORA` and replayed by
    `suite::content_listeners::dialogue_files` (HudonDialogueFile, docs/hudon-dialogue-file.md; Tree Gnome Village's
    eleven files, docs/tree-gnome-village-dialogues.md).
  - `openFileArgs` (class, args, npc): as `openFile` (never a labeller), each argument read as `openArgs` reads one
    (an integer, a string, true/false, null, an NPC or an item), for a file whose constructor takes an `Int`
    (RoavarDialogueFile, docs/creature-of-fenkenstrain.md). Natively the same `content::dialogue_files::file`, an
    integer passed as its decimal text.
  - `iface` (op `open`, `close` or `button`; iface, button, slot, item): an InterfaceListener's registration found
    through the JVM's `InterfaceListeners` (`runOpen`, `runClose`, `run`), as the interface manager and the button
    packet reach it; natively `content::listener::interface_listener(class)` lists a port's `InterfaceListener`
    (`open`, `button`, `close`) and the replay reads the component id as the original does (once for open and close,
    twice for a button). The registry is a Kotlin object, so a registration made in one case persists into later
    cases in the JVM: do not write a case that expects it absent (DiceGameInterfaceListener, docs/death-plateau.md).

  A listener port may pass `overlay=HERE / 'stand-ins'` to `listener.main`, as a dialogue port does to
  `dialogue.main`: its files replace kit stand-ins of the same path in its build only and are recorded in its
  provenance (WizardKorvakDialogue's Player with a `pouchManager` field).

  A node is `["npc", i]` (the case's NPC), `["scenery", i]` (the case world's `scenery` entry `[id, x, y, z]`),
  `["item", i]` or `["player"]`. Every dialogue kit and dialogue-dsl action and world key stays available.

`ListenerKit` (listener.py) is the dialogue kit's `Kit` with these added, each recorded at its own path: a listener
port's provenance lists, as a dialogue port's does ("Per-port provenance" above), the kit and listener actions its cases
call, the kit and listener stand-ins its JVM initialised (or may have copied from) with the original text inserted into
them, every kit and listener helper, `listener.py` and `dialogue.py`.

The lookups are the harness's (unrecorded): the registry's own lookups, lowercasing, duplicate checks, locks, events
and movement are ported and checked by interaction-listeners-oracle. The destination lookup is
`getOverride(type, id, option) ?: (type, id) ?: (type, option lowercased)`, as `InteractionListeners.run` asks. The corpus establishes what the content does:
which registrations it makes in which order with which function objects, and what each handler does with its node.

**Lambda identity.** Kotlin makes a lambda that captures nothing once, for every instance of the class, and one that
reads a property of the class (FredChestListener's `OPEN`) again for each instance. The labels show it (a case that
defines the class twice). Natively a handler is `Handler::new(name, run)` or `Handler::capturing(name, run)`, `name`
the suffix of the Kotlin lambda's class (`defineListeners$1`, numbered in source order per method, a nested lambda
taking a number too); the recording host labels them as the JVM does.

### The native side

`world::content::listener`: the registration calls a port makes, one per InteractionListener member (`l::on`,
`l::on_ids`, `l::on_generic`, `l::on_use_with`, `l::on_use_with_ids`, `l::on_use_any_with`, `l::on_use_with_player`,
`l::on_equip`, `l::set_dest`, `l::set_dest_options`, `l::set_dest_ids`), the handler types (`On`, `Use`, `Dest`), the
node a handler receives (`Node::{Npc, Scenery, Item, Player}` with the original's casts) and `ListenerHost`:
`content::Host` (the shared services and the dialogue host) and `banker::BankHost` (ContentAPI `sendMessage`), plus
`listen` (one registration), the scenery reads, `replace_scenery`, `handle_autowalk_door`, `open_interface` and `open_dialogue`
(`dialogueInterpreter.open(key, args...)`; a node passed on as an Object is `Node::arg`, with no cast). Live,
`open_dialogue` of a key with no ported dialogue plugin is a dead end (below): refused by name, never the silent false
the empty registry would answer. A call no member answers is a
new `ListenerHost` member (recorded identically in `oracle/content-kit/listener.rs`, answered live in
`world/live/ported/listeners.rs` or refused by name), or, when only one port makes it, the port's own `Host`.

The replay (`oracle/content-kit/listener.rs`, `suite::content_listeners`) runs the corpus over the dialogue-dsl
recording host: `listen` records each registration as the stand-in does and keeps the handler, and the actions fire it.

### Live

`Live::install_ported_listeners` (world/live/ported/listeners.rs, at boot after `install_ported`) walks
`scan.contentInterfaces` and runs each live class's `define_listeners` and `define_destination_overrides` into the
world's InteractionListeners registry (`item_actions.listeners`, the registry every live listener uses: the original's
keys, lowercasing and duplicate checks), each function's value the port's handler and its class the Kotlin lambda's.
The registry's run paths do the rest (movement, the destination override, arrival, zones, locks, events); at arrival
`invoke_on`/`invoke_use` (world/live/items.rs) and the listener movement's override (world/live/talk.rs) hand a ported
function to `Live::ported_on`/`ported_use`/`ported_dest`, which run the handler with the whole world and send the
frames it queued. As in ClassScanner, a class that fails to register is logged ("Error loading content") and the scan
goes on. An NPC's own listener comes before NPCTalkListener's generic "talk-to", as in the original.

A destination override is evaluated once, when the walk is made (`listener_movement`); the original evaluates it at
each path search. That is the same answer for an override that does not depend on where the target stands (a fixed
tile, as SawmillListener's); an override that reads the target's position (MTAListeners' tile next to a moving NPC)
needs the per-search evaluation joined first, so such a port is not live until then.

The live scenarios (`tests/live_listeners/<name>.toml`, run by `listener_scenario` in live_world.rs): where the
character logs in, then steps that click an NPC's or a scenery's option (by its index in the definition) and wait for a
game message, an interface, an interface text or a scenery change.

### The recipe

As for a dialogue (above), with these differences: scaffold with the `listener` kind (it writes the registrations it
can read, with each lambda's name and source, and a refusing stub per handler; read the source: ids it cannot resolve
are TODOs, and a lambda that captures the instance must be made `Handler::capturing`); write cases that cover the
registration (swept), each handler on its node (swept), the options' case, an unregistered option and node, firing
before registration, a node of another kind and a second definition; replay with `suite::content_listeners`; set
`live: true` and add a `tests/live_listeners` scenario.

### Not in the kit yet

`onUseWithWildcard`, `defineInteraction` (interaction metadata and its scripts), `onDig` and `flagInstant` fail the
generator loudly (their stand-ins throw): a class that uses them needs the kit extended first. The deprecated
`on(option, type)` has no registration call yet. Live, a ground item node is refused by name. Option handler plugins
(`OptionHandler.newInstance` writing into definitions) have the dialogue kit's `registerOption` and `option` actions
for NPC definitions and, since Priest in Peril (docs/priest-in-peril.md), the `sceneryOption` action for scenery
definitions (natively `content::scenery_option_handler` over `SceneryRef`; live, `SceneryPlugin::Content` finds the
handler in the definition, world/live/ported/priest_in_peril_option_plugin.rs). Item and other definitions have no
shared layer yet.

## Two conventions in the tree

- **The kit** (this page): new content ports, dialogues first, go through `world/content` (the native module, checked
  against its own JVM corpus, registered by its `PORT`) and `world/live/ported` (the live world's answers and
  `Live::install_ported`). Use it for every new dialogue port.
- **`world/live/items/*`**: the earlier hand-written live bindings (cooking, smelting, smithing, crafting, fletching,
  herblore, milking, stalls, chests, the item-on-object and item-on-NPC listeners, ...). Each installs a library
  ported elsewhere (`world/cooking`, `world/smithing`, ...) with its own `install_*` call in `boot.rs`; most have a
  recording-host test rather than a JVM corpus (AGENTS.md says which). The kit does not cover them yet: change them as
  their own AGENTS.md bullets say, and do not move one into `world/content` without its own corpus.

## Other content

The scaffold's `generic` kind writes the native module (constants and the outside calls as a `Host` trait, not joined
to `content::Host`), the area registration and the doc stub only: no oracle, test, recording or live answers, or
registration. InteractionListener classes have the listener kit (above). Other option handlers and content the kits
do not cover have no shared oracle layer yet: write `oracle/<topic>/generate.py` from the closest existing corpus,
using the shared compiler (`oracle/login/generate.py`: `run`, `read`, `method`, `artifacts`, `SOURCES`) as every
generator does. The best models: `oracle/global-items2` (InteractionListener and option handler content with
HashMap-order and generator draws), `oracle/global-handlers` (registrations and option handlers), and the use-with
listeners of #16.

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
