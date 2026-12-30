# AlmeraDialogue

The original AlmeraDialogue (`content/region/kandarin/quest/waterfall/AlmeraDialogue.kt`), a listener port (docs/content-porting.md, "The listener kit"), checked against
its own JVM corpus (`oracle/almera-dialogue`, `fixtures/almera-dialogue`). Laid out by `tools/listener_scaffold.py`.

## What is ported

`on(ALMERA_304, NPC, "talk-to")` opening `AlmeraDialogueFile` (a `DialogueLabeller`), ported over `dialogue_dsl::labeller` and registered live (`PORT.live`). Every stage label: the start (stage 0: the rush, or the help that starts the quest), 10, 20, 30 and 100; any other stage ends the conversation at once.

## The corpus

`cargo xtask almera-dialogue-oracle --check` (Python, JDK 11, the pinned reference and ConstLib) compiles the source unchanged
over the listener kit with the quest kit overlay and the Kandarin quest kit (oracle/kandarin-quests-kit) and reproduces
`fixtures/almera-dialogue`; `cargo test -p rs09-server --test all suite::content_listeners::kandarin::almera_dialogue` replays it
natively. 46 designed cases and 463 failure cases (each service failing in turn): 509.

## Services

`getQuestStage`/`startQuest` through the quest service (the `WaterfallQuest` port, docs/waterfall-quest.md; `startQuest` runs `setStage`, whose `updateVarps` writes varp 65).

## Not covered

Nothing of the class is left out.

## Rules for changes

- Run `suite::content_listeners::kandarin::almera_dialogue` and `cargo xtask almera-dialogue-oracle --check` (JDK 11); preserve the 509 cases.
- The quest's own rules are in docs/waterfall-quest.md.
