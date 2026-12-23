# Grand Exchange dashboard

## Rules for changes

Read this section before changing this area.

- `rs09-ge-dashboard` (crates/ge-dashboard) only reads the world's GE
  database: it opens `grandexchange.db` with `SQLITE_OPEN_READ_ONLY`, never
  creates, writes, migrates or vacuums it, never changes its journal mode
  and waits on a busy database (busy timeout plus retries) instead of
  failing. Everything it derives goes to its own history file.
- The GE schema belongs to the server (crates/server/src/world/grand_exchange/db.rs,
  docs/grand-exchange.md) and is not changed for the dashboard. The test
  `create_texts_match_the_server` checks the copied `CREATE TABLE` texts and
  the matcher's open-offer condition against the server sources; if the
  server's GE changes, update the dashboard to match, never the other way.
- The web UI (crates/ge-dashboard/web, embedded with `include_str!`) makes
  no external requests: no CDN, fonts, scripts or images from another
  origin. The server sends `Content-Security-Policy: default-src 'self'`,
  and the routing test checks the files for external URLs.
- Dependencies are pinned with `=` (rusqlite is the server's `=0.40.2`) or
  are workspace dependencies; the HTTP server is std only. Do not add a web
  framework or depend on rs09-server.
- Default bind is loopback. Anything reachable from other machines should
  run with `--auth` (or `RS09_GE_DASHBOARD_AUTH`); `/api/offers` shows
  `player_uid` only, no names or other player data.
- Run `cargo test -p rs09-ge-dashboard`, `cargo clippy -p rs09-ge-dashboard
  --all-targets -- -D warnings` and `cargo fmt --check`. UI changes: render
  it (for example against the demo data below) and look at it in light and
  dark mode.

## What it is

A separate binary next to the world. A sampler thread reads the GE database
every `--interval` seconds and appends a snapshot to the dashboard's own
SQLite history file; an HTTP server serves a JSON API and a single-page UI
with KPI tiles, charts of the market over time, a searchable, sortable item
table and an item page with price, stock and volume charts and the item's
open offers. The page refreshes every 30 seconds.

It is a monitoring tool, not part of the ported game: nothing in the
original server corresponds to it, and it changes nothing the world does.

**The data source.** `rs09-server --world` runs the Grand Exchange
(docs/grand-exchange.md, "In the live world") and writes
`grandexchange.db` in `grand_exchange_data_path` ("@data/eco": under the
world's data directory, `/opt/rs09/world/data/eco` on an installed host).
Until the world has started once and created the file, the dashboard
reports "GE database not found" (status banner, `/healthz` `degraded`) and
keeps retrying every interval; it starts recording as soon as the file
appears.

## Running

```bash
cargo build --release -p rs09-ge-dashboard
rs09-ge-dashboard --eco-data /opt/rs09/world/data/eco --history /opt/rs09/ge-dashboard/history.db
# open http://127.0.0.1:8090/
```

| Flag | Default | Meaning |
| --- | --- | --- |
| `--ge-db FILE` | `<eco-data>/grandexchange.db` | the GE database |
| `--eco-data DIR` | `data/eco` | the world's `paths.eco_data` (`GRAND_EXCHANGE_DATA_PATH`) |
| `--history FILE` | `ge-history.db` | the dashboard's own history (created, WAL mode) |
| `--interval SECS` | `60` | seconds between samples |
| `--retention-days N` | `90` | drop samples older than N days; `0` keeps everything |
| `--listen IP:PORT` | `127.0.0.1:8090` | HTTP address |
| `--item-names FILE` | none | JSON names: `{"4151": "Abyssal whip"}` or `[{"id": 4151, "name": "..."}]` |
| `--cache DIR` | none | read names from the revision 530 cache |
| `--auth USER:PASS` | env `RS09_GE_DASHBOARD_AUTH` | require HTTP basic auth (all routes but `/healthz`) |
| `--once` | | take one sample, print a line and exit |

Where the file is: `GEDB.init()` opens `GRAND_EXCHANGE_DATA_PATH +
"grandexchange.db"`, and `GRAND_EXCHANGE_DATA_PATH` is the config key
`paths.eco_data` (crates/server/src/config/schema.rs), `"@data/eco"` in the
original `worldprops/default.conf` (fixtures/config/default.conf). For
`rs09-server --world --data WORLD`, `live/boot.rs` rewrites `data_path` to
`WORLD/data`, so the file would be `WORLD/data/eco/grandexchange.db`:
`/opt/rs09/world/data/eco/grandexchange.db` on a host installed by
deploy/install.sh. A world configuration with another `eco_data` needs
`--eco-data` or `--ge-db` to match.

Names: with `--cache`, every item definition of archive 19 is decoded with
rs09-client-data's `ItemType` decoder (rs09-cache reads the store); a noted
item is named after its unnoted item with " (noted)". This path is
implemented but was not run against a real cache (none was available when
it was written); if it fails, the dashboard logs why and goes on. A JSON
file given as well overrides cache names. Items without a name show as
`Item <id>`.

Demo data: `cargo run -p rs09-ge-dashboard --example demo -- DIR` writes a
GE database with the server's schema, a week of history taken by the real
sampler over a made-up market, and `names.json`; then run the binary with
`--ge-db DIR/grandexchange.db --history DIR/history.db --item-names DIR/names.json`.

## What a sample records

Per item (every item in `bot_offers`, `price_index` or an open player
offer):

- bot stock: `sum(amount)` of `bot_offers` rows with `amount > 0`;
- open buy and sell offers: count and quantity remaining (`amount_total -
  amount_complete`) of player offers that are open by the matcher's own
  condition, `offer_state < 4 AND NOT offer_state = 2` (Pending, Registered,
  Updated; exchange.rs);
- best bid (highest open buy price) and best ask (lowest open sell price),
  player offers only (bot offers are priced by BotPrices at sale time and
  are not in the table);
- guide price (`price_index.value`) and `unique_trades`.

World totals per sample: items listed (bot stock or an open offer), total
bot stock, open offers (buy, sell), open quantities, and the **estimated
market value** = Σ (bot stock + open sell quantity) × guide price, the coins
the goods on offer are worth at guide price (buy offers are coins, not
goods, and are not counted).

### Volume

`player_offers` rows are never deleted, and `amount_complete` only grows.
The sampler keeps each uid's last seen `amount_complete` and
`total_coin_xc` (table `offer_seen`) and adds the increase to the offer's
item:

- buy offers: units traded (`qty`) and coins paid (`value`). Bots only sell
  (exchange.rs calls `tryExchangeWithBots` for buy offers only), so every
  trade fills exactly one player buy offer and `qty` is the traded quantity,
  whether the seller was a player or the bot stock.
- sell offers: `p2p_qty`, the player-to-player part.
- a uid seen for the first time counts from 0; a smaller count than last
  seen is taken as a different row under a reused uid (a replaced database)
  and counts from 0 too.
- `index_units`: the increase of `price_index.unique_trades` (which counts
  units, not trades). A decrease is the index's volume reset (price_index.rs
  `add_trade`); then the new value is counted, a lower bound.

The **first sample** of an empty history is a baseline: it stores the
offers' progress and counts no volume, so trades made before the dashboard
started do not show as one spike. Trades between two samples are counted in
the later one, so a chart's volume bar for time T covers the interval
ending at T.

### Compact history

- `samples`: one row per sample with the totals and the summed volume.
- `item_state`: a row for an item only when any of its values changed
  since its previous row. An item's value at a sample is its latest row at
  or before it (a step function). A quiet market adds a single `samples`
  row per interval.
- `item_volume`: a row only for items that traded in that interval.
- Retention: samples older than `--retention-days` are deleted with their
  volume rows and every older `item_state` row except each item's latest
  one before the cut, which stays as the baseline.

The history is the dashboard's own SQLite file in WAL mode; deleting it
starts over with a new baseline.

## API

All JSON. Time ranges (`range`) are `1h`, `6h`, `24h` (default), `7d`,
`30d` or `all`, measured back from the newest sample. Series are bucketed
to at most 360 points: state values take the bucket's last sample, volumes
are summed; `bucket` gives the width in seconds.

| Route | Answer |
| --- | --- |
| `GET /healthz` | `status` (`ok`/`degraded`), `last_sample`, `error`; no auth |
| `GET /api/summary?range=` | `ge` (path, ok, error, last sample), `current` and `start` totals, `window` (volume summed over the range), `series` of totals |
| `GET /api/items?q=&sort=&order=&limit=&scope=` | `total`, `items`: id, name, guide price, bot stock, open buy/sell offers and quantity, best bid/ask, `volume_24h`, `value_24h`, `p2p_24h`, `price_24h_ago`, `change_24h_pct`. `q` matches name (case-insensitive) or exact id; `sort` is one of name, id, price, stock, buy_qty, sell_qty, bid, ask, volume (default), value, change; `scope` `listed` (default: on the exchange now or traded in 24 h) or `all`; `limit` default 100, at most 5000 |
| `GET /api/items/<id>?range=` | `item` (the table row) and `series`: ts, guide price, best bid/ask, bot stock, open buy/sell quantity and offers, volume, value, p2p |
| `GET /api/offers?item=&limit=` | open player offers read live from the GE database: uid, `player_uid`, item, side, amounts, remaining, price, `time_stamp` (ms), state |

"24h" values in the item table are over the last 24 hours of history, or
since the history starts when it is shorter.

## Limits

- Sampling, not an event log: several changes within one interval show as
  one step, and an offer placed and fully filled between two samples shows
  only as volume.
- Best ask ignores bot stock (bots sell at BotPrices' price, which is not
  in the database).
- The HTTP server answers one request per connection (`Connection: close`),
  at most 64 at once; it is meant for a few people, not public traffic. No
  TLS: put it behind a reverse proxy for anything beyond a LAN.
- Item names from `--cache` are untested against a real cache (above).

## Deployment

deploy/rs09-ge-dashboard.service runs it as user `rs09` on a host set up by
deploy/install.sh, reading `/opt/rs09/world/data/eco/grandexchange.db` and
keeping its history in `/opt/rs09/ge-dashboard/`; see deploy/README.md.
