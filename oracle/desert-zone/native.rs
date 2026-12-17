//! Native replay of the desert zone corpus (DesertZone).
//!
//! The case's declared state answers every query, exactly as the oracle's
//! recording world does, and every recorded call is logged in the same form;
//! each operation's result, the pulse's running flag, the `PLAYERS` list and
//! the log must equal the original's.
use rs09_server::world::desert_zone::{self as dz, Error, Host, Result};
use serde_json::{Map, Value, json};

struct World {
    state: Map<String, Value>,
    ticks: i32,
    players: Vec<String>,
    running: bool,
    trace: Vec<Value>,
}

impl World {
    fn player(&mut self, name: &str) -> &mut Map<String, Value> {
        self.state["players"][name].as_object_mut().unwrap()
    }
    fn flag(&mut self, name: &str, key: &str) -> bool {
        self.player(name)[key].as_bool().unwrap_or(false)
    }
    fn amount(&mut self, name: &str, container: &str, id: i32) -> i32 {
        self.player(name)[container]
            .get(id.to_string())
            .map_or(0, |v| v.as_i64().unwrap() as i32)
    }
    fn set_amount(&mut self, name: &str, id: i32, amount: i32) {
        let inventory = self.player(name)["inventory"].as_object_mut().unwrap();
        if amount == 0 {
            inventory.remove(&id.to_string());
        } else {
            inventory.insert(id.to_string(), json!(amount));
        }
    }
    fn attributes(&mut self, name: &str) -> &mut Map<String, Value> {
        self.player(name)["attributes"].as_object_mut().unwrap()
    }
}

impl Host for World {
    type P = String;
    fn players(&mut self) -> &mut Vec<String> {
        &mut self.players
    }
    fn pulse_running(&mut self) -> Result<bool> {
        Ok(self.running)
    }
    fn pulse_restart(&mut self) -> Result<()> {
        self.trace.push(json!(["restart"]));
        Ok(())
    }
    fn pulse_start(&mut self) -> Result<()> {
        self.trace.push(json!(["start"]));
        self.running = true;
        Ok(())
    }
    fn pulse_stop(&mut self) -> Result<()> {
        self.trace.push(json!(["stop"]));
        self.running = false;
        Ok(())
    }
    fn submit(&mut self) -> Result<()> {
        self.trace.push(json!(["submit"]));
        Ok(())
    }
    fn ticks(&mut self) -> Result<i32> {
        Ok(self.ticks)
    }
    fn attribute_bool(&mut self, p: &String, key: &str) -> Result<bool> {
        self.trace.push(json!(["getAttribute", p, key, false]));
        Ok(self
            .attributes(p)
            .get(key)
            .and_then(Value::as_bool)
            .unwrap_or(false))
    }
    fn attribute_int(&mut self, p: &String, key: &str, fallback: i32) -> Result<i32> {
        self.trace.push(json!(["getAttribute", p, key, fallback]));
        Ok(self
            .attributes(p)
            .get(key)
            .map_or(fallback, |v| v.as_i64().unwrap() as i32))
    }
    fn set_delay(&mut self, p: &String, tick: i32) -> Result<()> {
        self.trace
            .push(json!(["setAttribute", p, dz::ATTRIBUTE, tick]));
        self.attributes(p).insert(dz::ATTRIBUTE.into(), json!(tick));
        Ok(())
    }
    fn remove_delay(&mut self, p: &String) -> Result<()> {
        self.trace
            .push(json!(["removeAttribute", p, dz::ATTRIBUTE]));
        self.attributes(p).remove(dz::ATTRIBUTE);
        Ok(())
    }
    fn is_opened(&mut self, p: &String) -> Result<bool> {
        self.trace.push(json!(["isOpened", p]));
        Ok(self.flag(p, "opened"))
    }
    fn has_chatbox(&mut self, p: &String) -> Result<bool> {
        self.trace.push(json!(["hasChatbox", p]));
        Ok(self.flag(p, "chatbox"))
    }
    fn movement_locked(&mut self, p: &String) -> Result<bool> {
        self.trace.push(json!(["isMovementLocked", p]));
        Ok(self.flag(p, "movementLocked"))
    }
    fn inventory_contains(&mut self, p: &String, id: i32, amount: i32) -> Result<bool> {
        self.trace.push(json!(["contains", p, id, amount]));
        Ok(self.amount(p, "inventory", id) >= amount)
    }
    fn inventory_contains_item(&mut self, p: &String, id: i32) -> Result<bool> {
        self.trace.push(json!(["containsItem", p, id, 1]));
        Ok(self.amount(p, "inventory", id) >= 1)
    }
    fn inventory_remove(&mut self, p: &String, id: i32) -> Result<bool> {
        self.trace.push(json!(["remove", p, id, 1]));
        let have = self.amount(p, "inventory", id);
        if have < 1 {
            return Ok(false);
        }
        self.set_amount(p, id, have - 1);
        Ok(true)
    }
    fn inventory_add(&mut self, p: &String, id: i32) -> Result<()> {
        self.trace.push(json!(["add", p, id, 1]));
        let have = self.amount(p, "inventory", id);
        self.set_amount(p, id, have + 1);
        Ok(())
    }
    fn equipment_contains(&mut self, p: &String, id: i32) -> Result<bool> {
        self.trace.push(json!(["equipmentContains", p, id, 1]));
        Ok(self.amount(p, "equipment", id) >= 1)
    }
    fn item_name(&mut self, id: i32) -> Result<String> {
        self.trace.push(json!(["itemName", id]));
        self.state["names"][id.to_string()]
            .as_str()
            .map(str::to_owned)
            .ok_or(Error::Null)
    }
    fn message(&mut self, p: &String, text: &str) -> Result<()> {
        self.trace.push(json!(["message", p, text]));
        Ok(())
    }
    fn location_y(&mut self, p: &String) -> Result<i32> {
        Ok(self.player(p)["at"][1].as_i64().unwrap() as i32)
    }
    fn random(&mut self, low: i32, high: i32) -> Result<i32> {
        let draws = self.state["random"].as_array_mut().unwrap();
        if draws.is_empty() {
            return Err(Error::Binding("no draw left".into()));
        }
        let value = draws.remove(0).as_i64().unwrap() as i32;
        assert!((low..high).contains(&value), "draw out of bound");
        self.trace.push(json!(["random", low, high, value]));
        Ok(value)
    }
    fn impact(&mut self, p: &String, amount: i32) -> Result<()> {
        self.trace.push(json!(["impact", p, amount, "NORMAL"]));
        Ok(())
    }
    fn animate(&mut self, p: &String, animation: i32) -> Result<()> {
        self.trace.push(json!(["animate", p, animation]));
        Ok(())
    }
    fn play_audio(&mut self, p: &String, id: i32) -> Result<()> {
        self.trace.push(json!(["playAudio", p, id, 0, 1]));
        Ok(())
    }
}

/// Replays one case: each operation's result, running flag, players and log.
pub fn replay(case: &Value) -> Value {
    let state = case["state"].as_object().unwrap().clone();
    let ticks = state["ticks"].as_i64().unwrap() as i32;
    let mut w = World {
        state,
        ticks,
        players: Vec::new(),
        running: false,
        trace: Vec::new(),
    };
    let mut out = Vec::new();
    for op in case["ops"].as_array().unwrap() {
        w.trace.clear();
        let name = |op: &Value| op["player"].as_str().unwrap().to_owned();
        let result = match op["op"].as_str().unwrap() {
            "register" => {
                w.trace.push(json!(["MapZone", dz::NAME, true]));
                w.trace.push(json!(["ZoneBuilder.configure"]));
                let [x1, y1, x2, y2] = dz::BORDERS;
                w.trace
                    .push(json!(["register", x1, y1, x2, y2, dz::EXCEPTIONS]));
                dz::configure(&mut w).unwrap();
                Value::Null
            }
            "enter" => json!(dz::enter(&mut w, &name(op)).unwrap()),
            "leave" => json!(dz::leave(&mut w, &name(op)).unwrap()),
            "evaporate" => {
                dz::evaporate(&mut w, &name(op)).unwrap();
                Value::Null
            }
            "drink" => json!(dz::drink(&mut w, &name(op)).unwrap()),
            "pulse" => {
                let done = dz::pulse(&mut w).unwrap();
                if done {
                    w.pulse_stop().unwrap();
                }
                json!(done)
            }
            "ticks" => {
                w.ticks = op["value"].as_i64().unwrap() as i32;
                Value::Null
            }
            "set" => {
                let key = op["key"].as_str().unwrap().to_owned();
                w.player(&name(op)).insert(key, op["value"].clone());
                Value::Null
            }
            other => panic!("{other}"),
        };
        out.push(json!({
            "result": result,
            "running": w.running,
            "players": w.players,
            "trace": w.trace,
        }));
    }
    Value::Array(out)
}
