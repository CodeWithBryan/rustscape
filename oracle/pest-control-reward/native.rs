//! The native side of the Pest Control reward corpus: replays one case's
//! operations over `world::pest_control::reward` with a recording host that
//! answers from the case's declared state, as the oracle's adapters do
//! (oracle/pest-control-reward).
use rs09_server::world::pest_control::reward::{self as rw, Error, Host, Result, Reward};
use serde_json::{Map, Value, json};
use std::collections::HashMap;

#[derive(Clone)]
enum Attr {
    Reward(Reward),
    Int(i32),
}

struct Rec {
    state: Map<String, Value>,
    points: i32,
    rolled: usize,
    added: usize,
    attributes: HashMap<String, Attr>,
    trace: Vec<Value>,
}

impl Rec {
    fn emit(&mut self, row: Value) {
        self.trace.push(row);
    }
    fn map(&self, key: &str, k: i32) -> Option<i32> {
        self.state
            .get(key)
            .and_then(|m| m.get(k.to_string()))
            .and_then(Value::as_i64)
            .map(|v| v as i32)
    }
    fn show(a: Option<&Attr>) -> Value {
        match a {
            None => Value::Null,
            Some(Attr::Reward(r)) => json!(r.constant()),
            Some(Attr::Int(v)) => json!(v),
        }
    }
    fn static_of(&mut self, skill: i32) -> i32 {
        let v = self.map("static", skill).unwrap_or(1);
        self.emit(json!(["staticLevel", skill, v]));
        v
    }
    fn set(&mut self, key: &str, value: Attr) {
        self.emit(json!(["setAttribute", key, Self::show(Some(&value))]));
        self.attributes.insert(key.to_string(), value);
    }
}

impl Host for Rec {
    type P = ();
    fn string(&mut self, _: &(), text: &str, iface: i32, child: i32) -> Result<()> {
        self.emit(json!(["string", iface, child, text]));
        Ok(())
    }
    fn message(&mut self, _: &(), text: &str) -> Result<()> {
        self.emit(json!(["message", text]));
        Ok(())
    }
    fn pest_points(&mut self, _: &()) -> Result<i32> {
        let v = self.points;
        self.emit(json!(["points", v]));
        Ok(v)
    }
    fn decrease_pest_points(&mut self, _: &(), amount: i32) -> Result<()> {
        self.emit(json!(["decreasePoints", amount]));
        self.points = self.points.wrapping_sub(amount);
        Ok(())
    }
    fn remove_attribute(&mut self, _: &(), key: &str) -> Result<()> {
        self.emit(json!(["removeAttribute", key]));
        self.attributes.remove(key);
        Ok(())
    }
    fn reward_attribute(&mut self, _: &()) -> Result<Option<Reward>> {
        let a = self.attributes.get("pc-reward").cloned();
        self.emit(json!(["getAttribute", "pc-reward", Self::show(a.as_ref())]));
        match a {
            None => Ok(None),
            Some(Attr::Reward(r)) => Ok(Some(r)),
            Some(Attr::Int(_)) => Err(Error::Binding("pc-reward holds an int".into())),
        }
    }
    fn set_reward_attribute(&mut self, _: &(), reward: Reward) -> Result<()> {
        self.set("pc-reward", Attr::Reward(reward));
        Ok(())
    }
    fn int_attribute(&mut self, _: &(), key: &str, default: i32) -> Result<i32> {
        let a = self.attributes.get(key).cloned();
        let v = match a {
            None => default,
            Some(Attr::Int(v)) => v,
            Some(Attr::Reward(_)) => return Err(Error::Binding(format!("{key} holds a reward"))),
        };
        self.emit(json!(["getAttribute", key, v]));
        Ok(v)
    }
    fn set_int_attribute(&mut self, _: &(), key: &str, value: i32) -> Result<()> {
        self.set(key, Attr::Int(value));
        Ok(())
    }
    fn open_interface(&mut self, _: &(), id: i32) -> Result<()> {
        self.emit(json!(["open", id]));
        Ok(())
    }
    fn close_interface(&mut self, _: &()) -> Result<()> {
        self.emit(json!(["close"]));
        Ok(())
    }
    fn stat_level(&mut self, _: &(), skill: i32) -> Result<i32> {
        Ok(self.static_of(skill))
    }
    fn static_level(&mut self, _: &(), skill: i32) -> Result<i32> {
        Ok(self.static_of(skill))
    }
    fn level(&mut self, _: &(), skill: i32) -> Result<i32> {
        let v = self
            .map("levels", skill)
            .unwrap_or_else(|| self.map("static", skill).unwrap_or(1));
        self.emit(json!(["level", skill, v]));
        Ok(v)
    }
    fn add_experience(&mut self, _: &(), skill: i32, xp: f64) -> Result<()> {
        self.emit(json!(["xp", skill, xp]));
        Ok(())
    }
    fn free_slots(&mut self, _: &()) -> Result<i32> {
        let v = self
            .state
            .get("free")
            .and_then(Value::as_i64)
            .map_or(28, |v| v as i32);
        self.emit(json!(["freeSlots", v]));
        Ok(v)
    }
    fn inventory_add(&mut self, _: &(), id: i32, amount: i32) -> Result<bool> {
        let adds = self.state.get("adds").and_then(Value::as_array).cloned();
        let v = match adds {
            Some(a) if self.added < a.len() => {
                self.added += 1;
                a[self.added - 1].as_bool().unwrap()
            }
            _ => true,
        };
        self.emit(json!(["add", id, amount, v]));
        Ok(v)
    }
    fn drop_item(&mut self, _: &(), id: i32, amount: i32) -> Result<()> {
        self.emit(json!(["ground", id, amount]));
        Ok(())
    }
    fn note_id(&mut self, id: i32) -> Result<i32> {
        let v = self.map("notes", id).unwrap_or(id + 1);
        self.emit(json!(["noteId", id, v]));
        Ok(v)
    }
    fn random_between(&mut self, a: i32, b: i32) -> Result<i32> {
        let rolls = self.state.get("rolls").and_then(Value::as_array).cloned();
        let v = match rolls {
            Some(r) if self.rolled < r.len() => {
                self.rolled += 1;
                r[self.rolled - 1].as_i64().unwrap() as i32
            }
            _ => a,
        };
        self.emit(json!(["random", a, b, v]));
        Ok(v)
    }
    fn plain_dialogue(&mut self, _: &(), lines: &[&str]) -> Result<()> {
        self.emit(json!(["dialogue", lines]));
        Ok(())
    }
}

fn exception(e: &Error) -> &'static str {
    match e {
        Error::Null => "NullPointerException",
        Error::Index => "ArrayIndexOutOfBoundsException",
        Error::Binding(b) => panic!("binding refused in a replay: {b}"),
    }
}

fn num(op: &Value, key: &str) -> i32 {
    op[key].as_i64().unwrap() as i32
}

/// Replays one case: the same result rows as the oracle's `expected`.
pub fn replay(case: &Value) -> Value {
    let state = case["state"].as_object().unwrap().clone();
    let points = state.get("points").and_then(Value::as_i64).unwrap_or(0) as i32;
    let mut h = Rec {
        state,
        points,
        rolled: 0,
        added: 0,
        attributes: HashMap::new(),
        trace: Vec::new(),
    };
    let mut results = Vec::new();
    for op in case["ops"].as_array().unwrap() {
        h.trace.clear();
        let outcome: Result<Value> = match op["op"].as_str().unwrap() {
            "boot" => {
                for id in rw::EXCHANGE_NPCS {
                    h.emit(json!([
                        "npcHandler",
                        id,
                        "option:exchange",
                        "PCIslandOptionPlugin"
                    ]));
                }
                h.emit(json!(["definePlugin", "PCRewardInterface"]));
                h.emit(json!([
                    "componentPlugin",
                    rw::INTERFACE,
                    "PCRewardInterface"
                ]));
                Ok(Value::Null)
            }
            "open" => rw::open(&mut h, &()).map(|_| Value::Null),
            "button" => rw::handle(&mut h, &(), num(op, "button")).map(|v| json!(v)),
            "exchange" => {
                rw::island_option(&mut h, &(), op["option"].as_str().unwrap()).map(|v| json!(v))
            }
            "calc" => rw::calculate_experience(&mut h, &(), num(op, "skill"), num(op, "points"))
                .map(|v| json!(v)),
            "condition" => rw::skill_condition(&mut h, &(), num(op, "skill")).map(|v| json!(v)),
            "pack" => {
                let reward = Reward::for_constant(op["reward"].as_str().unwrap()).unwrap();
                rw::construct_pack(&mut h, reward).map(|items| {
                    Value::Array(items.into_iter().map(|(i, a)| json!([i, a])).collect())
                })
            }
            "forButton" => {
                Ok(Reward::for_button(num(op, "button"))
                    .map_or(Value::Null, |r| json!(r.constant())))
            }
            "attr" => {
                if let Some(r) = op["reward"].as_str() {
                    h.set("pc-reward", Attr::Reward(Reward::for_constant(r).unwrap()));
                } else {
                    h.set("pc-reward:option", Attr::Int(num(op, "option")));
                }
                Ok(Value::Null)
            }
            other => panic!("unknown op {other}"),
        };
        let mut row = Map::new();
        match outcome {
            Ok(v) => {
                row.insert("result".into(), v);
            }
            Err(e) => {
                row.insert("throws".into(), json!(exception(&e)));
            }
        }
        row.insert("trace".into(), Value::Array(h.trace.clone()));
        row.insert("points".into(), json!(h.points));
        results.push(Value::Object(row));
    }
    Value::Array(results)
}
