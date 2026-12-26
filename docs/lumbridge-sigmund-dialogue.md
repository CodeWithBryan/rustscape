# `SigmundDialogue`

The original `SigmundDialogue` (`content/region/misthalin/lumbridge/dialogue/SigmundDialogue.java`), ported to `world::content` and checked against its own JVM corpus
(`oracle/lumbridge-sigmund-dialogue`, `fixtures/lumbridge-sigmund-dialogue`). Laid out by `tools/content_scaffold.py dialogue`; the recipe is
docs/content-porting.md.

## What is ported

TODO: the classes and members, and what the live world does with them (registration, the talk path).

## The corpus

`cargo xtask lumbridge-sigmund-dialogue-oracle --check` (Python, JDK 11, the pinned reference and ConstLib) compiles the source unchanged
over the dialogue content kit and reproduces `fixtures/lumbridge-sigmund-dialogue`; `cargo test -p rs09-server --test all suite::content_dialogues::lumbridge::lumbridge_sigmund_dialogue`
replays it natively. TODO: the cases and their counts.

## Services

The calls the scaffold found outside the dialogue library, and what became of each:

- `player.getQuestRepository().getQuest(Quests.THE_LOST_TRIBE).getStage(player)`: TODO (a service, a library call, or not a call)
- `player.getQuestRepository().hasStarted(Quests.THE_LOST_TRIBE)`: TODO (a service, a library call, or not a call)
- `player.getQuestRepository().isComplete(Quests.THE_LOST_TRIBE)`: TODO (a service, a library call, or not a call)
- `player.getQuestRepository().isComplete(Quests.GOBLIN_DIPLOMACY)`: TODO (a service, a library call, or not a call)
- `player.getQuestRepository().isComplete(Quests.RUNE_MYSTERIES)`: TODO (a service, a library call, or not a call)
- `player.getQuestRepository().getQuest(Quests.THE_LOST_TRIBE).start(player)`: TODO (a service, a library call, or not a call)
- `player.setAttribute("",TLTNPCS[0]) (shared: content::Services::attribute / put_attribute / remove_attribute_key)`: TODO (a service, a library call, or not a call)

## Not covered

TODO: what the corpus and the live binding do not establish.
