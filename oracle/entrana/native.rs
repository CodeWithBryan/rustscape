//! Native replay of the Entrana corpus (`ItemDefinition.canEnterEntrana`
//! and `isAllowedOnEntrana`).
//!
//! The case's declared state answers every query, exactly as the oracle's
//! recording world does, and every recorded call is logged in the same form;
//! each operation's result and log must equal the original's.
use rs09_server::world::entrana::{self, Error, Holder, Host, Result};
use serde_json::{Map, Value, json};

struct World {
    state: Map<String, Value>,
    trace: Vec<Value>,
}

impl World {
    fn flag(&self, key: &str) -> bool {
        self.state
            .get(key)
            .and_then(Value::as_bool)
            .unwrap_or(false)
    }
    fn item(&self, id: i32) -> Option<&Map<String, Value>> {
        self.state["catalog"]
            .get(id.to_string())
            .and_then(Value::as_object)
    }
    /// `getConfiguration(key, fail)`, recorded.
    fn config(&mut self, id: i32, key: &str) -> Option<Value> {
        self.trace.push(json!(["config", id, key]));
        self.item(id)
            .and_then(|item| item.get(key))
            .filter(|v| !v.is_null())
            .cloned()
    }
}

impl Host for World {
    fn has_familiar(&mut self) -> Result<bool> {
        self.trace.push(json!(["hasFamiliar"]));
        Ok(self.flag("familiar"))
    }
    fn has_pet(&mut self) -> Result<bool> {
        self.trace.push(json!(["hasPet"]));
        Ok(self.flag("pet"))
    }
    fn to_array(&mut self, holder: Holder) -> Result<Vec<Option<i32>>> {
        let name = match holder {
            Holder::Inventory => "inventory",
            Holder::Equipment => "equipment",
        };
        self.trace.push(json!(["toArray", name]));
        Ok(self.state[name]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_i64().map(|id| id as i32))
            .collect())
    }
    fn skillcape_perks(&mut self) -> Result<bool> {
        self.trace.push(json!(["skillcapePerks"]));
        Ok(self.flag("perks"))
    }
    fn equip_slot(&mut self, id: i32) -> Result<i32> {
        Ok(self
            .config(id, "equipment_slot")
            .map_or(-1, |v| v.as_i64().unwrap() as i32))
    }
    fn bonuses(&mut self, id: i32) -> Result<Option<Vec<i32>>> {
        Ok(self.config(id, "bonuses").map(|v| {
            v.as_array()
                .unwrap()
                .iter()
                .map(|x| x.as_i64().unwrap() as i32)
                .collect()
        }))
    }
    fn options(&mut self, id: i32) -> Result<Option<Vec<Option<String>>>> {
        Ok(self
            .item(id)
            .and_then(|item| item.get("actions"))
            .and_then(Value::as_array)
            .map(|actions| {
                actions
                    .iter()
                    .map(|a| a.as_str().map(str::to_string))
                    .collect()
            }))
    }
}

fn step(w: &mut World, op: &Value) -> Result<Value> {
    match op["op"].as_str().unwrap() {
        "enter" => entrana::can_enter_entrana(w).map(Value::from),
        "allowed" => {
            let id = op["id"].as_i64().unwrap() as i32;
            entrana::is_allowed_on_entrana(w, id).map(Value::from)
        }
        other => panic!("unknown op {other}"),
    }
}

pub fn replay(case: &Value) -> Value {
    let mut w = World {
        state: case["state"].as_object().unwrap().clone(),
        trace: Vec::new(),
    };
    let mut results = Vec::new();
    for op in case["ops"].as_array().unwrap() {
        w.trace.clear();
        let mut result = Map::new();
        match step(&mut w, op) {
            Ok(value) => {
                result.insert("result".into(), value);
            }
            Err(Error::Null) => {
                result.insert("throws".into(), json!("Null"));
            }
            Err(e) => panic!("{e:?}"),
        }
        result.insert("trace".into(), Value::Array(std::mem::take(&mut w.trace)));
        results.push(Value::Object(result));
    }
    Value::Array(results)
}
