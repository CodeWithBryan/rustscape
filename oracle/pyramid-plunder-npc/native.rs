//! Replays fixtures/pyramid-plunder-npc over `world::plunder_npc` with a
//! recording host that answers as the oracle's adapters do
//! (oracle/pyramid-plunder-npc).
use rs09_server::world::drop_tables::random::{JavaSource, Source};
use rs09_server::world::plunder_npc::{self as pp, Attacker, Error, Host, Kind, Loc, Result};
use serde_json::{Value, json};

struct World {
    state: Value,
    trace: Vec<Value>,
    random: JavaSource,
    /// The NPC's `location` field.
    location: Option<Loc>,
    dialogue: Option<String>,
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
    fn flag(&self, tag: &str, key: &str) -> bool {
        let o = if tag == "npc" {
            &self.state["npc"]
        } else {
            &self.state["players"][tag]
        };
        o[key].as_bool() == Some(true)
    }
}

const STYLES: [&str; 3] = ["MELEE", "RANGE", "MAGIC"];

impl Host for World {
    /// A player's or another entity's tag.
    type P = String;
    /// The attacker ("npc") or the entity an op names.
    type N = String;
    type Style = Option<&'static str>;
    fn ticks(&mut self) -> Result<i32> {
        Ok(int(&self.state["ticks"]))
    }
    fn spawn_location(&mut self, player: &String, npc: &String) -> Result<Option<Loc>> {
        self.emit(json!(["spawn_location", player, npc]));
        let at = &self.state["spawn"];
        Ok(if at.is_null() { None } else { Some(loc(at)) })
    }
    fn set_location(&mut self, _: &String, at: Option<Loc>) -> Result<()> {
        self.location = at;
        Ok(())
    }
    fn npc_location(&mut self, _: &String) -> Result<Option<Loc>> {
        Ok(self.location)
    }
    fn player_location(&mut self, p: &String) -> Result<Loc> {
        Ok(loc(&self.state["players"][p.as_str()]["at"]))
    }
    fn init_super(&mut self, npc: &String) -> Result<()> {
        let at = self.location;
        self.emit(json!(["init_super", npc, at]));
        Ok(())
    }
    fn clear(&mut self, npc: &String) -> Result<()> {
        self.emit(json!(["clear", npc]));
        Ok(())
    }
    fn follow(&mut self, npc: &String, p: &String) -> Result<()> {
        // The anonymous MovementPulse's pulse() answers false.
        self.emit(json!(["follow", npc, p, "DUMB", "STANDARD", false]));
        Ok(())
    }
    fn face(&mut self, npc: &String, p: &String) -> Result<()> {
        self.emit(json!(["face", npc, p]));
        Ok(())
    }
    fn set_respawn(&mut self, npc: &String, value: bool) -> Result<()> {
        self.emit(json!(["set_respawn", npc, value]));
        Ok(())
    }
    fn combat_attack(&mut self, npc: &String, p: &String) -> Result<()> {
        self.emit(json!(["combat_attack", npc, p]));
        Ok(())
    }
    fn attack(&mut self, npc: &String, p: &String) -> Result<()> {
        self.emit(json!(["attack", npc, p]));
        Ok(())
    }
    fn is_attacking(&mut self, _: &String) -> Result<bool> {
        Ok(self.flag("npc", "attacking"))
    }
    fn send_chat(&mut self, npc: &String, text: &str) -> Result<()> {
        self.emit(json!(["chat", npc, text]));
        Ok(())
    }
    fn movement_locked(&mut self, _: &String) -> Result<bool> {
        Ok(self.flag("npc", "locked"))
    }
    fn dialogue_player(&mut self, _: &String) -> Result<Option<String>> {
        Ok(self.dialogue.clone())
    }
    fn clear_dialogue_player(&mut self, _: &String) -> Result<()> {
        self.dialogue = None;
        Ok(())
    }
    fn player_active(&mut self, p: &String) -> Result<bool> {
        Ok(self.flag(p, "active"))
    }
    fn has_chatbox(&mut self, p: &String) -> Result<bool> {
        Ok(self.flag(p, "chatbox"))
    }
    fn has_pulse_running(&mut self, _: &String) -> Result<bool> {
        Ok(self.flag("npc", "pulse"))
    }
    fn random(&mut self, bound: i32) -> Result<i32> {
        self.emit(json!(["random", bound]));
        if bound <= 0 {
            return Ok(0);
        }
        Ok(self.random.next_int(bound))
    }
    fn send_message(&mut self, p: &String, text: &str) -> Result<()> {
        self.emit(json!(["message", p, text]));
        Ok(())
    }
    fn super_attackable(
        &mut self,
        npc: &String,
        entity: &String,
        style: Option<&'static str>,
        message: bool,
    ) -> Result<bool> {
        self.emit(json!(["super_attackable", npc, entity, style, message]));
        Ok(self.flag("npc", "attackable"))
    }
    fn super_region_inactivity(&mut self, npc: &String) -> Result<()> {
        self.emit(json!(["super_region_inactivity", npc]));
        Ok(())
    }
    fn as_player(&mut self, entity: &String) -> Result<Option<String>> {
        Ok((entity != "other-npc" && entity != "npc").then(|| entity.clone()))
    }
    fn same(&self, a: &String, b: &String) -> bool {
        a == b
    }
}

fn op(w: &mut World, attacker: &mut Option<Attacker<String>>, op: &Value) -> Result<Value> {
    let npc = "npc".to_string();
    let kind = op["op"].as_str().unwrap();
    match kind {
        "spawn" => {
            let kind = if op["kind"] == "mummy" {
                Kind::Mummy
            } else {
                Kind::Swarm
            };
            // new X(player.location, player): the NPC is made at the player.
            let at = loc(&w.state["players"]["p"]["at"]);
            w.emit(json!(["new_npc", kind.id(), at]));
            w.location = Some(at);
            *attacker = Some(pp::spawn(w, &npc, kind, "p".into())?);
            Ok(Value::Null)
        }
        "tick" => {
            let a = attacker.clone().ok_or(Error::Null)?;
            pp::tick(w, &npc, &a)?;
            Ok(Value::Null)
        }
        "attackable" => {
            let a = attacker.clone().ok_or(Error::Null)?;
            let style = op["style"]
                .as_str()
                .map(|s| *STYLES.iter().find(|x| **x == s).unwrap());
            let by = op["by"].as_str().unwrap().to_string();
            let message = op["message"].as_bool().unwrap();
            Ok(json!(pp::attackable(w, &npc, &a, &by, style, message)?))
        }
        "multi" => {
            let a = attacker.clone().ok_or(Error::Null)?;
            let victim = op["victim"].as_str().unwrap().to_string();
            Ok(json!(pp::ignore_multi(w, &a, &victim)?))
        }
        "inactivity" => {
            pp::region_inactivity(w, &npc)?;
            Ok(Value::Null)
        }
        "set" => {
            for (k, v) in op["state"].as_object().unwrap() {
                w.state[k] = v.clone();
            }
            if let Some(d) = op.get("dialogue") {
                w.dialogue = d.as_str().map(str::to_string);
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
        location: None,
        dialogue: None,
    };
    let mut attacker = None;
    let mut out = Vec::new();
    for o in case["ops"].as_array().unwrap() {
        w.trace.clear();
        let mut result = serde_json::Map::new();
        match op(&mut w, &mut attacker, o) {
            Ok(v) => {
                result.insert("result".into(), v);
            }
            Err(Error::Null) => {
                result.insert("throws".into(), json!("Null"));
            }
            Err(e) => panic!("case {}: {e:?}", case["id"]),
        }
        result.insert("trace".into(), Value::Array(w.trace.clone()));
        if attacker.is_some() {
            result.insert("dialogue".into(), json!(w.dialogue));
            result.insert("location".into(), json!(w.location));
            // `quotes` is always null: timeUp never changes.
            result.insert("timeUp".into(), json!(false));
        }
        out.push(Value::Object(result));
    }
    Value::Array(out)
}
