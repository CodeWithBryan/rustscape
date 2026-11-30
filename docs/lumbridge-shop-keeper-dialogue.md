# `LumbridgeShopKeeperDialogue`

The original `LumbridgeShopKeeperDialogue` (`content/region/misthalin/lumbridge/dialogue/LumbridgeShopKeeperDialogue.java`), ported to `world::content` and checked against its own JVM corpus
(`oracle/lumbridge-shop-keeper-dialogue`, `fixtures/lumbridge-shop-keeper-dialogue`). Laid out by `tools/content_scaffold.py dialogue`; the recipe is
docs/content-porting.md.

## What is ported

TODO: the classes and members, and what the live world does with them (registration, the talk path).

## The corpus

`cargo xtask lumbridge-shop-keeper-dialogue-oracle --check` (Python, JDK 11, the pinned reference and ConstLib) compiles the source unchanged
over the dialogue content kit and reproduces `fixtures/lumbridge-shop-keeper-dialogue`; `cargo test -p rs09-server --test all suite::content_dialogues::lumbridge::lumbridge_shop_keeper_dialogue`
replays it natively. TODO: the cases and their counts.

## Services

The calls the scaffold found outside the dialogue library, and what became of each:

- `npc.openShop(player) (shared: content::Services::open_shop)`: TODO (a service, a library call, or not a call)

## Not covered

TODO: what the corpus and the live binding do not establish.
