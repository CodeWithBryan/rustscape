# JossikLighthouseDialogue

The original JossikLighthouseDialogue (`content/region/fremennik/lighthouse/quest/horror/JossikLighthouseDialogue.kt`), a listener port (docs/content-porting.md, "The listener kit"), checked against
its own JVM corpus (`oracle/jossik-lighthouse-dialogue`, `fixtures/jossik-lighthouse-dialogue`). Laid out by `tools/listener_scaffold.py`.

## What is ported

TODO: the registrations, the handlers and what the live world does with them.

## The corpus

`cargo xtask jossik-lighthouse-dialogue-oracle --check` (Python, JDK 11, the pinned reference and ConstLib) compiles the source unchanged
over the listener kit and reproduces `fixtures/jossik-lighthouse-dialogue`; `cargo test -p rs09-server --test all
suite::content_listeners::lighthouse::jossik_lighthouse_dialogue` replays it natively. TODO: the cases and their counts.

## Services

TODO: each call outside the listener and dialogue libraries and what it became.

## Not covered

TODO: what the corpus and the live binding do not establish.

## Rules for changes

TODO: the quirks to keep.
