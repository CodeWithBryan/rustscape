# Slayer (`world::slayer`, `world/live/slayer.rs`)

Scope: the pinned `content/global/skill/slayer` package's manager, flags and
data: `SlayerFlags`, `SlayerManager` (its login listener, its save and parse
hooks and its `NPCKilled` hook), `SlayerUtils` (task generation and
assignment, `pluralise`, `hasBroadWeaponEquipped`), `Master` and `Tasks`;
and its combat members (`combat`): `SlayerEquipmentFlags`, `BansheeNPC`,
`GargoyleNPC` with its `RockHammerHandler`, `KuraskNPC`,
`DesertLizardPlugin` (`DezertLizardNPC`, `IcecoolerPlugin`),
`TurothBehavior`, `RockSlug`, `AberrantSpectreNPC`, `MirrorShieldHandler`
with `BasiliskNPC` and `CockatriceNPC`, `BugSwarmNPC`, `CaveHorrorNPC`,
`DustDevilNPC`, `BuglanternPlugin` and `AbyssalDemonNPC`; and its rewards (`rewards`):
`SlayerRewardPlugin` with `SlayerMasterPlugin` (the masters' "rewards")
and `SlayerHelmCraftPlugin` (the helm from its parts, and "disassemble").

| original | here |
|---|---|
| `Tasks` (93 constants, ordinal bound) and `Tasks.forId` | `data::TASKS`, `Task`, `Task::for_id` |
| `Master` (6 constants), `Master.forId`, `hasRequirements`, `hasSameTask` | `data::MASTERS`, `Master`, `manager::has_requirements`, `manager::has_same_task` |
| `SlayerFlags` | `flags::Flags` (Java `Int` arithmetic: wrapping, masked shifts) |
| `SlayerManager` (`savePlayer`, `parsePlayer`, `process`, `generate`, the task accessors) | `manager::Manager` |
| `SlayerUtils.generate`, `canBeAssigned`, `assign`, `pluralise`, `hasBroadWeaponEquipped` | `manager::generate`, `can_be_assigned`, `assign`, `pluralise`, `has_broad_weapon_equipped` |
| `SlayerEquipmentFlags` (`updateFlags`, `has*`, `getDamAccBonus`, `isSlayerEq`) | `combat::update_flags`, `has_flag`, `dam_acc_bonus`, `is_slayer_equipment` |
| `SlayerRewardPlugin` (`newInstance`, `open`, `handle`, `purchase`, `openTab`, `updateInterface`), `SlayerMasterPlugin.handle`, `SlayerHelmCraftPlugin.handle` and the helm's "disassemble" | `rewards::define`, `open`, `handle`, `purchase`, `open_tab`, `update_interface`, `master_rewards`, `craft_helm`, `disassemble` (its own `rewards::Host` and `Registrar`) |
| the slayer NPC classes' bodies (the table in `combat`'s module comment) | `combat::banshee_impact`, `banshee_on_impact`, `gargoyle_check_impact`, `rock_hammer`, `kurask_check_impact`, `turoth_before_damage`, `rockslug_before_damage`, `rockslug_tick`, `salt`, `lizard_check_impact`, `ice_cooler`, `aberrant_impact`, `aberrant_check_impact`, `mirror_impact`, `mirror_check_impact`, `bug_swarm_check_impact`, `cave_horror_impact`, `dust_devil_impact`, `dust_devil_check_impact`, `lantern_light`, `lantern_extinguish`, `abyssal_swing` |

Every call the original makes outside these classes is a method of
`slayer::Host` with no default, called in the original's order;
`Host::instance` marks each `SlayerManager.getInstance(player)` (the
manager itself is the caller's argument).

## Evidence, and what it does not show

- `fixtures/slayer/oracle.jsonl` (1,479 cases, 9,294 operations, 132 of them throws) is
  recorded from the unmodified `SlayerFlags.kt`, `SlayerManager.kt`,
  `SlayerUtils.kt`, `Master.java`, `Tasks.java`, `Quests.kt`,
  `SlayerEquipmentFlags.kt`, `BansheeNPC.java`, `GargoyleNPC.java`,
  `KuraskNPC.java`, `DesertLizardPlugin.java`, `RockSlug.kt`,
  `TurothBehavior.kt`, `SlayerRewardPlugin.java`, `AberrantSpectreNPC.java`,
  `BasiliskNPC.java`, `CockatriceNPC.java`, `MirrorShieldHandler.java`,
  `BugSwarmNPC.java`, `CaveHorrorNPC.java`, `DustDevilNPC.java`,
  `BuglanternPlugin.java`, `AbyssalDemonNPC.java` and
  `core/api/EquipmentSlot.kt`, compiled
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
- The monster cases (the last 197, after the rewards): every class's
  `getIds`, the abyssal demon's swing against a player at each side of
  both draws' bounds (`random(8) <= 2`, `random(100) <= 50`) and against
  an NPC or no victim (the pathfinder answer is the adapter's: the centre
  moved east by the radius), the basilisk's and cockatrice's one `MirrorShieldHandler`,
  DustDevilNPC's id constructor (its `setHandler` on the combat pulse),
  each class's `checkImpact` and its handler's `impact` and `isAttackable`
  for every protection (none, nose peg, face mask, slayer helmet, mirror
  shield, witchwood icon, earmuffs) over player, NPC and no attackers and
  seven hit pairs, the cave horror's draw and lifepoints, NPC victims, no
  login and no levels; the bug swarm over the lit and unlit lanterns in the
  equipment; the lantern's registration, its lighting at Firemaking 1, 32,
  33 and 99 in three slots and its extinguishing with every remove/add
  answer.
- The combat cases (the 164 before the rewards): `updateFlags` for every head-slot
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
- The rewards cases (868 of them): the registrations (the three
  components, every master's "option:rewards", the helm's use-with handler
  and "disassemble"); every button of the three tabs, unused ones
  included, over 0, 34 and 450 points and three opened tabs; the block's
  quest-point gates for 0 to 4 blocked tasks, admins and too few points; a
  cancel or block without a task and with a task ordinal past the table;
  unblocking each slot of 0 to 4 blocked tasks twice; the learn tab over
  every unlock state; the ring with a full inventory; the points text's
  padding; the masters' option with and without Smoking Kills (and on
  non-master ids); the helm over Crafting, the unlock, the parts and each
  part's removal failing; disassembling with 3, 4 and 28 free slots.
- live_world's `slayer` scenario also runs `slayer_gem_part` (a character
  with Turael's task of 9 birds activates the enchanted gem: Turael, found
  in the world, greets it by name and offers the five first-run topics;
  "How am I doing so far?" answers "You're currently assigned to kill
  birds; only 9 more to go." and sends varp 2502; "Where are you?" answers
  Taverley; "Got any tips for me?" sends the birds' tip; "That's all
  thanks." ends it) and `slayer_rewards_part` (a character meeting Smoking
  Kills' requirements, with 500 points, takes Turael's "Rewards": the buy
  tab opens with "   500"; 10,000 Slayer experience costs 400; the
  assignment tab's cancel costs 30 and clears the task; a second
  experience purchase is refused; the save keeps 70 points and no task).
  Smoking Kills is not a registered quest, so `hasRequirement` walks its
  prerequisites: The Restless Ghost and Gertrude's Cat must be complete,
  and the cumulative quest points (12 here) are checked against the
  player's points, which `QuestRepository.parse` recomputes from the
  completed stages (the save's `points` value is overwritten). The
  character also has `tutorial:complete`, without which `addExperience`
  caps the skill at 175 experience.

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
  level). Each class's static swing handler object (BansheeNPC's,
  AberrantSpectreNPC's (a MagicSwingHandler), `MirrorShieldHandler.SINGLETON`
  (shared by the basilisks and cockatrices), CaveHorrorNPC's,
  DustDevilNPC's, AbyssalDemonNPC's, whose `swing` teleports and then runs
  the melee body over its own instance) is one handler slot (like MonkNPC's), made the first time
  an NPC of the class is asked (`SlayerHandler`, `ContentWorld.slayer_handlers`),
  whose `impact` (and, where the class overrides it, `isAttackable`)
  overrides the base one; BansheeNPC's `onImpact` follows `NPC.onImpact`.
  The gargoyle's, kurask's, lizard's, aberrant spectre's, basilisk's,
  cockatrice's, bug swarm's and dust devil's `checkImpact` follows
  `NPC.checkImpact` in the combat host's `check_impact`; the banshee, the
  cave horror and the abyssal demon keep `NPC.checkImpact` (live_world
  `abyssaldemon`'s `demonkill` kills a demon). BuglanternPlugin
  (when scanned) is use-with handler 37 keyed by the unlit lantern
  (ITEM_TYPE, the tinderbox allowed) and the lit lantern's
  "option:extinguish" definition handler (run by the item option
  dispatch, super::items). TurothBehavior and RockSlug are the live AI's behaviours
  for their ids; the rockslug's `tick` runs from `Live::npc_tick_of` (as
  FishingNPC's does), its `shouldRun` attribute kept in
  `SlayerWorld.npc_attributes` (the live world has no other NPC attribute
  store) and its `forceWalk` home the live walk's SMART `find_path` and
  `walk_path`. `RockHammerHandler` and `IcecoolerPlugin` are use-with
  handlers 23 and 24 keyed by the NPC ids (when the scan names
  `GargoyleNPC`/`DesertLizardPlugin`); the salt is RockSlug's `onUseWith`
  listener (when the scan names `RockSlug`). The use-with packet's
  `getFaceLocation` now answers an NPC or player target (its location and
  size) instead of refusing.
- Rewards: `SlayerRewardPlugin` is installed when the scan names it: the
  component plugin of 161, 163 and 164 (`SlayerRewards`, dispatched by the
  button handler), SlayerMasterPlugin as every master's "option:rewards"
  definition handler (`put_content_npc_handler`, run by the deferred NPC
  option handler), SlayerHelmCraftPlugin as use-with handler 25 on the
  spiny helmet. `LiveRewards` answers with the player's manager, the
  interface manager (`open_id`; `getOpened`), interface texts and configs,
  the quest framework (`getAvailablePoints`: every quest's points, as the
  original reads it), ContentAPI's items, lock, stat level and
  `hasRequirement`, and the combat host's `addExperience`.
- The enchanted gem: EnchantedGemListener (global_items2) is installed
  with the everyday listeners; its "activate" opens
  `EnchantedGemDialogue` as a DialogueFile of the native interpreter
  (`EverydayFile`, live/items/everyday.rs) whose `handle` runs
  `global_items2::registry::run_dialogue` and whose stage is the file's
  own (the interpreter sets it for a chosen topic). The everyday host's
  dialogue services (`openDialogue`, `sendDialogues`, the active topics,
  `sendOptions`, `close`) go through the player's interpreter;
  `getSlayerMaster` is `Repository.findNPC(master's id)`; the tip, task
  name, count and flags come from the player's manager; `setVarp` from the
  player's varps. ActivateEnchantedGem's `hasStarted` reads the manager.
- Refused by name: `AchievementDiaryManager.finishTask` (an assignment from
  Vannaka or Duradel: the task is already set when the refusal ends the
  call, as a failing original call would leave it).
- `FOGGlovesManager.updateCharges` (a dragon task's kill with the dragon
  slayer gloves worn) takes the gloves' charge (docs/fist-of-guthix.md).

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
- `SkillcapePerks.isActive(TRICKS_OF_THE_TRADE)` reads the perk's attribute
  (docs/skillcapes.md); with `skillcape_perks` off (the shipped world) nothing
  sets it, so the cape's stored helmet does not set the flags to 0x3F live.

- `SlayerRewardPlugin.open` (`updateInterface`) runs from the plugin's
  own `openTab` after the open (`rewards::Host::open` answers whether the
  component's plugin is this one), not from `Component.open`: the live
  component plugins' `open` is not dispatched, and the plugin is the only
  opener of 161, 163 and 164 in this world.
- `Container.add(item, player)` (the bought ring, runes, bolts and arrows)
  runs as ContentAPI `addItemOrDrop`, the same call for one item or a
  stackable one; its answer, which the plugin ignores, is reported true.
- A null NPC name in the blocked-task list is refused (Null) rather than
  sent as a null string.

- The helm's "disassemble" removes `node.asItem()` as the original
  does: `Container.remove(item)`, the first slot holding the helm's id,
  not necessarily the clicked slot.
- A save file without a `slayer` section (every file the live world wrote
  before this port) is loaded with a fresh manager instead of failing the
  login as the original's `data["slayer"] as JSONObject` would; the
  skipped parse is logged. Every file the live world writes now has the
  section.

## Not ported

- PetRockListener is not installed (its
  dialogue file would run on the same `EverydayFile`).
- The slayer master shops: the package has no shop code; a master's
  "Trade" is the shop system's (`shops.json` rows by NPC id,
  docs/shops.md), not checked here.
- The other slayer NPC classes and behaviours:
  `KillerwattBehavior`, `SlayerTowerZone` and the
  slayer dungeons other than SmokeDungeon (docs/smoke-dungeon.md): their
  NPCs are plain NPCs (with the task's Slayer level) in the live world.
  `CaveBugNPC` has nothing to port (its `finalizeDeath` body is commented
  out, so it is the base death) and `MogreNPC` is not scanned (no
  `@Initializable`; only MudSkipperPointListeners' fishing explosive, not
  ported, makes one). `BrutalDragonNPC`, `MithrilDragonNPC`,
  `SkeletalWyvernBehavior` and `WaterfiendBehavior` are in the dragonfire
  library (docs/dragonfire.md), `InfernalMageNPC` in the NPC classes
  (docs/npc-classes.md, its spell: docs/spells.md) and `NechryaelBehavior`
  with `DeathspawnBehavior` in docs/nechryael.md. `SlayerTowerPlugin` and `SlayerPlugin` are ported
  in docs/slayer-entrances.md.
- `BugSwarmNPC`'s constructor passes `autowalk = true` and DustDevilNPC's
  id constructor sets its handler on the combat pulse: the live NPCs keep
  the start-up's walk flag, and the pulse's `handler` field is never read
  by `CombatPulse` (it swings with `getSwingHandler`), so neither is
  bound.
- `Tasks`' `combatCheck` outside assignment.
- The diary tasks of an assignment (refused by name, above) and the Fist of
  Guthix glove charges.

## Rules for changes

- Run `cargo xtask slayer-oracle --check` (JDK 11) and `cargo test -p
  rs09-server --test all suite::slayer::`, and live_world's `slayer` (it
  includes the gem and the rewards) and
  `slayercombat`, `slayermonsters` and `abyssaldemon` scenarios
  (`RS09_LIVE_SCENARIOS=slayer,slayercombat,slayermonsters,abyssaldemon`)
  for any change to the live binding (the helm's "disassemble" also runs
  `slayerhelm`); a change to the combat hooks also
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
- A change to the gem's binding (live/items/everyday.rs) also runs
  `suite::global_items2::` and live_world's `usewith` scenario.
- A refusal stays a named refusal; never answer a diary or the Fist of
  Guthix gloves with a success.
