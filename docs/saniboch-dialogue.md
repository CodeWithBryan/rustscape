# Saniboch (`SanibochDialogue`)

The original `SanibochDialogue` (`content/region/karamja/brimhaven/dialogue/SanibochDialogue.java`), ported to
`world::content::brimhaven::saniboch_dialogue` and checked against its own JVM corpus (`oracle/saniboch-dialogue`,
`fixtures/saniboch-dialogue`). Laid out by `tools/content_scaffold.py dialogue`; the recipe is
docs/content-porting.md. Its calls outside the dialogue library are shared services the kit already answered, so it
has no Host of its own.

## What is ported

`SanibochDialogue`, the Java DialoguePlugin for Saniboch (1595) at the Brimhaven Dungeon's entrance: the greeting,
the four-option menu, the door (the 875-coin fee: already paid, no money, the fee menu with "Ok, here's 875 coins.",
"Never mind." and "Why is it worth the entry cost?"), the entrance and the tree lines, and stage 35, where
`SanibochPlugin` opens him with `open(1595, null, 35)` (`BrimhavenDungeonListeners`' own "pay" opens stage 10) (paid: the "already given me"
line; no money: the riff-raff exchange; with the coins: stage 12 handled as button 1, the payment).

The payment (stage 32): `remove(new Item(995, 875))`; only if it succeeds, "You pay Saniboch 875 coins." to the
chat, the attribute `saniboch:paid` = true and the item message (the coins model 6964, "You give Saniboch 875
coins."); otherwise `end()`.

Outside calls, all shared services: the player's attributes (`content::Services`), the inventory's `contains` and
`remove` and `PacketDispatch.sendMessage` (`lumbridge::tutors::Host`), and the interpreter's `sendItemMessage` (the
dialogue library). `saniboch:paid` is read as `getAttribute(key, false)`: a non-boolean value is the original's
ClassCastException (`d::Error::Cast`).

Its `PORT` is live: talking to Saniboch runs it. The live_world `saniboch` scenario
(`crates/server/tests/live_dialogues/saniboch.toml`) pays the fee with 1000 coins: 125 coins stay, the item message
and his thanks follow. The dialogue explorer topic `saniboch-dialogue` (`crates/headless/explore`) checks the fee
branch with and without coins. `SanibochPlugin`'s "pay" option, which opens him at stage 35, is ported with the
dungeon entrances (docs/dungeon-entrances.md), but live it is shadowed by `BrimhavenDungeonListeners`' own "pay"
(listeners run first), which opens him at stage 10; that class and its dungeon entrance, which reads
`saniboch:paid`, are ported with the agility corpus (docs/agility.md, live_world `brimdungeon` pays and enters).

## The corpus

`cargo xtask saniboch-dialogue-oracle --check` (Python, JDK 11, the pinned reference and ConstLib) compiles the source
unchanged over the dialogue content kit and reproduces `fixtures/saniboch-dialogue`; `cargo test -p rs09-server
--test all suite::content_dialogues::brimhaven::saniboch_dialogue` replays it natively. 549 cases: 19 designed and 530
injected failures; 2,225 actions, 45,261 recorded calls. The designed cases cover every option of both menus, the fee
paid, unpaid without coins, with 874 and with 875 coins, each answer of the fee menu, the three stage-35 branches
(also with a null NPC), a button out of the menu's range, a non-boolean `saniboch:paid`, and an unregistered key.

## Rules for changes

- Preserve the 549 cases. Keep the double space in "that tree  is growing", the attribute set only after a
  successful `remove`, `end()` when it fails, stage 35 re-entering `handle` with button 1 at stage 12, and the
  expressions of each line (HALF_GUILTY for the greeting, the kit's defaults elsewhere).

## Not covered

The original Container body (the kit's stand-in answers from the case); packet bytes; `SanibochPlugin` and the
dungeon entrance, which are separate classes (SanibochPlugin's corpus is fixtures/dungeon-entrances).
