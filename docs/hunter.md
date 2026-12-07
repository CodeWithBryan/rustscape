# Hunter (`world::hunter`)

Scope: the pinned `content/global/skill/hunter` trap framework: `Traps`,
`TrapSetting` with `MagicBoxSetting`, `DeadfallSetting` and
`NetTrapSetting`, `TrapNode` with `BoxTrapNode` and `NetTrapNode`,
`TrapWrapper`, `TrapHook`, `HunterManager`, `HunterGear`,
`TrapCreatePulse`, `TrapDismantlePulse`, `HunterNPC`, `HunterPlugin`'s
option handler and its `HuntingItemUseWithHandler` (bait and a lit torch
used on a set trap). Butterfly and impling netting (`bnet`), the impling
jars, `HunterNetPlugin`, `HunterItemPlugin`, pitfalls, falconry (`FalconryActivityPlugin`) and tracking are not
ported (see "Not ported").

## Rules for changes

Read this section before changing this area: it lists the checks to run and
what must be preserved.

- For the trap framework (world/hunter) run `cargo test -p rs09-server
  --test all suite::hunter::` and `cargo xtask hunter-oracle --check` with
  Python/JDK 11 (oracle/hunter, CI fragment oracle/ci.d/hunter.toml).
  Preserve the 108 cases of fixtures/hunter; add cases at the end of
  oracle/hunter/cases.py. Every call the original makes outside these
  classes is a required `hunter::Host` method in the original order; never
  add a default or answer one inside the library.
- Keep the original's quirks: `TrapCreatePulse`'s constructor runs
  `checkRequirements` and `start()` runs it again (a refusal's message is
  sent twice); `HunterGear`'s `contained` counter is not reset between gear
  sets; `TrapDismantlePulse` sets `busyTicks` to the world tick plus the
  wrapper's absolute tick; the catch pulse asks `getTransformId` twice;
  `NetTrapSetting.handleCatch` sets the failed object at counter 3 even on a
  success; the imp teleport's `getLocation() != teleportLocation` is a
  reference comparison and always true; a grenwall's note is sent before
  its Summoning check; `HunterNPC.getMovementDestination` draws
  `random(170)` before anything else and falls back to NPC's own
  destination (`npc_hunter_destination` answers `None` there);
  `HuntingItemUseWithHandler.handle` refuses the trap's owner ("This
  isn't your trap!", its `isOwner` test is not negated) and fails with a
  NullPointerException on another player's trap (`use_with_trap`).
- For the live binding (world/live/items/hunter.rs and its hooks in
  npc.rs, npc_walk.rs, npc_death.rs, live/regions.rs, live/npcs.rs,
  live/walk.rs, live/host.rs, live/scenery.rs, live/global.rs, live/items.rs)
  run `RS09_LIVE_SCENARIOS=hunter cargo test --release -p rs09-server
  --test live_world -- --nocapture` (under `flock /tmp/live_world.lock`
  on a shared machine). The binding has no JVM corpus; keep the
  deviations listed under "Live world" named in this doc and in
  docs/live-world.md.

## Evidence, and what it does not show

- `fixtures/hunter/oracle.jsonl` (108 cases, 1,108 operations, 4,644
  trace rows) is recorded from the unmodified sources compiled with Kotlin
  1.8.20/JDK 11 (`oracle/hunter/generate.py`, `cargo xtask hunter-oracle`),
  and `suite::hunter::` replays every case over this module
  (`oracle/hunter/native.rs`) and compares each result and each recorded
  call in order. The cases cover the trap table (`Traps`, settings, nodes,
  `forNode`, `getNode`), the trap limits by level, the gear chance, laying
  a bird snare (requirements, the ground item, the scenery, the pulse's
  durations), the tick hook's time-up, logout, dismantling (ownership,
  inventory space), smoking and baiting, the catch rolls with success and
  failure, uncatchable NPCs, `getMovementDestination`'s draws, `handleDrops`
  and the imp rolls; box traps (a ferret's catch and failure, the
  Summoning levels of `BoxTrapNode`, the grenwall's note, bait and smoke,
  the collapse) and net traps on a young tree (the net on the player's
  side, a swamp lizard's catch and failure with `NetTrapSetting`'s
  `handleCatch`, the missing net or rope, the four sides, the collapse
  and logout); `HuntingItemUseWithHandler`'s ids and `handle` (compiled
  from the unmodified HunterPlugin.java): bait, a torch and a coin on a box
  trap by its owner and under another name, after logout, on a plain trap
  object without a manager, with one and under a name whose hash is the
  default uid.
- What the corpus does not establish (see `scope` in
  `fixtures/hunter/provenance.json`): the player, NPC, scenery, ground item,
  region, world and definition services are recording adapters answered
  from declared case state. The driver calls the traps, the manager, the
  pulses and HunterNPC's overrides itself; no pulse runner, option
  dispatch, NPC walking or live world is run.
- The live world's `hunter` scenario (`snareman`, Hunter 99, the world in
  dev mode) lays a bird snare in the Feldip crimson swift area, waits for a
  crimson swift (5073) to walk into it (picking up and relaying a snare that
  falls over), checks it and asserts 34 Hunter experience, 8 red feathers
  (10088), raw bird meat (9978), bones (526) and the snare back. Its
  `boxman` part lays a box trap among the Piscatoris ferrets (5081) and
  checks the shaking box (19189) for the ferret (10092), the box and 100
  experience; its `netman` part sets the young tree (19679) at 3538,3445
  by the Canifis swamp lizards (5117) with a small fishing net and a rope,
  sees the bent tree and the net, and checks the caught trap (19675) for
  the net, the rope, a swamp lizard (10149), 152 experience and the young
  tree back. No live check asserts a failed catch, a trap limit, a
  requirement refusal, the dismantle of an unsprung trap, another
  player's trap, or logout. Its `baitman` part uses a banana and a lit
  torch on the player's own box trap in Lumbridge and sees "This isn't
  your trap!" with both kept (HuntingItemUseWithHandler).

## Live world

`world/live/items/hunter.rs` installs HunterPlugin at boot when the class
scan names it: "option:lay"/"activate" on the item traps, "set-trap" on the
object traps, "dismantle"/"deactivate" on the fail ids, "deactivate",
"dismantle" and "investigate" on the set traps, "check" and "retrieve" on
the caught traps and the net trap ids, as `newInstance` puts them on the
definitions. HunterManager is run as the login and logout listener the
scan lists. TrapCreatePulse and TrapDismantlePulse run as content pulses of
the player's pulse manager (their `stop()` resets the animation); the catch
pulses GameWorld.Pulser holds run once a tick. HunterNPC's `updateLocation`
runs from the zone monitor's `updateLocation` of every NPC whose id `Traps`
lists, its `getMovementDestination` from the NPC's walk (`walk_next`), and
its `handleDrops` withholds the drops of a caught NPC in `NPC.finalizeDeath`.
HuntingItemUseWithHandler is use-with handler 20 (`items/hunter.rs`
`USE_HANDLER`), keyed by every trap's set-trap ids (OBJECT_TYPE) with the
bait ids and the lit torch allowed; it has no `getDestination`, so the
player walks to the trap first.

Deviations, by name:

- HunterManager's tick hook runs right after the player's walking call
  returns (with the whole world), not inside `Entity.tick`'s dispatch
  before the walking queue moves.
- The catch pulses run after the world runner's other pulses, before the
  content tick listeners.
- `playAudio` at the trap's location is sent to the player as a plain synth
  sound, without the positioned radius.
- `HunterNPC.getMovementDestination` reads the trap owners' static Hunter
  and Summoning levels and worn hunter gear from a snapshot taken right
  before the NPC's tick (the NPC walks over the walking host, which has no
  player skills or equipment); nothing changes them in between.
- A ground item trap's "lay" is not reachable: ground items' option
  dispatch answers only PickupPlugin here.
- `Entity.faceLocation` of an NPC (`DeadfallSetting.canCatch`), the magic
  box's positioned graphic and HunterNPC's imp teleport are refused by name
  if reached; no bird snare reaches them.

## Not ported

HunterNetPlugin ("catch" on butterflies and implings), the butterfly and
impling nets (`bnet`), the impling jars and HunterItemPlugin ("release",
"loot"), FalconryActivityPlugin, pitfalls (`pitfall`), tracking (`tracking`) and
`ImpBoxListener`. Rabbit snares, deadfalls and imp boxes are in the
library and its corpus, and their option handlers are installed, but no
live scenario plays them. A successful bait or smoke (`TrapWrapper.bait`,
`smoke`) is not reachable through HuntingItemUseWithHandler in the
original (the owner is refused, anyone else fails), so only the corpus
drives them.
