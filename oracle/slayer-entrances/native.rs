//! Native replay of the slayer entrances corpus (SlayerTowerPlugin,
//! SlayerPlugin).
//!
//! The case's declared state answers every query, exactly as the oracle's
//! recording world does, and every recorded call is logged in the same form;
//! each operation's result and log must equal the original's.
use rs09_server::world::slayer_entrances::{self as se, Class, Error, Host, Node, Result};
use serde_json::{Map, Value, json};

struct World {
    objects: Map<String, Value>,
    requirement: bool,
    trace: Vec<Value>,
}

fn key([x, y, z]: [i32; 3]) -> String {
    format!("{x},{y},{z}")
}

impl Host for World {
    fn autowalk(&mut self, door: &Node) -> Result<()> {
        self.trace.push(json!(["autowalk", door.id]));
        Ok(())
    }
    fn object_at(&mut self, at: [i32; 3]) -> Result<Option<i32>> {
        self.trace.push(json!(["getObject", at]));
        Ok(self
            .objects
            .get(&key(at))
            .map(|v| v.as_i64().unwrap() as i32))
    }
    fn replace(&mut self, from: i32, at: [i32; 3], to: i32) -> Result<()> {
        self.trace.push(json!(["replace", from, at, to]));
        self.objects.insert(key(at), json!(to));
        Ok(())
    }
    fn teleport(&mut self, to: [i32; 3]) -> Result<()> {
        self.trace.push(json!(["teleport", to]));
        Ok(())
    }
    fn messages(&mut self, lines: &[&str]) -> Result<()> {
        self.trace.push(json!(["messages", lines]));
        Ok(())
    }
    fn has_requirement(&mut self, quest: &str) -> Result<bool> {
        self.trace.push(json!(["hasRequirement", quest, true]));
        Ok(self.requirement)
    }
}

fn class(op: &Value) -> Class {
    Class::of_class(op["class"].as_str().unwrap()).unwrap()
}

fn node(op: &Value) -> Node {
    let at = op["at"].as_array().unwrap();
    Node {
        id: op["node"].as_i64().unwrap() as i32,
        location: [0, 1, 2].map(|i| at[i].as_i64().unwrap() as i32),
    }
}

fn step(w: &mut World, op: &Value) -> Result<Value> {
    match op["op"].as_str().unwrap() {
        "register" => {
            let class = class(op);
            let mut rows: Vec<Value> = class
                .keys()
                .iter()
                .map(|(id, key)| json!([id, key]))
                .collect();
            if class == Class::Slayer {
                rows.extend(se::BRYNE_DIGS.iter().map(|at| json!(["dig", at])));
            }
            Ok(Value::Array(rows))
        }
        "handle" => se::handle(w, class(op), &node(op)).map(Value::from),
        "destination" => {
            Ok(se::destination(class(op), &node(op)).map_or(Value::Null, |at| json!(at)))
        }
        "dig" => se::bryne_dig(w).map(|()| Value::Null),
        other => panic!("unknown op {other}"),
    }
}

pub fn replay(case: &Value) -> Value {
    let mut w = World {
        objects: case["state"]["objects"].as_object().unwrap().clone(),
        requirement: case["state"]["requirement"].as_bool().unwrap(),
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
