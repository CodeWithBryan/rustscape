# `RangedTutorDialogue`

The original `RangedTutorDialogue` (`content/region/misthalin/lumbridge/dialogue/RangedTutorDialogue.java`), ported to `world::content` and checked against its own JVM corpus
(`oracle/ranged-tutor-dialogue`, `fixtures/ranged-tutor-dialogue`). Laid out by `tools/content_scaffold.py dialogue`; the recipe is
docs/content-porting.md.

## What is ported

TODO: the classes and members, and what the live world does with them (registration, the talk path).

## The corpus

`cargo xtask ranged-tutor-dialogue-oracle --check` (Python, JDK 11, the pinned reference and ConstLib) compiles the source unchanged
over the dialogue content kit and reproduces `fixtures/ranged-tutor-dialogue`; `cargo test -p rs09-server --test all suite::content_ranged_tutor_dialogue::`
replays it natively. TODO: the cases and their counts.

## Services

The calls the scaffold found outside the dialogue library, and what became of each:

- `args.length`: TODO (a service, a library call, or not a call)
- `player.getSavedData().getGlobalData().getTutorClaim()`: TODO (a service, a library call, or not a call)
- `System.currentTimeMillis()`: TODO (a service, a library call, or not a call)
- `player.getInventory().containsItem(BOW)`: TODO (a service, a library call, or not a call)
- `player.getBank().containsItem(BOW)`: TODO (a service, a library call, or not a call)
- `player.getEquipment().containsItem(BOW)`: TODO (a service, a library call, or not a call)
- `player.getInventory().containsItem(ARROW)`: TODO (a service, a library call, or not a call)
- `player.getBank().containsItem(ARROW)`: TODO (a service, a library call, or not a call)
- `player.getEquipment().containsItem(ARROW)`: TODO (a service, a library call, or not a call)
- `player.getInventory().freeSlots()`: TODO (a service, a library call, or not a call)
- `player.getPacketDispatch().sendMessage("")`: TODO (a service, a library call, or not a call)
- `player.getInventory().add(BOW)`: TODO (a service, a library call, or not a call)
- `interpreter.sendItemMessage(BOW,"")`: TODO (a service, a library call, or not a call)
- `player.getSavedData().getGlobalData().setTutorClaim`: TODO (a service, a library call, or not a call)
- `ARROW.getId()`: TODO (a service, a library call, or not a call)
- `player.getInventory().add(arrows)`: TODO (a service, a library call, or not a call)
- `interpreter.sendItemMessage(arrows,"")`: TODO (a service, a library call, or not a call)
- `switch(...)`: TODO (a service, a library call, or not a call)

## Not covered

TODO: what the corpus and the live binding do not establish.
