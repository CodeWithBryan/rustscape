//! Replays fixtures/ancient-cavern over `world::ancient_cavern` with a
//! recording host that answers as the oracle's adapters do
//! (oracle/ancient-cavern).
use rs09_server::world::ancient_cavern::{self as ac, Error, Host, Loc, Pulse, Result};
use rs09_server::world::drop_tables::random::{JavaSource, Source};
use serde_json::{Value, json};

type Obj = (i32, Loc);

struct World {
    state: Value,
    trace: Vec<Value>,
    random: JavaSource,
    pulses: Vec<Pulse<Obj, String>>,
    /// The warning file's whirlpool and stage.
    file: Option<(Obj, i32)>,
    /// The last overlay opened: guarded by the log ride's close event.
    overlay: Option<bool>,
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
    fn attrs(&mut self) -> &mut serde_json::Map<String, Value> {
        if !self.state["attrs"].is_object() {
            self.state["attrs"] = json!({});
        }
        self.state["attrs"].as_object_mut().unwrap()
    }
    fn attr(&mut self, p: &str, key: &str, default: Value) -> Value {
        self.emit(json!(["get_attribute", p, key, default]));
        self.attrs().get(key).cloned().unwrap_or(default)
    }
}

impl Host for World {
    type P = String;
    type O = Obj;
    type N = String;
    fn attribute_int(&mut self, p: &String, key: &str, default: i32) -> Result<i32> {
        let v = self.attr(p, key, json!(default));
        Ok(int(&v))
    }
    fn attribute_bool(&mut self, p: &String, key: &str, default: bool) -> Result<bool> {
        let v = self.attr(p, key, json!(default));
        Ok(v.as_bool().unwrap())
    }
    fn set_attribute_bool(&mut self, p: &String, key: &str, value: bool) -> Result<()> {
        self.attrs().insert(key.into(), json!(value));
        self.emit(json!(["set_attribute", p, key, value]));
        Ok(())
    }
    fn remove_attribute(&mut self, p: &String, key: &str) -> Result<()> {
        self.attrs().remove(key);
        self.emit(json!(["remove_attribute", p, key]));
        Ok(())
    }
    fn lifepoints(&mut self, _: &String) -> Result<i32> {
        Ok(int(&self.state["hp"]))
    }
    fn has_familiar(&mut self, _: &String) -> Result<bool> {
        Ok(self.state["familiar"] == json!(true))
    }
    fn send_message(&mut self, p: &String, text: &str) -> Result<()> {
        self.emit(json!(["message", p, text]));
        Ok(())
    }
    fn send_messages(&mut self, p: &String, lines: &[&str]) -> Result<()> {
        self.emit(json!(["messages", p, lines]));
        Ok(())
    }
    fn open_warning(&mut self, p: &String, whirlpool: &Obj) -> Result<()> {
        self.file = Some((*whirlpool, 0));
        self.emit(json!(["open_dialogue", p, ac::WARNING_CLASS]));
        Ok(())
    }
    fn lock(&mut self, p: &String, ticks: i32) -> Result<()> {
        self.emit(json!(["entity_lock", p, ticks]));
        Ok(())
    }
    fn unlock(&mut self, p: &String) -> Result<()> {
        self.emit(json!(["entity_unlock", p]));
        Ok(())
    }
    fn location(&mut self, _: &String) -> Result<Loc> {
        Ok(loc(&self.state["at"]))
    }
    fn force_walk(
        &mut self,
        p: &String,
        start: Loc,
        end: Loc,
        animation: i32,
        speed: i32,
        experience: f64,
    ) -> Result<()> {
        self.emit(json!([
            "force_walk",
            p,
            -1,
            start,
            end,
            animation,
            speed,
            experience,
            null
        ]));
        Ok(())
    }
    fn submit(&mut self, _: &String, pulse: Pulse<Obj, String>) -> Result<()> {
        let k = format!("k{}", self.pulses.len());
        self.emit(json!(["submit", pulse.class(), pulse.delay(), k]));
        self.pulses.push(pulse);
        Ok(())
    }
    fn open_overlay(&mut self, p: &String, id: i32, guarded: bool) -> Result<()> {
        self.overlay = Some(guarded);
        self.emit(json!(["open_overlay", p, id, guarded]));
        Ok(())
    }
    fn close_interface(&mut self, p: &String) -> Result<()> {
        self.emit(json!(["close", p]));
        Ok(())
    }
    fn close_overlay(&mut self, p: &String) -> Result<()> {
        self.emit(json!(["close_overlay", p]));
        Ok(())
    }
    fn reset_animator(&mut self, p: &String) -> Result<()> {
        self.emit(json!(["animator_reset", p]));
        Ok(())
    }
    fn teleport(&mut self, p: &String, at: Loc) -> Result<()> {
        self.emit(json!(["teleport", p, at]));
        Ok(())
    }
    fn manual_hit(&mut self, p: &String, amount: i32) -> Result<()> {
        self.emit(json!(["manual_hit", p, p, amount, "NORMAL"]));
        Ok(())
    }
    fn disable_impacts(&mut self, p: &String, ticks: i32) -> Result<()> {
        self.emit(json!(["disable_impacts", p, ticks]));
        Ok(())
    }
    fn minimap_state(&mut self, p: &String, state: i32) -> Result<()> {
        self.emit(json!(["minimap_state", p, state]));
        Ok(())
    }
    fn remove_tabs(&mut self, p: &String, tabs: &[i32]) -> Result<()> {
        self.emit(json!(["remove_tabs", p, tabs]));
        Ok(())
    }
    fn restore_tabs(&mut self, p: &String) -> Result<()> {
        self.emit(json!(["restore_tabs", p]));
        Ok(())
    }
    fn free_slots(&mut self, _: &String) -> Result<i32> {
        Ok(int(&self.state["free"]))
    }
    fn random(&mut self, bound: i32) -> Result<i32> {
        self.emit(json!(["random", bound]));
        if bound <= 0 {
            return Ok(0);
        }
        Ok(self.random.next_int(bound))
    }
    fn add_item_or_drop(&mut self, p: &String, id: i32, amount: i32) -> Result<()> {
        self.emit(json!(["add_item_or_drop", p, id, amount]));
        Ok(())
    }
    fn object_location(&mut self, object: &Obj) -> Result<Loc> {
        Ok(object.1)
    }
    fn npc_create(&mut self, id: i32, at: Loc) -> Result<String> {
        self.emit(json!(["npc_create", id, at]));
        Ok("npc".into())
    }
    fn npc_init(&mut self, npc: &String) -> Result<()> {
        self.emit(json!(["npc_init", npc]));
        Ok(())
    }
    fn npc_set_respawn(&mut self, npc: &String, value: bool) -> Result<()> {
        self.emit(json!(["npc_respawn", npc, value]));
        Ok(())
    }
    fn npc_attack(&mut self, npc: &String, p: &String) -> Result<()> {
        self.emit(json!(["combat_attack", npc, p]));
        Ok(())
    }
    fn npc_active(&mut self, _: &String) -> Result<bool> {
        Ok(self.state["npc_active"] == json!(true))
    }
    fn npc_clear(&mut self, npc: &String) -> Result<()> {
        self.emit(json!(["npc_clear", npc]));
        Ok(())
    }
    fn scenery_remove(&mut self, object: &Obj) -> Result<()> {
        self.emit(json!(["scenery_remove", object.0, object.1]));
        Ok(())
    }
    fn scenery_add(&mut self, object: &Obj) -> Result<()> {
        self.emit(json!(["scenery_add", object.0, object.1]));
        Ok(())
    }
    fn dialogue_lines(&mut self, p: &String, lines: &[&str]) -> Result<()> {
        self.emit(json!(["dialogue_lines", p, lines]));
        Ok(())
    }
    fn dialogue_options(&mut self, p: &String, title: &str, options: &[&str]) -> Result<()> {
        self.emit(json!(["dialogue_options", p, title, options]));
        Ok(())
    }
    fn end(&mut self, p: &String) -> Result<()> {
        self.emit(json!(["end", p]));
        Ok(())
    }
}

fn obj(op: &Value) -> Obj {
    (int(&op["id"]), loc(&op["at"]))
}

fn op(w: &mut World, init: &mut bool, op: &Value) -> Result<Value> {
    let p = "p".to_string();
    match op["op"].as_str().unwrap() {
        "init" => {
            // The zone's constructor, ZoneBuilder.configure (register), then
            // the handler's definePlugin and its key.
            w.emit(json!(["zone", ac::ZONE_NAME, true, ac::ZONE_RESTRICTIONS]));
            w.emit(json!(["zone_configure", ac::ZONE_NAME]));
            let [a, b, c, d] = ac::ZONE_BORDERS;
            w.emit(json!(["zone_register", a, b, c, d]));
            w.emit(json!(["define_plugin", ac::HANDLER_CLASS]));
            w.emit(json!([
                "handler",
                ac::WHIRLPOOL,
                ac::DIVE_KEY,
                ac::HANDLER_CLASS
            ]));
            *init = true;
            Ok(Value::Null)
        }
        "dive" => {
            if !*init {
                return Ok(json!("unregistered"));
            }
            Ok(json!(ac::dive(w, &p, &obj(op))?))
        }
        "dest" => {
            if !*init {
                return Ok(json!("unregistered"));
            }
            let at = w.location(&p)?;
            Ok(json!(ac::destination(at[0])))
        }
        "interact" => {
            let target = obj(op);
            match ac::interact(w, &p, target.0, &target)? {
                Some(answer) => Ok(json!(answer)),
                None => {
                    w.emit(json!(["super_interact", target.0]));
                    Ok(json!(false))
                }
            }
        }
        "pulse" => {
            let k = int(&op["k"]) as usize;
            if k >= w.pulses.len() {
                return Ok(json!("no pulse"));
            }
            let mut pulse = w.pulses[k].clone();
            let done = ac::pulse(w, &p, &mut pulse)?;
            w.pulses[k] = pulse;
            Ok(json!(done))
        }
        "file" => {
            let Some((whirlpool, mut stage)) = w.file else {
                return Ok(json!("no file"));
            };
            ac::warning(w, &p, &whirlpool, &mut stage, int(&op["button"]))?;
            if let Some(file) = w.file.as_mut() {
                // A confirm's dive may open no new file: the same one.
                if file.0 == whirlpool {
                    file.1 = stage;
                }
            }
            Ok(json!(stage))
        }
        "close_overlay_event" => match w.overlay {
            Some(true) => Ok(json!(ac::overlay_closes(w, &p)?)),
            _ => Ok(json!("no close event")),
        },
        "set" => {
            for (k, v) in op["state"].as_object().unwrap() {
                w.state[k] = v.clone();
            }
            Ok(Value::Null)
        }
        other => panic!("unknown op {other}"),
    }
}

pub fn replay(case: &Value) -> Value {
    let state = case["state"].clone();
    let seed = state["seed"].as_i64().unwrap();
    let mut w = World {
        state,
        trace: Vec::new(),
        random: JavaSource::new(seed, 0, 0),
        pulses: Vec::new(),
        file: None,
        overlay: None,
    };
    let mut init = false;
    let mut out = Vec::new();
    for o in case["ops"].as_array().unwrap() {
        w.trace.clear();
        let mut result = serde_json::Map::new();
        match op(&mut w, &mut init, o) {
            Ok(v) => {
                result.insert("result".into(), v);
            }
            Err(Error::Null) => {
                result.insert("throws".into(), json!("Null"));
            }
            Err(e) => panic!("case {}: {e:?}", case["id"]),
        }
        result.insert("trace".into(), Value::Array(w.trace.clone()));
        out.push(Value::Object(result));
    }
    Value::Array(out)
}
