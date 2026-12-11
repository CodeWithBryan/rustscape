//! Native replay of the skill-side item handlers corpus.
//!
//! The case's declared state answers every query, exactly as the oracle's
//! recording world does, and every recorded call is logged in the same form;
//! each operation's result and log must equal the original's.
use rs09_server::world::skill_items::{
    self as items, Error, ITEM_TYPE, Result, ammo, anvil, barb_spear, bolt_pouch, ecto, fruit, fur,
    ghost, godsword, granite, impjar, pickaxe, spirit_shield, usewith, withitem,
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
    /// Every pulse run or submitted in the case, in order.
    pulses: Vec<Pulse>,
    /// The dialogue action added last (the sigil lambda's `used`).
    action: Option<(i32, i32)>,
    /// Whether the ghost disciple's `npc` field holds the NPC.
    ghost_npc: bool,
    /// The event items in their slots, by slot.
    event_at: std::collections::HashMap<i32, godsword::EventItem>,
    /// The FruitCuttingDialogue openDialogue opened last.
    file: Option<fruit::Dialogue>,
    /// The bolt pouch's destroy action, when it is the action added last.
    pouch_action: Option<(i32, i32)>,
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
    Grinder(ecto::GrinderPulse),
    Ecto(ecto::EctoplasmPulse),
    Item(withitem::ItemPulse),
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
    /// The case's `ammo` ([id, amount], or none).
    fn ammo(&self) -> Option<(i32, i32)> {
        let a = self.state.get("ammo")?.as_array()?;
        Some((a[0].as_i64()? as i32, a[1].as_i64()? as i32))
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
        self.pulses.push(Pulse::Ammo(pulse));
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
        self.pulses.push(Pulse::Spear(pulse));
        let started = pulse.start(self);
        self.pulse = Some(Pulse::Spear(pulse));
        if let Some(last) = self.pulses.last_mut() {
            *last = Pulse::Spear(pulse);
        }
        started
    }
    fn reset_animation(&mut self) -> Result<()> {
        self.emit(json!(["playerAnimate", -1, "HIGH"]));
        Ok(())
    }
    fn attribute_bool(&mut self, key: &str, default: bool) -> Result<bool> {
        let value = self
            .state
            .get("attrs")
            .and_then(|a| a.get(key))
            .and_then(Value::as_bool)
            .unwrap_or(default);
        self.emit(json!(["getAttribute", key, value]));
        Ok(value)
    }
    fn set_attribute_bool(&mut self, key: &str, value: bool) -> Result<()> {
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
    fn remove_attributes(&mut self, keys: &[&str]) -> Result<()> {
        if let Some(attrs) = self.state.get_mut("attrs").and_then(Value::as_object_mut) {
            for key in keys {
                attrs.remove(*key);
            }
        }
        self.emit(json!(["removeAttributes", keys]));
        Ok(())
    }
    fn animation_duration(&mut self, id: i32) -> Result<i32> {
        Ok(self
            .state
            .get("durations")
            .and_then(|d| d.get(id.to_string()))
            .and_then(Value::as_i64)
            .map_or(1, |v| v as i32))
    }
    fn stop_walk(&mut self) -> Result<()> {
        self.emit(json!(["stopWalk"]));
        Ok(())
    }
    fn force_walk(&mut self, dest: [i32; 3], kind: &str) -> Result<()> {
        self.emit(json!(["forceWalk", dest[0], dest[1], dest[2], kind]));
        Ok(())
    }
    fn run_grinder(&mut self, pulse: ecto::GrinderPulse, custom: bool) -> Result<()> {
        if custom {
            self.emit(json!(["pulseType", "CUSTOM_1"]));
        }
        self.emit(json!(["pulse", "anonymous", pulse.delay()]));
        self.pulse = Some(Pulse::Grinder(pulse));
        self.pulses.push(Pulse::Grinder(pulse));
        Ok(())
    }
    fn submit_world_grinder(&mut self, pulse: ecto::GrinderPulse) -> Result<()> {
        self.emit(json!(["submit", "anonymous", pulse.delay()]));
        self.pulses.push(Pulse::Grinder(pulse));
        Ok(())
    }
    fn run_ectoplasm(&mut self, pulse: ecto::EctoplasmPulse) -> Result<()> {
        self.emit(json!(["pulse", "anonymous", 3]));
        self.pulse = Some(Pulse::Ecto(pulse));
        self.pulses.push(Pulse::Ecto(pulse));
        Ok(())
    }
    fn animate_delayed(&mut self, id: i32, delay: i32) -> Result<()> {
        self.emit(json!(["animateDelayed", id, delay]));
        Ok(())
    }
    fn inventory_ids(&mut self) -> Result<Vec<Option<i32>>> {
        Ok(self
            .state
            .get("slots")
            .and_then(Value::as_array)
            .map(|slots| slots.iter().map(|v| v.as_i64().map(|n| n as i32)).collect())
            .unwrap_or_default())
    }
    fn remove_items(&mut self, items: &[(i32, i32)]) -> Result<bool> {
        let mut all = true;
        for &(id, amount) in items {
            if !items::Host::remove(self, id, amount)? {
                all = false;
            }
        }
        Ok(all)
    }
    fn add_items(&mut self, items: &[(i32, i32)]) -> Result<bool> {
        for &(id, amount) in items {
            if !items::Host::add(self, id, amount)? {
                return Ok(false);
            }
        }
        Ok(true)
    }
    fn ecto_charges(&mut self) -> Result<i32> {
        let v = self.state.get("ecto").and_then(Value::as_i64).unwrap_or(0) as i32;
        self.emit(json!(["getEctoCharges", v]));
        Ok(v)
    }
    fn set_ecto_charges(&mut self, value: i32) -> Result<()> {
        self.state.insert("ecto".into(), json!(value));
        self.emit(json!(["setEctoCharges", value]));
        Ok(())
    }
    fn has_level_dyn(&mut self, skill: i32, level: i32) -> Result<bool> {
        let have = self
            .state
            .get("levels")
            .and_then(|l| l.get(skill.to_string()))
            .and_then(Value::as_i64)
            .unwrap_or(1);
        let met = have >= level as i64;
        self.emit(json!(["hasLevelDyn", skill, level, met]));
        Ok(met)
    }
    fn send_dialogue_options(&mut self, title: &str, options: &[&str]) -> Result<()> {
        self.emit(json!(["sendDialogueOptions", title, options]));
        Ok(())
    }
    fn add_sigil_action(&mut self, used: (i32, i32)) -> Result<()> {
        self.emit(json!(["addDialogueAction"]));
        self.action = Some(used);
        self.pouch_action = None;
        Ok(())
    }
    fn send_item_dialogue(&mut self, item: i32, message: &str) -> Result<()> {
        self.emit(json!(["sendItemDialogue", item, message]));
        Ok(())
    }
    fn username(&mut self) -> Result<String> {
        Ok(self
            .state
            .get("username")
            .and_then(Value::as_str)
            .unwrap_or("oracle")
            .to_owned())
    }
    fn send_news(&mut self, message: &str) -> Result<()> {
        self.emit(json!(["sendNews", message]));
        Ok(())
    }
    fn has_space_for(&mut self, id: i32, amount: i32) -> Result<bool> {
        let space = self.state.get("space") != Some(&Value::Bool(false));
        self.emit(json!(["hasSpaceFor", id, amount, space]));
        Ok(space)
    }
    fn plane(&mut self) -> Result<i32> {
        Ok(self.state.get("z").and_then(Value::as_i64).unwrap_or(0) as i32)
    }
    fn disciple_npc(&mut self, lines: &[&str]) -> Result<()> {
        self.emit(json!(["npc", !self.ghost_npc, lines]));
        Ok(())
    }
    fn disciple_player(&mut self, lines: &[&str]) -> Result<()> {
        self.emit(json!(["player", lines]));
        Ok(())
    }
    fn stat_level(&mut self, skill: i32) -> Result<i32> {
        let level = self
            .state
            .get("levels")
            .and_then(|l| l.get(skill.to_string()))
            .and_then(Value::as_i64)
            .unwrap_or(1) as i32;
        self.emit(json!(["getStatLevel", skill, level]));
        Ok(level)
    }
    fn animator_animate(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["animatorAnimate", id]));
        Ok(())
    }
    fn run_item_pulse(&mut self, pulse: withitem::ItemPulse) -> Result<()> {
        self.emit(json!(["pulse", "anonymous", 1]));
        self.pulse = Some(Pulse::Item(pulse));
        self.pulses.push(Pulse::Item(pulse));
        Ok(())
    }
    fn contains_item(&mut self, id: i32, amount: i32) -> Result<bool> {
        let held = self.held(id) >= amount as i64;
        self.emit(json!(["containsItem", id, amount, held]));
        Ok(held)
    }
    fn replace_null_is(&mut self, item: godsword::EventItem) -> Result<bool> {
        let slot = item.2;
        let id = self.slot_id_of(slot)?;
        self.emit(json!(["replace", slot]));
        let same = id.is_some_and(|id| {
            self.event_at
                .get(&slot)
                .is_some_and(|e| e.0 == id && *e == item)
        });
        if let Some(Value::Array(slots)) = self.state.get_mut("slots")
            && let Some(v) = slots.get_mut(slot as usize)
        {
            *v = Value::Null;
        }
        self.event_at.remove(&slot);
        Ok(same)
    }
    fn update_inventory(&mut self) -> Result<()> {
        self.emit(json!(["update"]));
        Ok(())
    }
    fn slot_id(&mut self, slot: i32) -> Result<i32> {
        let id = self.slot_id_of(slot)?.unwrap_or(0);
        self.emit(json!(["getNew", slot, id]));
        Ok(id)
    }
    fn free_slot(&mut self) -> Result<i32> {
        let mut free = -1;
        for i in 0..28 {
            if self.slot_id_of(i)?.is_none() {
                free = i;
                break;
            }
        }
        self.emit(json!(["freeSlot", free]));
        Ok(free)
    }
    fn random_between(&mut self, a: i32, b: i32) -> Result<i32> {
        let rolls = self.state.get_mut("rolls").and_then(Value::as_array_mut);
        let v = rolls
            .filter(|r| !r.is_empty())
            .map(|r| r.remove(0).as_i64().unwrap() as i32)
            .unwrap_or(a.min(b));
        self.emit(json!(["random", a, b, v]));
        Ok(v)
    }
    fn inventory_amount(&mut self, id: i32) -> Result<i32> {
        let amount = self.held(id) as i32;
        self.emit(json!(["getAmount", id, amount]));
        Ok(amount)
    }
    fn get_varp(&mut self, id: i32) -> Result<i32> {
        let v = self.state.get("varp").and_then(Value::as_i64).unwrap_or(0) as i32;
        self.emit(json!(["getVarp", id, v]));
        Ok(v)
    }
    fn set_varp(&mut self, id: i32, value: i32, save: bool) -> Result<()> {
        self.state.insert("varp".into(), json!(value));
        self.emit(json!(["setVarp", id, value, save]));
        Ok(())
    }
    fn replace_slot(&mut self, id: i32, slot: i32) -> Result<()> {
        if !(0..28).contains(&slot) {
            return Err(Error::Index);
        }
        self.emit(json!(["replaceSlot", id, slot]));
        Ok(())
    }
    fn open_fruit_dialogue(&mut self, dialogue: fruit::Dialogue) -> Result<()> {
        // The adapter's openDialogue: recorded, the file kept, handle(0, -1).
        self.emit(json!(["openDialogue", "DialogueFile"]));
        self.file = Some(dialogue);
        fruit::handle(self, &dialogue, fruit::START_DIALOGUE, -1)
    }
    fn send_item_on_interface(
        &mut self,
        iface: i32,
        child: i32,
        item: i32,
        amount: i32,
    ) -> Result<()> {
        self.emit(json!(["sendItemOnInterface", iface, child, item, amount]));
        Ok(())
    }
    fn open_interface(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["openInterface", id]));
        Ok(())
    }
    fn get_varbit(&mut self, id: i32) -> Result<i32> {
        let v = self
            .state
            .get("varbits")
            .and_then(|v| v.get(id.to_string()))
            .and_then(Value::as_i64)
            .unwrap_or(0) as i32;
        self.emit(json!(["getVarbit", id, v]));
        Ok(v)
    }
    fn set_varbit(&mut self, id: i32, value: i32, save: bool) -> Result<()> {
        self.state
            .entry("varbits")
            .or_insert_with(|| json!({}))
            .as_object_mut()
            .unwrap()
            .insert(id.to_string(), json!(value));
        self.emit(json!(["setVarbit", id, value, save]));
        Ok(())
    }
    fn remove_attribute(&mut self, key: &str) -> Result<()> {
        if let Some(attrs) = self.state.get_mut("attrs").and_then(Value::as_object_mut) {
            attrs.remove(key);
        }
        self.emit(json!(["removeAttribute", key]));
        Ok(())
    }
    fn produce_ground_item(&mut self, id: i32, amount: i32) -> Result<()> {
        let z = self.state.get("z").and_then(Value::as_i64).unwrap_or(0);
        self.emit(json!(["produceGroundItem", id, amount, 0, 0, z]));
        Ok(())
    }
    fn equipped_ammo(&mut self) -> Result<Option<(i32, i32)>> {
        let ammo = self.ammo();
        self.emit(json!([
            "getItemFromEquipment",
            "AMMO",
            ammo.map_or(-1, |a| a.0)
        ]));
        Ok(ammo)
    }
    fn amount_in_equipment(&mut self, id: i32) -> Result<i32> {
        let amount = match self.ammo() {
            Some((a, n)) if a == id => n,
            _ => 0,
        };
        self.emit(json!(["amountInEquipment", id, amount]));
        Ok(amount)
    }
    fn replace_equipment_slot(&mut self, slot: i32, id: i32, amount: i32) -> Result<()> {
        self.emit(json!(["apiReplaceSlot", slot, id, amount, "EQUIPMENT"]));
        if slot == bolt_pouch::AMMO_SLOT {
            self.state.insert("ammo".into(), json!([id, amount]));
        }
        Ok(())
    }
    fn log_error(&mut self, origin: &str, message: &str) -> Result<()> {
        self.emit(json!(["log", origin, "ERR", message]));
        Ok(())
    }
    fn item_has_requirement(&mut self, id: i32) -> Result<bool> {
        let met = self.state.get("req") != Some(&Value::Bool(false));
        self.emit(json!(["hasRequirement", id, true, true, met]));
        Ok(met)
    }
    fn unequip(&mut self, slot: i32, id: i32) -> Result<()> {
        self.emit(json!(["unequip", slot, id]));
        if self.state.get("unequip") != Some(&Value::Bool(false)) {
            self.state.remove("ammo");
        }
        Ok(())
    }
    fn equip_add(&mut self, id: i32, amount: i32, slot: i32) -> Result<bool> {
        let added = self.state.get("equip") != Some(&Value::Bool(false));
        if added && slot == bolt_pouch::AMMO_SLOT {
            self.state.insert("ammo".into(), json!([id, amount]));
        }
        self.emit(json!(["equipAdd", id, amount, true, slot, added]));
        Ok(added)
    }
    fn send_destroy_item(&mut self, id: i32, message: &str) -> Result<()> {
        self.emit(json!(["sendDestroyItem", id, message]));
        Ok(())
    }
    fn add_pouch_destroy_action(&mut self, item: (i32, i32)) -> Result<()> {
        self.emit(json!(["addDialogueAction"]));
        self.pouch_action = Some(item);
        self.action = None;
        Ok(())
    }
    fn generate_items(
        &mut self,
        items: &[Option<(i32, i32)>],
        options: &[&str],
        iface: i32,
        child: i32,
        x: i32,
        y: i32,
        key: i32,
    ) -> Result<()> {
        let items: Vec<Value> = items
            .iter()
            .map(|i| match i {
                Some((id, amount)) => json!([id, amount]),
                None => Value::Null,
            })
            .collect();
        self.emit(json!([
            "generateItems",
            items,
            options,
            iface,
            child,
            x,
            y,
            key
        ]));
        Ok(())
    }
    fn finish_diary_task(&mut self, diary: i32, level: i32, index: i32) -> Result<()> {
        let name = match diary {
            fur::VARROCK => "VARROCK",
            _ => return Err(Error::Binding(format!("diary {diary}"))),
        };
        self.emit(json!(["finishTask", name, level, index]));
        Ok(())
    }
    fn add_item_or_drop(&mut self, id: i32, amount: i32) -> Result<()> {
        self.emit(json!(["addItemOrDrop", id, amount]));
        Ok(())
    }
    fn send_messages(&mut self, messages: &[&str]) -> Result<()> {
        self.emit(json!(["sendMessages", messages]));
        Ok(())
    }
    fn open_disciple_collect(&mut self) -> Result<()> {
        // interpreter.open(1686, npc, true): newInstance, then open.
        self.emit(json!(["open", ghost::NPC, 2]));
        self.dialogue = Some(("ghost".into(), 0, 0));
        self.ghost_npc = true;
        let mut stage = 0;
        let opened = ghost::open(self, &[ghost::Arg::Npc, ghost::Arg::Other], &mut stage);
        self.dialogue = Some(("ghost".into(), stage, 0));
        if !opened? {
            self.dialogue = None;
        }
        Ok(())
    }
}

impl World {
    /// The case's `slots` padded to 28; out of range is the array's
    /// ArrayIndexOutOfBoundsException.
    fn slot_id_of(&self, slot: i32) -> Result<Option<i32>> {
        if !(0..28).contains(&slot) {
            return Err(Error::Index);
        }
        Ok(self
            .state
            .get("slots")
            .and_then(|s| s.get(slot as usize))
            .and_then(Value::as_i64)
            .map(|v| v as i32))
    }
    /// An `[id, amount, slot]` event item, placed as its slot's object when
    /// the slot holds its id.
    fn slotted(&mut self, v: &Value) -> Option<godsword::EventItem> {
        let a = v.as_array()?;
        let n = |i: usize| a[i].as_i64().unwrap() as i32;
        let item = (n(0), n(1), n(2));
        if let Ok(Some(id)) = self.slot_id_of(item.2)
            && id == item.0
        {
            self.event_at.insert(item.2, item);
        }
        Some(item)
    }
}

/// The oracle's UseWithHandler adapter answers `getValidChildren(5908)`
/// with the cache's children of the wrapper (5909, 5910); the live world
/// reads the definition.
const ORACLE_STILL_CHILDREN: [i32; 2] = [5909, 5910];
/// `UseWithHandler.OBJECT_TYPE`.
const OBJECT_TYPE: i32 = 2;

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
        [
            "hilt",
            true,
            godsword::HILTS,
            [[
                "addHandler",
                godsword::BLADE,
                ITEM_TYPE,
                "GodswordHiltAttachPlugin"
            ]]
        ],
        [
            "firelighter",
            true,
            [usewith::LOGS],
            usewith::LIGHTERS
                .iter()
                .map(|(l, _)| json!(["addHandler", l, ITEM_TYPE, "FirelighterPlugin"]))
                .collect::<Vec<_>>()
        ],
        [
            "lava",
            true,
            [usewith::LAVA_SCALE],
            [
                ["addHandler", usewith::PESTLE, ITEM_TYPE, "LavaScalePlugin"],
                ["definePlugin", usewith::ANTIFIRE_CLASS],
                [
                    "addHandler",
                    usewith::SHARDS,
                    ITEM_TYPE,
                    "AntifireMakePlugin"
                ]
            ]
        ],
        [
            "impjar",
            true,
            impjar::ALLOWED,
            std::iter::once(json!([
                "addHandler",
                impjar::ANCHOVY_PASTE,
                ITEM_TYPE,
                "ImpJarCreatePlugin"
            ]))
            .chain(impjar::FLOWERS.iter().map(|f| json!([
                "addHandler",
                f,
                ITEM_TYPE,
                "ImpJarCreatePlugin"
            ])))
            .chain([json!(["getValidChildren", impjar::STILL_WRAPPER])])
            .chain(ORACLE_STILL_CHILDREN.iter().map(|c| json!([
                "addHandler",
                c,
                OBJECT_TYPE,
                "ImpJarCreatePlugin"
            ])))
            .chain([json!([
                "addHandler",
                impjar::STILL,
                OBJECT_TYPE,
                "ImpJarCreatePlugin"
            ])])
            .collect::<Vec<_>>()
        ],
        ["antifire", usewith::ANTIFIRES],
        ["shield", [anvil::SHIELD_KEY]],
        ["godsword", [anvil::GODSWORD_KEY]],
        ["ghost", [ghost::NPC]],
        [
            "token",
            true,
            [[
                "npcHandler",
                ghost::NPC,
                ghost::HANDLER_KEY,
                "TokenCollectOption"
            ]]
        ],
        [
            "dismantle",
            true,
            godsword::GODSWORDS
                .iter()
                .map(|g| json!([
                    "itemHandler",
                    g,
                    "option:dismantle",
                    "GodswordDismantlePlugin"
                ]))
                .collect::<Vec<_>>()
        ],
        [
            "component",
            true,
            [["componentPut", fur::INTERFACE, fur::CLASS]]
        ],
        ["iface", [bolt_pouch::INTERFACE], [bolt_pouch::INTERFACE]],
        ["on", "SCENERY", ecto::LOADER, ["fill"]],
        ["on", "SCENERY", ecto::GRINDER, ["wind"]],
        ["on", "SCENERY", ecto::GRINDER, ["status"]],
        ["on", "SCENERY", ecto::BIN, ["empty"]],
        ["on", "ITEM", bolt_pouch::POUCH, ["open"]],
        ["on", "ITEM", bolt_pouch::POUCH, ["destroy"]],
        [
            "ectoplasm",
            true,
            [ecto::BUCKET],
            ecto::SLIME
                .iter()
                .map(|k| json!(["addHandler", k, 2, "EctoplasmFillPlugin"]))
                .collect::<Vec<_>>()
        ],
        ["onUseWith", "SCENERY", [ammo::STEEL_BAR], ammo::FURNACES],
        [
            "onUseWith",
            "SCENERY",
            barb_spear::BAR_IDS,
            [barb_spear::ANVIL]
        ],
        // BoneGrinderListener's `onUseWith(SCENERY, LOADER, *boneIDs)`:
        // the loader is the used item.
        [
            "onUseWith",
            "SCENERY",
            [ecto::LOADER],
            ecto::BONES.iter().map(|b| b.0).collect::<Vec<_>>()
        ],
        [
            "onUseWith",
            "SCENERY",
            spirit_shield::COMPONENTS,
            spirit_shield::ALTARS
        ],
        [
            "onUseWith",
            "SCENERY",
            spirit_shield::SIGILS
                .iter()
                .map(|s| s.0)
                .collect::<Vec<_>>(),
            spirit_shield::ANVILS
        ],
        [
            "onUseWith",
            "ITEM",
            [withitem::CALQUAT_FRUIT],
            [withitem::KNIFE]
        ],
        [
            "onUseWith",
            "ITEM",
            [withitem::STABBED_SACK],
            [withitem::WATERMELON]
        ],
        ["onUseWith", "ITEM", [withitem::HAY_SACK], [withitem::SPEAR]],
        [
            "onUseWith",
            "ITEM",
            [withitem::BLAMISH_OIL],
            [withitem::FISHING_ROD]
        ],
        [
            "onUseWith",
            "ITEM",
            [withitem::THIN_SNAIL],
            [withitem::PESTLE]
        ],
        [
            "onUseWith",
            "ITEM",
            withitem::POISONS,
            withitem::poisonable()
        ],
        [
            "onUseWith",
            "ITEM",
            [withitem::CLEANING_CLOTH],
            withitem::poisoned()
        ],
        ["onUseWith", "ITEM", fruit::cutable(), [fruit::KNIFE]],
        [
            "onUseWith",
            "ITEM",
            [bolt_pouch::POUCH],
            bolt_pouch::ALLOWED.to_vec()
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
                "ectoplasm" => ecto::handle_fill(world)?,
                "firelighter" => usewith::firelighter(world, used, int(op, "with"))?,
                "lava" => usewith::lava_scale(world)?,
                "antifire" => usewith::antifire(world, int(op, "with"))?,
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
            // BoneGrinderListener's registration: the loader as the used item.
            if used == ecto::LOADER && ecto::BONES.iter().any(|b| b.0 == n(0)) {
                return Ok(json!(ecto::fill(world)?));
            }
            if barb_spear::BAR_IDS.contains(&used) && n(0) == barb_spear::ANVIL {
                return Ok(json!(barb_spear::use_with(world, used)?));
            }
            if spirit_shield::COMPONENTS.contains(&used) && spirit_shield::ALTARS.contains(&n(0)) {
                return Ok(json!(spirit_shield::bless(world)?));
            }
            if spirit_shield::SIGILS.iter().any(|s| s.0 == used)
                && spirit_shield::ANVILS.contains(&n(0))
            {
                return Ok(json!(spirit_shield::attach(world, (used, 1))?));
            }
            Ok(json!("unhandled"))
        }
        "slotted" => {
            world.event_at.clear();
            let used = world.slotted(&op["used"]);
            let base = world.slotted(&op["with"]).unwrap();
            Ok(json!(godsword::attach(world, used, base)?))
        }
        "impjar" => {
            let triple = |v: &Value| {
                let a = v.as_array().unwrap();
                let n = |i: usize| a[i].as_i64().unwrap() as i32;
                (n(0), n(1), n(2))
            };
            let used = triple(&op["used"]);
            let with = if op["with"] == "scenery" {
                impjar::With::Scenery
            } else {
                impjar::With::Item(triple(&op["with"]))
            };
            Ok(json!(impjar::handle(world, used, with)?))
        }
        "dismantle" => {
            world.event_at.clear();
            let item = world.slotted(&op["item"]).unwrap();
            Ok(json!(godsword::dismantle(world, item)?))
        }
        "useItem" => {
            // InteractionListeners.run with two items: the pair as
            // registered, else flipped (each item with its amount).
            let item = |k: &str| {
                let v = &op[k];
                (
                    v[0].as_i64().unwrap() as i32,
                    v.get(1).and_then(Value::as_i64).unwrap_or(1) as i32,
                )
            };
            let (a, b) = (item("used"), item("with"));
            for (used, with) in [(a, b), (b, a)] {
                let handled = match (used.0, with.0) {
                    (withitem::CALQUAT_FRUIT, withitem::KNIFE) => withitem::calquat(world)?,
                    (withitem::STABBED_SACK, withitem::WATERMELON) => withitem::watermelon(world)?,
                    (withitem::HAY_SACK, withitem::SPEAR) => withitem::hay_sack(world, used)?,
                    (withitem::BLAMISH_OIL, withitem::FISHING_ROD) => {
                        withitem::oil_rod(world, used, with)?
                    }
                    (withitem::THIN_SNAIL, withitem::PESTLE) => withitem::snail(world)?,
                    (u, w)
                        if withitem::POISONS.contains(&u)
                            && withitem::poisonable().contains(&w) =>
                    {
                        withitem::poison(world, u, with)?
                    }
                    (withitem::CLEANING_CLOTH, w) if withitem::poisoned().contains(&w) => {
                        withitem::clean(world, with)?
                    }
                    (u, fruit::KNIFE) if fruit::cutable().contains(&u) => {
                        fruit::use_with(world, u)?
                    }
                    (bolt_pouch::POUCH, w) if bolt_pouch::ALLOWED.contains(&w) => {
                        bolt_pouch::store(world, w)?
                    }
                    _ => continue,
                };
                return Ok(json!(handled));
            }
            Ok(json!("unhandled"))
        }
        "itemOn" => {
            let item = (
                op["item"][0].as_i64().unwrap() as i32,
                op["item"][1].as_i64().unwrap() as i32,
            );
            Ok(json!(
                match (int(op, "id"), op["option"].as_str().unwrap()) {
                    (bolt_pouch::POUCH, "open") => bolt_pouch::open(world)?,
                    (bolt_pouch::POUCH, "destroy") => bolt_pouch::destroy(world, item)?,
                    _ => return Ok(json!("unhandled")),
                }
            ))
        }
        "ifaceOpen" => match int(op, "iface") {
            bolt_pouch::INTERFACE => Ok(json!(bolt_pouch::on_open(world)?)),
            _ => Ok(json!("unhandled")),
        },
        "ifaceButton" => match int(op, "iface") {
            bolt_pouch::INTERFACE => Ok(json!(bolt_pouch::button(world, int(op, "button"))?)),
            _ => Ok(json!("unhandled")),
        },
        "componentOpen" => match int(op, "iface") {
            fur::INTERFACE => {
                fur::open(world)?;
                Ok(Value::Null)
            }
            _ => Ok(json!("unhandled")),
        },
        "componentHandle" => match int(op, "iface") {
            fur::INTERFACE => Ok(json!(fur::handle(
                world,
                int(op, "opcode"),
                int(op, "slot")
            )?)),
            _ => Ok(json!("unhandled")),
        },
        "fileNext" => match world.file {
            // The DialogueFile's handle; its stage never changes.
            Some(d) => {
                fruit::handle(world, &d, fruit::START_DIALOGUE, int(op, "button"))?;
                Ok(json!(fruit::START_DIALOGUE))
            }
            None => Ok(json!("no file")),
        },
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
        "pulse" if op.get("index").is_some() => {
            let Some(pulse) = usize::try_from(int(op, "index"))
                .ok()
                .and_then(|i| world.pulses.get(i).copied())
            else {
                return Ok(json!("no pulse"));
            };
            let i = int(op, "index") as usize;
            let (done, delay) = match pulse {
                Pulse::Grinder(mut p) => {
                    let done = p.pulse(world);
                    world.pulses[i] = Pulse::Grinder(p);
                    (done, p.delay())
                }
                Pulse::Ecto(p) => (p.pulse(world), 3),
                Pulse::Item(mut p) => {
                    let done = p.pulse(world);
                    world.pulses[i] = Pulse::Item(p);
                    (done, 1)
                }
                Pulse::Ammo(mut p) => {
                    let done = p.pulse(world);
                    world.pulses[i] = Pulse::Ammo(p);
                    (done, 1)
                }
                Pulse::Spear(mut p) => {
                    let done = p.pulse(world);
                    world.pulses[i] = Pulse::Spear(p);
                    (done, p.delay)
                }
            };
            Ok(json!([done?, true, delay]))
        }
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
            Some(_) => panic!("an unindexed pulse op of a grinder pulse"),
            None => Ok(json!("no pulse")),
        },
        "stop" => match world.pulse {
            Some(Pulse::Spear(mut pulse)) => {
                pulse.stop(world)?;
                world.pulse = Some(Pulse::Spear(pulse));
                Ok(json!(pulse.running))
            }
            Some(_) => panic!("stop of a pulse without its own stop"),
            None => Ok(json!("no pulse")),
        },
        "on" => {
            let option = op["option"].as_str().unwrap();
            Ok(json!(match (int(op, "id"), option) {
                (ecto::LOADER, "fill") => ecto::fill(world)?,
                (ecto::GRINDER, "wind") => ecto::wind(world)?,
                (ecto::GRINDER, "status") => ecto::status(world)?,
                (ecto::BIN, "empty") => ecto::empty(world)?,
                _ => return Ok(json!("unhandled")),
            }))
        }
        "action" if world.pouch_action.is_some() => {
            let item = world.pouch_action.unwrap();
            bolt_pouch::destroy_action(world, item, int(op, "button"))?;
            Ok(Value::Null)
        }
        "action" => match world.action {
            Some(used) => {
                spirit_shield::attach_action(world, used, int(op, "button"))?;
                Ok(Value::Null)
            }
            None => Ok(json!("no action")),
        },
        "option" => {
            let handled = ghost::collect(world, op["option"].as_str().unwrap())?;
            let stage = world.dialogue.as_ref().map(|d| d.1);
            Ok(json!([handled, stage]))
        }
        "worship" => {
            ecto::worship(world)?;
            Ok(Value::Null)
        }
        "set" => {
            for (k, v) in op["state"].as_object().unwrap() {
                world.state.insert(k.clone(), v.clone());
            }
            Ok(Value::Null)
        }
        "open" => {
            let name = op["dialogue"].as_str().unwrap().to_owned();
            if name == "ghost" {
                let args: Vec<ghost::Arg> = op["args"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|a| match a {
                        Value::Null => ghost::Arg::Null,
                        Value::String(s) if s == "npc" => ghost::Arg::Npc,
                        _ => ghost::Arg::Other,
                    })
                    .collect();
                world.dialogue = Some((name.clone(), 0, 0));
                world.ghost_npc = args.first() == Some(&ghost::Arg::Npc);
                let mut stage = 0;
                let opened = ghost::open(world, &args, &mut stage);
                world.dialogue = Some((name, stage, 0));
                return Ok(json!([opened?, stage]));
            }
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
                "ghost" => ghost::handle(world, int(op, "button"), &mut stage),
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
        pulses: Vec::new(),
        action: None,
        ghost_npc: false,
        event_at: Default::default(),
        file: None,
        pouch_action: None,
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
