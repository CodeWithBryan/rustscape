//! Native replay of the skill-side item handlers corpus.
//!
//! The case's declared state answers every query, exactly as the oracle's
//! recording world does, and every recorded call is logged in the same form;
//! each operation's result and log must equal the original's.
use rs09_server::world::skill_items::{
    self as items, Error, ITEM_TYPE, Result, ammo, anvil, barb_spear, granite, pickaxe,
};
use serde_json::{Map, Value, json};

pub struct World {
    state: Map<String, Value>,
    trace: Vec<Value>,
    /// The dialogue the case opened last: its name, stage and `used`.
    dialogue: Option<(String, i32, i32)>,
    /// The skill dialogue the case opened last (its used item) and the
    /// pulse it submitted last.
    handler: Option<Handler>,
    pulse: Option<Pulse>,
}

#[derive(Clone)]
enum Handler {
    Ammo(ammo::Used),
    Spear(barb_spear::Dialogue),
}
#[derive(Clone, Copy)]
enum Pulse {
    Ammo(ammo::CannonballPulse),
    Spear(barb_spear::SpearPulse),
}

fn bits(v: f64) -> String {
    format!("d:{:016x}", v.to_bits())
}
impl World {
    fn emit(&mut self, row: Value) {
        self.trace.push(row);
    }
    fn number(&self, key: &str) -> i64 {
        self.state[key].as_i64().unwrap()
    }
    fn held(&self, id: i32) -> i64 {
        self.state["held"]
            .get(id.to_string())
            .and_then(Value::as_i64)
            .unwrap_or(0)
    }
    fn room(&mut self) -> bool {
        let room = self.number("room");
        if room <= 0 {
            return false;
        }
        self.state.insert("room".into(), json!(room - 1));
        true
    }
    fn take(&mut self, id: i32, amount: i32) -> bool {
        let held = self.held(id);
        let taken = held >= amount as i64;
        if taken {
            self.set_held(id, held - amount as i64);
        }
        taken
    }
    fn give(&mut self, id: i32, amount: i32) {
        let held = self.held(id);
        self.set_held(id, held + amount as i64);
    }
    fn set_held(&mut self, id: i32, amount: i64) {
        let held = self.state["held"].as_object_mut().unwrap();
        held.insert(id.to_string(), json!(amount));
    }
}

impl items::Host for World {
    fn free_slots(&mut self) -> Result<i32> {
        let free = self.number("free") as i32;
        self.emit(json!(["freeSlots", free]));
        Ok(free)
    }
    fn remove(&mut self, id: i32, amount: i32) -> Result<bool> {
        let removed = self.take(id, amount);
        self.emit(json!(["remove", id, amount, removed]));
        Ok(removed)
    }
    fn add(&mut self, id: i32, amount: i32) -> Result<bool> {
        let added = self.room();
        if added {
            self.give(id, amount);
        }
        self.emit(json!(["add", id, amount, added]));
        Ok(added)
    }
    fn message(&mut self, text: &str) -> Result<()> {
        self.emit(json!(["message", text]));
        Ok(())
    }
    fn send_message(&mut self, text: &str) -> Result<()> {
        self.emit(json!(["sendMessage", text]));
        Ok(())
    }
    fn play_audio(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["audio", id, 0, 1]));
        Ok(())
    }
    fn contains(&mut self, id: i32, amount: i32) -> Result<bool> {
        let held = self.held(id) >= amount as i64;
        self.emit(json!(["contains", id, amount, held]));
        Ok(held)
    }
    fn contain_items(&mut self, ids: &[i32]) -> Result<bool> {
        let all = ids.iter().all(|&id| self.held(id) >= 1);
        self.emit(json!(["containItems", ids, all]));
        Ok(all)
    }
    fn in_inventory(&mut self, id: i32, amount: i32) -> Result<bool> {
        let held = self.held(id) >= amount as i64;
        self.emit(json!(["inInventory", id, amount, held]));
        Ok(held)
    }
    fn remove_item(&mut self, id: i32) -> Result<bool> {
        let removed = self.take(id, 1);
        self.emit(json!(["removeItem", id, 1, "INVENTORY", removed]));
        Ok(removed)
    }
    fn add_item(&mut self, id: i32, amount: i32) -> Result<bool> {
        let added = self.room();
        if added {
            self.give(id, amount);
        }
        self.emit(json!(["addItem", id, amount, "INVENTORY", added]));
        Ok(added)
    }
    fn reward_xp(&mut self, skill: i32, amount: f64) -> Result<()> {
        self.emit(json!(["rewardXP", skill, bits(amount)]));
        Ok(())
    }
    fn lock(&mut self, ticks: i32) -> Result<()> {
        self.emit(json!(["lock", ticks]));
        Ok(())
    }
    fn animate(&mut self, id: i32, forced: bool) -> Result<()> {
        self.emit(json!(["animate", id, forced]));
        Ok(())
    }
    fn player_lock(&mut self, ticks: i32) -> Result<()> {
        self.emit(json!(["playerLock", ticks]));
        Ok(())
    }
    fn player_animate(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["playerAnimate", id]));
        Ok(())
    }
    fn add_experience(&mut self, skill: i32, xp: f64, player_mod: Option<bool>) -> Result<()> {
        match player_mod {
            Some(m) => self.emit(json!(["addExperience", skill, bits(xp), m])),
            None => self.emit(json!(["addExperience", skill, bits(xp)])),
        }
        Ok(())
    }
    fn perk_active(&mut self, perk: &str) -> Result<bool> {
        let active = self
            .state
            .get("perk")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        self.emit(json!(["perk", perk, active]));
        Ok(active)
    }
    fn send_dialogue(&mut self, lines: &[&str]) -> Result<()> {
        self.emit(json!(["sendDialogue", lines]));
        Ok(())
    }
    fn end(&mut self) -> Result<()> {
        self.emit(json!(["end"]));
        Ok(())
    }
    fn face(&mut self, at: [i32; 3]) -> Result<()> {
        self.emit(json!(["face", at[0], at[1], at[2], -1]));
        Ok(())
    }
    fn quest_complete(&mut self, quest: &str) -> Result<bool> {
        let done = self
            .state
            .get("quests")
            .and_then(Value::as_array)
            .is_some_and(|q| q.iter().any(|v| v == quest));
        self.emit(json!(["isQuestComplete", quest, done]));
        Ok(done)
    }
    fn api_dialogue(&mut self, message: &str) -> Result<()> {
        self.emit(json!(["sendDialogue", message]));
        Ok(())
    }
    fn api_message(&mut self, message: &str) -> Result<()> {
        self.emit(json!(["sendMessage", message]));
        Ok(())
    }
    fn dyn_level(&mut self, skill: i32) -> Result<i32> {
        let level = self.number("level") as i32;
        self.emit(json!(["getDynLevel", skill, level]));
        Ok(level)
    }
    fn amount_in_inventory(&mut self, id: i32) -> Result<i32> {
        let amount = self.held(id) as i32;
        self.emit(json!(["amountInInventory", id, amount]));
        Ok(amount)
    }
    fn remove_item_amount(&mut self, id: i32, amount: i32) -> Result<bool> {
        let removed = self.take(id, amount);
        self.emit(json!(["removeItem", id, amount, "INVENTORY", removed]));
        Ok(removed)
    }
    fn open_cannonball_dialogue(&mut self, used: ammo::Used) -> Result<()> {
        self.emit(json!(["openDialogue", "SkillDialogueHandler"]));
        self.emit(json!(["open", "ONE_OPTION", [used.id]]));
        self.handler = Some(Handler::Ammo(used));
        Ok(())
    }
    fn submit_cannonball(&mut self, pulse: ammo::CannonballPulse) -> Result<()> {
        self.emit(json!(["pulse", "anonymous", 1]));
        self.pulse = Some(Pulse::Ammo(pulse));
        Ok(())
    }
    fn attribute(&mut self, key: &str, default: i32) -> Result<i32> {
        let value = self
            .state
            .get("attrs")
            .and_then(|a| a.get(key))
            .and_then(Value::as_i64)
            .map_or(default, |v| v as i32);
        self.emit(json!(["getAttribute", key, value]));
        Ok(value)
    }
    fn set_attribute(&mut self, key: &str, value: i32) -> Result<()> {
        let attrs = self
            .state
            .entry("attrs")
            .or_insert_with(|| json!({}))
            .as_object_mut()
            .unwrap();
        attrs.insert(key.into(), json!(value));
        self.emit(json!(["setAttribute", key, value]));
        Ok(())
    }
    fn item_name(&mut self, id: i32) -> Result<Option<String>> {
        Ok(self
            .state
            .get("names")
            .and_then(|n| n.get(id.to_string()))
            .and_then(Value::as_str)
            .map(str::to_owned))
    }
    fn open_spear_dialogue(&mut self, dialogue: barb_spear::Dialogue) -> Result<()> {
        self.emit(json!(["open", dialogue.kind.name(), dialogue.items]));
        self.handler = Some(Handler::Spear(dialogue));
        Ok(())
    }
    fn send_string(&mut self, text: &str, interface: i32, child: i32) -> Result<()> {
        self.emit(json!(["sendString", text, interface, child]));
        Ok(())
    }
    fn send_angle(
        &mut self,
        interface: i32,
        child: i32,
        zoom: i32,
        pitch: i32,
        yaw: i32,
    ) -> Result<()> {
        self.emit(json!(["sendAngle", interface, child, zoom, pitch, yaw]));
        Ok(())
    }
    fn close_interfaces(&mut self) -> Result<()> {
        self.emit(json!(["closeInterfaces"]));
        Ok(())
    }
    fn run_spear_pulse(&mut self, mut pulse: barb_spear::SpearPulse) -> Result<()> {
        // The adapter's PulseManager.run: recorded, kept, then start().
        self.emit(json!(["pulse", "BarbSpearPulse", pulse.delay]));
        self.pulse = Some(Pulse::Spear(pulse));
        let started = pulse.start(self);
        self.pulse = Some(Pulse::Spear(pulse));
        started
    }
    fn reset_animation(&mut self) -> Result<()> {
        self.emit(json!(["playerAnimate", -1, "HIGH"]));
        Ok(())
    }
}

fn int(op: &Value, key: &str) -> i32 {
    op[key].as_i64().unwrap() as i32
}

/// What each plugin's `newInstance(null)` registers, in the driver's order.
fn registrations() -> Value {
    let pickaxe = json!([
        "pickaxe",
        true,
        pickaxe::ALLOWED,
        [[
            "addHandler",
            pickaxe::HANDLE,
            ITEM_TYPE,
            "PickaxeRepairPlugin"
        ]]
    ]);
    let granite = json!([
        "granite",
        true,
        granite::ALLOWED,
        granite::KEYS
            .iter()
            .map(|k| json!(["addHandler", k, ITEM_TYPE, "GraniteSplittingPlugin"]))
            .collect::<Vec<_>>()
    ]);
    json!([
        pickaxe,
        granite,
        ["shield", [anvil::SHIELD_KEY]],
        ["godsword", [anvil::GODSWORD_KEY]],
        ["onUseWith", "SCENERY", [ammo::STEEL_BAR], ammo::FURNACES],
        [
            "onUseWith",
            "SCENERY",
            barb_spear::BAR_IDS,
            [barb_spear::ANVIL]
        ]
    ])
}

fn step(world: &mut World, op: &Value) -> Result<Value> {
    match op["op"].as_str().unwrap() {
        "registrations" => Ok(registrations()),
        "handle" => {
            let used = int(op, "used");
            let amount = op.get("amount").map_or(1, |_| int(op, "amount"));
            let handled = match op["plugin"].as_str().unwrap() {
                "pickaxe" => pickaxe::handle(world, used, amount)?,
                "granite" => granite::handle(world, used)?,
                other => panic!("plugin {other}"),
            };
            Ok(json!(handled))
        }
        "use" => {
            let used = int(op, "used");
            let at = op["scenery"].as_array().unwrap();
            let n = |i: usize| at[i].as_i64().unwrap() as i32;
            if used == ammo::STEEL_BAR && ammo::FURNACES.contains(&n(0)) {
                let used = ammo::Used {
                    id: used,
                    amount: 1,
                };
                return Ok(json!(ammo::use_with(world, used, [n(1), n(2), n(3)])?));
            }
            if barb_spear::BAR_IDS.contains(&used) && n(0) == barb_spear::ANVIL {
                return Ok(json!(barb_spear::use_with(world, used)?));
            }
            Ok(json!("unhandled"))
        }
        "getAll" => match world.handler.clone() {
            Some(Handler::Ammo(used)) => Ok(json!(ammo::get_all(world, used)?)),
            Some(Handler::Spear(d)) => Ok(json!(barb_spear::get_all(world, &d)?)),
            None => Ok(json!("no handler")),
        },
        "create" => match world.handler.clone() {
            Some(Handler::Ammo(used)) => {
                ammo::create(world, used, int(op, "amount"))?;
                Ok(Value::Null)
            }
            Some(Handler::Spear(d)) => {
                barb_spear::create(world, &d, int(op, "amount"), int(op, "index"))?;
                Ok(Value::Null)
            }
            None => Ok(json!("no handler")),
        },
        "name" => match world.handler.clone() {
            Some(Handler::Spear(_)) => {
                let id = int(op, "item");
                let name = items::Host::item_name(world, id)?;
                // super.getName(item): formatDisplayName of the name
                // without "Unfired" (a null name fails first in aOrAn).
                let base = name.as_deref().map_or(String::new(), |n| {
                    rs09_server::world::social::names::format_display_name(
                        &n.replace("Unfired", ""),
                    )
                });
                Ok(json!(barb_spear::get_name(name.as_deref(), &base)?))
            }
            Some(Handler::Ammo(_)) => panic!("getName of the cannonball dialogue"),
            None => Ok(json!("no handler")),
        },
        "pulse" => match world.pulse {
            Some(Pulse::Ammo(mut pulse)) => {
                let done = pulse.pulse(world);
                world.pulse = Some(Pulse::Ammo(pulse));
                Ok(json!([done?, true]))
            }
            Some(Pulse::Spear(mut pulse)) => {
                let done = pulse.pulse(world);
                world.pulse = Some(Pulse::Spear(pulse));
                Ok(json!([done?, pulse.running]))
            }
            None => Ok(json!("no pulse")),
        },
        "stop" => match world.pulse {
            Some(Pulse::Spear(mut pulse)) => {
                pulse.stop(world)?;
                world.pulse = Some(Pulse::Spear(pulse));
                Ok(json!(pulse.running))
            }
            Some(Pulse::Ammo(_)) => panic!("stop of the cannonball pulse"),
            None => Ok(json!("no pulse")),
        },
        "set" => {
            for (k, v) in op["state"].as_object().unwrap() {
                world.state.insert(k.clone(), v.clone());
            }
            Ok(Value::Null)
        }
        "open" => {
            let name = op["dialogue"].as_str().unwrap().to_owned();
            let args: Vec<Option<i32>> = op["args"]
                .as_array()
                .unwrap()
                .iter()
                .map(|a| a.as_i64().map(|n| n as i32))
                .collect();
            // newInstance(player): a fresh stage and `used` before open.
            world.dialogue = Some((name.clone(), 0, 0));
            let (mut stage, mut used) = (0, 0);
            let opened = match name.as_str() {
                "shield" => anvil::shield_open(world, &args, &mut stage),
                _ => anvil::godsword_open(world, &args, &mut used),
            };
            world.dialogue = Some((name, stage, used));
            Ok(json!([opened?, stage]))
        }
        "next" => {
            let Some((name, mut stage, used)) = world.dialogue.clone() else {
                return Ok(json!("no dialogue"));
            };
            let handled = match name.as_str() {
                "shield" => anvil::shield_handle(world, &mut stage),
                _ => anvil::godsword_handle(world, used, &mut stage),
            };
            world.dialogue = Some((name, stage, used));
            Ok(json!([handled?, stage]))
        }
        other => panic!("op {other}"),
    }
}

/// The case's operations over the native handlers: each one's result (or
/// failure) and trace.
pub fn replay(case: &Value) -> Value {
    let mut world = World {
        state: case["state"].as_object().unwrap().clone(),
        trace: Vec::new(),
        dialogue: None,
        handler: None,
        pulse: None,
    };
    let mut results = Vec::new();
    for op in case["ops"].as_array().unwrap() {
        world.trace.clear();
        let mut result = Map::new();
        match step(&mut world, op) {
            Ok(v) => {
                result.insert("result".into(), v);
            }
            Err(Error::Null) => {
                result.insert("throws".into(), json!("Null"));
            }
            Err(Error::Cast) => {
                result.insert("throws".into(), json!("Cast"));
            }
            Err(Error::Index) => {
                result.insert(
                    "throws".into(),
                    json!("java.lang.ArrayIndexOutOfBoundsException"),
                );
            }
            Err(Error::Binding(e)) => panic!("binding: {e}"),
        }
        result.insert(
            "trace".into(),
            Value::Array(std::mem::take(&mut world.trace)),
        );
        results.push(Value::Object(result));
    }
    Value::Array(results)
}
