# Grand Exchange

## Rules for changes

Read this section before changing this area: it lists the checks to run and what
must be preserved. It moved here word for word from AGENTS.md, whose index links it.

- For the Grand Exchange (world/grand_exchange: GEDB over SQLite, GrandExchange,
  GrandExchangeOffer, GrandExchangeRecords, GrandExchangeTimer.run, PriceIndex,
  GEGuidePrice, GEItemSet, BotPrices, GEAutoStock, StockMarket,
  GrandExchangeInterface, ExchangeItemSets, InterfaceContainer.generateItems
  and PacketProcessor's GESetOfferItem branch), run `cargo test -p rs09-server
  --test all suite::grand_exchange::` and `cargo xtask grand-exchange-oracle --check` with
  Python/JDK 11, plus the shops, trade, inventory, interfaces, input_prompt,
  ironman, startup and tick_driver suites. Preserve all 321 cases; database
  rows are compared, not file bytes. Keep the original SQL text, parameter
  types and prepared-versus-direct split (a prepare on a missing table fails
  before anything runs), the hashMapOf table order, xerial NULL reads, the
  bot amount clamps, the stable best-price sort, the older-offer price rule
  with ties to the buyer, the bot price at 110%, price-index volume resets,
  confirmOffer's Success after a failed buy dispatch, withdraw emptying the
  slot for other options, the slot-0-only collection check, parsePlayer's
  pops over the class-scan instance's records, generateItems' second key,
  the swallowed GE packet send, the Config writer's artificial-player skip
  and the worker that dies on its first exception. The DB is native
  (`rusqlite`, bundled); every other outside call is a required Host service
  with no default. The worker is `exchange::run_worker`, which the world must
  schedule.
- The live world installs the library in `world/live/ge.rs` (see "In the live
  world"). After changing it, `ge.rs`, the GE parts of `walk.rs`,
  `scenery.rs`, `talk.rs`, `buttons.rs`, `server.rs` or the GE save hook in
  `inner.rs`, run `RS09_LIVE_SCENARIOS=grandexchange cargo test -p rs09-server
  --test live_world -- --test-threads=1` (two players trade nature runes
  through the clerks and both collect) and `cargo test -p rs09-server --test
  all`. Keep the four scheduling differences listed there and nothing more:
  every other Host service is the world's own or a named refusal. The
  clerks' NPC options are by definition slot: 6528's "Exchange" is slot 3
  (slot 2 is empty).

## Overview

`world/grand_exchange` ports the Grand Exchange engine: the offer database
(GEDB over SQLite, with the original schema and statements), offers and their
states, matching between player offers and against bot stock, the price
index and guide prices, a player's offer records with the collection box and
history, the periodic notification timer, item sets, bot prices and the
start-up auto stock, and the interface handlers that drive it (StockMarket on
105/107/389, GrandExchangeInterface on 109/389/642/644/645, ExchangeItemSets)
plus PacketProcessor's `GESetOfferItem` branch. The library is installed in
the live world by `world/live/ge.rs` (see "In the live world"). Java is a
test oracle; nothing here runs it.

| Original | Rust | Scope |
| --- | --- | --- |
| `core/game/ge/GEDB.kt`, `integrations/sqlite/SQLiteProvider.kt` | `db.rs` | `init`/`initTables` in the `hashMapOf` iteration order (price_index, player_offers, bot_offers; a table of eight buckets), the three `CREATE TABLE` texts, `populateInitialPriceIndex` in `getDefinitions().values` order, xerial column reads (NULL as 0 or null), prepared versus direct statements |
| `GrandExchange.kt` | `exchange.rs` | `startup`, `boot` (`isRunning`), the worker loop body, `selectPotentialMatches`, `exchange`, `tryExchangeWithBots`, `dispatch` (including `I_AM_A_CHEATER`'s pulse), `addBotOffer`, `getRecommendedPrice`, `getOfferStats`, `getValidOffers`, `getBotOffers`, `getBotstockForId`, `getOfferByUid`, the three command definitions and bodies |
| `GrandExchangeOffer.kt`, `OfferState.java` | `offer.rs` | every member: the bot `amount`/`amountLeft` clamps, `addWithdrawItem`, `visualize`, `update`, `writeNew`, `encodeWithdraw`, `fromQuery`, `fromBotQuery`, `createBotOffer`, `cacheValue` |
| `GrandExchangeRecords.kt`, ContentAPI `hasAwaitingGrandExchangeCollections` | `records.rs` | `login`, `parsePlayer`, `savePlayer`, `openCollectionBox`, `visualizeRecords`, both `getOffer`, `openHistoryLog`, `init`, `hasActiveOffer`, `format`, `getInstance` |
| `PriceIndex.kt` | `price_index.rs` | every member and `PriceInfo` |
| `GrandExchangeTimer.kt` | `timer.rs` | `run` (the registration is `startup::timers`) |
| `GEGuidePrice.java`, `StringUtils.formatDisplayName` | `guide_price.rs` | `open`, `clear`, `GuideType` tables and `display` |
| `GEItemSet.java` | `item_sets.rs` | the 70 sets, `forId`, `getItemArray` |
| `BotPrices.kt`, `GEAutoStock.kt` | `bot_prices.rs`, `auto_stock.rs` | overrides and `autostock` |
| `StockMarket.kt`, PacketProcessor `GESetOfferItem` | `stock_market.rs` | the six listeners, `updateOfferValue/Amount`, `abortOffer`, `confirmOffer`, `getInventoryAmount`, `openFor`, `updateVarbits`, `withdraw`, `toMainInterface`, both input handlers |
| `GrandExchangeInterface.java` | `interface.rs` | `newInstance`, `handle` and its pulse body with the four handlers |
| `ExchangeItemSets.kt`, `InterfaceContainer.java` (`generateItems`, `generate`, `increment`) | `sets_interface.rs` | `onClose(645)`, `openFor`, the inventory listener |
| `GrandExchangePacket.java` | `ui.rs` | the opcode 116 writer |

## What is joined to native pieces

- Database: `Db` is a native SQLite file (`rusqlite` with its bundled
  SQLite). Every statement the original executes is executed with the same
  SQL text and bound parameters; `Host::statement` observes each one first.
  `Db::prepare` compiles where `prepareStatement` does, so a statement on a
  missing table fails before anything executes, as in the original.
- Containers: the player's inventory is the native container; removals,
  additions, `hasSpaceFor`, `getAmount`, `containItems`, `freeSlots` and
  `refresh` run the native code. ExchangeItemSets' listener is a native
  listener object (`SetsListener`).
- InterfaceManager: every open/close/chatbox/single-tab call is the native
  `world::interfaces` code with the GE's `interfaces::Context` (`ui.rs`).
- InterfaceListeners: `stock_market::define_interface_listeners` and
  `sets_interface::define_interface_listeners` register typed callbacks on
  the native registry; GrandExchangeInterface is a typed ComponentPlugin on
  the native component definitions (`interface::new_instance`).
- Input prompt: buttons 170 and 185 hand the host an `InputScript` for the
  native `input_prompt::send`; `stock_market::run_input` is the handler body.
- Ironman: `openFor`'s restriction is the native manager. Item definitions
  (values, alchemy values, notes, tradeability, names) are native.

## Behaviour that matters for gameplay

- Matching runs in the worker: an offer is written, read back by uid, then
  matched against the open player offers of the other side sorted best price
  first (stable: equal prices keep row order); a player's buy offer with
  anything left then meets the first bot row of the item. A trade happens
  only when the buyer pays at least the seller's price; the older offer's
  price is used (a seller newer than the buyer is paid the buyer's price,
  otherwise the buyer pays the seller's price and the difference is refunded).
  Equal time stamps count as the buyer being newer. Amounts and coins wrap.
- Bot stock is clamped to `BOTSTOCK_LIMIT` through the `amount` getter, so
  a bot row is written back as `limit - completed`. Bot offers are sold at
  110% of the larger of the guide price and the bot price. An artificial
  player's offers become bot offers of the shared "2009scape" account.
- The price index moves only when the two sides are different accounts and
  (unless `BOTS_INFLUENCE_PRICE_INDEX`) neither is a bot; its volume resets to
  a tenth of the threshold of the price band (500/1,000/2,500/10,000).
- `confirmOffer` returns Success for a buy offer whose dispatch fails (the
  coins are kept and nothing is queued); a sell offer is taken unnoted first,
  then as notes. `withdraw` with an option other than 155 or 196 empties the
  slot without giving anything. Ring of wealth (i) ids are withdrawn as 2572.
- `hasAwaitingGrandExchangeCollections` only ever looks at slot 0, so the
  timer's notice depends on slot 0 alone.
- `parsePlayer` gives rows saved with slot -1 the slots that are free in the
  class-scan instance's own records (always all six), so fewer than six such
  rows end in NoSuchElementException after the first ones are placed.
- InterfaceContainer: `generateItems` sends with one key and returns the
  next, which is what "container-key" holds.
- An exception inside the worker ends the thread: later offers stay queued.

## Evidence

`cargo xtask grand-exchange-oracle` compiles the eleven `core/game/ge`
sources, StockMarket, GrandExchangeInterface, ExchangeItemSets,
InterfaceContainer, GrandExchangePacket and the interface, container, input
and packet classes the shops oracle uses, all unchanged, with Kotlin 1.8.20,
and runs them on JDK 11 with the pinned sqlite-jdbc 3.36.0.3 over a real
database file per case, each case in a fresh class loader. SQLiteProvider is
its original text without the coroutine members, its connection wrapped by a
proxy that records each statement with its bound parameters. The fixture's
`scope` lists every inserted original text and recording adapter.

The corpus has 321 cases with 4,174 actions (1,550 button presses, 487
inputs, 377 worker runs, 82 pulse runs, 82 timer runs), in which the original
makes 52,104 recorded calls, 22,465 of them SQL statements of 28 kinds, and
records 61 injected failures. After every action it records the result or
exception class, the calls in order (frames byte for byte, statements with
their parameters, clock reads, Repository lookups) and the state: each
player's inventory and listeners, interface manager, GE attributes (the
temporary offer, records with slots and history, guide type, container key,
item-set listener, input prompt), every reachable offer with identity labels
(so aliasing is compared), the pending queue, the class-scan records, the
pulses, the worker state, InterfaceContainer.index and, when changed, every
row of every table (`quote()` of each column, in rowid order) and
`sqlite_master`. `crates/server/tests/grand_exchange.rs` replays every case
on the native library over its own database file and compares all of it.

```powershell
cargo test -p rs09-server --test all suite::grand_exchange::
cargo xtask grand-exchange-oracle --check --python PATH_TO_PYTHON --java-home PATH_TO_JDK11
```

The generator never downloads. It needs the pinned Kotlin jars in
`runs/kotlin-1.8.20`, json-simple and sqlite-jdbc in `runs/grand-exchange-oracle`
or any other `runs/*-oracle` folder (hashes checked against
`oracle/auth/json.lock.json` and `oracle/world-trace/artifacts.lock.json`).

## Required services

`grand_exchange::Host` lists them, with no defaults: the world's GE tables,
definitions and their map order, the container factory,
`System.currentTimeMillis`, the five ServerConstants, the file read of
`autostock.json`, logging, `SystemLogger.logGE`, the statement observer, the
InterfaceListeners registry, the worker start, `GameWorld.Pulser.submit`,
`sendGrandExchangeNews`, `Discord.postNewOffer`, `PlayerDetails.getDetails`,
`Repository.uid_map` and `Repository.players`, examine text, CS2 mapping 1089;
the player's uid, name, artificial flag, inventory, Ironman manager,
interface manager, bank PIN state and the six GE attributes; the messages
(`Player`/`PacketDispatch.sendMessage`, ContentAPI `sendMessage`, `notify`),
the session write, `setVarp`, `playAudio`, `playJingle`, the input dialogue,
other container listeners and InterfaceListeners callbacks, and the
InterfaceManager services listed in `ui.rs`.

## Differences from the original

- Failures are categories; JVM exception messages are not compared.
- The worker is a function the world calls (`exchange::run_worker`); the
  original runs it on its own thread concurrently with the world thread. The
  corpus runs it at chosen points on one thread.
- SQLiteProvider's lock and connection count are not modelled: after an
  exception inside `GEDB.run` the original never closes its connection again
  and, with two threads, a later `unlock` can fail. The corpus includes
  exceptions inside open result sets (the bot match, uid and stats reads);
  the database contents match there, but the cross-thread lock failure is
  not reproduced.
- The native SQLite is the one `rusqlite` 0.40.2 bundles, newer than the
  driver's 3.36.0; the statements used behave the same and the corpus
  compares every row.
- Column reads of REAL and TEXT values follow SQLite's conversions only for
  the values these classes can meet.
- The replay test turns on `db::set_synchronous_off`, so its databases use
  `PRAGMA synchronous = OFF` (a test/tool switch, off by default; the original
  and the native default keep SQLite's FULL). This changes durability after a
  crash only, not rows or statement results; on Windows it cuts the replay
  from about 123 to 16 seconds, since every autocommitted statement otherwise
  waits on a disk flush. The JVM side of the corpus is unchanged.

## Not covered

Concurrency between the worker and the world thread, the clerk/tutor
dialogues and other content callers (`openGrandExchange`, `GEGuidePrice.open`
callers, the Varrock shortcut, bots), the real InventoryListener, GameMessage
bytes, examine text, the real item cache, the Discord webhook, the
processIfAction checks before a button reaches the listeners, and command
dispatch (the three bodies are compared, not their registration in the
command system).

## In the live world

`world/live/ge.rs` installs the library at start-up (`boot.rs`, after the
summoning install): `GrandExchange.startup()` over
`grand_exchange_data_path` (made absolute against the world directory, as
the save path is, and created if missing; the database is
`grandexchange.db` there), the CS2 mapping 1089 for the item sets, the two
InterfaceListeners definitions, `GrandExchangeInterface.newInstance`, and
GrandExchangePlugin's options: booth 28089 (use, exchange, collect,
history, sets; "use" opens the clerk's dialogue with a new clerk NPC, as the
original's `NPC.create(6528, ...)`), the clerks 6528 to 6531 (exchange,
history, sets), the guides 6523 to 6527 (their info options) and
GENPCPlugin's 6533 "collect". Their destinations are the original's
`getDestination` overrides (the tile in front of the clerk by its facing;
the booth's when the player stands within two tiles). The clerk and tutor
dialogues (docs/grand-exchange-clerk.md, docs/grand-exchange-tutor.md) open
the same interfaces.

`GeHost` is `grand_exchange::Host` over the world: the world's items and
their map order, the player's inventory, interfaces, varps, audio, jingles,
messages, iron man state and bank PIN state, the world's news (honouring
global chat and the news mute), the active players by uid, and the input
prompts (made by the live world right after the call, through the
dialogue's input script). The GE packet (`GESetOfferItem`), the buttons of
105/107/389 (StockMarket) and the plugin interfaces (109, 642, 644, 645)
are routed to it. Login runs `GrandExchangeRecords.login` and the
PersistPlayer hook parses and saves "ge-history" with the player's save.
The shops' player stock clear calls `addBotOffer`.

Refused by name (logged, never a silent success): the bank PIN entry
interface from the exchange, `PlayerDetails.getDetails` for artificial players' shared account
(there are no bots in this world), CS2 mappings other than 1089 and
container listeners other than the inventory's and the GE's.
`Discord.postNewOffer` returns at its URL check, as the original does with
no webhook configured. `GEAutoStock` runs only when
`ServerConstants.GE_AUTOSTOCK_ENABLED` is set, which, as in the original,
it never is (ServerConfigParser reads `world.autostock_ge` into the world
settings, not the constant).

Scheduling differences, all the live world's (the library is unchanged):
- The worker is not a thread: `exchange::run_worker` runs on the world
  thread right after each GE call that queued an offer, so an offer is
  matched before the call that placed it returns to the player.
- The GE's pulses (GrandExchangeInterface's one-tick pulse, the cheat
  pulse) run from the world's tick, not the world's pulse runner.
- GrandExchangeTimer runs every 500 ticks per player from the same tick
  hook, not from the player's TimerManager.
- ExchangeItemSets' inventory listener is marked by an inventory change
  made outside the GE and redrawn at the end of that tick.

Not installed: the three GE commands in the command system, the Varrock
shortcut and bot traders. The web dashboard (docs/ge-dashboard.md) reads
the same database.
