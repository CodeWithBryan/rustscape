//! Native replay of the Pyramid Plunder corpus.
//!
//! The case's declared state answers every query, exactly as the oracle's
//! recording world does, and every recorded call is logged in the same form;
//! each operation's result and log must equal the original's.
//!
//! The player's pulse manager (`run` with the STANDARD type) and
//! `Pulse.update` are modelled here as the oracle's adapter and driver run
//! them; the open dialogue of each player is kept as the oracle's driver
//! keeps it.
use rs09_server::world::drop_tables::random::ThreadLocalRandom;
use rs09_server::world::pyramid_plunder::{
    self as pp, Attacker, Data, Error, Expr, Handler, Kind, Loc, Open, Pulse, Result, Scenery,
};
use serde_json::{Map, Value, json};
use std::collections::HashMap;

/// The oracle's `Oracle.INIT_SEED`.
const INIT_SEED: i64 = 20091;
/// `System.currentTimeMillis()` of the replay (any time before the far
/// future a case declares).
const NOW: i64 = 1_700_000_000_000;

fn bits(v: f64) -> String {
    format!("d:{:016x}", v.to_bits())
}

/// A pending pulse: its id, owner, ticks passed and the pulse.
struct Pending {
    id: usize,
    owner: usize,
    ticks: i32,
    pulse: Pulse<()>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Dialogue {
    Mummy,
    Tarik,
    Leave,
}

pub struct World {
    state: Map<String, Value>,
    trace: Vec<Value>,
    drawn: usize,
    tlr: ThreadLocalRandom,
    data: Data<usize>,
    pulses: Vec<Pending>,
    /// The running flag of every pulse made so far, by id.
    running: Vec<bool>,
    /// Each player's current STANDARD pulse.
    current: HashMap<usize, usize>,
    /// Each player's open dialogue, its stage and a generation.
    dialogues: HashMap<usize, (Dialogue, i32, usize)>,
    generation: usize,
}

impl World {
    fn emit(&mut self, row: Value) {
        self.trace.push(row);
    }
    fn player(&self, p: usize) -> &Map<String, Value> {
        self.state["players"][p].as_object().unwrap()
    }
    fn player_mut(&mut self, p: usize) -> &mut Map<String, Value> {
        self.state.get_mut("players").unwrap()[p]
            .as_object_mut()
            .unwrap()
    }
    fn lookup_in(&self, p: usize, map: &str, key: i32, fallback: i32) -> i32 {
        self.player(p)
            .get(map)
            .and_then(|m| m.get(key.to_string()))
            .map_or(fallback, |v| v.as_i64().unwrap() as i32)
    }
    fn draw(&mut self) -> Result<f64> {
        let value = self.state["draws"]
            .as_array()
            .unwrap()
            .get(self.drawn)
            .ok_or(Error::Index)?
            .as_f64()
            .unwrap();
        self.drawn += 1;
        Ok(value)
    }
    fn attributes(&mut self, p: usize) -> &mut Map<String, Value> {
        self.player_mut(p)
            .get_mut("attributes")
            .unwrap()
            .as_object_mut()
            .unwrap()
    }
    fn close(&mut self, p: usize) {
        self.emit(json!(["close", p]));
        self.dialogues.remove(&p);
    }
    /// Runs the open dialogue's body with its stage, writing the stage back
    /// while the dialogue is still the one open.
    fn with_dialogue(
        &mut self,
        p: usize,
        f: impl FnOnce(&mut World, Dialogue, &mut i32) -> Result<()>,
    ) -> Result<Option<i32>> {
        let Some(&(kind, mut stage, generation)) = self.dialogues.get(&p) else {
            return Ok(None);
        };
        let result = f(self, kind, &mut stage);
        if let Some(entry) = self.dialogues.get_mut(&p)
            && entry.2 == generation
        {
            entry.1 = stage;
        }
        result.map(|_| Some(stage))
    }
}

fn loc(l: Loc) -> Value {
    json!(l)
}

impl pp::Host for World {
    type P = usize;
    type N = ();
    fn data(&mut self) -> &mut Data<usize> {
        &mut self.data
    }
    fn hash(&mut self, p: &usize) -> i32 {
        self.player(*p)["hash"].as_i64().unwrap() as i32
    }
    fn location(&mut self, p: &usize) -> Result<Loc> {
        self.emit(json!(["location", p]));
        let l = self.player(*p)["location"].as_array().unwrap();
        Ok([0, 1, 2].map(|i| l[i].as_i64().unwrap() as i32))
    }
    fn set_location(&mut self, p: &usize, location: Loc) -> Result<()> {
        self.emit(json!(["setLocation", p, loc(location)]));
        self.player_mut(*p).insert("location".into(), loc(location));
        Ok(())
    }
    fn static_level(&mut self, p: &usize, skill: i32) -> Result<i32> {
        self.emit(json!(["staticLevel", p, skill]));
        Ok(self.lookup_in(*p, "static", skill, 1))
    }
    fn dyn_level(&mut self, p: &usize, skill: i32) -> Result<i32> {
        self.emit(json!(["dynLevel", p, skill]));
        Ok(self.lookup_in(*p, "dynamic", skill, 1))
    }
    fn walk_reset(&mut self, p: &usize) -> Result<()> {
        self.emit(json!(["walkReset", p]));
        Ok(())
    }
    fn add_path(&mut self, p: &usize, x: i32, y: i32) -> Result<()> {
        self.emit(json!(["addPath", p, x, y]));
        Ok(())
    }
    fn face_location(&mut self, p: &usize, location: Loc) -> Result<()> {
        self.emit(json!(["faceLocation", p, loc(location)]));
        Ok(())
    }
    fn username(&mut self, p: &usize) -> Result<String> {
        self.emit(json!(["username", p]));
        Ok(self.player(*p)["username"].as_str().unwrap().to_owned())
    }
    fn open_overlay(&mut self, p: &usize, id: i32) -> Result<()> {
        self.emit(json!(["openOverlay", p, id]));
        Ok(())
    }
    fn close_overlay(&mut self, p: &usize) -> Result<()> {
        self.emit(json!(["closeOverlay", p]));
        Ok(())
    }
    fn reset_interface(&mut self, p: &usize, id: i32) -> Result<()> {
        self.emit(json!(["resetInterface", p, id]));
        Ok(())
    }
    fn run_pulse(&mut self, p: &usize, pulse: Pulse<()>) -> Result<()> {
        self.emit(json!(["pulseRun", p, pulse.class(), pulse.delay()]));
        if let Some(current) = self.current.remove(p) {
            // A finished pulse is forgotten; a running one is stopped.
            self.running[current] = false;
        }
        let id = self.running.len();
        self.running.push(true);
        self.current.insert(*p, id);
        self.pulses.push(Pending {
            id,
            owner: *p,
            ticks: 0,
            pulse,
        });
        Ok(())
    }
    fn varbit_id(&mut self, scenery: &Scenery<()>) -> Result<i32> {
        self.emit(json!(["varbitId", scenery.id]));
        Ok(self
            .state
            .get("varbits")
            .and_then(|m| m.get(scenery.id.to_string()))
            .map_or(-1, |v| v.as_i64().unwrap() as i32))
    }
    fn send_dialogue(&mut self, p: &usize, message: &str) -> Result<()> {
        self.emit(json!(["sendDialogue", p, message]));
        Ok(())
    }
    fn send_message(&mut self, p: &usize, message: &str) -> Result<()> {
        self.emit(json!(["sendMessage", p, message]));
        Ok(())
    }
    fn send_news(&mut self, message: &str) -> Result<()> {
        self.emit(json!(["sendNews", message]));
        Ok(())
    }
    fn animation_duration(&mut self, id: i32) -> Result<i32> {
        self.emit(json!(["animationDuration", id]));
        self.state
            .get("durations")
            .and_then(|m| m.get(id.to_string()))
            .map(|v| v.as_i64().unwrap() as i32)
            .ok_or(Error::Null)
    }
    fn animate(&mut self, p: &usize, id: i32) -> Result<()> {
        self.emit(json!(["animate", p, id, false]));
        Ok(())
    }
    fn reward_xp(&mut self, p: &usize, skill: i32, amount: f64) -> Result<()> {
        self.emit(json!(["rewardXP", p, skill, bits(amount)]));
        Ok(())
    }
    fn impact(&mut self, p: &usize, amount: i32) -> Result<()> {
        self.emit(json!(["impact", p, amount]));
        Ok(())
    }
    fn send_chat(&mut self, p: &usize, message: &str) -> Result<()> {
        self.emit(json!(["sendChat", p, message, -1]));
        Ok(())
    }
    fn animate_scenery(&mut self, scenery: &Scenery<()>, id: i32) -> Result<()> {
        self.emit(json!([
            "animateScenery",
            scenery.id,
            loc(scenery.location),
            id
        ]));
        Ok(())
    }
    fn lock(&mut self, p: &usize, ticks: i32) -> Result<()> {
        self.emit(json!(["lock", p, ticks]));
        Ok(())
    }
    fn apply_poison(&mut self, p: &usize, severity: i32) -> Result<()> {
        self.emit(json!(["applyPoison", p, p, severity]));
        Ok(())
    }
    fn add_item_or_drop(&mut self, p: &usize, id: i32) -> Result<()> {
        self.emit(json!(["addItemOrDrop", p, id, 1]));
        Ok(())
    }
    fn set_varbit(&mut self, p: &usize, id: i32, value: i32) -> Result<()> {
        self.emit(json!(["setVarbit", p, id, value, false]));
        Ok(())
    }
    fn set_varp(&mut self, p: &usize, index: i32, value: i32) -> Result<()> {
        self.emit(json!(["setVarp", p, index, value, false]));
        Ok(())
    }
    fn in_inventory(&mut self, p: &usize, id: i32) -> Result<bool> {
        self.emit(json!(["inInventory", p, id, 1]));
        Ok(self.lookup_in(*p, "inventory", id, 0) >= 1)
    }
    fn teleport(&mut self, p: &usize, location: Loc) -> Result<()> {
        self.emit(json!(["teleport", p, loc(location)]));
        Ok(())
    }
    fn attribute(&mut self, p: &usize, key: &str) -> Result<bool> {
        self.emit(json!(["getAttribute", p, key]));
        let stored = self
            .attributes(*p)
            .get(key.trim_start_matches("/save:"))
            .cloned();
        Ok(stored.is_some_and(|v| v == Value::Bool(true)))
    }
    fn set_attribute(&mut self, p: &usize, key: &str) -> Result<()> {
        self.emit(json!(["setAttribute", p, key, true]));
        let key = key.strip_prefix("/save:").unwrap_or(key).to_owned();
        self.attributes(*p).insert(key, Value::Bool(true));
        Ok(())
    }
    fn location_attribute(&mut self, p: &usize, key: &str, default: Loc) -> Result<Loc> {
        self.emit(json!(["getAttribute", p, key]));
        Ok(match self.attributes(*p).get(key) {
            Some(Value::Array(a)) => [0, 1, 2].map(|i| a[i].as_i64().unwrap() as i32),
            _ => default,
        })
    }
    fn set_location_attribute(&mut self, p: &usize, key: &str, value: Loc) -> Result<()> {
        self.emit(json!(["setAttribute", p, key, loc(value)]));
        self.attributes(*p).insert(key.to_owned(), loc(value));
        Ok(())
    }
    fn open_dialogue(&mut self, p: &usize, dialogue: Open) -> Result<()> {
        self.close(*p);
        self.generation += 1;
        let generation = self.generation;
        match dialogue {
            Open::Key(key) => {
                self.emit(json!(["openDialogue", p, key]));
                let (kind, opened) = match key {
                    pp::GUARDIAN_MUMMY => (
                        Dialogue::Mummy,
                        pp::mummy_open as fn(&mut Self, &usize) -> Result<bool>,
                    ),
                    pp::TARIK => (
                        Dialogue::Tarik,
                        pp::tarik_open as fn(&mut Self, &usize) -> Result<bool>,
                    ),
                    _ => return Ok(()),
                };
                self.dialogues.insert(*p, (kind, 0, generation));
                if !opened(self, p)? {
                    self.dialogues.remove(p);
                }
                Ok(())
            }
            Open::LeaveFile => {
                self.emit(json!(["openDialogue", p, pp::LEAVE_FILE_CLASS]));
                self.dialogues.insert(*p, (Dialogue::Leave, 0, generation));
                let p = *p;
                self.with_dialogue(p, |w, _, stage| pp::leave_file(w, &p, stage, 0))
                    .map(|_| ())
            }
        }
    }
    fn spawn_attacker(&mut self, kind: Attacker, p: &usize, location: Loc) -> Result<()> {
        let name = match kind {
            Attacker::Mummy => "mummy",
            Attacker::Swarm => "swarm",
        };
        self.emit(json!([name, p, loc(location)]));
        self.emit(json!([format!("{name}Respawn"), false]));
        self.emit(json!([format!("{name}Init")]));
        self.emit(json!([format!("{name}Attack"), p]));
        Ok(())
    }
    fn next_int(&mut self, bound: i32) -> Result<i32> {
        self.emit(json!(["nextInt", bound]));
        Ok(self.draw()? as i32)
    }
    fn next_double(&mut self) -> Result<f64> {
        self.emit(json!(["nextDouble"]));
        self.draw()
    }
    fn kotlin_random(&mut self, bound: i32) -> Result<i32> {
        self.tlr.next_int(bound).ok_or(Error::Index)
    }
    fn now_millis(&mut self) -> Result<i64> {
        Ok(NOW)
    }
}

impl pp::Talk for World {
    fn npcl(&mut self, p: &usize, expr: Expr, msg: &str) -> Result<()> {
        self.emit(json!(["npcl", p, expr.name(), msg]));
        Ok(())
    }
    fn playerl(&mut self, p: &usize, expr: Expr, msg: &str) -> Result<()> {
        self.emit(json!(["playerl", p, expr.name(), msg]));
        Ok(())
    }
    fn send_options(&mut self, p: &usize, title: &str, options: &[&str]) -> Result<()> {
        self.emit(json!(["sendOptions", p, title, options]));
        Ok(())
    }
    fn end(&mut self, p: &usize) -> Result<()> {
        self.close(*p);
        Ok(())
    }
}

/// One pulser round: `Pulse.update()` of every pending pulse in submission
/// order; a pulse submitted during the round runs from the next one.
fn pulses(w: &mut World) -> Value {
    let pending = std::mem::take(&mut w.pulses);
    let mut done = Vec::new();
    let mut kept = Vec::new();
    for mut entry in pending {
        if !w.running[entry.id] {
            done.push(json!(true));
            continue;
        }
        entry.ticks += 1;
        if entry.ticks < entry.pulse.delay() {
            done.push(json!(false));
            kept.push(entry);
            continue;
        }
        entry.ticks = 0;
        let owner = entry.owner;
        let finished = match entry.pulse.pulse(w, &owner) {
            Ok(true) | Err(_) => {
                w.running[entry.id] = false;
                true
            }
            Ok(false) => !w.running[entry.id],
        };
        done.push(json!(finished));
        if !finished {
            kept.push(entry);
        }
    }
    kept.append(&mut w.pulses);
    w.pulses = kept;
    Value::Array(done)
}

fn data(w: &World) -> Value {
    let d = &w.data;
    json!({
        "players": d.players,
        "rooms": d.locations.iter().into_iter().map(|(p, r)| json!([p, r])).collect::<Vec<_>>(),
        "time": d.time_left.iter().into_iter().map(|(p, t)| json!([p, t])).collect::<Vec<_>>(),
        "doors": d.doors,
        "entrance": d.current_entrance,
        "switchDue": d.next_entrance_switch <= NOW,
    })
}

fn scenery(op: &Value) -> Scenery<()> {
    let n = op["node"].as_array();
    let at = |i: usize| n.map_or(0, |n| n[i].as_i64().unwrap() as i32);
    Scenery {
        id: at(0),
        location: [at(1), at(2), at(3)],
        node: (),
    }
}

fn int(op: &Value, key: &str) -> i32 {
    op[key].as_i64().unwrap() as i32
}

fn step(w: &mut World, op: &Value) -> Result<Value> {
    let who = || op["player"].as_u64().unwrap_or(0) as usize;
    match op["op"].as_str().unwrap() {
        "init" => {
            w.emit(json!(["newNpc", pp::GUARDIAN_MUMMY, pp::MUMMY_SPAWN]));
            w.emit(json!(["neverWalks", pp::GUARDIAN_MUMMY, true]));
            w.emit(json!(["npcInit", pp::GUARDIAN_MUMMY]));
            let mut init = World::empty(Map::new());
            init.tlr = ThreadLocalRandom::new(INIT_SEED);
            Ok(json!(pp::initial_entrance(&mut init)?))
        }
        "registrations" => {
            let mut rows = Vec::new();
            for (ids, kind, option, handler) in pp::registrations() {
                let kind = match kind {
                    Kind::Scenery => "SCENERY",
                    Kind::Npc => "NPC",
                };
                for id in ids {
                    rows.push(json!(["on", id, kind, option, handler.lambda()]));
                }
            }
            Ok(Value::Array(rows))
        }
        "set" => {
            let changes = op["state"].as_object().unwrap().clone();
            let target = if op["player"].is_null() {
                &mut w.state
            } else {
                w.player_mut(who())
            };
            for (key, value) in changes {
                target.insert(key, value);
            }
            Ok(Value::Null)
        }
        "interact" => {
            let kind = match op["type"].as_str().unwrap() {
                "SCENERY" => Kind::Scenery,
                _ => Kind::Npc,
            };
            let id = int(op, "id");
            let option = op["option"].as_str().unwrap().to_lowercase();
            let handler: Option<Handler> = pp::registrations()
                .into_iter()
                .find(|(ids, k, o, _)| *k == kind && ids.contains(&id) && *o == option)
                .map(|(_, _, _, h)| h);
            let Some(handler) = handler else {
                return Ok(json!("none"));
            };
            let node = scenery(op);
            pp::handle(w, handler, &who(), Some(&node)).map(|b| json!(b))
        }
        "tick" => pp::tick(w).map(|_| Value::Null),
        "pulses" => Ok(pulses(w)),
        "logout" => pp::logout(w, &who()).map(|_| Value::Null),
        "join" => pp::join(w, &who()).map(|_| Value::Null),
        "place" => {
            let p = who();
            let hash = pp::Host::hash(w, &p);
            w.data.players.push(p);
            w.data.time_left.put(p, hash, int(op, "time"));
            w.data.locations.put(p, hash, int(op, "room"));
            Ok(Value::Null)
        }
        "open" => {
            pp::Host::open_dialogue(w, &who(), Open::Key(int(op, "key"))).map(|_| Value::Null)
        }
        "dialogue" => {
            let p = who();
            let button = int(op, "button");
            let stage = w.with_dialogue(p, |w, kind, stage| match kind {
                Dialogue::Leave => pp::leave_file(w, &p, stage, button),
                Dialogue::Mummy => pp::mummy_handle(w, &p, stage, button).map(|_| ()),
                Dialogue::Tarik => pp::tarik_handle(w, &p, stage, button).map(|_| ()),
            })?;
            Ok(stage.map_or(json!("closed"), |s| json!(s)))
        }
        "data" => Ok(data(w)),
        other => panic!("unknown operation {other}"),
    }
}

impl World {
    fn empty(state: Map<String, Value>) -> Self {
        World {
            state,
            trace: Vec::new(),
            drawn: 0,
            tlr: ThreadLocalRandom::new(0),
            data: Data::new(0),
            pulses: Vec::new(),
            running: Vec::new(),
            current: HashMap::new(),
            dialogues: HashMap::new(),
            generation: 0,
        }
    }
}

/// Replays one case and returns its results in the corpus's form.
pub fn replay(case: &Value) -> Value {
    let state = case["state"].as_object().unwrap().clone();
    let plunder = state["plunder"].clone();
    let mut w = World::empty(state);
    w.tlr = ThreadLocalRandom::new(w.state["tlrSeed"].as_i64().unwrap());
    let mut data = Data::new(plunder["entrance"].as_i64().unwrap() as i32);
    for (i, door) in plunder["doors"].as_array().unwrap().iter().enumerate() {
        data.doors[i] = door.as_i64().unwrap() as i32;
    }
    data.next_entrance_switch = if plunder["switchDue"] == Value::Bool(true) {
        0
    } else {
        i64::MAX
    };
    w.data = data;
    let mut results = Vec::new();
    for op in case["ops"].as_array().unwrap() {
        w.trace.clear();
        let mut result = Map::new();
        match step(&mut w, op) {
            Ok(value) => result.insert("result".into(), value),
            Err(Error::Index) => result.insert("throws".into(), json!("Index")),
            Err(Error::Null) => result.insert("throws".into(), json!("Null")),
            Err(other) => panic!("binding failure: {other:?}"),
        };
        result.insert("trace".into(), Value::Array(w.trace.clone()));
        results.push(Value::Object(result));
    }
    Value::Array(results)
}
