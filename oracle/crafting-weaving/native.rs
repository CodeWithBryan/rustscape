//! Native replay of the crafting weaving corpus.
//!
//! The case's declared state answers every query, exactly as the oracle's
//! recording world does, and every recorded call is logged in the same form;
//! each operation's result and log must equal the original's.
use rs09_server::world::crafting_weaving::{
    self as weaving, CRAFTING, Error, FALADOR, OPTION, PLUGIN_CLASS, Result, Target, WEAVING,
    WeavePulse,
};
use serde_json::{Map, Value, json};

fn bits(v: f64) -> String {
    format!("d:{:016x}", v.to_bits())
}

/// The corpus's declared names (oracle/crafting-weaving/cases.py); the
/// first case of the corpus compares them with the oracle's.
const NAMES: [(i32, &str); 6] = [
    (5418, "Empty sack"),
    (5376, "Basket"),
    (3224, "Strip of cloth"),
    (5931, "Jute fibre"),
    (5933, "Willow branch"),
    (1759, "Ball of wool"),
];

pub struct World {
    state: Map<String, Value>,
    trace: Vec<Value>,
    /// The node of the handler the last open kept.
    handler: Option<Target>,
    /// The node of the handle that is opening a dialogue.
    node: Target,
    pulse: Option<WeavePulse>,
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

impl weaving::Host for World {
    fn open_dialogue(&mut self, items: [i32; 3]) -> Result<()> {
        let class = format!("{PLUGIN_CLASS}$1");
        self.emit(json!(["open", class, true, "THREE_OPTION", items]));
        self.handler = Some(self.node);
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
    fn remove(&mut self, id: i32, amount: i32) -> Result<bool> {
        let held = self.held(id);
        let removed = held >= i64::from(amount);
        if removed {
            self.set_held(id, held - i64::from(amount));
        }
        self.emit(json!(["remove", id, amount, removed]));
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
    fn falador_task_complete(&mut self) -> Result<bool> {
        self.emit(json!(["isComplete", FALADOR, "FALADOR", 1, 0]));
        Ok(self.state["taskDone"] == json!(true))
    }
    fn update_falador_task(&mut self) -> Result<()> {
        self.emit(json!(["updateTask", true, FALADOR, "FALADOR", 1, 0, true]));
        Ok(())
    }
    fn run_pulse(&mut self, mut pulse: WeavePulse) -> Result<()> {
        // The pulse as constructed, then its start(), as the manager calls
        // it; the pulse is kept whether or not it is running.
        self.emit(json!([
            "run",
            pulse.weaving.name,
            pulse.amount,
            pulse.ticks,
            pulse.node,
            1,
            pulse.running
        ]));
        pulse.start(self)?;
        self.emit(json!(["started", pulse.running]));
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

fn tables() -> Value {
    WEAVING
        .iter()
        .map(|w| {
            json!([
                w.name,
                w.product,
                1,
                w.required,
                w.amount,
                w.level,
                bits(w.experience)
            ])
        })
        .collect()
}

fn number(op: &Value, key: &str) -> i32 {
    op[key].as_i64().unwrap() as i32
}

fn step(world: &mut World, op: &Value) -> Result<Value> {
    match op["op"].as_str().unwrap() {
        // WeaveOptionPlugin does not override getDestination.
        "registrations" => Ok(json!([
            ["option", OPTION, PLUGIN_CLASS],
            ["destination", true]
        ])),
        "tables" => Ok(tables()),
        "names" => Ok(NAMES.iter().map(|(id, name)| json!([id, name])).collect()),
        "set" => {
            for (key, value) in op["state"].as_object().unwrap() {
                world.state.insert(key.clone(), value.clone());
            }
            Ok(Value::Null)
        }
        "handle" => {
            world.node = match &op["node"] {
                Value::Null => Target::Null,
                Value::String(_) => Target::Other,
                id => Target::Scenery(id.as_i64().unwrap() as i32),
            };
            weaving::handle(world).map(|b| json!(b))
        }
        "create" => {
            let Some(node) = world.handler else {
                return Ok(json!("no handler"));
            };
            weaving::create(world, node, number(op, "amount"), number(op, "index"))?;
            Ok(Value::Null)
        }
        "getAll" => {
            if world.handler.is_none() {
                return Ok(json!("no handler"));
            }
            weaving::get_all(world).map(|n| json!(n))
        }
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
    let mut world = World {
        state: case["state"].as_object().unwrap().clone(),
        trace: Vec::new(),
        handler: None,
        node: Target::Null,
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
