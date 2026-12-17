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
  Preserve the 43 cases. Keep the original's quirks: the waiting queue is
  a `java.util.PriorityQueue` (heap order is the order of every loop over
  it); `VoidSealPlugin` compares `Location.getRegionId()` (the copy's own
  id inside a game) with 10536, so the seal only works on the static
  island squares, while `death` reads `getRegion().getRegionId()` (the
  copied id); `PCPortalNPC.brawlers` is never filled, so case 6 always
  spawns brawlers; `end` pays only the players in the copy's chunks;
  `removePortalShield` with an index outside 0..3 sends a null message;
  the ravager's and splatter's blows read `Scenery` equality by value;
  `onImpact` reads the state's hits for the zeal after `super.onImpact`
  (`Host::super_on_impact` answers them; a dead victim's are neutralised
  there; case "impact read after super").
- `World::npc_index` keeps the class lookup O(1): the live host asks it
  for every NPC it ticks, impacts or kills, whatever the number of games
  run. Add NPCs only through `npcs::construct`.
- Live binding (`live/items/pest_control_game.rs`): run live_world
  `pestcontrol` (opt-in, `RS09_LIVE_SCENARIOS=pestcontrol`) and
  `pcrewards`. Keep a refusal or skip for each part above that is not
  bound; do not lower MIN_TEAM_SIZE for tests.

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

- `fixtures/pest-control/oracle.jsonl` (43 cases) is recorded by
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

live_world `pestcontrol` (opt-in, a game takes minutes; not in the
default run): five players (MIN_TEAM_SIZE, no dev override; 99 melee
stats, an abyssal whip and auto retaliate off each) cross the novice
gangplank 14315 and see overlay 407 with "Players Ready: 5"; the lander
leaves at the activity's 500th tick and the team lands on the copy of
10536 (overlay 408). pcthree opens the south gate, four walk out and
pcthree closes it behind them (the original's defilers, torchers and
shifters attack the squire whenever they are out of combat, so the gates
are what keeps the Void Knight alive); the four take each portal in the
order its shield drops ("The <colour>, ... portal shield has dropped!",
all four checked), killing the spinners near it first (each heals its
portal by a tenth of its lifepoints), while pcfive guards the
knight; the game ends in a win: each is back at (2657, 2639) with
SquireDialogue's "Congratulations! You managed to destroy all the
portals! We've awarded you two Void Knight Commendation points." and
coins, a multiple of 10. The game's outcome depends on the pests' random
spawns and the team's damage; a loss shows as "The Void Knight was
killed" and fails the scenario.

The game's binding is `world/live/items/pest_control_game.rs`
(`install_pest_control_game`, run at boot after the class scan names
PestControlActivityPlugin; the novice activity registers the other
two): the three activities' pulses on the world
pulser, the activity zones (region 10536 and each session's copy, made
with `DynamicRegion.create`), PCLanderZone on the landers' borders,
PCIslandZone on 10537, PCObjectHandler on the scenery definitions'
handlers (`SceneryPlugin::PestControl`), PCPortalNPC, PCSquireNPC and the
seven pests as runtime NPCs whose overrides are reached by node (tick,
onImpact, finalizeDeath, commenceDeath, isAttackable), PestControlSquire
on NPC 3781 and SquireDialogue (3781, 3790). Pest movement goes through
`world::player_walk::content_motion` (a `MovementPulse` with the class's
path finder).

The NPCs `NPC.create` makes here are transient (`Live::npc_new_transient`)
and held in `PcWorld.kept`. `Live::pc_reclaim` (every tick, before
`reclaim_transient_npcs`) lets go of a cleared one that no pending pulse
of the package names and that is not the squire or a portal of a running
session (active and still in its activity's `sessions`; an island left
empty is dropped from that list with `active` still set); its class
fields, index entry and session go with it.

Dialogue explorer: `crates/headless/explore/pest-control.toml` (SquireDialogue on
3790 and 3781; 2 targets, 7 paths, all ok): `RS09_EXPLORE=pest-control cargo test -p
rs09-headless --test dialogue_explorer -- --nocapture`.

## Not ported

- Live, each refused or skipped by name where it is reached: the
  landers' test bots (`PvMBotsBuilder.createPestControlTestBot`: the
  bots package is not ported, a skip is logged and the player boards);
  VoidSealPlugin's "rub" and "operate" (no item handler installed: a
  seal's default handling stays, a skip is logged; `replace_item`
  refuses); PCTorcherNPC's TorcherSpell as the autocast spell (skipped:
  a torcher keeps its magic style without one);
  `shouldPreventStacking` (the live movement asks no NPC class);
  `PulseManager.cancelDeathTask` of a player dying at the game's end
  (refused). PCLanderZone's `interact` (the exit ladders 14314, 25629,
  25630) stays refused by the content zones' claims.
- SquireDialogue has no JVM corpus of its own; its bodies follow the
  pinned source. The other dialogues (`SquireMagicDialougue`,
  `SquireTypeDialogue`, `OutpostSquireDialogue`, `VoidKnightDialogue`)
  are not ported.
- The bots (`bots/**`, which need live bots: docs/bots.md) and
  `PestControlHelper.pclocations`; `helper`'s border checks are read only
  by the bots and have no corpus.
