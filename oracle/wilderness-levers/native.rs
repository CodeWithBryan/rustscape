//! Native replay of the Wilderness levers corpus (WildernessLeverPlugin with
//! LeverDialogue, WildernessPlugin's KBDPlugin, WildernessGateHandler with
//! GateDialogue).
//!
//! The case's declared state answers every query, exactly as the oracle's
//! recording world does, and every recorded call is logged in the same form;
//! each operation's result and log must equal the original's. The driver's
//! dialogue and file operations are the interpreter's, as the oracle's driver
//! runs them.
use rs09_server::world::wilderness_levers::{
    self as wl, Callback, Class, Error, Host, LeverSet, Node, Pulse, Result,
};
use serde_json::{Value, json};
use std::collections::HashMap;

/// LeverDialogue's instance: its arguments and stage.
#[derive(Clone, Copy)]
struct Lever {
    set: LeverSet,
    id: i32,
    stage: i32,
}

/// GateDialogue's instance: its callback, first line and stage.
#[derive(Clone)]
struct Gate {
    callback: Callback,
    first_line: String,
    stage: i32,
}

struct World {
    player: [i32; 3],
    flags: Value,
    timers: Vec<String>,
    attributes: HashMap<String, Value>,
    registered: Vec<&'static str>,
    lever_dialogue: bool,
    listening: bool,
    pulses: Vec<Pulse>,
    dialogue: Option<Lever>,
    /// The file openDialogue was given, and whether it is still open.
    file: Option<Gate>,
    file_open: bool,
    topics: Vec<i32>,
    trace: Vec<Value>,
}

fn java_hash(s: &str) -> i32 {
    s.encode_utf16()
        .fold(0i32, |h, c| h.wrapping_mul(31).wrapping_add(i32::from(c)))
}

fn scenery(node: &Node) -> Value {
    json!([node.id, node.location, node.rotation])
}

impl World {
    fn flag(&self, key: &str) -> bool {
        self.flags[key].as_bool() == Some(true)
    }
    /// The interpreter's close(): the open dialogue and file end.
    fn close(&mut self) {
        self.trace.push(json!(["close"]));
        self.dialogue = None;
        self.file_open = false;
    }
}

impl Host for World {
    fn player_location(&mut self) -> Result<[i32; 3]> {
        Ok(self.player)
    }
    fn lock(&mut self, ticks: i32) -> Result<()> {
        self.trace.push(json!(["lock", ticks]));
        Ok(())
    }
    fn animate(&mut self, id: i32) -> Result<()> {
        self.trace.push(json!(["animate", id]));
        Ok(())
    }
    fn animate_api(&mut self, id: i32, forced: bool) -> Result<()> {
        self.trace.push(json!(["animateApi", id, forced]));
        Ok(())
    }
    fn play_audio(&mut self, id: i32, delay: i32, loops: i32, radius: i32) -> Result<()> {
        self.trace
            .push(json!(["playAudio", id, delay, loops, null, radius]));
        Ok(())
    }
    fn submit(&mut self, delay: i32, pulse: Pulse) -> Result<()> {
        self.trace.push(json!(["submit", delay]));
        self.pulses.push(pulse);
        Ok(())
    }
    fn has_timer(&mut self, name: &str) -> Result<bool> {
        self.trace.push(json!(["getTimer", name]));
        Ok(self.timers.iter().any(|t| t == name))
    }
    fn message(&mut self, text: &str) -> Result<()> {
        self.trace.push(json!(["message", text]));
        Ok(())
    }
    fn message_later(&mut self, text: &str, ticks: i32) -> Result<()> {
        self.trace.push(json!(["messageLater", text, ticks]));
        Ok(())
    }
    fn api_message(&mut self, text: &str) -> Result<()> {
        self.trace.push(json!(["apiMessage", text]));
        Ok(())
    }
    fn teleport(&mut self, to: [i32; 3], kind: &'static str, teleport_type: i32) -> Result<()> {
        self.trace
            .push(json!(["teleport", to, kind, teleport_type]));
        Ok(())
    }
    fn replace_for(&mut self, node: &Node, to: i32, ticks: i32) -> Result<()> {
        self.trace
            .push(json!(["replace", scenery(node), to, ticks]));
        Ok(())
    }
    fn killed_kolodion(&mut self) -> Result<bool> {
        self.trace.push(json!(["hasKilledKolodion"]));
        Ok(self.flag("kolodion"))
    }
    fn send_dialogues(&mut self, npc: i32, lines: &[&str]) -> Result<()> {
        self.trace.push(json!(["sendDialogues", npc, null, lines]));
        Ok(())
    }
    fn open_lever_dialogue(&mut self, set: LeverSet, id: i32) -> Result<()> {
        let key = 1 << 16 | java_hash(wl::LEVER_DIALOGUE_NAME);
        self.trace.push(json!([
            "openDialogueKey",
            wl::LEVER_DIALOGUE_NAME,
            key,
            [set.name(), id]
        ]));
        Ok(())
    }
    fn enhanced_deep_wilderness(&mut self) -> Result<bool> {
        Ok(self.flag("enhanced"))
    }
    fn send_dialogue(&mut self, lines: &[&str]) -> Result<()> {
        self.trace.push(json!(["sendDialogue", lines]));
        Ok(())
    }
    fn options(&mut self, options: &[&str]) -> Result<()> {
        self.trace
            .push(json!(["sendOptions", "Select an Option", options]));
        Ok(())
    }
    fn end(&mut self) -> Result<()> {
        self.close();
        Ok(())
    }
    fn attribute_flag(&mut self, key: &str) -> Result<bool> {
        self.trace.push(json!(["getAttribute", key]));
        Ok(self.attributes.get(key).and_then(Value::as_bool) == Some(true))
    }
    fn set_attribute_flag(&mut self, key: &str) -> Result<()> {
        self.trace.push(json!(["setAttribute", key, true]));
        self.attributes.insert(key.to_owned(), json!(true));
        Ok(())
    }
    fn open_gate_dialogue(&mut self, callback: Callback, first_line: &str) -> Result<()> {
        self.close();
        self.trace
            .push(json!(["openDialogue", wl::GATE_DIALOGUE_CLASS]));
        self.file = Some(Gate {
            callback,
            first_line: first_line.to_owned(),
            stage: 0,
        });
        self.file_open = true;
        Ok(())
    }
    fn send_dialogue_lines(&mut self, lines: &[&str]) -> Result<()> {
        self.trace.push(json!(["sendDialogueLines", lines]));
        Ok(())
    }
    fn show_topics(&mut self, topics: &[(&str, i32)]) -> Result<()> {
        // DialogueFile.showTopics with three topics and no IfTopic: each
        // added to the interpreter's topics, then the options.
        let texts: Vec<&str> = topics.iter().map(|(t, _)| *t).collect();
        self.topics.extend(topics.iter().map(|(_, s)| *s));
        self.trace
            .push(json!(["sendOptions", "Select an Option", texts]));
        Ok(())
    }
    fn set_file_stage(&mut self, stage: i32) -> Result<()> {
        self.file.as_mut().ok_or(Error::Null)?.stage = stage;
        Ok(())
    }
    fn file_end(&mut self) -> Result<()> {
        self.trace.push(json!(["fileEnd"]));
        self.file_open = false;
        Ok(())
    }
    fn autowalk(&mut self, door: &Node) -> Result<()> {
        self.trace
            .push(json!(["handleAutowalkDoor", scenery(door)]));
        Ok(())
    }
    fn deep_wilderness(&mut self) -> Result<bool> {
        self.trace.push(json!(["isDeepWilderness"]));
        Ok(self.flag("deep"))
    }
    fn set_deep_wilderness(&mut self, deep: bool) -> Result<()> {
        self.trace.push(json!(["setDeepWilderness", deep]));
        self.flags["deep"] = json!(deep);
        Ok(())
    }
    fn in_combat(&mut self) -> Result<bool> {
        self.trace.push(json!(["isInCombat"]));
        Ok(self.flag("combat"))
    }
    fn climb(&mut self, animation: i32, to: [i32; 3]) -> Result<()> {
        self.trace
            .push(json!(["climb", animation, to, Vec::<String>::new()]));
        Ok(())
    }
    fn climb_ladder(&mut self, ladder: &Node, option: &str) -> Result<()> {
        self.trace
            .push(json!(["climbLadder", scenery(ladder), option]));
        Ok(())
    }
}

fn tile(v: &Value) -> [i32; 3] {
    let a = v.as_array().unwrap();
    [0, 1, 2].map(|i| a[i].as_i64().unwrap() as i32)
}

fn node(op: &Value) -> Node {
    Node {
        id: op["node"].as_i64().unwrap() as i32,
        location: tile(&op["at"]),
        rotation: op["rotation"].as_i64().unwrap_or(0) as i32,
    }
}

fn int(op: &Value, key: &str) -> i32 {
    op[key].as_i64().unwrap() as i32
}

/// The rows a registration records.
fn registration(class: &str) -> Vec<Value> {
    let rows = |keys: &[(i32, &str)], handler: &str| -> Vec<Value> {
        keys.iter()
            .map(|(id, key)| json!([id, key, handler]))
            .collect()
    };
    if class == wl::LEVER_CLASS {
        rows(Class::Lever.keys(), wl::LEVER_CLASS)
    } else {
        let mut out = rows(Class::Kbd.keys(), wl::KBD_CLASS);
        out.extend(rows(&wl::WILDERNESS_OWN_KEYS, wl::WILDERNESS_CLASS));
        out
    }
}

/// The interpreter's handle for the open file (EmptyPlugin's dialogue);
/// the component is not read.
fn file_button(w: &mut World, _component: i32, button: i32) -> std::result::Result<(), String> {
    let gate = w.file.clone().ok_or("Null")?;
    if gate.stage == wl::END_DIALOGUE {
        w.close();
        return Ok(());
    }
    if !w.topics.is_empty() && button >= 2 {
        let at = (button - 2) as usize;
        let stage = *w
            .topics
            .get(at)
            .ok_or("java.lang.IndexOutOfBoundsException")?;
        // Every GateDialogue topic skips the player's line.
        w.file.as_mut().unwrap().stage = stage;
        w.topics.clear();
        return file_button(w, _component, button);
    }
    wl::gate_dialogue(w, gate.callback, &gate.first_line, gate.stage).map_err(err)
}

fn err(e: Error) -> String {
    match e {
        Error::Null => "Null".into(),
        Error::Binding(t) => t,
    }
}

fn step(w: &mut World, op: &Value) -> std::result::Result<Value, String> {
    match op["op"].as_str().unwrap() {
        "register" => {
            let class = op["class"].as_str().unwrap();
            if class == wl::LEVER_CLASS {
                w.registered.push(wl::LEVER_CLASS);
                // ClassScanner.definePlugin(new LeverDialogue()): init().
                w.trace
                    .push(json!(["definePlugin", wl::LEVER_DIALOGUE_CLASS]));
                let key = 1 << 16 | java_hash(wl::LEVER_DIALOGUE_NAME);
                w.trace
                    .push(json!(["addDialogue", key, wl::LEVER_DIALOGUE_CLASS]));
                w.lever_dialogue = true;
            } else {
                w.registered.push(wl::KBD_CLASS);
                w.registered.push(wl::WILDERNESS_CLASS);
            }
            Ok(Value::Array(registration(class)))
        }
        "handle" => {
            let class = op["class"].as_str().unwrap();
            if !w.registered.contains(&class) {
                return Err("Null".into());
            }
            let class = Class::of_class(class).unwrap();
            wl::handle(w, class, &node(op), op["option"].as_str().unwrap())
                .map(Value::from)
                .map_err(err)
        }
        "destination" => {
            let class = Class::of_class(op["class"].as_str().unwrap()).unwrap();
            Ok(json!(wl::destination(class, &node(op))))
        }
        "define" => {
            w.listening = true;
            Ok(json!([["on", wl::GATES, wl::SCENERY, ["open"]]]))
        }
        "interact" => {
            let n = node(op);
            let option = op["option"].as_str().unwrap().to_lowercase();
            if !w.listening || !wl::GATES.contains(&n.id) || option != "open" {
                return Ok(json!("none"));
            }
            wl::gate_handle(w, &n).map(Value::from).map_err(err)
        }
        "pulse" => {
            let Some(pulse) = w.pulses.get(int(op, "index") as usize).cloned() else {
                return Ok(json!("none"));
            };
            wl::pulse(w, &pulse).map(Value::from).map_err(err)
        }
        "dialogue" => {
            if !w.lever_dialogue {
                return Ok(json!("none"));
            }
            let set = LeverSet::of_name(op["set"].as_str().unwrap()).unwrap();
            let id = int(op, "id");
            w.dialogue = Some(Lever { set, id, stage: 0 });
            wl::lever_open(w, set, id).map(Value::from).map_err(err)
        }
        "talk" => {
            let Some(d) = w.dialogue else {
                return Ok(json!("none"));
            };
            let stage =
                wl::lever_handle(w, d.set, d.id, d.stage, int(op, "button")).map_err(err)?;
            if let Some(open) = w.dialogue.as_mut() {
                open.stage = stage;
            }
            Ok(json!([true, stage]))
        }
        "file" => {
            if !w.file_open {
                return Ok(json!("none"));
            }
            file_button(w, int(op, "component"), int(op, "button"))?;
            Ok(json!(w.file.as_ref().unwrap().stage))
        }
        "at" => {
            w.player = tile(&op["at"]);
            Ok(Value::Null)
        }
        other => panic!("unknown op {other}"),
    }
}

pub fn replay(case: &Value) -> Value {
    let state = &case["state"];
    let mut w = World {
        player: tile(&state["player"]),
        flags: state.clone(),
        timers: state["timers"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t.as_str().unwrap().to_owned())
            .collect(),
        attributes: state["attributes"]
            .as_object()
            .unwrap()
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect(),
        registered: Vec::new(),
        lever_dialogue: false,
        listening: false,
        pulses: Vec::new(),
        dialogue: None,
        file: None,
        file_open: false,
        topics: Vec::new(),
        trace: Vec::new(),
    };
    let mut out = Vec::new();
    for op in case["ops"].as_array().unwrap() {
        w.trace.clear();
        let mut result = serde_json::Map::new();
        match step(&mut w, op) {
            Ok(v) => {
                result.insert("result".into(), v);
            }
            Err(e) => {
                result.insert("throws".into(), json!(e));
            }
        }
        result.insert("trace".into(), Value::Array(std::mem::take(&mut w.trace)));
        out.push(Value::Object(result));
    }
    Value::Array(out)
}
