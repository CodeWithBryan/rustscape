# HadleyDialogue

The original HadleyDialogue (`content/region/kandarin/quest/waterfall/HadleyDialogue.kt`), a listener port (docs/content-porting.md, "The listener kit"), checked against
its own JVM corpus (`oracle/hadley-dialogue`, `fixtures/hadley-dialogue`). Laid out by `tools/listener_scaffold.py`.

## What is ported

`on(HADLEY_302, NPC, "talk-to")` opening `HadleyDialogueFile` (a `DialogueLabeller`), ported over `dialogue_dsl::labeller` and registered live (`PORT.live`): the greeting, the "book" branch with the Book on Baxtorian held, and the tour (the "Sir"/"Lady" read from the player when the conversation is built, the elf king, the places worth visiting, the treasure and the goodbye, each menu with the answers the original lists).

## The corpus

`cargo xtask hadley-dialogue-oracle --check` (Python, JDK 11, the pinned reference and ConstLib) compiles the source unchanged
over the listener kit with the quest kit overlay and the Kandarin quest kit (oracle/kandarin-quests-kit) and reproduces
`fixtures/hadley-dialogue`; `cargo test -p rs09-server --test all suite::content_listeners::kandarin::hadley_dialogue` replays it
natively. 34 designed cases and 794 failure cases (each service failing in turn): 828.

## Services

`inInventory` (the Book on Baxtorian, 292), `player.isMale` and `ServerConstants.SERVER_NAME` (`content::Services::server_name`; the corpus runs with the pinned default, "2009scape": the listener kit sets only `GameWorld.settings`, so no case names another server).

## Not covered

Nothing of the class is left out.

## Rules for changes

- Run `suite::content_listeners::kandarin::hadley_dialogue` and `cargo xtask hadley-dialogue-oracle --check` (JDK 11); preserve the 828 cases.
- The quest's own rules are in docs/waterfall-quest.md.
