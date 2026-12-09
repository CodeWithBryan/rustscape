//! Native replay of the skill-side item handlers corpus.
//!
//! The case's declared state answers every query, exactly as the oracle's
//! recording world does, and every recorded call is logged in the same form;
//! each operation's result and log must equal the original's.
use rs09_server::world::skill_items::{self as items, Error, ITEM_TYPE, Result, granite, pickaxe};
use serde_json::{Map, Value, json};

pub struct World {
    state: Map<String, Value>,
    trace: Vec<Value>,
}
impl World {
    fn emit(&mut self, row: Value) {
        self.trace.push(row);
    }
    fn number(&self, key: &str) -> i64 {
        self.state[key].as_i64().unwrap()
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

impl items::Host for World {
    fn free_slots(&mut self) -> Result<i32> {
        let free = self.number("free") as i32;
        self.emit(json!(["freeSlots", free]));
        Ok(free)
    }
    fn remove(&mut self, id: i32, amount: i32) -> Result<bool> {
        let held = self.held(id);
        let removed = held >= amount as i64;
        if removed {
            self.set_held(id, held - amount as i64);
        }
        self.emit(json!(["remove", id, amount, removed]));
        Ok(removed)
    }
    fn add(&mut self, id: i32, amount: i32) -> Result<bool> {
        let room = self.number("room");
        let added = room > 0;
        if added {
            self.state.insert("room".into(), json!(room - 1));
            let held = self.held(id);
            self.set_held(id, held + amount as i64);
        }
        self.emit(json!(["add", id, amount, added]));
        Ok(added)
    }
    fn message(&mut self, text: &str) -> Result<()> {
        self.emit(json!(["message", text]));
        Ok(())
    }
    fn send_message(&mut self, text: &str) -> Result<()> {
        self.emit(json!(["sendMessage", text]));
        Ok(())
    }
    fn play_audio(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["audio", id, 0, 1]));
        Ok(())
    }
}

fn int(op: &Value, key: &str) -> i32 {
    op[key].as_i64().unwrap() as i32
}

/// What each plugin's `newInstance(null)` registers, in the driver's order.
fn registrations() -> Value {
    let pickaxe = json!([
        "pickaxe",
        true,
        pickaxe::ALLOWED,
        [[
            "addHandler",
            pickaxe::HANDLE,
            ITEM_TYPE,
            "PickaxeRepairPlugin"
        ]]
    ]);
    let granite = json!([
        "granite",
        true,
        granite::ALLOWED,
        granite::KEYS
            .iter()
            .map(|k| json!(["addHandler", k, ITEM_TYPE, "GraniteSplittingPlugin"]))
            .collect::<Vec<_>>()
    ]);
    json!([pickaxe, granite])
}

fn step(world: &mut World, op: &Value) -> Result<Value> {
    match op["op"].as_str().unwrap() {
        "registrations" => Ok(registrations()),
        "handle" => {
            let used = int(op, "used");
            let amount = op.get("amount").map_or(1, |_| int(op, "amount"));
            let handled = match op["plugin"].as_str().unwrap() {
                "pickaxe" => pickaxe::handle(world, used, amount)?,
                "granite" => granite::handle(world, used)?,
                other => panic!("plugin {other}"),
            };
            Ok(json!(handled))
        }
        other => panic!("op {other}"),
    }
}

/// The case's operations over the native handlers: each one's result (or
/// failure) and trace.
pub fn replay(case: &Value) -> Value {
    let mut world = World {
        state: case["state"].as_object().unwrap().clone(),
        trace: Vec::new(),
    };
    let mut results = Vec::new();
    for op in case["ops"].as_array().unwrap() {
        world.trace.clear();
        let mut result = Map::new();
        match step(&mut world, op) {
            Ok(v) => {
                result.insert("result".into(), v);
            }
            Err(Error::Null) => {
                result.insert("throws".into(), json!("Null"));
            }
            Err(Error::Cast) => {
                result.insert("throws".into(), json!("Cast"));
            }
            Err(Error::Binding(e)) => panic!("binding: {e}"),
        }
        result.insert(
            "trace".into(),
            Value::Array(std::mem::take(&mut world.trace)),
        );
        results.push(Value::Object(result));
    }
    Value::Array(results)
}
