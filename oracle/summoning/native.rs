//! Native replay of the summoning creation corpus.
//!
//! The case's declared state answers every query, exactly as the oracle's
//! recording world does, and every recorded call is logged in the same form;
//! each operation's result and log must equal the original's.
use rs09_server::world::summoning::{
    burden,
    creation::{
        self as creation, Arg, Base, CreatePulse, Error, Host, Input, Object, Prompt, Registration,
        Result,
    },
    data, incubator, pets, training_room,
};
use serde_json::{Map, Value, json};

const OBELISK_HANDLER: &str =
    "content.global.skill.summoning.SummoningCreationPlugin$ObeliskHandler";
const CREATION: &str = "content.global.skill.summoning.SummoningCreationPlugin";
const OPTION: &str = "content.global.skill.summoning.ObeliskOptionPlugin";

fn bits(v: f64) -> String {
    format!("d:{:016x}", v.to_bits())
}

pub struct World {
    state: Map<String, Value>,
    trace: Vec<Value>,
    input: Option<Pending>,
    pulse: Option<CreatePulse>,
    /// The player's IncubatorTimer, when one runs.
    incubator: Option<incubator::Incubator>,
}
/// The last amount prompt's handler: SummoningCreator's or BurdenInterfacePlugin's.
enum Pending {
    Creation(Prompt),
    Burden(burden::Prompt<(i32, i32)>),
}

impl World {
    fn slots(&self, withdraw: bool) -> &Vec<Value> {
        self.state[if withdraw { "beast" } else { "inventory" }]
            .as_array()
            .unwrap()
    }
    fn emit(&mut self, row: Value) {
        self.trace.push(row);
    }
    fn number(&self, key: &str) -> i32 {
        self.state[key].as_i64().unwrap() as i32
    }
    fn held(&self, id: i32) -> i32 {
        self.state["held"][id.to_string()].as_i64().unwrap_or(0) as i32
    }
    fn set_held(&mut self, id: i32, amount: i32) {
        self.state["held"][id.to_string()] = json!(amount);
    }
}

fn items(items: &[(i32, i32)]) -> Value {
    Value::Array(items.iter().map(|(i, a)| json!([i, a])).collect())
}

impl Host for World {
    fn open_interface(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["open", id]));
        Ok(())
    }
    fn close_interface(&mut self) -> Result<()> {
        self.emit(json!(["close"]));
        Ok(())
    }
    fn run_script(&mut self, id: i32, types: &str, args: &[Arg]) -> Result<()> {
        let args: Vec<Value> = args
            .iter()
            .map(|a| match a {
                Arg::Int(i) => json!(i),
                Arg::Text(t) => json!(t),
            })
            .collect();
        self.emit(json!(["runScript", id, types, args]));
        Ok(())
    }
    fn iface_settings(
        &mut self,
        hash: i32,
        child: i32,
        iface: i32,
        offset: i32,
        length: i32,
    ) -> Result<()> {
        self.emit(json!(["ifaceSettings", hash, child, iface, offset, length]));
        Ok(())
    }
    fn send_message(&mut self, message: &str) -> Result<()> {
        self.emit(json!(["message", message]));
        Ok(())
    }
    fn static_level(&mut self) -> Result<i32> {
        self.emit(json!(["staticLevel", creation::SUMMONING]));
        Ok(self.number("static"))
    }
    fn level(&mut self) -> Result<i32> {
        self.emit(json!(["level", creation::SUMMONING]));
        Ok(self.number("level"))
    }
    fn set_level(&mut self, level: i32) -> Result<()> {
        self.emit(json!(["setLevel", creation::SUMMONING, level]));
        self.state.insert("level".into(), json!(level));
        Ok(())
    }
    fn contains(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["contains", id, amount]));
        Ok(self.held(id) >= amount)
    }
    fn remove_all(&mut self, list: &[(i32, i32)]) -> Result<bool> {
        let mut all = true;
        for &(id, amount) in list {
            let held = self.held(id);
            if held < amount {
                all = false;
            } else {
                self.set_held(id, held - amount);
            }
        }
        self.emit(json!(["remove", items(list), all]));
        Ok(all)
    }
    fn add(&mut self, id: i32, amount: i32) -> Result<()> {
        let held = self.held(id);
        self.set_held(id, held + amount);
        self.emit(json!(["add", id, amount]));
        Ok(())
    }
    fn add_experience(&mut self, xp: f64) -> Result<()> {
        self.emit(json!(["xp", creation::SUMMONING, bits(xp), true]));
        Ok(())
    }
    fn lock(&mut self, ticks: i32) -> Result<()> {
        self.emit(json!(["lock", ticks]));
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
    fn visualize(&mut self, animation: i32, graphics: i32) -> Result<()> {
        self.emit(json!(["visualize", animation, graphics, 0, 0]));
        Ok(())
    }
    fn play_audio(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["audio", id, 0, 1]));
        Ok(())
    }
    fn object_at(&mut self, [x, y, z]: [i32; 3]) -> Result<Option<Object>> {
        self.emit(json!(["getObject", x, y, z]));
        Ok(self.state["object"].as_i64().map(|id| Object {
            id: id as i32,
            location: [x, y, z],
        }))
    }
    fn scenery_animation(&mut self, object: Object, animation: i32) -> Result<()> {
        let [x, y, z] = object.location;
        self.emit(json!([
            "sceneryAnimation",
            object.id,
            x,
            y,
            z,
            animation,
            0,
            "MID"
        ]));
        Ok(())
    }
    fn dispatch_recharge(&mut self, obelisk: i32) -> Result<()> {
        self.emit(json!(["dispatch", "SummoningPointsRechargeEvent", obelisk]));
        Ok(())
    }
    fn cs2_map(&mut self, id: i32) -> Result<Option<std::collections::HashMap<i32, String>>> {
        self.emit(json!(["cs2", id]));
        Ok(match &self.state["cs2"] {
            Value::Object(map) => Some(
                map.iter()
                    .map(|(k, v)| (k.parse().unwrap(), v.as_str().unwrap().to_owned()))
                    .collect(),
            ),
            _ => None,
        })
    }
    fn examine(&mut self, id: i32) -> Result<Option<String>> {
        self.emit(json!(["examine", id]));
        Ok(self.state["examine"][id.to_string()]
            .as_str()
            .map(String::from))
    }
    fn send_input(&mut self, prompt: Prompt) -> Result<()> {
        self.emit(json!(["input", "NUMERIC", "Enter the amount:"]));
        self.input = Some(Pending::Creation(prompt));
        Ok(())
    }
    fn run_pulse(&mut self, mut pulse: CreatePulse) -> Result<()> {
        let name = match pulse.node.base {
            Base::Pouch(p) => p.name,
            Base::Scroll(s) => s.name,
        };
        let (id, amount) = pulse.node.product;
        self.emit(json!([
            "run",
            name,
            pulse.node.is_pouch(),
            items(&pulse.node.required),
            [id, amount],
            bits(pulse.node.experience),
            pulse.node.level,
            pulse.amount,
            pulse.object.map(|o| o.id),
            pulse.delay,
            pulse.running
        ]));
        pulse.start(self)?;
        self.emit(json!(["started", pulse.running]));
        self.pulse = Some(pulse);
        Ok(())
    }
}

impl burden::Host for World {
    type Item = (i32, i32);
    fn has_familiar(&mut self) -> Result<bool> {
        Ok(!self.state["familiar"].is_null())
    }
    fn is_burden_beast(&mut self) -> Result<bool> {
        Ok(self.state["familiar"] == "burden")
    }
    fn capacity(&mut self, withdraw: bool) -> Result<i32> {
        Ok(self.slots(withdraw).len() as i32)
    }
    fn get(&mut self, withdraw: bool, slot: i32) -> Result<Option<(i32, i32)>> {
        let row = &self.slots(withdraw)[slot as usize];
        Ok((!row.is_null()).then(|| {
            (
                row[0].as_i64().unwrap() as i32,
                row[1].as_i64().unwrap() as i32,
            )
        }))
    }
    fn amount(&mut self, withdraw: bool, item: Option<&(i32, i32)>) -> Result<i32> {
        let Some(&(id, _)) = item else { return Ok(0) };
        Ok(self
            .slots(withdraw)
            .iter()
            .filter(|row| !row.is_null() && row[0].as_i64() == Some(id as i64))
            .map(|row| row[1].as_i64().unwrap() as i32)
            .sum())
    }
    fn transfer(&mut self, item: Option<(i32, i32)>, amount: i32, withdraw: bool) -> Result<()> {
        self.emit(json!([
            "transfer",
            item.map(|(i, a)| json!([i, a])),
            amount,
            withdraw
        ]));
        Ok(())
    }
    fn withdraw_all(&mut self) -> Result<()> {
        self.emit(json!(["withdrawAll"]));
        Ok(())
    }
    fn examine(&mut self, item: &(i32, i32)) -> Result<Option<String>> {
        Host::examine(self, item.0)
    }
    fn send_message(&mut self, message: &str) -> Result<()> {
        Host::send_message(self, message)
    }
    fn send_input(&mut self, prompt: burden::Prompt<(i32, i32)>) -> Result<()> {
        self.emit(json!(["input", "NUMERIC", "Enter the amount:"]));
        self.input = Some(Pending::Burden(prompt));
        Ok(())
    }
}

/// The training room's queries, answered from the case like the oracle's adapters.
impl training_room::Host for World {
    type Error = Error;
    fn quest_stage(&mut self) -> Result<i32> {
        self.emit(json!(["questStage"]));
        Ok(self.number("stage"))
    }
    fn set_varp(&mut self, idx: i32, value: i32, save: bool) -> Result<()> {
        self.emit(json!(["setVarp", idx, value, save]));
        Ok(())
    }
    fn message(&mut self, text: &str) -> Result<()> {
        self.emit(json!(["message", text]));
        Ok(())
    }
    fn attribute(&mut self, key: &str) -> Result<bool> {
        self.emit(json!(["getAttribute", key]));
        Ok(self
            .state
            .get("attrs")
            .and_then(|a| a[key].as_bool())
            .unwrap_or(false))
    }
    fn set_attribute(&mut self, key: &str) -> Result<()> {
        self.emit(json!(["setAttribute", key, true]));
        let stored = key.strip_prefix("/save:").unwrap_or(key);
        let attrs = self.state.entry("attrs").or_insert_with(|| json!({}));
        attrs[stored] = json!(true);
        Ok(())
    }
    fn in_cutscene(&mut self) -> Result<bool> {
        self.emit(json!(["getAttribute", "in-cutscene"]));
        Ok(self.state.get("inCutscene") == Some(&json!(true)))
    }
    fn cutscene_stop(&mut self) -> Result<()> {
        self.emit(json!(["cutsceneStop", true]));
        Ok(())
    }
    fn remove(&mut self, item: (i32, i32)) -> Result<bool> {
        Host::remove_all(self, &[item])
    }
    fn contains(&mut self, (id, amount): (i32, i32)) -> Result<bool> {
        Host::contains(self, id, amount)
    }
    fn has_space_for(&mut self, (id, amount): (i32, i32)) -> Result<bool> {
        self.emit(json!(["hasSpaceFor", id, amount]));
        Ok(self.state.get("space") != Some(&json!(false)))
    }
    fn add(&mut self, (id, amount): (i32, i32)) -> Result<bool> {
        Host::add(self, id, amount).map(|()| true)
    }
    fn has_familiar(&mut self) -> Result<bool> {
        Ok(!self.state.get("familiar").is_none_or(Value::is_null))
    }
    fn climb_ladder(&mut self, object: i32, option: &str) -> Result<()> {
        self.emit(json!(["climbLadder", object, option]));
        Ok(())
    }
    fn climb(&mut self, animation: i32, [x, y, z]: [i32; 3]) -> Result<()> {
        self.emit(json!(["climb", animation, x, y, z, 0]));
        Ok(())
    }
    fn send_dialogue(&mut self, lines: &[&str]) -> Result<()> {
        self.emit(json!(["sendDialogue", lines]));
        Ok(())
    }
    fn send_player_dialogue(&mut self, lines: &[&str]) -> Result<()> {
        self.emit(json!(["sendDialogues", 0, null, lines]));
        Ok(())
    }
    fn activity_start(&mut self, name: &str) -> Result<()> {
        self.emit(json!(["activityStart", name, false, 0]));
        Ok(())
    }
}

impl pets::Host for World {
    fn eat(&mut self, food: i32) -> pets::Result<()> {
        self.emit(json!(["eat", food]));
        Ok(())
    }
    fn summon(&mut self, item: pets::Item, pet: bool) -> pets::Result<()> {
        self.emit(json!(["summon", item.id, item.amount, pet]));
        Ok(())
    }
    fn inventory_remove(&mut self, item: pets::Item) -> pets::Result<bool> {
        Host::remove_all(self, &[(item.id, item.amount)])
            .map_err(|e| pets::Error::Binding(format!("{e:?}")))
    }
    fn send_dialogues(&mut self, lines: &[&str]) -> pets::Result<()> {
        self.emit(json!(["sendDialogues", 0, null, lines]));
        Ok(())
    }
    fn definition_exists(&mut self, id: i32) -> pets::Result<bool> {
        Ok(!self
            .state
            .get("missingDefs")
            .and_then(Value::as_array)
            .is_some_and(|m| m.contains(&json!(id))))
    }
    fn put_handler(&mut self, id: i32, key: &str) -> pets::Result<()> {
        self.emit(json!(["putHandler", id, key, pets::ITEM_OPTION_CLASS]));
        Ok(())
    }
}

fn pet_step(w: &mut World, op: &Value) -> pets::Result<Value> {
    match op["op"].as_str().unwrap() {
        "petRegister" => {
            pets::register_item_options(w)?;
            let added: Vec<Value> = pets::FEED_NPCS
                .iter()
                .map(|id| json!([id, pets::NPC_TYPE, true]))
                .collect();
            Ok(json!([&pets::FEED_FOODS[..], added]))
        }
        "feed" => {
            let with = match op["with"].as_str().unwrap() {
                "pet" => pets::UsedWith::Pet,
                "familiar" => pets::UsedWith::Familiar,
                _ => pets::UsedWith::NotFamiliar,
            };
            pets::feed(w, with, int(op, "food")).map(Value::Bool)
        }
        _ => {
            let item = pets::Item {
                id: int(op, "id"),
                amount: int(op, "amount"),
                slot: -1,
            };
            pets::item_option(w, item, op["option"].as_str().unwrap()).map(Value::Bool)
        }
    }
}

fn registrations() -> Value {
    let mut defined = Vec::new();
    let mut handlers = Vec::new();
    let mut components = Vec::new();
    let mut options = Vec::new();
    for r in creation::registrations() {
        match r {
            Registration::Component(id) => components.push(json!(["component", id, CREATION])),
            Registration::Define(class) => defined.push(json!(["defined", class])),
            Registration::Obelisk(id) => handlers.push(json!([
                "addHandler",
                OBELISK_HANDLER,
                id,
                2,
                &creation::OBELISK_ITEMS[..]
            ])),
            Registration::Option(name) => options.push(json!(["option", name, OPTION])),
        }
    }
    for id in [burden::STORE_INTERFACE, burden::WITHDRAW_INTERFACE] {
        components.push(json!(["component", id, burden::CLASS]));
    }
    for (id, key) in training_room::OPTIONS {
        options.push(json!([
            "option",
            format!("{id}:{key}"),
            training_room::CLASS
        ]));
    }
    Value::Array([defined, handlers, components, options].concat())
}

fn tables() -> Value {
    let pouches: Vec<Value> = data::POUCHES
        .iter()
        .map(|p| {
            json!([
                p.name,
                p.slot,
                p.pouch_id,
                p.level,
                bits(p.experience),
                items(p.items)
            ])
        })
        .collect();
    let scrolls: Vec<Value> = data::SCROLLS
        .iter()
        .map(|s| {
            json!([
                s.name,
                s.slot,
                s.item_id,
                bits(s.experience),
                s.level,
                s.items
            ])
        })
        .collect();
    let lookups: Vec<Value> = (-2..=80)
        .map(|i| {
            json!([
                i,
                data::pouch_for_slot(i).map(|p| p.name),
                data::scroll_for_slot(i).map(|s| s.name)
            ])
        })
        .collect();
    let for_pouch: Vec<Value> = [-1, 0, 12047, 12043, 12019, 12007, 12790, 12776, 12155]
        .into_iter()
        .chain(data::POUCHES.iter().map(|p| p.pouch_id))
        .map(|id| json!([id, data::scroll_for_pouch(id).map(|s| s.name)]))
        .collect();
    json!([pouches, scrolls, lookups, for_pouch])
}

fn int(op: &Value, key: &str) -> i32 {
    op[key].as_i64().unwrap() as i32
}

fn step(w: &mut World, op: &Value) -> Result<Value> {
    match op["op"].as_str().unwrap() {
        "petRegister" | "feed" | "petOption" => pet_step(w, op).map_err(|e| match e {
            pets::Error::Null => Error::Null,
            pets::Error::Cast => Error::Cast,
            pets::Error::Binding(s) => panic!("binding failure: {s}"),
        }),
        "registrations" => Ok(registrations()),
        "tables" => Ok(tables()),
        "set" => {
            for (k, v) in op["state"].as_object().unwrap() {
                w.state.insert(k.clone(), v.clone());
            }
            Ok(Value::Null)
        }
        "button" => creation::handle(
            w,
            int(op, "component"),
            int(op, "opcode"),
            int(op, "button"),
            int(op, "slot"),
        )
        .map(Value::Bool),
        "burden" => burden::handle(
            w,
            int(op, "component"),
            int(op, "opcode"),
            int(op, "button"),
            int(op, "slot"),
        )
        .map(Value::Bool),
        "option" => creation::obelisk_option(w, int(op, "id"), op["option"].as_str().unwrap())
            .map(Value::Bool),
        "room" => training_room::handle(
            w,
            int(op, "id"),
            [int(op, "x"), int(op, "y"), int(op, "z")],
            op["option"].as_str().unwrap(),
        )
        .map(Value::Bool),
        // The first registered handler: ObeliskHandler on the first obelisk.
        "use" => creation::obelisk_use(w).map(Value::Bool),
        "input" => {
            let Some(prompt) = w.input.take() else {
                return Ok(json!("no input"));
            };
            let value = match &op["value"] {
                Value::Number(n) => Input::Int(n.as_i64().unwrap() as i32),
                other => Input::Text(other.as_str().unwrap().to_owned()),
            };
            let answered = match prompt {
                Pending::Creation(p) => {
                    w.input = Some(Pending::Creation(p));
                    creation::input(w, p, &value)
                }
                Pending::Burden(p) => {
                    w.input = Some(Pending::Burden(p.clone()));
                    burden::input(w, p, &value)
                }
            };
            answered.map(|()| Value::Null)
        }
        "pulse" => {
            let Some(mut pulse) = w.pulse.take() else {
                return Ok(json!("no pulse"));
            };
            let done = pulse.pulse(w);
            let row = done.map(|done| json!([done, pulse.delay, pulse.running]));
            w.pulse = Some(pulse);
            row
        }
        "stop" => {
            let Some(mut pulse) = w.pulse.take() else {
                return Ok(json!("no pulse"));
            };
            let stopped = pulse.stop(w);
            let row = stopped.map(|()| json!(pulse.running));
            w.pulse = Some(pulse);
            row
        }
        other => panic!("unknown op {other}"),
    }
}

pub fn replay(case: &Value) -> Value {
    let mut world = World {
        state: case["state"].as_object().unwrap().clone(),
        trace: Vec::new(),
        input: None,
        pulse: None,
        incubator: None,
    };
    let mut results = Vec::new();
    for op in case["ops"].as_array().unwrap() {
        world.trace.clear();
        let mut result = Map::new();
        if op["op"].as_str().unwrap().starts_with("inc") {
            match inc_step(&mut world, op) {
                Ok(value) => result.insert("result".into(), value),
                Err(e) => result.insert("throws".into(), json!(inc_throws(e))),
            };
            result.insert("trace".into(), Value::Array(world.trace.clone()));
            results.push(Value::Object(result));
            continue;
        }
        match step(&mut world, op) {
            Ok(value) => result.insert("result".into(), value),
            Err(Error::Null) => result.insert("throws".into(), json!("Null")),
            Err(Error::Cast) => result.insert("throws".into(), json!("Cast")),
            Err(other) => panic!("binding failure: {other:?}"),
        };
        result.insert("trace".into(), Value::Array(world.trace.clone()));
        results.push(Value::Object(result));
    }
    Value::Array(results)
}

fn inc_throws(e: incubator::Error) -> &'static str {
    match e {
        incubator::Error::Null => "Null",
        incubator::Error::Cast => "Cast",
        incubator::Error::Number => "java.lang.NumberFormatException",
        incubator::Error::ArrayIndex => "java.lang.ArrayIndexOutOfBoundsException",
        incubator::Error::ListIndex => "java.lang.IndexOutOfBoundsException",
        incubator::Error::StringIndex => "java.lang.StringIndexOutOfBoundsException",
        incubator::Error::Binding(s) => panic!("binding failure: {s}"),
    }
}

impl incubator::Host for World {
    fn now(&mut self) -> incubator::Result<i64> {
        self.emit(json!(["now"]));
        Ok(self.state["now"].as_i64().unwrap())
    }
    fn send_message(&mut self, text: &str) -> incubator::Result<()> {
        self.emit(json!(["message", text]));
        Ok(())
    }
    fn set_varbit(&mut self, id: i32, value: i32, save: bool) -> incubator::Result<()> {
        self.emit(json!(["setVarbit", id, value, save]));
        Ok(())
    }
    fn item_name(&mut self, id: i32) -> incubator::Result<Option<String>> {
        Ok(self.state["names"][id.to_string()]
            .as_str()
            .map(str::to_owned))
    }
}

impl incubator::Listener for World {
    fn region(&mut self) -> incubator::Result<i32> {
        let l = self.state["loc"].as_array().unwrap();
        let (x, y) = (l[0].as_i64().unwrap() as i32, l[1].as_i64().unwrap() as i32);
        Ok(((x >> 6) << 8) | (y >> 6))
    }
    fn free_slots(&mut self) -> incubator::Result<i32> {
        self.emit(json!(["freeSlots"]));
        Ok(self.number("free"))
    }
    fn remove_item(&mut self, id: i32, amount: i32) -> incubator::Result<bool> {
        Host::remove_all(self, &[(id, amount)])
            .map_err(|e| incubator::Error::Binding(format!("{e:?}")))
    }
    fn add_item(&mut self, id: i32) -> incubator::Result<bool> {
        let added = self.state.get("adds") != Some(&json!(false));
        self.emit(json!(["addItem", id, 1, added]));
        if added {
            let held = self.held(id);
            self.set_held(id, held + 1);
        }
        Ok(added)
    }
    fn register_timer(&mut self, timer: &incubator::Incubator) -> incubator::Result<()> {
        self.emit(json!([
            "registerTimer",
            incubator::IDENTIFIER,
            incubator::INTERVAL,
            incubator::INITIAL_DELAY
        ]));
        timer.on_register(self, true)
    }
}

fn to_value(json: &rs09_server::definitions::item_config::json::Json) -> Value {
    serde_json::from_str(&json.text()).unwrap()
}

fn inc_step(w: &mut World, op: &Value) -> incubator::Result<Value> {
    use incubator::Egg;
    let npc = op["npc"].as_bool() == Some(true);
    let mut slot = w.incubator.take();
    let result = match op["op"].as_str().unwrap() {
        "incRegister" => {
            let ids = &incubator::INCUBATORS[..];
            w.emit(json!(["on", "SCENERY", ids, ["inspect"]]));
            w.emit(json!(["on", "SCENERY", ids, ["take-egg"]]));
            w.emit(json!(["onUseWith", "SCENERY", Egg::ids(), ids]));
            Ok(Value::Null)
        }
        "incTables" => {
            let eggs: Vec<Value> = Egg::ALL
                .iter()
                .map(|e| {
                    json!([
                        e.name(),
                        e.ordinal(),
                        e.egg(),
                        1,
                        e.level(),
                        e.incubation_time(),
                        e.product(),
                        1
                    ])
                })
                .collect();
            let lookups: Vec<Value> = op["ids"]
                .as_array()
                .unwrap()
                .iter()
                .map(|id| {
                    json!([
                        id,
                        Egg::for_item(id.as_i64().unwrap() as i32).map(Egg::name)
                    ])
                })
                .collect();
            Ok(json!([
                eggs,
                lookups,
                Egg::ids(),
                incubator::INCUBATORS,
                incubator::IDENTIFIER,
                incubator::INTERVAL,
                incubator::INITIAL_DELAY,
                false,
                false,
                0
            ]))
        }
        "incUse" => incubator::egg_on_incubator(w, &mut slot, int(op, "egg"), int(op, "amount"))
            .map(Value::Bool),
        "incOption" => match op["option"].as_str().unwrap() {
            "inspect" => incubator::inspect(w, &slot).map(Value::Bool),
            _ => incubator::take_egg(w, &mut slot).map(Value::Bool),
        },
        "incParse" => {
            let root = rs09_game_core::java_json::parse(&op["root"].to_string()).unwrap();
            slot.insert(incubator::Incubator::default())
                .parse(&root)
                .map(|()| Value::Null)
        }
        "incSave" => match &slot {
            None => Ok(json!("no timer")),
            Some(t) => {
                let mut root = rs09_server::definitions::item_config::json::Json::object();
                t.save(&mut root).map(|()| to_value(&root))
            }
        },
        "incOnRegister" => match &slot {
            None => Ok(json!("no timer")),
            Some(t) => t.on_register(w, !npc).map(|()| Value::Null),
        },
        "incRun" => match &mut slot {
            None => Ok(json!("no timer")),
            Some(t) => t.run(w, !npc).map(Value::Bool),
        },
        "incClear" => {
            slot = None;
            Ok(Value::Null)
        }
        "incEgg" => Ok(match incubator::egg_for(&slot, int(op, "region")) {
            None => Value::Null,
            Some(e) => json!([e.region, e.egg.name(), e.end_time, e.finished]),
        }),
        "incRegisterEgg" => {
            let egg = Egg::ALL[op["egg"].as_u64().unwrap() as usize];
            incubator::register_egg(w, &mut slot, int(op, "region"), egg).map(|()| Value::Null)
        }
        "incRemoveEgg" => {
            incubator::remove_egg(w, &mut slot, int(op, "region")).map(|e| json!(e.map(Egg::name)))
        }
        "incVarbit" => Ok(json!(incubator::varbit_for_region(int(op, "region")))),
        other => panic!("unknown op {other}"),
    };
    w.incubator = slot;
    result
}
