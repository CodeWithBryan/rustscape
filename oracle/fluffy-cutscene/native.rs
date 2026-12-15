//! Native replay of the FluffyCutscene corpus.
//!
//! The case's declared state answers every query, exactly as the oracle's
//! recording world does, and every recorded call is logged in the same form;
//! each operation's result, log, the dialogue's stage and the interpreter's
//! dialogue must equal the original's.
use rs09_server::world::summoning::fluffy::{
    self, Arg, Camera, Error, Fields, Host, Loc, Pulse, Result, Shared,
};
use serde_json::{Map, Value, json};
use std::sync::{Arc, Mutex};

pub struct World {
    state: Map<String, Value>,
    trace: Vec<Value>,
    /// The interpreter's dialogue (a label).
    current: Option<String>,
    pulses: Vec<Pulse<World>>,
    /// The prototype exists; the instance's label and base.
    proto: bool,
    cutscene: Option<String>,
    base: Option<Loc>,
    region: Option<i32>,
    /// The case's dialogue: its stage and fields.
    dialogue: bool,
    stage: i32,
    fields: Shared<World>,
}

fn loc(v: &Value) -> Option<Loc> {
    let a = v.as_array()?;
    let n = |i: usize| a[i].as_i64().unwrap() as i32;
    Some([n(0), n(1), ((n(2) % 4) + 4) % 4])
}

impl World {
    fn emit(&mut self, row: Value) {
        self.trace.push(row);
    }
    fn number(&self, key: &str) -> i32 {
        self.state[key].as_i64().unwrap() as i32
    }
    fn held(&self, id: i32) -> i32 {
        self.state
            .get("held")
            .and_then(|h| h.get(id.to_string()))
            .and_then(Value::as_i64)
            .unwrap_or(0) as i32
    }
    fn base_from_state(&mut self) {
        self.base = self.state.get("base").and_then(loc);
    }
    fn familiar_held(&self) -> bool {
        self.state.get("familiar") == Some(&Value::Bool(true))
    }
}

fn label(v: Option<&String>) -> Value {
    v.map_or(Value::Null, |s| json!(s))
}

impl Host for World {
    type Node = String;
    type Cutscene = String;
    type Dialogue = String;

    fn cutscene_player(&mut self, c: &String) -> Result<Option<String>> {
        Ok((c == "cutscene").then(|| "player".to_owned()))
    }
    fn base(&mut self, c: &String) -> Result<Option<Loc>> {
        Ok(if c == "cutscene" { self.base } else { None })
    }
    fn dialogue_player(&mut self, _: &String) -> Result<Option<String>> {
        Ok(Some("player".into()))
    }
    fn fields(&mut self, _: &String) -> Result<Shared<Self>> {
        Ok(self.fields.clone())
    }
    fn stage(&mut self, _: &String) -> Result<i32> {
        Ok(self.stage)
    }
    fn set_stage(&mut self, _: &String, stage: i32) -> Result<()> {
        self.stage = stage;
        Ok(())
    }
    fn location(&mut self, _: &String) -> Result<Loc> {
        Ok(loc(&self.state["loc"]).unwrap())
    }
    fn dialogue_open(&mut self, _: &String, id: i32, c: &String) -> Result<bool> {
        self.emit(json!(["interpreterOpen", id, c]));
        Ok(self.state.get("opens") != Some(&Value::Bool(false)))
    }
    fn interpreter_dialogue(&mut self, _: &String) -> Result<Option<String>> {
        self.emit(json!(["getDialogue"]));
        Ok(self.current.clone())
    }
    fn set_interpreter_dialogue(&mut self, _: &String, d: &String) -> Result<()> {
        self.emit(json!(["setDialogue", d]));
        self.current = Some(d.clone());
        Ok(())
    }
    fn set_wolf_dialogue(&mut self, _: &String, d: Option<&String>) -> Result<()> {
        self.emit(json!(["setAttribute", "wolf-dial", label(d)]));
        Ok(())
    }
    fn set_in_cutscene(&mut self, _: &String, c: &String) -> Result<()> {
        self.emit(json!(["setAttribute", "in-cutscene", c]));
        Ok(())
    }
    fn remove_attribute(&mut self, _: &String, key: &str) -> Result<()> {
        self.emit(json!(["removeAttribute", key]));
        Ok(())
    }
    fn cutscene_end_base(&mut self, c: &String) -> Result<()> {
        self.emit(json!(["cutsceneEnd", c]));
        Ok(())
    }
    fn cutscene_stop(&mut self, c: &String, fade: bool) -> Result<()> {
        self.emit(json!(["cutsceneStop", c, fade]));
        Ok(())
    }
    fn create_region(&mut self, _: &String, id: i32) -> Result<i32> {
        self.emit(json!(["createRegion", id]));
        let region = self.number("regionId");
        self.region = Some(region);
        Ok(region)
    }
    fn set_region_base(&mut self, c: &String) -> Result<()> {
        self.emit(json!(["setRegionBase", c]));
        Ok(())
    }
    fn register_region(&mut self, c: &String, id: i32) -> Result<()> {
        self.emit(json!(["registerRegion", c, id]));
        Ok(())
    }
    fn define_dialogue(&mut self) -> Result<()> {
        self.emit(json!(["definePlugin", fluffy::DIALOGUE_CLASS]));
        Ok(())
    }
    fn lock(&mut self, e: &String) -> Result<()> {
        self.emit(json!(["lock", e]));
        Ok(())
    }
    fn unlock(&mut self, e: &String) -> Result<()> {
        self.emit(json!(["unlock", e]));
        Ok(())
    }
    fn lock_movement(&mut self, e: &String, ticks: i32) -> Result<()> {
        self.emit(json!(["lockMovement", e, ticks]));
        Ok(())
    }
    fn familiar_manager_dismiss(&mut self, _: &String) -> Result<()> {
        self.emit(json!(["managerDismiss"]));
        Ok(())
    }
    fn has_familiar(&mut self, _: &String) -> Result<bool> {
        self.emit(json!(["hasFamiliar"]));
        Ok(self.familiar_held())
    }
    fn familiar(&mut self, _: &String) -> Result<Option<String>> {
        self.emit(json!(["getFamiliar"]));
        Ok(self.familiar_held().then(|| "familiar".to_owned()))
    }
    fn familiar_dismiss(&mut self, f: &String) -> Result<()> {
        self.emit(json!(["familiarDismiss", f]));
        Ok(())
    }
    fn npc_create(&mut self, id: i32, l: Loc) -> Result<String> {
        self.emit(json!(["npcCreate", id, l[0], l[1], l[2]]));
        Ok(format!("npc:{id}"))
    }
    fn npc_init(&mut self, npc: &String) -> Result<()> {
        self.emit(json!(["npcInit", npc]));
        Ok(())
    }
    fn npc_clear(&mut self, npc: &String) -> Result<()> {
        self.emit(json!(["clear", npc]));
        Ok(())
    }
    fn face_temporary(&mut self, e: &String, t: &String, ticks: i32) -> Result<()> {
        self.emit(json!(["faceTemporary", e, t, ticks]));
        Ok(())
    }
    fn face(&mut self, e: &String, t: &String) -> Result<()> {
        self.emit(json!(["face", e, t]));
        Ok(())
    }
    fn face_location(&mut self, e: &String, l: Loc) -> Result<()> {
        self.emit(json!(["faceLocation", e, l[0], l[1], l[2]]));
        Ok(())
    }
    fn send_chat(&mut self, e: &String, text: &str) -> Result<()> {
        self.emit(json!(["chat", e, text]));
        Ok(())
    }
    fn graphics(&mut self, e: &String, id: i32) -> Result<()> {
        self.emit(json!(["graphics", e, id, 0, 0]));
        Ok(())
    }
    fn animate(&mut self, e: &String, id: i32) -> Result<()> {
        self.emit(json!(["animate", e, id, 0, "MID"]));
        Ok(())
    }
    fn walk(&mut self, mover: &String, l: Loc) -> Result<()> {
        self.emit(json!(["pathFind", mover, l[0], l[1], l[2]]));
        self.emit(json!(["pathWalk", mover]));
        Ok(())
    }
    fn projectile_magic(&mut self, s: &String, v: &String, p: [i32; 5]) -> Result<()> {
        self.emit(json!(["projectile", s, v, p[0], p[1], p[2], p[3], p[4]]));
        Ok(())
    }
    fn update_level(&mut self, _: &String, skill: i32, amount: i32, maximum: i32) -> Result<i32> {
        self.emit(json!(["updateLevel", skill, amount, maximum]));
        Ok(0)
    }
    fn inventory_remove(&mut self, _: &String, (id, amount): (i32, i32)) -> Result<bool> {
        let held = self.held(id);
        let all = held >= amount;
        if all {
            let h = self
                .state
                .entry("held")
                .or_insert_with(|| json!({}))
                .as_object_mut()
                .unwrap();
            h.insert(id.to_string(), json!(held - amount));
        }
        self.emit(json!(["remove", [[id, amount]], all]));
        Ok(all)
    }
    fn open_tab(&mut self, _: &String, id: i32) -> Result<()> {
        self.emit(json!(["openTab", id]));
        Ok(())
    }
    fn camera(
        &mut self,
        _: &String,
        kind: Camera,
        x: i32,
        y: i32,
        height: i32,
        speed: i32,
        zoom: i32,
    ) -> Result<()> {
        self.emit(json!([
            "camera",
            "CameraViewPacket",
            kind.name(),
            x,
            y,
            height,
            speed,
            zoom
        ]));
        Ok(())
    }
    fn minimap_state(&mut self, _: &String, state: i32) -> Result<()> {
        self.emit(json!(["minimap", "MinimapState", state]));
        Ok(())
    }
    fn quest_stage(&mut self, _: &String) -> Result<i32> {
        self.emit(json!(["questStage"]));
        Ok(self.number("stage"))
    }
    fn set_quest_stage(&mut self, _: &String, stage: i32) -> Result<()> {
        self.emit(json!(["setQuestStage", stage]));
        self.state.insert("stage".into(), json!(stage));
        Ok(())
    }
    fn player_dialogue(&mut self, _: &String, lines: &[&str]) -> Result<()> {
        self.emit(json!(["sendDialogues", "player", null, lines]));
        Ok(())
    }
    fn send_dialogue(&mut self, _: &String, lines: &[&str]) -> Result<()> {
        self.emit(json!(["sendDialogue", lines]));
        Ok(())
    }
    fn close(&mut self, d: &String) -> Result<()> {
        self.emit(json!(["dialogueClose", d]));
        Ok(())
    }
    fn end_base(&mut self, d: &String) -> Result<()> {
        self.emit(json!(["dialogueEnd", d]));
        Ok(())
    }
    fn submit(
        &mut self,
        delay: i32,
        checks: Option<Vec<Option<String>>>,
        pulse: Pulse<Self>,
    ) -> Result<()> {
        let checks = checks.map_or(Value::Null, |c| {
            Value::Array(c.iter().map(|n| label(n.as_ref())).collect())
        });
        self.emit(json!([
            "submit",
            pulse.kind.class_name(),
            delay,
            checks,
            self.pulses.len()
        ]));
        self.pulses.push(pulse);
        Ok(())
    }
}

fn failure(e: Error) -> Value {
    json!(match e {
        Error::Null => "Null".to_owned(),
        Error::ClassCast => "Cast".to_owned(),
        Error::Index => "Index".to_owned(),
        Error::Binding(text) => text,
    })
}

fn step(w: &mut World, op: &Value) -> Result<Value> {
    let cutscene = |w: &World| w.cutscene.clone().ok_or(Error::Null);
    let header = || json!([fluffy::NAME, fluffy::CLASS]);
    Ok(match op["op"].as_str().unwrap() {
        "proto" => {
            w.proto = true;
            header()
        }
        "register" => {
            fluffy::register(w)?;
            Value::Null
        }
        "instance" => {
            w.cutscene = Some("cutscene".into());
            w.base_from_state();
            header()
        }
        "configure" => {
            let c = cutscene(w)?;
            fluffy::configure(w, &c)?;
            w.region.map_or(Value::Null, |r| json!(r))
        }
        "open" => {
            let c = cutscene(w)?;
            fluffy::open(w, &c)?;
            Value::Null
        }
        "end" => {
            let c = cutscene(w)?;
            fluffy::end(w, &c)?;
            Value::Null
        }
        "spawn" => {
            cutscene(w)?;
            fluffy::spawn_location().map_or(Value::Null, |l| json!(l))
        }
        "startLoc" => {
            let c = cutscene(w)?;
            json!(fluffy::start_location(w, &c)?)
        }
        "dialogue" => {
            w.dialogue = true;
            w.stage = 0;
            w.fields = Arc::new(Mutex::new(Fields::default()));
            json!([fluffy::DIALOGUE])
        }
        "current" => {
            w.current = (op["set"] == json!(true)).then(|| "dialogue".to_owned());
            Value::Null
        }
        "dOpen" => {
            let args = match op["arg"].as_str().unwrap() {
                "none" => vec![],
                "other" => vec![Arg::Other],
                _ => vec![Arg::Cutscene(cutscene(w)?)],
            };
            json!(fluffy::dialogue_open(w, &"dialogue".to_owned(), &args)?)
        }
        "handle" => json!(fluffy::handle(w, &"dialogue".to_owned())?),
        "stage" => {
            w.stage = op["stage"].as_i64().unwrap() as i32;
            Value::Null
        }
        "pulse" => {
            let n = op["n"].as_u64().unwrap() as usize;
            if n >= w.pulses.len() {
                json!("no pulse")
            } else {
                let mut p = w.pulses[n].clone();
                let done = fluffy::pulse(w, &mut p);
                w.pulses[n].counter = p.counter;
                json!(done?)
            }
        }
        "dEnd" => {
            fluffy::dialogue_end(w, &"dialogue".to_owned())?;
            Value::Null
        }
        "set" => {
            for (k, v) in op["state"].as_object().unwrap() {
                w.state.insert(k.clone(), v.clone());
            }
            if op["state"].get("base").is_some() {
                w.base_from_state();
            }
            Value::Null
        }
        other => panic!("{other}"),
    })
}

pub fn replay(case: &Value) -> Value {
    let mut w = World {
        state: case["state"].as_object().unwrap().clone(),
        trace: vec![],
        current: None,
        pulses: vec![],
        proto: false,
        cutscene: None,
        base: None,
        region: None,
        dialogue: false,
        stage: 0,
        fields: Arc::new(Mutex::new(Fields::default())),
    };
    let mut out = vec![];
    for op in case["ops"].as_array().unwrap() {
        w.trace.clear();
        let mut result = Map::new();
        match step(&mut w, op) {
            Ok(v) => {
                result.insert("result".into(), v);
            }
            Err(e) => {
                result.insert("throws".into(), failure(e));
            }
        }
        result.insert("trace".into(), Value::Array(std::mem::take(&mut w.trace)));
        result.insert(
            "stage".into(),
            if w.dialogue {
                json!(w.stage)
            } else {
                Value::Null
            },
        );
        result.insert("current".into(), label(w.current.as_ref()));
        out.push(Value::Object(result));
    }
    let _ = w.proto;
    Value::Array(out)
}
