//! The native side of the Fishing Trawler corpus: replays one case's
//! operations over `world::fishing_trawler` with a recording host that
//! answers from the case's declared state, as the oracle's adapters do
//! (oracle/fishing-trawler).
use rs09_server::world::fishing_trawler::{
    self as ft, Dialogue, Error, Host, Kind, Loc, Obj, PlayerPulse, Region, Result, Target,
    Trawler, WorldPulse,
};
use serde_json::{Value, json};
use std::collections::HashMap;

struct Player {
    name: String,
    fishing: i32,
    held: HashMap<i32, i32>,
    z: i32,
    ultimate: bool,
    bank_full: bool,
    rolls: Option<i32>,
    session: Option<usize>,
    logout: Vec<String>,
    pulse: Option<PlayerPulse>,
    dialogue: Option<Dialogue>,
}

struct World<'a> {
    state: &'a Value,
    trace: Vec<Value>,
    trawler: Trawler<usize, usize>,
    ticks: i32,
    players: Vec<Player>,
    pulses: Vec<WorldPulse>,
    booted: bool,
    npcs: usize,
    ended: bool,
    draws: HashMap<&'static str, usize>,
}

fn loc(l: Loc) -> Value {
    json!([l[0], l[1], l[2]])
}
fn bits(v: f64) -> String {
    format!("d:{:016x}", v.to_bits())
}

impl World<'_> {
    fn emit(&mut self, row: Value) {
        self.trace.push(row);
    }
    fn who(&self, p: usize) -> String {
        self.players[p].name.clone()
    }
    fn draw(&mut self, key: &'static str) -> Option<Value> {
        let list = self.state[key].as_array()?;
        let n = self.draws.entry(key).or_insert(0);
        let v = list.get(*n).cloned();
        if v.is_some() {
            *n += 1;
        }
        v
    }
    fn default(&self, key: &str) -> i32 {
        self.state[key].as_i64().unwrap_or(0) as i32
    }
    fn lines(lines: &[&str]) -> Value {
        json!(lines)
    }
}

impl Host for World<'_> {
    type P = usize;
    type N = usize;
    fn state(&mut self) -> &mut Trawler<usize, usize> {
        &mut self.trawler
    }
    fn ticks(&mut self) -> i32 {
        self.ticks
    }
    fn dev_mode(&mut self) -> bool {
        false
    }
    fn submit(&mut self, pulse: WorldPulse) -> Result<()> {
        self.emit(json!(["submit", pulse.class(), pulse.delay()]));
        self.pulses.push(pulse);
        Ok(())
    }
    fn message(&mut self, p: &usize, text: &str) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["message", w, text]));
        Ok(())
    }
    fn dialogue(&mut self, p: &usize, lines: &[&str]) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["dialogue", w, Self::lines(lines)]));
        Ok(())
    }
    fn options(&mut self, p: &usize, title: &str, options: &[&str]) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["options", w, title, Self::lines(options)]));
        Ok(())
    }
    fn guilty_dialogue(&mut self, p: &usize, lines: &[&str]) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!([
            "entityDialogue",
            w,
            w,
            "GUILTY",
            Self::lines(lines)
        ]));
        Ok(())
    }
    fn open_dialogue(&mut self, p: &usize, key: i32) -> Result<bool> {
        let w = self.who(*p);
        self.emit(json!(["openDialogue", w, key]));
        if !self.booted || (key != ft::LOOT_DIALOGUE && key != ft::REPAIR_DIALOGUE) {
            return Ok(false);
        }
        let mut d = Dialogue::new(key);
        let opened = ft::dialogue_open(self, p, &mut d);
        match opened {
            Ok(true) => {
                self.players[*p].dialogue = Some(d);
                Ok(true)
            }
            Ok(false) => {
                self.players[*p].dialogue = None;
                Ok(false)
            }
            Err(e) => {
                // The interpreter keeps the instance its open threw from.
                self.players[*p].dialogue = Some(d);
                Err(e)
            }
        }
    }
    fn end_dialogue(&mut self, p: &usize) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["end", w]));
        self.players[*p].dialogue = None;
        self.ended = true;
        Ok(())
    }
    fn dynamic_region(&mut self, id: i32) -> Result<Region> {
        let n = self.draws.entry("bases").or_insert(0);
        let b = self.state["bases"][*n].clone();
        *n += 1;
        let (x, y) = (b[0].as_i64().unwrap() as i32, b[1].as_i64().unwrap() as i32);
        let region = Region {
            id: ((x >> 6) << 8) | (y >> 6),
            base: [x, y, 0],
        };
        self.emit(json!(["dynamicRegion", id, region.id, loc(region.base)]));
        Ok(region)
    }
    fn music(&mut self, region: &Region, music: i32) -> Result<()> {
        self.emit(json!(["music", region.id, music]));
        Ok(())
    }
    fn open_overlay(&mut self, p: &usize, id: i32) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["openOverlay", w, id]));
        Ok(())
    }
    fn open(&mut self, p: &usize, id: i32) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["open", w, id]));
        Ok(())
    }
    fn close_overlay(&mut self, p: &usize) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["closeOverlay", w]));
        Ok(())
    }
    fn teleport(&mut self, p: &usize, at: Loc) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["teleport", w, loc(at)]));
        Ok(())
    }
    fn set_location(&mut self, p: &usize, at: Loc) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["setLocation", w, loc(at)]));
        self.players[*p].z = at[2];
        Ok(())
    }
    fn session_of(&mut self, p: &usize) -> Result<Option<usize>> {
        Ok(self.players[*p].session)
    }
    fn set_session(&mut self, p: &usize, session: usize) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!([
            "setAttribute",
            w,
            ft::SESSION_ATTRIBUTE,
            format!("session#{session}")
        ]));
        self.players[*p].session = Some(session);
        Ok(())
    }
    fn remove_session(&mut self, p: &usize) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["removeAttribute", w, ft::SESSION_ATTRIBUTE]));
        self.players[*p].session = None;
        Ok(())
    }
    fn rolls(&mut self, p: &usize) -> Result<i32> {
        Ok(self.players[*p].rolls.unwrap_or(0))
    }
    fn set_rolls(&mut self, p: &usize, rolls: i32) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["setAttribute", w, ft::ROLLS_ATTRIBUTE, rolls]));
        self.players[*p].rolls = Some(rolls);
        Ok(())
    }
    fn remove_rolls(&mut self, p: &usize, key: &str) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["removeAttribute", w, key]));
        self.players[*p].rolls = None;
        Ok(())
    }
    fn increment(&mut self, p: &usize, key: &str) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["increment", w, key]));
        Ok(())
    }
    fn logout_listener(&mut self, p: &usize, key: &str) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["logoutListener", w, key]));
        self.players[*p].logout.push(key.into());
        Ok(())
    }
    fn clear_logout_listener(&mut self, p: &usize, key: &str) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["clearLogoutListener", w, key]));
        self.players[*p].logout.retain(|k| k != key);
        Ok(())
    }
    fn lock_teleport(&mut self, p: &usize, ticks: i32) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["lockTeleport", w, ticks]));
        Ok(())
    }
    fn unlock_teleport(&mut self, p: &usize) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["unlockTeleport", w]));
        Ok(())
    }
    fn lock_interactions(&mut self, p: &usize, ticks: i32) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["lockInteractions", w, ticks]));
        Ok(())
    }
    fn zone_register(&mut self, b: [i32; 4]) -> Result<()> {
        self.emit(json!(["zoneRegister", ft::SESSION_ZONE, b]));
        Ok(())
    }
    fn zone_unregister(&mut self, b: [i32; 4]) -> Result<()> {
        self.emit(json!(["zoneUnregister", ft::SESSION_ZONE, b]));
        Ok(())
    }
    fn npc_new(&mut self, id: i32) -> Result<usize> {
        let n = self.npcs;
        self.npcs += 1;
        self.emit(json!(["npc", format!("npc#{n}"), id]));
        Ok(n)
    }
    fn npc_walks(&mut self, n: &usize, walks: bool) -> Result<()> {
        self.emit(json!(["npcWalks", format!("npc#{n}"), walks]));
        Ok(())
    }
    fn npc_path_bound(&mut self, n: &usize, bound: bool) -> Result<()> {
        self.emit(json!(["npcPathBound", format!("npc#{n}"), bound]));
        Ok(())
    }
    fn npc_location(&mut self, n: &usize, at: Loc) -> Result<()> {
        self.emit(json!(["npcLocation", format!("npc#{n}"), loc(at)]));
        Ok(())
    }
    fn npc_respawn(&mut self, n: &usize, respawn: bool) -> Result<()> {
        self.emit(json!(["npcRespawn", format!("npc#{n}"), respawn]));
        Ok(())
    }
    fn npc_walk_radius(&mut self, n: &usize, radius: i32) -> Result<()> {
        self.emit(json!(["npcWalkRadius", format!("npc#{n}"), radius]));
        Ok(())
    }
    fn npc_init(&mut self, n: &usize) -> Result<()> {
        self.emit(json!(["npcInit", format!("npc#{n}")]));
        Ok(())
    }
    fn npc_clear(&mut self, n: &usize) -> Result<()> {
        self.emit(json!(["npcClear", format!("npc#{n}")]));
        Ok(())
    }
    fn npc_chat(&mut self, n: &usize, text: &str) -> Result<()> {
        self.emit(json!(["npcChat", format!("npc#{n}"), text]));
        Ok(())
    }
    fn npc_walk_reset(&mut self, n: &usize) -> Result<()> {
        self.emit(json!(["npcWalkReset", format!("npc#{n}")]));
        Ok(())
    }
    fn npc_add_path(&mut self, n: &usize, x: i32, y: i32, run: bool) -> Result<()> {
        self.emit(json!(["npcPath", format!("npc#{n}"), x, y, run]));
        Ok(())
    }
    fn replace(&mut self, remove: Obj, construct: Obj) -> Result<bool> {
        let ok = self
            .draw("replaces")
            .map(|v| v.as_bool().unwrap())
            .unwrap_or(true);
        self.emit(json!([
            "replace",
            remove.id,
            loc(remove.at),
            remove.rot,
            construct.id,
            loc(construct.at),
            construct.rot,
            ok
        ]));
        Ok(ok)
    }
    fn random(&mut self, bound: i32) -> Result<i32> {
        let v = self
            .draw("rolls")
            .map(|v| v.as_i64().unwrap() as i32)
            .unwrap_or_else(|| self.default("rollDefault"));
        self.emit(json!(["random", bound, v]));
        Ok(v)
    }
    fn random_double(&mut self, a: f64, b: f64) -> Result<f64> {
        let v = self
            .draw("doubles")
            .map(|v| v.as_f64().unwrap())
            .unwrap_or(0.0);
        self.emit(json!(["randomDouble", bits(a), bits(b), bits(v)]));
        Ok(v)
    }
    fn roll_table(&mut self, table: &[(i32, i32)]) -> Result<i32> {
        let v = self
            .draw("tables")
            .map(|v| v.as_i64().unwrap() as i32)
            .unwrap_or(0);
        self.emit(json!(["rollTable", table.len(), v]));
        Ok(v)
    }
    fn kotlin_int(&mut self, bound: i32) -> Result<i32> {
        let v = self
            .draw("kints")
            .map(|v| v.as_i64().unwrap() as i32)
            .unwrap_or_else(|| self.default("kintDefault"));
        self.emit(json!(["kotlinInt", bound, v]));
        Ok(v)
    }
    fn kotlin_bool(&mut self) -> Result<bool> {
        let v = self
            .draw("kbools")
            .map(|v| v.as_bool().unwrap())
            .unwrap_or(false);
        self.emit(json!(["kotlinBool", v]));
        Ok(v)
    }
    fn inventory_remove(&mut self, p: &usize, id: i32, amount: i32) -> Result<bool> {
        let have = self.players[*p].held.get(&id).copied().unwrap_or(0);
        let ok = have >= amount;
        if ok {
            self.players[*p].held.insert(id, have - amount);
        }
        let w = self.who(*p);
        self.emit(json!(["remove", w, id, amount, ok]));
        Ok(ok)
    }
    fn inventory_add(&mut self, p: &usize, id: i32, amount: i32) -> Result<bool> {
        let ok = !self.state["inventoryFull"].as_bool().unwrap_or(false);
        if ok {
            *self.players[*p].held.entry(id).or_insert(0) += amount;
        }
        let w = self.who(*p);
        self.emit(json!(["add", w, id, amount, ok]));
        Ok(ok)
    }
    fn lock(&mut self, p: &usize) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["lock", w]));
        Ok(())
    }
    fn unlock(&mut self, p: &usize) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["unlock", w]));
        Ok(())
    }
    fn run_pulse(&mut self, p: &usize, pulse: PlayerPulse) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["run", w, pulse.class()]));
        self.players[*p].pulse = Some(pulse);
        Ok(())
    }
    fn animate(&mut self, p: &usize, id: i32) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["animate", w, id]));
        Ok(())
    }
    fn set_animations(&mut self, p: &usize, id: i32) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["setAnimations", w, id]));
        Ok(())
    }
    fn default_animations(&mut self, p: &usize) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["defaultAnimations", w]));
        Ok(())
    }
    fn sync(&mut self, p: &usize) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["sync", w]));
        Ok(())
    }
    fn fishing_level(&mut self, p: &usize) -> Result<i32> {
        Ok(self.players[*p].fishing)
    }
    fn add_xp(&mut self, p: &usize, skill: i32, xp: f64) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["xp", w, skill, bits(xp)]));
        Ok(())
    }
    fn interface_config(&mut self, p: &usize, iface: i32, child: i32, hidden: bool) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["interfaceConfig", w, iface, child, hidden]));
        Ok(())
    }
    fn string(&mut self, p: &usize, text: &str, iface: i32, child: i32) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["string", w, text, iface, child]));
        Ok(())
    }
    fn varp(&mut self, p: &usize, index: i32, value: i32, save: bool) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["varp", w, index, value, save]));
        Ok(())
    }
    fn add_to_bank(&mut self, p: &usize, id: i32, amount: i32) -> Result<bool> {
        let ok = !self.players[*p].bank_full;
        let w = self.who(*p);
        self.emit(json!(["addItem", w, id, amount, "BANK", ok]));
        Ok(ok)
    }
    fn add_item_or_drop(&mut self, p: &usize, id: i32, amount: i32) -> Result<()> {
        let w = self.who(*p);
        self.emit(json!(["addItemOrDrop", w, id, amount]));
        Ok(())
    }
    fn ultimate(&mut self, p: &usize) -> Result<bool> {
        Ok(self.players[*p].ultimate)
    }
    fn item_name(&mut self, id: i32) -> Result<String> {
        Ok(self.state["names"][id.to_string()]
            .as_str()
            .unwrap_or("null")
            .to_string())
    }
    fn player_z(&mut self, p: &usize) -> Result<i32> {
        Ok(self.players[*p].z)
    }
}

fn failure(e: &Error) -> String {
    match e {
        Error::Null => "Null".into(),
        Error::Index => "Index".into(),
        Error::NoSuchElement => "NoSuchElement".into(),
        Error::Binding(text) => format!("binding: {text}"),
    }
}

fn i(op: &Value, key: &str) -> i32 {
    op[key].as_i64().unwrap() as i32
}
fn at(v: &Value) -> Loc {
    [0, 1, 2].map(|n| v[n].as_i64().unwrap() as i32)
}
fn player_of(op: &Value) -> usize {
    op["player"].as_u64().unwrap_or(0) as usize
}

impl World<'_> {
    fn snapshot(&self, s: usize) -> Value {
        let t = &self.trawler.all[s];
        let names =
            |list: &[usize]| -> Vec<String> { list.iter().map(|p| format!("npc#{p}")).collect() };
        json!({
            "serial": format!("session#{s}"),
            "players": t.players.iter().map(|p| self.players[*p].name.clone()).collect::<Vec<_>>(),
            "netRipped": t.net_ripped,
            "fish": t.fish_amount,
            "timeLeft": t.time_left,
            "region": t.region.id,
            "base": loc(t.region.base),
            "active": t.is_active,
            "sank": t.boat_sank,
            "holes": t.hole_locations.iter().map(|l| loc(*l)).collect::<Vec<_>>(),
            "maxHoles": t.max_holes,
            "water": t.water_amount,
            "murphy": t.murphy.map(|m| format!("npc#{m}")),
            "murphyLocations": t.murphy_locations.iter().map(|l| loc(*l)).collect::<Vec<_>>(),
            "npcs": names(&t.npcs),
            "inactive": t.inactive_ticks,
        })
    }

    fn session_index(&self, op: &Value) -> Result<usize> {
        let n = op["session"].as_u64().unwrap_or(0) as usize;
        self.trawler.sessions.get(n).copied().ok_or(Error::Index)
    }

    fn step(&mut self, op: &Value) -> Result<Value> {
        match op["op"].as_str().unwrap() {
            "boot" => {
                for (_, ids, kind, option) in ft::LISTENERS {
                    let kind = match kind {
                        Kind::Scenery => "SCENERY",
                        Kind::Item => "ITEM",
                    };
                    self.emit(json!(["listen", ids, kind, [option]]));
                }
                self.emit(json!(["registerActivity", ft::ACTIVITY_NAME]));
                ft::configure(self)?;
                self.booted = true;
                Ok(Value::Null)
            }
            "tick" => {
                self.ticks = self.ticks.wrapping_add(i(op, "n"));
                Ok(Value::Null)
            }
            "pulse" => {
                let n = i(op, "index") as usize;
                if n >= self.pulses.len() {
                    return Ok(json!("none"));
                }
                let mut pulse = std::mem::replace(&mut self.pulses[n], WorldPulse::Waiting);
                let result = ft::world_pulse(self, &mut pulse);
                self.pulses[n] = pulse;
                Ok(json!(result?))
            }
            "interact" => {
                let kind = if op["type"] == "ITEM" {
                    Kind::Item
                } else {
                    Kind::Scenery
                };
                let id = i(op, "id");
                let option = op["option"].as_str().unwrap().to_lowercase();
                let found = self.booted.then(|| {
                    ft::LISTENERS
                        .iter()
                        .find(|(_, ids, k, o)| *k == kind && ids.contains(&id) && *o == option)
                        .map(|(l, ..)| *l)
                });
                let Some(Some(listener)) = found else {
                    return Ok(json!("none"));
                };
                let target = match kind {
                    Kind::Item => Target::Item { id, amount: 1 },
                    Kind::Scenery => Target::Scenery(Obj {
                        id,
                        at: at(&op["at"]),
                        rot: op["rot"].as_i64().unwrap_or(0) as i32,
                    }),
                };
                let p = player_of(op);
                Ok(json!(ft::handle(self, listener, &p, target)?))
            }
            "ppulse" => {
                let p = player_of(op);
                let Some(mut pulse) = self.players[p].pulse.take() else {
                    return Ok(json!("none"));
                };
                let result = ft::player_pulse(self, &p, &mut pulse);
                if !matches!(result, Ok(true)) {
                    self.players[p].pulse = Some(pulse);
                }
                Ok(json!(result?))
            }
            "handle" => {
                let p = player_of(op);
                let Some(mut d) = self.players[p].dialogue.take() else {
                    return Ok(json!("none"));
                };
                self.ended = false;
                self.players[p].dialogue = Some(d.clone());
                let result = ft::dialogue_handle(self, &p, &mut d, i(op, "iface"), i(op, "button"));
                if !self.ended {
                    self.players[p].dialogue = Some(d);
                }
                Ok(json!(result?))
            }
            "logout" => {
                let p = player_of(op);
                let key = op["key"].as_str().unwrap();
                if !self.players[p].logout.iter().any(|k| k == key) {
                    return Ok(json!("none"));
                }
                ft::logout(self, &p)?;
                Ok(Value::Null)
            }
            "add" => {
                let p = player_of(op);
                ft::add_player(self, &p)?;
                Ok(Value::Null)
            }
            "remove" => {
                let p = player_of(op);
                ft::remove_player(self, &p);
                Ok(Value::Null)
            }
            "start" => {
                let p = player_of(op);
                Ok(json!(ft::activity_start(self, &p)))
            }
            "session" => {
                if let Some(of) = op["of"].as_u64() {
                    return Ok(match self.players[of as usize].session {
                        Some(s) => self.snapshot(s),
                        None => json!("none"),
                    });
                }
                let n = op["session"].as_u64().unwrap_or(0) as usize;
                Ok(match self.trawler.sessions.get(n) {
                    Some(&s) => self.snapshot(s),
                    None => json!("none"),
                })
            }
            "activity" => Ok(json!({
                "waiting": self.trawler.waiting.iter().map(|p| self.players[*p].name.clone()).collect::<Vec<_>>(),
                "sessions": self.trawler.sessions.len(),
                "nextStart": self.trawler.next_start,
            })),
            "set" => {
                let s = self.session_index(op)?;
                let t = &mut self.trawler.all[s];
                let v = &op["value"];
                match op["field"].as_str().unwrap() {
                    "water" => t.water_amount = v.as_i64().unwrap() as i32,
                    "fish" => t.fish_amount = v.as_i64().unwrap() as i32,
                    "timeLeft" => t.time_left = v.as_i64().unwrap() as i32,
                    "netRipped" => t.net_ripped = v.as_bool().unwrap(),
                    "maxHoles" => t.max_holes = v.as_i64().unwrap() as i32,
                    "sank" => t.boat_sank = v.as_bool().unwrap(),
                    other => panic!("field {other}"),
                }
                Ok(Value::Null)
            }
            "loot" => Ok(json!(ft::get_loot(
                self,
                i(op, "level"),
                i(op, "rolls"),
                op["skip"].as_bool().unwrap()
            )?)),
            "reward" => {
                let p = player_of(op);
                ft::add_loot_and_message(
                    self,
                    &p,
                    i(op, "level"),
                    i(op, "rolls"),
                    op["skip"].as_bool().unwrap(),
                )?;
                Ok(Value::Null)
            }
            "overlay" => {
                let p = player_of(op);
                ft::send_overlay(
                    self,
                    &p,
                    i(op, "water"),
                    op["ripped"].as_bool().unwrap(),
                    i(op, "fish"),
                    i(op, "time"),
                )?;
                Ok(Value::Null)
            }
            "spawnHole" => {
                let s = self.session_index(op)?;
                ft::spawn_hole(self, s)?;
                Ok(Value::Null)
            }
            "tickMurphy" => {
                let s = self.session_index(op)?;
                ft::tick_murphy(self, s)?;
                Ok(Value::Null)
            }
            "repairNet" => {
                let s = self.session_index(op)?;
                let p = player_of(op);
                ft::repair_net(self, s, &p)?;
                Ok(Value::Null)
            }
            "repairHole" => {
                let s = self.session_index(op)?;
                let p = player_of(op);
                let hole = Obj {
                    id: i(op, "id"),
                    at: at(&op["at"]),
                    rot: i(op, "rot"),
                };
                ft::repair_hole(self, s, &p, hole)?;
                Ok(Value::Null)
            }
            other => panic!("unknown op {other}"),
        }
    }
}

/// Replays one case: each operation's result (or failure) and its trace.
pub fn replay(case: &Value) -> Value {
    let state = &case["state"];
    let ticks = state["ticks"].as_i64().unwrap() as i32;
    let players = state["players"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| Player {
            name: p["name"].as_str().unwrap().into(),
            fishing: p["fishing"].as_i64().unwrap_or(1) as i32,
            held: p["inventory"]
                .as_object()
                .map(|m| {
                    m.iter()
                        .map(|(k, v)| (k.parse().unwrap(), v.as_i64().unwrap() as i32))
                        .collect()
                })
                .unwrap_or_default(),
            z: p["z"].as_i64().unwrap_or(0) as i32,
            ultimate: p["ultimate"].as_bool().unwrap_or(false),
            bank_full: p["bankFull"].as_bool().unwrap_or(false),
            rolls: p["attributes"]["ft-rolls"].as_i64().map(|v| v as i32),
            session: None,
            logout: Vec::new(),
            pulse: None,
            dialogue: None,
        })
        .collect();
    let mut trawler = Trawler::new(ticks, ft::WAIT_TIME);
    if let Some(next) = state["nextStart"].as_i64() {
        trawler.next_start = next as i32;
    }
    let mut world = World {
        state,
        trace: Vec::new(),
        trawler,
        ticks,
        players,
        pulses: Vec::new(),
        booted: false,
        npcs: 0,
        ended: false,
        draws: HashMap::new(),
    };
    let mut out = Vec::new();
    for op in case["ops"].as_array().unwrap() {
        world.trace.clear();
        let mut row = serde_json::Map::new();
        match world.step(op) {
            Ok(v) => {
                row.insert("result".into(), v);
            }
            Err(e) => {
                row.insert("throws".into(), json!(failure(&e)));
            }
        }
        row.insert(
            "trace".into(),
            Value::Array(std::mem::take(&mut world.trace)),
        );
        out.push(Value::Object(row));
    }
    Value::Array(out)
}
