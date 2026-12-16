# Pest Control (`world::pest_control`)

Scope: the game library (below) and the reward side of the pinned
`content/minigame/pestcontrol/reward/**`: `PCRewardInterface` (component
267: `newInstance`, `handle`, `open`, `select`, `deselect`, `cacheReward`,
`clear`, `calculateExperience`, `getSkillCondition`, `getSkillXp`,
`confirm`, and the `Reward` enum with its constants' overrides and
`constructPack`) and `PCIslandOptionPlugin` (the "exchange" option of the
NPCs 3786, 3788, 3789 and 5956).

The game (`world::pest_control`, `npcs`, `objects`, `helper`): 
`PestControlActivityPlugin` (the three landers, their priority queues, the
activity pulse, `start`, `end`, `leave`, `death`, `register`,
`configure`, `start(player)`, `openLanderInterface`, `updateTime`,
`updatePlayerCount`, `getLeaveLocation`, `BoatType`),
`PestControlSession` (all of it), `PCPortalNPC`, `PCSquireNPC`, the seven
pests of `monsters/**` (`init`, `tick`, `onImpact`, `finalizeDeath`,
`commenceDeath`, `isAttackable`, `shouldPreventStacking`, `spawnNPCs`,
`heal`, `explode`, `teleport`, `getDestination`, the pulses they submit,
`TorcherSpell.getMaximumImpact`), `PCObjectHandler` (registrations,
the gangplanks, repairs, gates, turret towers, `getSecondDoor`),
`PCLanderZone`, `PCIslandZone`, `PestControlSquire`, `VoidSealPlugin` and
`PestControlHelper`'s constants and border checks. Every call outside
these bodies is a `Host` method, made in the original's order.

| original | here |
|---|---|
| PestControlActivityPlugin | `Activity`, `register`, `configure`, `activity_pulse`, `activity_start_game`, `end`, `restore_pulse`, `activity_leave`, `activity_start`, `open_lander_interface`, `update_time`, `update_player_count`, `activity_death`, `leave_location`, `Boat` |
| its `PriorityQueue<Player>` | `Queue`, `queue_add`, `queue_poll`, `queue_remove` (java.util.PriorityQueue's sift order; the comparator reads `pc_prior` at every comparison) |
| PestControlSession | `Session`, `session_update`, `send_message`, `send_string`, `add_zeal_gained`, `send_config`, `remove_portal_shield`, `start_game`, `add_npc` |
| PCPortalNPC, PCSquireNPC, monsters/** | `npcs` (`Fields`, `init`, `tick`, `on_impact`, `finalize_death`, `squire_attackable`, `prevents_stacking`, `portal_spawn_npcs`, `spinner_heal`, `spinner_explode`, `splatter_commence_death`, `splatter_explode`, `shifter_teleport`, `ravager_blow`, `pulse`) |
| PCObjectHandler, PCLanderZone, PCIslandZone, PestControlSquire, VoidSealPlugin | `objects` (`handle`, `second_door`, `lander_interact`, `lander_teleport`, `lander_leave`, `island_death`, `squire_option`, `void_seal`) |
| PestControlHelper | `helper` |

| original | here (`reward`) |
|---|---|
| `PCIslandOptionPlugin.newInstance` | `EXCHANGE_NPCS`, `INTERFACE` |
| `PCIslandOptionPlugin.handle` | `island_option` |
| `handle`, `open`, `select`, `deselect`, `cacheReward`, `clear`, `confirm` | the same names |
| `calculateExperience`, `getSkillCondition`, `getSkillXp`, `getCachedOption` | `calculate_experience`, `skill_condition`, `skill_xp`, `cached_option` |
| `Reward` (`forButton`, `getOption`, `getPoints`, `getName`, `getOptionString`, `isSkillReward`, `getHeader`) | `Reward` (`for_button`, `option`, `points`, `name`, `option_string`, `is_skill_reward`, `header`) |
| `checkRequirements`, `checkSkillRequirement`, `checkItemRequirement` (with the packs' and void items' overrides), `hasVoidSkills` | the same names |
| `constructPack` | `construct_pack` |

## Rules for changes

- Game library: run `cargo xtask pest-control-oracle --check` (JDK 11)
  and `cargo test -p rs09-server --test all suite::pest_control::`.
  Preserve the 42 cases. Keep the original's quirks: the waiting queue is
  a `java.util.PriorityQueue` (heap order is the order of every loop over
  it); `VoidSealPlugin` compares `Location.getRegionId()` (the copy's own
  id inside a game) with 10536, so the seal only works on the static
  island squares, while `death` reads `getRegion().getRegionId()` (the
  copied id); `PCPortalNPC.brawlers` is never filled, so case 6 always
  spawns brawlers; `end` pays only the players in the copy's chunks;
  `removePortalShield` with an index outside 0..3 sends a null message;
  the ravager's and splatter's blows read `Scenery` equality by value.

- Run `cargo xtask pest-control-reward-oracle --check` (JDK 11) and `cargo
  test -p rs09-server --test all suite::pest_control_reward::`. Preserve
  the 1,106 cases.
- Keep the original's quirks: every button from 34 to 86 is handled, so a
  charm's header (71 to 74) selects option 0 and throws
  (ArrayIndexOutOfBounds in `getPoints`; every button in the range is
  listed by some reward), and the mineral pack's header (47) is a button
  that selects option 0; the points check comes before the reward lookup's requirement
  and reads the points again; `confirm` reads the "pc-reward" attribute
  twice (`hasReward`, then `getReward`), checks inventory space only for
  item and charm rewards, takes the points before an item reward's
  requirement is checked again (a failed check keeps the points taken and
  sends no dialogue); `calculateExperience` multiplies the points by the
  experience per point as ints (wrapping) before the bonus double;
  `hasVoidSkills` reads current levels, `getSkillCondition` and
  `calculateExperience` static ones; a pack's draws stop adding once the
  build is used up, and every pack but the seed pack is given as notes.

## Evidence, and what it does not show

- `fixtures/pest-control/oracle.jsonl` (42 cases) is recorded by
  `oracle/pest-control/generate.py` (`cargo xtask pest-control-oracle`):
  the classes above compiled unchanged with javac (JDK 11), with
  Direction, MapDistance, Point and ClipMaskSupplier, over the recording
  world of `oracle/pest-control/adapters/oracle/W.java` (scope in the
  provenance). Each operation is compared by its result, its trace and a
  snapshot of the activities, sessions and NPC classes' fields.
  `tests/pest_control.rs` replays it over this module
  (`oracle/pest-control/native.rs`). Not established by it: the swing
  handlers' `canSwing` overrides, TorcherSpell's casting, path finding,
  combat, the real region copy and NPC list order, the dialogues and the
  bots.

- `fixtures/pest-control-reward/oracle.jsonl` (1,106 cases) is recorded by
  `oracle/pest-control-reward/generate.py` (`cargo xtask
  pest-control-reward-oracle`): PCRewardInterface, PCIslandOptionPlugin
  and Herbs compiled unchanged with javac (JDK 11) over recording adapters
  for Player, Skills, ActivityData, ItemDefinition, NPCDefinition,
  ComponentDefinition, ClassScanner, GroundItemManager and RandomFunction
  (scope in the provenance). `tests/pest_control_reward.rs` replays every
  case over this module, comparing each recorded call, the result and the
  points after every operation.
- Not established: the component's client side, item definitions and
  ground items in a world.

## Live world

`world/live/items/pest_control.rs` binds the module when the class scan
names PCIslandOptionPlugin (`install_pest_control_rewards`): its
newInstance puts the handler under "option:exchange" of the four NPCs
(run from the ported NPC option handlers, live/ported/npc_options.rs) and
ClassScanner.definePlugin(new PCRewardInterface()) sets component 267's
plugin (its buttons, live/buttons.rs). The pest points are the saved
ActivityData's; the "pc-reward" attribute (a Reward constant) is kept by
player beside the attributes (`ContentWorld::pc_rewards`),
"pc-reward:option" is an int attribute.

live_world `pcrewards`: `pcvoid` (Attack 70, 30 pest points) asks the Void
Knight 3789 to exchange, sees "Points: 30" on 267, chooses Attack for 10
points (button 49) and confirms (96): 2,828 Attack experience and the
dialogue's "Remaining Void Knight Commendation Points: 20".

## Not ported

- Live: the game library is not bound in `rs09-server --world` yet (only
  the rewards are).
- The dialogues (`SquireDialogue`, `SquireMagicDialougue`,
  `SquireTypeDialogue`, `OutpostSquireDialogue`, `VoidKnightDialogue`):
  the library opens SquireDialogue (3781) through its `Host`.
- The bots (`bots/**`, which need live bots: docs/bots.md) and
  `PestControlHelper.pclocations`; `helper`'s border checks are read only
  by the bots and have no corpus.
