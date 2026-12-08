//! Native replay of the runecrafting corpus.
//!
//! The case's declared state answers every query, exactly as the oracle's
//! recording world does, and every recorded call is logged in the same form;
//! each operation's result and log must equal the original's.
use rs09_server::world::runecrafting::{
    self as rc, ALTARS, Error, Kind, Loc, Node, RUINS, RUNES, Result, STAFFS, TALISMANS, TIARAS,
    WorldPulse, abyss, craft, enchant, essence, plugin, pouch, ruins,
};
use rs09_server::{
    definitions::item::{ItemDefinition, Registry, Shared},
    inventory::container::Factory,
    player::persisted::pouches::Manager,
};
use serde_json::{Map, Value, json};

fn bits(v: f64) -> String {
    format!("d:{:016x}", v.to_bits())
}

pub struct World {
    state: Map<String, Value>,
    trace: Vec<Value>,
    /// The pulses submitted to the pulser or run by the pulse manager, in
    /// order.
    pulses: Vec<Pulse>,
    /// The scripts queued, in order.
    scripts: Vec<ruins::Script>,
    /// Whether the case defined MysteriousRuinListener's listeners.
    listening: bool,
    /// TalismanEnchantingListener's registrations, once defined.
    enchanting: bool,
    /// The dialogue actions added, by their altar.
    actions: Vec<&'static rc::Altar>,
    /// Whether the case defined AbyssPlugin's listeners.
    abyss: bool,
}

#[derive(Clone)]
enum Pulse {
    World(WorldPulse<i32>),
    Craft(craft::RuneCraftPulse),
}
impl World {
    fn flag(&self, key: &str) -> bool {
        self.state[key] == Value::Bool(true)
    }
    fn number(&self, key: &str) -> i32 {
        self.state[key].as_i64().unwrap() as i32
    }
    fn emit(&mut self, row: Value) {
        self.trace.push(row);
    }
    fn slots(&mut self) -> &mut Vec<Value> {
        self.state["inventory"].as_array_mut().unwrap()
    }
    fn amount_of(&mut self, id: i32) -> i32 {
        self.slots()
            .iter()
            .filter(|s| s[0] == json!(id))
            .map(|s| s[1].as_i64().unwrap() as i32)
            .sum()
    }
}

impl rc::Host for World {
    /// The NPC's id.
    type Npc = i32;

    fn message(&mut self, text: &str) -> Result<()> {
        self.emit(json!(["message", text]));
        Ok(())
    }
    fn quest_repository_complete(&mut self, quest: &str) -> Result<bool> {
        self.emit(json!(["repositoryComplete", quest]));
        Ok(self.flag("questComplete"))
    }
    fn is_administrator(&mut self) -> Result<bool> {
        self.emit(json!(["rights"]));
        Ok(self.flag("admin"))
    }
    fn has_requirement(&mut self, quest: &str) -> Result<bool> {
        self.emit(json!(["hasRequirement", quest, true]));
        Ok(self.state["requirements"].get(quest) == Some(&Value::Bool(true)))
    }
    fn player_location(&mut self) -> Result<Loc> {
        self.emit(json!(["location"]));
        let at = self.state["location"].as_array().unwrap();
        Ok([0, 1, 2].map(|i| at[i].as_i64().unwrap() as i32))
    }
    fn lock(&mut self, ticks: i32) -> Result<()> {
        self.emit(json!(["lock", "player", ticks]));
        Ok(())
    }
    fn unlock(&mut self) -> Result<()> {
        self.emit(json!(["unlock", "player"]));
        Ok(())
    }
    fn teleport(&mut self, to: Loc) -> Result<()> {
        self.emit(json!(["teleport", "player", to]));
        Ok(())
    }
    fn player_graphics(&mut self, id: i32, height: i32) -> Result<()> {
        self.emit(json!(["graphics", "player", id, height]));
        Ok(())
    }
    fn varp(&mut self, id: i32) -> Result<i32> {
        self.emit(json!(["getVarp", id]));
        let v = self.state["varps"].get(id.to_string());
        Ok(v.map_or(0, |v| v.as_i64().unwrap() as i32))
    }
    fn inventory_contains(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["contains", id, amount]));
        Ok(self.amount_of(id) >= amount)
    }
    fn inventory_slot(&mut self, id: i32) -> Result<i32> {
        self.emit(json!(["getSlot", id]));
        let at = self.slots().iter().position(|s| s[0] == json!(id));
        Ok(at.map_or(-1, |i| i as i32))
    }
    fn inventory_item(&mut self, slot: i32) -> Result<Option<i32>> {
        self.emit(json!(["get", slot]));
        let slots = self.slots();
        if slot < 0 || slot as usize >= slots.len() {
            return Ok(None);
        }
        Ok(slots[slot as usize][0].as_i64().map(|v| v as i32))
    }
    fn item_charge(&mut self, slot: i32) -> Result<i32> {
        let s = &self.slots()[slot as usize];
        let (id, charge) = (s[0].clone(), s[2].as_i64().unwrap() as i32);
        self.emit(json!(["getCharge", id]));
        Ok(charge)
    }
    fn set_item_charge(&mut self, slot: i32, charge: i32) -> Result<()> {
        let s = &mut self.slots()[slot as usize];
        s[2] = json!(charge);
        let id = s[0].clone();
        self.emit(json!(["setCharge", id, charge]));
        Ok(())
    }
    fn inventory_remove(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["remove", id, amount]));
        if self.amount_of(id) < amount {
            return Ok(false);
        }
        let mut left = amount;
        for s in self.slots().iter_mut() {
            if left <= 0 {
                break;
            }
            if s[0] != json!(id) {
                continue;
            }
            let have = s[1].as_i64().unwrap() as i32;
            let take = have.min(left);
            left -= take;
            if have == take {
                *s = Value::Null;
            } else {
                s[1] = json!(have - take);
            }
        }
        Ok(true)
    }
    fn inventory_add(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["add", id, amount]));
        match self.slots().iter_mut().find(|s| s.is_null()) {
            Some(s) => {
                *s = json!([id, amount, 1000]);
                Ok(true)
            }
            None => Ok(false),
        }
    }
    fn reset_abyss(&mut self) -> Result<()> {
        self.emit(json!(["resetAbyss"]));
        self.state["abyss"].as_array_mut().unwrap().clear();
        Ok(())
    }
    fn has_abyss_charge(&mut self, index: i32) -> Result<bool> {
        self.emit(json!(["hasAbyssCharge", index]));
        Ok(self.state["abyss"]
            .as_array()
            .unwrap()
            .contains(&json!(index)))
    }
    fn set_abyss_charge(&mut self, index: i32) -> Result<()> {
        self.emit(json!(["setAbyssCharge", index]));
        self.state["abyss"]
            .as_array_mut()
            .unwrap()
            .push(json!(index));
        Ok(())
    }
    fn essence_teleporter(&mut self) -> Result<i32> {
        self.emit(json!(["essenceTeleporter"]));
        Ok(self.number("teleporter"))
    }
    fn set_essence_teleporter(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["setEssenceTeleporter", id]));
        self.state.insert("teleporter".into(), json!(id));
        Ok(())
    }
    fn random(&mut self, bound: i32) -> Result<i32> {
        if bound <= 0 {
            return Ok(0);
        }
        let v = self.state["draws"].as_array_mut().unwrap().remove(0);
        let v = v.as_i64().unwrap() as i32;
        self.emit(json!(["random", bound, v]));
        Ok(v)
    }
    fn dispatch_teleport(&mut self, npc: &i32, to: Loc) -> Result<()> {
        self.emit(json!([
            "dispatch",
            "TeleportEvent",
            "TELE_OTHER",
            "NPC",
            npc,
            to
        ]));
        Ok(())
    }
    fn global_audio(&mut self, at: Loc, id: i32, delay: i32, loops: i32) -> Result<()> {
        self.emit(json!(["globalAudio", at, id, delay, loops]));
        Ok(())
    }
    fn projectile_to_player(&mut self, _: &i32, id: i32) -> Result<()> {
        self.emit(json!(["projectile", ["entities", id]]));
        Ok(())
    }
    fn projectile_between(&mut self, from: Loc, to: Loc, id: i32, n: [i32; 6]) -> Result<()> {
        self.emit(json!([
            "projectile",
            [
                "locations",
                from,
                to,
                id,
                n[0],
                n[1],
                n[2],
                n[3],
                n[4],
                n[5]
            ]
        ]));
        Ok(())
    }
    fn submit(&mut self, pulse: WorldPulse<i32>) -> Result<()> {
        self.emit(json!(["submit", pulse.class(), pulse.delay()]));
        self.pulses.push(Pulse::World(pulse));
        Ok(())
    }
    fn npc_id(&mut self, npc: &i32) -> Result<i32> {
        self.emit(json!(["npcId"]));
        Ok(*npc)
    }
    fn npc_animate(&mut self, _: &i32, id: i32) -> Result<()> {
        self.emit(json!(["animate", "npc", id, "MID"]));
        Ok(())
    }
    fn npc_face_player(&mut self, _: &i32, ticks: i32) -> Result<()> {
        self.emit(json!(["faceTemporary", ticks]));
        Ok(())
    }
    fn npc_graphics(&mut self, _: &i32, id: i32, height: i32) -> Result<()> {
        self.emit(json!(["graphics", "npc", id, height]));
        Ok(())
    }
    fn npc_chat(&mut self, _: &i32, text: &str) -> Result<()> {
        self.emit(json!(["chat", text]));
        Ok(())
    }
    fn open_overlay(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["openOverlay", id]));
        Ok(())
    }
    fn close_interfaces(&mut self) -> Result<()> {
        self.emit(json!(["closeInterfaces"]));
        Ok(())
    }
    fn close_overlay(&mut self) -> Result<()> {
        self.emit(json!(["closeOverlay"]));
        Ok(())
    }
    fn minimap_state(&mut self, state: i32) -> Result<()> {
        self.emit(json!(["minimapState", state]));
        Ok(())
    }
    fn climb(&mut self, to: Loc) -> Result<()> {
        self.emit(json!(["climb", null, to]));
        Ok(())
    }
    fn run_rune_craft(&mut self, mut pulse: craft::RuneCraftPulse) -> Result<()> {
        self.emit(json!(["run", craft::PULSE_CLASS]));
        let at = self.pulses.len();
        self.pulses.push(Pulse::Craft(pulse.clone()));
        let started = pulse.start(self);
        self.pulses[at] = Pulse::Craft(pulse);
        started
    }
    fn dyn_level(&mut self, skill: i32) -> Result<i32> {
        self.emit(json!(["dynLevel", skill]));
        Ok(self.number("level"))
    }
    fn amount_in_inventory(&mut self, id: i32) -> Result<i32> {
        self.emit(json!(["amountInInventory", id]));
        Ok(self.amount_of(id))
    }
    fn inventory_amount(&mut self, id: i32) -> Result<i32> {
        self.emit(json!(["amount", id]));
        Ok(self.amount_of(id))
    }
    fn item_name(&mut self, id: i32) -> Result<String> {
        let names = &self.state["names"];
        let name = names
            .get(id.to_string())
            .or_else(|| names.get("*"))
            .and_then(|v| v.as_str());
        Ok(name.map_or_else(|| format!("Item {id}"), str::to_owned))
    }
    fn attribute_int(&mut self, key: &str, default: i32) -> Result<i32> {
        self.emit(json!(["getAttribute", key]));
        Ok(self.state["attr"].get(key).map_or(default, int))
    }
    fn world_ticks(&mut self) -> Result<i32> {
        self.emit(json!(["ticks"]));
        Ok(self.number("ticks"))
    }
    fn player_animate(&mut self, id: i32, priority: &str) -> Result<()> {
        self.emit(json!(["animate", "player", id, priority]));
        Ok(())
    }
    fn animate_api(&mut self, id: i32, forced: bool) -> Result<()> {
        self.emit(json!(["animateApi", id, forced]));
        Ok(())
    }
    fn play_audio(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["playAudio", id, 0, 1]));
        Ok(())
    }
    fn remove_item(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["removeItem", id, amount, "INVENTORY"]));
        if self.amount_of(id) < amount {
            return Ok(false);
        }
        let mut left = amount;
        for s in self.slots().iter_mut() {
            if left <= 0 {
                break;
            }
            if s.is_null() || s[0] != json!(id) {
                continue;
            }
            let have = s[1].as_i64().unwrap() as i32;
            let take = have.min(left);
            left -= take;
            if have == take {
                *s = Value::Null;
            } else {
                s[1] = json!(have - take);
            }
        }
        Ok(true)
    }
    fn add_item_or_drop(&mut self, id: i32, amount: i32) -> Result<()> {
        self.emit(json!(["addItemOrDrop", id, amount]));
        self.store(id, amount);
        Ok(())
    }
    fn increment_attribute(&mut self, key: &str, amount: i32) -> Result<()> {
        self.emit(json!(["incrementAttribute", key, amount]));
        Ok(())
    }
    fn next_double(&mut self) -> Result<f64> {
        let v = self.state["doubles"].as_array_mut().unwrap().remove(0);
        let v = v.as_f64().unwrap();
        self.emit(json!(["randomDouble", bits(v)]));
        Ok(v)
    }
    fn math_random(&mut self) -> Result<f64> {
        let v = self.state["mathRandom"].as_array_mut().unwrap().remove(0);
        let v = v.as_f64().unwrap();
        self.emit(json!(["mathRandom", bits(v)]));
        Ok(v)
    }
    fn reward_xp(&mut self, skill: i32, xp: f64) -> Result<()> {
        self.emit(json!(["rewardXP", skill, bits(xp)]));
        Ok(())
    }
    fn in_equipment(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["inEquipment", id, amount]));
        Ok(self.equipment_values().contains(&id))
    }
    fn fog_charges(&mut self, charges: i32) -> Result<i32> {
        self.emit(json!(["fogCharges", charges]));
        Ok(self.number("fogBonus"))
    }
    fn gop_team(&mut self) -> Result<bool> {
        self.emit(json!(["getAttribute", craft::GOP_TEAM]));
        // A declared team is a string the generic getAttribute cannot cast.
        match self.state["attr"].get(craft::GOP_TEAM) {
            None => Ok(false),
            Some(_) => Err(Error::Cast),
        }
    }
    fn finish_task(&mut self, diary: &str, level: i32, task: i32) -> Result<()> {
        self.emit(json!(["finishTask", diary, level, task]));
        Ok(())
    }
    fn diary_complete(&mut self, diary: &str, level: i32) -> Result<bool> {
        self.emit(json!(["diaryComplete", diary, level]));
        Ok(self.flag("diary"))
    }
    fn formula_revision(&mut self) -> Result<i32> {
        Ok(self.state.get("revision").map_or(530, int))
    }
    fn equipment_contains(&mut self, id: i32) -> Result<bool> {
        self.emit(json!(["equipmentContains", id]));
        Ok(self.equipment_values().contains(&id))
    }
    fn equipment_item(&mut self, slot: i32) -> Result<Option<i32>> {
        self.emit(json!(["equipmentGet", slot]));
        Ok(self.equipment_at(slot))
    }
    fn equipment_charge(&mut self, slot: i32) -> Result<i32> {
        let id = self.equipment_at(slot).ok_or(Error::Null)?;
        self.emit(json!(["getCharge", id]));
        Ok(self.number("amuletCharge"))
    }
    fn set_equipment_charge(&mut self, slot: i32, charge: i32) -> Result<()> {
        let id = self.equipment_at(slot).ok_or(Error::Null)?;
        self.emit(json!(["setCharge", id, charge]));
        self.state.insert("amuletCharge".into(), json!(charge));
        Ok(())
    }
    fn equipment_remove(&mut self, id: i32, fire: bool) -> Result<bool> {
        self.emit(json!(["equipmentRemove", id, fire]));
        let map = self.state["equipment"].as_object_mut().unwrap();
        let key = map
            .iter()
            .find(|(_, v)| **v == json!(id))
            .map(|(k, _)| k.clone());
        Ok(key.map(|k| map.remove(&k)).is_some())
    }
    fn quest_complete(&mut self, quest: &str) -> Result<bool> {
        self.emit(json!(["questComplete", quest]));
        Ok(self.state["complete"].get(quest) == Some(&Value::Bool(true)))
    }
    fn can_enter_entrana(&mut self) -> Result<bool> {
        self.emit(json!(["canEnterEntrana"]));
        Ok(self.flag("entrana"))
    }
    fn item_from_equipment(&mut self, slot: &str) -> Result<Option<i32>> {
        self.emit(json!(["getItemFromEquipment", slot]));
        Ok(self.state["equipment"].get(slot).map(int))
    }
    fn set_varp(&mut self, index: i32, value: i32, save: bool) -> Result<()> {
        self.emit(json!(["setVarp", index, value, save]));
        Ok(())
    }
    fn set_varbit(&mut self, id: i32, value: i32, save: bool) -> Result<()> {
        self.emit(json!(["setVarbit", id, value, save]));
        Ok(())
    }
    fn queue_script(&mut self, delay: i32, strength: &str, script: ruins::Script) -> Result<()> {
        self.emit(json!(["queueScript", delay, strength, false]));
        self.scripts.push(script);
        Ok(())
    }
    fn stop_executing(&mut self) -> Result<bool> {
        self.emit(json!(["stopExecuting"]));
        Ok(true)
    }
    fn in_inventory(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["inInventory", id, amount]));
        Ok(self.amount_of(id) >= amount)
    }
    fn send_dialogue(&mut self, message: &str) -> Result<()> {
        self.emit(json!(["dialogue", message]));
        Ok(())
    }
    fn send_dialogue_options(&mut self, title: &str, options: &[&str]) -> Result<()> {
        self.emit(json!(["dialogueOptions", title, options]));
        Ok(())
    }
    fn add_dialogue_action(&mut self, altar: &'static rc::Altar) -> Result<()> {
        self.emit(json!(["addDialogueAction"]));
        self.actions.push(altar);
        Ok(())
    }
    fn visualize(&mut self, anim: i32, priority: &str, gfx: i32, height: i32) -> Result<()> {
        self.emit(json!(["visualize", anim, priority, gfx, height]));
        Ok(())
    }
    fn add_item(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["addItem", id, amount, "INVENTORY"]));
        Ok(self.store(id, amount))
    }
    fn delay_script(&mut self, ticks: i32) -> Result<bool> {
        self.emit(json!(["delayScript", ticks]));
        Ok(false)
    }
    fn skill_level(&mut self, skill: i32) -> Result<i32> {
        self.emit(json!(["level", skill]));
        Ok(self.number("level"))
    }
    fn free_slots(&mut self) -> Result<i32> {
        self.emit(json!(["freeSlots"]));
        Ok(self.slots().iter().filter(|s| s.is_null()).count() as i32)
    }
    fn replace_all_items(&mut self, id: i32, replace: i32) -> Result<()> {
        self.emit(json!(["replaceAllItems", id, replace]));
        for s in self.slots().iter_mut() {
            if !s.is_null() && s[0] == json!(id) {
                s[0] = json!(replace);
            }
        }
        Ok(())
    }
    fn kotlin_random_double(&mut self) -> Result<f64> {
        // ThreadLocalRandom.nextDouble over the case's seed (the oracle sets
        // Thread.threadLocalRandomSeed); nothing is recorded.
        let seed = self.state["tlrSeed"].as_i64().unwrap();
        let seed = seed.wrapping_add(0x9e37_79b9_7f4a_7c15_u64 as i64);
        self.state.insert("tlrSeed".into(), json!(seed));
        let mut z = seed as u64;
        z = (z ^ (z >> 33)).wrapping_mul(0xff51_afd7_ed55_8ccd);
        z = (z ^ (z >> 33)).wrapping_mul(0xc4ce_b9fe_1a85_ec53);
        z ^= z >> 33;
        Ok((z >> 11) as f64 * (1.0 / (1u64 << 53) as f64))
    }
    fn teleport_permitted(&mut self, at: Loc) -> Result<bool> {
        self.emit(json!(["teleportPermitted", at]));
        Ok(!self
            .state
            .get("blocked")
            .and_then(Value::as_array)
            .is_some_and(|b| b.contains(&json!(at))))
    }
    fn object_at(&mut self, at: Loc) -> Result<bool> {
        self.emit(json!(["getObject", at]));
        Ok(self
            .state
            .get("objects")
            .and_then(Value::as_array)
            .is_some_and(|b| b.contains(&json!(at))))
    }
    fn npc_visualize(&mut self, _: &i32, anim: i32, gfx: i32) -> Result<()> {
        self.emit(json!(["npcVisualize", anim, "MID", gfx, 0]));
        Ok(())
    }
    fn npc_reset_masks(&mut self, _: &i32) -> Result<()> {
        self.emit(json!(["npcMasksReset"]));
        Ok(())
    }
    fn decrement_prayer_points(&mut self, amount: f64) -> Result<()> {
        self.emit(json!(["decrementPrayer", bits(amount)]));
        Ok(())
    }
    fn remove_timer(&mut self, class: &str) -> Result<()> {
        self.emit(json!(["removeTimer", class]));
        Ok(())
    }
    fn register_skulled(&mut self, interval: i32) -> Result<()> {
        self.emit(json!(["spawnTimer", "Skulled", interval]));
        self.emit(json!(["registerTimer", "Skulled"]));
        Ok(())
    }
    fn open_npc_dialogue(&mut self, npc: &i32) -> Result<()> {
        self.emit(json!(["npcId"]));
        self.emit(json!(["openDialogue", npc, "npc", 2]));
        Ok(())
    }
    fn tool_animation(&mut self, pickaxe: bool) -> Result<Option<(i32, &'static str)>> {
        self.emit(json!(["getTool", pickaxe]));
        Ok(self.state.get("tool").map(|t| (int(t), "MID")))
    }
    fn node_name(&mut self, node: &Node) -> Result<Option<String>> {
        Ok(self
            .state
            .get("sceneryNames")
            .and_then(|n| n.get(node.id.to_string()))
            .and_then(Value::as_str)
            .map(str::to_owned))
    }
    fn log(&mut self, origin: &str, level: &str, message: &str) -> Result<()> {
        self.emit(json!(["log", origin, level, message]));
        Ok(())
    }
    fn stat_level(&mut self, skill: i32) -> Result<i32> {
        self.emit(json!(["statLevel", skill]));
        Ok(self.number("level"))
    }
    fn has_item(&mut self, id: i32) -> Result<bool> {
        self.emit(json!(["hasItem", id]));
        Ok(self.state["has"].as_array().unwrap().contains(&json!(id)))
    }
    fn attribute_bool(&mut self, key: &str, default: bool) -> Result<bool> {
        self.emit(json!(["getAttribute", key]));
        Ok(self.state["attr"]
            .get(key)
            .map_or(default, |v| v == &Value::Bool(true)))
    }
    fn set_attribute_bool(&mut self, key: &str, value: bool) -> Result<()> {
        self.emit(json!(["setAttribute", key, value]));
        Ok(())
    }
    fn create_drop(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["createDrop", id, [3021, 4812, 0]]));
        Ok(())
    }
    fn open_dialogue(&mut self, key: i32, item: i32) -> Result<()> {
        self.emit(json!(["openDialogue", key, item]));
        Ok(())
    }
}

/// The item definitions the pouches' containers read: every id the cases
/// use, none stackable.
fn pouch_definitions() -> Registry {
    let mut definitions = Registry::default();
    for id in [0, 1436, 7936, 1438] {
        definitions.insert(
            id,
            Shared::new(ItemDefinition {
                id,
                ..Default::default()
            }),
        );
    }
    definitions
}

/// The case's pouches: a new PouchManager, then `parse` of the declared
/// rows.
fn pouch_manager(state: &Map<String, Value>, factory: &Factory, items: &Registry) -> Manager {
    let mut manager = Manager::new(factory).unwrap();
    if let Some(saved) = state.get("pouches") {
        let saved = rs09_game_core::java_json::parse(&saved.to_string()).unwrap();
        let rs09_game_core::java_json::Json::Array(rows) = saved else {
            panic!("pouches is not an array")
        };
        manager.parse(&rows, factory, items).unwrap();
    }
    manager
}

impl World {
    fn equipment_values(&self) -> Vec<i32> {
        self.state["equipment"]
            .as_object()
            .unwrap()
            .values()
            .map(int)
            .collect()
    }
    /// `Equipment.get(slot)` of the adapter: the amulet slot is "NECK".
    fn equipment_at(&self, slot: i32) -> Option<i32> {
        let key = if slot == 2 {
            "NECK".to_owned()
        } else {
            slot.to_string()
        };
        self.state["equipment"].get(key).map(int)
    }
    /// ContentAPI's store: a stackable stack grows, otherwise free slots.
    fn store(&mut self, id: i32, amount: i32) -> bool {
        let stack = self.state["stackable"]
            .as_array()
            .unwrap()
            .contains(&json!(id));
        let slots = self.slots();
        if stack && let Some(s) = slots.iter_mut().find(|s| !s.is_null() && s[0] == json!(id)) {
            s[1] = json!(s[1].as_i64().unwrap() as i32 + amount);
            return true;
        }
        let mut left = if stack { 1 } else { amount };
        for s in slots.iter_mut() {
            if left <= 0 {
                break;
            }
            if s.is_null() {
                *s = json!([id, if stack { amount } else { 1 }, 1000]);
                left -= 1;
            }
        }
        left <= 0
    }
}

fn int(v: &Value) -> i32 {
    v.as_i64().unwrap() as i32
}

fn node(v: &Value) -> (Node, Option<i32>) {
    let n = v.as_array().unwrap();
    let id = int(&n[1]);
    match n[0].as_str().unwrap() {
        "scenery" => (
            Node {
                kind: Kind::Scenery,
                id,
                location: Some([int(&n[2]), int(&n[3]), int(&n[4])]),
            },
            None,
        ),
        "npc" => (
            Node {
                kind: Kind::Npc,
                id,
                location: None,
            },
            Some(id),
        ),
        _ => (
            Node {
                kind: Kind::Item,
                id,
                location: None,
            },
            None,
        ),
    }
}

fn name<T>(v: Option<&T>, f: impl Fn(&T) -> &'static str) -> Value {
    v.map_or(Value::Null, |v| json!(f(v)))
}

fn registrations(w: &mut World) {
    for r in plugin::registrations() {
        let row = match r {
            plugin::Registration::Define(class) => json!(["definePlugin", class]),
            plugin::Registration::Scenery(id, key) => {
                json!(["sceneryHandler", id, key, rc::PLUGIN_CLASS])
            }
            plugin::Registration::Npc(id, key) => json!(["npcHandler", id, key, rc::PLUGIN_CLASS]),
            plugin::Registration::Item(id, key) => {
                let class = if (5509..=5515).contains(&id) {
                    plugin::POUCH_CLASS
                } else {
                    rc::PLUGIN_CLASS
                };
                json!(["itemHandler", id, key, class])
            }
            plugin::Registration::UseWith(id) => json!(["addHandler", id, 2]),
        };
        w.emit(row);
    }
}

fn ruin_registrations(w: &mut World) {
    for r in ruins::registrations() {
        let row = match r {
            ruins::Registration::UseWith { used, with } => {
                json!(["listen.useWith", "SCENERY", used, with])
            }
            ruins::Registration::On { ids, option } => {
                json!(["listen.on", ids, "SCENERY", [option]])
            }
            ruins::Registration::Equip(ids) => json!(["listen.equip", ids]),
            ruins::Registration::Unequip(ids) => json!(["listen.unequip", ids]),
        };
        w.emit(row);
    }
}

fn lookups(op: &Value) -> Value {
    let ids = |k: &str| -> Vec<i32> { op[k].as_array().unwrap().iter().map(int).collect() };
    let objects = ids("objects");
    let items = ids("items");
    let npcs = ids("npcs");
    json!({
        "altars": objects.iter().map(|&i| name(rc::altar_for_object(i), |a| a.name)).collect::<Vec<_>>(),
        "ruins": objects.iter().map(|&i| name(rc::ruins_for_object(i), |a| a.name)).collect::<Vec<_>>(),
        "talismans": items.iter().map(|&i| name(rc::talisman_for_item(i), |a| a.name)).collect::<Vec<_>>(),
        "tiaras": items.iter().map(|&i| name(rc::tiara_for_item(i), |a| a.name)).collect::<Vec<_>>(),
        "staffs": items.iter().map(|&i| name(rc::staff_for_item(i), |a| a.name)).collect::<Vec<_>>(),
        "runes": items.iter().map(|&i| name(rc::rune_for_item(i), |a| a.name)).collect::<Vec<_>>(),
        "wizards": npcs.iter().map(|&i| essence::WIZARDS[essence::for_npc(i)].name).collect::<Vec<_>>(),
    })
}

fn tables() -> Value {
    json!({
        "runes": RUNES.iter().map(|r| json!([r.name, r.item, r.level, bits(r.experience), r.multiple, r.is_normal()])).collect::<Vec<_>>(),
        "altars": ALTARS.iter().map(|a| json!([a.name, a.object, a.portal, a.rift, a.rune, name(a.ruin(), |r| r.name),
            name(a.talisman(), |r| r.name), name(a.tiara(), |r| r.name), name(a.staff(), |r| r.name), a.is_ourania()])).collect::<Vec<_>>(),
        "ruins": RUINS.iter().map(|r| json!([r.name, r.object_ids, r.base, r.end, name(r.talisman(), |t| t.name),
            name(r.tiara(), |t| t.name), name(r.staff(), |t| t.name)])).collect::<Vec<_>>(),
        "talismans": TALISMANS.iter().map(|t| json!([t.name, t.item, name(t.ruin(), |r| r.name), name(t.tiara(), |r| r.name),
            name(t.staff(), |r| r.name)])).collect::<Vec<_>>(),
        "tiaras": TIARAS.iter().map(|t| json!([t.name, t.item, bits(t.experience), name(rc::talisman_named(t.name), |r| r.name)])).collect::<Vec<_>>(),
        "staffs": STAFFS.iter().map(|t| json!([t.name, t.item, name(rc::talisman_named(t.name), |r| r.name)])).collect::<Vec<_>>(),
        "wizards": essence::WIZARDS.iter().map(|w| json!([w.name, w.npc, w.mask, w.location])).collect::<Vec<_>>(),
        "locations": essence::LOCATIONS,
    })
}

fn kind_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Npc => "NPC",
        Kind::Scenery => "SCENERY",
        Kind::Item => "ITEM",
    }
}

fn failure(e: Error) -> Value {
    match e {
        Error::Null => json!("Null"),
        Error::Cast => json!("Cast"),
        Error::Index => json!("Index"),
        Error::Binding(b) => panic!("binding failure in a replay: {b}"),
    }
}

/// Replays one case: each operation's result (or failure) and its log.
pub fn replay(case: &Value) -> Value {
    let mut w = World {
        state: case["state"].as_object().unwrap().clone(),
        trace: Vec::new(),
        pulses: Vec::new(),
        scripts: Vec::new(),
        listening: false,
        enchanting: false,
        actions: Vec::new(),
        abyss: false,
    };
    let items = pouch_definitions();
    let factory = Factory::new(&items);
    let mut manager = pouch_manager(&w.state, &factory, &items);
    let mut out = Vec::new();
    for op in case["ops"].as_array().unwrap() {
        w.trace.clear();
        let result: Result<Value> = match op["op"].as_str().unwrap() {
            "registrations" => {
                registrations(&mut w);
                Ok(Value::Null)
            }
            "lookups" => Ok(lookups(op)),
            "tables" => Ok(tables()),
            "set" => {
                for (k, v) in op["state"].as_object().unwrap() {
                    w.state.insert(k.clone(), v.clone());
                }
                Ok(Value::Null)
            }
            "handle" => {
                let (n, npc) = node(&op["node"]);
                plugin::handle(&mut w, &n, npc.as_ref(), op["option"].as_str().unwrap())
                    .map(|b| json!(b))
            }
            "pouch" => {
                let mut pouches = pouch::Pouches {
                    manager: &mut manager,
                    factory: &factory,
                    items: &items,
                };
                pouch::handle(
                    &mut w,
                    &mut pouches,
                    int(&op["id"]),
                    op["option"].as_str().unwrap(),
                )
                .map(|b| json!(b))
            }
            "repair" => {
                let mut pouches = pouch::Pouches {
                    manager: &mut manager,
                    factory: &factory,
                    items: &items,
                };
                let target = op.get("target").filter(|t| !t.is_null()).map(int);
                pouch::repair(&mut w, &mut pouches, target).map(|b| json!(b))
            }
            "pouches" => {
                let mut root = rs09_game_core::java_json::Json::object();
                manager.save(&mut root).unwrap();
                Ok(serde_json::from_str(&root.get("pouches").unwrap().text()).unwrap())
            }
            "teleport" => essence::teleport(&mut w, &int(&op["npc"])).map(|_| Value::Null),
            "home" => {
                let (n, _) = node(&op["node"]);
                essence::home(&mut w, n.location.unwrap()).map(|_| Value::Null)
            }
            "pulse" => {
                let at = int(&op["pulse"]) as usize;
                let Pulse::World(mut pulse) = w.pulses[at].clone() else {
                    panic!("pulse() of a craft pulse")
                };
                let done = pulse.pulse(&mut w);
                w.pulses[at] = Pulse::World(pulse);
                done.map(|b| json!(b))
            }
            "update" => {
                let at = int(&op["pulse"]) as usize;
                // The harness's `pulses.get(i)`: no pulse is an Index.
                match w.pulses.get(at).cloned() {
                    None => Err(Error::Index),
                    Some(Pulse::World(_)) => panic!("update() of a world pulse"),
                    Some(Pulse::Craft(mut pulse)) => {
                        let done = pulse.update(&mut w);
                        w.pulses[at] = Pulse::Craft(pulse);
                        done.map(|b| json!(b))
                    }
                }
            }
            "running" => match w.pulses.get(int(&op["pulse"]) as usize) {
                None => Err(Error::Index),
                Some(Pulse::Craft(p)) => Ok(json!(p.running)),
                Some(Pulse::World(_)) => panic!("running of a world pulse"),
            },
            "ruinListeners" => {
                ruin_registrations(&mut w);
                w.listening = true;
                Ok(Value::Null)
            }
            "enchantListeners" => {
                for (altar, used) in enchant::registrations() {
                    w.emit(json!(["listen.useWith", "SCENERY", used, [altar.object]]));
                }
                w.enchanting = true;
                Ok(Value::Null)
            }
            "action" => match w.actions.get(int(&op["action"]) as usize).copied() {
                None => Err(Error::Index),
                Some(altar) => {
                    enchant::dialogue_action(&mut w, altar, int(&op["button"])).map(|_| Value::Null)
                }
            },
            "useWith" => {
                let (used, with) = (int(&op["used"]), int(&op["with"]));
                let altar = enchant::registrations()
                    .into_iter()
                    .find(|(a, u)| a.object == with && u.contains(&used));
                if w.enchanting
                    && let Some((altar, _)) = altar
                {
                    enchant::handle_use(&mut w, altar, used).map(|b| json!(b))
                } else if w.listening
                    && ruins::allowed_used().contains(&used)
                    && ruins::allowed_with().contains(&with)
                {
                    ruins::handle_talisman(&mut w, used, with).map(|b| json!(b))
                } else {
                    Ok(json!("none"))
                }
            }
            "on" => {
                let id = int(&op["id"]);
                if w.listening && op["option"] == "enter" && ruins::allowed_with().contains(&id) {
                    ruins::handle_tiara_or_staff(&mut w, id).map(|b| json!(b))
                } else {
                    Ok(json!("none"))
                }
            }
            "equip" => {
                if w.listening && ruins::rc_items().contains(&int(&op["id"])) {
                    ruins::equip_changed(&mut w).map(|b| json!(b))
                } else {
                    Ok(json!("none"))
                }
            }
            "script" => match w.scripts.get(int(&op["script"]) as usize).copied() {
                None => Err(Error::Index),
                Some(script) => script.run(&mut w, int(&op["stage"])).map(|b| json!(b)),
            },
            "combine" => {
                let used = craft::Used {
                    id: int(&op["used"]),
                    amount: 1,
                };
                craft::combination_handle(&mut w, used, int(&op["with"])).map(|b| json!(b))
            }
            "abyssListeners" => {
                for r in abyss::registrations() {
                    let row = match r {
                        abyss::Registration::Define(class) => json!(["definePlugin", class]),
                        abyss::Registration::On {
                            id: Some(id),
                            kind,
                            option,
                            ..
                        } => json!(["listen.on", [id], kind_name(kind), [option]]),
                        abyss::Registration::On {
                            id: None,
                            kind,
                            option,
                            ..
                        } => json!(["listen.onType", kind_name(kind), [option]]),
                    };
                    w.emit(row);
                }
                w.abyss = true;
                Ok(Value::Null)
            }
            "abyssOn" => {
                let kind = if op["type"] == "NPC" {
                    Kind::Npc
                } else {
                    Kind::Scenery
                };
                let id = int(&op["id"]);
                let option = op["option"].as_str().unwrap();
                let at = op["at"].as_array().unwrap();
                let listener = abyss::registrations().into_iter().find_map(|r| match r {
                    abyss::Registration::On {
                        id: Some(i),
                        kind: k,
                        option: o,
                        listener,
                    } if i == id && k == kind && o == option => Some(listener),
                    _ => None,
                });
                let listener = listener.or_else(|| {
                    abyss::registrations().into_iter().find_map(|r| match r {
                        abyss::Registration::On {
                            id: None,
                            kind: k,
                            option: o,
                            listener,
                        } if k == kind && o == option => Some(listener),
                        _ => None,
                    })
                });
                match listener.filter(|_| w.abyss) {
                    None => Ok(json!("none")),
                    Some(listener) => {
                        let n = Node {
                            kind,
                            id,
                            location: (kind == Kind::Scenery)
                                .then(|| [int(&at[0]), int(&at[1]), int(&at[2])]),
                        };
                        abyss::handle(&mut w, listener, &n, Some(&id)).map(|b| json!(b))
                    }
                }
            }
            "abyssLoc" => {
                let l = abyss::AbyssLoc {
                    radius: op["radius"].as_f64().unwrap(),
                    angle: op["angle"].as_f64().unwrap(),
                };
                let segment = l.segment();
                let abs = l.to_abs();
                let attract = bits(l.attract(1).radius);
                l.is_valid(&mut w).map(|valid| {
                    json!({"segment": segment, "abs": abs, "attract": attract, "valid": valid})
                })
            }
            "abyssFromAbs" => {
                let at = op["at"].as_array().unwrap();
                let l = abyss::AbyssLoc::from_abs([int(&at[0]), int(&at[1]), int(&at[2])]);
                Ok(json!([bits(l.radius), bits(l.angle)]))
            }
            "innerRing" => {
                let at = op["at"].as_array().unwrap();
                abyss::inner_ring(&mut w, [int(&at[0]), int(&at[1]), int(&at[2])]).map(|l| json!(l))
            }
            "abyssalDeath" => {
                w.emit(json!(["superFinalizeDeath"]));
                abyss::abyssal_finalize_death(&mut w, op["killer"] == "player").map(|_| Value::Null)
            }
            "multiplier" => {
                let rune = rc::rune_for_name(op["rune"].as_str().unwrap()).unwrap();
                craft::multiplier(
                    &mut w,
                    int(&op["level"]),
                    rune,
                    int(&op["revision"]),
                    op["diary"] == Value::Bool(true),
                )
                .map(|i| json!(i))
            }
            other => panic!("unknown op {other}"),
        };
        let mut row = Map::new();
        match result {
            Ok(v) => {
                row.insert("result".into(), v);
            }
            Err(e) => {
                row.insert("throws".into(), failure(e));
            }
        }
        row.insert("trace".into(), Value::Array(std::mem::take(&mut w.trace)));
        out.push(Value::Object(row));
    }
    Value::Array(out)
}
