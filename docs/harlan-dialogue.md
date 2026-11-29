# `HarlanDialogue`

The original `HarlanDialogue` (`content/region/misthalin/lumbridge/dialogue/HarlanDialogue.java`), ported to `world::content` and checked against its own JVM corpus
(`oracle/harlan-dialogue`, `fixtures/harlan-dialogue`). Laid out by `tools/content_scaffold.py dialogue`; the recipe is
docs/content-porting.md.

## What is ported

TODO: the classes and members, and what the live world does with them (registration, the talk path).

## The corpus

`cargo xtask harlan-dialogue-oracle --check` (Python, JDK 11, the pinned reference and ConstLib) compiles the source unchanged
over the dialogue content kit and reproduces `fixtures/harlan-dialogue`; `cargo test -p rs09-server --test all suite::content_harlan_dialogue::`
replays it natively. TODO: the cases and their counts.

## Services

The calls the scaffold found outside the dialogue library, and what became of each:

- `player.getInventory().add(SWORD)`: TODO (a service, a library call, or not a call)
- `interpreter.sendItemMessage(SWORD,"")`: TODO (a service, a library call, or not a call)
- `player.getInventory().add(SHIELD)`: TODO (a service, a library call, or not a call)
- `interpreter.sendItemMessage(SHIELD,"")`: TODO (a service, a library call, or not a call)
- `player.getSkills().getStaticLevel(Skills.DEFENCE)`: TODO (a service, a library call, or not a call)
- `Skillcape.purchase(player,Skills.DEFENCE)`: TODO (a service, a library call, or not a call)
- `player.getInventory()`: TODO (a service, a library call, or not a call)
- `player.getBank()`: TODO (a service, a library call, or not a call)
- `player.getEquipment()`: TODO (a service, a library call, or not a call)
- `c.containsItem(SWORD)`: TODO (a service, a library call, or not a call)
- `c.containsItem(SHIELD)`: TODO (a service, a library call, or not a call)
- `c.containsItem(item)`: TODO (a service, a library call, or not a call)
- `switch(...)`: TODO (a service, a library call, or not a call)

## Not covered

TODO: what the corpus and the live binding do not establish.
