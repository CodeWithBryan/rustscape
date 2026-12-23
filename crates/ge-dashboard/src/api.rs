//! Routes: the JSON API and the embedded web UI.
use crate::App;
use crate::ge::{self, ItemNow};
use crate::history::{self, Totals, Volume};
use crate::http::{Request, Response};
use serde_json::{Value, json};
use std::cmp::Ordering;

const INDEX_HTML: &str = include_str!("../web/index.html");
const APP_JS: &str = include_str!("../web/app.js");
const STYLE_CSS: &str = include_str!("../web/style.css");
const FAVICON_SVG: &str = include_str!("../web/favicon.svg");

/// Series are bucketed to at most this many points.
pub const MAX_POINTS: i64 = 360;
pub const DAY: i64 = 86_400;

pub fn route(app: &App, request: &Request) -> Response {
    let path = request.path.as_str();
    let result = match path {
        "/" | "/index.html" => return Response::new(200, "text/html; charset=utf-8", INDEX_HTML),
        "/app.js" => return Response::new(200, "text/javascript; charset=utf-8", APP_JS),
        "/style.css" => return Response::new(200, "text/css; charset=utf-8", STYLE_CSS),
        "/favicon.svg" => return Response::new(200, "image/svg+xml", FAVICON_SVG),
        "/healthz" => healthz(app),
        "/api/summary" => summary(app, request),
        "/api/items" => items(app, request),
        "/api/offers" => offers(app, request),
        _ => match path.strip_prefix("/api/items/") {
            Some(id) => match id.parse::<i64>() {
                Ok(id) => item(app, request, id),
                Err(_) => Err((400, "item id is not a number".into())),
            },
            None => Err((404, "not found".into())),
        },
    };
    match result {
        Ok(value) => Response::json(200, &value),
        Err((status, message)) => Response::error(status, &message),
    }
}

type ApiResult = Result<Value, (u16, String)>;

fn internal(e: impl std::fmt::Display) -> (u16, String) {
    (500, e.to_string())
}

/// `1h`, `6h`, `24h`, `7d`, `30d` or `all` (seconds; `None` is all).
pub fn parse_range(text: Option<&str>) -> Result<Option<i64>, (u16, String)> {
    Ok(match text.unwrap_or("24h") {
        "1h" => Some(3_600),
        "6h" => Some(6 * 3_600),
        "24h" | "1d" => Some(DAY),
        "7d" => Some(7 * DAY),
        "30d" => Some(30 * DAY),
        "all" => None,
        other => {
            return Err((
                400,
                format!("unknown range {other:?} (1h, 6h, 24h, 7d, 30d, all)"),
            ));
        }
    })
}

fn status_json(app: &App, last_sample: Option<i64>) -> Value {
    let status = app.status.lock().unwrap_or_else(|e| e.into_inner()).clone();
    json!({
        "path": app.ge_path.display().to_string(),
        "ok": status.last_error.is_none() && status.last_ok.is_some(),
        "error": status.last_error,
        "last_attempt": status.last_attempt,
        "last_ok": status.last_ok,
        "last_sample": last_sample,
    })
}

fn healthz(app: &App) -> ApiResult {
    let last = history::last_sample(&app.history()).map_err(internal)?;
    let status = app.status.lock().unwrap_or_else(|e| e.into_inner()).clone();
    Ok(json!({
        "status": if status.last_error.is_none() { "ok" } else { "degraded" },
        "last_sample": last.map(|(_, ts)| ts),
        "error": status.last_error,
    }))
}

/// Bucket width for a span: wide enough for at most `MAX_POINTS` buckets
/// whatever the stored samples' spacing (history kept from a shorter
/// interval is as dense as it was recorded), a multiple of the sampling
/// interval when it is at least one. 0 (every point) only when one-second
/// buckets already fit.
fn bucket_width(app: &App, span: i64) -> i64 {
    let interval = (app.interval_secs as i64).max(1);
    let want = (span + MAX_POINTS - 1) / MAX_POINTS;
    if want <= 1 {
        0
    } else if want < interval {
        want
    } else {
        (want + interval - 1) / interval * interval
    }
}

/// Groups points by `ts / width`: state fields take the bucket's last
/// point, flow fields its sum. `width` 0 keeps every point.
fn bucket<T: Clone>(
    points: Vec<(i64, T)>,
    width: i64,
    merge: impl Fn(&mut T, &T),
) -> Vec<(i64, T)> {
    if width == 0 {
        return points;
    }
    let mut out: Vec<(i64, T)> = Vec::new();
    for (ts, p) in points {
        match out.last_mut() {
            Some((last_ts, last)) if last_ts.div_euclid(width) == ts.div_euclid(width) => {
                merge(last, &p);
                *last_ts = ts;
            }
            _ => out.push((ts, p)),
        }
    }
    out
}

fn summary(app: &App, request: &Request) -> ApiResult {
    let range = parse_range(request.param("range"))?;
    let conn = app.history();
    let last = history::last_sample(&conn).map_err(internal)?;
    let reference = last.map_or(crate::unix_now(), |(_, ts)| ts);
    let since = range.map_or(i64::MIN, |r| reference - r);
    let rows = history::totals_since(&conn, since).map_err(internal)?;
    let current = rows.last().cloned();
    let first = rows.first().cloned();
    let span = match (&first, &current) {
        (Some(a), Some(b)) => b.ts - a.ts,
        _ => 0,
    };
    let window = rows.iter().fold(Totals::default(), |mut acc, t| {
        acc.traded_qty += t.traded_qty;
        acc.traded_value += t.traded_value;
        acc.p2p_qty += t.p2p_qty;
        acc.index_units += t.index_units;
        acc
    });
    let width = bucket_width(app, span);
    let series = bucket(
        rows.into_iter().map(|t| (t.ts, t)).collect(),
        width,
        |a, b| {
            let (qty, value, p2p, units) = (
                a.traded_qty + b.traded_qty,
                a.traded_value + b.traded_value,
                a.p2p_qty + b.p2p_qty,
                a.index_units + b.index_units,
            );
            *a = b.clone();
            a.traded_qty = qty;
            a.traded_value = value;
            a.p2p_qty = p2p;
            a.index_units = units;
        },
    );
    drop(conn);
    Ok(json!({
        "ge": status_json(app, last.map(|(_, ts)| ts)),
        "interval": app.interval_secs,
        "range": request.param("range").unwrap_or("24h"),
        "bucket": if width == 0 { app.interval_secs as i64 } else { width },
        "current": current,
        "start": first,
        "window": {
            "traded_qty": window.traded_qty,
            "traded_value": window.traded_value,
            "p2p_qty": window.p2p_qty,
            "index_units": window.index_units,
        },
        "series": series.into_iter().map(|(_, t)| t).collect::<Vec<_>>(),
    }))
}

/// One row of the item table.
#[derive(Clone, Debug)]
struct Row {
    id: i64,
    name: String,
    now: ItemNow,
    volume: Volume,
    price_before: Option<i64>,
}
impl Row {
    fn change_pct(&self) -> Option<f64> {
        match (self.price_before, self.now.guide_price) {
            (Some(before), Some(now)) if before > 0 => {
                Some((now - before) as f64 * 100.0 / before as f64)
            }
            _ => None,
        }
    }
    fn json(&self) -> Value {
        let n = &self.now;
        json!({
            "id": self.id,
            "name": self.name,
            "guide_price": n.guide_price,
            "bot_stock": n.bot_stock,
            "buy_offers": n.buy_offers,
            "buy_qty": n.buy_qty,
            "sell_offers": n.sell_offers,
            "sell_qty": n.sell_qty,
            "best_buy": n.best_buy,
            "best_sell": n.best_sell,
            "unique_trades": n.unique_trades,
            "listed": n.listed(),
            "volume_24h": self.volume.qty,
            "value_24h": self.volume.value,
            "p2p_24h": self.volume.p2p_qty,
            "index_units_24h": self.volume.index_units,
            "price_24h_ago": self.price_before,
            "change_24h_pct": self.change_pct(),
        })
    }
}

/// Every item's current row with its last-24h volume and price change,
/// measured back from the newest sample.
fn rows(app: &App) -> Result<Vec<Row>, (u16, String)> {
    let conn = app.history();
    let Some((_, last_ts)) = history::last_sample(&conn).map_err(internal)? else {
        return Ok(Vec::new());
    };
    let states = history::latest_states(&conn).map_err(internal)?;
    let cutoff = last_ts - DAY;
    // Volume of every sample inside the window (a sample's volume is the
    // trades since the sample before it; the first sample records none), as
    // the summary's totals count it.
    let volume = match history::first_sample_since(&conn, cutoff).map_err(internal)? {
        Some((id, _)) => history::volume_since(&conn, id).map_err(internal)?,
        None => Default::default(),
    };
    // The price 24h ago: the newest sample at or before the cutoff, else the
    // window's first.
    let baseline = match history::last_sample_until(&conn, cutoff).map_err(internal)? {
        Some(found) => Some(found),
        None => history::first_sample_since(&conn, cutoff).map_err(internal)?,
    };
    let before = match baseline {
        Some((id, _)) => history::states_at(&conn, id).map_err(internal)?,
        None => Default::default(),
    };
    Ok(states
        .into_iter()
        .map(|(id, now)| Row {
            id,
            name: app.names.get(id),
            volume: volume.get(&id).copied().unwrap_or_default(),
            price_before: before.get(&id).and_then(|s| s.guide_price),
            now,
        })
        .collect())
}

fn cmp_opt<T: PartialOrd>(a: Option<T>, b: Option<T>) -> Ordering {
    // Missing values sort last in either direction (handled by the caller).
    match (a, b) {
        (Some(a), Some(b)) => a.partial_cmp(&b).unwrap_or(Ordering::Equal),
        (Some(_), None) => Ordering::Greater,
        (None, Some(_)) => Ordering::Less,
        (None, None) => Ordering::Equal,
    }
}

fn items(app: &App, request: &Request) -> ApiResult {
    let mut rows = rows(app)?;
    let scope = request.param("scope").unwrap_or("listed");
    match scope {
        "all" => {}
        // On the exchange now, or traded in the last 24 hours.
        "listed" => rows.retain(|r| r.now.listed() || r.volume.qty > 0 || r.volume.p2p_qty > 0),
        other => return Err((400, format!("unknown scope {other:?} (listed, all)"))),
    }
    if let Some(q) = request.param("q") {
        let q = q.trim().to_lowercase();
        rows.retain(|r| r.name.to_lowercase().contains(&q) || r.id.to_string() == q);
    }
    let sort = request.param("sort").unwrap_or("volume");
    let key: fn(&Row, &Row) -> Ordering = match sort {
        "name" => |a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()),
        "id" => |a, b| a.id.cmp(&b.id),
        "price" => |a, b| cmp_opt(a.now.guide_price, b.now.guide_price),
        "stock" => |a, b| a.now.bot_stock.cmp(&b.now.bot_stock),
        "buy_qty" => |a, b| a.now.buy_qty.cmp(&b.now.buy_qty),
        "sell_qty" => |a, b| a.now.sell_qty.cmp(&b.now.sell_qty),
        "bid" => |a, b| cmp_opt(a.now.best_buy, b.now.best_buy),
        "ask" => |a, b| cmp_opt(a.now.best_sell, b.now.best_sell),
        "volume" => |a, b| a.volume.qty.cmp(&b.volume.qty),
        "value" => |a, b| a.volume.value.cmp(&b.volume.value),
        "change" => |a, b| cmp_opt(a.change_pct(), b.change_pct()),
        other => {
            return Err((
                400,
                format!(
                    "unknown sort {other:?} (name, id, price, stock, buy_qty, sell_qty, bid, ask, volume, value, change)"
                ),
            ));
        }
    };
    let default_desc = !matches!(sort, "name" | "id");
    let desc = match request.param("order") {
        Some("asc") => false,
        Some("desc") => true,
        None => default_desc,
        Some(other) => return Err((400, format!("unknown order {other:?} (asc, desc)"))),
    };
    rows.sort_by(|a, b| {
        let o = key(a, b);
        let o = if desc { o.reverse() } else { o };
        o.then(a.id.cmp(&b.id))
    });
    let total = rows.len();
    let limit = match request.param("limit") {
        Some(l) => l
            .parse::<usize>()
            .map_err(|_| (400, "limit is not a number".to_string()))?
            .min(5_000),
        None => 100,
    };
    rows.truncate(limit);
    Ok(json!({
        "total": total,
        "scope": scope,
        "sort": sort,
        "order": if desc { "desc" } else { "asc" },
        "items": rows.iter().map(Row::json).collect::<Vec<_>>(),
    }))
}

fn item(app: &App, request: &Request, id: i64) -> ApiResult {
    let range = parse_range(request.param("range"))?;
    let row = rows(app)?.into_iter().find(|r| r.id == id);
    let conn = app.history();
    let last = history::last_sample(&conn).map_err(internal)?;
    let reference = last.map_or(crate::unix_now(), |(_, ts)| ts);
    let since = range.map_or(i64::MIN, |r| reference - r);
    let points = history::item_series(&conn, id, since).map_err(internal)?;
    drop(conn);
    let span = match (points.first(), points.last()) {
        (Some(a), Some(b)) => b.0 - a.0,
        _ => 0,
    };
    let width = bucket_width(app, span);
    let points = bucket(
        points.into_iter().map(|(ts, s, v)| (ts, (s, v))).collect(),
        width,
        |a, b| {
            let v = Volume {
                qty: a.1.qty + b.1.qty,
                value: a.1.value + b.1.value,
                p2p_qty: a.1.p2p_qty + b.1.p2p_qty,
                index_units: a.1.index_units + b.1.index_units,
            };
            *a = (b.0.clone(), v);
        },
    );
    let series: Vec<Value> = points
        .into_iter()
        .map(|(ts, (s, v))| {
            json!({
                "ts": ts,
                "guide_price": s.guide_price,
                "best_buy": s.best_buy,
                "best_sell": s.best_sell,
                "bot_stock": s.bot_stock,
                "buy_qty": s.buy_qty,
                "sell_qty": s.sell_qty,
                "buy_offers": s.buy_offers,
                "sell_offers": s.sell_offers,
                "volume": v.qty,
                "value": v.value,
                "p2p": v.p2p_qty,
            })
        })
        .collect();
    if row.is_none() {
        return Err((404, format!("item {id} has no history")));
    }
    Ok(json!({
        "id": id,
        "name": app.names.get(id),
        "item": row.map(|r| r.json()),
        "range": request.param("range").unwrap_or("24h"),
        "bucket": if width == 0 { app.interval_secs as i64 } else { width },
        "series": series,
    }))
}

fn offers(app: &App, request: &Request) -> ApiResult {
    let item = match request.param("item") {
        Some(i) => Some(
            i.parse::<i64>()
                .map_err(|_| (400, "item is not a number".to_string()))?,
        ),
        None => None,
    };
    let limit = match request.param("limit") {
        Some(l) => l
            .parse::<usize>()
            .map_err(|_| (400, "limit is not a number".to_string()))?
            .min(5_000),
        None => 500,
    };
    let offers = match ge::open_offers(&app.ge_path, item, limit) {
        Ok(o) => o,
        Err(e @ ge::Error::Missing(_)) => return Err((503, e.to_string())),
        Err(e) => return Err((500, e.to_string())),
    };
    Ok(json!({
        "item": item,
        "offers": offers.iter().map(|o| json!({
            "uid": o.uid,
            "player_uid": o.player_uid,
            "item_id": o.item_id,
            "name": app.names.get(o.item_id),
            "side": if o.is_sale { "sell" } else { "buy" },
            "amount_total": o.amount_total,
            "amount_complete": o.amount_complete,
            "remaining": (o.amount_total - o.amount_complete).max(0),
            "offered_value": o.offered_value,
            "time_stamp": o.time_stamp,
            "state": ge::state_name(o.offer_state),
        })).collect::<Vec<_>>(),
    }))
}
