# Pest Control (`world::pest_control`)

Scope so far: the reward side of the pinned
`content/minigame/pestcontrol/reward/**`: `PCRewardInterface` (component
267: `newInstance`, `handle`, `open`, `select`, `deselect`, `cacheReward`,
`clear`, `calculateExperience`, `getSkillCondition`, `getSkillXp`,
`confirm`, and the `Reward` enum with its constants' overrides and
`constructPack`) and `PCIslandOptionPlugin` (the "exchange" option of the
NPCs 3786, 3788, 3789 and 5956). The minigame itself is not ported yet
(see "Not ported").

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

- The minigame: `PestControlActivityPlugin` (the three landers, their
  priority queues and the activity pulse), `PestControlSession` (the
  dynamic region copy of 10536, barricades, portal shields, zeal, the
  end), `PCPortalNPC`, `PCSquireNPC`, the seven pests in `monsters/**`,
  `PCObjectHandler` (planks, barricade repair, gates, turret towers),
  `PCLanderZone`, `PCIslandZone`, `PestControlSquire`, `VoidSealPlugin`,
  `PestControlHelper`, the dialogues (`SquireDialogue`,
  `SquireMagicDialougue`, `SquireTypeDialogue`, `OutpostSquireDialogue`,
  `VoidKnightDialogue`) and the bots (`bots/**`, which need live bots:
  docs/bots.md).
