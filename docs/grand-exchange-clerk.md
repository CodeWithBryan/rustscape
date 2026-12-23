# Grand Exchange clerks (`GrandExchangeClerk`)

The original `GrandExchangeClerk` (`content/region/misthalin/varrock/dialogue/GrandExchangeClerk.java`), ported to
`world::content::varrock::grand_exchange_clerk` and checked against its own JVM corpus (`oracle/grand-exchange-clerk`,
`fixtures/grand-exchange-clerk`). Laid out by `tools/content_scaffold.py dialogue`; the recipe is
docs/content-porting.md.

## What is ported

`GrandExchangeClerk`, a Java DialoguePlugin for the four Grand Exchange clerks (6528-6531) in the desk at the
centre of the Grand Exchange: `getIds`, `newInstance`, `open` (`args[0]` becomes the NPC only when it is one:
`args.length > 0 && args[0] instanceof NPC`; otherwise `npc` stays null and DialoguePlugin's `npc(...)` speaks as
`getIds()[0]`, 6528), "Hi there." (the player, HALF_GUILTY) and stage 0, and `handle`: the salutation
(`player.isMale()`, "sir" or "madam", read on **every** Continue before the stage switch), the greeting, the five
options, the player's line for each (the third is "Can I see history of my offers?", not the option's text), the
clerk's answer, and for the first four `end()` followed by the Grand Exchange call:

| Option | Call after `end()` | Interface (once the Grand Exchange is installed) |
| --- | --- | --- |
| I want to access the Grand Exchange, please. | `StockMarket.openFor(player)` | 105 |
| I want to collect my items. | `GrandExchangeRecords.getInstance(player).openCollectionBox()` | 109 |
| Can I see a history of my offers? | `GrandExchangeRecords.getInstance(player).openHistoryLog(player)` | 643 |
| Can you help me with item sets? | `ExchangeItemSets.openFor(player)` | 645 |
| I'm fine, actually. | none | - |

Its `PORT` is live: `Live::install_ported` registers it at boot and Talk-to (NPCTalkListener's
`DialogueInterpreter.open(id, npc)`) opens it.

## The corpus

`cargo xtask grand-exchange-clerk-oracle --check` (Python, JDK 11, the pinned reference and ConstLib) compiles the
source unchanged over the dialogue content kit and reproduces `fixtures/grand-exchange-clerk`; `cargo test -p
rs09-server --test all suite::content_dialogues::varrock::grand_exchange_clerk` replays it natively. 757 cases: 44
designed and 713 injected failures; 3,749 actions, 85,143 recorded calls. The designed cases: the open, the male and
female greetings, the options; each option's player line, answer, end and a Continue after the end (the last one
fails with Null: the interpreter is gone); each option to its end for a female player; the three other ids; `open`
with no NPC, no arguments, a string, null, the NPC with an extra argument and another NPC; a button outside the
options and button 1; an unregistered key; a close at the start and at the options; registration alone.

Of the 713 failures, 6 fail the content's own Grand Exchange calls (`StockMarket.openFor`,
`GrandExchangeRecords.getInstance` twice, `openCollectionBox`, `openHistoryLog`, `ExchangeItemSets.openFor`) and 37
the `isMale` read (the content's salutation and the core's own reads share the name); the rest fail calls of the
dialogue core on the clerk's path.

## Services

- The four Grand Exchange calls are this port's own `Host` (`stock_market_open_for`, `records_open_collection_box`,
  `records_open_history_log`, `exchange_item_sets_open_for`), each on the dialogue's player. The kit records them
  with new stand-ins of their own (`oracle/content-kit/stand-ins/core/game/ge/GrandExchangeRecords.java`,
  `content/global/handlers/iface/ge/StockMarket.java` and `ExchangeItemSets.java`; no other port loads them, so no
  other provenance changed): `StockMarket.openFor` and `ExchangeItemSets.openFor` with the player's oid,
  `GrandExchangeRecords.getInstance` with the player's oid, then `openCollectionBox` (the records' player) or
  `openHistoryLog` (the records' player and the argument). The recording host's block in
  `oracle/content-kit/hosts.rs` records the same. Live (`world/live/ported/grand_exchange_clerk.rs`) each goes to
  the live world's Grand Exchange entry point in `world/live/ge.rs`: `Live::ge_open_stock_market`,
  `ge_open_collection_box` (shared with ContentAPI `openGrandExchangeCollectionBox`), `ge_open_history_log` and
  `ge_open_item_sets`, which open the interface after the dialogue has ended (docs/grand-exchange.md, "In the live
  world"). In a world where the Grand Exchange did not start each refuses by name.
- `player.isMale()` is the dialogue host's read.

## Live

The live_world `geclerk` scenario (`crates/server/tests/live_dialogues/geclerk.toml`) talks to 6528 over the
protocol: the greeting, the five options and "I'm fine, actually." to the Continue that ends it. The scenario
format cannot check an interface opened after the dialogue; the explorer target
(`crates/headless/explore/grand-exchange-clerk.toml`) takes every option, and its `reach` lists the four answers.
The four Grand Exchange paths end `interface`: they open 105, 109, 643 and 645 (explorer run: 5 paths, 1 closed,
4 interface, worst ok).

Both log the character in **inside** the desk, on the tile south of 6528. From outside the desk, Talk-to's
`DestinationFlag.ENTITY` picks the tile south of the clerk (its suggestion, and no other side passes the traversal
check across the desk), which the player cannot reach, as in the original. The original's Exchange, History and
Sets NPC options (and Use on the booth, 28089, which opens this dialogue for 6528) are `GrandExchangePlugin`
(`content/region/misthalin/varrock/handlers`), whose `getDestination` sends the player to the tile the clerk faces;
it is not part of this port.

## Rules for changes

- Preserve the 757 cases. Read the salutation (`isMale`) at the top of every `handle`, before the stage switch.
- Keep `end()` before each Grand Exchange call, and `getInstance` recorded before `openCollectionBox` and
  `openHistoryLog` (a failing `getInstance` opens nothing).
- Keep the four `Live` entry points' signatures in `world/live/ge.rs`; after changing them run
  `RS09_EXPLORE=grand-exchange-clerk` (four `interface` paths) and the live_world `grandexchange` scenario.

## Not covered

Packet bytes, real interfaces or definitions (the corpus); what the Grand Exchange interfaces do (the Grand Exchange
port's corpora); `GrandExchangePlugin` and its NPC and booth options.
