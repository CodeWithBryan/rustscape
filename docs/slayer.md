# Slayer (`world::slayer`, `world/live/slayer.rs`)

Scope: the pinned `content/global/skill/slayer` package's manager, flags and
data: `SlayerFlags`, `SlayerManager` (its login listener, its save and parse
hooks and its `NPCKilled` hook), `SlayerUtils` (task generation and
assignment, `pluralise`, `hasBroadWeaponEquipped`), `Master` and `Tasks`.

| original | here |
|---|---|
| `Tasks` (93 constants, ordinal bound) and `Tasks.forId` | `data::TASKS`, `Task`, `Task::for_id` |
| `Master` (6 constants), `Master.forId`, `hasRequirements`, `hasSameTask` | `data::MASTERS`, `Master`, `manager::has_requirements`, `manager::has_same_task` |
| `SlayerFlags` | `flags::Flags` (Java `Int` arithmetic: wrapping, masked shifts) |
| `SlayerManager` (`savePlayer`, `parsePlayer`, `process`, `generate`, the task accessors) | `manager::Manager` |
| `SlayerUtils.generate`, `canBeAssigned`, `assign`, `pluralise`, `hasBroadWeaponEquipped` | `manager::generate`, `can_be_assigned`, `assign`, `pluralise`, `has_broad_weapon_equipped` |

Every call the original makes outside these classes is a method of
`slayer::Host` with no default, called in the original's order;
`Host::instance` marks each `SlayerManager.getInstance(player)` (the
manager itself is the caller's argument).

## Evidence, and what it does not show

- `fixtures/slayer/oracle.jsonl` (250 cases, 2,128 operations, 58 of them throws) is
  recorded from the unmodified `SlayerFlags.kt`, `SlayerManager.kt`,
  `SlayerUtils.kt`, `Master.java`, `Tasks.java` and `Quests.kt`, compiled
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

- A save file without a `slayer` section (every file the live world wrote
  before this port) is loaded with a fresh manager instead of failing the
  login as the original's `data["slayer"] as JSONObject` would; the
  skipped parse is logged. Every file the live world writes now has the
  section.

## Not ported

- The rewards interface
  (`SlayerRewardPlugin`: buying, learning and
  removing tasks) and the enchanted gem's live answers.
- Combat: the slayer level requirement of task monsters, `Tasks`' combat
  checks, the black mask/slayer helmet and broad-weapon bonuses, the leaf-
  bladed weapons on turoths and kurasks, and the equipment flags'
  `updateFlags` (the hooks in `world/live/combat` still answer their
  defaults).
- The diary tasks of an assignment (refused by name, above) and the Fist of
  Guthix glove charges.

## Rules for changes

- Run `cargo xtask slayer-oracle --check` (JDK 11) and `cargo test -p
  rs09-server --test all suite::slayer::`, and live_world's `slayer`
  scenario (`RS09_LIVE_SCENARIOS=slayer`) for any change to the live
  binding.
- Keep the ordinals: the save file stores `Tasks` and `Master` ordinals, so
  the tables keep the pinned declaration order, commented-out entries
  included in `Tasks`.
- Keep `Host::instance` calls where the original calls
  `SlayerManager.getInstance`: the corpus records them.
- A refusal stays a named refusal; never answer a diary or the Fist of
  Guthix gloves with a success.
