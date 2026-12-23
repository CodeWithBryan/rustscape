// Grand Exchange dashboard. Plain JS, no external requests: every fetch goes
// to this server's /api.
"use strict";

const REFRESH_MS = 30000;
const state = {
  range: localStorage.getItem("ge.range") || "24h",
  sort: "volume",
  order: "desc",
  q: "",
  scopeAll: false,
  item: null,
};
const $ = (id) => document.getElementById(id);

// ---------- formatting ----------
const nf = new Intl.NumberFormat("en-US");
function full(n) { return n == null ? "—" : nf.format(n); }
function compact(n) {
  if (n == null) return "—";
  const a = Math.abs(n);
  const units = [[1e12, "T"], [1e9, "B"], [1e6, "M"], [1e3, "K"]];
  for (const [v, s] of units) {
    if (a >= v) {
      const x = n / v;
      const t = Math.abs(x) >= 100 ? x.toFixed(0) : Math.abs(x) >= 10 ? x.toFixed(1) : x.toFixed(2);
      return (t.includes(".") ? t.replace(/\.?0+$/, "") : t) + s;
    }
  }
  return nf.format(Math.round(n * 100) / 100);
}
function gp(n) { return n == null ? "—" : compact(n) + " gp"; }
function pct(p) {
  if (p == null || !isFinite(p)) return { text: "—", cls: "dim" };
  const t = (p > 0 ? "+" : "") + (Math.abs(p) < 10 ? p.toFixed(2) : p.toFixed(1)) + "%";
  return { text: t, cls: p > 0 ? "up" : p < 0 ? "down" : "dim" };
}
function pad2(n) { return String(n).padStart(2, "0"); }
const DAYS = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
const MONTHS = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
function clock(ts) { const d = new Date(ts * 1000); return pad2(d.getHours()) + ":" + pad2(d.getMinutes()); }
function dateTime(ts) {
  const d = new Date(ts * 1000);
  return d.getDate() + " " + MONTHS[d.getMonth()] + " " + d.getFullYear() + ", " + clock(ts);
}
function ago(ts) {
  if (ts == null) return "never";
  const s = Math.max(0, Math.round(Date.now() / 1000 - ts));
  if (s < 60) return s + " s ago";
  if (s < 3600) return Math.round(s / 60) + " min ago";
  if (s < 86400) return Math.round(s / 3600) + " h ago";
  return Math.round(s / 86400) + " d ago";
}
function duration(s) {
  if (s < 60) return s + " s";
  if (s < 3600) return Math.round(s / 60) + " min";
  if (s < 86400) return +(s / 3600).toFixed(1) + " h";
  return +(s / 86400).toFixed(1) + " d";
}

// ---------- DOM ----------
function h(tag, attrs, ...children) {
  const el = document.createElement(tag);
  for (const [k, v] of Object.entries(attrs || {})) {
    if (v == null || v === false) continue;
    if (k === "class") el.className = v;
    else if (k.startsWith("on")) el.addEventListener(k.slice(2), v);
    else el.setAttribute(k, v === true ? "" : v);
  }
  for (const c of children.flat()) {
    if (c == null) continue;
    el.append(c instanceof Node ? c : document.createTextNode(String(c)));
  }
  return el;
}
const SVG = "http://www.w3.org/2000/svg";
function s(tag, attrs, ...children) {
  const el = document.createElementNS(SVG, tag);
  for (const [k, v] of Object.entries(attrs || {})) if (v != null) el.setAttribute(k, v);
  for (const c of children) if (c != null) el.append(c);
  return el;
}

async function api(path) {
  const r = await fetch(path, { cache: "no-store", credentials: "same-origin" });
  const body = await r.json().catch(() => ({}));
  if (!r.ok) throw new Error(body.error || r.status + " " + r.statusText);
  return body;
}

// ---------- charts ----------
function niceStep(span, count) {
  const raw = span / Math.max(1, count);
  const mag = Math.pow(10, Math.floor(Math.log10(raw)));
  const norm = raw / mag;
  return (norm <= 1 ? 1 : norm <= 2 ? 2 : norm <= 2.5 ? 2.5 : norm <= 5 ? 5 : 10) * mag;
}
function yTicks(lo, hi) {
  if (lo === hi) { const d = Math.abs(lo) * 0.1 || 1; lo -= d; hi += d; }
  const step = niceStep(hi - lo, 4);
  const a = Math.floor(lo / step) * step, b = Math.ceil(hi / step) * step;
  const ticks = [];
  for (let v = a; v <= b + step / 2; v += step) ticks.push(+v.toPrecision(12));
  return { lo: a, hi: b, ticks };
}
const TIME_STEPS = [60, 300, 600, 900, 1800, 3600, 7200, 10800, 21600, 43200, 86400, 172800, 604800, 2592000];
function xTicks(lo, hi, width) {
  const want = Math.max(2, Math.floor(width / 90));
  const step = TIME_STEPS.find((t) => (hi - lo) / t <= want) || TIME_STEPS[TIME_STEPS.length - 1];
  const off = new Date().getTimezoneOffset() * 60;
  const ticks = [];
  for (let t = Math.ceil((lo - off) / step) * step + off; t <= hi; t += step) ticks.push(t);
  const label = (t) => {
    const d = new Date(t * 1000);
    if (step >= 86400) return d.getDate() + " " + MONTHS[d.getMonth()];
    if (d.getHours() === 0 && d.getMinutes() === 0) return DAYS[d.getDay()] + " " + d.getDate();
    return clock(t);
  };
  return { ticks, label };
}

const tooltip = () => $("tooltip");
function showTip(evt, title, rows) {
  const tip = tooltip();
  tip.replaceChildren(
    h("div", { class: "t" }, title),
    ...rows.map((r) => h("div", { class: "r" }, h("span", {}, h("i", { class: "sw " + r.cls }), r.label), h("b", {}, r.value))),
  );
  tip.hidden = false;
  const pad = 14, w = tip.offsetWidth, ht = tip.offsetHeight;
  let x = evt.clientX + pad, y = evt.clientY + pad;
  if (x + w > window.innerWidth - 8) x = evt.clientX - w - pad;
  if (y + ht > window.innerHeight - 8) y = evt.clientY - ht - pad;
  tip.style.left = Math.max(8, x) + "px";
  tip.style.top = Math.max(8, y) + "px";
}
function hideTip() { tooltip().hidden = true; }

/** opts: {points: [{ts, ...}], series: [{key, label, cls}], type: "line"|"bar", fmt, tipFmt, title} */
function chart(el, opts) {
  el.replaceChildren();
  const pts = opts.points || [];
  const series = opts.series;
  const vals = [];
  for (const p of pts) for (const sr of series) if (p[sr.key] != null) vals.push(p[sr.key]);
  if (!pts.length || !vals.length) {
    el.append(h("div", { class: "nodata" }, "No data in this range yet"));
    return;
  }
  const W = el.clientWidth || 600, H = el.clientHeight || 200;
  const bar = opts.type === "bar";
  // A loop, not spread: a long series would overflow the call stack.
  let lo = Infinity, hi = -Infinity;
  for (const v of vals) { if (v < lo) lo = v; if (v > hi) hi = v; }
  if (bar || opts.zero) lo = Math.min(0, lo);
  if (bar && hi === 0) hi = 1;
  const y = yTicks(lo, hi);
  const fmt = opts.fmt || compact;
  const left = Math.max(...y.ticks.map((t) => fmt(t).length)) * 7 + 12;
  const M = { l: left, r: 12, t: 8, b: 22 };
  const pw = Math.max(10, W - M.l - M.r), ph = H - M.t - M.b;
  const bucket = opts.bucket || 60;
  let x0 = pts[0].ts, x1 = pts[pts.length - 1].ts;
  if (bar) x0 -= bucket;
  if (x0 === x1) { x0 -= bucket; x1 += bucket; }
  const X = (t) => M.l + ((t - x0) / (x1 - x0)) * pw;
  const Y = (v) => M.t + ph - ((v - y.lo) / (y.hi - y.lo)) * ph;
  const svg = s("svg", { viewBox: `0 0 ${W} ${H}`, role: "img", "aria-label": opts.title || "" });
  const axis = s("g", { class: "axis" });
  for (const t of y.ticks) {
    axis.append(s("line", { class: t === 0 ? "baseline" : "gridline", x1: M.l, x2: W - M.r, y1: Y(t), y2: Y(t) }));
    axis.append(s("text", { x: M.l - 8, y: Y(t) + 4, "text-anchor": "end" }, document.createTextNode(fmt(t))));
  }
  const xt = xTicks(x0, x1, pw);
  for (const t of xt.ticks) {
    axis.append(s("text", { x: X(t), y: H - 6, "text-anchor": "middle" }, document.createTextNode(xt.label(t))));
  }
  svg.append(axis);

  if (bar) {
    const sr = series[0];
    const bw = Math.max(1, (pw * bucket) / (x1 - x0) - 2);
    for (const p of pts) {
      const v = p[sr.key];
      if (!v) continue;
      const top = Y(Math.max(0, v)), base = Y(0);
      const hgt = Math.max(1, base - top);
      svg.append(s("rect", { class: "bar " + sr.cls, x: X(p.ts) - bw, y: base - hgt, width: bw, height: hgt, rx: bw >= 6 ? 2 : 0 }));
    }
  } else {
    for (const [i, sr] of series.entries()) {
      let d = "", open = false, lastIdx = -1, count = 0;
      for (const [j, p] of pts.entries()) {
        const v = p[sr.key];
        if (v == null) { open = false; continue; }
        d += (open ? "L" : "M") + X(p.ts).toFixed(1) + " " + Y(v).toFixed(1);
        open = true; lastIdx = j; count++;
      }
      if (series.length === 1 && i === 0 && count > 1) {
        const first = pts.find((p) => p[sr.key] != null);
        const area = d + "L" + X(pts[lastIdx].ts).toFixed(1) + " " + Y(Math.max(y.lo, 0)).toFixed(1) +
          "L" + X(first.ts).toFixed(1) + " " + Y(Math.max(y.lo, 0)).toFixed(1) + "Z";
        svg.append(s("path", { class: "area " + sr.cls, d: area }));
      }
      svg.append(s("path", { class: "series " + sr.cls, d }));
      if (count === 1) {
        const p = pts[lastIdx];
        svg.append(s("circle", { class: "marker " + sr.cls, cx: X(p.ts), cy: Y(p[sr.key]), r: 4 }));
      }
    }
  }

  // Hover layer: crosshair, markers and a tooltip for the nearest sample.
  const hover = s("g", { visibility: "hidden" });
  const cross = s("line", { class: "cross", y1: M.t, y2: M.t + ph });
  hover.append(cross);
  const marks = series.map((sr) => { const c = s("circle", { class: "marker " + sr.cls, r: 4.5 }); hover.append(c); return c; });
  svg.append(hover);
  const hit = s("rect", { x: M.l, y: M.t, width: pw, height: ph, fill: "transparent" });
  svg.append(hit);
  const nearest = (cx) => {
    const t = x0 + ((cx - M.l) / pw) * (x1 - x0);
    let a = 0, b = pts.length - 1;
    while (b - a > 1) { const m = (a + b) >> 1; if (pts[m].ts < t) a = m; else b = m; }
    return Math.abs(pts[a].ts - t) <= Math.abs(pts[b].ts - t) ? a : b;
  };
  const move = (evt) => {
    const r = svg.getBoundingClientRect();
    const cx = ((evt.clientX - r.left) / r.width) * W;
    const p = pts[nearest(cx)];
    const px = bar ? X(p.ts) - Math.max(1, (pw * bucket) / (x1 - x0) - 2) / 2 : X(p.ts);
    cross.setAttribute("x1", px); cross.setAttribute("x2", px);
    series.forEach((sr, i) => {
      const v = p[sr.key];
      if (v == null || bar) { marks[i].setAttribute("visibility", "hidden"); return; }
      marks[i].setAttribute("visibility", "visible");
      marks[i].setAttribute("cx", px); marks[i].setAttribute("cy", Y(v));
    });
    hover.setAttribute("visibility", "visible");
    const title = bar && bucket > 60 ? clock(p.ts - bucket) + "–" + clock(p.ts) + ", " + dateTime(p.ts).split(",")[0] : dateTime(p.ts);
    showTip(evt, title, series.map((sr) => ({ label: sr.label, cls: sr.cls, value: p[sr.key] == null ? "—" : (opts.tipFmt || full)(p[sr.key]) })));
  };
  hit.addEventListener("pointermove", move);
  hit.addEventListener("pointerdown", move);
  hit.addEventListener("pointerleave", () => { hover.setAttribute("visibility", "hidden"); hideTip(); });
  el.append(svg);
}

function legend(el, series) {
  el.replaceChildren(...series.map((sr) => h("span", {}, h("i", { class: "sw " + sr.cls }), sr.label)));
}

// ---------- tiles ----------
function tile(k, v, d, dcls) {
  return h("div", { class: "card tile" }, h("div", { class: "k" }, k), h("div", { class: "v", title: v }, v),
    d != null ? h("div", { class: "d " + (dcls || "") }, d) : null);
}
function rangeLabel(r) { return r === "all" ? "all time" : "last " + r; }

// ---------- status ----------
function showStatus(ge) {
  const el = $("status");
  const ok = ge.ok;
  el.className = "status " + (ok ? "ok" : ge.last_sample ? "bad" : "");
  el.replaceChildren(h("i", { class: "dot", "aria-hidden": "true" }),
    ok ? "Sampling · last sample " + ago(ge.last_sample) : ge.error ? "Sampling failed · last sample " + ago(ge.last_sample) : "Waiting for the first sample");
  const banner = $("banner");
  if (ge.error) {
    banner.hidden = false;
    banner.className = "banner" + (ge.last_sample ? "" : " error");
    banner.replaceChildren(h("strong", {}, "The GE database could not be read. "), ge.error,
      ge.last_sample ? h("span", { class: "muted" }, " Showing the history up to " + dateTime(ge.last_sample) + ".") : null);
  } else if (!ge.last_sample) {
    banner.hidden = false;
    banner.className = "banner";
    banner.replaceChildren("No samples yet. The first one is taken when the dashboard starts reading " + ge.path + ".");
  } else {
    banner.hidden = true;
  }
}

// ---------- overview ----------
async function loadOverview() {
  const sum = await api("/api/summary?range=" + encodeURIComponent(state.range));
  showStatus(sum.ge);
  const c = sum.current, st = sum.start;
  const tiles = $("tiles");
  if (c) {
    const ch = st && st.market_value ? pct(((c.market_value - st.market_value) * 100) / st.market_value) : pct(null);
    tiles.replaceChildren(
      tile("Market value (est.)", gp(c.market_value), ch.text + " · " + rangeLabel(state.range), ch.cls),
      tile("Items listed", full(c.items_listed), "bot stock or open offers"),
      tile("Bot stock", compact(c.bot_stock), full(c.bot_stock) + " units"),
      tile("Open offers", full(c.open_offers), full(c.open_buy_offers) + " buy · " + full(c.open_sell_offers) + " sell"),
      tile("Units traded", compact(sum.window.traded_qty), gp(sum.window.traded_value) + " · " + rangeLabel(state.range)),
      tile("Player-to-player", compact(sum.window.p2p_qty), "units sold by players · " + rangeLabel(state.range)),
    );
  } else {
    tiles.replaceChildren();
  }
  const pts = sum.series;
  chart($("c-value"), { points: pts, series: [{ key: "market_value", label: "Market value", cls: "c1" }], tipFmt: (v) => full(v) + " gp", title: "Estimated market value over time" });
  chart($("c-stock"), { points: pts, series: [{ key: "bot_stock", label: "Bot stock", cls: "c1" }], title: "Bot stock over time" });
  chart($("c-offers"), {
    points: pts, zero: true, title: "Open buy and sell offers over time",
    series: [{ key: "open_buy_offers", label: "Buy offers", cls: "c1" }, { key: "open_sell_offers", label: "Sell offers", cls: "c2" }],
  });
  $("c-trades-hint").textContent = "units per " + duration(sum.bucket);
  chart($("c-trades"), { points: pts, type: "bar", bucket: sum.bucket, series: [{ key: "traded_qty", label: "Units traded", cls: "c1" }], title: "Units traded per interval" });
  addOffersLegend();
  await loadItems();
}
function addOffersLegend() {
  const fig = $("c-offers").parentElement;
  if (!fig.querySelector(".legend")) {
    const l = h("div", { class: "legend" });
    legend(l, [{ label: "Buy offers", cls: "c1" }, { label: "Sell offers", cls: "c2" }]);
    fig.insertBefore(l, $("c-offers"));
  }
}

async function loadItems() {
  const p = new URLSearchParams({ sort: state.sort, order: state.order, limit: "500", scope: state.scopeAll ? "all" : "listed" });
  if (state.q) p.set("q", state.q);
  const data = await api("/api/items?" + p);
  const body = $("items").tBodies[0];
  body.replaceChildren(...data.items.map((it) => {
    const ch = pct(it.change_24h_pct);
    const open = () => { location.hash = "#/item/" + it.id; };
    return h("tr", { class: "link", tabindex: "0", onclick: open, onkeydown: (e) => { if (e.key === "Enter") open(); } },
      h("td", { class: "l name" }, it.name),
      h("td", { class: "dim" }, it.id),
      h("td", {}, full(it.guide_price)),
      h("td", {}, full(it.bot_stock)),
      h("td", {}, it.buy_qty ? full(it.buy_qty) : h("span", { class: "dim" }, "0")),
      h("td", {}, it.sell_qty ? full(it.sell_qty) : h("span", { class: "dim" }, "0")),
      h("td", {}, full(it.best_buy)),
      h("td", {}, full(it.best_sell)),
      h("td", {}, it.volume_24h ? full(it.volume_24h) : h("span", { class: "dim" }, "0")),
      h("td", { class: ch.cls }, ch.text));
  }));
  $("count").textContent = data.total > data.items.length ? `showing ${data.items.length} of ${full(data.total)}` : full(data.total) + " items";
  $("items-empty").hidden = data.items.length > 0;
  for (const th of $("items").tHead.rows[0].cells) {
    if (th.dataset.sort === state.sort) th.setAttribute("aria-sort", state.order === "asc" ? "ascending" : "descending");
    else th.removeAttribute("aria-sort");
  }
}

// ---------- item detail ----------
async function loadDetail(id) {
  const [d, sum] = await Promise.all([
    api(`/api/items/${id}?range=${encodeURIComponent(state.range)}`),
    api("/api/summary?range=1h"),
  ]);
  showStatus(sum.ge);
  $("detail-title").textContent = d.name;
  $("detail-id").textContent = "id " + d.id;
  document.title = d.name + " · Grand Exchange";
  const it = d.item;
  if (it) {
    const ch = pct(it.change_24h_pct);
    $("detail-tiles").replaceChildren(
      tile("Guide price", gp(it.guide_price), ch.text + " · 24h", ch.cls),
      tile("Best bid", gp(it.best_buy), full(it.buy_offers) + " buy offers"),
      tile("Best ask", gp(it.best_sell), full(it.sell_offers) + " sell offers"),
      tile("Bot stock", compact(it.bot_stock), full(it.bot_stock) + " units"),
      tile("Open buy quantity", compact(it.buy_qty), "units wanted"),
      tile("Open sell quantity", compact(it.sell_qty), "units offered"),
      tile("24h volume", compact(it.volume_24h), gp(it.value_24h) + " paid"),
    );
  } else {
    $("detail-tiles").replaceChildren();
  }
  const pts = d.series;
  const price = [
    { key: "guide_price", label: "Guide price", cls: "c1" },
    { key: "best_buy", label: "Best bid", cls: "c3" },
    { key: "best_sell", label: "Best ask", cls: "c2" },
  ];
  legend($("l-price"), price);
  chart($("d-price"), { points: pts, series: price, tipFmt: (v) => full(v) + " gp", title: "Price over time" });
  chart($("d-stock"), { points: pts, zero: true, series: [{ key: "bot_stock", label: "Bot stock", cls: "c1" }], title: "Bot stock over time" });
  const open = [{ key: "buy_qty", label: "Buy", cls: "c1" }, { key: "sell_qty", label: "Sell", cls: "c2" }];
  legend($("l-open"), open);
  chart($("d-open"), { points: pts, zero: true, series: open, title: "Open player quantity over time" });
  $("d-volume-hint").textContent = "units per " + duration(d.bucket);
  chart($("d-volume"), { points: pts, type: "bar", bucket: d.bucket, series: [{ key: "volume", label: "Units traded", cls: "c1" }], title: "Units traded per interval" });

  const body = $("offers").tBodies[0];
  try {
    const o = await api("/api/offers?item=" + id);
    body.replaceChildren(...o.offers.map((x) => h("tr", {},
      h("td", { class: "l" }, h("span", { class: "side " + x.side }, x.side)),
      h("td", { class: "dim" }, "#" + x.uid),
      h("td", {}, x.player_uid),
      h("td", {}, full(x.offered_value)),
      h("td", {}, full(x.amount_complete) + " / " + full(x.amount_total)),
      h("td", {}, full(x.remaining)),
      h("td", { class: "l dim" }, x.state),
      h("td", { class: "l dim" }, x.time_stamp ? dateTime(Math.floor(x.time_stamp / 1000)) : "—"))));
    $("offers-count").textContent = o.offers.length + " open";
    $("offers-empty").hidden = o.offers.length > 0;
    $("offers-empty").textContent = "No open player offers for this item.";
  } catch (e) {
    body.replaceChildren();
    $("offers-count").textContent = "";
    $("offers-empty").hidden = false;
    $("offers-empty").textContent = "Live offers unavailable: " + e.message;
  }
}

// ---------- routing and refresh ----------
let timer = null;
async function refresh() {
  clearTimeout(timer);
  try {
    if (state.item != null) await loadDetail(state.item);
    else await loadOverview();
  } catch (e) {
    const el = $("status");
    el.className = "status bad";
    el.replaceChildren(h("i", { class: "dot", "aria-hidden": "true" }), "Dashboard unreachable: " + e.message);
  }
  timer = setTimeout(refresh, REFRESH_MS);
}
function route() {
  const m = location.hash.match(/^#\/item\/(-?\d+)/);
  state.item = m ? Number(m[1]) : null;
  $("overview").hidden = state.item != null;
  $("detail").hidden = state.item == null;
  if (state.item == null) document.title = "Grand Exchange dashboard";
  hideTip();
  window.scrollTo(0, 0);
  refresh();
}

function init() {
  $("refresh-secs").textContent = REFRESH_MS / 1000;
  for (const b of $("ranges").querySelectorAll("button")) {
    b.setAttribute("aria-pressed", String(b.dataset.range === state.range));
    b.addEventListener("click", () => {
      state.range = b.dataset.range;
      localStorage.setItem("ge.range", state.range);
      for (const o of $("ranges").querySelectorAll("button")) o.setAttribute("aria-pressed", String(o === b));
      refresh();
    });
  }
  for (const th of $("items").tHead.rows[0].cells) {
    const key = th.dataset.sort;
    const label = th.textContent;
    th.replaceChildren(h("button", { type: "button", onclick: () => {
      if (state.sort === key) state.order = state.order === "asc" ? "desc" : "asc";
      else { state.sort = key; state.order = key === "name" || key === "id" ? "asc" : "desc"; }
      loadItems().catch(() => {});
    } }, label));
  }
  let debounce = null;
  $("q").addEventListener("input", (e) => {
    clearTimeout(debounce);
    debounce = setTimeout(() => { state.q = e.target.value.trim(); loadItems().catch(() => {}); }, 200);
  });
  $("scope-all").addEventListener("change", (e) => { state.scopeAll = e.target.checked; loadItems().catch(() => {}); });
  let resize = null;
  window.addEventListener("resize", () => { clearTimeout(resize); resize = setTimeout(refresh, 250); });
  window.addEventListener("hashchange", route);
  route();
}
document.addEventListener("DOMContentLoaded", init);
