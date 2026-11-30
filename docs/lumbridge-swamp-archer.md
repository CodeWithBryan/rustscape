# `LumbridgeSwampArcher`

The original `LumbridgeSwampArcher` (`content/region/misthalin/lumbridge/dialogue/LumbridgeSwampArcher.java`), ported to `world::content` and checked against its own JVM corpus
(`oracle/lumbridge-swamp-archer`, `fixtures/lumbridge-swamp-archer`). Laid out by `tools/content_scaffold.py dialogue`; the recipe is
docs/content-porting.md.

## What is ported

TODO: the classes and members, and what the live world does with them (registration, the talk path).

## The corpus

`cargo xtask lumbridge-swamp-archer-oracle --check` (Python, JDK 11, the pinned reference and ConstLib) compiles the source unchanged
over the dialogue content kit and reproduces `fixtures/lumbridge-swamp-archer`; `cargo test -p rs09-server --test all suite::content_dialogues::lumbridge::lumbridge_swamp_archer`
replays it natively. TODO: the cases and their counts.

## Services

The calls the scaffold found outside the dialogue library, and what became of each:

- none found

## Not covered

TODO: what the corpus and the live binding do not establish.
