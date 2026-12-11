//! Native replay of the Rogues' Den corpus.
//!
//! The case's declared state answers every query, exactly as the oracle's
//! recording world does, and every recorded call is logged in the same form;
//! each operation's result and log must equal the original's.
//!
//! `Pulse.update` is modelled here as the driver calls it once a tick for
//! every pending pulse: the checked player's activity, the running flag,
//! the tick count against the delay, the body (an exception is caught, as
//! `Pulse.update` does) and `stop()`.
use rs09_game_core::random::JavaRandom;
use rs09_server::world::rogues_den::{self as den, Error, Priority, Pulse, Result};
use serde_json::{Map, Value, json};

fn bits(v: f64) -> String {
    format!("d:{:016x}", v.to_bits())
}

pub struct World {
    state: Map<String, Value>,
    trace: Vec<Value>,
    drawn: usize,
    shuffle: JavaRandom,
    /// The scenery of the last `handle` (the pulse keeps its own).
    node: i32,
    /// The pending pulses: the pulse, its scenery, its ticks passed.
    pulses: Vec<(Pulse, i32, i32)>,
}
impl World {
    fn flag(&self, key: &str) -> bool {
        self.state[key] == Value::Bool(true)
    }
    fn number(&self, key: &str) -> i32 {
        self.state[key].as_i64().unwrap() as i32
    }
    fn emit(&mut self, row: Value) {
        self.trace.push(row);
    }
    fn draw(&mut self) -> Result<i32> {
        let draws = self.state["draws"].as_array().unwrap();
        let value = draws.get(self.drawn).ok_or(Error::Index)?;
        self.drawn += 1;
        Ok(value.as_i64().unwrap() as i32)
    }
}

impl den::Host for World {
    fn message(&mut self, message: &str) -> Result<()> {
        self.emit(json!(["message", message]));
        Ok(())
    }
    fn npc_dialogue(&mut self, npc: i32, lines: &[&str]) -> Result<()> {
        self.emit(json!(["npcDialogue", npc, -1, lines]));
        Ok(())
    }
    fn level(&mut self) -> Result<i32> {
        self.emit(json!(["level", den::THIEVING]));
        Ok(self.number("level"))
    }
    fn free_slots(&mut self) -> Result<i32> {
        self.emit(json!(["freeSlots"]));
        Ok(self.number("freeSlots"))
    }
    fn has_stethoscope(&mut self) -> Result<bool> {
        self.emit(json!(["containsItem", den::STETHOSCOPE, 1]));
        Ok(self.flag("stethoscope"))
    }
    fn add(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["add", id, amount]));
        Ok(self.flag("addFits"))
    }
    fn lock(&mut self, ticks: i32) -> Result<()> {
        self.emit(json!(["lock", ticks]));
        Ok(())
    }
    fn animate(&mut self, id: i32, priority: Priority) -> Result<()> {
        let priority = match priority {
            Priority::Mid => "MID",
            Priority::High => "HIGH",
        };
        self.emit(json!(["animate", id, priority]));
        Ok(())
    }
    fn manual_hit(&mut self, hit: i32) -> Result<()> {
        self.emit(json!(["manualHit", hit, "NORMAL"]));
        Ok(())
    }
    fn add_experience(&mut self, experience: f64) -> Result<()> {
        self.emit(json!(["xp", den::THIEVING, bits(experience), true]));
        Ok(())
    }
    fn replace(&mut self, id: i32, ticks: i32) -> Result<()> {
        let node = self.node;
        self.emit(json!(["replace", node, id, ticks]));
        Ok(())
    }
    fn submit(&mut self, pulse: Pulse) -> Result<()> {
        self.emit(json!(["submit", pulse.delay()]));
        let node = self.node;
        self.pulses.push((pulse, node, 0));
        Ok(())
    }
    fn random(&mut self, max_value: i32) -> Result<i32> {
        self.emit(json!(["random", max_value]));
        self.draw()
    }
    fn random_range(&mut self, a: i32, b: i32) -> Result<i32> {
        self.emit(json!(["randomRange", a, b]));
        self.draw()
    }
    fn shuffle_int(&mut self, bound: i32) -> Result<i32> {
        Ok(self.shuffle.next_bound(bound).unwrap_or(0))
    }
}

/// One tick: `Pulse.update()` of every pending pulse in submission order.
fn tick(world: &mut World) -> Value {
    let pending = std::mem::take(&mut world.pulses);
    let mut done = Vec::new();
    let mut kept = Vec::new();
    for (pulse, node, ticks) in pending {
        if pulse.checks_player() {
            world.emit(json!(["active", "player"]));
            if !world.flag("playerActive") {
                done.push(json!(true));
                continue;
            }
        }
        let ticks = ticks + 1;
        if ticks < pulse.delay() {
            done.push(json!(false));
            kept.push((pulse, node, ticks));
            continue;
        }
        world.node = node;
        // A body that throws is caught: the pulse stops.
        let _ = pulse.pulse(world);
        done.push(json!(true));
    }
    // Pulses submitted during the tick run from the next one.
    kept.append(&mut world.pulses);
    world.pulses = kept;
    Value::Array(done)
}

fn step(world: &mut World, op: &Value) -> Result<Value> {
    match op["op"].as_str().unwrap() {
        "registrations" => Ok(den::KEYS.iter().map(|(id, key)| json!([id, key])).collect()),
        "set" => {
            for (key, value) in op["state"].as_object().unwrap() {
                world.state.insert(key.clone(), value.clone());
            }
            Ok(Value::Null)
        }
        "handle" => {
            world.node = op["node"].as_i64().unwrap() as i32;
            den::handle(world, op["option"].as_str().unwrap()).map(|b| json!(b))
        }
        "tick" => Ok(tick(world)),
        other => panic!("unknown operation {other}"),
    }
}

/// Replays one case and returns its results in the corpus's form.
pub fn replay(case: &Value) -> Value {
    let state = case["state"].as_object().unwrap().clone();
    let seed = state["shuffleSeed"].as_i64().unwrap();
    let mut world = World {
        state,
        trace: Vec::new(),
        drawn: 0,
        shuffle: JavaRandom::new(seed),
        node: 0,
        pulses: Vec::new(),
    };
    let mut results = Vec::new();
    for op in case["ops"].as_array().unwrap() {
        world.trace.clear();
        let mut result = Map::new();
        match step(&mut world, op) {
            Ok(value) => result.insert("result".into(), value),
            Err(Error::Index) => result.insert("throws".into(), json!("Index")),
            Err(Error::Null) => result.insert("throws".into(), json!("Null")),
            Err(other) => panic!("binding failure: {other:?}"),
        };
        result.insert("trace".into(), Value::Array(world.trace.clone()));
        results.push(Value::Object(result));
    }
    Value::Array(results)
}
