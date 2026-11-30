# `CandleSellerDialogue`

The original `CandleSellerDialogue` (`content/region/misthalin/lumbridge/dialogue/CandleSellerDialogue.java`), ported to `world::content` and checked against its own JVM corpus
(`oracle/candle-seller-dialogue`, `fixtures/candle-seller-dialogue`). Laid out by `tools/content_scaffold.py dialogue`; the recipe is
docs/content-porting.md.

## What is ported

TODO: the classes and members, and what the live world does with them (registration, the talk path).

## The corpus

`cargo xtask candle-seller-dialogue-oracle --check` (Python, JDK 11, the pinned reference and ConstLib) compiles the source unchanged
over the dialogue content kit and reproduces `fixtures/candle-seller-dialogue`; `cargo test -p rs09-server --test all suite::content_dialogues::candle_seller_dialogue`
replays it natively. TODO: the cases and their counts.

## Services

The calls the scaffold found outside the dialogue library, and what became of each:

- `player.getInventory().freeSlots() (shared: tutors::Host::free_slots)`: TODO (a service, a library call, or not a call)
- `player.getPacketDispatch().sendMessage("") (shared: tutors::dispatch_message (the dialogue host))`: TODO (a service, a library call, or not a call)
- `player.getInventory().contains(995,1000) (shared: tutors::Host::inventory_contains)`: TODO (a service, a library call, or not a call)
- `player.getInventory().remove(COINS) (shared: tutors::Host::inventory_remove)`: TODO (a service, a library call, or not a call)
- `player.getInventory().add (shared: tutors::Host::add_item)`: TODO (a service, a library call, or not a call)
- `player.getInventory().add(CANDLE) (shared: tutors::Host::add_item)`: TODO (a service, a library call, or not a call)

## Not covered

TODO: what the corpus and the live binding do not establish.
