# BrotherCedricListener

The original BrotherCedricListener (`content/region/kandarin/ardougne/quest/monksfriend/BrotherCedricNPC.kt`), a listener port (docs/content-porting.md, "The listener kit"), checked against
its own JVM corpus (`oracle/brother-cedric-dialogue`, `fixtures/brother-cedric-dialogue`). Laid out by `tools/listener_scaffold.py`.

## What is ported

`on(BROTHER_CEDRIC_280, NPC, "talk-to")` opening `BrotherCedricDialogue()` with `NPC(280)`, ported as a `FileBody` and registered live (`LISTENER.live`): every branch of `when` on the quest stage (below 30, 30, 40, 41, 42, 50, 100), the jug of water (1937) and logs (1511) checked with `containItems` and taken with `inventory.remove(Item(id))`, and the stage writes (40, 41, 42, 50).

## The corpus

`cargo xtask brother-cedric-dialogue-oracle --check` (Python, JDK 11, the pinned reference and ConstLib) compiles the source unchanged
over the listener kit with the quest kit overlay and the Kandarin quest kit (oracle/kandarin-quests-kit) and reproduces
`fixtures/brother-cedric-dialogue`; `cargo test -p rs09-server --test all suite::content_listeners::ardougne::brother_cedric_dialogue` replays it
natively. 19 designed cases and 374 failure cases (each service failing in turn): 393.

## Services

`getQuestStage`/`setQuestStage` are the shared quest service (`QuestCall::ApiStage`, `ApiSetStage`); `containItems` is `Services::container_contains`, `inventory.remove` the tutors service; `sendItemDialogue` the burthorpe files helper.

## Not covered

Nothing of the class.

## Rules for changes

- Run `suite::content_listeners::ardougne::brother_cedric_dialogue` and `cargo xtask brother-cedric-dialogue-oracle --check` (JDK 11); preserve the 393 cases.
- The quest's own rules are in docs/monks-friend.md.
