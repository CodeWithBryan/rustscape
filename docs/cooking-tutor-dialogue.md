# `CookingTutorDialogue`

The original `CookingTutorDialogue` (`content/region/misthalin/lumbridge/dialogue/CookingTutorDialogue.java`), ported to `world::content` and checked against its own JVM corpus
(`oracle/cooking-tutor-dialogue`, `fixtures/cooking-tutor-dialogue`). Laid out by `tools/content_scaffold.py dialogue`; the recipe is
docs/content-porting.md.

## What is ported

TODO: the classes and members, and what the live world does with them (registration, the talk path).

## The corpus

`cargo xtask cooking-tutor-dialogue-oracle --check` (Python, JDK 11, the pinned reference and ConstLib) compiles the source unchanged
over the dialogue content kit and reproduces `fixtures/cooking-tutor-dialogue`; `cargo test -p rs09-server --test all suite::content_cooking_tutor_dialogue::`
replays it natively. TODO: the cases and their counts.

## Services

The calls the scaffold found outside the dialogue library, and what became of each:

- `interpreter.sendDoubleItemMessage(2132,2142,"")`: TODO (a service, a library call, or not a call)
- `interpreter.sendDoubleItemMessage(1911,1905,"")`: TODO (a service, a library call, or not a call)
- `interpreter.sendDoubleItemMessage(1942,7058,"")`: TODO (a service, a library call, or not a call)
- `interpreter.sendDoubleItemMessage(1929,1933,"")`: TODO (a service, a library call, or not a call)
- `interpreter.sendDoubleItemMessage(6697,1985,"")`: TODO (a service, a library call, or not a call)
- `interpreter.sendDoubleItemMessage(2313,1953,"")`: TODO (a service, a library call, or not a call)
- `switch(...)`: TODO (a service, a library call, or not a call)

## Not covered

TODO: what the corpus and the live binding do not establish.
