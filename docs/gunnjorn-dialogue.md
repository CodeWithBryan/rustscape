# GunnjornDialogue

The original GunnjornDialogue (`content/region/fremennik/barbarianoutpost/dialogue/GunnjornDialogue.kt`), a listener port (docs/content-porting.md, "The listener kit"), checked against
its own JVM corpus (`oracle/gunnjorn-dialogue`, `fixtures/gunnjorn-dialogue`). Laid out by `tools/listener_scaffold.py`.

## What is ported

TODO: the registrations, the handlers and what the live world does with them.

## The corpus

`cargo xtask gunnjorn-dialogue-oracle --check` (Python, JDK 11, the pinned reference and ConstLib) compiles the source unchanged
over the listener kit and reproduces `fixtures/gunnjorn-dialogue`; `cargo test -p rs09-server --test all
suite::content_listeners::barbarianoutpost::gunnjorn_dialogue` replays it natively. TODO: the cases and their counts.

## Services

TODO: each call outside the listener and dialogue libraries and what it became.

## Not covered

TODO: what the corpus and the live binding do not establish.

## Rules for changes

TODO: the quirks to keep.
