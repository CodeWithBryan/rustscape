# MonasteryMonkListener

The original MonasteryMonkListener (`content/region/kandarin/ardougne/quest/monksfriend/MonasteryMonkNPC.kt`), a listener port (docs/content-porting.md, "The listener kit"), checked against
its own JVM corpus (`oracle/monastery-monk-dialogue`, `fixtures/monastery-monk-dialogue`). Laid out by `tools/listener_scaffold.py`.

## What is ported

`on(MONK_281, NPC, "talk-to")` opening `MonasteryMonkDialogue()` with `NPC(281)` (`monks_friend::open_file`: the interpreter read, the file, `newNpc`, then `open`), ported as a `FileBody` and registered live (`LISTENER.live`): one line by the repository stage of Monk's Friend (0, below 100, else) and the dialogue ended.

## The corpus

`cargo xtask monastery-monk-dialogue-oracle --check` (Python, JDK 11, the pinned reference and ConstLib) compiles the source unchanged
over the listener kit with the quest kit overlay and the Kandarin quest kit (oracle/kandarin-quests-kit) and reproduces
`fixtures/monastery-monk-dialogue`; `cargo test -p rs09-server --test all suite::content_listeners::ardougne::monastery_monk_dialogue` replays it
natively. 11 designed cases and 130 failure cases (each service failing in turn): 141.

## Services

The quest stage is `questRepository.getStage` (`QuestCall::RepositoryStage`); everything else is the dialogue library.

## Not covered

Nothing of the class.

## Rules for changes

- Run `suite::content_listeners::ardougne::monastery_monk_dialogue` and `cargo xtask monastery-monk-dialogue-oracle --check` (JDK 11); preserve the 141 cases.
- The quest's own rules are in docs/monks-friend.md.
