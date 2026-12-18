# The Ancient Cavern (`world::ancient_cavern`)

Scope: the pinned `content/global/skill/slayer/dungeon/AncientCavern.java` (the MapZone and its anonymous
OptionHandler) with `WhirlpoolWarningDialogue.kt`: the whirlpool's "dive in" handler on scenery 25274 with its
`getDestination` and its dive `Pulse(1)`, the zone's `interact` (the log ride 25216 with its `Pulse(1)` and the
overlay's CloseEvent, the skeleton piles 25362 with `rummageSkeleton` and `removeSkeleton`'s `Pulse(200)`) and the
warning DialogueFile, which reads Otto's `barbtraining:pyreship` and saves `barbtraining:whirlpool`.

| original | here |
|---|---|
| the OptionHandler's `handle(player, node, option)` | `dive` |
| its `getDestination(mover, destination)` | `destination` (the mover's x) |
| `interact(e, target, option)` | `interact` (`handleLog`, `rummageSkeleton`: `handle_log`, `rummage`) |
| `removeSkeleton` and its `Pulse(200)` | `remove_skeleton`, `skeleton_pulse` |
| the dive's and the log ride's anonymous `Pulse(1)` | `Pulse::{Dive, Log}`, `pulse` |
| the log overlay's CloseEvent `close` | `overlay_closes` |
| WhirlpoolWarningDialogue `handle(componentID, buttonID)` | `warning` |
| every outside call | `Host` |

## The corpus

`oracle/ancient-cavern/generate.py` (`cargo xtask ancient-cavern-oracle`) compiles AncientCavern.java,
WhirlpoolWarningDialogue.kt, BarbarianTraining.kt, DialogueConst.kt, Pulse, Animation and CloseEvent unchanged
(Kotlin 1.8.20, JDK 11, ConstLib), each case in a class loader of its own; RandomFunction's `random(int)` and
`random(int, int)`, `Animator.Priority`, `Location.create` and `transform` are pinned text spliced into adapter
shells, with `RandomFunction.RANDOM` seeded per case. ContentAPI, the player (attributes, lifepoints, the
familiar manager, the interface manager, the lock, the impact handler, the inventory), the scenery, NPC,
`AgilityHandler.forceWalk`, the pulser and `SceneryBuilder` are recording adapters answered from declared state.
`fixtures/ancient-cavern` has 147 cases (init, the destination on both sides of x 2511, the dive with and
without a follower, with every pyre ship stage, warned or not, each lifepoint band, tick by tick; the warning
file's stages and both answers; the log ride tick by tick and its CloseEvent; the piles' rummage outcomes with a
full and a free pack, the skeleton's spawn and its pulse with the NPC active or not; ids the zone does not take);
`tests/ancient_cavern.rs` replays them.

## The live binding

`world/live/items/agility/ancient_cavern.rs` installs the class in `rs09-server --world` when the class scan names
it, over the agility binding's host (`AgilityHandler.forceWalk` is the agility port's):

- the OptionHandler is put on the whirlpool's definition ("option:dive in") and dispatched as
  `SceneryPlugin::AncientCavern` (live/global.rs); its `getDestination` is live/walk.rs's, from the mover's x;
- the zone's `interact` for the log and the piles is `content_zones::Decision::Cavern`: true, and its body runs
  with the whole world right after the scenery option (`Deferred::CavernInteract`); from an InteractionListeners
  arrival it is refused by name;
- the three pulses are world pulses among the agility binding's (`Kept::Cavern`): the dive's checks its player,
  the log ride's and the skeleton's check none (the skeleton's runs without its player, who may have left);
- WhirlpoolWarningDialogue is a native DialogueFile whose "Yes" runs the handler again.

Deviation of the binding, scoped to the live world: the log ride overlay's CloseEvent is not installed (the
overlay opens as any other; nothing in this world closes it during the ride but the ride itself, which sets
"canClose" first).

live_world `ancientcavern`: `cavernriver` (no pyre ship training, 99 Hitpoints) dives into the whirlpool from the
bank, lands at 2531,3446 with the three river lines and loses 12 lifepoints (12% of 99, rounded up);
`caverndiver` (training at 1) gets the warning, answers "Yes", lands in the cavern at 1763,5365,1 with the three
cavern lines and no hit, searches a skeleton pile (the rummage line and one outcome; a skeleton for the "object"
outcome), rides the log to 2532,3412 and saves `barbtraining:whirlpool`.

## Not ported

- The zone's borders and restrictions are the recorded zone claims (docs/live-world-zones.md), not this module.
- The skeletons (6103, 6106) are ordinary NPCs once spawned.

## Rules for changes

- Run `cargo xtask ancient-cavern-oracle --check` (JDK 11) and `cargo test -p rs09-server --test all
  suite::ancient_cavern::`; the live binding runs live_world's `ancientcavern` scenario. Preserve the 147 cases.
- Keep the original's quirks: the destination splits on the mover's x (2511 or less: 2511,3516, else 2512,3516),
  because MovementPulse calls `getDestination(mover, destination)` with the mover first; the dive reads the pyre
  stage (`>= 1`), the warning attribute and the lifepoints before the familiar check; the follower refusal and the
  warning both answer true without a lock; the dive locks for 30 ticks and force-walks 6 tiles south (animation,
  speed 10, no experience); its pulse opens overlay 115 at tick 4, at tick 7 resets the animator, closes the
  interface and the overlay and teleports (the cavern or the river bank, with their lines), and at tick 8 hits
  `ceil(hp x 0.12)` of the lifepoints read at the click (only without the training) and unlocks; the log ride
  removes "canClose", locks and disables impacts for 14 ticks, opens the overlay at count 1, sets the minimap state
  2 and removes the tabs at 3, teleports at 13 and ends at 14 (sets "canClose", unlocks, closes the interface and
  the overlay, restores the tabs, minimap state 0); `random(0, 2)` draws 0 or 1, so the rummage's "nothing" branch is never taken; a full pack drops the
  find; the loot is bones or mangled bones (2 in 3) or an ancient page (1 in 3); the skeleton removes the pile for
  200 ticks (then clears the skeleton if still active and puts the pile back) and attacks; 3 in 10 rummages hit `random(14)`; the warning's "Yes" saves the attribute, ends the
  file and runs the handler again.
