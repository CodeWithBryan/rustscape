# `PrayerTutorDialogue`

The original `PrayerTutorDialogue` (`content/region/misthalin/lumbridge/dialogue/PrayerTutorDialogue.java`), ported to `world::content` and checked against its own JVM corpus
(`oracle/prayer-tutor-dialogue`, `fixtures/prayer-tutor-dialogue`). Laid out by `tools/content_scaffold.py dialogue`; the recipe is
docs/content-porting.md.

## What is ported

TODO: the classes and members, and what the live world does with them (registration, the talk path).

## The corpus

`cargo xtask prayer-tutor-dialogue-oracle --check` (Python, JDK 11, the pinned reference and ConstLib) compiles the source unchanged
over the dialogue content kit and reproduces `fixtures/prayer-tutor-dialogue`; `cargo test -p rs09-server --test all suite::content_prayer_tutor_dialogue::`
replays it natively. TODO: the cases and their counts.

## Services

The calls the scaffold found outside the dialogue library, and what became of each:

- `interpreter.sendItemMessage(526,"")`: TODO (a service, a library call, or not a call)
- `interpreter.sendItemMessage(532,"")`: TODO (a service, a library call, or not a call)
- `interpreter.sendItemMessage(536,"")`: TODO (a service, a library call, or not a call)
- `switch(...)`: TODO (a service, a library call, or not a call)

## Not covered

TODO: what the corpus and the live binding do not establish.
