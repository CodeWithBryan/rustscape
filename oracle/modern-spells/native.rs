//! Native replay of the standard-book spell listener corpus.
//!
//! The case's declared state answers every query exactly as the oracle's
//! recording world does (oracle/modern-spells/adapters), and every recorded
//! call is logged in the same form; each operation's result, log,
//! inventory and attributes must equal the original's.
use rs09_server::world::spells::modern::{
    self as m, Attr, Error, Event, Host, ItemNode, MovementPulse, Result, Script, Strength, Target,
};
use rs09_server::world::spells::plugins::{self as p, CastTarget, GroundInfo};
use serde_json::{Map, Value, json};

fn bits(v: f64) -> String {
    format!("d:{:016x}", v.to_bits())
}

/// A scenery target: its id and tile.
#[derive(Clone, Debug, PartialEq)]
pub struct Scenery {
    pub id: i32,
    pub at: [i32; 3],
}

pub struct World {
    state: Map<String, Value>,
    trace: Vec<Value>,
    movement: Option<MovementPulse<Scenery>>,
    script: Option<Script>,
    orb: Option<m::SkillDialogue>,
    pulse: Option<p::Pulse<Ground>>,
    timer: bool,
}

/// A ground item of a case (the target, or the manager's answer), with the
/// Ahab beer marked.
#[derive(Clone, Debug, PartialEq)]
pub struct Ground {
    pub info: GroundInfo,
    pub ahab: bool,
}

fn ground_of(v: &Value) -> Ground {
    Ground {
        info: GroundInfo {
            id: v["id"].as_i64().unwrap() as i32,
            amount: v["amount"].as_i64().unwrap() as i32,
            charge: v["charge"].as_i64().unwrap() as i32,
            at: loc(&v["at"]).unwrap(),
        },
        ahab: false,
    }
}

fn loc(v: &Value) -> Option<[i32; 3]> {
    let a = v.as_array()?;
    Some([
        a[0].as_i64()? as i32,
        a[1].as_i64()? as i32,
        a[2].as_i64()? as i32,
    ])
}

impl World {
    fn emit(&mut self, row: Value) {
        self.trace.push(row);
    }
    fn flag(&self, key: &str) -> bool {
        self.state.get(key) == Some(&Value::Bool(true))
    }
    fn number(&self, key: &str) -> i32 {
        self.state[key].as_i64().unwrap() as i32
    }
    fn listed(&self, key: &str, value: &str) -> bool {
        self.state[key]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v.as_str() == Some(value))
    }
    fn def(&self, id: i32, field: &str) -> Option<&Value> {
        self.state["defs"].get(id.to_string())?.get(field)
    }
    fn inv(&mut self) -> &mut Vec<Value> {
        self.state.get_mut("inv").unwrap().as_array_mut().unwrap()
    }
    fn amount_of(&self, id: i32) -> i32 {
        self.state["inv"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|s| s.as_array())
            .filter(|s| s[0].as_i64() == Some(id as i64))
            .map(|s| s[1].as_i64().unwrap() as i32)
            .sum()
    }
    fn take(&mut self, id: i32, mut amount: i32) -> bool {
        if amount <= 0 || self.amount_of(id) < amount {
            return false;
        }
        for slot in self.inv().iter_mut() {
            if amount <= 0 {
                break;
            }
            let Some(s) = slot.as_array_mut() else {
                continue;
            };
            if s[0].as_i64() != Some(id as i64) {
                continue;
            }
            let have = s[1].as_i64().unwrap() as i32;
            let used = have.min(amount);
            amount -= used;
            if have - used == 0 {
                *slot = Value::Null;
            } else {
                s[1] = json!(have - used);
            }
        }
        true
    }
    fn put(&mut self, id: i32, amount: i32) -> bool {
        for slot in self.inv().iter_mut() {
            if let Some(s) = slot.as_array_mut()
                && s[0].as_i64() == Some(id as i64)
            {
                s[1] = json!(s[1].as_i64().unwrap() as i32 + amount);
                return true;
            }
        }
        for slot in self.inv().iter_mut() {
            if slot.is_null() {
                *slot = json!([id, amount]);
                return true;
            }
        }
        false
    }
    fn attr_json(value: &Attr) -> Value {
        match value {
            Attr::Int(v) => json!(v),
            Attr::Bool(v) => json!(v),
            Attr::Str(v) => json!(v),
            Attr::Items(items) => Value::Array(items.iter().map(|(i, a)| json!([i, a])).collect()),
        }
    }
    fn target(&self) -> &Value {
        &self.state["target"]
    }
}

fn event_json(event: &Event) -> Value {
    match event {
        Event::SpellCast(book, id, target) => {
            json!(["SpellCastEvent", book.name(), id, target])
        }
        Event::Teleport(at) => json!(["TeleportEvent", "NORMAL", "SPELL", -1, at]),
        Event::ItemAlchemization(id, high) => json!(["ItemAlchemizationEvent", id, high]),
        Event::ResourceProduced(id, amount, source) => {
            json!(["ResourceProducedEvent", id, amount, source, -1])
        }
    }
}

impl Host for World {
    type Node = Scenery;

    fn remove_weak_scripts(&mut self) -> Result<()> {
        self.emit(json!(["removeWeakScripts"]));
        Ok(())
    }
    fn movement_pulse(&mut self, pulse: MovementPulse<Scenery>) -> Result<()> {
        self.emit(json!(["movementPulse"]));
        self.movement = Some(pulse);
        Ok(())
    }
    fn walk_step(&mut self) -> Result<bool> {
        self.emit(json!(["walkStep"]));
        Ok(false)
    }
    fn stop_pulse(&mut self) -> Result<()> {
        self.emit(json!(["stopPulse"]));
        Ok(())
    }
    fn center_location(&mut self, _: &Target<Scenery>) -> Result<Option<[i32; 3]>> {
        self.emit(json!(["centerLocation"]));
        Ok(self.target().get("center").and_then(loc))
    }
    fn node_face_location(
        &mut self,
        _: &Target<Scenery>,
        from: [i32; 3],
    ) -> Result<Option<[i32; 3]>> {
        self.emit(json!(["nodeFaceLocation", from]));
        Ok(self.target().get("face").and_then(loc))
    }
    fn line_of_sight(&mut self, _: &Target<Scenery>) -> Result<bool> {
        self.emit(json!(["lineOfSight"]));
        Ok(self.flag("los"))
    }
    fn face_location(&mut self, location: Option<[i32; 3]>) -> Result<()> {
        self.emit(json!(["faceLocation", location]));
        Ok(())
    }
    fn attribute(&mut self, key: &str) -> Result<Option<Attr>> {
        self.emit(json!(["getAttribute", key]));
        Ok(self.state["attr"].get(key).map(|v| match v {
            Value::Number(n) => Attr::Int(n.as_i64().unwrap() as i32),
            Value::Bool(b) => Attr::Bool(*b),
            Value::String(s) => Attr::Str(s.clone()),
            Value::Array(a) => Attr::Items(
                a.iter()
                    .map(|p| (p[0].as_i64().unwrap() as i32, p[1].as_i64().unwrap() as i32))
                    .collect(),
            ),
            other => panic!("attribute {other}"),
        }))
    }
    fn set_attribute(&mut self, key: &str, value: Attr) -> Result<()> {
        let v = Self::attr_json(&value);
        self.emit(json!(["setAttribute", key, v]));
        self.state["attr"]
            .as_object_mut()
            .unwrap()
            .insert(key.into(), v);
        Ok(())
    }
    fn remove_attribute(&mut self, key: &str) -> Result<()> {
        self.emit(json!(["removeAttribute", key]));
        self.state["attr"].as_object_mut().unwrap().remove(key);
        Ok(())
    }
    fn ticks(&mut self) -> Result<i32> {
        self.emit(json!(["ticks"]));
        Ok(self.number("ticks"))
    }
    fn level(&mut self, skill: i32) -> Result<i32> {
        self.emit(json!(["level", skill]));
        Ok(self.state["levels"]
            .get(skill.to_string())
            .map_or(1, |v| v.as_i64().unwrap() as i32))
    }
    fn add_experience(&mut self, skill: i32, amount: f64) -> Result<()> {
        self.emit(json!(["xp", skill, bits(amount)]));
        Ok(())
    }
    fn message(&mut self, text: &str) -> Result<()> {
        self.emit(json!(["message", text]));
        Ok(())
    }
    fn api_message(&mut self, text: &str) -> Result<()> {
        self.emit(json!(["sendMessage", text]));
        Ok(())
    }
    fn packet_message(&mut self, text: &str) -> Result<()> {
        self.emit(json!(["packetMessage", text]));
        Ok(())
    }
    fn dialogue(&mut self, text: &str) -> Result<()> {
        self.emit(json!(["dialogue", text]));
        Ok(())
    }
    fn equipment(&mut self, slot: i32) -> Result<Option<i32>> {
        self.emit(json!(["equipment", slot]));
        Ok(self.state["equip"]
            .get(slot.to_string())
            .map(|v| v.as_i64().unwrap() as i32))
    }
    fn inventory_amount(&mut self, id: i32) -> Result<i32> {
        self.emit(json!(["amount", id]));
        Ok(self.amount_of(id))
    }
    fn inventory_remove(&mut self, items: &[(i32, i32)]) -> Result<bool> {
        let all: Vec<Value> = items.iter().map(|(i, a)| json!([i, a])).collect();
        self.emit(json!(["remove", all]));
        let mut removed_all = true;
        for &(id, amount) in items {
            if !self.take(id, amount) {
                removed_all = false;
            }
        }
        Ok(removed_all)
    }
    fn inventory_add(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["add", id, amount]));
        Ok(self.put(id, amount))
    }
    fn has_space_for(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["hasSpaceFor", id, amount]));
        Ok(self.flag("space"))
    }
    fn inventory_slots(&mut self) -> Result<Vec<Option<ItemNode>>> {
        self.emit(json!(["toArray"]));
        Ok(self.state["inv"]
            .as_array()
            .unwrap()
            .iter()
            .enumerate()
            .map(|(slot, s)| {
                s.as_array().map(|s| ItemNode {
                    id: s[0].as_i64().unwrap() as i32,
                    amount: s[1].as_i64().unwrap() as i32,
                    slot: slot as i32,
                })
            })
            .collect())
    }
    fn in_inventory(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["inInventory", id, amount]));
        Ok(self.amount_of(id) >= amount)
    }
    fn amount_in_inventory(&mut self, id: i32) -> Result<i32> {
        self.emit(json!(["amountInInventory", id]));
        Ok(self.amount_of(id))
    }
    fn add_item(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["addItem", id, amount, "INVENTORY"]));
        Ok(self.put(id, amount))
    }
    fn is_tele_blocked(&mut self) -> Result<bool> {
        self.emit(json!(["teleBlocked"]));
        Ok(self.flag("teleBlocked"))
    }
    fn teleport(&mut self, location: [i32; 3]) -> Result<bool> {
        self.emit(json!(["teleport", location, "NORMAL"]));
        Ok(self.flag("teleportSent"))
    }
    fn dispatch(&mut self, event: Event) -> Result<()> {
        self.emit(json!(["dispatch", event_json(&event)]));
        Ok(())
    }
    fn has_requirement(&mut self, quest: &str, message: bool) -> Result<bool> {
        self.emit(json!(["hasRequirement", quest, message]));
        Ok(self.listed("quests", quest))
    }
    fn finish_task(&mut self, diary: &str, level: i32, index: i32) -> Result<()> {
        self.emit(json!(["finishTask", diary, level, index]));
        Ok(())
    }
    fn diary_level(&mut self, diary: &str) -> Result<i32> {
        self.emit(json!(["diaryLevel", diary]));
        Ok(self.number("diaryLevel"))
    }
    fn house_exit(&mut self) -> Result<Option<[i32; 3]>> {
        self.emit(json!(["houseExit"]));
        Ok(loc(&self.state["houseExit"]))
    }
    fn house_pre_enter(&mut self, building: bool) -> Result<()> {
        self.emit(json!(["housePreEnter", building]));
        Ok(())
    }
    fn house_enter_location(&mut self) -> Result<Option<[i32; 3]>> {
        self.emit(json!(["houseEnterLocation"]));
        Ok(loc(&self.state["houseEnter"]))
    }
    fn house_post_enter(&mut self, building: bool) -> Result<()> {
        self.emit(json!(["housePostEnter", building]));
        Ok(())
    }
    fn home_location(&mut self) -> Result<Option<[i32; 3]>> {
        self.emit(json!(["homeLocation"]));
        Ok(loc(&self.state["home"]))
    }
    fn reset_walk(&mut self) -> Result<()> {
        self.emit(json!(["resetWalk"]));
        Ok(())
    }
    fn clear_pulses(&mut self) -> Result<()> {
        self.emit(json!(["clearPulses"]));
        Ok(())
    }
    fn current_pulse_is_movement(&mut self) -> Result<bool> {
        self.emit(json!(["currentPulse"]));
        Ok(self.flag("walking"))
    }
    fn has_timer(&mut self, name: &str) -> Result<bool> {
        self.emit(json!(["getTimer", name]));
        Ok(self.listed("timers", name))
    }
    fn teleport_locked(&mut self) -> Result<bool> {
        self.emit(json!(["teleportLocked"]));
        Ok(self.flag("teleportLocked"))
    }
    fn restricted(&mut self, restriction: &str) -> Result<bool> {
        self.emit(json!(["restricted", restriction]));
        Ok(self.flag("restricted"))
    }
    fn in_zone(&mut self, name: &str) -> Result<bool> {
        self.emit(json!(["inZone", name]));
        Ok(self.listed("zones", name))
    }
    fn bones_to_peaches(&mut self) -> Result<bool> {
        self.emit(json!(["bonesToPeaches"]));
        Ok(self.flag("bonesToPeaches"))
    }
    fn queue_script(
        &mut self,
        delay: i32,
        strength: Strength,
        persist: bool,
        script: Script,
    ) -> Result<()> {
        self.emit(json!(["queueScript", delay, strength.name(), persist]));
        self.script = Some(script);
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
    fn set_script_state(&mut self, state: i32) -> Result<()> {
        self.emit(json!(["setScriptState", state]));
        Ok(())
    }
    fn global_audio(
        &mut self,
        location: [i32; 3],
        id: i32,
        delay: i32,
        loops: i32,
        radius: i32,
    ) -> Result<()> {
        self.emit(json!(["globalAudio", location, id, delay, loops, radius]));
        Ok(())
    }
    fn play_audio(&mut self, id: i32, delay: i32, loops: i32, radius: i32) -> Result<()> {
        self.emit(json!(["playAudio", id, delay, loops, null, radius]));
        Ok(())
    }
    fn send_graphic(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["sendGraphic", id]));
        Ok(())
    }
    fn send_animation(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["sendAnimation", id]));
        Ok(())
    }
    fn set_teleport_location(&mut self, location: [i32; 3]) -> Result<()> {
        self.emit(json!(["teleportLocation", location]));
        Ok(())
    }
    fn visualize(&mut self, animation: m::Animation, graphics: m::Graphics) -> Result<()> {
        self.emit(json!([
            "visualize",
            animation.id,
            animation.priority,
            graphics.id,
            graphics.height,
            graphics.delay
        ]));
        Ok(())
    }
    fn lock(&mut self, ticks: i32) -> Result<()> {
        self.emit(json!(["lock", ticks]));
        Ok(())
    }
    fn viewed_tab(&mut self, tab: i32) -> Result<()> {
        self.emit(json!(["viewedTab", tab]));
        Ok(())
    }
    fn run_smelting(&mut self, item: ItemNode, bar: usize, amount: i32, heat: bool) -> Result<()> {
        let name = rs09_server::world::smelting::BARS[bar].name;
        self.emit(json!([
            "run",
            format!("SmeltingPulse {} {name} {amount} {heat}", item.id)
        ]));
        Ok(())
    }
    fn skill_dialogue(&mut self, dialogue: m::SkillDialogue) -> Result<()> {
        self.emit(json!(["skillDialogue", m::CHARGE_ORBS[dialogue.orb].orb]));
        self.orb = Some(dialogue);
        Ok(())
    }
    fn location(&mut self) -> Result<Option<[i32; 3]>> {
        Ok(loc(&self.state["loc"]))
    }
    fn item_name(&mut self, id: i32) -> Option<String> {
        let names = &self.state["names"];
        Some(
            names
                .get(id.to_string())
                .or_else(|| names.get("*"))
                .and_then(|v| v.as_str())
                .map_or_else(|| format!("Item {id}"), str::to_string),
        )
    }
    fn tradeable(&mut self, id: i32) -> Result<bool> {
        Ok(self.def(id, "tradeable") == Some(&Value::Bool(true)))
    }
    fn alchemizable(&mut self, id: i32) -> Result<bool> {
        Ok(self.def(id, "alchemizable") == Some(&Value::Bool(true)))
    }
    fn alchemy_value(&mut self, id: i32, high: bool) -> Result<i32> {
        Ok(self
            .def(id, if high { "high" } else { "low" })
            .map_or(0, |v| v.as_i64().unwrap() as i32))
    }
}

impl p::Host for World {
    type Ground = Ground;

    fn ground_info(&mut self, ground: &Ground) -> Result<GroundInfo> {
        Ok(ground.info)
    }
    fn node_location(&mut self, node: &Scenery) -> Result<Option<[i32; 3]>> {
        Ok(Some(node.at))
    }
    fn is_ahab_beer(&mut self, ground: &Ground) -> bool {
        ground.ahab
    }
    fn spell_book(&mut self) -> Result<i32> {
        self.emit(json!(["spellBook"]));
        Ok(self
            .state
            .get("book")
            .and_then(|b| b.as_i64())
            .map_or(192, |b| b as i32))
    }
    fn face_temporary(&mut self, _: Option<&Self::Node>, target: i32, ticks: i32) -> Result<()> {
        self.emit(json!(["faceTemporary", target, ticks]));
        Ok(())
    }
    fn level_assist(&mut self, skill: i32, discard: bool) -> Result<i32> {
        self.emit(json!(["levelAssist", skill, discard]));
        Ok(self.state["levels"]
            .get(skill.to_string())
            .map_or(1, |v| v.as_i64().unwrap() as i32))
    }
    fn autocast(&mut self) -> Result<Option<i32>> {
        self.emit(json!(["autocast"]));
        Ok(self
            .state
            .get("autocast")
            .and_then(|v| v.as_i64())
            .map(|v| v as i32))
    }
    fn random(&mut self, max: i32) -> Result<i32> {
        self.emit(json!(["random", max]));
        let draws = self.state.get_mut("draws").unwrap().as_array_mut().unwrap();
        Ok(draws.remove(0).as_i64().unwrap() as i32)
    }
    fn graphics(&mut self, g: Option<m::Graphics>) -> Result<()> {
        self.emit(json!([
            "graphics",
            g.map(|g| json!([g.id, g.height, g.delay]))
        ]));
        Ok(())
    }
    fn animate(&mut self, a: Option<m::Animation>) -> Result<()> {
        self.emit(json!(["animate", a.map(|a| json!([a.id, a.priority]))]));
        Ok(())
    }
    fn add_experience_mod(&mut self, skill: i32, amount: f64, player_mod: bool) -> Result<()> {
        self.emit(json!(["xpMod", skill, bits(amount), player_mod]));
        Ok(())
    }
    fn inventory_add_charged(&mut self, id: i32, amount: i32, charge: i32) -> Result<bool> {
        self.emit(json!(["add", id, amount, charge]));
        Ok(self.put(id, amount))
    }
    fn replace_slot(&mut self, slot: i32, id: i32, amount: i32) -> Result<Option<ItemNode>> {
        self.emit(json!(["replaceSlot", slot, id, amount, "INVENTORY"]));
        let old = self.inv()[slot as usize].clone();
        self.inv()[slot as usize] = json!([id, amount]);
        Ok(old.as_array().map(|s| ItemNode {
            id: s[0].as_i64().unwrap() as i32,
            amount: s[1].as_i64().unwrap() as i32,
            slot,
        }))
    }
    fn monitor(&mut self, kind: &str, message: &str) -> Result<()> {
        self.emit(json!(["monitor", kind, message]));
        Ok(())
    }
    fn shape_for(&mut self, item: i32) -> Result<Option<p::Shape>> {
        self.emit(json!(["shapeFor", item]));
        Ok(match self.state.get("shape").and_then(|v| v.as_str()) {
            None => None,
            Some("BONUS") => Some(p::Shape::Bonus),
            Some(_) => Some(p::Shape::Shape),
        })
    }
    fn mta_points(&mut self, index: i32, points: i32) -> Result<()> {
        self.emit(json!(["mtaPoints", index, points]));
        Ok(())
    }
    fn open_interface(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["openInterface", id]));
        Ok(())
    }
    fn close_interface(&mut self) -> Result<bool> {
        self.emit(json!(["closeInterface"]));
        Ok(true)
    }
    fn item_zoom(
        &mut self,
        item: i32,
        amount: i32,
        zoom: i32,
        iface: i32,
        child: i32,
    ) -> Result<()> {
        self.emit(json!(["itemZoom", item, amount, zoom, iface, child]));
        Ok(())
    }
    fn contains_item(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.emit(json!(["containsItem", id, amount]));
        Ok(self.amount_of(id) >= amount)
    }
    fn run_pulse(&mut self, pulse: p::Pulse<Ground>) -> Result<()> {
        self.emit(json!(["run", pulse.describe()]));
        self.pulse = Some(pulse);
        Ok(())
    }
    fn submit_pulse(&mut self, pulse: p::Pulse<Ground>) -> Result<()> {
        self.emit(json!(["submit", pulse.describe()]));
        self.pulse = Some(pulse);
        Ok(())
    }
    fn is_locked(&mut self, key: &str) -> Result<bool> {
        self.emit(json!(["isLocked", key]));
        Ok(self.listed("locks", key))
    }
    fn lock_named(&mut self, key: &str, ticks: i32) -> Result<()> {
        self.emit(json!(["lockNamed", key, ticks]));
        Ok(())
    }
    fn remove_timer(&mut self, identifier: &str) -> Result<()> {
        self.emit(json!(["removeTimer", identifier]));
        Ok(())
    }
    fn spawn_timer(&mut self, identifier: &str) -> Result<bool> {
        self.emit(json!(["spawnTimer", identifier]));
        Ok(identifier == p::SPELL_CHARGE && !self.flag("noSpellCharge"))
    }
    fn register_timer(&mut self, identifier: &str, interval: i32) -> Result<()> {
        self.emit(json!(["registerTimer", identifier, interval]));
        self.timer = true;
        Ok(())
    }
    fn interaction_locked(&mut self) -> Result<bool> {
        self.emit(json!(["interactionLocked"]));
        Ok(self.flag("interactionLocked"))
    }
    fn component_locked(&mut self) -> Result<bool> {
        self.emit(json!(["componentLocked"]));
        Ok(self.flag("componentLocked"))
    }
    fn projectile_clipped(&mut self, ground: &Ground, check_close: bool) -> Result<bool> {
        self.emit(json!(["projectileClipped", ground.info.id, check_close]));
        Ok(self
            .state
            .get("clipped")
            .is_none_or(|v| v == &Value::Bool(true)))
    }
    fn can_take(&mut self, ground: &Ground, kind: i32) -> Result<bool> {
        self.emit(json!(["canTake", ground.info.id, kind]));
        Ok(self
            .state
            .get("canTake")
            .is_none_or(|v| v == &Value::Bool(true)))
    }
    fn spell_blocked(&mut self, spell_id: i32, ground: &Ground) -> Result<bool> {
        self.emit(json!(["spellBlocked", spell_id, ground.info.id]));
        Ok(self.flag("blocked"))
    }
    fn interpreter_dialogue(&mut self, text: &str) -> Result<()> {
        self.emit(json!(["interpreterDialogue", text]));
        Ok(())
    }
    fn open_dialogue(&mut self, id: i32) -> Result<()> {
        self.emit(json!(["openDialogue", id]));
        Ok(())
    }
    fn send_projectile(
        &mut self,
        start: [i32; 3],
        end: [i32; 3],
        id: i32,
        start_height: i32,
        end_height: i32,
        start_delay: i32,
        speed: i32,
        angle: i32,
        distance: i32,
    ) -> Result<()> {
        self.emit(json!([
            "projectile",
            start,
            end,
            id,
            start_height,
            end_height,
            start_delay,
            speed,
            angle,
            distance
        ]));
        Ok(())
    }
    fn ground_item(&mut self, id: i32, at: [i32; 3]) -> Result<Option<Ground>> {
        self.emit(json!(["groundItem", id, at]));
        Ok(match self.state.get("groundNow") {
            None | Some(Value::Null) => None,
            Some(Value::String(s)) if s == "ahab" => Some(Ground {
                info: GroundInfo {
                    id: 1917,
                    amount: 1,
                    charge: 1000,
                    at: [3049, 3257, 0],
                },
                ahab: true,
            }),
            Some(v) => Some(ground_of(v)),
        })
    }
    fn ground_active(&mut self, _: &Ground) -> Result<bool> {
        self.emit(json!(["groundActive"]));
        Ok(self.flag("groundActive"))
    }
    fn destroy_ground(&mut self, ground: &Ground) -> Result<()> {
        self.emit(json!(["destroyGround", ground.info.id]));
        Ok(())
    }
    fn positioned_graphics(&mut self, g: m::Graphics, at: [i32; 3]) -> Result<()> {
        self.emit(json!(["positionedGraphics", g.id, g.height, g.delay, at]));
        Ok(())
    }
    fn move_statue(&mut self) -> Result<()> {
        self.emit(json!(["moveStatue"]));
        Ok(())
    }
    fn bounty(&mut self) -> Result<Option<p::Bounty>> {
        self.emit(json!(["extension", "BountyHunterActivity"]));
        let Some(spec) = self.state.get("bounty").and_then(|v| v.as_object()) else {
            return Ok(None);
        };
        if spec.get("entry") == Some(&Value::Bool(false)) {
            return Ok(Some(p::Bounty { target: None }));
        }
        Ok(Some(p::Bounty {
            target: Some(spec.get("target").and_then(loc)),
        }))
    }
    fn stunned(&mut self) -> Result<bool> {
        self.emit(json!(["stunned"]));
        Ok(self.flag("stunned"))
    }
    fn in_combat(&mut self) -> Result<bool> {
        self.emit(json!(["inCombat"]));
        Ok(self.flag("inCombat"))
    }
    fn bounty_chase(&mut self, to: p::Chase) -> Result<()> {
        let to = match to {
            p::Chase::Target => json!(7),
            p::Chase::Tile(at) => json!(at),
        };
        self.emit(json!(["movementTo", to]));
        self.emit(json!(["runTyped", "STANDARD"]));
        self.emit(json!(["movementPulse"]));
        Ok(())
    }
    fn teleport_location_near(&mut self, at: [i32; 3], radius: i32) -> Result<Option<[i32; 3]>> {
        self.emit(json!(["teleportLocationNear", at, radius]));
        Ok(self.state.get("teleportNear").and_then(loc))
    }
    fn teleport_with_audio(&mut self, at: Option<[i32; 3]>, audio: i32) -> Result<bool> {
        let at = at.ok_or(Error::Null)?;
        self.emit(json!(["teleportAudio", at, "NORMAL", audio]));
        Ok(self.flag("teleportSent"))
    }
    fn stop_teleport(&mut self) -> Result<()> {
        self.emit(json!(["stopTeleport"]));
        Ok(())
    }
}

fn cast_target(world: &World, spec: &Value) -> CastTarget<Scenery, Ground> {
    match spec["kind"].as_str().unwrap() {
        "self" => CastTarget::Caster,
        "ground" => CastTarget::Ground(ground_of(spec)),
        _ => match node(world, spec) {
            Target::Item(item) => CastTarget::Item(item),
            Target::Node(n, id) => CastTarget::Scenery(n, id),
            Target::None => panic!("cast without a node"),
        },
    }
}

fn node(world: &World, spec: &Value) -> Target<Scenery> {
    if spec.is_null() {
        return Target::None;
    }
    match spec["kind"].as_str().unwrap() {
        "item" => {
            let slot = spec["slot"].as_i64().unwrap() as i32;
            let s = world.state["inv"][slot as usize].as_array().unwrap();
            Target::Item(ItemNode {
                id: s[0].as_i64().unwrap() as i32,
                amount: s[1].as_i64().unwrap() as i32,
                slot,
            })
        }
        "scenery" => {
            let id = spec["id"].as_i64().unwrap() as i32;
            Target::Node(
                Scenery {
                    id,
                    at: loc(&spec["at"]).unwrap(),
                },
                id,
            )
        }
        other => panic!("node {other}"),
    }
}

fn step(world: &mut World, op: &Value) -> Result<Value> {
    let int = |k: &str| op[k].as_i64().unwrap() as i32;
    match op["op"].as_str().unwrap() {
        "listeners" => Ok(json!(m::registrations())),
        "set" => {
            for (k, v) in op["state"].as_object().unwrap() {
                world.state.insert(k.clone(), v.clone());
            }
            Ok(Value::Null)
        }
        "run" => {
            let (button, kind) = (int("button"), int("type"));
            let book = op["book"].as_str().unwrap();
            let target = node(world, &op["node"]);
            if let Some(found) = m::listener(book, button, kind, target.id()) {
                m::run(world, found, button, kind, book, target)?;
            }
            Ok(Value::Null)
        }
        "update" => {
            // The oracle calls update on a null pulse when none was run.
            let pulse = world.movement.clone().ok_or(Error::Null)?;
            Ok(json!(m::movement_update(world, &pulse)?))
        }
        "script" => {
            let mut script = world.script.clone().ok_or(Error::Null)?;
            let result = m::script(world, &mut script, int("stage"))?;
            world.script = Some(script);
            Ok(json!(result))
        }
        "maxAmount" => {
            let dialogue = world.orb.ok_or(Error::Null)?;
            Ok(json!(m::skill_max_amount(world, &dialogue)?))
        }
        "create" => {
            let dialogue = world.orb.ok_or(Error::Null)?;
            m::skill_create(world, &dialogue, int("amount"))?;
            Ok(Value::Null)
        }
        "spells" => Ok(Value::Array(
            p::registrations()
                .iter()
                .map(|s| {
                    json!([
                        s.book.name(),
                        s.spell_id,
                        s.class.name(),
                        s.spell_id,
                        s.level,
                        bits(s.experience),
                        p::delay(s),
                        s.runes
                            .map(|r| r.iter().map(|(i, a)| json!([i, a])).collect::<Vec<_>>())
                    ])
                })
                .collect(),
        )),
        "cast" => {
            let book =
                rs09_server::world::spells::SpellBook::from_name(op["book"].as_str().unwrap())
                    .unwrap();
            let target = cast_target(world, &op["node"]);
            Ok(json!(p::cast_spell(world, book, int("spell"), &target)?))
        }
        "pulse" => {
            let pulse = world.pulse.clone().ok_or(Error::Null)?;
            Ok(json!(p::pulse(world, &pulse)?))
        }
        "bolt" => Ok(json!(p::bolt_interface(world, int("button"))?)),
        "timer" => {
            if !world.timer {
                return Err(Error::Null);
            }
            Ok(json!(p::spell_charge_run(world)?))
        }
        other => panic!("op {other}"),
    }
}

pub fn replay(case: &Value) -> Value {
    let mut world = World {
        state: case["state"].as_object().unwrap().clone(),
        trace: Vec::new(),
        movement: None,
        script: None,
        orb: None,
        pulse: None,
        timer: false,
    };
    let mut results = Vec::new();
    for op in case["ops"].as_array().unwrap() {
        world.trace.clear();
        let mut result = Map::new();
        match step(&mut world, op) {
            Ok(value) => result.insert("result".into(), value),
            Err(Error::Binding(e)) => panic!("binding failure: {e}"),
            Err(e) => result.insert("throws".into(), json!(e.class())),
        };
        result.insert("trace".into(), Value::Array(world.trace.clone()));
        result.insert("inv".into(), world.state["inv"].clone());
        result.insert("attr".into(), world.state["attr"].clone());
        results.push(Value::Object(result));
    }
    Value::Array(results)
}
