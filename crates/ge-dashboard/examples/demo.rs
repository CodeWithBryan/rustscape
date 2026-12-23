//! Builds a demonstration data set: a GE database with the server's schema
//! and a week of dashboard history, taken by the real sampler over a
//! simulated market (one sample every 10 minutes, ending now).
//!
//!     cargo run -p rs09-ge-dashboard --example demo -- DIR
//!     rs09-ge-dashboard --ge-db DIR/grandexchange.db --history DIR/history.db --item-names DIR/names.json
//!
//! The simulation writes only to DIR's own files. Its numbers are made up.
use rs09_ge_dashboard::names::Names;
use rs09_ge_dashboard::{App, history};
use rusqlite::{Connection, params};
use std::path::PathBuf;

const CREATE: [&str; 3] = [
    "CREATE TABLE player_offers(uid INTEGER PRIMARY KEY ASC,player_uid      INTEGER,item_id         INTEGER,amount_total    INTEGER,amount_complete INTEGER,offered_value   INTEGER,time_stamp      INTEGER,offer_state     INTEGER,is_sale         INTEGER,withdraw_items  STRING ,slot_index      INTEGER,total_coin_xc   INTEGER)",
    "CREATE TABLE bot_offers(item_id         INTEGER,amount          INTEGER)",
    "CREATE TABLE price_index(item_id         INTEGER,value           INTEGER,total_value     INTEGER,unique_trades   INTEGER,last_update     INTEGER)",
];

const ITEMS: [(i64, &str, i64, i64); 16] = [
    (4151, "Abyssal whip", 1_500_000, 0),
    (1513, "Magic logs", 1_000, 20_000),
    (1515, "Yew logs", 350, 60_000),
    (440, "Iron ore", 120, 80_000),
    (453, "Coal", 160, 120_000),
    (2363, "Runite bar", 12_400, 900),
    (1127, "Rune platebody", 38_500, 150),
    (1079, "Rune platelegs", 37_000, 140),
    (385, "Shark", 900, 30_000),
    (379, "Lobster", 230, 45_000),
    (2434, "Prayer potion(4)", 7_800, 2_000),
    (561, "Nature rune", 250, 200_000),
    (565, "Blood rune", 400, 90_000),
    (536, "Dragon bones", 2_300, 8_000),
    (1615, "Dragonstone", 10_000, 400),
    (11732, "Dragon boots", 90_000, 0),
];

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn range(&mut self, lo: i64, hi: i64) -> i64 {
        lo + (self.next() * (hi - lo + 1) as f64) as i64
    }
}

fn main() {
    let dir = PathBuf::from(std::env::args().nth(1).expect("usage: demo DIR"));
    std::fs::create_dir_all(&dir).unwrap();
    for f in [
        "grandexchange.db",
        "history.db",
        "history.db-wal",
        "history.db-shm",
    ] {
        let _ = std::fs::remove_file(dir.join(f));
    }
    let ge_path = dir.join("grandexchange.db");
    let ge = Connection::open(&ge_path).unwrap();
    for sql in CREATE {
        ge.execute_batch(sql).unwrap();
    }
    let names: serde_json::Map<String, serde_json::Value> = ITEMS
        .iter()
        .map(|(id, name, _, _)| (id.to_string(), (*name).into()))
        .collect();
    std::fs::write(
        dir.join("names.json"),
        serde_json::Value::Object(names.clone()).to_string(),
    )
    .unwrap();
    let mut prices: Vec<f64> = Vec::new();
    for (id, _, price, stock) in ITEMS {
        ge.execute(
            "INSERT INTO price_index (item_id, value, total_value, unique_trades, last_update) VALUES (?,?,?,?,?)",
            params![id, price, price * 100, 100, 0],
        )
        .unwrap();
        ge.execute(
            "INSERT INTO bot_offers(item_id,amount) values(?1, ?2)",
            params![id, stock],
        )
        .unwrap();
        prices.push(price as f64);
    }

    let history = history::open(&dir.join("history.db")).unwrap();
    let mut app = App::new(
        ge_path.clone(),
        history,
        Names::from_json(&serde_json::Value::Object(names).to_string()).unwrap(),
    );
    app.interval_secs = 600;
    app.retention_days = 0;
    let mut rng = Rng(0x5eed);
    let step = 600;
    let samples = 7 * 24 * 6;
    let end = rs09_ge_dashboard::unix_now();
    let start = end - step * samples;
    let mut player = 100;
    for k in 0..=samples {
        let ts = start + k * step;
        let hour = ((ts / 3600) % 24) as f64;
        // Busier in the evening.
        let activity =
            0.35 + 0.65 * (((hour - 20.0) / 24.0 * std::f64::consts::TAU).cos() * 0.5 + 0.5);
        // Players abort offers older than two hours.
        ge.execute(
            "UPDATE player_offers SET offer_state = 2 WHERE offer_state < 4 AND NOT offer_state = 2 AND time_stamp < ?1",
            [(ts - 7200) * 1000],
        )
        .unwrap();
        for (i, (id, _, _, _)) in ITEMS.iter().enumerate() {
            prices[i] *= 1.0 + (rng.next() - 0.5) * 0.01;
            let price = prices[i].round() as i64;
            // New offers.
            if rng.next() < 0.25 * activity {
                player += 1;
                let sale = rng.next() < 0.45;
                let amount = if price > 50_000 {
                    rng.range(1, 3)
                } else {
                    rng.range(10, 500)
                };
                let offered = (price as f64
                    * if sale {
                        1.0 + rng.next() * 0.06
                    } else {
                        0.94 + rng.next() * 0.06
                    }) as i64;
                ge.execute(
                    "INSERT INTO player_offers(player_uid, item_id, amount_total, offered_value, time_stamp, offer_state, is_sale, slot_index) values(?1,?2,?3,?4,?5,1,?6,0)",
                    params![player, id, amount, offered, ts * 1000, sale as i64],
                )
                .unwrap();
            }
            // Fills: buy offers take from bots or sellers.
            if rng.next() < 0.5 * activity {
                let open: Vec<(i64, i64, i64, i64, i64)> = {
                    let mut st = ge
                        .prepare("SELECT uid, amount_total, ifnull(amount_complete,0), offered_value, is_sale FROM player_offers WHERE item_id = ?1 AND offer_state < 4 AND NOT offer_state = 2")
                        .unwrap();
                    st.query_map([id], |r| {
                        Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
                    })
                    .unwrap()
                    .collect::<Result<_, _>>()
                    .unwrap()
                };
                if let Some(&(uid, total, done, offered, sale)) =
                    open.get(rng.range(0, open.len() as i64 - 1).max(0) as usize)
                {
                    let fill = rng.range(1, (total - done).max(1)).min(total - done);
                    if fill > 0 {
                        let state = if done + fill >= total { 4 } else { 3 };
                        ge.execute(
                            "UPDATE player_offers SET amount_complete = ?1, offer_state = ?2, total_coin_xc = ifnull(total_coin_xc,0) + ?3 WHERE uid = ?4",
                            params![done + fill, state, fill * offered, uid],
                        )
                        .unwrap();
                        if sale == 0 {
                            ge.execute("UPDATE bot_offers SET amount = max(amount - ?1, 0) WHERE item_id = ?2", params![fill, id]).unwrap();
                        }
                        ge.execute(
                            "UPDATE price_index SET value = ?1, unique_trades = unique_trades + ?2 WHERE item_id = ?3",
                            params![price, fill, id],
                        )
                        .unwrap();
                    }
                }
            }
            // Bots restock now and then.
            if rng.next() < 0.02 {
                ge.execute(
                    "UPDATE bot_offers SET amount = amount + ?1 WHERE item_id = ?2",
                    params![rng.range(10, 2000), id],
                )
                .unwrap();
            }
        }
        app.sample(ts).unwrap();
    }
    println!("{} samples written to {}", samples + 1, dir.display());
}
