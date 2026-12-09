//! The native side of the brewing corpus: replays one case's operations
//! over `world::brewing` with a recording host that answers from the case's
//! declared state, as the oracle's adapters do (oracle/brewing).
use rs09_server::definitions::item_config::json::{self as java_json, Json};
use rs09_server::scripts::Strength;
use rs09_server::world::brewing::{self as b, Actions, Brewing, Handler, Held, Host, Loc, Result};
use serde_json::{Value, json};
use std::collections::HashMap;

struct World<'a> {
    state: &'a Value,
    trace: Vec<Value>,
    now: i64,
    rolled: usize,
    varbits: HashMap<i32, i32>,
    inventory: HashMap<i32, i32>,
    attributes: HashMap<String, bool>,
    scripts: Vec<b::Script>,
    keldas: usize,
}

fn strength(s: Strength) -> &'static str {
    match s {
        Strength::Weak => "WEAK",
        Strength::Normal => "NORMAL",
        Strength::Strong => "STRONG",
        Strength::Soft => "SOFT",
    }
}

fn map(v: &Value) -> HashMap<i32, i32> {
    v.as_object()
        .unwrap()
        .iter()
        .map(|(k, v)| (k.parse().unwrap(), v.as_i64().unwrap() as i32))
        .collect()
}

fn strip(key: &str) -> String {
    key.replace("/save:", "")
}

impl World<'_> {
    fn emit(&mut self, row: Value) {
        self.trace.push(row);
    }
    fn at(&self) -> Loc {
        let a = self.state["at"].as_array().unwrap();
        [0, 1, 2].map(|i| a[i].as_i64().unwrap() as i32)
    }
    fn held(&self, id: i32) -> i32 {
        self.inventory.get(&id).copied().unwrap_or(0)
    }
}

impl Host for World<'_> {
    fn varbit(&mut self, id: i32) -> Result<i32> {
        self.emit(json!(["getVarbit", id]));
        Ok(self.varbits.get(&id).copied().unwrap_or(0))
    }
    fn set_varbit(&mut self, id: i32, value: i32, save: bool) -> Result<()> {
        self.emit(json!(["setVarbit", id, value, save]));
        self.varbits.insert(id, value);
        Ok(())
    }
    fn message(&mut self, text: &str) -> Result<()> {
        self.emit(json!(["message", text]));
        Ok(())
    }
    fn now(&mut self) -> Result<i64> {
        self.emit(json!(["now"]));
        Ok(self.now)
    }
    fn random(&mut self, bound: i32) -> Result<i32> {
        self.emit(json!(["random", bound]));
        if bound <= 0 {
            return Ok(0);
        }
        let rolls = self.state["rolls"].as_array().unwrap();
        if self.rolled >= rolls.len() {
            return Ok(1);
        }
        self.rolled += 1;
        Ok(rolls[self.rolled - 1].as_i64().unwrap() as i32)
    }
}

impl Actions for World<'_> {
    fn region(&mut self) -> Result<i32> {
        let [x, y, _] = self.at();
        Ok(((x >> 6) << 8) | (y >> 6))
    }
    fn location(&mut self) -> Result<Loc> {
        Ok(self.at())
    }
    fn dialogue(&mut self, text: &str) -> Result<()> {
        self.emit(json!(["dialogue", text]));
        Ok(())
    }
    fn remove_item(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["removeItem", id, amount, "INVENTORY"]));
        let have = self.held(id);
        if have < amount {
            return Ok(false);
        }
        self.inventory.insert(id, have - amount);
        Ok(true)
    }
    fn add_item(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["addItem", id, amount, "INVENTORY"]));
        if self.state["full"] == json!(true) {
            return Ok(false);
        }
        let have = self.held(id);
        self.inventory.insert(id, have + amount);
        Ok(true)
    }
    fn in_inventory(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["inInventory", id, amount]));
        Ok(self.held(id) >= amount)
    }
    fn dyn_level(&mut self, skill: i32) -> Result<i32> {
        self.emit(json!(["dynLevel", skill]));
        Ok(self.state["cooking"].as_i64().unwrap() as i32)
    }
    fn item_name(&mut self, id: i32) -> Result<String> {
        Ok(self.state["names"][id.to_string()]
            .as_str()
            .unwrap_or("null")
            .to_string())
    }
    fn animation_duration(&mut self, id: i32) -> Result<i32> {
        Ok(self.state["durations"][id.to_string()]
            .as_i64()
            .map_or(1, |v| v as i32))
    }
    fn animate(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["animate", id, false]));
        Ok(())
    }
    fn lock(&mut self, ticks: i32) -> Result<()> {
        self.emit(json!(["lock", ticks]));
        Ok(())
    }
    fn unlock(&mut self) -> Result<()> {
        self.emit(json!(["unlock"]));
        Ok(())
    }
    fn stop_walk(&mut self) -> Result<()> {
        self.emit(json!(["stopWalk"]));
        Ok(())
    }
    fn reward_xp(&mut self, skill: i32, xp: f64) -> Result<()> {
        self.emit(json!([
            "rewardXP",
            skill,
            format!("d:{:016x}", xp.to_bits())
        ]));
        Ok(())
    }
    fn queue_script(&mut self, delay: i32, s: Strength, script: b::Script) -> Result<()> {
        self.emit(json!(["queueScript", delay, strength(s), false]));
        self.scripts.push(script);
        Ok(())
    }
    fn delay_script(&mut self, ticks: i32) -> Result<bool> {
        self.emit(json!(["delayScript", ticks]));
        Ok(false)
    }
    fn stop_executing(&mut self) -> Result<bool> {
        self.emit(json!(["stopExecuting"]));
        Ok(true)
    }
    fn start_growth(&mut self, timer: &mut Brewing) -> Result<()> {
        self.emit(json!(["startTimer", "BrewGrowth"]));
        self.emit(json!(["registerTimer", b::GROWTH_IDENTIFIER]));
        timer.on_register(self)
    }
    fn register_kelda(&mut self) -> Result<()> {
        self.emit(json!(["registerTimer", b::KELDA_IDENTIFIER]));
        self.keldas += 1;
        Ok(())
    }
    fn attribute(&mut self, key: &str) -> Result<bool> {
        self.emit(json!(["getAttribute", key, false]));
        Ok(self.attributes.get(&strip(key)).copied().unwrap_or(false))
    }
    fn set_attribute(&mut self, key: &str) -> Result<()> {
        self.emit(json!(["setAttribute", key, true]));
        self.attributes.insert(strip(key), true);
        Ok(())
    }
    fn remove_attribute(&mut self, key: &str) -> Result<()> {
        self.emit(json!(["removeAttribute", key]));
        self.attributes.remove(&strip(key));
        Ok(())
    }
    fn force_walk(&mut self, dest: Loc, kind: &str) -> Result<()> {
        self.emit(json!(["forceWalk", dest, kind]));
        Ok(())
    }
    fn face(&mut self, at: Loc) -> Result<()> {
        self.emit(json!(["face", at, -1]));
        Ok(())
    }
    fn force_move(&mut self, start: Loc, dest: Loc, sa: i32, da: i32, anim: i32) -> Result<()> {
        self.emit(json!(["forceMove", start, dest, sa, da, true, anim, true]));
        Ok(())
    }
    fn send_graphics(&mut self, id: i32, at: Loc) -> Result<()> {
        self.emit(json!(["graphics", id, at]));
        Ok(())
    }
    fn scenery(&mut self, at: Loc) -> Result<Option<i32>> {
        self.emit(json!(["getScenery", at]));
        let key = format!("{},{},{}", at[0], at[1], at[2]);
        Ok(self.state["scenery"][key].as_i64().map(|v| v as i32))
    }
    fn replace_scenery(&mut self, id: i32, at: Loc, with: i32, ticks: i32) -> Result<()> {
        self.emit(json!(["replaceScenery", id, at, with, ticks, true]));
        Ok(())
    }
    fn replace_slot(&mut self, slot: i32, with: i32, old: i32) -> Result<()> {
        self.emit(json!(["replaceSlot", slot, with, old, "INVENTORY"]));
        Ok(())
    }
    fn play_audio(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["audio", id, 0, 1, true, 8]));
        Ok(())
    }
}

fn failure(e: b::Error) -> Value {
    json!(match e {
        b::Error::Null => "Null",
        b::Error::Cast => "Cast",
        b::Error::Number => "Number",
        b::Error::Index => "Index",
        b::Error::NoSuchElement => "NoSuchElement",
        b::Error::Binding(m) => panic!("binding {m}"),
    })
}

fn int(v: &Value) -> i32 {
    v.as_i64().unwrap() as i32
}

fn loc(v: &Value) -> Loc {
    let a = v.as_array().unwrap();
    [int(&a[0]), int(&a[1]), int(&a[2])]
}

fn held(v: &Value) -> Held {
    Held {
        id: int(&v[0]),
        slot: int(&v[1]),
    }
}

/// The registrations of one listener as the adapter records them, with
/// the handlers kept under their keys.
fn define(w: &mut World, handlers: &mut HashMap<String, Handler>, which: &[Handler]) {
    for &h in which {
        let targets = h.targets();
        match h.used() {
            Some(used) => {
                let kind = if h.array() { "useWithArray" } else { "useWith" };
                w.emit(json!(["listen", kind, used, 1, targets]));
                for u in &used {
                    for t in &targets {
                        handlers.insert(format!("use:{u}:{t}"), h);
                    }
                }
            }
            None => {
                let option = h.option().unwrap();
                w.emit(json!(["listen", "on", targets, 1, [option]]));
                for t in &targets {
                    handlers.insert(format!("on:{t}:{}", option.to_lowercase()), h);
                }
            }
        }
    }
}

fn step(
    w: &mut World,
    slot: &mut Option<Brewing>,
    handlers: &mut HashMap<String, Handler>,
    op: &Value,
) -> Result<Value> {
    match op["op"].as_str().unwrap() {
        "define" => {
            let which = if op["which"] == json!("mush") {
                Handler::mush()
            } else {
                Handler::brewing()
            };
            define(w, handlers, which);
            Ok(Value::Null)
        }
        "use" => {
            let (used, with) = (int(&op["used"]), int(&op["with"]));
            let Some(&h) = handlers.get(&format!("use:{used}:{with}")) else {
                return Ok(json!("none"));
            };
            let at = if op.get("at").is_some() {
                loc(&op["at"])
            } else {
                w.at()
            };
            Ok(json!(b::handle(w, slot, h, used, with, at)?))
        }
        "interact" => {
            let id = int(&op["id"]);
            let option = op["option"].as_str().unwrap().to_lowercase();
            let Some(&h) = handlers.get(&format!("on:{id}:{option}")) else {
                return Ok(json!("none"));
            };
            let at = w.at();
            Ok(json!(b::handle(w, slot, h, -1, id, at)?))
        }
        "script" => {
            let index = op["index"].as_u64().unwrap() as usize;
            let Some(&script) = w.scripts.get(index) else {
                return Ok(json!("none"));
            };
            Ok(json!(b::run_script(w, slot, script, int(&op["stage"]))?))
        }
        "run" => match slot.as_mut() {
            None => Ok(json!("none")),
            Some(t) => Ok(json!(t.run(w)?)),
        },
        "kelda" => {
            if (op["index"].as_u64().unwrap() as usize) < w.keldas {
                Ok(json!(b::kelda_run(w)?))
            } else {
                Ok(json!("none"))
            }
        }
        "save" => match slot.as_ref() {
            None => Ok(json!("none")),
            Some(t) => {
                let mut root = Json::object();
                t.save(&mut root)?;
                Ok(json!(root.text()))
            }
        },
        "login" => {
            let root = java_json::parse(op["root"].as_str().unwrap()).unwrap();
            let mut timer = Brewing::default();
            timer.parse(w, &root)?;
            w.emit(json!(["registerTimer", b::GROWTH_IDENTIFIER]));
            timer.on_register(w)?;
            if slot.is_none() {
                *slot = Some(timer);
            }
            Ok(Value::Null)
        }
        "state" => match slot.as_ref() {
            None => Ok(json!("none")),
            Some(t) => Ok(Value::Array(
                t.vats
                    .values()
                    .map(|v| {
                        json!([
                            v.stage.name(),
                            v.the_stuff,
                            v.next_brew,
                            v.item.map(|i| i.name())
                        ])
                    })
                    .collect(),
            )),
        },
        "brew" => {
            let f = op["force"].as_array().unwrap();
            let force = [0, 1, 2, 3].map(|i| f[i].as_bool().unwrap());
            b::command_brew(w, slot, force)?;
            Ok(Value::Null)
        }
        "hold" => {
            w.inventory.insert(int(&op["id"]), int(&op["amount"]));
            Ok(Value::Null)
        }
        "varbit" => {
            w.varbits.insert(int(&op["id"]), int(&op["value"]));
            Ok(Value::Null)
        }
        "time" => {
            w.now = op["now"].as_i64().unwrap();
            Ok(Value::Null)
        }
        "kegs" => {
            let ids: Vec<Value> = op["ids"]
                .as_array()
                .unwrap()
                .iter()
                .map(|id| {
                    let k = int(id);
                    json!([k, b::is_keg(k), b::get_keg(k).map(|(d, _)| d.name())])
                })
                .collect();
            Ok(json!({"all": b::all_keg_ids(), "ids": ids}))
        }
        "combine" => Ok(json!(b::combine_kegs(
            w,
            held(&op["used"]),
            held(&op["with"])
        )?)),
        "pour" => Ok(json!(b::pour_into_glass(
            w,
            held(&op["glass"]),
            held(&op["keg"])
        )?)),
        other => panic!("unknown op {other}"),
    }
}

/// One case's results, shaped as the oracle's `expected`.
pub fn replay(case: &Value) -> Value {
    let state = &case["state"];
    let mut w = World {
        state,
        trace: Vec::new(),
        now: state["now"].as_i64().unwrap(),
        rolled: 0,
        varbits: map(&state["varbits"]),
        inventory: map(&state["inventory"]),
        attributes: state["attributes"]
            .as_object()
            .unwrap()
            .iter()
            .map(|(k, v)| (k.clone(), v.as_bool().unwrap()))
            .collect(),
        scripts: Vec::new(),
        keldas: 0,
    };
    let mut slot = None;
    let mut handlers = HashMap::new();
    let mut out = Vec::new();
    for op in case["ops"].as_array().unwrap() {
        w.trace.clear();
        let mut result = serde_json::Map::new();
        match step(&mut w, &mut slot, &mut handlers, op) {
            Ok(v) => {
                result.insert("result".into(), v);
            }
            Err(e) => {
                result.insert("throws".into(), failure(e));
            }
        }
        result.insert("trace".into(), Value::Array(std::mem::take(&mut w.trace)));
        out.push(Value::Object(result));
    }
    Value::Array(out)
}
