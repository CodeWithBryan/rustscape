//! Native replay of the DragonSlayerCutscene corpus.
//!
//! The case's declared state answers every query, exactly as the oracle's
//! recording world does, and every recorded call is logged in the same form;
//! each operation's result, log, the dialogue's stage and the sources' own
//! fields must equal the original's.
use rs09_server::world::dragon_slayer::cutscene::{
    self as ds, Arg, Bob, Error, Fields, Host, Loc, Pulse, Result, Shared, SharedBob, View,
};
use serde_json::{Map, Value, json};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

pub struct World {
    state: Map<String, Value>,
    trace: Vec<Value>,
    pulses: Vec<Pulse<World>>,
    proto: bool,
    /// The instance: its base, region, NPC list and bobbing pulse.
    cutscene: bool,
    base: Option<Loc>,
    region: Option<i32>,
    npcs: Vec<String>,
    bob: SharedBob<String>,
    /// Where each NPC stands, by label.
    locations: HashMap<String, Loc>,
    /// The case's dialogue: its stage, npc and fields.
    dialogue: bool,
    stage: i32,
    npc: Option<String>,
    fields: Shared<World>,
}

fn loc(v: &Value) -> Option<Loc> {
    let a = v.as_array()?;
    let n = |i: usize| a[i].as_i64().unwrap() as i32;
    Some([n(0), n(1), ((n(2) % 4) + 4) % 4])
}
fn label(v: Option<&String>) -> Value {
    v.map_or(Value::Null, |s| json!(s))
}
fn lines(l: &[&str]) -> Value {
    json!(l)
}

impl World {
    fn emit(&mut self, row: Value) {
        self.trace.push(row);
    }
    fn number(&self, key: &str) -> i32 {
        self.state[key].as_i64().unwrap() as i32
    }
    fn base_from_state(&mut self) {
        self.base = self.state.get("base").and_then(loc);
    }
    fn view(&self) -> Value {
        let mut v = Map::new();
        if self.cutscene {
            let b = self.bob.lock().unwrap();
            let camera = |c: &Option<ds::Context<String>>| {
                c.as_ref().map_or(Value::Null, |c| {
                    let w = c.view;
                    json!([w.kind.name(), w.x, w.y, w.height, w.speed, w.zoom])
                })
            };
            v.insert(
                "bob".into(),
                json!([
                    b.running,
                    b.alternate,
                    b.counter,
                    camera(&b.position),
                    camera(&b.rotation)
                ]),
            );
            v.insert("npcs".into(), json!(self.npcs));
        }
        if self.dialogue {
            let f = self.fields.lock().unwrap();
            v.insert("fires".into(), json!(f.fires));
            v.insert("finished".into(), json!(f.finished));
            v.insert("quest".into(), json!(f.quest));
            v.insert("cutscene".into(), label(f.cutscene.as_ref()));
            v.insert("npc".into(), label(self.npc.as_ref()));
        }
        Value::Object(v)
    }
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
    fn npcs(&mut self, _: &String) -> Result<Vec<String>> {
        Ok(self.npcs.clone())
    }
    fn npcs_add(&mut self, _: &String, npc: &String) -> Result<()> {
        self.npcs.push(npc.clone());
        Ok(())
    }
    fn bob(&mut self, _: &String) -> Result<SharedBob<String>> {
        Ok(self.bob.clone())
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
    fn dialogue_npc(&mut self, _: &String) -> Result<Option<String>> {
        Ok(self.npc.clone())
    }
    fn set_dialogue_npc(&mut self, _: &String, npc: Option<&String>) -> Result<()> {
        self.npc = npc.cloned();
        Ok(())
    }
    fn npc_id(&mut self, npc: &String) -> Result<i32> {
        Ok(npc.trim_start_matches("npc:").parse().unwrap())
    }
    fn location(&mut self, e: &String) -> Result<Loc> {
        if e == "player" {
            return Ok(loc(&self.state["loc"]).unwrap());
        }
        self.locations
            .get(e)
            .copied()
            .ok_or(Error::Binding(format!("no location for {e}")))
    }
    fn start_base(&mut self, c: &String, player: &String, login: bool) -> Result<bool> {
        self.emit(json!(["cutsceneStart", c, player, login, 0]));
        Ok(self.state.get("starts") != Some(&Value::Bool(false)))
    }
    fn end_base(&mut self, c: &String) -> Result<()> {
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
    fn map_state(&mut self, _: &String) -> Result<i32> {
        Ok(2)
    }
    fn removed_tabs(&mut self, _: &String) -> Result<Vec<i32>> {
        Ok(vec![0, 1, 2, 3, 4, 5, 6, 11, 12])
    }
    fn dialogue_add(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["interpreterAdd", id, ds::DIALOGUE_CLASS]));
        Ok(())
    }
    fn activity_start(&mut self, _: &String, name: &str, login: bool) -> Result<bool> {
        self.emit(json!(["activityStart", name, login, 0]));
        Ok(true)
    }
    fn sail(&mut self, _: &String) -> Result<()> {
        self.emit(json!(["sail", "PORT_SARIM_TO_CRANDOR"]));
        Ok(())
    }
    fn lock(&mut self, e: &String) -> Result<()> {
        self.emit(json!(["lock", e]));
        Ok(())
    }
    fn lock_ticks(&mut self, e: &String, ticks: i32) -> Result<()> {
        self.emit(json!(["lockTicks", e, ticks]));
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
    fn unlock_movement(&mut self, e: &String) -> Result<()> {
        self.emit(json!(["unlockMovement", e]));
        Ok(())
    }
    fn walking_reset(&mut self, e: &String) -> Result<()> {
        self.emit(json!(["walkingReset", e]));
        Ok(())
    }
    fn teleport(&mut self, e: &String, l: Option<Loc>) -> Result<()> {
        self.emit(json!(["teleport", e, l]));
        Ok(())
    }
    fn face(&mut self, e: &String, t: Option<&String>) -> Result<()> {
        self.emit(json!(["face", e, label(t)]));
        Ok(())
    }
    fn face_location(&mut self, e: &String, l: Loc) -> Result<()> {
        self.emit(json!(["faceLocation", e, l[0], l[1], l[2]]));
        Ok(())
    }
    fn animate(&mut self, e: &String, id: i32) -> Result<()> {
        self.emit(json!(["animate", e, id, 0, "MID"]));
        Ok(())
    }
    fn npc_create(&mut self, id: i32, l: Loc) -> Result<String> {
        self.emit(json!(["npcCreate", id, l[0], l[1], l[2]]));
        let label = format!("npc:{id}");
        self.locations.insert(label.clone(), l);
        Ok(label)
    }
    fn npc_init(&mut self, npc: &String) -> Result<()> {
        self.emit(json!(["npcInit", npc]));
        Ok(())
    }
    fn set_walks(&mut self, npc: &String, walks: bool) -> Result<()> {
        self.emit(json!(["setWalks", npc, walks]));
        Ok(())
    }
    fn manual_hit(&mut self, npc: &String, source: Option<&String>, hit: i32) -> Result<()> {
        self.emit(json!(["manualHit", npc, label(source), hit, "NORMAL"]));
        Ok(())
    }
    fn interface_open(&mut self, _: &String, id: i32) -> Result<()> {
        self.emit(json!(["interfaceOpen", id]));
        Ok(())
    }
    fn interface_close(&mut self, _: &String) -> Result<()> {
        self.emit(json!(["interfaceClose"]));
        Ok(())
    }
    fn close_overlay(&mut self, _: &String) -> Result<()> {
        self.emit(json!(["closeOverlay"]));
        Ok(())
    }
    fn remove_tabs(&mut self, _: &String, tabs: &[i32]) -> Result<()> {
        self.emit(json!(["removeTabs", tabs]));
        Ok(())
    }
    fn camera(&mut self, _: Option<&String>, v: View) -> Result<()> {
        self.emit(json!([
            "camera",
            "CameraViewPacket",
            v.kind.name(),
            v.x,
            v.y,
            v.height,
            v.speed,
            v.zoom
        ]));
        Ok(())
    }
    fn minimap_state(&mut self, _: Option<&String>, state: i32) -> Result<()> {
        self.emit(json!(["minimap", "MinimapState", state]));
        Ok(())
    }
    fn positioned_graphic(
        &mut self,
        _: &String,
        id: i32,
        height: i32,
        delay: i32,
        l: Loc,
    ) -> Result<()> {
        self.emit(json!([
            "positionedGraphic",
            id,
            height,
            delay,
            l[0],
            l[1],
            l[2]
        ]));
        Ok(())
    }
    fn set_attribute_location(&mut self, _: &String, key: &str, l: Loc) -> Result<()> {
        self.emit(json!(["setAttribute", key, l]));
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
    fn ds_attribute(&mut self, _: &String, key: &str) -> Result<bool> {
        self.emit(json!(["dsGetAttribute", key]));
        Ok(self.state.get(key) == Some(&Value::Bool(true)))
    }
    fn set_ds_attribute(&mut self, _: &String, key: &str, value: bool) -> Result<()> {
        self.emit(json!(["dsAttribute", key, value]));
        Ok(())
    }
    fn set_ds_planks(&mut self, _: &String, planks: i32) -> Result<()> {
        self.emit(json!(["dsPlanks", planks]));
        Ok(())
    }
    fn set_varp(&mut self, _: &String, varp: i32, value: i32) -> Result<()> {
        self.emit(json!(["setVarp", varp, value, false]));
        Ok(())
    }
    fn dialogue_open(&mut self, _: &String, id: i32, npc: &String, c: &String) -> Result<bool> {
        self.emit(json!(["interpreterOpen", id, [npc, c]]));
        Ok(self.state.get("opens") != Some(&Value::Bool(false)))
    }
    fn interpreter_close(&mut self, _: &String) -> Result<()> {
        self.emit(json!(["interpreterClose"]));
        Ok(())
    }
    fn interpreter_send_dialogue(&mut self, _: &String, l: &[&str]) -> Result<()> {
        self.emit(json!(["sendDialogue", lines(l)]));
        Ok(())
    }
    fn send_dialogues(
        &mut self,
        _: &String,
        entity: Option<&String>,
        expression: Option<&'static str>,
        l: &[&str],
    ) -> Result<()> {
        self.emit(json!([
            "sendDialogues",
            label(entity),
            expression,
            lines(l)
        ]));
        Ok(())
    }
    fn send_dialogues_id(
        &mut self,
        _: &String,
        id: i32,
        expression: Option<&'static str>,
        l: &[&str],
    ) -> Result<()> {
        self.emit(json!(["sendDialogues", id, expression, lines(l)]));
        Ok(())
    }
    fn send_options(&mut self, _: &String, title: &str, options: &[&str]) -> Result<()> {
        self.emit(json!(["sendOptions", title, lines(options)]));
        Ok(())
    }
    fn send_plain_message(&mut self, _: &String, hide: bool, l: &[&str]) -> Result<()> {
        self.emit(json!(["sendPlainMessage", hide, lines(l)]));
        Ok(())
    }
    fn close(&mut self, d: &String) -> Result<()> {
        self.emit(json!(["dialogueClose", d]));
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

/// The NPC an open passes: the cutscene's first NPC, or Ned where "ned" says.
fn ned(w: &mut World) -> String {
    if let Some(n) = w.npcs.first() {
        return n.clone();
    }
    let at = loc(&w.state["ned"]).unwrap();
    w.locations.insert("npc:918".into(), at);
    "npc:918".into()
}

fn step(w: &mut World, op: &Value) -> Result<Value> {
    let cutscene = |w: &World| {
        if w.cutscene {
            Ok("cutscene".to_owned())
        } else {
            Err(Error::Null)
        }
    };
    let d = "dialogue".to_owned();
    Ok(match op["op"].as_str().unwrap() {
        "proto" => {
            w.proto = true;
            json!([ds::NAME, ds::CLASS, ds::FADE])
        }
        "register" => {
            if !w.proto {
                return Err(Error::Null);
            }
            ds::register(w)?;
            Value::Null
        }
        "instance" => {
            if !w.proto {
                return Err(Error::Null);
            }
            w.cutscene = true;
            w.npcs.clear();
            w.bob = Arc::new(Mutex::new(Bob::default()));
            w.base_from_state();
            json!([ds::NAME, ds::CLASS, "player"])
        }
        "configure" => {
            let c = cutscene(w)?;
            ds::configure(w, &c)?;
            w.region.map_or(Value::Null, |r| json!(r))
        }
        "start" => {
            let c = cutscene(w)?;
            let login = op["login"] == json!(true);
            json!(ds::start(w, &c, &"player".to_owned(), login)?)
        }
        "startPulse" => {
            let c = cutscene(w)?;
            let p = ds::start_pulse(w, &c)?;
            let n = w.pulses.len();
            w.emit(json!(["startPulse", p.kind.class_name(), 1, null, n]));
            w.pulses.push(p);
            Value::Null
        }
        "open" => {
            let c = cutscene(w)?;
            ds::open(w, &c)?;
            Value::Null
        }
        "end" => {
            let c = cutscene(w)?;
            ds::end(w, &c)?;
            Value::Null
        }
        "spawn" => {
            cutscene(w)?;
            json!(ds::spawn_location())
        }
        "startLoc" => {
            let c = cutscene(w)?;
            json!(ds::start_location(w, &c)?)
        }
        "dialogue" => {
            w.dialogue = true;
            w.stage = 0;
            w.npc = None;
            w.fields = Arc::new(Mutex::new(Fields::default()));
            json!([ds::DIALOGUE])
        }
        "dOpen" => {
            let args = match op["arg"].as_str().unwrap() {
                "none" => vec![],
                "other" => vec![Arg::Other],
                "npc" => vec![Arg::Npc(ned(w))],
                "npcOther" => vec![Arg::Npc(ned(w)), Arg::Other],
                _ => {
                    let n = ned(w);
                    // A null cutscene casts: the open keeps it null.
                    match cutscene(w) {
                        Ok(c) => vec![Arg::Npc(n), Arg::Cutscene(c)],
                        Err(_) => vec![Arg::Npc(n), Arg::Null],
                    }
                }
            };
            json!(ds::dialogue_open(w, &d, &args)?)
        }
        "handle" => {
            let button = op["button"].as_i64().unwrap_or(0) as i32;
            json!(ds::handle(w, &d, button)?)
        }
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
                let done = ds::pulse(w, &mut p);
                w.pulses[n].counter = p.counter;
                json!(done?)
            }
        }
        "dEnd" => {
            ds::dialogue_end(w, &d)?;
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
        pulses: vec![],
        proto: false,
        cutscene: false,
        base: None,
        region: None,
        npcs: vec![],
        bob: Arc::new(Mutex::new(Bob::default())),
        locations: HashMap::new(),
        dialogue: false,
        stage: 0,
        npc: None,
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
        result.insert("view".into(), w.view());
        out.push(Value::Object(result));
    }
    Value::Array(out)
}
