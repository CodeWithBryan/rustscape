//! Native replay of the crafting leather corpus (leather crafting).
//!
//! The case's declared state answers every query, exactly as the oracle's
//! recording world does, and every recorded call is logged in the same form;
//! each operation's result and log must equal the original's.
use rs09_server::world::crafting_leather::{
    self as leather, CRAFTING, CraftPulse, DIALOGUE, DIALOGUE_CLASS, Error, HARD_LEATHER, HIDES,
    INTERFACE, INTERFACE_CLASS, Input, Kind, LEATHER, LEATHERS, LeatherDialogue, NEEDLE,
    PLUGIN_CLASS, Prompt, Result, SOFT, THREAD,
};
use serde_json::{Map, Value, json};

fn bits(v: f64) -> String {
    format!("d:{:016x}", v.to_bits())
}

/// The corpus's declared names (oracle/crafting-leather/cases.py); the
/// first case of the corpus compares them with the oracle's.
const NAMES: [(i32, &str); 25] = [
    (0, "Dwarf remains"),
    (1129, "Leather body"),
    (1059, "Leather gloves"),
    (1061, "Leather boots"),
    (1063, "Leather vambraces"),
    (1095, "Leather chaps"),
    (1169, "Coif"),
    (1167, "Leather cowl"),
    (1131, "Hardleather body"),
    (1065, "Green d'hide vamb"),
    (1099, "Green d'hide chaps"),
    (1135, "Green d'hide body"),
    (2487, "Blue d'hide vamb"),
    (2493, "Blue d'hide chaps"),
    (2499, "Blue d'hide body"),
    (2489, "Red d'hide vamb"),
    (2495, "Red d'hide chaps"),
    (2501, "Red d'hide body"),
    (2491, "Black d'hide vamb"),
    (2497, "Black d'hide chaps"),
    (2503, "Black d'hide body"),
    (1745, "Green dragon leather"),
    (2505, "Blue dragon leather"),
    (2507, "Red dragon leather"),
    (2509, "Black dragon leather"),
];

pub struct World {
    state: Map<String, Value>,
    trace: Vec<Value>,
    /// The attribute store's thread charges.
    charges: Option<i32>,
    input: Option<Prompt>,
    pulse: Option<CraftPulse>,
    dialogue: Option<LeatherDialogue>,
}
impl World {
    fn emit(&mut self, row: Value) {
        self.trace.push(row);
    }
    fn held(&self, id: i32) -> i64 {
        self.state["held"]
            .get(id.to_string())
            .and_then(Value::as_i64)
            .unwrap_or(0)
    }
    fn set_held(&mut self, id: i32, amount: i64) {
        let held = self.state["held"].as_object_mut().unwrap();
        held.insert(id.to_string(), json!(amount));
    }
    fn take(&mut self, id: i32, amount: i32) -> bool {
        let held = self.held(id);
        if held < i64::from(amount) {
            return false;
        }
        self.set_held(id, held - i64::from(amount));
        true
    }
    /// The case's own name or null for the id, else the declared table.
    fn declared(&self, id: i32) -> Option<String> {
        if let Some(renamed) = self.state["renamed"].get(id.to_string()) {
            return renamed.as_str().map(str::to_string);
        }
        NAMES
            .iter()
            .find(|(other, _)| *other == id)
            .map(|(_, name)| name.to_string())
    }
    fn run(&mut self, mut pulse: CraftPulse) -> Result<()> {
        // The pulse as constructed, then its start(), as the manager calls
        // it; the pulse is kept whether or not it is running.
        let (kind, of) = match pulse.kind {
            Kind::Soft(soft) => ("soft", Some(soft.name)),
            Kind::Hard => ("hard", None),
            Kind::Dragon(hide) => ("dragon", Some(hide.name)),
        };
        self.emit(json!([
            "run",
            kind,
            of,
            pulse.amount,
            pulse.ticks,
            !pulse.node,
            1,
            pulse.running
        ]));
        pulse.start(self)?;
        self.emit(json!(["started", pulse.running]));
        self.pulse = Some(pulse);
        Ok(())
    }
}

impl leather::Host for World {
    fn open_interface(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["open", id]));
        Ok(())
    }
    fn close_interface(&mut self) -> Result<()> {
        self.emit(json!(["close"]));
        Ok(())
    }
    fn open_chatbox(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["openChatbox", id]));
        Ok(())
    }
    fn close_chatbox(&mut self) -> Result<()> {
        self.emit(json!(["closeChatbox"]));
        Ok(())
    }
    fn open_dialogue(&mut self, dragon: Option<i32>) -> Result<()> {
        match dragon {
            None => self.emit(json!(["openDialogue", DIALOGUE, ["hard"]])),
            Some(used) => self.emit(json!(["openDialogue", DIALOGUE, ["dragon", used]])),
        }
        Ok(())
    }
    fn send_dialogue(&mut self, message: &str) -> Result<()> {
        self.emit(json!(["dialogue", [message]]));
        Ok(())
    }
    fn contains(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["contains", id, amount]));
        Ok(self.held(id) >= i64::from(amount))
    }
    fn amount(&mut self, id: i32) -> Result<i32> {
        self.emit(json!(["getAmount", id]));
        Ok(self.held(id) as i32)
    }
    fn remove(&mut self, id: i32, amount: i32) -> Result<bool> {
        let removed = self.take(id, amount);
        self.emit(json!(["remove", id, amount, removed]));
        Ok(removed)
    }
    fn add(&mut self, id: i32) -> Result<()> {
        let held = self.held(id);
        self.set_held(id, held + 1);
        self.emit(json!(["add", id, 1]));
        Ok(())
    }
    fn remove_item(&mut self, id: i32) -> Result<bool> {
        let removed = self.take(id, 1);
        self.emit(json!(["removeItem", id, 1, "INVENTORY", removed]));
        Ok(removed)
    }
    fn send_item_zoom(&mut self, item: i32, zoom: i32, interface: i32, child: i32) -> Result<()> {
        self.emit(json!(["itemZoom", item, zoom, interface, child]));
        Ok(())
    }
    fn send_string(&mut self, text: &str, interface: i32, child: i32) -> Result<()> {
        self.emit(json!(["string", text, interface, child]));
        Ok(())
    }
    fn level(&mut self) -> Result<i32> {
        self.emit(json!(["level", CRAFTING]));
        Ok(self.state["level"].as_i64().unwrap() as i32)
    }
    fn item_name(&mut self, id: i32) -> Result<Option<String>> {
        self.emit(json!(["name", id]));
        Ok(self.declared(id))
    }
    fn product_name(&mut self, id: i32) -> Result<Option<String>> {
        // Item.getName(): not recorded.
        Ok(self.declared(id))
    }
    fn send_message(&mut self, message: &str) -> Result<()> {
        self.emit(json!(["message", message]));
        Ok(())
    }
    fn api_send_message(&mut self, message: &str) -> Result<()> {
        self.emit(json!(["sendMessage", message]));
        Ok(())
    }
    fn send_input(&mut self, prompt: Prompt) -> Result<()> {
        let kind = match prompt {
            Prompt::Soft(_) | Prompt::Hard => "NUMERIC",
            Prompt::Dragon(_) => "AMOUNT",
        };
        self.emit(json!(["input", kind, "Enter the amount:"]));
        self.input = Some(prompt);
        Ok(())
    }
    fn run_pulse(&mut self, pulse: CraftPulse) -> Result<()> {
        self.run(pulse)
    }
    fn submit_individual_pulse(&mut self, pulse: CraftPulse) -> Result<()> {
        // The pinned body: `entity.pulseManager.run(pulse)`.
        self.run(pulse)
    }
    fn add_experience(&mut self, xp: f64) -> Result<()> {
        self.emit(json!(["xp", CRAFTING, bits(xp), true]));
        Ok(())
    }
    fn thread_charges(&mut self) -> Result<i32> {
        self.emit(json!([
            "getAttribute",
            "threadCharges",
            self.charges.is_none()
        ]));
        Ok(self.charges.unwrap_or(5))
    }
    fn set_thread_charges(&mut self, charges: i32) -> Result<()> {
        self.emit(json!(["setAttribute", "/save:threadCharges", charges]));
        self.charges = Some(charges);
        Ok(())
    }
    fn finish_task(&mut self, diary: i32, level: i32, index: i32) -> Result<()> {
        self.emit(json!(["diary", true, diary, "LUMBRIDGE", level, index]));
        Ok(())
    }
    fn animate(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["playerAnimate", id, 0, "MID"]));
        Ok(())
    }
    fn reset_animation(&mut self) -> Result<()> {
        self.emit(json!(["playerAnimate", -1, 0, "HIGH"]));
        Ok(())
    }
}

fn registrations() -> Value {
    json!([
        ["allowed", PLUGIN_CLASS, LEATHERS],
        ["addHandler", PLUGIN_CLASS, NEEDLE, 0],
        ["component", INTERFACE, INTERFACE_CLASS],
        ["dialogue", DIALOGUE, DIALOGUE_CLASS]
    ])
}

fn tables() -> Value {
    let mut rows: Vec<Value> = SOFT
        .iter()
        .map(|s| {
            let first = leather::soft_for_button(s.button).unwrap();
            json!([
                s.name,
                s.button,
                s.level,
                bits(s.experience),
                s.product,
                1,
                first.name
            ])
        })
        .collect();
    rows.extend(HIDES.iter().map(|h| {
        let first = leather::hide_for_leather(h.leather).unwrap();
        json!([
            h.name,
            h.leather,
            h.amount,
            h.product,
            h.level,
            bits(h.experience),
            first.name
        ])
    }));
    rows.push(json!([NEEDLE, THREAD, 1, LEATHER, HARD_LEATHER]));
    Value::Array(rows)
}

fn number(op: &Value, key: &str) -> i32 {
    op[key].as_i64().unwrap() as i32
}

fn step(world: &mut World, op: &Value) -> Result<Value> {
    match op["op"].as_str().unwrap() {
        "registrations" => Ok(registrations()),
        "tables" => Ok(tables()),
        "names" => Ok(NAMES.iter().map(|(id, name)| json!([id, name])).collect()),
        "set" => {
            for (key, value) in op["state"].as_object().unwrap() {
                world.state.insert(key.clone(), value.clone());
            }
            Ok(Value::Null)
        }
        // The event's base item is the one used with.
        "handle" => {
            leather::handle(world, number(op, "with"), number(op, "used")).map(|b| json!(b))
        }
        "button" => {
            leather::button(world, number(op, "opcode"), number(op, "button")).map(|b| json!(b))
        }
        "open" => {
            // A new instance; it is kept whether or not its open fails.
            let mut dialogue = LeatherDialogue::default();
            let leather = op["leather"].as_i64().map(|v| v as i32);
            let result = dialogue.open(world, op["kind"].as_str().unwrap(), leather);
            world.dialogue = Some(dialogue);
            result.map(|b| json!(b))
        }
        "choose" => {
            let Some(mut dialogue) = world.dialogue.take() else {
                return Ok(json!("no dialogue"));
            };
            let result = dialogue.handle(world, number(op, "button"));
            world.dialogue = Some(dialogue);
            result.map(|b| json!(b))
        }
        "decay" => leather::decay_thread(world).map(|()| Value::Null),
        "input" => {
            let Some(prompt) = world.input else {
                return Ok(json!("no input"));
            };
            let value = match &op["value"] {
                Value::String(text) => Input::Text(text.clone()),
                other => Input::Int(other.as_i64().unwrap() as i32),
            };
            leather::input(world, prompt, &value)?;
            Ok(Value::Null)
        }
        "pulse" => {
            let Some(mut pulse) = world.pulse.take() else {
                return Ok(json!("no pulse"));
            };
            let result = pulse
                .pulse(world)
                .map(|done| json!([done, 1, pulse.running]));
            world.pulse = Some(pulse);
            result
        }
        "stop" => {
            let Some(mut pulse) = world.pulse.take() else {
                return Ok(json!("no pulse"));
            };
            let result = pulse.stop(world).map(|()| json!(pulse.running));
            world.pulse = Some(pulse);
            result
        }
        other => panic!("unknown operation {other}"),
    }
}

/// Replays one case and returns its results in the corpus's form.
pub fn replay(case: &Value) -> Value {
    let state = case["state"].as_object().unwrap().clone();
    let charges = state["charges"].as_i64().map(|v| v as i32);
    let mut world = World {
        state,
        trace: Vec::new(),
        charges,
        input: None,
        pulse: None,
        dialogue: None,
    };
    let mut results = Vec::new();
    for op in case["ops"].as_array().unwrap() {
        world.trace.clear();
        let mut result = Map::new();
        match step(&mut world, op) {
            Ok(value) => result.insert("result".into(), value),
            Err(Error::Null) => result.insert("throws".into(), json!("Null")),
            Err(Error::Cast) => result.insert("throws".into(), json!("Cast")),
            Err(Error::Index) => result.insert("throws".into(), json!("Index")),
            Err(other) => panic!("binding failure: {other:?}"),
        };
        result.insert("trace".into(), Value::Array(world.trace.clone()));
        results.push(Value::Object(result));
    }
    Value::Array(results)
}
