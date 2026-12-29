# HudonDialogueFile

The original HudonDialogueFile (`content/region/kandarin/quest/waterfall/HudonDialogueFile.kt`), a `DialogueLabeller`
that only WaterfallListeners' talk-to opens (a live-only binding, world/live/waterfall_quest.rs). Ported over
`dialogue_dsl::labeller` as `content::kandarin::hudon_dialogue_file`, checked against its own JVM corpus
(`oracle/hudon-dialogue-file`, `fixtures/hudon-dialogue-file`) through the listener kit's `openFile` action.

## What is ported

Every stage label: 10 (the talk that sets the stage to 20), 20, 30 and 100; any other stage ends the conversation at
once.

## The corpus

`cargo xtask hudon-dialogue-file-oracle --check` (Python, JDK 11, the pinned reference and ConstLib) compiles the
source unchanged over the listener kit with the quest kit overlay and the Kandarin quest kit
(oracle/kandarin-quests-kit) and reproduces `fixtures/hudon-dialogue-file`; each case opens the file as the talk-to
does (`openFile` with `labeller` true and Hudon, oracle/content-kit/listener-ops/openFile.java), and
`cargo test -p rs09-server --test all suite::content_listeners::dialogue_files` replays it natively (the file built
by `content::dialogue_files::file`). 36 designed cases and 393 failure cases: 429.

## Services

`getQuestStage`/`setQuestStage` through the quest service (the `WaterfallQuest` port, docs/waterfall-quest.md;
`setStage`'s `updateVarps` writes varp 65).

## Not covered

WaterfallListeners' talk-to itself (its "Hudon is refusing to leave the waterfall" message and the open), which is
the live binding's.

## Rules for changes

- Run `suite::content_listeners::dialogue_files` and `cargo xtask hudon-dialogue-file-oracle --check` (JDK 11);
  preserve the 429 cases.
- A new file opened only by a live-only listener adds its class to `content::dialogue_files::file` and its topic to
  `CORPORA` (docs/content-porting.md, "The listener kit").
- The quest's own rules are in docs/waterfall-quest.md.
