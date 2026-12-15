//! Native replay of the ship travel corpus (Ships, ShipTravelPulse and the
//! fares, talks and gangplanks that use them).
//!
//! The case's declared state answers every query, exactly as the oracle's
//! recording world does, and every recorded call is logged in the same form;
//! each operation's result and log must equal the original's.
use rs09_server::world::ships::{
    self as sh, DiaryType, Error, Expr, File, Host, Listener, Plugin, Registration, Result, Ship,
    Speaker, Talk, TravelPulse,
};
use serde_json::{Map, Value, json};
use std::collections::HashMap;

struct World {
    state: Map<String, Value>,
    trace: Vec<Value>,
    file: Option<(File, i32)>,
    pulse: Option<TravelPulse>,
}

impl World {
    fn flag(&self, key: &str) -> bool {
        self.state
            .get(key)
            .and_then(Value::as_bool)
            .unwrap_or(false)
    }
    fn entry(&self, map: &str, key: &str) -> i64 {
        self.state
            .get(map)
            .and_then(|m| m.get(key))
            .and_then(Value::as_i64)
            .unwrap_or(0)
    }
    fn has(&self, map: &str, key: &str) -> bool {
        self.state
            .get(map)
            .and_then(|m| m.get(key))
            .and_then(Value::as_bool)
            .unwrap_or(false)
    }
    fn set_entry(&mut self, map: &str, key: &str, value: Value) {
        let m = self
            .state
            .entry(map.to_owned())
            .or_insert_with(|| json!({}));
        if m.is_null() {
            *m = json!({});
        }
        m.as_object_mut().unwrap().insert(key.into(), value);
    }
    fn push(&mut self, row: Value) {
        self.trace.push(row);
    }
}

fn expr(e: Option<Expr>) -> Value {
    e.map_or(Value::Null, |e| json!(e.name()))
}

impl Host for World {
    fn send_dialogues(&mut self, who: Speaker, e: Option<Expr>, lines: &[&str]) -> Result<()> {
        let who = match who {
            Speaker::Player => json!("player"),
            Speaker::Npc(id) => json!(["npc", id]),
        };
        self.push(json!(["sendDialogues", who, expr(e), lines]));
        Ok(())
    }
    fn send_dialogue(&mut self, lines: &[&str]) -> Result<()> {
        self.push(json!(["sendDialogue", lines]));
        Ok(())
    }
    fn send_options(&mut self, title: &str, options: &[&str]) -> Result<()> {
        self.push(json!(["sendOptions", title, options]));
        Ok(())
    }
    fn close(&mut self) -> Result<()> {
        self.push(json!(["close"]));
        Ok(())
    }
    fn open(&mut self, key: i32, npc: Option<i32>, fare: bool) -> Result<()> {
        let mut args = vec![npc.map_or(Value::Null, |id| json!(["npc", id]))];
        if fare {
            args.push(json!(true));
        }
        self.push(json!(["open", key, args]));
        Ok(())
    }
    fn npcl(&mut self, msg: &str) -> Result<()> {
        self.push(json!(["npcl", msg]));
        Ok(())
    }
    fn playerl(&mut self, msg: &str) -> Result<()> {
        self.push(json!(["playerl", msg]));
        Ok(())
    }
    fn open_file(&mut self, file: File, npc: Option<i32>) -> Result<()> {
        self.push(json!(["openDialogue", file.class(), npc]));
        self.file = Some((file, 0));
        Ok(())
    }
    fn quest_complete(&mut self, quest: &str) -> Result<bool> {
        self.push(json!(["questComplete", quest]));
        Ok(self.entry("quests", quest) == 100)
    }
    fn quest_stage(&mut self, quest: &str) -> Result<i32> {
        self.push(json!(["questStage", quest]));
        Ok(self.entry("quests", quest) as i32)
    }
    fn dragon_slayer_attribute(&mut self, name: &str) -> Result<bool> {
        self.push(json!(["dragonSlayerAttribute", name]));
        Ok(self.flag("dsShip"))
    }
    fn equipment_get(&mut self, slot: i32) -> Result<Option<i32>> {
        self.push(json!(["get", "equipment", slot]));
        let id = self.entry("worn", &slot.to_string()) as i32;
        Ok((id != 0).then_some(id))
    }
    fn diary_level_complete(&mut self, d: DiaryType, level: i32) -> Result<bool> {
        self.push(json!(["diaryLevelComplete", d.name(), level]));
        Ok(self.has("levels", &format!("{}:{level}", d.name())))
    }
    fn diary_task_complete(&mut self, d: DiaryType, level: i32, index: i32) -> Result<bool> {
        self.push(json!(["diaryTaskComplete", d.name(), level, index]));
        Ok(self.has("tasks", &format!("{}:{level}:{index}", d.name())))
    }
    fn diary_update(&mut self, d: DiaryType, level: i32, index: i32, complete: bool) -> Result<()> {
        self.push(json!(["diaryUpdate", d.name(), level, index, complete]));
        self.set_entry(
            "tasks",
            &format!("{}:{level}:{index}", d.name()),
            json!(complete),
        );
        Ok(())
    }
    fn diary_finish(&mut self, d: DiaryType, level: i32, index: i32) -> Result<()> {
        self.push(json!(["diaryFinish", d.name(), level, index]));
        Ok(())
    }
    fn karamja_glove(&mut self) -> Result<i32> {
        self.push(json!(["karamjaGlove"]));
        Ok(self
            .state
            .get("glove")
            .and_then(Value::as_i64)
            .map_or(-1, |g| g as i32))
    }
    fn contains(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.push(json!(["contains", "inventory", id, amount]));
        Ok(self.entry("inventory", &id.to_string()) >= i64::from(amount))
    }
    fn contains_item(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.push(json!(["containsItem", "inventory", id, amount]));
        Ok(self.entry("inventory", &id.to_string()) >= i64::from(amount))
    }
    fn get_amount(&mut self, id: i32) -> Result<i32> {
        self.push(json!(["getAmount", "inventory", id]));
        Ok(self.entry("inventory", &id.to_string()) as i32)
    }
    fn remove(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.push(json!(["remove", "inventory", id, amount]));
        Ok(self.take(id, amount))
    }
    fn api_remove_item(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.push(json!(["removeItem", id, amount]));
        Ok(self.take(id, amount))
    }
    fn dispatch_message(&mut self, text: &str) -> Result<()> {
        self.push(json!(["dispatchMessage", text]));
        Ok(())
    }
    fn api_send_message(&mut self, text: &str) -> Result<()> {
        self.push(json!(["sendMessage", text]));
        Ok(())
    }
    fn location(&mut self) -> Result<[i32; 3]> {
        self.push(json!(["location"]));
        let n = |k: &str| self.state.get(k).and_then(Value::as_i64).unwrap_or(0) as i32;
        Ok([n("x"), n("y"), n("z")])
    }
    fn play_jingle(&mut self, id: i32) -> Result<()> {
        self.push(json!(["playJingle", id]));
        Ok(())
    }
    fn run_pulse(&mut self, ship: Ship) -> Result<()> {
        self.push(json!(["pulseRun", "ShipTravelPulse", ship.constant()]));
        self.pulse = Some(TravelPulse::new(ship));
        Ok(())
    }
    fn can_enter_entrana(&mut self) -> Result<bool> {
        self.push(json!(["canEnterEntrana"]));
        Ok(self.flag("entrana"))
    }
    fn teleport(&mut self, [x, y, z]: [i32; 3]) -> Result<()> {
        self.push(json!(["teleport", x, y, z]));
        Ok(())
    }
    fn climb(&mut self, anim: i32, [x, y, z]: [i32; 3]) -> Result<()> {
        self.push(json!(["climb", anim, x, y, z]));
        Ok(())
    }
    fn find_npc(&mut self, id: i32) -> Result<bool> {
        self.push(json!(["findNPC", id]));
        Ok(self.has("npcs", &id.to_string()))
    }
    fn lock(&mut self, ticks: i32) -> Result<()> {
        self.push(json!(["lock", ticks]));
        Ok(())
    }
    fn unlock(&mut self) -> Result<()> {
        self.push(json!(["unlock"]));
        Ok(())
    }
    fn open_interface(&mut self, id: i32) -> Result<()> {
        self.push(json!(["openInterface", id]));
        Ok(())
    }
    fn open_overlay(&mut self, id: i32) -> Result<()> {
        self.push(json!(["openOverlay", id]));
        Ok(())
    }
    fn close_interface(&mut self) -> Result<()> {
        self.push(json!(["closeInterface"]));
        Ok(())
    }
    fn minimap_state(&mut self, state: i32) -> Result<()> {
        self.push(json!(["minimapState", state]));
        Ok(())
    }
    fn set_varp(&mut self, index: i32, value: i32, save: bool) -> Result<()> {
        self.push(json!(["setVarp", index, value, save]));
        Ok(())
    }
}

impl World {
    fn take(&mut self, id: i32, amount: i32) -> bool {
        if self.flag("removeFails") {
            return false;
        }
        let held = self.entry("inventory", &id.to_string());
        if held < i64::from(amount) {
            return false;
        }
        self.set_entry(
            "inventory",
            &id.to_string(),
            json!(held - i64::from(amount)),
        );
        true
    }
}

fn int(op: &Value, key: &str) -> i32 {
    op[key].as_i64().unwrap() as i32
}

fn failed(result: &mut Map<String, Value>, e: Error) {
    match e {
        Error::Null => {
            result.insert("throws".into(), json!("Null"));
        }
        other => panic!("{other:?}"),
    }
}

/// Replays one case: each operation's result and trace.
pub fn replay(case: &Value) -> Value {
    let mut w = World {
        state: case["state"].as_object().unwrap().clone(),
        trace: Vec::new(),
        file: None,
        pulse: None,
    };
    let mut dialogues: HashMap<i32, Plugin> = HashMap::new();
    let mut handlers: HashMap<String, Listener> = HashMap::new();
    let mut options: HashMap<String, &str> = HashMap::new();
    let mut talk: Option<Talk> = None;
    let mut out = Vec::new();
    for op in case["ops"].as_array().unwrap() {
        w.trace.clear();
        let mut result = Map::new();
        match op["op"].as_str().unwrap() {
            "register" => {
                for r in sh::registrations(op["class"].as_str().unwrap()).unwrap() {
                    match r {
                        Registration::Dialogue(id, p) => {
                            w.push(json!(["dialogue", id, p.simple_name()]));
                            dialogues.insert(id, p);
                        }
                        Registration::On(kind, id, option, l) => {
                            w.push(json!(["on", kind.name(), id, option]));
                            handlers.insert(format!("{}|{id}|{option}", kind.name()), l);
                        }
                        Registration::OnOption(kind, option, l) => {
                            w.push(json!(["onOption", kind.name(), option]));
                            handlers.insert(format!("{}|{option}", kind.name()), l);
                        }
                        Registration::SceneryHandler(id, key) => {
                            w.push(json!(["sceneryHandler", id, key, "PortsObjectPlugin"]));
                            options.insert(format!("scenery|{id}|{key}"), "ports");
                        }
                        Registration::NpcHandler(id, key) => {
                            w.push(json!(["npcHandler", id, key, "CustomsOfficerPlugin"]));
                            options.insert(format!("npc|{id}|{key}"), "customs");
                        }
                    }
                }
            }
            "open" => match dialogues.get(&int(op, "key")) {
                None => {
                    result.insert("none".into(), json!(true));
                }
                Some(&p) => {
                    let mut t = Talk::new(p);
                    let fare = op["fare"].as_bool().unwrap_or(false);
                    match t.open(&mut w, int(op, "npc"), fare) {
                        Ok(v) => {
                            result.insert("open".into(), json!(v));
                            result.insert("stage".into(), json!(t.stage));
                        }
                        Err(e) => failed(&mut result, e),
                    }
                    talk = Some(t);
                }
            },
            "handle" => {
                let t = talk.as_mut().unwrap();
                match t.handle(&mut w, int(op, "button")) {
                    Ok(v) => {
                        result.insert("handled".into(), json!(v));
                        result.insert("stage".into(), json!(t.stage));
                    }
                    Err(e) => failed(&mut result, e),
                }
            }
            "interact" => {
                let (ty, id, option) = (
                    op["type"].as_str().unwrap(),
                    int(op, "id"),
                    op["option"].as_str().unwrap(),
                );
                let h = handlers
                    .get(&format!("{ty}|{id}|{option}"))
                    .or_else(|| handlers.get(&format!("{ty}|{option}")))
                    .copied();
                match h {
                    None => {
                        result.insert("none".into(), json!(true));
                    }
                    Some(l) => match sh::listener(&mut w, l, id) {
                        Ok(v) => {
                            result.insert("result".into(), json!(v));
                        }
                        Err(e) => failed(&mut result, e),
                    },
                }
            }
            "option" => {
                let (ty, id, option) = (
                    op["type"].as_str().unwrap(),
                    int(op, "id"),
                    op["option"].as_str().unwrap(),
                );
                let kind = if ty == "NPC" { "npc" } else { "scenery" };
                match options
                    .get(&format!("{kind}|{id}|option:{option}"))
                    .copied()
                {
                    None => {
                        result.insert("none".into(), json!(true));
                    }
                    Some(which) => {
                        let r = if which == "ports" {
                            sh::ports_handle(&mut w, id, option)
                        } else {
                            sh::customs_option(&mut w, id)
                        };
                        match r {
                            Ok(v) => {
                                result.insert("result".into(), json!(v));
                            }
                            Err(e) => failed(&mut result, e),
                        }
                    }
                }
            }
            "file" => {
                let (file, mut stage) = w.file.unwrap();
                let r = sh::file_handle(&mut w, file, &mut stage, int(op, "button"));
                w.file = Some((file, stage));
                match r {
                    Ok(()) => {
                        result.insert("stage".into(), json!(stage));
                    }
                    Err(e) => failed(&mut result, e),
                }
            }
            "sail" => {
                let ship = Ship::from_constant(op["ship"].as_str().unwrap()).unwrap();
                sh::sail(&mut w, ship).unwrap();
            }
            "pulse" => {
                let mut p = w.pulse.unwrap();
                let r = p.pulse(&mut w);
                w.pulse = Some(p);
                match r {
                    Ok(v) => {
                        result.insert("done".into(), json!(v));
                    }
                    Err(e) => failed(&mut result, e),
                }
            }
            "ships" => {
                let table: Vec<Value> = Ship::ALL
                    .iter()
                    .map(|s| {
                        let [x, y, z] = s.location();
                        json!([s.constant(), x, y, z, s.config(), s.delay(), s.name()])
                    })
                    .collect();
                result.insert("ships".into(), json!(table));
            }
            other => panic!("{other}"),
        }
        result.insert("trace".into(), Value::Array(std::mem::take(&mut w.trace)));
        out.push(Value::Object(result));
    }
    Value::Array(out)
}
