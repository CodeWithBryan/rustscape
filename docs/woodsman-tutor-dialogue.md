# `WoodsmanTutorDialogue`

The original `WoodsmanTutorDialogue` (`content/region/misthalin/lumbridge/dialogue/WoodsmanTutorDialogue.java`), ported to `world::content` and checked against its own JVM corpus
(`oracle/woodsman-tutor-dialogue`, `fixtures/woodsman-tutor-dialogue`). Laid out by `tools/content_scaffold.py dialogue`; the recipe is
docs/content-porting.md.

## What is ported

TODO: the classes and members, and what the live world does with them (registration, the talk path).

## The corpus

`cargo xtask woodsman-tutor-dialogue-oracle --check` (Python, JDK 11, the pinned reference and ConstLib) compiles the source unchanged
over the dialogue content kit and reproduces `fixtures/woodsman-tutor-dialogue`; `cargo test -p rs09-server --test all suite::content_woodsman_tutor_dialogue::`
replays it natively. TODO: the cases and their counts.

## Services

The calls the scaffold found outside the dialogue library, and what became of each:

- `player.getSkills().getLevel(Skills.WOODCUTTING)`: TODO (a service, a library call, or not a call)
- `player.getInventory().freeSlots()`: TODO (a service, a library call, or not a call)
- `player.getInventory().contains(995,99000)`: TODO (a service, a library call, or not a call)
- `player.getInventory().remove`: TODO (a service, a library call, or not a call)
- `player.getInventory().add`: TODO (a service, a library call, or not a call)
- `player.getSkills().getMasteredSkills()`: TODO (a service, a library call, or not a call)
- `interpreter.sendDoubleItemMessage(1511,1521,"")`: TODO (a service, a library call, or not a call)
- `interpreter.sendItemMessage(1517,"")`: TODO (a service, a library call, or not a call)
- `interpreter.sendItemMessage(1513,"")`: TODO (a service, a library call, or not a call)
- `interpreter.sendItemMessage(1351,"")`: TODO (a service, a library call, or not a call)
- `interpreter.sendDoubleItemMessage(1349,1353,"")`: TODO (a service, a library call, or not a call)
- `interpreter.sendItemMessage(1359,"")`: TODO (a service, a library call, or not a call)
- `interpreter.sendItemMessage(1515,"")`: TODO (a service, a library call, or not a call)
- `interpreter.sendItemMessage(1519,"")`: TODO (a service, a library call, or not a call)
- `switch(...)`: TODO (a service, a library call, or not a call)

## Not covered

TODO: what the corpus and the live binding do not establish.
