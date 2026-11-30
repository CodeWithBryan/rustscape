# The candle seller (`CandleSellerDialogue`)

The original `CandleSellerDialogue` (`content/region/misthalin/lumbridge/dialogue/CandleSellerDialogue.java`), ported
to `world::content::lumbridge::candle_seller_dialogue` and checked against its own JVM corpus
(`oracle/candle-seller-dialogue`, `fixtures/candle-seller-dialogue`). Laid out by `tools/content_scaffold.py dialogue`;
the recipe is docs/content-porting.md. It is one of the two proof ports of the per-port layout
(docs/lumbridge-census.md): it added its own files and one line in `world/content/lumbridge/mod.rs`, and edited no
other shared file. Its calls outside the dialogue library are shared services the kit already answered.

## What is ported

`CandleSellerDialogue`, a Java DialoguePlugin for the candle seller (1834, by the Lumbridge swamp caves): the offer
("Do you want a lit candle for 1000 gold?"), the three options, the haggle (three lines and a second menu), the
lantern lecture (seven lines and a last menu) and the three ways to buy:

- the first "Yes please." (stage 800): `freeSlots() == 0` ends the dialogue and then sends "You don't have enough
  inventory space to buy a candle." (stage unchanged); otherwise `contains(995, 1000)` is asked, again, and then
  `remove(COINS)` (its answer discarded) and `add(new Item(33, 1))`;
- "All right, you win" (stage 350) and the lecture's last menu (stage 290): the same room and coin checks, then
  `if (remove(COINS))` adds the static `CANDLE`; the NPC's "Here you go then." is HAPPY at 350 and FRIENDLY at 290.

Outside calls, all shared services (`lumbridge::tutors::Host`): the inventory's `freeSlots`, `contains`, `remove` and
`add`, and `PacketDispatch.sendMessage`. `COINS` and `CANDLE` are static constants (`tutors::Host::constant_item`, not
recorded). The original's "Oce" and "to complicated" are kept.

Its `PORT` is live. The live_world `candleseller` scenario (`crates/server/tests/live_dialogues/candleseller.toml`)
buys a candle with 1000 coins through the first "Yes please.": the coins leave the inventory, which then holds the
candle (33) alone, and the dialogue runs to its end.

## The corpus

`cargo xtask candle-seller-dialogue-oracle --check` (Python, JDK 11, the pinned reference and ConstLib) compiles the
source unchanged over the dialogue content kit and reproduces `fixtures/candle-seller-dialogue`; `cargo test -p
rs09-server --test all suite::content_dialogues::lumbridge::candle_seller_dialogue` replays it natively. 793 cases: 36 designed and
757 injected failures; 7,361 actions, 225,837 recorded calls. The designed cases cover each way to buy with 1000
coins, with 999 and with no free slot, every line to the end and past it, the refusals, buttons outside each menu's
range, an unregistered key, an open without an NPC, a close mid-way and registration alone. 26 of the failures fail
the candle seller's own calls (`freeSlots` 9, `invContains` 7, `invRemove` 3, `add` 3, `dmessage` 3, `newItem` 1); the
rest fail calls of the dialogue core on its path. The inventory is the kit's Container stand-in (answers from the
case), not the original Container: the corpus checks the dialogue's calls and their order, not the container's body.

## Rules for changes

- Preserve the 793 cases. Keep the doubled `contains` and the discarded `remove` of stage 800 against the
  `if (remove(COINS))` of 350/290, `end()` before the no-room message, the stage left unchanged after it, the new Item
  at 800 against the static `CANDLE` elsewhere, and the expressions of each line.

## Not covered

The original Container body and live container behaviour beyond the scenario's one purchase; packet bytes.
