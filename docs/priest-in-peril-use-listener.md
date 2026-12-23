# PriestInPerilUseListener

The original PriestInPerilUseListener (`content/region/misthalin/quest/priestinperil/PriestInPerilUseListener.kt`), a listener port (docs/content-porting.md, "The listener kit"), checked against
its own JVM corpus (`oracle/priest-in-peril-use-listener`, `fixtures/priest-in-peril-use-listener`). Laid out by `tools/listener_scaffold.py`.

## What is ported

TODO: the registrations, the handlers and what the live world does with them.

## The corpus

`cargo xtask priest-in-peril-use-listener-oracle --check` (Python, JDK 11, the pinned reference and ConstLib) compiles the source unchanged
over the listener kit and reproduces `fixtures/priest-in-peril-use-listener`; `cargo test -p rs09-server --test all
suite::content_listeners::misthalin::priest_in_peril_use_listener` replays it natively. TODO: the cases and their counts.

## Services

TODO: each call outside the listener and dialogue libraries and what it became.

## Not covered

TODO: what the corpus and the live binding do not establish.

## Rules for changes

TODO: the quirks to keep.
