//! Native replay of the dungeon entrances corpus (EdgevilleNodePlugin,
//! WildernessInterfacePlugin, the listener classes, KalphiteEntranceHandler
//! and SanibochPlugin).
//!
//! The case's declared state answers every query, exactly as the oracle's
//! recording world does, and every recorded call is logged in the same form;
//! each operation's result and log must equal the original's.
use rs09_server::world::dungeon_entrances::{
    self as de, Action, Class, Dialogue, Error, Host, Lambda, Listener, Node, Queued, Result,
};
use serde_json::{Map, Value, json};
use std::collections::HashMap;

struct World {
    objects: Map<String, Value>,
    player: [i32; 3],
    attributes: HashMap<String, Node>,
    components: Vec<i32>,
    inventory: Vec<i64>,
    option: String,
    listeners: HashMap<(i32, i32, String), Lambda>,
    action: Option<Action>,
    flags: Value,
    use_with: Vec<i32>,
    script: Option<Queued>,
    trace: Vec<Value>,
}

fn key([x, y, z]: [i32; 3]) -> String {
    format!("{x},{y},{z}")
}

impl Host for World {
    fn player_location(&mut self) -> Result<[i32; 3]> {
        Ok(self.player)
    }
    fn message(&mut self, text: &str) -> Result<()> {
        self.trace.push(json!(["message", text]));
        Ok(())
    }
    fn set_varp(&mut self, index: i32, value: i32, save: bool) -> Result<()> {
        self.trace.push(json!(["setVarp", index, value, save]));
        Ok(())
    }
    fn animate(&mut self, id: i32) -> Result<()> {
        self.trace.push(json!(["animate", id]));
        Ok(())
    }
    fn climb(&mut self, animation: Option<i32>, to: [i32; 3], messages: &[&str]) -> Result<()> {
        self.trace.push(json!(["climb", animation, to, messages]));
        Ok(())
    }
    fn climb_ladder(&mut self, ladder: &Node, option: &str) -> Result<()> {
        self.trace
            .push(json!(["climbLadder", ladder.id, ladder.location, option]));
        Ok(())
    }
    fn replace(&mut self, node: &Node, to: i32) -> Result<()> {
        self.trace
            .push(json!(["replace", node.id, node.location, to]));
        self.objects.insert(key(node.location), json!(to));
        Ok(())
    }
    fn replace_for(&mut self, node: &Node, to: i32, ticks: i32) -> Result<()> {
        self.trace
            .push(json!(["replaceFor", node.id, node.location, to, ticks]));
        self.objects.insert(key(node.location), json!(to));
        Ok(())
    }
    fn open_component(&mut self, id: i32) -> Result<()> {
        self.trace.push(json!(["openComponent", id]));
        Ok(())
    }
    fn close_interface(&mut self) -> Result<()> {
        self.trace.push(json!(["closeInterface"]));
        Ok(())
    }
    fn set_attribute(&mut self, key: &str, node: &Node) -> Result<()> {
        self.trace
            .push(json!(["setAttribute", key, format!("Scenery {}", node.id)]));
        self.attributes.insert(key.to_owned(), *node);
        Ok(())
    }
    fn attribute(&mut self, key: &str) -> Result<Option<Node>> {
        self.trace.push(json!(["getAttribute", key]));
        Ok(self.attributes.get(key).copied())
    }
    fn remove_attribute(&mut self, key: &str) -> Result<()> {
        self.trace.push(json!(["removeAttribute", key]));
        self.attributes.remove(key);
        Ok(())
    }
    fn autowalk(&mut self, door: &Node) -> Result<()> {
        self.trace.push(json!(["autowalk", door.id, door.location]));
        Ok(())
    }
    fn force_movement(
        &mut self,
        start: [i32; 3],
        end: [i32; 3],
        animation: i32,
        speed: i32,
    ) -> Result<()> {
        self.trace
            .push(json!(["forceMovement", start, end, animation, speed]));
        Ok(())
    }
    fn clear_end_animation(&mut self) -> Result<()> {
        self.trace.push(json!(["setEndAnimation", null]));
        Ok(())
    }
    fn play_audio(&mut self, id: i32, delay: i32, loops: i32, radius: i32) -> Result<()> {
        self.trace
            .push(json!(["playAudio", id, delay, loops, null, radius]));
        Ok(())
    }
    fn used_option(&mut self) -> Result<String> {
        self.trace.push(json!(["getUsedOption"]));
        Ok(self.option.clone())
    }
    fn replace_scenery(&mut self, node: &Node, with: i32, ticks: i32) -> Result<()> {
        self.trace.push(json!([
            "replaceScenery",
            node.id,
            node.location,
            with,
            ticks,
            null
        ]));
        self.objects.insert(key(node.location), json!(with));
        Ok(())
    }
    fn open_interface(&mut self, id: i32) -> Result<()> {
        self.trace.push(json!(["openInterface", id]));
        Ok(())
    }
    fn send_player_dialogue(&mut self, msg: &str, expr: &'static str, hide: bool) -> Result<()> {
        self.trace
            .push(json!(["sendPlayerDialogue", msg, expr, hide]));
        Ok(())
    }
    fn send_dialogue(&mut self, message: &str) -> Result<()> {
        self.trace.push(json!(["sendDialogue", message]));
        Ok(())
    }
    fn add_dialogue_action(&mut self, action: Action) -> Result<()> {
        self.trace.push(json!(["addDialogueAction"]));
        self.action = Some(action);
        Ok(())
    }
    fn in_inventory(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.trace.push(json!(["inInventory", id, amount]));
        Ok(self.inventory.contains(&(id as i64)))
    }
    fn lumbridge_rope(&mut self) -> Result<bool> {
        self.trace.push(json!(["hasTiedLumbridgeRope"]));
        Ok(self.flags["rope"].as_bool().unwrap_or(false))
    }
    fn set_teleport(&mut self, to: [i32; 3]) -> Result<()> {
        self.trace.push(json!(["setTeleportLocation", to]));
        Ok(())
    }
    fn send_string(&mut self, text: &str, interface: i32, child: i32) -> Result<()> {
        self.trace
            .push(json!(["sendString", text, interface, child]));
        Ok(())
    }
    fn free_slots(&mut self) -> Result<i32> {
        self.trace.push(json!(["freeSlots"]));
        Ok(self.flags["freeSlots"].as_i64().unwrap_or(28) as i32)
    }
    fn inventory_add(&mut self, ids: &[i32]) -> Result<bool> {
        self.trace.push(json!(["inventoryAdd", ids]));
        Ok(self.flags["addSucceeds"].as_bool().unwrap_or(true))
    }
    fn inventory_remove(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.trace.push(json!(["inventoryRemove", id, amount]));
        Ok(self.flags["removeSucceeds"].as_bool().unwrap_or(true))
    }
    fn lock(&mut self, ticks: i32) -> Result<()> {
        self.trace.push(json!(["lock", ticks]));
        Ok(())
    }
    fn teleport_pulse(&mut self, delay: i32, to: Option<[i32; 3]>) -> Result<()> {
        // The recording pulser: the submit, then the pulse's first cycle.
        self.trace.push(json!(["submit", delay]));
        self.trace.push(json!(["setTeleportLocation", to]));
        self.trace.push(json!(["pulsed", true]));
        Ok(())
    }
    fn has_space_for(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.trace.push(json!(["hasSpaceFor", id, amount]));
        Ok(self.flags["hasSpace"].as_bool().unwrap_or(true))
    }
    fn add_item(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.trace.push(json!(["addItem", id, amount]));
        Ok(self.flags["addSucceeds"].as_bool().unwrap_or(true))
    }
    fn animate_api(&mut self, id: i32, forced: bool) -> Result<()> {
        self.trace.push(json!(["animateApi", id, forced]));
        Ok(())
    }
    fn lock_api(&mut self, ticks: i32) -> Result<()> {
        self.trace.push(json!(["lockApi", ticks]));
        Ok(())
    }
    fn face(&mut self, node: &Node, duration: i32) -> Result<()> {
        self.trace
            .push(json!(["face", node.id, node.location, duration]));
        Ok(())
    }
    fn queue_script(
        &mut self,
        delay: i32,
        strength: &'static str,
        persist: bool,
        script: Queued,
    ) -> Result<()> {
        self.trace
            .push(json!(["queueScript", delay, strength, persist]));
        self.script = Some(script);
        Ok(())
    }
    fn delay_script(&mut self, ticks: i32) -> Result<bool> {
        self.trace.push(json!(["delayScript", ticks]));
        Ok(false)
    }
    fn stop_executing(&mut self) -> Result<bool> {
        self.trace.push(json!(["stopExecuting"]));
        Ok(true)
    }
    fn pathable_random(
        &mut self,
        radius: i32,
        center: [i32; 3],
        attempts: i32,
    ) -> Result<[i32; 3]> {
        self.trace
            .push(json!(["pathableRandom", radius, center, attempts]));
        let at = self.flags["pathable"].as_array().ok_or(Error::Null)?;
        Ok([0, 1, 2].map(|i| at[i].as_i64().unwrap() as i32))
    }
    fn produce_ground_item(&mut self, id: i32, amount: i32, at: [i32; 3]) -> Result<()> {
        self.trace
            .push(json!(["produceGroundItem", id, amount, at]));
        Ok(())
    }
    fn interpreter_open(&mut self, key: i32, stage: i32) -> Result<()> {
        self.trace
            .push(json!(["interpreterOpen", key, ["null", stage]]));
        Ok(())
    }
    fn open_dialogue(&mut self, dialogue: Dialogue, args: &[bool]) -> Result<()> {
        let d = match dialogue {
            Dialogue::Key(k) => json!(k),
            Dialogue::KnockAtBankDoor => json!("KnockAtBankDoor"),
        };
        self.trace.push(json!(["openDialogue", d, args]));
        Ok(())
    }
}

fn tile(v: &Value) -> [i32; 3] {
    let at = v.as_array().unwrap();
    [0, 1, 2].map(|i| at[i].as_i64().unwrap() as i32)
}

fn node(op: &Value) -> Node {
    Node {
        id: op["node"].as_i64().unwrap() as i32,
        location: tile(&op["at"]),
        rotation: op["rotation"].as_i64().unwrap_or(0) as i32,
    }
}

fn class(op: &Value) -> Class {
    Class::of_class(op["class"].as_str().unwrap()).unwrap()
}

fn step(w: &mut World, op: &Value) -> Result<Value> {
    match op["op"].as_str().unwrap() {
        "register" => {
            let name = op["class"].as_str().unwrap();
            if name == de::WILDERNESS_CLASS {
                w.components.push(de::WARNING);
                return Ok(json!([["component", de::WARNING]]));
            }
            let class = class(op);
            let mut rows: Vec<Value> = class
                .use_with()
                .iter()
                .map(|(id, kind, allowed)| json!(["useWith", id, kind, allowed]))
                .collect();
            if !class.use_with().is_empty() {
                w.use_with = class.use_with().iter().map(|(id, ..)| *id).collect();
            }
            rows.extend(
                class
                    .npc_keys()
                    .iter()
                    .map(|(id, key)| json!(["npc", id, key])),
            );
            rows.extend(class.keys().iter().map(|(id, key)| json!([id, key])));
            Ok(Value::Array(rows))
        }
        "handle" => {
            de::handle(w, class(op), &node(op), op["option"].as_str().unwrap()).map(Value::from)
        }
        "destination" => {
            Ok(de::destination(class(op), &node(op)).map_or(Value::Null, |at| json!(at)))
        }
        "button" => {
            let id = op["component"].as_i64().unwrap() as i32;
            if !w.components.contains(&id) {
                return Err(Error::Null);
            }
            de::warning_button(w, op["button"].as_i64().unwrap() as i32).map(Value::from)
        }
        "define" => {
            let name = op["class"].as_str().unwrap();
            let listener = Listener::ALL
                .into_iter()
                .find(|l| l.class() == name)
                .unwrap();
            let mut rows = Vec::new();
            for r in listener.registrations() {
                rows.push(json!(["listen", r.ids, r.kind, r.options, r.lambda.name()]));
                for id in r.ids {
                    for o in r.options {
                        w.listeners
                            .insert((r.kind, *id, o.to_lowercase()), r.lambda);
                    }
                }
            }
            Ok(Value::Array(rows))
        }
        "interact" => {
            let option = op["option"].as_str().unwrap().to_lowercase();
            let id = op["node"].as_i64().unwrap() as i32;
            let kind = op["type"].as_i64().unwrap() as i32;
            match w.listeners.get(&(kind, id, option.clone())).copied() {
                None => Ok(json!("none")),
                Some(lambda) => {
                    w.option = option;
                    de::interact(w, lambda, &node(op)).map(Value::from)
                }
            }
        }
        "use" => {
            let with = node(op);
            if !w.use_with.contains(&with.id) {
                return Ok(json!("none"));
            }
            let item = (
                op["item"].as_i64().unwrap() as i32,
                op["amount"].as_i64().unwrap() as i32,
            );
            de::use_rope(w, item, &with).map(Value::from)
        }
        "script" => {
            let script = w.script.ok_or(Error::Null)?;
            de::script(w, script, op["stage"].as_i64().unwrap() as i32).map(Value::from)
        }
        "dialogueAction" => {
            let action = w.action.ok_or(Error::Null)?;
            de::dialogue_action(w, action, op["button"].as_i64().unwrap() as i32)
                .map(|()| Value::Null)
        }
        "at" => {
            w.player = tile(&op["at"]);
            Ok(Value::Null)
        }
        "attribute" => {
            w.attributes
                .insert(op["key"].as_str().unwrap().to_owned(), node(op));
            Ok(Value::Null)
        }
        other => panic!("unknown op {other}"),
    }
}

pub fn replay(case: &Value) -> Value {
    let mut w = World {
        objects: case["state"]["objects"].as_object().unwrap().clone(),
        player: tile(&case["state"]["player"]),
        attributes: HashMap::new(),
        components: Vec::new(),
        inventory: case["state"]["inventory"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_i64().unwrap())
            .collect(),
        option: "INVALID".into(),
        listeners: HashMap::new(),
        action: None,
        flags: case["state"].clone(),
        use_with: Vec::new(),
        script: None,
        trace: Vec::new(),
    };
    let mut results = Vec::new();
    for op in case["ops"].as_array().unwrap() {
        w.trace.clear();
        let mut result = Map::new();
        match step(&mut w, op) {
            Ok(value) => {
                result.insert("result".into(), value);
            }
            Err(Error::Null) => {
                result.insert("throws".into(), json!("Null"));
            }
            Err(e) => panic!("{e:?}"),
        }
        result.insert("trace".into(), Value::Array(std::mem::take(&mut w.trace)));
        results.push(Value::Object(result));
    }
    Value::Array(results)
}
