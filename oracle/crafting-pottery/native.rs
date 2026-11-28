//! Native replay of the crafting pottery corpus.
//!
//! The case's declared state answers every query, exactly as the oracle's
//! recording world does, and every recorded call is logged in the same form;
//! each operation's result and log must equal the original's.
use rs09_server::world::crafting_pottery::{
    self as pottery, CRAFTING, Dialogue, Error, FIRE_USE_CLASS, OVEN_CLASS, OVENS, PLUGIN_CLASS,
    POTTERY, Pulse, Result, SOFT_CLAY, SPUN_BOWL, SPUN_BOWL_SAVED, UNFIRED, WHEELS,
};
use serde_json::{Map, Value, json};

fn bits(v: f64) -> String {
    format!("d:{:016x}", v.to_bits())
}

/// The corpus's declared names (oracle/crafting-pottery/cases.py); the
/// first case of the corpus compares them with the oracle's.
const NAMES: [(i32, &str); 11] = [
    (1787, "Unfired pot"),
    (1789, "Unfired pie dish"),
    (1791, "Unfired bowl"),
    (5352, "Unfired plant pot"),
    (4438, "Unfired pot lid"),
    (1931, "Empty pot"),
    (2313, "Pie dish"),
    (1923, "Bowl"),
    (5350, "Plant pot"),
    (4440, "Pot lid"),
    (1761, "Soft clay"),
];

pub struct World {
    state: Map<String, Value>,
    trace: Vec<Value>,
    /// The attribute store's spun-bowl flag.
    spun: bool,
    /// The handler the last open kept, with the event's used item.
    handler: Option<(Dialogue, Option<i32>)>,
    /// The used item of the handle that is opening a dialogue.
    used: Option<i32>,
    pulse: Option<Pulse>,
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
}

impl pottery::Host for World {
    fn open_dialogue(&mut self, dialogue: Dialogue, items: [i32; 5]) -> Result<()> {
        let class = match dialogue {
            Dialogue::Spin => format!("{PLUGIN_CLASS}$1"),
            Dialogue::Fire => format!("{OVEN_CLASS}$1"),
        };
        self.emit(json!(["open", class, true, "FIVE_OPTION", items]));
        self.handler = Some((dialogue, self.used));
        Ok(())
    }
    fn contains(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["contains", id, amount]));
        Ok(self.held(id) >= i64::from(amount))
    }
    fn amount(&mut self, id: i32) -> Result<i32> {
        self.emit(json!(["getAmount", id]));
        Ok(self.held(id) as i32)
    }
    fn remove(&mut self, id: i32) -> Result<bool> {
        let held = self.held(id);
        let removed = held >= 1;
        if removed {
            self.set_held(id, held - 1);
        }
        self.emit(json!(["remove", id, 1, removed]));
        Ok(removed)
    }
    fn add(&mut self, id: i32) -> Result<()> {
        let held = self.held(id);
        self.set_held(id, held + 1);
        self.emit(json!(["add", id, 1]));
        Ok(())
    }
    fn level(&mut self) -> Result<i32> {
        self.emit(json!(["level", CRAFTING]));
        Ok(self.state["level"].as_i64().unwrap() as i32)
    }
    fn item_name(&mut self, id: i32) -> Result<Option<String>> {
        // Item.getName(): not recorded. The case's own name or null for the
        // id, else the declared table.
        if let Some(renamed) = self.state["renamed"].get(id.to_string()) {
            return Ok(renamed.as_str().map(str::to_string));
        }
        Ok(NAMES
            .iter()
            .find(|(other, _)| *other == id)
            .map(|(_, name)| name.to_string()))
    }
    fn send_message(&mut self, message: &str) -> Result<()> {
        self.emit(json!(["message", message]));
        Ok(())
    }
    fn add_experience(&mut self, xp: f64) -> Result<()> {
        self.emit(json!(["xp", CRAFTING, bits(xp), true]));
        Ok(())
    }
    fn within_distance(&mut self, location: [i32; 3]) -> Result<bool> {
        self.emit(json!([
            "withinDistance",
            location[0],
            location[1],
            location[2]
        ]));
        Ok(self.state["near"] == json!(true))
    }
    fn set_spun_bowl(&mut self) -> Result<()> {
        self.emit(json!(["setAttribute", SPUN_BOWL_SAVED, true]));
        self.spun = true;
        Ok(())
    }
    fn spun_bowl(&mut self) -> Result<bool> {
        self.emit(json!(["getAttribute", SPUN_BOWL, !self.spun]));
        Ok(self.spun)
    }
    fn finish_task(&mut self, diary: i32, level: i32, index: i32) -> Result<()> {
        let name = ["KARAMJA", "VARROCK", "LUMBRIDGE"][diary as usize];
        self.emit(json!(["diary", true, diary, name, level, index]));
        Ok(())
    }
    fn run_pulse(&mut self, mut pulse: Pulse) -> Result<()> {
        // The pulse as constructed, then its start(), as the manager calls
        // it; the pulse is kept whether or not it is running.
        let row = match &pulse {
            Pulse::Spin(p) => json!([
                "run",
                "spin",
                p.pottery.name,
                p.amount,
                p.ticks,
                p.node,
                1,
                p.running
            ]),
            Pulse::Fire(p) => json!([
                "run",
                "fire",
                p.pottery.name,
                p.amount,
                p.ticks,
                p.pottery.unfinished,
                1,
                p.running
            ]),
        };
        self.emit(row);
        pulse.start(self)?;
        self.emit(json!(["started", pulse.running()]));
        self.pulse = Some(pulse);
        Ok(())
    }
    fn animate(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["playerAnimate", id, 0, "MID"]));
        Ok(())
    }
    fn reset_animation(&mut self) -> Result<()> {
        self.emit(json!(["playerAnimate", -1, 0, "HIGH"]));
        Ok(())
    }
}

fn registrations() -> Value {
    let mut rows = vec![
        json!(["allowed", PLUGIN_CLASS, [SOFT_CLAY]]),
        json!(["allowed", FIRE_USE_CLASS, UNFIRED]),
    ];
    rows.extend(
        OVENS
            .iter()
            .map(|id| json!(["option", id, "option:fire", OVEN_CLASS])),
    );
    rows.extend(
        OVENS
            .iter()
            .map(|id| json!(["addHandler", FIRE_USE_CLASS, id, 2])),
    );
    rows.extend(
        WHEELS
            .iter()
            .map(|id| json!(["addHandler", PLUGIN_CLASS, id, 2])),
    );
    // FireOvenPlugin does not override getDestination.
    rows.push(json!(["destination", true]));
    Value::Array(rows)
}

fn tables() -> Value {
    POTTERY
        .iter()
        .map(|p| {
            json!([
                p.name,
                p.unfinished,
                1,
                p.product,
                1,
                p.level,
                bits(p.experience),
                bits(p.fire_experience),
                pottery::for_id(p.unfinished).unwrap().name,
                pottery::for_id(p.product).is_none()
            ])
        })
        .collect()
}

fn number(op: &Value, key: &str) -> i32 {
    op[key].as_i64().unwrap() as i32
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
        "wheel" => {
            world.used = op["used"].as_i64().map(|v| v as i32);
            pottery::wheel_handle(world).map(|b| json!(b))
        }
        "fire" | "use" => {
            world.used = None;
            pottery::oven_handle(world).map(|b| json!(b))
        }
        "create" => {
            let Some((dialogue, used)) = world.handler else {
                return Ok(json!("no handler"));
            };
            pottery::create(
                world,
                dialogue,
                used,
                number(op, "amount"),
                number(op, "index"),
            )?;
            Ok(Value::Null)
        }
        "getAll" => {
            let Some((dialogue, _)) = world.handler else {
                return Ok(json!("no handler"));
            };
            pottery::get_all(world, dialogue, number(op, "index")).map(|n| json!(n))
        }
        "pulse" => {
            let Some(mut pulse) = world.pulse.take() else {
                return Ok(json!("no pulse"));
            };
            let result = pulse
                .pulse(world)
                .map(|done| json!([done, 1, pulse.running()]));
            world.pulse = Some(pulse);
            result
        }
        "stop" => {
            let Some(mut pulse) = world.pulse.take() else {
                return Ok(json!("no pulse"));
            };
            let result = pulse.stop(world).map(|()| json!(pulse.running()));
            world.pulse = Some(pulse);
            result
        }
        other => panic!("unknown operation {other}"),
    }
}

/// Replays one case and returns its results in the corpus's form.
pub fn replay(case: &Value) -> Value {
    let state = case["state"].as_object().unwrap().clone();
    let spun = state["spun"] == json!(true);
    let mut world = World {
        state,
        trace: Vec::new(),
        spun,
        handler: None,
        used: None,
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
