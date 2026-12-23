//! Read-only access to the world's Grand Exchange database
//! (`<paths.eco_data>grandexchange.db`, written by
//! `crates/server/src/world/grand_exchange`).
//!
//! The file is opened with `SQLITE_OPEN_READ_ONLY` (never created, never
//! written, its journal mode left as the world set it) and read inside one
//! deferred transaction, so the three tables come from the same moment. A
//! busy database (the world holds a write lock) is retried with a busy
//! timeout and a few attempts.
use rusqlite::{Connection, ErrorCode, OpenFlags};
use std::collections::BTreeMap;
use std::path::Path;
use std::time::Duration;

/// The file name `GEDB.init()` appends to `GRAND_EXCHANGE_DATA_PATH`.
pub const FILE_NAME: &str = "grandexchange.db";

/// The open-offer condition the matcher uses (exchange.rs,
/// `GET_MATCHES_FROM_PLAYER_OFFERS` and `getValidOffers`): states Pending (0),
/// Registered (1) and Updated (3).
pub const OPEN_CONDITION: &str = "offer_state < 4 AND NOT offer_state = 2";

/// `OfferState` ordinals (offer.rs).
pub const STATE_NAMES: [&str; 7] = [
    "pending",
    "registered",
    "aborted",
    "updated",
    "completed",
    "outdated",
    "removed",
];

pub fn state_name(ordinal: i64) -> &'static str {
    usize::try_from(ordinal)
        .ok()
        .and_then(|i| STATE_NAMES.get(i))
        .copied()
        .unwrap_or("unknown")
}

/// One item's market state at one moment.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ItemNow {
    pub bot_stock: i64,
    pub buy_offers: i64,
    pub buy_qty: i64,
    pub sell_offers: i64,
    pub sell_qty: i64,
    /// Highest offered price among open player buy offers.
    pub best_buy: Option<i64>,
    /// Lowest offered price among open player sell offers.
    pub best_sell: Option<i64>,
    /// `price_index.value`.
    pub guide_price: Option<i64>,
    /// `price_index.unique_trades`.
    pub unique_trades: Option<i64>,
}
impl ItemNow {
    /// Bot stock or an open offer on either side.
    pub fn listed(&self) -> bool {
        self.bot_stock > 0 || self.buy_offers > 0 || self.sell_offers > 0
    }
}

/// The progress columns of one `player_offers` row (any state).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Progress {
    pub uid: i64,
    pub item_id: i64,
    pub is_sale: bool,
    pub amount_complete: i64,
    pub total_coin_xc: i64,
}

/// An open player offer, as `/api/offers` shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenOffer {
    pub uid: i64,
    pub player_uid: i64,
    pub item_id: i64,
    pub is_sale: bool,
    pub amount_total: i64,
    pub amount_complete: i64,
    pub offered_value: i64,
    pub time_stamp: i64,
    pub offer_state: i64,
}

#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    pub items: BTreeMap<i64, ItemNow>,
    pub progress: Vec<Progress>,
}

#[derive(Debug)]
pub enum Error {
    /// The file does not exist (the world has not created it yet).
    Missing(String),
    Sql(rusqlite::Error),
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Missing(path) => write!(f, "GE database not found at {path}"),
            Self::Sql(e) => write!(f, "GE database: {e}"),
        }
    }
}
impl std::error::Error for Error {}
impl From<rusqlite::Error> for Error {
    fn from(e: rusqlite::Error) -> Self {
        Self::Sql(e)
    }
}

const ATTEMPTS: u32 = 5;
const BUSY_TIMEOUT: Duration = Duration::from_secs(2);

fn busy(e: &rusqlite::Error) -> bool {
    matches!(
        e.sqlite_error_code(),
        Some(ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked)
    )
}

/// Opens the GE database read-only. Never creates it.
pub fn open(path: &Path) -> Result<Connection, Error> {
    if !path.is_file() {
        return Err(Error::Missing(path.display().to_string()));
    }
    let conn = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    conn.busy_timeout(BUSY_TIMEOUT)?;
    Ok(conn)
}

/// Runs `read` in one read transaction, retrying while the database is busy.
fn with_read<T>(
    path: &Path,
    read: impl Fn(&Connection) -> rusqlite::Result<T>,
) -> Result<T, Error> {
    let conn = open(path)?;
    let mut attempt = 0;
    loop {
        attempt += 1;
        let result = (|| {
            conn.execute_batch("BEGIN DEFERRED")?;
            let out = read(&conn);
            // A read-only transaction has nothing to commit; end it either way.
            let _ = conn.execute_batch("COMMIT");
            out
        })();
        match result {
            Err(e) if busy(&e) && attempt < ATTEMPTS => {
                std::thread::sleep(Duration::from_millis(200 * u64::from(attempt)));
            }
            other => return other.map_err(Error::from),
        }
    }
}

/// Reads every item's market state and every offer's progress.
pub fn read(path: &Path) -> Result<Snapshot, Error> {
    with_read(path, |conn| {
        let mut items: BTreeMap<i64, ItemNow> = BTreeMap::new();
        let mut stmt = conn.prepare(
            "SELECT item_id, sum(amount) FROM bot_offers WHERE amount > 0 AND item_id IS NOT NULL GROUP BY item_id",
        )?;
        let mut rows = stmt.query([])?;
        while let Some(row) = rows.next()? {
            items.entry(row.get(0)?).or_default().bot_stock = row.get(1)?;
        }
        let mut stmt = conn.prepare(&format!(
            "SELECT item_id, ifnull(is_sale, 0), count(*), \
             sum(max(ifnull(amount_total, 0) - ifnull(amount_complete, 0), 0)), \
             max(offered_value), min(offered_value) \
             FROM player_offers WHERE {OPEN_CONDITION} AND item_id IS NOT NULL \
             GROUP BY item_id, ifnull(is_sale, 0)"
        ))?;
        let mut rows = stmt.query([])?;
        while let Some(row) = rows.next()? {
            let item = items.entry(row.get(0)?).or_default();
            let sale: i64 = row.get(1)?;
            if sale != 0 {
                item.sell_offers = row.get(2)?;
                item.sell_qty = row.get(3)?;
                item.best_sell = row.get(5)?;
            } else {
                item.buy_offers = row.get(2)?;
                item.buy_qty = row.get(3)?;
                item.best_buy = row.get(4)?;
            }
        }
        let mut stmt = conn.prepare(
            "SELECT item_id, value, unique_trades FROM price_index WHERE item_id IS NOT NULL",
        )?;
        let mut rows = stmt.query([])?;
        while let Some(row) = rows.next()? {
            let item = items.entry(row.get(0)?).or_default();
            item.guide_price = Some(row.get::<_, Option<i64>>(1)?.unwrap_or(0));
            item.unique_trades = Some(row.get::<_, Option<i64>>(2)?.unwrap_or(0));
        }
        let mut stmt = conn.prepare(
            "SELECT uid, ifnull(item_id, 0), ifnull(is_sale, 0), ifnull(amount_complete, 0), \
             ifnull(total_coin_xc, 0) FROM player_offers ORDER BY uid",
        )?;
        let progress = stmt
            .query_map([], |row| {
                Ok(Progress {
                    uid: row.get(0)?,
                    item_id: row.get(1)?,
                    is_sale: row.get::<_, i64>(2)? != 0,
                    amount_complete: row.get(3)?,
                    total_coin_xc: row.get(4)?,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(Snapshot { items, progress })
    })
}

/// Open player offers, optionally of one item, oldest first, at most `limit`.
pub fn open_offers(path: &Path, item: Option<i64>, limit: usize) -> Result<Vec<OpenOffer>, Error> {
    with_read(path, |conn| {
        let filter = if item.is_some() {
            " AND item_id = ?1"
        } else {
            " AND ?1 IS NULL"
        };
        let mut stmt = conn.prepare(&format!(
            "SELECT uid, ifnull(player_uid, 0), ifnull(item_id, 0), ifnull(is_sale, 0), \
             ifnull(amount_total, 0), ifnull(amount_complete, 0), ifnull(offered_value, 0), \
             ifnull(time_stamp, 0), offer_state FROM player_offers \
             WHERE {OPEN_CONDITION}{filter} ORDER BY uid LIMIT ?2"
        ))?;
        stmt.query_map(rusqlite::params![item, limit as i64], |row| {
            Ok(OpenOffer {
                uid: row.get(0)?,
                player_uid: row.get(1)?,
                item_id: row.get(2)?,
                is_sale: row.get::<_, i64>(3)? != 0,
                amount_total: row.get(4)?,
                amount_complete: row.get(5)?,
                offered_value: row.get(6)?,
                time_stamp: row.get(7)?,
                offer_state: row.get(8)?,
            })
        })?
        .collect()
    })
}
