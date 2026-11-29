# `MagicTutorDialogue`

The original `MagicTutorDialogue` (`content/region/misthalin/lumbridge/dialogue/MagicTutorDialogue.java`), ported to `world::content` and checked against its own JVM corpus
(`oracle/magic-tutor-dialogue`, `fixtures/magic-tutor-dialogue`). Laid out by `tools/content_scaffold.py dialogue`; the recipe is
docs/content-porting.md.

## What is ported

TODO: the classes and members, and what the live world does with them (registration, the talk path).

## The corpus

`cargo xtask magic-tutor-dialogue-oracle --check` (Python, JDK 11, the pinned reference and ConstLib) compiles the source unchanged
over the dialogue content kit and reproduces `fixtures/magic-tutor-dialogue`; `cargo test -p rs09-server --test all suite::content_magic_tutor_dialogue::`
replays it natively. TODO: the cases and their counts.

## Services

The calls the scaffold found outside the dialogue library, and what became of each:

- `args.length`: TODO (a service, a library call, or not a call)
- `player.getSavedData().getGlobalData().getTutorClaim()`: TODO (a service, a library call, or not a call)
- `System.currentTimeMillis()`: TODO (a service, a library call, or not a call)
- `GroundItemManager.get`: TODO (a service, a library call, or not a call)
- `MIND_RUNE.getId()`: TODO (a service, a library call, or not a call)
- `player.getLocation().transform(x,y,0)`: TODO (a service, a library call, or not a call)
- `AIR_RUNE.getId()`: TODO (a service, a library call, or not a call)
- `ground.droppedBy(player)`: TODO (a service, a library call, or not a call)
- `second.getDropper()`: TODO (a service, a library call, or not a call)
- `player.getInventory().freeSlots()`: TODO (a service, a library call, or not a call)
- `player.getPacketDispatch().sendMessage("")`: TODO (a service, a library call, or not a call)
- `player.getInventory().containsItem(MIND_RUNE)`: TODO (a service, a library call, or not a call)
- `player.getBank().containsItem(MIND_RUNE)`: TODO (a service, a library call, or not a call)
- `player.getInventory().containsItem(AIR_RUNE)`: TODO (a service, a library call, or not a call)
- `player.getBank().containsItem(AIR_RUNE)`: TODO (a service, a library call, or not a call)
- `player.getInventory().add`: TODO (a service, a library call, or not a call)
- `player.getSavedData().getGlobalData().setTutorClaim`: TODO (a service, a library call, or not a call)
- `switch(...)`: TODO (a service, a library call, or not a call)

## Not covered

TODO: what the corpus and the live binding do not establish.
