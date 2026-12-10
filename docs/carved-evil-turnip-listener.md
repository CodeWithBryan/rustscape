# CarvedEvilTurnipListener

The original CarvedEvilTurnipListener (`content/global/skill/summoning/CarvedEvilTurnipListener.kt`, a class with
no package line), a listener port (docs/content-porting.md, "The listener kit"), checked against its own JVM corpus
(`oracle/carved-evil-turnip-listener`, `fixtures/carved-evil-turnip-listener`). Laid out by
`tools/listener_scaffold.py`. Code: `crates/server/src/world/content/global/carved_evil_turnip_listener.rs`.

## What is ported

`defineListeners()` registers one use-with listener, `onUseWith(IntType.ITEM, EVIL_TURNIP_12134, KNIFE_946)`. Its
handler removes the *used* item (`removeItem(player, used.asItem())`); when the removal succeeds it sends "You carve a
scary face into the evil turnip." and "Wooo! It's enough to give you nightmares." and answers
`addItem(player, CARVED_EVIL_TURNIP_12153)`; when the removal is refused it answers false and sends nothing.

The port is live (`live: true`): the world's ClassScanner walk (`install_ported_listeners`) registers it first, as
`scan.contentInterfaces` lists it first. A knife used on an evil turnip runs the listener through
`InteractionListeners.run`'s flipped lookup, so the turnip is the used node and is the item taken.

## The corpus

`cargo xtask carved-evil-turnip-listener-oracle --check` (Python, JDK 11, the pinned reference and ConstLib) compiles
the source unchanged over the listener kit and reproduces `fixtures/carved-evil-turnip-listener`; `cargo test -p
rs09-server --test all suite::content_listeners::global::carved_evil_turnip_listener` replays it natively. 14 cases (8
designed: the registration, a carve, the handler run with the nodes swapped, a refused removal, a full inventory, two
carves in a row, another item, a use before registration; 6 failure cases, each recorded call failing once), 26
actions, 45 recorded calls.

The source has no package line, so the kit's source lookup (by package path) cannot find it: `generate.py` maps the
bare `CarvedEvilTurnipListener.kt` to its pinned path in its own `_loaded_sources` and hands that to the kit; no kit
file changed.

## Services

`removeItem` (an `Item`, the inventory), `sendMessage` and `addItem` (the inventory) are the listener kit's
`api_remove_item`, `api_message` and `api_add_item`; live they are the world's inventory and chat.

## Live

live_world `carvedturnip` (`crates/server/tests/live_world/familiar_dialogues.rs`): a knife used on an evil turnip
takes the turnip, sends both messages and leaves a carved evil turnip; the knife stays.

## Not covered

Nothing in the class is unported. The corpus checks the handler; the flipped lookup is the listener registry's
(docs/content-porting.md) and is checked live only.

## Rules for changes

- The handler removes `used`, not the turnip by id: with the nodes swapped it would take the knife. Keep it; the
  registry's flipped lookup is what makes the knife-on-turnip case take the turnip.
- The two messages are sent only after a successful removal, and the handler's answer is `addItem`'s.
