# Pyramid Plunder (`world::pyramid_plunder`)

Scope: the pinned `content/minigame/pyramidplunder` Kotlin: `PyramidPlunderMinigame` (every `defineListeners`
handler, its three anonymous pulses and its `runTask`s, the TickListener `tick`, the LogoutListener `logout`,
`join`), `PlunderUtils`, `PlunderData` (the shared state and its initialiser: the guardian mummy and the first
entrance) and `GuardianMummyDialogue`, with the leave-tomb DialogueFile defined inside the minigame, and
`content/region/desert/sophanem/dialogue/TarikDialogue.kt` (Tarik, NPC 4478, whose "Tumeken?" line sets the
saved "tarik-spoken-to" attribute that the pyramid's entrances check; without it no player could enter). Not ported:
`PyramidPlunderMummyNPC` and `PyramidPlunderSwarmNPC` (the attackers of the sarcophagus and the chest),
`PharaohSceptre`, `SimonScepterInteraction` and `RechargeSceptre` (the sceptre's teleports and recharge).

| original | here |
|---|---|
| `defineListeners`' `on` lines | `registrations()`, `Handler` (each with its Kotlin lambda name) |
| a handler's body | `handle` (the private `spear`, `pick_lock`, `entrance`, `urn_open`) |
| the anonymous pulses and `runTask` | `Pulse::{Spear, Lid, Entrance, Task}`, `Task`, `Pulse::pulse` |
| `tick()`, `logout(player)`, `join(player)` | `tick`, `logout`, `join` |
| PlunderUtils | the functions of the same names (`expel`, `load_next_room`, `roll_artifact`, ...) |
| PlunderData | `Data` (its HashMaps are `JavaMap`), `initial_entrance` |
| the leave-tomb DialogueFile | `leave_file` |
| GuardianMummyDialogue | `mummy_open`, `mummy_handle` |
| every outside call | `Host`, and `Talk` for the dialogue's lines |

## Rules for changes

- Run `cargo xtask pyramid-plunder-oracle --check` (JDK 11) and `cargo test -p rs09-server --test all
  suite::pyramid_plunder::`; the live binding runs live_world's `pyramidplunder` scenario. Preserve the 458 cases
  (2944 operations).
- Keep the original's quirks: PlunderData's `playerLocations` and `timeLeft` are `HashMap`s keyed by the player,
  so `tick` walks them in JDK HashMap order (bucket of the spread identity hash, insertion order within a bucket,
  a table that only grows); `decrementTimeRemaining` collects a player whose time is already at most 0, then
  still decrements and updates its overlay before the expulsions; the time starts at 500 ticks; the overlay
  varbits are 2375 (500 minus the time left), 2376 (11 + 10 x room) and 2377 (the room), each read through
  `getRoom` again; `resetOverlay` sends ResetInterface (opcode 149, the same frame as CloseInterface) for 428
  before closing the overlay; `resetObjectVarbits` clears varps 821 and 820 and the four door varbits only;
  the entrance switch compares `System.currentTimeMillis()` with the next switch every tick and draws the new
  entrance with Kotlin's `Array.random()` (ThreadLocalRandom); the doors of an unoccupied room are redrawn on
  `loadNextRoom`; RandomFunction's `random`, `random(a, b)` and `roll` draw the shared generator (`roll(1)`
  draws nothing); `rollUrnSuccess` is `random(level) > room x 4` (x 2 charmed); `rollArtifact`'s rates are
  `room x 2 x tier x 35 / 650` (gold) and `/ 250` (stone) against one `nextDouble`, then the artefact by
  `Array.random()`; the sceptre roll (1500, 1350, 1250, 1150, then 1000 by room) expels with the mummy's line
  and runs a two-tick task; the spear trap's pulse rolls 1 in 5 to pass (10 experience) and 1 in 20 to be hit
  (`random(1, 5)`, "Ouch!"), else animates again and goes on; the lid's push compares the Strength level read once at the click;
  "start-minigame" opens GuardianMummyDialogue (key 4476) until `/save:pp:mummy-spoken-to` is set by its
  "let's get on with it" branch, then joins; a sarcophagus or chest without a room expels; the last room's
  door says it is the final room; `logout` moves a playing player outside by setting the location (no
  teleport) and forgets it; npcl and playerl lines go through the dialogue splitter of the host.

## Evidence, and what it does not show

- `fixtures/pyramid-plunder/oracle.jsonl` (458 cases, 2944 operations) is recorded by
  `oracle/pyramid-plunder/generate.py` (`cargo xtask pyramid-plunder-oracle`): the Kotlin above with Pulse,
  IntType, FacialExpression, TickListener, LogoutListener, ContentInterface and DialogueConst compiled unchanged
  (Kotlin 1.8.20, JDK 11) over recording adapters (ContentAPI with `runTask`'s original body, the Player with a
  declared identity hash, its skills, walking queue, pulse manager, interface manager, packet dispatch and
  dialogue interpreter, Scenery with its definition's varbit, NPC, the two attacker classes, DialogueFile,
  DialoguePlugin and RandomFunction answered from declared draws); Kotlin's `Random.Default` is ThreadLocalRandom
  seeded per case. The driver runs every handler, the tick and logout members, `join`, the dialogue key, the
  open file's and plugin's `handle` and the pending pulses once per "pulses" op. The cases: the registrations and unregistered options; the spear trap from each side, its rolls (pass, hit, go on),
  an animation without a duration and a second action replacing its pulse; the urns' success roll (level 0,
  around room x 4 and x 2), every artefact band of each tier in each room and an urn without a varbit; the
  sarcophagus (the sceptre, expulsion while pushing or before the reward); the chest; the tomb doors (an occupied
  next room, a logout before the lock gives); leaving; the pyramid's entrances; the mummy, `join` and every
  dialogue path; Tarik's three first answers to the end (the attribute at "Tumeken?"), a press after the end, an
  unknown button, a reopen, and the entrance searched after Tarik was heard out or cut off one line before or
  after "Tumeken?"; ticks across the time limit with several players (HashMap order), the overlay and the entrance
  switch; logout. `tests/pyramid_plunder.rs` replays every case over this module.
- What it does not establish (`scope` in the provenance): the option dispatch, the pulse runner, the dialogue
  interpreter, combat, NPCs, teleports, varbits, the overlay, poison or experience in a world.

## Live world

`world/live/items/pyramid_plunder.rs`: the handlers are `PlunderFn` entries of the InteractionListeners
registry (installed when the class scan names the class), dispatched by `items.rs`'s `invoke_on`; the pulses
and tasks run on the player's pulse manager with their bodies in live/host.rs's chain (stopped at logout and
by the manager, no `stop()` override); `tick` is a content tick listener after CropCircleController (the scan's
`listeners.tick` order) and `logout` a world logout listener by class name. PlunderData's initialiser runs at
install: the guardian mummy (4476) is constructed at 1968,4428,2 with `isNeverWalks` and `init()`, and the
first entrance drawn. GuardianMummyDialogue and TarikDialogue are native DialoguePlugins (keys 4476 and 4478,
initialised in scan.initializable order) and the leave-tomb file a native DialogueFile. The host: the player's location and levels, the walking queue, the face mask, the
interface manager (overlay 428 and the ResetInterface frame), varps and varbits, ContentAPI `teleport`, the
scenery definitions' varbit, ContentAPI over the live binding (messages, the Boolean attributes, the inventory,
`addItemOrDrop`, the animator, the lock, experience), the interpreter's `sendDialogue`, the impact handler's
manual hit with the hurt audio, poison, the scenery animation flag, `Repository.sendNews`, the shared
generator for RandomFunction and the world's ThreadLocalRandom for Kotlin's `Array.random()`.

Named deviations: the "pyramid-entrance" attribute (a Location, which the live attribute binding does not
hold) is kept in the binding's state per player and dropped when the player leaves the world (the original's
is not saved either); PlunderData's maps are keyed by the player's node index in place of its identity hash
code (which no run repeats), so their order is the JDK's for those keys. Refused by name: the 1 in 25
`PyramidPlunderMummyNPC` (sarcophagus) and `PyramidPlunderSwarmNPC` (chest) spawns fail the handler's task
with "not ported in the live world" and the rest of that task does not run.

live_world `pyramidplunder`: first `pptarik`, a new player outside the pyramid, searches the north entrance
(cache location 16543 at 3288,2799) and is refused ("find out more about this place"), talks to Tarik through
"Do you know anything about this pyramid?" to his last line, then searches the same entrance again and is put
inside (the guardian's room or an empty one, as the current entrance decides). Then `ppthief` (Thieving 99) uses "Start-minigame" on the guardian mummy, goes through
GuardianMummyDialogue to "I know what I'm doing", joins (room 1's entrance), searches an urn past the spear
trap (moved there with `::tele`; looted with experience and an artefact, or bitten, by the shared generator)
and leaves through the tomb door's dialogue to 3288,2802. The explorer target
`crates/headless/explore/tarik-dialogue.toml` walks Tarik's three branches. No check covers the traps, the chest, the
sarcophagus, the doors between rooms, which entrance is the current one, the time limit or the overlay's varbits.

## Not ported

PyramidPlunderMummyNPC and PyramidPlunderSwarmNPC (refused when rolled, above); PharaohSceptre,
SimonScepterInteraction and RechargeSceptre (the sceptre item keeps no operate or teleport handler).
