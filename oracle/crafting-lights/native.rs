//! Native replay of the crafting lights corpus (light sources and snelms).
//!
//! The case's declared state answers every query, exactly as the oracle's
//! recording world does, and every recorded call is logged in the same form;
//! each operation's result and log must equal the original's.
use rs09_server::world::crafting_lights::{
    self as lights, CHISEL, CRAFTING, EXTINGUISH, EXTINGUISHER_CLASS, Error, Host, Item,
    LANTERN_ALLOWED, LANTERN_CLASS, LANTERN_KEYS, LIGHTER_ALLOWED, LIGHTER_CLASS, LIGHTER_KEYS,
    LIGHTS, Result, SNELM_CLASS, SNELM_PULSE_CLASS, SNELMS, SnelmPulse,
};
use serde_json::{Map, Value, json};

fn bits(v: f64) -> String {
    format!("d:{:016x}", v.to_bits())
}

/// The corpus's declared names (oracle/crafting-lights/cases.py); the
/// first case of the corpus compares them with the oracle's.
const NAMES: [(i32, &str); 5] = [
    (33, "Lit candle"),
    (594, "Lit torch"),
    (4531, "Candle lantern"),
    (4524, "Oil lamp"),
    (5013, "Mining helmet"),
];

pub struct World {
    state: Map<String, Value>,
    trace: Vec<Value>,
    pulse: Option<SnelmPulse>,
}
impl World {
    fn emit(&mut self, row: Value) {
        self.trace.push(row);
    }
    fn held(&self, id: i32) -> i64 {
        self.state["held"]
            .get(id.to_string())
            .and_then(Value::as_i64)
            .unwrap_or(0)
    }
    fn set_held(&mut self, id: i32, amount: i64) {
        let held = self.state["held"].as_object_mut().unwrap();
        held.insert(id.to_string(), json!(amount));
    }
    fn declared(&self, id: i32) -> Option<String> {
        if let Some(renamed) = self.state["renamed"].get(id.to_string()) {
            return renamed.as_str().map(str::to_string);
        }
        NAMES
            .iter()
            .find(|(other, _)| *other == id)
            .map(|(_, name)| name.to_string())
    }
    fn level_of(&self, key: &str, skill: i32) -> i32 {
        self.state[key][skill.to_string()].as_i64().unwrap() as i32
    }
}

impl Host for World {
    fn remove(&mut self, item: Item) -> Result<bool> {
        let held = self.held(item.id);
        let removed = held >= i64::from(item.amount);
        if removed {
            self.set_held(item.id, held - i64::from(item.amount));
        }
        self.emit(json!(["remove", item.id, item.amount, item.slot, removed]));
        Ok(removed)
    }
    fn add(&mut self, id: i32) -> Result<()> {
        let held = self.held(id);
        self.set_held(id, held + 1);
        self.emit(json!(["add", id, 1]));
        Ok(())
    }
    fn replace(&mut self, id: i32, slot: i32) -> Result<()> {
        self.emit(json!(["replace", id, 1, slot]));
        if !(0..28).contains(&slot) {
            return Err(Error::Index);
        }
        Ok(())
    }
    fn level(&mut self, skill: i32) -> Result<i32> {
        self.emit(json!(["level", skill]));
        Ok(self.level_of("level", skill))
    }
    fn static_level(&mut self, skill: i32) -> Result<i32> {
        self.emit(json!(["staticLevel", skill]));
        Ok(self.level_of("static", skill))
    }
    fn send_message(&mut self, message: &str) -> Result<()> {
        self.emit(json!(["message", message]));
        Ok(())
    }
    fn api_send_message(&mut self, message: &str) -> Result<()> {
        self.emit(json!(["apiMessage", message]));
        Ok(())
    }
    fn location(&mut self) -> Result<[i32; 3]> {
        // The coordinates are read as fields: not recorded.
        let at: Vec<i32> = self.state["at"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_i64().unwrap() as i32)
            .collect();
        Ok([at[0], at[1], at[2]])
    }
    fn in_region(&mut self, region: i32) -> Result<bool> {
        self.emit(json!(["inRegion", region]));
        Ok(self.state["region"].as_i64() == Some(i64::from(region)))
    }
    fn within_distance(&mut self, [x, y, z]: [i32; 3], dist: i32) -> Result<bool> {
        self.emit(json!(["withinDistance", x, y, z, dist]));
        Ok(self.state["near"] == json!(true))
    }
    fn teleport(&mut self, [x, y, z]: [i32; 3]) -> Result<()> {
        self.emit(json!(["teleport", x, y, z]));
        Ok(())
    }
    fn close_dialogue(&mut self) -> Result<()> {
        self.emit(json!(["closeDialogue"]));
        Ok(())
    }
    fn dispatch_lit(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["dispatch", id]));
        Ok(())
    }
    fn active_light_name(&mut self) -> Result<Option<Option<String>>> {
        self.emit(json!(["activeLightSource"]));
        Ok(self.state["active"]
            .as_i64()
            .map(|id| self.declared(id as i32)))
    }
    fn log_warn(&mut self, message: &str) -> Result<()> {
        self.emit(json!(["log", EXTINGUISHER_CLASS, "WARN", message]));
        Ok(())
    }
    fn lock(&mut self, ticks: i32) -> Result<()> {
        self.emit(json!(["lock", ticks]));
        Ok(())
    }
    fn add_experience(&mut self, xp: f64) -> Result<()> {
        self.emit(json!(["xp", CRAFTING, bits(xp), true]));
        Ok(())
    }
    fn run_pulse(&mut self, mut pulse: SnelmPulse) -> Result<()> {
        // The pulse as constructed, then its start(), as the manager calls
        // it; the pulse is kept whether or not it is running.
        self.emit(json!([
            "run",
            SNELM_PULSE_CLASS,
            pulse.data[0],
            pulse.data[1],
            pulse.node.map(|n| n.slot),
            1,
            pulse.running
        ]));
        pulse.start(self)?;
        self.emit(json!(["started", pulse.running]));
        self.pulse = Some(pulse);
        Ok(())
    }
    fn reset_animation(&mut self) -> Result<()> {
        self.emit(json!(["playerAnimate", -1, 0, "HIGH"]));
        Ok(())
    }
}

fn registrations() -> Value {
    let mut rows = vec![
        json!(["allowed", LANTERN_CLASS, LANTERN_ALLOWED]),
        json!(["allowed", LIGHTER_CLASS, LIGHTER_ALLOWED]),
        json!(["allowed", SNELM_CLASS, [CHISEL]]),
    ];
    rows.extend(
        LANTERN_KEYS
            .iter()
            .map(|k| json!(["addHandler", LANTERN_CLASS, k, 0])),
    );
    rows.extend(
        LIGHTER_KEYS
            .iter()
            .map(|k| json!(["addHandler", LIGHTER_CLASS, k, 0])),
    );
    // Each shell once for each of its two entries.
    for data in SNELMS {
        for _ in data {
            rows.push(json!(["addHandler", SNELM_CLASS, data[0], 0]));
        }
    }
    rows.push(json!(["option", EXTINGUISH, EXTINGUISHER_CLASS]));
    Value::Array(rows)
}

fn tables() -> Value {
    let mut rows: Vec<Value> = LIGHTS
        .iter()
        .map(|l| json!([l.name, l.empty, l.full, l.lit, l.level, l.open_flame]))
        .collect();
    for id in 0..10000 {
        if let Some(l) = lights::light_for(id) {
            rows.push(json!([id, l.name]));
        }
    }
    Value::Array(rows)
}

fn item(op: &Value, key: &str) -> Option<Item> {
    let row = op[key].as_array()?;
    let n = |i: usize| row[i].as_i64().unwrap() as i32;
    Some(Item {
        id: n(0),
        amount: n(1),
        slot: n(2),
    })
}

fn step(world: &mut World, op: &Value) -> Result<Value> {
    match op["op"].as_str().unwrap() {
        "registrations" => Ok(registrations()),
        "tables" => Ok(tables()),
        "names" => Ok(NAMES.iter().map(|(id, name)| json!([id, name])).collect()),
        "set" => {
            for (key, value) in op["state"].as_object().unwrap() {
                world.state.insert(key.clone(), value.clone());
            }
            Ok(Value::Null)
        }
        "handle" => {
            let plugin = op["plugin"].as_str().unwrap();
            let none = op["none"] == json!(true);
            let (used, with) = (item(op, "used"), item(op, "with"));
            let event = if none {
                None
            } else {
                // Every event of the corpus that is not null has two items.
                used.zip(with)
            };
            match plugin {
                "lantern" => lights::lantern_handle(world, event),
                "lighter" => lights::lighter_handle(world, event),
                _ => lights::snelm_handle(world, used),
            }
            .map(|b| json!(b))
        }
        "extinguish" => lights::extinguish_handle(world, item(op, "node")).map(|b| json!(b)),
        "pulse" => {
            let Some(mut pulse) = world.pulse.take() else {
                return Ok(json!("no pulse"));
            };
            let result = pulse
                .pulse(world)
                .map(|done| json!([done, 1, pulse.running]));
            world.pulse = Some(pulse);
            result
        }
        "stop" => {
            let Some(mut pulse) = world.pulse.take() else {
                return Ok(json!("no pulse"));
            };
            let result = pulse.stop(world).map(|()| json!(pulse.running));
            world.pulse = Some(pulse);
            result
        }
        other => panic!("unknown operation {other}"),
    }
}

/// Replays one case and returns its results in the corpus's form.
pub fn replay(case: &Value) -> Value {
    let state = case["state"].as_object().unwrap().clone();
    let mut world = World {
        state,
        trace: Vec::new(),
        pulse: None,
    };
    let mut results = Vec::new();
    for op in case["ops"].as_array().unwrap() {
        world.trace.clear();
        let mut result = Map::new();
        match step(&mut world, op) {
            Ok(value) => result.insert("result".into(), value),
            Err(Error::Null) => result.insert("throws".into(), json!("Null")),
            Err(Error::Cast) => result.insert("throws".into(), json!("Cast")),
            Err(Error::Index) => result.insert("throws".into(), json!("Index")),
            Err(other) => panic!("binding failure: {other:?}"),
        };
        result.insert("trace".into(), Value::Array(world.trace.clone()));
        results.push(Value::Object(result));
    }
    Value::Array(results)
}
