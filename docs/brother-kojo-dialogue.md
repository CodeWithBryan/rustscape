# BrotherKojoDialogue

The original BrotherKojoDialogue (`content/region/kandarin/ardougne/dialogue/BrotherKojoDialogue.kt`) and the file it
opens, BrotherKojoDialogueFile (`content/region/kandarin/ardougne/quest/clocktower/BrotherKojoDialogueFile.kt`), a
dialogue port (docs/content-porting.md) checked against its own JVM corpus (`oracle/brother-kojo-dialogue`,
`fixtures/brother-kojo-dialogue`). Modelled on oracle/rasolo-dialogue.

## What is ported

The plugin (`PORT.live`): every handle opens the file with the plugin's NPC (`openDialogue(player, file, npc)`, a
null NPC passed as is). The file: the rats branch (asked about the rats, `quest:clocktower-askkojoaboutrats`, before
`/save:quest:clocktower-poisonplaced`), then by ContentAPI `getQuestStage`: 0 (the three topics, the reward talk's
loop back to stage 4, "sir" or "madam", stage 1 set), 1 (the hint topics, back to 1), 2, 3, 4, 5 to 10 (`end()`, then
`finishQuest`) and 100.

## The corpus

`cargo xtask brother-kojo-dialogue-oracle --check` (Python, JDK 11, the pinned reference and ConstLib) compiles both
classes unchanged over the listener kit with the quest kit overlay and the Kandarin quest kit
(oracle/kandarin-quests-kit), ClockTower registered, and reproduces `fixtures/brother-kojo-dialogue`;
`cargo test -p rs09-server --test all suite::content_dialogues::ardougne::brother_kojo_dialogue` replays it natively.
72 designed cases and 1153 failure cases (each service failing in turn): 1225.

## Services

`getAttribute` is `everyday::get_attribute_bool`; the quest stage, its write and `finishQuest` are the shared quest
service (`QuestCall::ApiStage`, `ApiSetStage`, `ApiFinish`); `isMale` is the dialogue host's.

## Not covered

Nothing of the classes.

## Rules for changes

- Run `suite::content_dialogues::ardougne::brother_kojo_dialogue` and `cargo xtask brother-kojo-dialogue-oracle --check` (JDK 11); preserve the 1225 cases.
- The quest's own rules are in docs/clock-tower.md.
