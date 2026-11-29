# `FishingTutorDialogue`

The original `FishingTutorDialogue` (`content/region/misthalin/lumbridge/dialogue/FishingTutorDialogue.java`), ported to `world::content` and checked against its own JVM corpus
(`oracle/fishing-tutor-dialogue`, `fixtures/fishing-tutor-dialogue`). Laid out by `tools/content_scaffold.py dialogue`; the recipe is
docs/content-porting.md.

## What is ported

TODO: the classes and members, and what the live world does with them (registration, the talk path).

## The corpus

`cargo xtask fishing-tutor-dialogue-oracle --check` (Python, JDK 11, the pinned reference and ConstLib) compiles the source unchanged
over the dialogue content kit and reproduces `fixtures/fishing-tutor-dialogue`; `cargo test -p rs09-server --test all suite::content_fishing_tutor_dialogue::`
replays it natively. TODO: the cases and their counts.

## Services

The calls the scaffold found outside the dialogue library, and what became of each:

- `interpreter.sendItemMessage(303,"")`: TODO (a service, a library call, or not a call)
- `interpreter.sendItemMessage(305,"")`: TODO (a service, a library call, or not a call)
- `interpreter.sendItemMessage(307,"")`: TODO (a service, a library call, or not a call)
- `interpreter.sendItemMessage(315,"")`: TODO (a service, a library call, or not a call)
- `interpreter.sendItemMessage(355,"")`: TODO (a service, a library call, or not a call)
- `interpreter.sendItemMessage(351,"")`: TODO (a service, a library call, or not a call)
- `interpreter.sendItemMessage(309,"")`: TODO (a service, a library call, or not a call)
- `interpreter.sendItemMessage(329,"")`: TODO (a service, a library call, or not a call)
- `switch(...)`: TODO (a service, a library call, or not a call)

## Not covered

TODO: what the corpus and the live binding do not establish.
