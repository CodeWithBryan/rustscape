# `ClerkDialogue`

The original `ClerkDialogue` (`content/region/kandarin/ardougne/quest/plaguecity/dialogue/ClerkDialogue.kt`), ported to `world::content` and checked against its own JVM corpus
(`oracle/clerk-dialogue`, `fixtures/clerk-dialogue`). Laid out by `tools/content_scaffold.py dialogue`; the recipe is
docs/content-porting.md.

## What is ported

TODO: the classes and members, and what the live world does with them (registration, the talk path).

## The corpus

`cargo xtask clerk-dialogue-oracle --check` (Python, JDK 11, the pinned reference and ConstLib) compiles the source unchanged
over the dialogue content kit and reproduces `fixtures/clerk-dialogue`; `cargo test -p rs09-server --test all suite::content_dialogues::ardougne::clerk_dialogue`
replays it natively. TODO: the cases and their counts.

## Services

The calls the scaffold found outside the dialogue library, and what became of each:

- `getQuestStage(...)`: TODO (a service, a library call, or not a call)
- `setQuestStage(...)`: TODO (a service, a library call, or not a call)

## Not covered

TODO: what the corpus and the live binding do not establish.
