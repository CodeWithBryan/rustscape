//! Native replay of the smoke dungeon corpus (SmokeDungeon).
//!
//! The case's declared state answers every query, exactly as the oracle's
//! recording world does, and every recorded call is logged in the same form;
//! each operation's result, the pulse's running flag, the `PLAYERS` list and
//! the log must equal the original's.
use rs09_server::world::smoke_dungeon::{self as sd, Error, Host, Result};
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
    fn teleport(&mut self, p: &String, [x, y, z]: [i32; 3]) -> Result<()> {
        self.trace.push(json!(["teleport", p, x, y, z]));
        Ok(())
    }
    fn message(&mut self, p: &String, text: &str) -> Result<()> {
        self.trace.push(json!(["message", p, text]));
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
    fn open_overlay(&mut self, p: &String, id: i32) -> Result<()> {
        self.trace.push(json!(["openOverlay", p, id]));
        Ok(())
    }
    fn close_overlay(&mut self, p: &String) -> Result<()> {
        self.trace.push(json!(["closeOverlay", p]));
        Ok(())
    }
    fn delay(&mut self, p: &String) -> Result<i32> {
        self.trace
            .push(json!(["getAttribute", p, sd::ATTRIBUTE, 0]));
        Ok(self.player(p)["attributes"]
            .get(sd::ATTRIBUTE)
            .map_or(0, |v| v.as_i64().unwrap() as i32))
    }
    fn set_delay(&mut self, p: &String, tick: i32) -> Result<()> {
        self.trace
            .push(json!(["setAttribute", p, sd::ATTRIBUTE, tick]));
        self.player(p)["attributes"]
            .as_object_mut()
            .unwrap()
            .insert(sd::ATTRIBUTE.into(), json!(tick));
        Ok(())
    }
    fn remove_delay(&mut self, p: &String) -> Result<()> {
        self.trace
            .push(json!(["removeAttribute", p, sd::ATTRIBUTE]));
        self.player(p)["attributes"]
            .as_object_mut()
            .unwrap()
            .remove(sd::ATTRIBUTE);
        Ok(())
    }
    fn face_mask(&mut self, p: &String) -> Result<bool> {
        self.trace.push(json!(["hasFaceMask", p]));
        Ok(self.flag(p, "faceMask"))
    }
    fn random(&mut self, bound: i32) -> Result<i32> {
        let draws = self.state["random"].as_array_mut().unwrap();
        if draws.is_empty() {
            return Err(Error::Binding("no draw left".into()));
        }
        let value = draws.remove(0).as_i64().unwrap() as i32;
        assert!((0..bound).contains(&value), "draw out of bound");
        self.trace.push(json!(["random", bound, value]));
        Ok(value)
    }
    fn chat(&mut self, p: &String, text: &str) -> Result<()> {
        self.trace.push(json!(["sendChat", p, text]));
        Ok(())
    }
    fn manual_hit(&mut self, p: &String, hit: i32) -> Result<()> {
        self.trace.push(json!(["manualHit", p, p, hit, "NORMAL"]));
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
                w.trace.push(json!(["ZoneBuilder.configure"]));
                let [x1, y1, x2, y2] = sd::BORDERS;
                w.trace.push(json!(["register", x1, y1, x2, y2]));
                sd::configure(&mut w).unwrap();
                json!(
                    sd::KEYS
                        .iter()
                        .map(|(id, key)| json!([id, key]))
                        .collect::<Vec<_>>()
                )
            }
            "handle" => {
                let id = op["node"].as_i64().unwrap() as i32;
                json!(sd::handle(&mut w, &"a".to_owned(), id).unwrap())
            }
            "enter" => json!(sd::enter(&mut w, &name(op)).unwrap()),
            "leave" => json!(sd::leave(&mut w, &name(op)).unwrap()),
            "pulse" => {
                let done = sd::pulse(&mut w).unwrap();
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
