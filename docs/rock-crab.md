# Rock crabs (`world::rock_crab`)

Scope: the pinned `content/region/fremennik/rellekka/handlers/RockCrabNPC.java`
(114 lines): the class's `AGGRO_BEHAVIOR` (`ignoreCombatLevelDifference`,
`canSelectTarget`), both constructors with `getIds` and `construct`,
`onAttack`, `handleTickActions` and `sendImpact`.

| original | here |
|---|---|
| `getIds()` | `IDS` |
| the private `aggressor` and `target` fields | `Crab` |
| `RockCrabNPC(id, location)` | `construct` |
| `AGGRO_BEHAVIOR.ignoreCombatLevelDifference`, `canSelectTarget` | `ignore_combat_level_difference`, `can_select_target` |
| `onAttack(target)` | `on_attack` |
| `handleTickActions()` after `super` | `tick_actions` |
| `sendImpact(state)` | `send_impact` |
| `Location.getDistance`, `withinDistance` | `distance`, `within_distance` |

## Rules for changes

- Run `cargo xtask rock-crab-oracle --check` (JDK 11) and `cargo test -p
  rs09-server --test all suite::rock_crab::`. Preserve the 92 cases.
- Keep the original's quirks: `onAttack` transforms only while the id is
  the original (to the original id minus one), so a second attack does not
  transform again; `handleTickActions` reads the target's location while
  aggressor and out of combat, so a null target throws there
  (NullPointerException), and `isInvisible` alone re-transforms an NPC that
  was never an aggressor; the leash is `getDistance > 12` (Euclidean, as a
  double); `canSelectTarget` asks the base first and then
  `withinDistance(target, 3)` (Euclidean, same plane); `sendImpact` zeroes a
  hit of 3 or more unless `random(30)` draws 5, and then, separately, a hit
  of exactly 2 on another draw.
- In the live world, a crab with no start-up aggressive handler keeps the
  constructor's `AggressiveHandler(this, AGGRO_BEHAVIOR)`: NPC.init's
  `setDefaultBehavior` replaces it only for an aggressive NPC with a
  combat level above 0, which the rocks (1266, 1268) are not. Keep the
  start-up handler where it exists ("have the default" in the boot log).
  Such a crab also gets a start-up handler object (`rock_crab_kept`): the
  NPC tick's return to spawn calls `setPauseTicks` on it, and without one
  every tick of a crab led far from its spawn failed with Null. The live
  NPC tick binds `setPauseTicks` itself (`GameWorld.getTicks() + ticks` on
  the start-up handler, super::npcs): the start-up store answers no ticks.

## Evidence, and what it does not show

- `fixtures/rock-crab/oracle.jsonl` (92 cases) is recorded by
  `oracle/rock-crab/generate.py` (`cargo xtask rock-crab-oracle`): the
  class compiled unchanged with javac (JDK 11) over recording adapters for
  Entity, NPC, AbstractNPC, AggressiveBehavior's base `canSelectTarget` (a
  declared answer), AggressiveHandler, BattleState and RandomFunction;
  Location's `getDistance` and `withinDistance` are transcribed from
  Location.kt (scope in the provenance). `tests/rock_crab.rs` replays every
  case over this module, comparing each recorded call and the private
  fields after every operation.
- Not established by the corpus: NPC.init's `setDefaultBehavior`, combat,
  the aggression tick and the transform's definition change in a world.

## Live world

`world/live/rock_crab.rs` binds the module when the class scan names
RockCrabNPC (`install_rock_crab`, logged as "[RockCrabNPC] N crabs keep
AGGRO_BEHAVIOR, M have the default"): `CrabAggression` is the crabs'
aggressive behaviour (combat/behaviour.rs `live_ai`), `onAttack` runs from
the attack hook (subclasses.rs), `handleTickActions` right after the
kernel's NPC tick (npcs.rs, where the blast furnace foreman's runs), and
`sendImpact` from the attacker's impact (combat/host.rs). `NPC.transform`
and `reTransform` are runtime_npcs.rs's. A target that logged out is read
at its last seen location (the original keeps the Player object).

live_world `rockcrab`: `crabber` (combat 10, `allow_admin_aggression`)
stands next to a rock north of Rellekka; the rock attacks and is seen as a
rock crab (the TypeSwap mask to 1265 or 1267); `crabber` hits it for
combat experience, walks 22 tiles south, and the crab, out of combat and
more than 12 tiles from its target, becomes a rock again (seen when
`crabber` walks back into view: the client gets no masks out of view).

## Not ported

- Nothing of the class itself. The crab's chase and its combat are the
  shared NPC combat's (docs/combat-pulse.md).
