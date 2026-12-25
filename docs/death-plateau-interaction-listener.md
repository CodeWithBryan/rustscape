# DeathPlateauInteractionListener

The original DeathPlateauInteractionListener (`content/region/asgarnia/burthorpe/quest/deathplateau/DeathPlateauInteractionListener.kt`), a listener port (docs/content-porting.md, "The listener kit"), checked against
its own JVM corpus (`oracle/death-plateau-interaction-listener`, `fixtures/death-plateau-interaction-listener`). Laid out by `tools/listener_scaffold.py`.

## What is ported

TODO: the registrations, the handlers and what the live world does with them.

## The corpus

`cargo xtask death-plateau-interaction-listener-oracle --check` (Python, JDK 11, the pinned reference and ConstLib) compiles the source unchanged
over the listener kit and reproduces `fixtures/death-plateau-interaction-listener`; `cargo test -p rs09-server --test all
suite::content_listeners::burthorpe::death_plateau_interaction_listener` replays it natively. TODO: the cases and their counts.

## Services

TODO: each call outside the listener and dialogue libraries and what it became.

## Not covered

TODO: what the corpus and the live binding do not establish.

## Rules for changes

TODO: the quirks to keep.
