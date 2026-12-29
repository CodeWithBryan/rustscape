//! Native replay of the Romeo & Juliet cutscenes corpus.
//!
//! The case's declared state answers every query, exactly as the oracle's
//! recording world does, and every recorded call is logged in the same form;
//! each operation's result, log, the dialogue's stage and the sources' own
//! fields must equal the original's.
use rs09_server::world::dragon_slayer::cutscene::{Loc, View};
use rs09_server::world::romeo_juliet::{
    self as rj, Arg, Error, Fields, Host, Pulse, Result, Shared, Which,
};
use serde_json::{Map, Value, json};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

pub struct World {
    which: Which,
    state: Map<String, Value>,
    trace: Vec<Value>,
    pulses: Vec<Pulse<World>>,
    proto: bool,
    cutscene: bool,
    base: Option<Loc>,
    region: Option<i32>,
    npcs: Vec<String>,
    locations: HashMap<String, Loc>,
    dialogue: bool,
    stage: i32,
    npc: Option<String>,
    fields: Shared<World>,
    bushes: bool,
    counter: i32,
}

fn loc(v: &Value) -> Option<Loc> {
    let a = v.as_array()?;
    let n = |i: usize| a[i].as_i64().unwrap() as i32;
    Some([n(0), n(1), ((n(2) % 4) + 4) % 4])
}
fn label(v: Option<&String>) -> Value {
    v.map_or(Value::Null, |s| json!(s))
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
    fn items(&mut self, key: &str) -> &mut Vec<Value> {
        if !self.state.get(key).is_some_and(Value::is_array) {
            self.state.insert(key.into(), json!([]));
        }
        self.state.get_mut(key).unwrap().as_array_mut().unwrap()
    }
    fn count(&mut self, key: &str, id: i32) -> i32 {
        self.items(key)
            .iter()
            .filter(|v| v.as_i64() == Some(id as i64))
            .count() as i32
    }
    fn view(&self) -> Value {
        let mut v = Map::new();
        if self.cutscene {
            v.insert("npcs".into(), json!(self.npcs));
        }
        if self.dialogue {
            let f = self.fields.lock().unwrap();
            v.insert("cutscene".into(), label(f.cutscene.as_ref()));
            v.insert("npc".into(), label(self.npc.as_ref()));
            match self.which {
                Which::Romeo => {
                    v.insert("phill".into(), label(f.phill.as_ref()));
                }
                Which::Juliet => {
                    v.insert("quest".into(), json!(f.quest));
                }
            }
        }
        if self.bushes {
            v.insert("counter".into(), json!(self.counter));
        }
        Value::Object(v)
    }
    fn new_npc(&mut self, id: i32, at: Loc) -> String {
        let l = format!("npc:{id}");
        self.locations.insert(l.clone(), at);
        l
    }
}

impl Host for World {
    type Node = String;
    type Cutscene = String;
    type Dialogue = String;
    type Scenery = (i32, Loc);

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
    fn username(&mut self, _: &String) -> Result<String> {
        Ok(self.state["name"].as_str().unwrap().to_owned())
    }
    fn start_base(&mut self, c: &String, player: &String, login: bool) -> Result<bool> {
        self.emit(json!(["cutsceneStart", c, player, login, 0]));
        Ok(self.state.get("starts") != Some(&Value::Bool(false)))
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
    fn dialogue_add(&mut self, which: Which) -> Result<()> {
        if which == Which::Juliet {
            self.emit(json!(["definePlugin", rj::JULIET_DIALOGUE_CLASS]));
        }
        self.emit(json!([
            "interpreterAdd",
            which.npc(),
            which.dialogue_class()
        ]));
        Ok(())
    }
    fn activity_start(&mut self, p: &String, name: &str, login: bool) -> Result<bool> {
        self.emit(json!(["activityStart", p, name, login, 0]));
        Ok(true)
    }
    fn lock(&mut self, e: &String) -> Result<()> {
        self.emit(json!(["lock", e]));
        Ok(())
    }
    fn lock_movement(&mut self, e: &String, ticks: i32) -> Result<()> {
        self.emit(json!(["lockMovement", e, ticks]));
        Ok(())
    }
    fn set_direction_east(&mut self, e: &String) -> Result<()> {
        self.emit(json!(["setDirection", e, "EAST"]));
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
    fn animate_null(&mut self, e: &String) -> Result<()> {
        self.emit(json!(["animate", e, null]));
        Ok(())
    }
    fn death_animation(&mut self, _: &String) -> Result<Option<i32>> {
        Ok(self
            .state
            .get("deathAnim")
            .and_then(Value::as_i64)
            .map(|v| v as i32))
    }
    fn npc_create(&mut self, id: i32, l: Loc) -> Result<String> {
        self.emit(json!(["npcCreate", id, l[0], l[1], l[2]]));
        Ok(self.new_npc(id, l))
    }
    fn npc_init(&mut self, npc: &String) -> Result<()> {
        self.emit(json!(["npcInit", npc]));
        Ok(())
    }
    fn set_walks(&mut self, npc: &String, walks: bool) -> Result<()> {
        self.emit(json!(["setWalks", npc, walks]));
        Ok(())
    }
    fn walking_reset(&mut self, e: &String) -> Result<()> {
        self.emit(json!(["walkingReset", e]));
        Ok(())
    }
    fn add_path(&mut self, e: &String, x: i32, y: i32) -> Result<()> {
        self.emit(json!(["addPath", e, x, y]));
        Ok(())
    }
    fn path_walk(&mut self, e: &String, l: Loc) -> Result<()> {
        self.emit(json!(["pathFind", e, l[0], l[1], l[2]]));
        self.emit(json!(["pathWalk", e]));
        Ok(())
    }
    fn find_npc(&mut self, id: i32) -> Result<Option<String>> {
        self.emit(json!(["findNPC", id]));
        let found = self
            .state
            .get("found")
            .and_then(Value::as_array)
            .is_some_and(|f| f.iter().any(|v| v.as_i64() == Some(id as i64)));
        if !found {
            return Ok(None);
        }
        let at = loc(&self.state["foundLoc"]).unwrap();
        Ok(Some(self.new_npc(id, at)))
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
    fn scenery_at(&mut self, l: Loc) -> Result<Option<(i32, Loc)>> {
        self.emit(json!(["getObject", l[0], l[1], l[2]]));
        Ok(self
            .state
            .get("door")
            .and_then(Value::as_i64)
            .map(|id| (id as i32, l)))
    }
    fn scenery_remove(&mut self, object: Option<&(i32, Loc)>) -> Result<bool> {
        let Some((id, l)) = object else {
            return Ok(false);
        };
        self.emit(json!(["sceneryRemove", id, l]));
        Ok(self.state.get("removes") != Some(&Value::Bool(false)))
    }
    fn scenery_id(&mut self, object: &(i32, Loc)) -> Result<i32> {
        Ok(object.0)
    }
    fn scenery_location(&mut self, object: &(i32, Loc)) -> Result<Loc> {
        Ok(object.1)
    }
    fn scenery_replace(
        &mut self,
        object: &(i32, Loc),
        id: i32,
        at: Loc,
        ticks: i32,
    ) -> Result<bool> {
        self.emit(json!(["sceneryReplace", object.0, object.1, id, at, ticks]));
        Ok(true)
    }
    fn message(&mut self, _: &String, text: &str) -> Result<()> {
        self.emit(json!(["message", text]));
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
    fn quest_finish(&mut self, _: &String) -> Result<()> {
        self.emit(json!(["questFinish"]));
        Ok(())
    }
    fn sync_tab(&mut self, _: &String) -> Result<()> {
        self.emit(json!(["syncTab"]));
        Ok(())
    }
    fn inventory_contains(&mut self, _: &String, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["invContains", id, amount]));
        Ok(self.count("inv", id) >= amount)
    }
    fn inventory_contains_item(&mut self, _: &String, id: i32) -> Result<bool> {
        self.emit(json!(["invContainsItem", id, 1]));
        Ok(self.count("inv", id) >= 1)
    }
    fn bank_contains(&mut self, _: &String, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["bankContains", id, amount]));
        Ok(self.count("bank", id) >= amount)
    }
    fn inventory_add(&mut self, _: &String, id: i32) -> Result<bool> {
        self.emit(json!(["invAdd", id, 1]));
        if self.state.get("full") == Some(&Value::Bool(true)) {
            return Ok(false);
        }
        self.items("inv").push(json!(id));
        Ok(true)
    }
    fn inventory_remove(&mut self, _: &String, id: i32) -> Result<bool> {
        self.emit(json!(["invRemove", id, 1]));
        let items = self.items("inv");
        match items.iter().position(|v| v.as_i64() == Some(id as i64)) {
            Some(at) => {
                items.remove(at);
                Ok(true)
            }
            None => Ok(false),
        }
    }
    fn ground_create(&mut self, id: i32, l: Loc, p: &String) -> Result<()> {
        self.emit(json!(["groundCreate", id, 1, l, p]));
        Ok(())
    }
    fn dialogue_open(&mut self, _: &String, id: i32, npc: &String, c: &String) -> Result<bool> {
        self.emit(json!(["interpreterOpen", id, [npc, c]]));
        Ok(self.state.get("opens") != Some(&Value::Bool(false)))
    }
    fn send_dialogues(
        &mut self,
        _: &String,
        entity: Option<&String>,
        x: Option<&'static str>,
        lines: &[&str],
    ) -> Result<()> {
        let entity = entity.ok_or(Error::Null)?;
        self.emit(json!(["sendDialogues", entity, x, lines]));
        Ok(())
    }
    fn send_dialogues_id(
        &mut self,
        _: &String,
        id: i32,
        x: Option<&'static str>,
        lines: &[&str],
    ) -> Result<()> {
        self.emit(json!(["sendDialogues", id, x, lines]));
        Ok(())
    }
    fn send_options(&mut self, _: &String, title: &str, options: &[&str]) -> Result<()> {
        self.emit(json!(["sendOptions", title, options]));
        Ok(())
    }
    fn send_item_message(&mut self, _: &String, id: i32, lines: &[&str]) -> Result<()> {
        self.emit(json!(["sendItemMessage", id, lines]));
        Ok(())
    }
    fn close(&mut self, d: &String) -> Result<()> {
        self.emit(json!(["dialogueClose", d]));
        Ok(())
    }
    fn end(&mut self, _: &String) -> Result<()> {
        self.emit(json!(["interpreterClose"]));
        Ok(())
    }
    fn submit(&mut self, pulse: Pulse<Self>) -> Result<()> {
        let n = self.pulses.len();
        self.emit(json!([
            "submit",
            pulse.kind.class_name(),
            pulse.kind.delay(),
            null,
            n
        ]));
        self.pulses.push(pulse);
        Ok(())
    }
    fn bush_counter(&mut self) -> Result<i32> {
        Ok(self.counter)
    }
    fn set_bush_counter(&mut self, counter: i32) -> Result<()> {
        self.counter = counter;
        Ok(())
    }
    fn put_scenery_handler(&mut self, id: i32, key: &str) -> Result<()> {
        self.emit(json!(["putHandler", id, key, rj::BUSH_CLASS]));
        Ok(())
    }
}

fn failure(e: Error) -> Value {
    json!(match e {
        Error::Null => "Null",
        Error::ClassCast => "Cast",
        Error::Index => "Index",
        Error::Binding(t) => panic!("binding error {t}"),
    })
}

fn cutscene(w: &World) -> Result<String> {
    if w.cutscene {
        Ok("cutscene".into())
    } else {
        Err(Error::Null)
    }
}

/// The NPC an open passes: the cutscene's first NPC, or one made where the
/// case says ("npcLoc").
fn talker(w: &mut World) -> String {
    if w.cutscene && !w.npcs.is_empty() {
        return w.npcs[0].clone();
    }
    let at = loc(&w.state["npcLoc"]).unwrap();
    let id = w.which.npc();
    w.new_npc(id, at)
}

fn step(w: &mut World, op: &Value) -> Result<Value> {
    let d = "dialogue".to_owned();
    let which = w.which;
    let (name, class) = match which {
        Which::Romeo => (rj::ROMEO_CUTSCENE, rj::ROMEO_CLASS),
        Which::Juliet => (rj::JULIET_CUTSCENE, rj::JULIET_CLASS),
    };
    Ok(match op["op"].as_str().unwrap() {
        "proto" => {
            w.proto = true;
            // JulietCutscenePlugin's constructor defines JulietDialogue.
            if which == Which::Juliet {
                rj::register(w, which)?;
            }
            json!([name, class, rj::FADE])
        }
        "register" => {
            if which == Which::Romeo {
                rj::register(w, which)?;
            }
            Value::Null
        }
        "instance" => {
            w.cutscene = true;
            w.npcs.clear();
            w.base_from_state();
            json!([name, class, "player"])
        }
        "configure" => {
            let c = cutscene(w)?;
            rj::configure(w, which, &c)?;
            w.region.map_or(Value::Null, |r| json!(r))
        }
        "start" => {
            let c = cutscene(w)?;
            let login = op["login"] == json!(true);
            json!(rj::start(w, which, &c, &"player".to_owned(), login)?)
        }
        "open" => {
            let c = cutscene(w)?;
            rj::open(w, which, &c)?;
            Value::Null
        }
        "fade" => {
            let c = cutscene(w)?;
            rj::fade(w, which, &c)?;
            Value::Null
        }
        "spawn" => {
            cutscene(w)?;
            json!(rj::spawn_location(which))
        }
        "startLoc" => {
            let c = cutscene(w)?;
            json!(rj::start_location(w, which, &c)?)
        }
        "phil" => {
            let c = cutscene(w)?;
            json!(rj::phillipa(w, &c)?)
        }
        "dialogue" => {
            w.dialogue = true;
            w.stage = 0;
            w.npc = None;
            w.fields = Arc::new(Mutex::new(Fields::default()));
            json!([which.dialogue_class(), [which.npc()]])
        }
        "dOpen" => {
            let args = match op["arg"].as_str().unwrap() {
                "none" => vec![],
                "other" => vec![Arg::Other],
                "null" => vec![Arg::Null],
                "npc" => vec![Arg::Npc(talker(w))],
                "npcOther" => vec![Arg::Npc(talker(w)), Arg::Other],
                "npcNull" => vec![Arg::Npc(talker(w)), Arg::Null],
                _ => {
                    let n = talker(w);
                    // A null cutscene casts: the open keeps it null.
                    match cutscene(w) {
                        Ok(c) => vec![Arg::Npc(n), Arg::Cutscene(c)],
                        Err(_) => vec![Arg::Npc(n), Arg::Null],
                    }
                }
            };
            json!(rj::dialogue_open(w, which, &d, &args)?)
        }
        "handle" => {
            let button = op["button"].as_i64().unwrap_or(0) as i32;
            json!(rj::handle(w, which, &d, button)?)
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
                let done = rj::pulse(w, &mut p);
                w.pulses[n].counter = p.counter;
                json!(done?)
            }
        }
        "dEnd" => {
            w.end(&d)?;
            Value::Null
        }
        "bushes" => {
            w.bushes = true;
            w.counter = 0;
            rj::bush_new_instance(w)?;
            Value::Null
        }
        "bush" => {
            let id = op["id"].as_i64().unwrap() as i32;
            let at = loc(&op["at"]).unwrap();
            json!(rj::bush_handle(w, &"player".to_owned(), &(id, at))?)
        }
        "hidden" => json!(rj::juliet_hidden(w, &"player".to_owned())?),
        "romeoNpc" => {
            let at = loc(&w.state["npcLoc"]).unwrap();
            let npc = w.new_npc(rj::ROMEO, at);
            rj::romeo_init(w, &npc)?;
            json!([rj::ROMEO_NPC_CLASS, [rj::JULIET, rj::ROMEO]])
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
    let which = if case["which"] == json!("juliet") {
        Which::Juliet
    } else {
        Which::Romeo
    };
    let mut w = World {
        which,
        state: case["state"].as_object().unwrap().clone(),
        trace: vec![],
        pulses: vec![],
        proto: false,
        cutscene: false,
        base: None,
        region: None,
        npcs: vec![],
        locations: HashMap::new(),
        dialogue: false,
        stage: 0,
        npc: None,
        fields: Arc::new(Mutex::new(Fields::default())),
        bushes: false,
        counter: 0,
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
