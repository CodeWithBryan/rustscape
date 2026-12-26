//! Native replay of the Gertrude's Cat content corpus.
//!
//! The case's declared state answers every query, exactly as the oracle's
//! recording world does, and every recorded call is logged in the same form;
//! each operation's result and log must equal the original's. The class
//! scan's registrations, the pulser's rounds and the constructed NPCs are
//! modelled here as the oracle's driver and adapters run them.
use rs09_server::world::gertrudes_cat::{
    self as gc, Class, Error, Kitten, KittensPulse, Loc, Node, Result,
};
use serde_json::{Map, Value, json};
use std::collections::HashMap;

/// A scenery of the replay: its id and location.
type Obj = (i32, Loc);

pub struct World {
    state: Map<String, Value>,
    trace: Vec<Value>,
    npc_ids: Vec<i32>,
    /// The registered handlers by the oracle's keys.
    keys: HashMap<String, Class>,
    pulses: Vec<KittensPulse<usize, Value>>,
    kitten: Option<(Value, Kitten)>,
    created: i32,
    constructed: i32,
    draws: usize,
}

fn loc(v: &Value) -> Option<Loc> {
    let a = v.as_array()?;
    Some([
        a[0].as_i64().unwrap() as i32,
        a[1].as_i64().unwrap() as i32,
        a[2].as_i64().unwrap() as i32,
    ])
}

fn failure(e: Error) -> Value {
    match e {
        Error::Null => json!("Null"),
        Error::Cast => json!("Cast"),
        Error::Binding(m) => panic!("binding failure in a replay: {m}"),
    }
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
    fn held(&self, p: usize, name: &str, id: i32) -> i32 {
        self.player(p)
            .get(name)
            .and_then(|h| h.get(id.to_string()))
            .map_or(0, |v| v.as_i64().unwrap() as i32)
    }
    fn set_held(&mut self, p: usize, name: &str, id: i32, amount: i32) {
        let held = self
            .player_mut(p)
            .entry(name)
            .or_insert_with(|| json!({}))
            .as_object_mut()
            .unwrap();
        if amount == 0 {
            held.remove(&id.to_string());
        } else {
            held.insert(id.to_string(), json!(amount));
        }
    }
    fn stage(&self, p: usize) -> i32 {
        self.player(p)
            .get("questStage")
            .and_then(Value::as_i64)
            .unwrap_or(0) as i32
    }
    fn set_stage_monotonic(&mut self, p: usize, stage: i32) {
        if self.stage(p) < stage {
            self.player_mut(p).insert("questStage".into(), json!(stage));
        }
    }
    fn attrs(&mut self, p: usize) -> &mut Map<String, Value> {
        self.player_mut(p)
            .entry("attrs")
            .or_insert_with(|| json!({}))
            .as_object_mut()
            .unwrap()
    }
    fn now(&self) -> i64 {
        self.state
            .get("now")
            .and_then(Value::as_i64)
            .unwrap_or(1700000000000)
    }
    fn npc_who(n: usize) -> Value {
        json!(["npc", n])
    }
    /// An op's node: {"scenery": [id, x, y, z]}, {"npc": index} or null.
    fn node(&self, v: &Value) -> Option<(Node<Value, Obj>, i32, Option<Loc>)> {
        if v.is_null() {
            return None;
        }
        if let Some(s) = v.get("scenery") {
            let a = s.as_array().unwrap();
            let n = |i: usize| a[i].as_i64().unwrap() as i32;
            let at = [n(1), n(2), n(3)];
            return Some((Node::Scenery((n(0), at)), n(0), Some(at)));
        }
        let n = v["npc"].as_u64().unwrap() as usize;
        let at = loc(&self.state["npcs"][n]["location"]);
        Some((Node::Npc(Self::npc_who(n)), self.npc_ids[n], at))
    }
}

impl gc::Host for World {
    type P = usize;
    type N = Value;
    type O = Obj;

    fn on_use_with_npc(&mut self, used: i32, with: i32) -> Result<()> {
        self.emit(json!(["onUseWith", "NPC", used, with]));
        self.keys
            .insert(format!("2:{used}:{with}"), Class::ItemOnCat);
        Ok(())
    }
    fn npc_handler(&mut self, id: i32, key: &str) -> Result<()> {
        self.emit(json!(["npcHandler", id, key, "LumberYardCratePlugin"]));
        self.keys.insert(format!("npc:{id}:{key}"), Class::Crate);
        Ok(())
    }
    fn scenery_handler(&mut self, id: i32, key: &str) -> Result<()> {
        self.emit(json!(["sceneryHandler", id, key, "LumberYardCratePlugin"]));
        self.keys
            .insert(format!("scenery:{id}:{key}"), Class::Crate);
        Ok(())
    }
    fn abstract_npc(&mut self, class: Class, ids: &[i32]) -> Result<()> {
        self.emit(json!(["abstractNpc", class.simple_name(), ids]));
        Ok(())
    }
    fn use_handler(&mut self, id: i32, kind: i32, allowed: &[i32]) -> Result<()> {
        self.emit(json!([
            "useHandler",
            id,
            kind,
            "SeasonedSardinePlugin",
            allowed
        ]));
        self.keys.insert(format!("use:{id}:{kind}"), Class::Sardine);
        Ok(())
    }
    fn define_interaction(&mut self, kind: i32, ids: &[i32], option: &str) -> Result<()> {
        assert_eq!(kind, gc::SCENERY_TYPE);
        self.emit(json!([
            "defineInteraction",
            "SCENERY",
            ids,
            [option],
            1,
            false
        ]));
        for id in ids {
            self.keys
                .insert(format!("interaction:1:{id}:{option}"), Class::Doogle);
        }
        Ok(())
    }

    fn location(&mut self, p: &usize) -> Result<Loc> {
        self.emit(json!(["location", p]));
        loc(&self.player(*p)["location"]).ok_or(Error::Null)
    }
    fn quest_stage(&mut self, p: &usize) -> Result<i32> {
        self.emit(json!(["questStage", p, "GERTRUDES_CAT"]));
        Ok(self.stage(*p))
    }
    fn set_quest_stage(&mut self, p: &usize, stage: i32) -> Result<()> {
        self.emit(json!(["setQuestStage", p, "GERTRUDES_CAT", stage]));
        self.set_stage_monotonic(*p, stage);
        Ok(())
    }
    fn api_quest_stage(&mut self, p: &usize) -> Result<i32> {
        self.emit(json!(["apiQuestStage", p, "GERTRUDES_CAT"]));
        Ok(self.stage(*p))
    }
    fn api_set_quest_stage(&mut self, p: &usize, stage: i32) -> Result<()> {
        self.emit(json!(["apiSetQuestStage", p, "GERTRUDES_CAT", stage]));
        self.set_stage_monotonic(*p, stage);
        Ok(())
    }
    fn remove(&mut self, p: &usize, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["remove", p, "inventory", id, amount]));
        let have = self.held(*p, "inventory", id);
        if have < amount {
            return Ok(false);
        }
        self.set_held(*p, "inventory", id, have - amount);
        Ok(true)
    }
    fn add(&mut self, p: &usize, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["add", p, "inventory", id, amount]));
        if self.player(*p).get("full") == Some(&json!(true)) {
            return Ok(false);
        }
        let have = self.held(*p, "inventory", id);
        self.set_held(*p, "inventory", id, have + amount);
        Ok(true)
    }
    fn contains_item(&mut self, p: &usize, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["containsItem", p, "inventory", id, amount]));
        Ok(self.held(*p, "inventory", id) >= amount)
    }
    fn bank_contains_item(&mut self, p: &usize, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["containsItem", p, "bank", id, amount]));
        Ok(self.held(*p, "bank", id) >= amount)
    }
    fn free_slots(&mut self, p: &usize) -> Result<i32> {
        self.emit(json!(["freeSlots", p, "inventory"]));
        Ok(self
            .player(*p)
            .get("free")
            .and_then(Value::as_i64)
            .unwrap_or(28) as i32)
    }
    fn dispatch_message(&mut self, p: &usize, text: &str) -> Result<()> {
        self.emit(json!(["dispatchMessage", p, text]));
        Ok(())
    }
    fn api_send_message(&mut self, p: &usize, text: &str) -> Result<()> {
        self.emit(json!(["apiSendMessage", p, text]));
        Ok(())
    }
    fn send_dialogue(&mut self, p: &usize, text: &str) -> Result<()> {
        self.emit(json!(["sendDialogue", p, [text]]));
        Ok(())
    }
    fn attribute_bool(&mut self, p: &usize, key: &str) -> Result<bool> {
        self.emit(json!(["getAttribute", p, key]));
        match self.attrs(*p).get(key) {
            None => Ok(false),
            Some(Value::Bool(b)) => Ok(*b),
            Some(_) => Err(Error::Cast),
        }
    }
    fn attribute_long(&mut self, p: &usize, key: &str) -> Result<i64> {
        self.emit(json!(["getAttribute", p, key]));
        match self.attrs(*p).get(key) {
            None => Ok(0),
            Some(Value::Number(n)) => Ok(n.as_i64().unwrap()),
            Some(_) => Err(Error::Cast),
        }
    }
    fn set_attribute_bool(&mut self, p: &usize, key: &str, value: bool) -> Result<()> {
        self.emit(json!(["setAttribute", p, key, value]));
        self.attrs(*p).insert(key.into(), json!(value));
        Ok(())
    }
    fn set_attribute_long(&mut self, p: &usize, key: &str, value: i64) -> Result<()> {
        let offset = value - self.now();
        let stamp = format!("now{}{offset}", if offset >= 0 { "+" } else { "" });
        self.emit(json!(["setAttribute", p, key, stamp]));
        self.attrs(*p).insert(key.into(), json!(value));
        Ok(())
    }
    fn api_animate(&mut self, p: &usize, id: i32) -> Result<()> {
        self.emit(json!(["apiAnimate", p, id, false]));
        Ok(())
    }
    fn force_movement(&mut self, p: &usize, start: Loc, destination: Loc, id: i32) -> Result<()> {
        self.emit(json!(["forceMovement", p, start, destination, id]));
        Ok(())
    }

    fn random_next_int(&mut self, bound: i32) -> Result<i32> {
        self.emit(json!(["nextInt", bound]));
        let draws = self.state.get("draws").and_then(Value::as_array);
        let draw = draws
            .and_then(|d| d.get(self.draws))
            .map_or(0, |v| v.as_i64().unwrap() as i32);
        if draws.is_some_and(|d| self.draws < d.len()) {
            self.draws += 1;
        }
        Ok(draw.rem_euclid(bound))
    }
    fn millis(&mut self) -> Result<i64> {
        self.emit(json!(["millis"]));
        Ok(self.now())
    }
    fn ticks(&mut self) -> Result<i32> {
        self.emit(json!(["ticks"]));
        Ok(self.state.get("ticks").and_then(Value::as_i64).unwrap_or(0) as i32)
    }
    fn submit(&mut self, pulse: KittensPulse<usize, Value>) -> Result<()> {
        self.emit(json!(["submit", 1]));
        self.pulses.push(pulse);
        Ok(())
    }

    fn npc_create(&mut self, id: i32, at: Loc) -> Result<Value> {
        let who = json!(["created", self.created]);
        self.created += 1;
        self.emit(json!(["npcCreate", id, at, who]));
        Ok(who)
    }
    fn npc_init(&mut self, n: &Value) -> Result<()> {
        self.emit(json!(["init", n]));
        Ok(())
    }
    fn npc_clear(&mut self, n: &Value) -> Result<()> {
        self.emit(json!(["clear", n]));
        Ok(())
    }
    fn npc_face(&mut self, n: &Value, other: &Value) -> Result<()> {
        self.emit(json!(["face", n, other]));
        Ok(())
    }
    fn npc_chat(&mut self, n: &Value, text: &str) -> Result<()> {
        self.emit(json!(["sendChat", n, text]));
        Ok(())
    }
    fn npc_walk(&mut self, n: &Value, destination: Loc) -> Result<()> {
        self.emit(json!(["pathFind", n, destination]));
        self.emit(json!(["pathWalk", n]));
        Ok(())
    }
    fn npc_set_walks(&mut self, n: &Value, walks: bool) -> Result<()> {
        self.emit(json!(["setWalks", n, walks]));
        Ok(())
    }
}

fn player_of(op: &Value) -> usize {
    op.get("player").and_then(Value::as_u64).unwrap_or(0) as usize
}

/// The class scan's registration of one class, as the oracle's `define`:
/// an AbstractNPC class's prototype is one constructed NPC.
fn define(w: &mut World, class: Class) -> Result<()> {
    if matches!(class, Class::Fluff | Class::Kitten) {
        w.constructed += 1;
    }
    gc::define(w, class)
}

fn step(w: &mut World, op: &Value) -> Result<Value> {
    let p = player_of(op);
    match op["op"].as_str().unwrap() {
        "setup" => {
            for class in Class::ALL {
                define(w, class)?;
            }
            w.trace.clear();
            Ok(Value::Null)
        }
        "define" => {
            let class = Class::of_simple_name(op["class"].as_str().unwrap()).unwrap();
            define(w, class).map(|_| Value::Null)
        }
        "set" => {
            let changes = op["state"].as_object().unwrap().clone();
            match op.get("player").and_then(Value::as_u64) {
                Some(i) => w.player_mut(i as usize).extend(changes),
                None => w.state.extend(changes),
            }
            Ok(Value::Null)
        }
        "option" => {
            let key = format!(
                "{}:{}:option:{}",
                op["kind"].as_str().unwrap(),
                op["id"],
                op["option"].as_str().unwrap()
            );
            if !w.keys.contains_key(&key) {
                return Ok(json!("none"));
            }
            let option = op["option"].as_str().unwrap();
            match w.node(&op["node"]) {
                Some((node, _, at)) => gc::crate_option(w, &p, &node, at, option).map(Value::Bool),
                // A null node: `node instanceof NPC` is false; its location
                // is read only by squeeze-under.
                None => {
                    let node = Node::Scenery((0, [0, 0, 0]));
                    if option == "squeeze-under" {
                        return Err(Error::Null);
                    }
                    gc::crate_option(w, &p, &node, None, option).map(Value::Bool)
                }
            }
        }
        "use" => {
            if !w.keys.contains_key(&format!("use:{}:0", op["with"])) {
                return Ok(json!("none"));
            }
            let n = |k: &str, d: i64| op.get(k).and_then(Value::as_i64).unwrap_or(d) as i32;
            gc::sardine(
                w,
                &p,
                (n("used", 0), n("usedAmount", 1)),
                (n("with", 0), n("withAmount", 1)),
            )
            .map(Value::Bool)
        }
        "useWith" => {
            let (node, id, _) = w.node(&op["node"]).unwrap();
            let used = op["used"].as_i64().unwrap() as i32;
            if !w.keys.contains_key(&format!("2:{used}:{id}")) {
                return Ok(json!("none"));
            }
            let Node::Npc(with) = node else {
                return Err(Error::Cast);
            };
            gc::item_on_cat(w, &p, used, &with).map(Value::Bool)
        }
        "interact" => {
            let (_, id, _) = w.node(&op["node"]).unwrap();
            let option = op["option"].as_str().unwrap();
            if !w.keys.contains_key(&format!("interaction:1:{id}:{option}")) {
                return Ok(json!("none"));
            }
            gc::doogle(w, &p).map(Value::Bool)
        }
        "pulses" => {
            let rounds = op.get("rounds").and_then(Value::as_u64).unwrap_or(1);
            let mut out = Vec::new();
            for _ in 0..rounds {
                let mut done = Vec::new();
                let pending = std::mem::take(&mut w.pulses);
                let mut kept = Vec::new();
                for mut pulse in pending {
                    // Pulse.update: an exception stops it (printed, not recorded).
                    let gone = pulse.pulse(w).unwrap_or(true);
                    done.push(json!(gone));
                    if !gone {
                        kept.push(pulse);
                    }
                }
                // Pulses submitted during the round run from the next one.
                kept.append(&mut w.pulses);
                w.pulses = kept;
                out.push(Value::Array(done));
            }
            Ok(Value::Array(out))
        }
        "fluff" => {
            w.constructed += 2;
            gc::fluff_hidden(w, &p).map(Value::Bool)
        }
        "kitten" => match op["member"].as_str().unwrap() {
            "construct" => {
                w.constructed += 2;
                let who = json!(["constructed", w.constructed - 1]);
                w.kitten = Some((who, Kitten::default()));
                Ok(Value::Null)
            }
            member => {
                let (who, mut kitten) = w.kitten.clone().ok_or(Error::Null)?;
                let result = match member {
                    "init" => {
                        let r = kitten.init(w, &who);
                        w.emit(json!(["init", who.clone()]));
                        r.map(|_| Value::Null)
                    }
                    "tick" => {
                        let r = kitten.tick(w, &who);
                        if r.is_ok() {
                            w.emit(json!(["npcTick", who.clone()]));
                        }
                        r.map(|_| Value::Null)
                    }
                    "hidden" => kitten.hidden(w, &p).map(Value::Bool),
                    "ids" => Ok(json!([gc::LUMBER_KITTEN])),
                    other => panic!("kitten member {other}"),
                };
                w.kitten = Some((who, kitten));
                result
            }
        },
        other => panic!("op {other}"),
    }
}

pub fn replay(case: &Value) -> Value {
    let state = case["state"].as_object().unwrap().clone();
    let npc_ids = state
        .get("npcs")
        .and_then(Value::as_array)
        .map(|a| a.iter().map(|n| n["id"].as_i64().unwrap() as i32).collect())
        .unwrap_or_default();
    let mut w = World {
        state,
        trace: Vec::new(),
        npc_ids,
        keys: HashMap::new(),
        pulses: Vec::new(),
        kitten: None,
        created: 0,
        constructed: 0,
        draws: 0,
    };
    let mut out = Vec::new();
    for op in case["ops"].as_array().unwrap() {
        w.trace.clear();
        let mut result = Map::new();
        match step(&mut w, op) {
            Ok(v) => {
                result.insert("result".into(), v);
            }
            Err(e) => {
                result.insert("throws".into(), failure(e));
            }
        }
        result.insert("trace".into(), Value::Array(std::mem::take(&mut w.trace)));
        out.push(Value::Object(result));
    }
    Value::Array(out)
}
