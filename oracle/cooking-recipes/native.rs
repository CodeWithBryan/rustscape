//! Native replay of the cooking recipe corpus.
//!
//! The case's declared state answers every query, exactly as the oracle's
//! recording world does, and every recorded call is logged in the same form;
//! each operation's result and log must equal the original's.
use rs09_server::world::cooking_recipes::{
    self as recipes, Arg, CHURN_DIALOGUE, CHURNS, DoughDialogue, Error, Holder, Item, Listener,
    Mix, Pulse, Result, STEW_OBJECTS, WINE_PULSE_CLASS, WinePulse,
};
use serde_json::{Map, Value, json};
use std::collections::HashMap;

fn bits(v: f64) -> String {
    format!("d:{:016x}", v.to_bits())
}

/// The plugin a dialogue key opened.
enum Plugin {
    Churn,
}

pub struct World<'a> {
    state: Map<String, Value>,
    names: &'a Map<String, Value>,
    trace: Vec<Value>,
    file: Option<DoughDialogue>,
    plugin: Option<Plugin>,
    handler: Option<Mix>,
    pulse: Option<Pulse>,
    world: Option<WinePulse>,
    scripts: Vec<(Mix, i32)>,
}
impl World<'_> {
    fn emit(&mut self, row: Value) {
        self.trace.push(row);
    }
    fn key(holder: Holder) -> &'static str {
        match holder {
            Holder::Inventory => "held",
            Holder::Bank => "bank",
        }
    }
    fn amount_in(&self, key: &str, id: i32) -> i64 {
        self.state[key]
            .get(id.to_string())
            .and_then(Value::as_i64)
            .unwrap_or(0)
    }
    fn take(&mut self, key: &str, id: i32, amount: i32) -> bool {
        let held = self.amount_in(key, id);
        if held < i64::from(amount) {
            return false;
        }
        self.state[key]
            .as_object_mut()
            .unwrap()
            .insert(id.to_string(), json!(held - i64::from(amount)));
        true
    }
    fn give(&mut self, key: &str, id: i32, amount: i32) {
        let held = self.amount_in(key, id);
        self.state[key]
            .as_object_mut()
            .unwrap()
            .insert(id.to_string(), json!(held + i64::from(amount)));
    }
    fn number(&self, key: &str) -> i32 {
        self.state[key].as_i64().unwrap() as i32
    }
    /// An inventory addition succeeds while the declared room lasts.
    fn room(&mut self) -> bool {
        let room = self.number("room");
        if room <= 0 {
            return false;
        }
        self.state.insert("room".into(), json!(room - 1));
        true
    }
}

impl recipes::Host for World<'_> {
    fn level(&mut self, skill: i32) -> Result<i32> {
        self.emit(json!(["level", skill]));
        Ok(self.number("level"))
    }
    fn item_name(&mut self, id: i32) -> Result<Option<String>> {
        let key = id.to_string();
        let name = match self.state["names"].get(&key) {
            Some(own) => own,
            None => self.names.get(&key).unwrap_or(&Value::Null),
        };
        Ok(name.as_str().map(str::to_owned))
    }
    fn send_message(&mut self, text: &str) -> Result<()> {
        self.emit(json!(["message", text]));
        Ok(())
    }
    fn packet_message(&mut self, text: &str) -> Result<()> {
        self.emit(json!(["packetMessage", text]));
        Ok(())
    }
    fn send_dialogue(&mut self, text: &str) -> Result<()> {
        self.emit(json!(["dialogue", text]));
        Ok(())
    }
    fn send_item_dialogue(&mut self, item: i32, text: &str) -> Result<()> {
        self.emit(json!(["itemDialogue", item, text]));
        Ok(())
    }
    fn contains(&mut self, holder: Holder, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["contains", holder.name(), id, amount]));
        Ok(self.amount_in(Self::key(holder), id) >= i64::from(amount))
    }
    fn amount(&mut self, id: i32) -> Result<i32> {
        self.emit(json!(["getAmount", id]));
        Ok(self.amount_in("held", id) as i32)
    }
    fn remove_item(&mut self, id: i32, amount: i32) -> Result<bool> {
        let ok = self.take("held", id, amount);
        self.emit(json!(["removeItem", id, amount, ok]));
        Ok(ok)
    }
    fn add_item(&mut self, id: i32, amount: i32) -> Result<bool> {
        let ok = self.room();
        if ok {
            self.give("held", id, amount);
        }
        self.emit(json!(["addItem", id, amount, ok]));
        Ok(ok)
    }
    fn add_item_or_drop(&mut self, id: i32, amount: i32) -> Result<()> {
        self.give("held", id, amount);
        self.emit(json!(["addItemOrDrop", id, amount]));
        Ok(())
    }
    fn free_slots(&mut self) -> Result<i32> {
        self.emit(json!(["freeSlots"]));
        Ok(self.number("free"))
    }
    fn reward_xp(&mut self, skill: i32, xp: f64) -> Result<()> {
        self.emit(json!(["rewardXP", skill, bits(xp)]));
        Ok(())
    }
    fn add_experience(&mut self, skill: i32, xp: f64, player_mod: bool) -> Result<()> {
        self.emit(json!(["addExperience", skill, bits(xp), player_mod]));
        Ok(())
    }
    fn replace_slot(&mut self, slot: i32, id: i32, current: Item) -> Result<()> {
        self.take("held", current.id, 1);
        self.give("held", id, 1);
        self.emit(json!(["replaceSlot", slot, id, current.id]));
        Ok(())
    }
    fn attribute(&mut self, key: &str, default: bool) -> Result<bool> {
        self.emit(json!(["getAttribute", key]));
        match self.state["attributes"].get(key) {
            None | Some(Value::Null) => Ok(default),
            Some(Value::Bool(value)) => Ok(*value),
            Some(_) => Err(Error::Cast),
        }
    }
    fn set_attribute(&mut self, key: &str, value: i32) -> Result<()> {
        self.emit(json!(["setAttribute", key, value]));
        Ok(())
    }
    fn tutorial_stage(&mut self, stage: i32) -> Result<()> {
        self.emit(json!(["tutorialStage", stage, false]));
        Ok(())
    }
    fn inventory_remove(&mut self, id: i32) -> Result<bool> {
        let ok = self.take("held", id, 1);
        self.emit(json!(["invRemove", id, ok]));
        Ok(ok)
    }
    fn inventory_add(&mut self, id: i32) -> Result<bool> {
        let ok = self.room();
        if ok {
            self.give("held", id, 1);
        }
        self.emit(json!(["invAdd", id, ok]));
        Ok(ok)
    }
    fn slot(&mut self, holder: Holder, id: i32) -> Result<i32> {
        self.emit(json!(["getSlot", holder.name(), id]));
        Ok(if self.amount_in(Self::key(holder), id) > 0 {
            self.number("slot")
        } else {
            -1
        })
    }
    fn replace(&mut self, holder: Holder, id: i32, slot: i32) -> Result<()> {
        self.emit(json!(["replace", holder.name(), id, slot]));
        self.give(Self::key(holder), id, 1);
        Ok(())
    }
    fn ground_create(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["groundCreate", id, 1]));
        Ok(())
    }
    fn animate(&mut self, id: i32, high: bool) -> Result<()> {
        self.emit(json!([
            "animate",
            id,
            if high { json!("HIGH") } else { Value::Null }
        ]));
        Ok(())
    }
    fn next_int(&mut self, bound: i32) -> Result<i32> {
        let draws = self.state["draws"].as_array_mut().unwrap();
        if draws.is_empty() {
            return Err(Error::Index);
        }
        let value = draws.remove(0).as_i64().unwrap() as i32;
        self.emit(json!(["random", bound, value]));
        Ok(value)
    }
    fn resource_produced(
        &mut self,
        item: i32,
        amount: i32,
        source: Option<i32>,
        original: i32,
    ) -> Result<()> {
        let source = source.map_or(json!("player"), |id| json!(id));
        self.emit(json!(["resourceProduced", item, amount, source, original]));
        Ok(())
    }
    fn close_dialogue(&mut self) -> Result<()> {
        self.emit(json!(["closeDialogue"]));
        Ok(())
    }
    fn open_dough(&mut self, mut dialogue: DoughDialogue) -> Result<()> {
        self.emit(json!(["openFile", "DoughMakeDialogue"]));
        // The EmptyPlugin hands the file handle(0, 0 - 1).
        let opened = dialogue.handle(self, -1);
        self.file = Some(dialogue);
        opened
    }
    fn options(&mut self, title: &str, options: &[String]) -> Result<()> {
        self.emit(json!(["options", title, options]));
        Ok(())
    }
    fn end(&mut self) -> Result<()> {
        self.emit(json!(["end"]));
        Ok(())
    }
    fn run_pulse(&mut self, mut pulse: Pulse) -> Result<()> {
        self.emit(json!(["run", pulse.class(), pulse.delay]));
        pulse.start(self)?;
        self.emit(json!(["started", pulse.running]));
        self.pulse = Some(pulse);
        Ok(())
    }
    fn submit(&mut self, pulse: WinePulse) -> Result<()> {
        self.emit(json!(["submit", WINE_PULSE_CLASS, pulse.delay]));
        self.world = Some(pulse);
        Ok(())
    }
    fn open_mix(&mut self, mix: Mix) -> Result<()> {
        self.emit(json!(["open", "ONE_OPTION", [mix.product]]));
        self.handler = Some(mix);
        Ok(())
    }
    fn queue_mix(&mut self, delay: i32, mix: Mix, sets: i32) -> Result<()> {
        self.scripts.push((mix, sets));
        self.emit(json!(["queue", delay, "WEAK", false]));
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
    fn open_key(&mut self, key: i32, args: &[Arg]) -> Result<bool> {
        let all: Vec<Value> = args
            .iter()
            .map(|a| match a {
                Arg::Int(n) => json!(n),
                Arg::Text(t) => json!(t),
            })
            .collect();
        self.emit(json!(["openKey", key, all]));
        if key != CHURN_DIALOGUE {
            return Ok(false);
        }
        if !recipes::churn_dialogue_open(self)? {
            return Ok(false);
        }
        self.plugin = Some(Plugin::Churn);
        Ok(true)
    }
    fn open_chatbox(&mut self, interface: i32) -> Result<()> {
        self.emit(json!(["openChatbox", interface]));
        Ok(())
    }
    fn close_chatbox(&mut self) -> Result<()> {
        self.emit(json!(["closeChatbox"]));
        Ok(())
    }
}

fn number(op: &Value, key: &str) -> i32 {
    op[key].as_i64().unwrap() as i32
}
fn number_or(op: &Value, key: &str, fallback: i32) -> i32 {
    op.get(key)
        .and_then(Value::as_i64)
        .map_or(fallback, |n| n as i32)
}
fn item(op: &Value, prefix: &str) -> Item {
    Item {
        id: number(op, prefix),
        amount: number_or(op, &format!("{prefix}Amount"), 1),
        slot: number_or(op, &format!("{prefix}Slot"), -1),
    }
}
fn simple(class: &str) -> &str {
    class.rsplit('.').next().unwrap()
}

/// InteractionListeners' keys for the item type, in registration order:
/// a validated (Int) registration throws on a taken key or its flip, an
/// IntArray one overwrites.
fn listeners() -> (HashMap<(i32, i32), Listener>, Vec<Value>) {
    let mut keys = HashMap::new();
    let mut errors = Vec::new();
    let mut failed: Option<&str> = None;
    for listener in Listener::ALL {
        if failed == Some(listener.class()) {
            continue;
        }
        for used in listener.used() {
            for with in listener.with() {
                if listener.validated()
                    && (keys.contains_key(&(used, with)) || keys.contains_key(&(with, used)))
                {
                    failed = Some(listener.class());
                    errors.push(json!([
                        simple(listener.class()),
                        "java.lang.IllegalStateException"
                    ]));
                }
                if failed != Some(listener.class()) {
                    keys.insert((used, with), listener);
                }
            }
        }
    }
    (keys, errors)
}

fn step(world: &mut World, op: &Value) -> Result<Value> {
    match op["op"].as_str().unwrap() {
        "registrations" => {
            let mut all = Vec::new();
            for listener in Listener::ALL {
                all.push(json!([
                    simple(listener.class()),
                    "ITEM",
                    listener.used(),
                    listener.with(),
                    listener.validated()
                ]));
            }
            let mut handlers = vec![json!([
                "ChocolateBarCutter",
                recipes::items::CHOCOLATE_BAR,
                0,
                [recipes::items::KNIFE]
            ])];
            for object in STEW_OBJECTS {
                handlers.push(json!([
                    "MakeStewPlugin",
                    object,
                    2,
                    [recipes::items::UNCOOKED_STEW]
                ]));
            }
            let options: Vec<Value> = CHURNS
                .iter()
                .map(|c| json!([c, "option:churn", "DairyChurnOptionPlugin"]))
                .collect();
            Ok(json!({
                "listeners": all,
                "errors": listeners().1,
                "handlers": handlers,
                "options": options,
                "dialogues": [[CHURN_DIALOGUE, "DairyChurnDialogue"]],
            }))
        }
        "set" => {
            for (key, value) in op["state"].as_object().unwrap() {
                world.state.insert(key.clone(), value.clone());
            }
            Ok(Value::Null)
        }
        "use" => {
            let (used, with) = (item(op, "used"), item(op, "with"));
            let (keys, _) = listeners();
            for (first, second) in [(used, with), (with, used)] {
                if let Some(listener) = keys.get(&(first.id, second.id)) {
                    world.emit(json!(["listener", simple(listener.class())]));
                    return recipes::use_with(world, *listener, first, second).map(|b| json!(b));
                }
            }
            Ok(json!("unhandled"))
        }
        "handler" => {
            let (used, with, kind) = (number(op, "used"), number(op, "with"), number(op, "type"));
            if kind == 0 && with == recipes::items::CHOCOLATE_BAR && used == recipes::items::KNIFE {
                return recipes::chocolate_cutter(world).map(|b| json!(b));
            }
            if kind == 2 && STEW_OBJECTS.contains(&with) && used == recipes::items::UNCOOKED_STEW {
                return recipes::make_stew(world, used).map(|b| json!(b));
            }
            Ok(json!("unhandled"))
        }
        "option" => {
            if CHURNS.contains(&number(op, "id")) && op["option"] == "churn" {
                return recipes::churn(world).map(|b| json!(b));
            }
            Ok(json!("unhandled"))
        }
        "file" => {
            let Some(mut file) = world.file.take() else {
                return Ok(json!("no file"));
            };
            let handled = file.handle(world, number(op, "button"));
            world.file = Some(file);
            handled.map(|()| Value::Null)
        }
        "plugin" => match world.plugin {
            None => Ok(json!("no plugin")),
            Some(Plugin::Churn) => {
                recipes::churn_dialogue_handle(world, number(op, "button")).map(|b| json!(b))
            }
        },
        "pulse" => {
            let Some(mut pulse) = world.pulse.take() else {
                return Ok(json!("no pulse"));
            };
            let done = pulse.pulse(world);
            let result = done
                .clone()
                .map(|done| json!([done, pulse.delay, pulse.running]));
            world.pulse = Some(pulse);
            result
        }
        "stop" => {
            let Some(mut pulse) = world.pulse.take() else {
                return Ok(json!("no pulse"));
            };
            let stopped = pulse.stop(world);
            let result = json!([pulse.delay, pulse.running]);
            world.pulse = Some(pulse);
            stopped.map(|()| result)
        }
        "world" => {
            let Some(mut pulse) = world.world.take() else {
                return Ok(json!("no pulse"));
            };
            let done = pulse.pulse(world);
            let result = done.clone().map(|done| json!([done, pulse.delay]));
            world.world = Some(pulse);
            result
        }
        "create" => {
            let Some(mix) = world.handler.clone() else {
                return Ok(json!("no handler"));
            };
            recipes::mix_create(world, &mix, number(op, "amount"), number(op, "index"))?;
            Ok(Value::Null)
        }
        "getAll" => {
            let Some(mix) = world.handler.clone() else {
                return Ok(json!("no handler"));
            };
            recipes::mix_get_all(world, &mix, number(op, "index")).map(|n| json!(n))
        }
        "script" => {
            let n = op
                .get("n")
                .and_then(Value::as_i64)
                .unwrap_or(world.scripts.len() as i64 - 1);
            let Some((mix, sets)) = usize::try_from(n)
                .ok()
                .and_then(|n| world.scripts.get(n))
                .cloned()
            else {
                return Ok(json!("no script"));
            };
            recipes::mix_script(world, &mix, sets, number(op, "stage")).map(|b| json!(b))
        }
        other => panic!("unknown operation {other}"),
    }
}

/// Replays one case and returns its results in the corpus's form.
pub fn replay(case: &Value, names: &Map<String, Value>) -> Value {
    let mut world = World {
        state: case["state"].as_object().unwrap().clone(),
        names,
        trace: Vec::new(),
        file: None,
        plugin: None,
        handler: None,
        pulse: None,
        world: None,
        scripts: Vec::new(),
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
            Err(Error::Arithmetic) => result.insert("throws".into(), json!("Arithmetic")),
            Err(other) => panic!("binding failure: {other:?}"),
        };
        result.insert("trace".into(), Value::Array(world.trace.clone()));
        results.push(Value::Object(result));
    }
    Value::Array(results)
}
