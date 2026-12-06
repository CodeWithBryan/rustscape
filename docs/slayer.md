# Slayer (`world::slayer`, `world/live/slayer.rs`)

Scope: the pinned `content/global/skill/slayer` package's manager, flags and
data: `SlayerFlags`, `SlayerManager` (its login listener, its save and parse
hooks and its `NPCKilled` hook), `SlayerUtils` (task generation and
assignment, `pluralise`, `hasBroadWeaponEquipped`), `Master` and `Tasks`;
and its combat members (`combat`): `SlayerEquipmentFlags`, `BansheeNPC`,
`GargoyleNPC` with its `RockHammerHandler`, `KuraskNPC`,
`DesertLizardPlugin` (`DezertLizardNPC`, `IcecoolerPlugin`),
`TurothBehavior` and `RockSlug`.

| original | here |
|---|---|
| `Tasks` (93 constants, ordinal bound) and `Tasks.forId` | `data::TASKS`, `Task`, `Task::for_id` |
| `Master` (6 constants), `Master.forId`, `hasRequirements`, `hasSameTask` | `data::MASTERS`, `Master`, `manager::has_requirements`, `manager::has_same_task` |
| `SlayerFlags` | `flags::Flags` (Java `Int` arithmetic: wrapping, masked shifts) |
| `SlayerManager` (`savePlayer`, `parsePlayer`, `process`, `generate`, the task accessors) | `manager::Manager` |
| `SlayerUtils.generate`, `canBeAssigned`, `assign`, `pluralise`, `hasBroadWeaponEquipped` | `manager::generate`, `can_be_assigned`, `assign`, `pluralise`, `has_broad_weapon_equipped` |
| `SlayerEquipmentFlags` (`updateFlags`, `has*`, `getDamAccBonus`, `isSlayerEq`) | `combat::update_flags`, `has_flag`, `dam_acc_bonus`, `is_slayer_equipment` |
| the slayer NPC classes' bodies (the table in `combat`'s module comment) | `combat::banshee_impact`, `banshee_on_impact`, `gargoyle_check_impact`, `rock_hammer`, `kurask_check_impact`, `turoth_before_damage`, `rockslug_before_damage`, `rockslug_tick`, `salt`, `lizard_check_impact`, `ice_cooler` |

Every call the original makes outside these classes is a method of
`slayer::Host` with no default, called in the original's order;
`Host::instance` marks each `SlayerManager.getInstance(player)` (the
manager itself is the caller's argument).

## Evidence, and what it does not show

- `fixtures/slayer/oracle.jsonl` (414 cases, 3,636 operations, 123 of them throws) is
  recorded from the unmodified `SlayerFlags.kt`, `SlayerManager.kt`,
  `SlayerUtils.kt`, `Master.java`, `Tasks.java`, `Quests.kt`,
  `SlayerEquipmentFlags.kt`, `BansheeNPC.java`, `GargoyleNPC.java`,
  `KuraskNPC.java`, `DesertLizardPlugin.java`, `RockSlug.kt`,
  `TurothBehavior.kt` and `core/api/EquipmentSlot.kt`, compiled
  with Kotlin 1.8.20/JDK 11 over recording adapters
  (`oracle/slayer/generate.py`, `cargo xtask slayer-oracle`; CI:
  `oracle/ci.d/slayer.toml`). `cargo test -p rs09-server --test all
  suite::slayer::` replays every case over this module and compares each
  result and each recorded call in order.
- The cases cover the two tables and both `forId`s; every flag member,
  out-of-range writes and bad ordinals; the login listener; `savePlayer`'s
  text (JSON-simple's HashMap order, the flag words as numbers, the counters
  as texts, `removedTasks` only when non-empty); `parsePlayer` with the flag
  keys, the legacy keys (`master`, `taskId`, `taskAmount`, `points`,
  `learned_rewards`) and 26 malformed files; the kill hook for every master
  across streaks, totals and the 64,000 point cap, the dragon gloves, an
  off-task kill and bad ordinals; task generation for every master at six
  combat/slayer/quest profiles (three draws each), with removed tasks, too
  few draws and a re-roll; `assign` of every master's tasks; and the
  queries.
- The combat cases (the last 164): `updateFlags` for every head-slot
  branch (the helmet, nose peg, earmuffs, face mask, every black mask id
  and the ids around them, the spiny helmet, none) with and without the
  witchwood icon and mirror shield, the cape perk with and without its
  stored helmet, without a login; every `has*`, `getDamAccBonus` and
  `isSlayerEq` over the id ranges around the list; the banshee's scream
  over the stun draws and next-attack ticks with and without earmuffs, an
  NPC victim, its `onImpact` for player, NPC and no attackers, and its
  `isAttackable` delegation; the gargoyle's and the lizard's `checkImpact`
  over 14 hit pairs at five lifepoint values (zero and negative included);
  the kurask's `checkImpact` and the turoth's hook over every broad weapon,
  ammunition and spell, both spell books and three attackers (Kotlin's
  null check on the turoth's attacker); the rockslug's hook and tick, its
  salt with and without the item, on an NPC and on a player; the rock hammer
  and ice cooler handlers and their registrations. The super calls
  (`NPC.checkImpact`, `NPC.onImpact`, the melee `impact`, the magic
  handler's `isAttackable`, `AbstractNPC.newInstance`) are recorded adapter
  calls: the corpus checks that each body runs after (or, for the scream,
  before) them, not their bodies.
- `RandomFunction.RANDOM` answers the case's declared draws reduced modulo
  the bound, so `generate`'s `MutableList.shuffle(RANDOM)` is
  `Collections.shuffle` over those draws; the live world draws from the
  world's shared generator.
- What the corpus does not establish: the dialogue, the live world, the
  diaries, quests, experience, varps and equipment (recorded calls here).
- live_world's `slayer` scenario: `slayer_save_part` (a saved task,
  streak, total, reward flags and removed tasks survive a login and logout
  through the native save hooks; a file without a `slayer` section loads
  with a fresh manager and is saved with one); `slayer_kill_part` (a
  character with Turael's task of 2 birds kills two chickens: each kill
  sends varp 2502 with the count one lower and 3 Slayer experience, the
  second sends Turael's two completion messages, and the save holds count
  0, streak 1, total 1); `slayer_next_task_part` (that character asks
  Turael for another assignment and gets a drawn task). live_world's
  `turael` (tests/live_dialogues/turael.toml): the first task and the gem.
  The masters' dialogue is docs/slayer-master-dialogue.md.
- live_world's `slayercombat` scenario: `slayer_level_part` (a character
  with Slayer 1 attacks a banshee and is told "You need a higher slayer
  level to know how to wound this monster."); `banshee_part` twice (with
  Slayer 15 and no earmuffs the banshee's scream drains attack 60 to 30 or
  lower; with earmuffs wielded from the inventory, so EquipHandler's
  `updateFlags` sets the flag, the player's hits land and its attack stays
  60 for the fight); `gargoyle_hammer_part` (on the Slayer Tower's top
  floor, the rock hammer on a healthy gargoyle answers "The gargoyle isn't
  weak enough to be harmed by the hammer."; a whip deals 95 damage and
  more (the gargoyle's 105 lifepoints, plus what it regains) without
  killing it, and the hammer then sends "The gargoyle cracks apart.").

## Live binding

- `SlayerManager.login` is the one content login listener bound: it gives
  the player a fresh manager (`SlayerWorld`) and hooks `NPCKilled` on the
  player (`LiveHook::Slayer`).
- The save file's `slayer` section is the fourth persist-player hook
  (`scan.listeners.persistPlayer`): `Rest::save_content` and
  `parse_content` run `Manager::save` and `Manager::parse` on the player's
  manager.
- The kill hook runs `Manager::process` with the live answers: the world's
  shared generator, the canonical skills and combat level, ContentAPI
  `hasRequirement`, `setVarp`, `inEquipment` and `rewardXP` through the
  ContentAPI binding, `NPCDefinition.forId(id).getName()`, the killed NPC's
  static hitpoints, and the player's game messages.
- `SlayerFlags.isBroadsUnlocked` (fletching broad arrows and broad bolts)
  and `isRingUnlocked` (the crafted slayer ring) now read the player's
  flags instead of answering false.
- Combat (`LiveCombat`, the live `combat::Host`): `SlayerEquipmentFlags.updateFlags`
  runs from EquipHandler's equip and unequip of a slayer item and after a
  death's `equipment.clear()`; the combat handlers' `getSlayerTask` (the
  manager's active task) and `getDamAccBonus`; `NPC.getTask()`
  (`Tasks.forId(id)`) for the combat handlers, the spells (`undead`), the
  familiars, the NPC classes and the NPC's AI (`NPC.isAttackable`'s
  message and `checkImpact`'s neutralization below the task's Slayer
  level). BansheeNPC's swing handler is one handler slot (like MonkNPC's)
  whose `impact` and `isAttackable` override the melee ones
  (`combat_pulse::Overrides::is_attackable` is new for it); its `onImpact`
  follows `NPC.onImpact`. The gargoyle's, kurask's and lizard's
  `checkImpact` follows `NPC.checkImpact` in the combat host's
  `check_impact`. TurothBehavior and RockSlug are the live AI's behaviours
  for their ids; the rockslug's `tick` runs from `Live::npc_tick_of` (as
  FishingNPC's does). `RockHammerHandler` and `IcecoolerPlugin` are use-with
  handlers 20 and 21 keyed by the NPC ids (when the scan names
  `GargoyleNPC`/`DesertLizardPlugin`); the salt is RockSlug's `onUseWith`
  listener (when the scan names `RockSlug`). The use-with packet's
  `getFaceLocation` now answers an NPC or player target (its location and
  size) instead of refusing.
- Refused by name: `AchievementDiaryManager.finishTask` (an assignment from
  Vannaka or Duradel: the task is already set when the refusal ends the
  call, as a failing original call would leave it) and
  `FOGGlovesManager.updateCharges` (a dragon task's kill with the dragon
  slayer gloves worn, after the experience).

## Kept behaviour worth knowing

- `setTask` reads the current task first, so a task ordinal above 92 in the
  flags makes every later `setTask` fail; `getMaster` fails for a master
  ordinal above 5.
- `parsePlayer` fails (Kotlin null cast) for a file without `slayer`, and
  for a missing `totalTasks` (the text "null" is not a number); a JSON
  `null` entry of `removedTasks` reads as the text "null".
- Turael's tasks never award points; the fourth completed task only flags
  "can earn points"; points are capped at 64,000 after the increment.
- `Master.hasSameTask` reads the player's task once per listed task.

## Differences

- The live world picks a slayer NPC class by the NPC's current id (only
  NPCs no registered class claims) instead of keeping the class
  `AbstractNPC.forId` chose at construction; none of these NPCs
  transforms. `NPC.task` is likewise read from the current id. The
  start-up still counts `NPC.configure`'s `Tasks.forId` as a gap: its own
  NPC store holds no task, the live AI does.
- `player.getInventory().remove(new Item(6696))` (the ice cooler) runs as
  ContentAPI `removeItem` of the id, which is that call.
- `SkillcapePerks.isActive(TRICKS_OF_THE_TRADE)` answers false (skillcape
  perks are not ported, as for the combat handlers' perks), so the cape's
  stored helmet never sets the flags to 0x3F live.

- A save file without a `slayer` section (every file the live world wrote
  before this port) is loaded with a fresh manager instead of failing the
  login as the original's `data["slayer"] as JSONObject` would; the
  skipped parse is logged. Every file the live world writes now has the
  section.

## Not ported

- The rewards interface
  (`SlayerRewardPlugin`: buying, learning and
  removing tasks) and the enchanted gem's live answers.
- The other slayer NPC classes and handlers: `AberrantSpectreNPC`,
  `AbyssalDemonNPC`, `BasiliskNPC`, `BrutalDragonNPC`, `BugSwarmNPC`,
  `CaveBugNPC`, `CaveHorrorNPC`, `CockatriceNPC`, `DustDevilNPC`,
  `InfernalMageNPC`, `MithrilDragonNPC`, `MogreNPC`, `NechryaelBehavior`,
  `SkeletalWyvernBehavior`, `WaterfiendBehavior`, `KillerwattBehavior`,
  `BuglanternPlugin`, `MirrorShieldHandler`, `SlayerTowerPlugin`,
  `SlayerTowerZone`, `SlayerPlugin` and the slayer dungeons: their NPCs are
  plain NPCs (with the task's Slayer level) in the live world.
- `Tasks`' `combatCheck` outside assignment.
- The diary tasks of an assignment (refused by name, above) and the Fist of
  Guthix glove charges.

## Rules for changes

- Run `cargo xtask slayer-oracle --check` (JDK 11) and `cargo test -p
  rs09-server --test all suite::slayer::`, and live_world's `slayer` and
  `slayercombat` scenarios (`RS09_LIVE_SCENARIOS=slayer,slayercombat`)
  for any change to the live binding; a change to the combat hooks also
  runs `suite::combat_pulse::` and `suite::npc_behaviour::`.
- Keep the class bodies after (the scream: before) their super calls, as
  the corpus records them; BansheeNPC's `onImpact` neutralizes the state
  after the impact handler took its hits (CombatPulse calls `impact`, then
  `onImpact`), so a player's hits on a banshee land with or without
  earmuffs: do not "fix" that.
- Keep the ordinals: the save file stores `Tasks` and `Master` ordinals, so
  the tables keep the pinned declaration order, commented-out entries
  included in `Tasks`.
- Keep `Host::instance` calls where the original calls
  `SlayerManager.getInstance`: the corpus records them.
- A refusal stays a named refusal; never answer a diary or the Fist of
  Guthix gloves with a success.
