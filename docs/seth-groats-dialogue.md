# `SethGroatsDialogue`

The original `SethGroatsDialogue` (`content/region/misthalin/lumbridge/dialogue/SethGroatsDialogue.java`), ported to `world::content` and checked against its own JVM corpus
(`oracle/seth-groats-dialogue`, `fixtures/seth-groats-dialogue`). Laid out by `tools/content_scaffold.py dialogue`; the recipe is
docs/content-porting.md.

## What is ported

TODO: the classes and members, and what the live world does with them (registration, the talk path).

## The corpus

`cargo xtask seth-groats-dialogue-oracle --check` (Python, JDK 11, the pinned reference and ConstLib) compiles the source unchanged
over the dialogue content kit and reproduces `fixtures/seth-groats-dialogue`; `cargo test -p rs09-server --test all suite::content_dialogues::lumbridge::seth_groats_dialogue`
replays it natively. TODO: the cases and their counts.

## Services

The calls the scaffold found outside the dialogue library, and what became of each:

- none found

## Not covered

TODO: what the corpus and the live binding do not establish.
