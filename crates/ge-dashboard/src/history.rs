//! The dashboard's own history file: one row per sample with the world
//! totals, per-item state rows written only when an item's state changed
//! since its previous row, per-item volume rows only when something traded,
//! and the last seen progress of every player offer (to derive volume).
//!
//! An item's value at any sample is its latest `item_state` row at or before
//! that sample (a step function). Pruning (`--retention-days`) deletes old
//! samples and volume rows and every old state row except each item's latest
//! one before the cut, which stays as the baseline.
use crate::ge::{ItemNow, Snapshot};
use rusqlite::{Connection, OptionalExtension, params};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;

pub const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS meta(key TEXT PRIMARY KEY, value TEXT);
CREATE TABLE IF NOT EXISTS samples(
    id INTEGER PRIMARY KEY,
    ts INTEGER NOT NULL,
    items_listed INTEGER NOT NULL,
    bot_stock INTEGER NOT NULL,
    open_offers INTEGER NOT NULL,
    open_buy_offers INTEGER NOT NULL,
    open_sell_offers INTEGER NOT NULL,
    open_buy_qty INTEGER NOT NULL,
    open_sell_qty INTEGER NOT NULL,
    market_value INTEGER NOT NULL,
    traded_qty INTEGER NOT NULL,
    traded_value INTEGER NOT NULL,
    p2p_qty INTEGER NOT NULL,
    index_units INTEGER NOT NULL);
CREATE INDEX IF NOT EXISTS samples_ts ON samples(ts);
CREATE TABLE IF NOT EXISTS item_state(
    item_id INTEGER NOT NULL,
    sample_id INTEGER NOT NULL,
    bot_stock INTEGER NOT NULL,
    buy_offers INTEGER NOT NULL,
    buy_qty INTEGER NOT NULL,
    sell_offers INTEGER NOT NULL,
    sell_qty INTEGER NOT NULL,
    best_buy INTEGER,
    best_sell INTEGER,
    guide_price INTEGER,
    unique_trades INTEGER,
    PRIMARY KEY(item_id, sample_id)) WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS item_volume(
    item_id INTEGER NOT NULL,
    sample_id INTEGER NOT NULL,
    qty INTEGER NOT NULL,
    value INTEGER NOT NULL,
    p2p_qty INTEGER NOT NULL,
    index_units INTEGER NOT NULL,
    PRIMARY KEY(item_id, sample_id)) WITHOUT ROWID;
CREATE INDEX IF NOT EXISTS item_volume_sample ON item_volume(sample_id);
CREATE TABLE IF NOT EXISTS offer_seen(
    uid INTEGER PRIMARY KEY,
    amount_complete INTEGER NOT NULL,
    coins INTEGER NOT NULL);
";

pub fn open(path: &Path) -> rusqlite::Result<Connection> {
    let conn = Connection::open(path)?;
    conn.busy_timeout(std::time::Duration::from_secs(5))?;
    // The dashboard's own file: WAL lets the HTTP readers and the sampler overlap.
    conn.pragma_update(None, "journal_mode", "WAL")?;
    conn.execute_batch(SCHEMA)?;
    Ok(conn)
}

/// What one item traded between two samples.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Volume {
    /// Units bought by players: the sum of `amount_complete` increases of
    /// buy offers. Bots only sell, so every trade has exactly one player
    /// buy offer and this is the traded quantity.
    pub qty: i64,
    /// Coins paid: the `total_coin_xc` increases of those buy offers.
    pub value: i64,
    /// Units sold by players (the player-to-player part of `qty`).
    pub p2p_qty: i64,
    /// `price_index.unique_trades` increase (units the price index counted).
    /// A decrease is the index's volume reset; then the new value is counted
    /// (a lower bound).
    pub index_units: i64,
}
impl Volume {
    fn is_zero(&self) -> bool {
        *self == Self::default()
    }
}

/// One sample's outcome.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SampleResult {
    pub sample_id: i64,
    pub ts: i64,
    pub changed_items: usize,
    pub volume: BTreeMap<i64, Volume>,
    /// The first sample only records a baseline: no volume.
    pub baseline: bool,
}

fn state_of(row: &rusqlite::Row<'_>, offset: usize) -> rusqlite::Result<ItemNow> {
    Ok(ItemNow {
        bot_stock: row.get(offset)?,
        buy_offers: row.get(offset + 1)?,
        buy_qty: row.get(offset + 2)?,
        sell_offers: row.get(offset + 3)?,
        sell_qty: row.get(offset + 4)?,
        best_buy: row.get(offset + 5)?,
        best_sell: row.get(offset + 6)?,
        guide_price: row.get(offset + 7)?,
        unique_trades: row.get(offset + 8)?,
    })
}
const STATE_COLUMNS: &str = "bot_stock, buy_offers, buy_qty, sell_offers, sell_qty, best_buy, best_sell, guide_price, unique_trades";

/// Every item's latest state row.
pub fn latest_states(conn: &Connection) -> rusqlite::Result<BTreeMap<i64, ItemNow>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT s.item_id, {STATE_COLUMNS} FROM item_state s \
         JOIN (SELECT item_id, max(sample_id) AS m FROM item_state GROUP BY item_id) l \
         ON s.item_id = l.item_id AND s.sample_id = l.m"
    ))?;
    let rows = stmt.query_map([], |row| Ok((row.get(0)?, state_of(row, 1)?)))?;
    rows.collect()
}

/// Every item's latest state row at or before `sample_id`.
pub fn states_at(conn: &Connection, sample_id: i64) -> rusqlite::Result<BTreeMap<i64, ItemNow>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT s.item_id, {STATE_COLUMNS} FROM item_state s \
         JOIN (SELECT item_id, max(sample_id) AS m FROM item_state WHERE sample_id <= ?1 GROUP BY item_id) l \
         ON s.item_id = l.item_id AND s.sample_id = l.m"
    ))?;
    let rows = stmt.query_map([sample_id], |row| Ok((row.get(0)?, state_of(row, 1)?)))?;
    rows.collect()
}

/// Appends one sample of `snapshot` taken at `ts` (unix seconds).
pub fn record(
    conn: &mut Connection,
    snapshot: &Snapshot,
    ts: i64,
) -> rusqlite::Result<SampleResult> {
    let tx = conn.transaction()?;
    let baseline = tx.query_row("SELECT count(*) FROM samples", [], |r| r.get::<_, i64>(0))? == 0;
    let previous = latest_states(&tx)?;

    // Volume from offer progress.
    let mut seen: HashMap<i64, (i64, i64)> = HashMap::new();
    {
        let mut stmt = tx.prepare("SELECT uid, amount_complete, coins FROM offer_seen")?;
        let mut rows = stmt.query([])?;
        while let Some(row) = rows.next()? {
            seen.insert(row.get(0)?, (row.get(1)?, row.get(2)?));
        }
    }
    let mut volume: BTreeMap<i64, Volume> = BTreeMap::new();
    {
        let mut upsert = tx.prepare(
            "INSERT INTO offer_seen(uid, amount_complete, coins) VALUES (?1, ?2, ?3) \
             ON CONFLICT(uid) DO UPDATE SET amount_complete = ?2, coins = ?3",
        )?;
        let mut present = BTreeSet::new();
        for p in &snapshot.progress {
            present.insert(p.uid);
            let before = seen.get(&p.uid).copied();
            if before == Some((p.amount_complete, p.total_coin_xc)) {
                continue;
            }
            upsert.execute(params![p.uid, p.amount_complete, p.total_coin_xc])?;
            if baseline {
                continue;
            }
            let (done, coins) = before.unwrap_or((0, 0));
            // A smaller count than last seen is a different row under a
            // reused uid (a replaced database): count it from zero.
            let (d_qty, d_coins) = if p.amount_complete < done {
                (p.amount_complete, p.total_coin_xc)
            } else {
                (p.amount_complete - done, (p.total_coin_xc - coins).max(0))
            };
            if d_qty <= 0 {
                continue;
            }
            let v = volume.entry(p.item_id).or_default();
            if p.is_sale {
                v.p2p_qty += d_qty;
            } else {
                v.qty += d_qty;
                v.value += d_coins;
            }
        }
        let gone: Vec<i64> = seen
            .keys()
            .filter(|u| !present.contains(u))
            .copied()
            .collect();
        let mut delete = tx.prepare("DELETE FROM offer_seen WHERE uid = ?1")?;
        for uid in gone {
            delete.execute([uid])?;
        }
    }

    // Price-index unit deltas, and which items changed.
    let mut changed: Vec<(i64, ItemNow)> = Vec::new();
    let ids: BTreeSet<i64> = snapshot
        .items
        .keys()
        .chain(previous.keys())
        .copied()
        .collect();
    for id in ids {
        let now = snapshot.items.get(&id).cloned().unwrap_or_default();
        let before = previous.get(&id);
        if let (false, Some(new), Some(old)) = (
            baseline,
            now.unique_trades,
            before.and_then(|b| b.unique_trades),
        ) {
            let d = if new >= old { new - old } else { new.max(0) };
            if d > 0 {
                volume.entry(id).or_default().index_units += d;
            }
        }
        if before != Some(&now) {
            changed.push((id, now));
        }
    }

    // World totals.
    let mut t = [0i64; 8];
    for item in snapshot.items.values() {
        t[0] += i64::from(item.listed());
        t[1] += item.bot_stock;
        t[2] += item.buy_offers;
        t[3] += item.sell_offers;
        t[4] += item.buy_qty;
        t[5] += item.sell_qty;
        t[6] = t[6].saturating_add(
            (item.bot_stock + item.sell_qty).saturating_mul(item.guide_price.unwrap_or(0)),
        );
    }
    let sum = |f: fn(&Volume) -> i64| volume.values().map(f).sum::<i64>();
    tx.execute(
        "INSERT INTO samples(ts, items_listed, bot_stock, open_offers, open_buy_offers, open_sell_offers, \
         open_buy_qty, open_sell_qty, market_value, traded_qty, traded_value, p2p_qty, index_units) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
        params![
            ts,
            t[0],
            t[1],
            t[2] + t[3],
            t[2],
            t[3],
            t[4],
            t[5],
            t[6],
            sum(|v| v.qty),
            sum(|v| v.value),
            sum(|v| v.p2p_qty),
            sum(|v| v.index_units),
        ],
    )?;
    let sample_id = tx.last_insert_rowid();
    {
        let mut insert = tx.prepare(&format!(
            "INSERT INTO item_state(item_id, sample_id, {STATE_COLUMNS}) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)"
        ))?;
        for (id, s) in &changed {
            insert.execute(params![
                id,
                sample_id,
                s.bot_stock,
                s.buy_offers,
                s.buy_qty,
                s.sell_offers,
                s.sell_qty,
                s.best_buy,
                s.best_sell,
                s.guide_price,
                s.unique_trades
            ])?;
        }
        let mut insert = tx.prepare(
            "INSERT INTO item_volume(item_id, sample_id, qty, value, p2p_qty, index_units) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        )?;
        for (id, v) in volume.iter().filter(|(_, v)| !v.is_zero()) {
            insert.execute(params![
                id,
                sample_id,
                v.qty,
                v.value,
                v.p2p_qty,
                v.index_units
            ])?;
        }
    }
    tx.commit()?;
    volume.retain(|_, v| !v.is_zero());
    Ok(SampleResult {
        sample_id,
        ts,
        changed_items: changed.len(),
        volume,
        baseline,
    })
}

/// Deletes samples older than `cutoff_ts`, keeping each item's latest state
/// row before the cut as its baseline. Returns the samples deleted.
pub fn prune(conn: &mut Connection, cutoff_ts: i64) -> rusqlite::Result<usize> {
    let tx = conn.transaction()?;
    let first_kept: Option<i64> = tx
        .query_row(
            "SELECT min(id) FROM samples WHERE ts >= ?1",
            [cutoff_ts],
            |r| r.get(0),
        )
        .optional()?
        .flatten();
    // Never delete the newest sample.
    let Some(first_kept) = first_kept else {
        tx.commit()?;
        return Ok(0);
    };
    tx.execute(
        "DELETE FROM item_state WHERE sample_id < ?1 AND sample_id < \
         (SELECT max(s2.sample_id) FROM item_state s2 WHERE s2.item_id = item_state.item_id AND s2.sample_id < ?1)",
        [first_kept],
    )?;
    tx.execute("DELETE FROM item_volume WHERE sample_id < ?1", [first_kept])?;
    let n = tx.execute("DELETE FROM samples WHERE id < ?1", [first_kept])?;
    tx.commit()?;
    Ok(n)
}

/// The first sample at or after `ts`, if any.
pub fn first_sample_since(conn: &Connection, ts: i64) -> rusqlite::Result<Option<(i64, i64)>> {
    conn.query_row(
        "SELECT id, ts FROM samples WHERE ts >= ?1 ORDER BY id LIMIT 1",
        [ts],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )
    .optional()
}

/// The newest sample at or before `ts`: its id and time.
pub fn last_sample_until(conn: &Connection, ts: i64) -> rusqlite::Result<Option<(i64, i64)>> {
    conn.query_row(
        "SELECT id, ts FROM samples WHERE ts <= ?1 ORDER BY id DESC LIMIT 1",
        [ts],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )
    .optional()
}

/// The newest sample's id and time.
pub fn last_sample(conn: &Connection) -> rusqlite::Result<Option<(i64, i64)>> {
    conn.query_row(
        "SELECT id, ts FROM samples ORDER BY id DESC LIMIT 1",
        [],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )
    .optional()
}

/// Per-item volume summed over samples with id >= `from_sample`.
pub fn volume_since(conn: &Connection, from_sample: i64) -> rusqlite::Result<HashMap<i64, Volume>> {
    let mut stmt = conn.prepare(
        "SELECT item_id, sum(qty), sum(value), sum(p2p_qty), sum(index_units) FROM item_volume \
         WHERE sample_id >= ?1 GROUP BY item_id",
    )?;
    let rows = stmt.query_map([from_sample], |r| {
        Ok((
            r.get(0)?,
            Volume {
                qty: r.get(1)?,
                value: r.get(2)?,
                p2p_qty: r.get(3)?,
                index_units: r.get(4)?,
            },
        ))
    })?;
    rows.collect()
}

/// One item's points over samples with `ts >= since`: (ts, state, volume).
pub fn item_series(
    conn: &Connection,
    item: i64,
    since: i64,
) -> rusqlite::Result<Vec<(i64, ItemNow, Volume)>> {
    let mut samples = conn.prepare("SELECT id, ts FROM samples WHERE ts >= ?1 ORDER BY id")?;
    let samples: Vec<(i64, i64)> = samples
        .query_map([since], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    let Some(&(first, _)) = samples.first() else {
        return Ok(Vec::new());
    };
    let mut current: ItemNow = conn
        .query_row(
            &format!(
                "SELECT {STATE_COLUMNS} FROM item_state WHERE item_id = ?1 AND sample_id <= ?2 \
                 ORDER BY sample_id DESC LIMIT 1"
            ),
            [item, first],
            |r| state_of(r, 0),
        )
        .optional()?
        .unwrap_or_default();
    let mut stmt = conn.prepare(&format!(
        "SELECT sample_id, {STATE_COLUMNS} FROM item_state WHERE item_id = ?1 AND sample_id > ?2 ORDER BY sample_id"
    ))?;
    let changes: Vec<(i64, ItemNow)> = stmt
        .query_map([item, first], |r| Ok((r.get(0)?, state_of(r, 1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    let mut stmt = conn.prepare(
        "SELECT sample_id, qty, value, p2p_qty, index_units FROM item_volume WHERE item_id = ?1 AND sample_id >= ?2",
    )?;
    let volumes: HashMap<i64, Volume> = stmt
        .query_map([item, first], |r| {
            Ok((
                r.get(0)?,
                Volume {
                    qty: r.get(1)?,
                    value: r.get(2)?,
                    p2p_qty: r.get(3)?,
                    index_units: r.get(4)?,
                },
            ))
        })?
        .collect::<rusqlite::Result<_>>()?;
    let mut changes = changes.into_iter().peekable();
    let mut out = Vec::with_capacity(samples.len());
    for (id, ts) in samples {
        while let Some((_, s)) = changes.next_if(|(sid, _)| *sid <= id) {
            current = s;
        }
        out.push((
            ts,
            current.clone(),
            volumes.get(&id).copied().unwrap_or_default(),
        ));
    }
    Ok(out)
}

/// A row of `samples`.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize)]
pub struct Totals {
    pub ts: i64,
    pub items_listed: i64,
    pub bot_stock: i64,
    pub open_offers: i64,
    pub open_buy_offers: i64,
    pub open_sell_offers: i64,
    pub open_buy_qty: i64,
    pub open_sell_qty: i64,
    pub market_value: i64,
    pub traded_qty: i64,
    pub traded_value: i64,
    pub p2p_qty: i64,
    pub index_units: i64,
}

pub fn totals_since(conn: &Connection, since: i64) -> rusqlite::Result<Vec<Totals>> {
    let mut stmt = conn.prepare(
        "SELECT ts, items_listed, bot_stock, open_offers, open_buy_offers, open_sell_offers, open_buy_qty, \
         open_sell_qty, market_value, traded_qty, traded_value, p2p_qty, index_units FROM samples \
         WHERE ts >= ?1 ORDER BY id",
    )?;
    let rows = stmt.query_map([since], |r| {
        Ok(Totals {
            ts: r.get(0)?,
            items_listed: r.get(1)?,
            bot_stock: r.get(2)?,
            open_offers: r.get(3)?,
            open_buy_offers: r.get(4)?,
            open_sell_offers: r.get(5)?,
            open_buy_qty: r.get(6)?,
            open_sell_qty: r.get(7)?,
            market_value: r.get(8)?,
            traded_qty: r.get(9)?,
            traded_value: r.get(10)?,
            p2p_qty: r.get(11)?,
            index_units: r.get(12)?,
        })
    })?;
    rows.collect()
}
