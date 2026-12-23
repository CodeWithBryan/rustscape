//! The sampler over a GE database with the server's exact schema, the
//! volume derivation, the API JSON and the routing.
use rs09_ge_dashboard::http::{self, Request};
use rs09_ge_dashboard::names::Names;
use rs09_ge_dashboard::{App, ge, history};
use rusqlite::Connection;
use serde_json::Value;
use std::collections::HashMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

/// The `CREATE TABLE` texts of crates/server/src/world/grand_exchange/db.rs
/// (`EXPECTED_TABLES`), checked against that file below.
const CREATE: [&str; 3] = [
    "CREATE TABLE player_offers(uid INTEGER PRIMARY KEY ASC,player_uid      INTEGER,item_id         INTEGER,amount_total    INTEGER,amount_complete INTEGER,offered_value   INTEGER,time_stamp      INTEGER,offer_state     INTEGER,is_sale         INTEGER,withdraw_items  STRING ,slot_index      INTEGER,total_coin_xc   INTEGER)",
    "CREATE TABLE bot_offers(item_id         INTEGER,amount          INTEGER)",
    "CREATE TABLE price_index(item_id         INTEGER,value           INTEGER,total_value     INTEGER,unique_trades   INTEGER,last_update     INTEGER)",
];

const WHIP: i64 = 4151;
const LOGS: i64 = 1513;
const BALLS: i64 = 2;
const T0: i64 = 1_800_000_000;

struct Dir(PathBuf);
impl Dir {
    fn new(name: &str) -> Self {
        static N: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "rs09-ge-dashboard-{name}-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::SeqCst)
        ));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }
    fn join(&self, p: &str) -> PathBuf {
        self.0.join(p)
    }
}
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn writer(path: &Path) -> Connection {
    Connection::open(path).unwrap()
}

/// The world's first state: two items on the exchange, one only in the
/// price index, one aborted and one completed offer.
fn seed(path: &Path) {
    let db = writer(path);
    for sql in CREATE {
        db.execute_batch(sql).unwrap();
    }
    db.execute_batch(
        "INSERT INTO price_index (item_id, value, total_value, unique_trades, last_update) VALUES
            (4151, 1500000, 15000000, 10, 0), (1513, 1000, 50000, 50, 0), (2, 200, 0, 0, 0);
         INSERT INTO bot_offers(item_id,amount) values(1513,5000);
         INSERT INTO bot_offers(item_id,amount) values(2,0);
         INSERT INTO player_offers(player_uid, item_id, amount_total, offered_value, time_stamp, offer_state, is_sale, slot_index)
            values(11,4151,2,1600000,1800000000000,1,0, 0);
         INSERT INTO player_offers(player_uid, item_id, amount_total, offered_value, time_stamp, offer_state, is_sale, slot_index)
            values(12,4151,3,1550000,1800000000000,1,1, 0);
         INSERT INTO player_offers(player_uid, item_id, amount_total, offered_value, time_stamp, offer_state, is_sale, slot_index)
            values(13,1513,100,1100,1800000000000,3,0, 1);
         INSERT INTO player_offers(player_uid, item_id, amount_total, offered_value, time_stamp, offer_state, is_sale, slot_index)
            values(14,1513,7,900,1800000000000,2,0, 2);
         INSERT INTO player_offers(player_uid, item_id, amount_total, amount_complete, offered_value, time_stamp, offer_state, is_sale, slot_index, total_coin_xc)
            values(15,2,500,500,190,1800000000000,4,0, 0, 95000);",
    )
    .unwrap();
}

/// A minute later: the whip buyer filled from the seller (2 units), the
/// logs buyer bought 40 from bots, a new logs offer completed 10 at once.
fn trade(path: &Path) {
    let db = writer(path);
    db.execute_batch(
        "UPDATE player_offers SET amount_complete = 2, offer_state = 4, total_coin_xc = 3100000 WHERE uid = 1;
         UPDATE player_offers SET amount_complete = 2, total_coin_xc = 3100000 WHERE uid = 2;
         UPDATE player_offers SET amount_complete = 40, total_coin_xc = 40000 WHERE uid = 3;
         UPDATE bot_offers SET amount = 4950 WHERE item_id = 1513;
         UPDATE price_index SET value = 1550000, total_value = 18600000, unique_trades = 12 WHERE item_id = 4151;
         INSERT INTO player_offers(player_uid, item_id, amount_total, amount_complete, offered_value, time_stamp, offer_state, is_sale, slot_index, total_coin_xc)
            values(16,1513,10,10,1000,1800000060000,4,0, 3, 10000);",
    )
    .unwrap();
}

fn names() -> Names {
    Names::from_json(r#"{"4151": "Abyssal whip", "1513": "Magic logs", "2": "Cannonball"}"#)
        .unwrap()
}

fn app(dir: &Dir) -> App {
    let conn = history::open(&dir.join("history.db")).unwrap();
    App::new(dir.join("grandexchange.db"), conn, names())
}

fn get(app: &App, target: &str) -> (u16, Value) {
    let r = http::handle(app, &Request::get(target));
    let v = serde_json::from_slice(&r.body).unwrap_or(Value::Null);
    (r.status, v)
}

#[test]
fn create_texts_match_the_server() {
    let db_rs = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../server/src/world/grand_exchange/db.rs"),
    )
    .unwrap();
    for sql in CREATE {
        assert!(db_rs.contains(&format!("\"{sql}\"")), "{sql}");
    }
    let exchange = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../server/src/world/grand_exchange/exchange.rs"),
    )
    .unwrap();
    assert!(exchange.contains(ge::OPEN_CONDITION));
}

#[test]
fn snapshot_reads_open_offers_stock_and_prices() {
    let dir = Dir::new("snapshot");
    let path = dir.join("grandexchange.db");
    seed(&path);
    let snap = ge::read(&path).unwrap();
    let whip = &snap.items[&WHIP];
    assert_eq!(
        (whip.buy_offers, whip.buy_qty, whip.best_buy),
        (1, 2, Some(1_600_000))
    );
    assert_eq!(
        (whip.sell_offers, whip.sell_qty, whip.best_sell),
        (1, 3, Some(1_550_000))
    );
    assert_eq!(
        (whip.guide_price, whip.unique_trades),
        (Some(1_500_000), Some(10))
    );
    let logs = &snap.items[&LOGS];
    // The aborted offer (state 2) is not open.
    assert_eq!(
        (logs.bot_stock, logs.buy_offers, logs.buy_qty),
        (5000, 1, 100)
    );
    let balls = &snap.items[&BALLS];
    assert!(!balls.listed());
    assert_eq!(snap.progress.len(), 5);
    // A NULL amount_complete reads as 0.
    assert_eq!(snap.progress[0].amount_complete, 0);
}

#[test]
fn sampling_twice_derives_volume_and_keeps_history_compact() {
    let dir = Dir::new("sample");
    let path = dir.join("grandexchange.db");
    seed(&path);
    let app = app(&dir);
    let before = std::fs::read(&path).unwrap();

    let first = app.sample(T0).unwrap();
    assert!(first.baseline);
    assert!(first.volume.is_empty(), "the baseline counts no volume");
    assert_eq!(first.changed_items, 3);

    trade(&path);
    let second = app.sample(T0 + 60).unwrap();
    assert!(!second.baseline);
    let whip = second.volume[&WHIP];
    assert_eq!(
        (whip.qty, whip.value, whip.p2p_qty, whip.index_units),
        (2, 3_100_000, 2, 2)
    );
    let logs = second.volume[&LOGS];
    // 40 from the old offer, 10 from the new uid counted from 0.
    assert_eq!(
        (logs.qty, logs.value, logs.p2p_qty, logs.index_units),
        (50, 50_000, 0, 0)
    );
    // The completed cannonball offer was already complete at the baseline.
    assert!(!second.volume.contains_key(&BALLS));
    assert_eq!(second.changed_items, 2);

    let third = app.sample(T0 + 120).unwrap();
    assert_eq!(third.changed_items, 0);
    assert!(third.volume.is_empty());

    let conn = app.history();
    let rows: i64 = conn
        .query_row("SELECT count(*) FROM item_state", [], |r| r.get(0))
        .unwrap();
    assert_eq!(rows, 5, "state rows only when an item changed");
    let totals = history::totals_since(&conn, 0).unwrap();
    drop(conn);
    assert_eq!(totals.len(), 3);
    assert_eq!(totals[0].items_listed, 2);
    // (5000 bot + 0 sell) * 1000 + (0 bot + 3 sell) * 1_500_000.
    assert_eq!(totals[0].market_value, 9_500_000);
    assert_eq!(totals[0].open_offers, 3);
    // (4950) * 1000 + (1 sell left) * 1_550_000.
    assert_eq!(totals[1].market_value, 4_950_000 + 1_550_000);
    assert_eq!(
        (totals[1].traded_qty, totals[1].traded_value),
        (52, 3_150_000)
    );
    assert_eq!(totals[1].open_offers, 2);

    // Read-only: the GE file is the writer's, unchanged by sampling.
    trade_free_check(&path, &before);
}

fn trade_free_check(path: &Path, _seeded: &[u8]) {
    let now = std::fs::read(path).unwrap();
    // Sample once more and compare bytes: a reader never writes.
    let dir = path.parent().unwrap();
    let conn = history::open(&dir.join("other-history.db")).unwrap();
    let app = App::new(path.to_path_buf(), conn, Names::default());
    app.sample(T0).unwrap();
    assert_eq!(std::fs::read(path).unwrap(), now);
    assert!(!dir.join("grandexchange.db-journal").exists());
    assert!(!dir.join("grandexchange.db-wal").exists());
    let mode: String = writer(path)
        .query_row("PRAGMA journal_mode", [], |r| r.get(0))
        .unwrap();
    assert_eq!(mode, "delete");
}

#[test]
fn api_reports_summary_items_series_and_offers() {
    let dir = Dir::new("api");
    let path = dir.join("grandexchange.db");
    seed(&path);
    let app = app(&dir);
    app.sample(T0).unwrap();
    trade(&path);
    app.sample(T0 + 60).unwrap();
    app.sample(T0 + 120).unwrap();

    let (status, sum) = get(&app, "/api/summary?range=all");
    assert_eq!(status, 200, "{sum}");
    assert_eq!(sum["series"].as_array().unwrap().len(), 3);
    assert_eq!(sum["window"]["traded_qty"], 52);
    assert_eq!(sum["window"]["traded_value"], 3_150_000);
    assert_eq!(sum["current"]["traded_qty"], 0);
    assert_eq!(sum["current"]["bot_stock"], 4950);
    assert_eq!(sum["start"]["market_value"], 9_500_000);
    assert_eq!(sum["ge"]["ok"], true);
    assert_eq!(sum["ge"]["last_sample"], T0 + 120);

    let (_, items) = get(&app, "/api/items");
    let list = items["items"].as_array().unwrap();
    assert_eq!(items["total"], 2, "cannonballs are not listed: {items}");
    assert_eq!(list[0]["id"], LOGS, "sorted by 24h volume");
    assert_eq!(list[0]["name"], "Magic logs");
    assert_eq!(list[0]["volume_24h"], 50);
    assert_eq!(list[1]["id"], WHIP);
    assert_eq!(list[1]["best_buy"], Value::Null, "the buy offer completed");
    assert_eq!(list[1]["best_sell"], 1_550_000);
    assert_eq!(list[1]["sell_qty"], 1);
    let change = list[1]["change_24h_pct"].as_f64().unwrap();
    assert!((change - 100.0 / 30.0).abs() < 1e-9, "{change}");

    let (_, all) = get(&app, "/api/items?scope=all&sort=name");
    let ids: Vec<i64> = all["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["id"].as_i64().unwrap())
        .collect();
    assert_eq!(ids, vec![WHIP, BALLS, LOGS]);
    let (_, found) = get(&app, "/api/items?q=WHIP");
    assert_eq!(found["total"], 1);
    let (_, by_id) = get(&app, "/api/items?q=1513&scope=all");
    assert_eq!(by_id["items"][0]["id"], LOGS);
    let (_, limited) = get(&app, "/api/items?limit=1&sort=price&order=asc");
    assert_eq!(limited["items"].as_array().unwrap().len(), 1);
    assert_eq!(limited["items"][0]["id"], LOGS);
    assert_eq!(get(&app, "/api/items?sort=bogus").0, 400);

    let (status, whip) = get(&app, "/api/items/4151?range=all");
    assert_eq!(status, 200);
    let series = whip["series"].as_array().unwrap();
    assert_eq!(series.len(), 3);
    assert_eq!(series[0]["guide_price"], 1_500_000);
    assert_eq!(series[0]["volume"], 0);
    assert_eq!(series[1]["guide_price"], 1_550_000);
    assert_eq!(series[1]["volume"], 2);
    assert_eq!(series[1]["value"], 3_100_000);
    assert_eq!(series[2]["sell_qty"], 1);
    assert_eq!(whip["item"]["name"], "Abyssal whip");
    let (_, hour) = get(&app, "/api/items/4151?range=1h");
    assert_eq!(hour["series"].as_array().unwrap().len(), 3);
    assert_eq!(get(&app, "/api/items/99999").0, 404);
    assert_eq!(get(&app, "/api/items/abc").0, 400);
    assert_eq!(get(&app, "/api/items/4151?range=2y").0, 400);

    let (status, offers) = get(&app, "/api/offers?item=4151");
    assert_eq!(status, 200);
    let offers = offers["offers"].as_array().unwrap();
    assert_eq!(offers.len(), 1);
    let o = offers[0].as_object().unwrap();
    assert_eq!(o["side"], "sell");
    assert_eq!(o["player_uid"], 12);
    assert_eq!(o["remaining"], 1);
    assert_eq!(o["state"], "registered");
    let mut keys: Vec<&str> = o.keys().map(String::as_str).collect();
    keys.sort();
    assert_eq!(
        keys,
        [
            "amount_complete",
            "amount_total",
            "item_id",
            "name",
            "offered_value",
            "player_uid",
            "remaining",
            "side",
            "state",
            "time_stamp",
            "uid"
        ]
    );
    let (_, every) = get(&app, "/api/offers");
    assert_eq!(every["offers"].as_array().unwrap().len(), 2);

    let (status, health) = get(&app, "/healthz");
    assert_eq!((status, &health["status"]), (200, &Value::from("ok")));
}

#[test]
fn routing_static_files_methods_and_auth() {
    let dir = Dir::new("routing");
    let mut app = app(&dir);
    let index = http::handle(&app, &Request::get("/"));
    assert_eq!(index.status, 200);
    assert!(index.content_type.starts_with("text/html"));
    assert!(index.body_text().contains("Grand Exchange"));
    // Offline: the page loads nothing from another origin.
    for file in ["/", "/app.js", "/style.css"] {
        let body = http::handle(&app, &Request::get(file))
            .body_text()
            .to_string();
        assert!(!body.contains("http://") || file == "/app.js", "{file}");
        assert!(!body.contains("https://"), "{file}");
    }
    let js = http::handle(&app, &Request::get("/app.js"))
        .body_text()
        .to_string();
    assert!(
        js.replace("http://www.w3.org/2000/svg", "")
            .find("http")
            .is_none()
    );
    assert_eq!(
        http::handle(&app, &Request::get("/style.css")).content_type,
        "text/css; charset=utf-8"
    );
    assert_eq!(http::handle(&app, &Request::get("/nope")).status, 404);
    let mut post = Request::get("/api/summary");
    post.method = "POST".into();
    assert_eq!(http::handle(&app, &post).status, 405);
    let mut head = Request::get("/");
    head.method = "HEAD".into();
    let r = http::handle(&app, &head);
    assert!(r.body.is_empty());

    // No samples yet: an empty summary, not an error.
    let (status, sum) = get(&app, "/api/summary");
    assert_eq!(status, 200);
    assert_eq!(sum["current"], Value::Null);
    let (_, items) = get(&app, "/api/items");
    assert_eq!(items["total"], 0);
    // The GE file is missing: offers say so, and sampling fails without creating it.
    assert_eq!(get(&app, "/api/offers").0, 503);
    assert!(app.sample(T0).unwrap_err().contains("not found"));
    assert!(!dir.join("grandexchange.db").exists());
    let (_, health) = get(&app, "/healthz");
    assert_eq!(health["status"], "degraded");

    app.auth = Some("friend:s3cret".into());
    assert_eq!(http::handle(&app, &Request::get("/")).status, 401);
    assert_eq!(http::handle(&app, &Request::get("/api/items")).status, 401);
    assert_eq!(http::handle(&app, &Request::get("/healthz")).status, 200);
    let mut authed = Request::get("/api/items");
    // base64("friend:s3cret")
    authed
        .headers
        .insert("authorization".into(), "Basic ZnJpZW5kOnMzY3JldA==".into());
    assert_eq!(http::handle(&app, &authed).status, 200);
    authed
        .headers
        .insert("authorization".into(), "Basic ZnJpZW5kOndyb25n".into());
    assert_eq!(http::handle(&app, &authed).status, 401);
}

#[test]
fn query_strings_are_decoded() {
    let r = Request::get("/api/items?q=Abyssal%20whip&sort=name+x&empty=");
    assert_eq!(r.param("q"), Some("Abyssal whip"));
    assert_eq!(r.param("sort"), Some("name x"));
    assert_eq!(r.param("empty"), None);
    assert_eq!(http::base64_decode("YWI=").unwrap(), b"ab");
    assert_eq!(http::base64_decode("YWJj").unwrap(), b"abc");
}

#[test]
fn serves_over_a_real_socket() {
    let dir = Dir::new("socket");
    seed(&dir.join("grandexchange.db"));
    let app = std::sync::Arc::new(app(&dir));
    app.sample(T0).unwrap();
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let server = app.clone();
    std::thread::spawn(move || http::serve(listener, server));
    let mut stream = std::net::TcpStream::connect(addr).unwrap();
    stream
        .write_all(b"GET /api/items?sort=id HTTP/1.1\r\nHost: x\r\n\r\n")
        .unwrap();
    let mut out = String::new();
    stream.read_to_string(&mut out).unwrap();
    let (head, body) = out.split_once("\r\n\r\n").unwrap();
    assert!(head.starts_with("HTTP/1.1 200 OK"), "{head}");
    assert!(head.contains("Content-Type: application/json"));
    assert!(head.contains("Content-Security-Policy: default-src 'self'"));
    let v: Value = serde_json::from_str(body).unwrap();
    assert_eq!(v["items"][0]["id"], LOGS);
}

#[test]
fn a_locked_database_is_waited_for() {
    let dir = Dir::new("busy");
    let path = dir.join("grandexchange.db");
    seed(&path);
    let app = app(&dir);
    let lock = writer(&path);
    lock.execute_batch("BEGIN EXCLUSIVE; UPDATE bot_offers SET amount = 1 WHERE item_id = 1513;")
        .unwrap();
    let release = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(400));
        lock.execute_batch("COMMIT").unwrap();
    });
    let r = app.sample(T0).unwrap();
    release.join().unwrap();
    assert!(r.baseline);
    let conn = app.history();
    let stock: i64 = conn
        .query_row(
            "SELECT bot_stock FROM item_state WHERE item_id = 1513",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(stock, 1, "read after the writer committed");
}

#[test]
fn pruning_keeps_each_items_baseline() {
    let dir = Dir::new("prune");
    let path = dir.join("grandexchange.db");
    seed(&path);
    let mut app = app(&dir);
    app.sample(T0).unwrap();
    trade(&path);
    app.sample(T0 + 60).unwrap();
    // 100 days later with a 90-day retention.
    app.retention_days = 90;
    app.sample(T0 + 100 * 86_400).unwrap();
    let conn = app.history();
    let samples: i64 = conn
        .query_row("SELECT count(*) FROM samples", [], |r| r.get(0))
        .unwrap();
    assert_eq!(samples, 1);
    let states = history::latest_states(&conn).unwrap();
    assert_eq!(states[&WHIP].guide_price, Some(1_550_000));
    assert_eq!(
        states[&BALLS].guide_price,
        Some(200),
        "unchanged item keeps its row"
    );
    let series = history::item_series(&conn, WHIP, 0).unwrap();
    assert_eq!(series.len(), 1);
    assert_eq!(series[0].1.guide_price, Some(1_550_000));
    let volumes: i64 = conn
        .query_row("SELECT count(*) FROM item_volume", [], |r| r.get(0))
        .unwrap();
    assert_eq!(volumes, 0);
}

#[test]
fn item_names_from_json() {
    let a = Names::from_json(r#"{"1": "One", " 2 ": "Two"}"#).unwrap();
    assert_eq!(
        (a.get(1), a.get(2), a.get(3)),
        ("One".into(), "Two".into(), "Item 3".into())
    );
    let b = Names::from_json(r#"[{"id": 5, "name": "Five"}]"#).unwrap();
    assert_eq!(b.get(5), "Five");
    assert!(Names::from_json("[1]").is_err());
    assert!(Names::from_json(r#"{"x": "y"}"#).is_err());
    let mut c = Names::from_map(HashMap::from([(1, "Old".to_string())]));
    c.extend(a);
    assert_eq!(c.get(1), "One");
}

/// History denser than the current interval (kept from a run with a shorter
/// one) is still bucketed to at most `MAX_POINTS` points.
#[test]
fn dense_history_is_bucketed_whatever_the_interval() {
    let dir = Dir::new("dense");
    seed(&dir.join("grandexchange.db"));
    let mut app = app(&dir);
    app.interval_secs = 300;
    for s in 0..1200 {
        app.sample(T0 + s).unwrap();
    }
    let (status, whip) = get(&app, "/api/items/4151?range=1h");
    assert_eq!(status, 200);
    let points = whip["series"].as_array().unwrap().len() as i64;
    assert!(
        points <= rs09_ge_dashboard::api::MAX_POINTS + 1,
        "{points} points"
    );
    let (_, sum) = get(&app, "/api/summary?range=1h");
    let points = sum["series"].as_array().unwrap().len() as i64;
    assert!(
        points <= rs09_ge_dashboard::api::MAX_POINTS + 1,
        "{points} points"
    );
}

/// After a gap in sampling longer than a day, the first sample inside the
/// window carries the trades since the one before it: they count in the
/// items' 24h volume, and the price baseline is the sample before the gap.
#[test]
fn volume_after_a_long_gap_counts_the_first_sample_in_the_window() {
    let dir = Dir::new("gap");
    let path = dir.join("grandexchange.db");
    seed(&path);
    let app = app(&dir);
    app.sample(T0).unwrap();
    trade(&path);
    app.sample(T0 + 2 * 86_400).unwrap();
    let (_, items) = get(&app, "/api/items");
    let list = items["items"].as_array().unwrap();
    let logs = list.iter().find(|i| i["id"] == LOGS).unwrap();
    assert_eq!(logs["volume_24h"], 50, "{items}");
    let whip = list.iter().find(|i| i["id"] == WHIP).unwrap();
    assert_eq!(whip["price_24h_ago"], 1_500_000, "{items}");
}
