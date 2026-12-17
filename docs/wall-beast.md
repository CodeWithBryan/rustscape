# Lumbridge Swamp Caves wall beasts (`world::wall_beast`)

Scope: the pinned `content/region/misthalin/lumbridge/handlers/WallBeastBehavior.kt`,
both of its classes: `WallBeastBehavior` (the hole in the wall, 2058, and the wall
beast, 7823) and `WallBeastNTrigger` (a MapArea of seven single tiles below the
holes, with its companion's `findNearestNPC` and `isHelmetInEquipment`).

| original | here |
|---|---|
| `WallBeastBehavior.onCreation`, `onDeathFinished` | `on_creation`, `on_death_finished` |
| `WallBeastNTrigger.defineAreaBorders` | `BORDERS` |
| `WallBeastNTrigger.areaEnter` | `area_enter` |
| its two `queueScript` lambdas (`$areaEnter$1`, the hole's; `$areaEnter$2`, the player's) | `run` over `Script` (`Side::Beast`, `Side::Player`) |
| `findNearestNPC`, `isHelmetInEquipment` | `find_nearest_npc`, `is_helmet_in_equipment` |

## Rules for changes

- Run `cargo xtask wall-beast-oracle --check` (JDK 11) and `cargo test -p
  rs09-server --test all suite::wall_beast::`; the live binding runs
  live_world's `wallbeast` scenario (and the full live_world when the
  binding or a library it reaches changes). Preserve the 52 cases (135
  operations).
- Keep the original's order and quirks: `areaEnter` acts only for a player;
  `findNearestNPC` filters `Repository.npcs` by id in slot order and sorts
  with `(distance(a) - distance(b)).toInt()` through JDK 11's TimSort
  (`world::java_sort`): holes within a tile of each other rank equal, the
  comparator is not transitive and a large enough repository can throw
  "Comparison method violates its general contract!" (the corpus holds such
  a case); a single match is not compared; a null location throws (Kotlin's
  parameter checks) at the comparison, at `findNearestNPC`'s entry or at
  `face`, after the lock and the stopped walk. Then lock 2, `stopWalk`,
  `stop()` of the current pulse only when it is a MovementPulse, face the
  hole, and queue the hole's script before the player's, both STRONG with
  delay 2. The helmet check is the five ids in order, short-circuited, and
  each script stage checks it again. Hole: stage 0 animates 1805 (helmet)
  or 1806 and delays 1; stage 1 transforms to 7823 for 300 ticks (helmet)
  or animates 1807 and delays 4; stage 2 animates 1808; any other stage
  stops. Player: stage 0 stops with a helmet, else locks 5 and delays 1;
  stage 1 animates 1810 and delays 4; stage 2 draws Kotlin's
  `(13..18).random()` before the NORMAL impact and animates 1811.

## Evidence, and what it does not show

- `fixtures/wall-beast/oracle.jsonl` (52 cases, 135 operations) is recorded
  by `oracle/wall-beast/generate.py` (`cargo xtask wall-beast-oracle`):
  WallBeastBehavior.kt and ContentInterface.kt compiled unchanged over
  recording adapters (ContentAPI's lock, stopWalk, face, queueScript,
  animate, delayScript, stopExecuting, transformNpc, impact and
  inEquipment, MapArea, NPCBehavior, the NPC's fields and reTransform, the
  pulse manager's current pulse, Repository.npcs, ZoneBorders) with the
  original `Location.getDistance`, and a shadowed
  `JDK8PlatformImplementations` answering Kotlin's `Random.Default` from the
  case's declared draws. `tests/wall_beast.rs` replays every case over this
  module, the comparator's `location` reads included. The cases: the
  behaviour's ids, hooks and borders; each helmet, none and two; the
  nearest hole from every tile, ties within a tile in two repository
  orders, a repeated entry, far and wrapping coordinates, null locations
  among one and two holes, and TimSort over 20 to 300 holes (one throwing
  the contract violation); `areaEnter` for an NPC, with no hole, only a
  wall beast, a null player or hole location, each current pulse and every
  tile; both lambdas at every stage with and without a helmet, each hit
  from 13 to 18, and two players queued at once.
- What it does not establish (`scope` in the provenance): the zone entry,
  the script queues' timing, `NPC.transform` and the hit in a world.

## Live world

`world/live/wall_beast.rs`: `install_wall_beast` registers the MapArea zone
`WallBeastNTriggerMapArea` (at its place in the class scan; ClassScanner's
MapArea branch: `areaEnter`, then `MapZone.enter`) over the seven tiles.
The player's lambda is a `Queued::WallBeast` on the player's script queue;
the hole's runs on the NPC's own queue, whose `preMovement` runs from the
NPC's tick when the kernel reaches `Entity.tick` (live/npcs.rs, only for
these ids: the live world runs no other NPC script queue). `onCreation`
(walk radius 0, never walks) runs before a hole's first tick, as the
start-up's NPC init knows only the default behaviour; `onDeathFinished`
(`reTransform`) is the live behaviour's hook (live/combat/behaviour.rs).
`transformNpc(npc, 7823, 300)` transforms the NPC and submits a world
pulse of 300 ticks whose body is `reTransform`. The hit is
`ImpactHandler.manualHit` with the hurt audio; the draw is the thread-local
generator (Kotlin's `Random.Default`).

live_world `wallbeast`: `beastbare` (40 hitpoints) walks onto the tile
below the hole at (3162, 9574) and is hit for 13 to 18; `beasthelm` (a
spiny helmet) walks onto the same tile, is not hit and sees the hole turn
into the wall beast (7823). Both carry a lit bullseye lantern (4550): the
caves are a DarkZone, whose darkness overlay is refused live, and the
monitor stops at the first refused zone, so without a light source that
opens no overlay the trigger zone is never entered (the dark zone comes
first in the region's zone list).

## Not ported

`LumbridgeDungeon` (its `WallBeastNPC`) carries no `@Initializable` and is
loaded by no scanned class (docs/slayer-entrances.md): the original never
loads it. The wall beast's combat is the generic NPC combat.
