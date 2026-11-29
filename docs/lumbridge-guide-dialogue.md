# `LumbridgeGuideDialogue`

The original `LumbridgeGuideDialogue` (`content/region/misthalin/lumbridge/dialogue/LumbridgeGuideDialogue.kt`), ported to `world::content` and checked against its own JVM corpus
(`oracle/lumbridge-guide-dialogue`, `fixtures/lumbridge-guide-dialogue`). Laid out by `tools/content_scaffold.py dialogue`; the recipe is
docs/content-porting.md.

## What is ported

TODO: the classes and members, and what the live world does with them (registration, the talk path).

## The corpus

`cargo xtask lumbridge-guide-dialogue-oracle --check` (Python, JDK 11, the pinned reference and ConstLib) compiles the source unchanged
over the dialogue content kit and reproduces `fixtures/lumbridge-guide-dialogue`; `cargo test -p rs09-server --test all suite::content_lumbridge_guide_dialogue::`
replays it natively. TODO: the cases and their counts.

## Services

The calls the scaffold found outside the dialogue library, and what became of each:

- `player.isStaff`: TODO (a service, a library call, or not a call)
- `player.ironmanManager.isIronman`: TODO (a service, a library call, or not a call)
- `player.properties.currentCombatLevel`: TODO (a service, a library call, or not a call)
- `player.achievementDiaryManager.finishTask(player,DiaryType.LUMBRIDGE,0,17)`: TODO (a service, a library call, or not a call)
- `ModeratorZone.teleport(player)`: TODO (a service, a library call, or not a call)
- `player.ironmanManager.mode`: TODO (a service, a library call, or not a call)
- `IronmanMode.HARDCORE`: TODO (a service, a library call, or not a call)
- `player.location`: TODO (a service, a library call, or not a call)
- `IronmanMode.NONE`: TODO (a service, a library call, or not a call)
- `isQuestComplete(...)`: TODO (a service, a library call, or not a call)
- `sendGraphics(...)`: TODO (a service, a library call, or not a call)

## Not covered

TODO: what the corpus and the live binding do not establish.
