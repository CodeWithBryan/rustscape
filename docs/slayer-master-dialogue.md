# `SlayerMasterDialogue`

The original `SlayerMasterDialogue` (`content/global/skill/slayer/SlayerMasterDialogue.java`), ported to
`world::content::global::slayer_master_dialogue` and checked against its own JVM corpus
(`oracle/slayer-master-dialogue`, `fixtures/slayer-master-dialogue`). The recipe is docs/content-porting.md; the
SlayerManager, Master and Tasks it calls are `world::slayer` (docs/slayer.md), checked by their own corpus.

## What is ported

All of the class: `open` (the master from the NPC or an int argument, Duradel's skillcape options, the greeting and
Vannaka's stage -1), every stage of `handle` (the first task and the enchanted gem, the requirements, another
assignment with Turael's re-roll and "You're still hunting something", the tips, the shop, the Animal Magnetism
stages 30 and 31 with the blessed axe, Duradel's skillcape purchase), Vannaka's diary branch (`isDiary`,
`sendDiaryDialogue`, its questions, claim and replacement) and `getExpression`. Kept as the original has them: the
diary branch's stages 460 and 41 are not handled (the next Continue does nothing), and NPCs 70, 1596, 1599 and 8649
are registered but have no master, so talking to them fails (null master).

Live (`PORT.live`): every NPC id of `getIds` opens it on Talk-to. live_world's `turael` (tests/live_dialogues/
turael.toml) walks a first conversation in Burthorpe to the first task and the gem; the `slayer` scenario's
`slayer_next_task_part` asks for another assignment after a completed task.

## The corpus

`cargo xtask slayer-master-dialogue-oracle --check` (JDK 11) compiles the source with `Quests.kt`, `Quest.java`,
`QuestRepository.java` and `Requirement.kt` unchanged over the dialogue content kit with this port's overlay
(`oracle/slayer-master-dialogue/stand-ins`) and reproduces `fixtures/slayer-master-dialogue`: 1,470 cases (58
designed, 1,412 failure cases, 207,277 recorded calls). `cargo test -p rs09-server --test all
suite::content_dialogues::global::slayer_master_dialogue` replays them.

The overlay is the quest kit's overlay copied (a port has one overlay folder) plus `Player.hasItem` ("hasItem"),
`Container.remove(Item...)` ("removeAll"), the original `Skillcape.isMaster` (its `getStaticLevel`, "staticLevel"),
`DiaryType.VARROCK` and `AchievementDiary.canClaimLevelRewards`/`canReplaceReward`/`grantReplacement`
("diaryCanClaim", "diaryCanReplace", "diaryGrantReplacement"). New kit stand-ins, used by no other port:
`content/global/skill/slayer/{Master,SlayerManager,Tasks}.java` (recording: "masterHasRequirements",
"masterHasSameTask", "slayerHasStarted", "slayerHasTask", "slayerGenerate", "slayerTaskName", "slayerAmount",
"slayerTask"), `SlayerUtils.kt` (the original `pluralise`) and an empty `core/ServerStore.java` (imported, unused).
Animal Magnetism is registered by its constructor values with base configs (939: 0, 150, 240) that give the values
of its `getConfig` override at the stages used.

## Services

- `Master.forId`, `getNpc`, the constants: data (`world::slayer::Master`), not calls.
- `getQuest(Quests.ANIMAL_MAGNETISM)`, `getStage`, `setStage(31)`: `Host::slayer_master_quest` through the quest
  framework (`lumbridge_cook_dialogue::quest_call`); asked at each use.
- `Skillcape.isMaster`: the original body over `tutors::Host::static_level`.
- `SlayerManager.getInstance(player).hasStarted/hasTask/generate/getTaskName/getAmount/getTask().getTip()`,
  `Master.hasRequirements`, `Master.hasSameTask`: `Host` members; live they run `world::slayer` on the player's
  manager (live/slayer.rs).
- `SlayerUtils.pluralise`: `world::slayer::manager::pluralise`, not a call.
- `player.hasItem`, `getInventory().remove(Item...)`: `Host::player_has_item`, `Host::inventory_remove_all`.
- `AchievementDiary` statics: `Host::varrock_diary`.
- `npc.openShop`, `freeSlots`, `add`, `containsItem`, `Skillcape.purchase`: the shared services.

Live refusals, by name: the three AchievementDiary statics (Vannaka's diary option) and Animal Magnetism's `setStage` (a `NotPorted` quest: stage 8005's end of the "about the
trees" talk is refused after its lines). `Skillcape.purchase` is world::skillcapes' (docs/skillcapes.md). `npc.openShop` opens the master's shop where the world has one.

## Not covered

The bodies behind the stand-ins (world::slayer's corpus covers them), packet bytes, real interfaces or definitions.
The dialogue explorer's target file is `crates/headless/explore/slayer-master-dialogue.toml` (every master, by
combat level): every path ends; Vannaka's diary option and his assignment's diary task are the named refusals
(the chatbox closed).

## Rules for changes

- Run `cargo xtask slayer-master-dialogue-oracle --check`, the replay above, `suite::content_registry::`, and
  live_world's `turael` and `slayer` scenarios.
- The overlay's copies of the quest kit's and content kit's stand-ins must stay alike with their sources: a change
  there is a change here (rerun this corpus).
- Keep the reads in the original's order: the quest stage is read twice at stage 0 and at option 4 of stage 700,
  `getInstance` once per member, the master's NPC before the expression.
