//! Replays fixtures/canoe over `world::canoe` with a recording host that
//! answers as the oracle's adapters do (oracle/canoe).
use rs09_server::world::canoe::{
    self as canoe, CanoePulse, Error, Handler, Host, Loc, Registration, Result, Script, Target,
};
use rs09_server::world::drop_tables::random::ThreadLocalRandom;
use rs09_server::world::gathering::tools::Tool;
use serde_json::{Value, json};
use std::collections::HashMap;

struct World {
    state: Value,
    trace: Vec<Value>,
    registrations: Vec<Value>,
    on: HashMap<String, Handler>,
    dest: HashMap<String, bool>,
    open: Vec<i32>,
    buttons: Vec<i32>,
    scripts: Vec<Script>,
    pulses: Vec<CanoePulse>,
    tlr: ThreadLocalRandom,
}

fn int(v: &Value) -> i32 {
    v.as_i64().unwrap() as i32
}

fn loc(v: &Value) -> Loc {
    [int(&v[0]), int(&v[1]), int(&v[2])]
}

impl World {
    fn emit(&mut self, v: Value) {
        self.trace.push(v);
    }
    fn level(&self, kind: &str, skill: i32) -> i32 {
        self.state["levels"][kind]
            .get(skill.to_string())
            .map_or(if kind == "boost" { 0 } else { 1 }, int)
    }
    fn attrs(&mut self) -> &mut serde_json::Map<String, Value> {
        if !self.state["attrs"].is_object() {
            self.state["attrs"] = json!({});
        }
        self.state["attrs"].as_object_mut().unwrap()
    }
}

impl Host for World {
    fn register(&mut self, r: Registration) -> Result<()> {
        let ids = canoe::STATION_IDS;
        match r {
            Registration::Dest(float, options) => {
                self.registrations
                    .push(json!(["dest", "SCENERY", ids, options]));
                for o in options {
                    for id in ids {
                        self.dest.insert(format!("{id}|{o}"), float);
                    }
                }
            }
            Registration::On(handler, options) => {
                self.registrations
                    .push(json!(["on", "SCENERY", ids, options]));
                for o in options {
                    for id in ids {
                        self.on.insert(format!("{id}|{o}"), handler);
                    }
                }
            }
            Registration::Open(id) => {
                self.registrations.push(json!(["iface.open", id]));
                self.open.push(id);
            }
            Registration::Button(id) => {
                self.registrations.push(json!(["iface.on", id]));
                self.buttons.push(id);
            }
        }
        Ok(())
    }
    fn location(&mut self) -> Result<Loc> {
        Ok(loc(&self.state["at"]))
    }
    fn hatchet(&mut self) -> Result<Option<Tool>> {
        self.emit(json!(["hatchet", "p"]));
        Ok(self.state["hatchet"].as_str().map(Tool::named))
    }
    fn config_file(&mut self, scenery: Target) -> Result<Option<i32>> {
        self.emit(json!(["config_file", scenery.id]));
        Ok(self
            .state
            .get("config_files")
            .and_then(|c| c.get(scenery.id.to_string()))
            .map(int))
    }
    fn message(&mut self, text: &str) -> Result<()> {
        self.emit(json!(["message", "p", text]));
        Ok(())
    }
    fn static_level(&mut self, skill: i32) -> Result<i32> {
        self.emit(json!(["stat_level", "p", skill]));
        Ok(self.level("static", skill))
    }
    fn dynamic_level(&mut self, skill: i32) -> Result<i32> {
        self.emit(json!(["dyn_level", "p", skill]));
        Ok(self.level("dynamic", skill))
    }
    fn familiar_boost(&mut self, skill: i32) -> Result<i32> {
        self.emit(json!(["familiar_boost", "p", skill]));
        Ok(self.level("boost", skill))
    }
    fn duration(&mut self, animation: i32) -> Result<i32> {
        Ok(self.state["durations"]
            .get(animation.to_string())
            .map_or(1, int))
    }
    fn lock(&mut self, ticks: i32) -> Result<()> {
        self.emit(json!(["lock", "p", ticks]));
        Ok(())
    }
    fn unlock(&mut self) -> Result<()> {
        self.emit(json!(["unlock", "p"]));
        Ok(())
    }
    fn face(&mut self, at: Loc) -> Result<()> {
        self.emit(json!(["face", "p", at, -1]));
        Ok(())
    }
    fn animate(&mut self, animation: i32) -> Result<()> {
        self.emit(json!(["animate", "p", animation, false]));
        Ok(())
    }
    fn animator_stop(&mut self) -> Result<()> {
        self.emit(json!(["animator_stop", "p"]));
        Ok(())
    }
    fn queue_script(&mut self, delay: i32, script: Script) -> Result<()> {
        self.scripts.push(script);
        let label = format!("s{}", self.scripts.len() - 1);
        self.emit(json!(["queue_script", "p", delay, "SOFT", false, label]));
        Ok(())
    }
    fn delay_script(&mut self, ticks: i32) -> Result<bool> {
        self.emit(json!(["delay_script", "p", ticks]));
        Ok(false)
    }
    fn stop_executing(&mut self) -> Result<bool> {
        self.emit(json!(["stop_executing", "p"]));
        Ok(true)
    }
    fn set_varbit(&mut self, varbit: i32, value: i32) -> Result<()> {
        self.emit(json!(["set_varbit", "p", varbit, value, false]));
        Ok(())
    }
    fn animate_scenery_for(&mut self, scenery: Target, animation: i32) -> Result<()> {
        self.emit(json!([
            "animate_scenery_for",
            "p",
            scenery.id,
            scenery.location,
            animation,
            false
        ]));
        Ok(())
    }
    fn attribute(&mut self, key: &str, default: i32) -> Result<i32> {
        self.emit(json!(["get_attribute", "p", key, default]));
        Ok(self.attrs().get(key).map_or(default, int))
    }
    fn set_attribute(&mut self, key: &str, value: i32) -> Result<()> {
        self.attrs().insert(key.to_owned(), json!(value));
        self.emit(json!(["set_attribute", "p", key, value]));
        Ok(())
    }
    fn open_interface(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["open_interface", "p", id]));
        Ok(())
    }
    fn close_interface(&mut self) -> Result<()> {
        self.emit(json!(["close_interface", "p"]));
        Ok(())
    }
    fn open_overlay(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["open_overlay", "p", id]));
        Ok(())
    }
    fn close_overlay(&mut self) -> Result<()> {
        self.emit(json!(["close_overlay", "p"]));
        Ok(())
    }
    fn play_audio(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["audio", "p", id, 0, 1, null, 8]));
        Ok(())
    }
    fn set_component_visibility(&mut self, iface: i32, child: i32, hide: bool) -> Result<()> {
        self.emit(json!(["component", "p", iface, child, hide]));
        Ok(())
    }
    fn submit_individual_pulse(&mut self, pulse: CanoePulse) -> Result<()> {
        let delay = pulse.delay();
        self.pulses.push(pulse);
        let label = format!("k{}", self.pulses.len() - 1);
        self.emit(json!(["individual_pulse", "p", label, delay]));
        Ok(())
    }
    fn random_double(&mut self, max: f64) -> Result<f64> {
        self.emit(json!(["random_double", max]));
        Ok(self.tlr.next_double(0.0, max).unwrap())
    }
    fn reward_xp(&mut self, skill: i32, xp: f64) -> Result<()> {
        self.emit(json!(["reward_xp", "p", skill, xp]));
        Ok(())
    }
    fn has_familiar(&mut self) -> Result<bool> {
        self.emit(json!(["has_familiar", "p"]));
        Ok(self.state["familiar"].as_bool().unwrap_or(false))
    }
    fn teleport(&mut self, at: Loc) -> Result<()> {
        self.emit(json!(["teleport", "p", at, "INSTANT"]));
        Ok(())
    }
    fn animate_interface(&mut self, iface: i32, child: i32, animation: i32) -> Result<()> {
        self.emit(json!(["animate_interface", "p", iface, child, animation]));
        Ok(())
    }
    fn minimap_state(&mut self, state: i32) -> Result<()> {
        self.emit(json!(["minimap_state", "p", state]));
        Ok(())
    }
    fn remove_tabs(&mut self, tabs: &[i32]) -> Result<()> {
        self.emit(json!(["remove_tabs", "p", tabs]));
        Ok(())
    }
    fn restore_tabs(&mut self) -> Result<()> {
        self.emit(json!(["restore_tabs", "p"]));
        Ok(())
    }
    fn add_animated_scenery(
        &mut self,
        id: i32,
        at: Loc,
        rotation: i32,
        ticks: i32,
        animation: i32,
    ) -> Result<()> {
        self.emit(json!(["scenery_add", id, at, 10, rotation, ticks]));
        self.emit(json!(["animate_scenery", id, at, animation]));
        Ok(())
    }
}

fn step(w: &mut World, op: &Value) -> Result<Value> {
    let n = |key: &str| int(&op[key]);
    Ok(match op["op"].as_str().unwrap() {
        "init" => {
            w.registrations.clear();
            canoe::define(w)?;
            Value::Array(w.registrations.clone())
        }
        kind @ ("handle" | "dest") => {
            let key = format!("{}|{}", n("id"), op["option"].as_str().unwrap());
            let target = Target {
                id: n("id"),
                location: loc(&op["at"]),
            };
            if kind == "dest" {
                let Some(&float) = w.dest.get(&key) else {
                    return Ok(json!("unregistered"));
                };
                json!(canoe::destination(float, target)?)
            } else {
                let Some(&handler) = w.on.get(&key) else {
                    return Ok(json!("unregistered"));
                };
                json!(canoe::handle(w, handler, target)?)
            }
        }
        "iface.open" => {
            let id = n("id");
            if !w.open.contains(&id) {
                return Ok(json!("unregistered"));
            }
            json!(if id == canoe::SHAPING_INTERFACE {
                canoe::open_shaping(w)?
            } else {
                canoe::open_destinations(w, id)?
            })
        }
        "iface.button" => {
            let id = n("id");
            if !w.buttons.contains(&id) {
                return Ok(json!("unregistered"));
            }
            json!(if id == canoe::SHAPING_INTERFACE {
                canoe::shaping_button(w, n("button"))?
            } else {
                canoe::destination_button(w, n("button"))?
            })
        }
        "script" => {
            let Some(&script) = w.scripts.get(n("k") as usize) else {
                return Ok(json!("no script"));
            };
            json!(canoe::script(w, script, n("stage"))?)
        }
        "pulse" => {
            let k = n("k") as usize;
            let Some(mut pulse) = w.pulses.get(k).cloned() else {
                return Ok(json!("no pulse"));
            };
            let done = canoe::pulse(w, &mut pulse);
            w.pulses[k] = pulse;
            json!(done?)
        }
        "move" => {
            w.state["at"] = op["at"].clone();
            Value::Null
        }
        other => panic!("unknown op {other}"),
    })
}

/// One case's results, as the oracle writes them.
pub fn replay(case: &Value) -> Value {
    let state = case["state"].clone();
    let seed = state["tlrSeed"].as_i64().unwrap();
    let mut w = World {
        state,
        trace: Vec::new(),
        registrations: Vec::new(),
        on: HashMap::new(),
        dest: HashMap::new(),
        open: Vec::new(),
        buttons: Vec::new(),
        scripts: Vec::new(),
        pulses: Vec::new(),
        tlr: ThreadLocalRandom::new(seed),
    };
    let mut results = Vec::new();
    for op in case["ops"].as_array().unwrap() {
        w.trace.clear();
        let mut result = serde_json::Map::new();
        match step(&mut w, op) {
            Ok(v) => {
                result.insert("result".into(), v);
            }
            Err(Error::Null) => {
                result.insert("throws".into(), json!("Null"));
            }
            Err(e) => panic!("unexpected error in a replay: {e:?}"),
        }
        result.insert("trace".into(), json!(std::mem::take(&mut w.trace)));
        results.push(Value::Object(result));
    }
    json!(results)
}
