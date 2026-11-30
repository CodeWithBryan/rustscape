//! The recording host's answers to every ported content service: the shared
//! [`content::Services`] and each port's own `Host` trait. One file for all
//! ports because `content::Host` (what `content::dialogue_plugin` needs) is
//! the union of them; every content test includes it beside the kit:
//!
//! ```ignore
//! #[path = "../../../oracle/content-kit/hosts.rs"]
//! mod hosts;
//! ```
//!
//! Each answer records its call as the oracle's stand-in does (same name,
//! same value from the case). tools/content_scaffold.py appends a block per
//! port at the marker.
#![allow(unused_imports)]
use super::{kit, native::Model};
use rs09_server::{
    player::ironman::Mode,
    world::{
        content::{self, lumbridge::tutors::Container},
        dialogue::{self as d, NodeHandle, Result, Text},
        dialogue_dsl::Host as _,
        player_managers::diary_data::TYPES,
    },
};
use serde_json::{Value as J, json};

/// The kit's stand-ins for the shared content services: ServerConstants
/// (SERVER_NAME, an unrecorded field from the case's "serverName"),
/// RandomFunction (RANDOM.nextInt from the case's "draws" in order), NPC
/// (openShop from the case's "shop") and AchievementDiary (isComplete from
/// the case's "diaryComplete").
impl content::Services for Model {
    fn settings_name(&mut self) -> Result<Option<Text>> {
        kit::settings_name(self)
    }
    fn server_name(&mut self) -> Result<Text> {
        let name = self.source["serverName"].as_str().unwrap_or("2009scape");
        Ok(name.encode_utf16().collect())
    }
    fn random_next_int(&mut self, bound: i32) -> Result<i32> {
        self.emit("RANDOM.nextInt", vec![json!(bound)])?;
        let next = self
            .source
            .get_mut("draws")
            .and_then(J::as_array_mut)
            .filter(|draws| !draws.is_empty())
            .map(|draws| draws.remove(0));
        Ok(next.and_then(|v| v.as_i64()).map_or(0, |v| v as i32))
    }
    fn open_shop(&mut self, npc: &usize, _: &NodeHandle) -> Result<bool> {
        self.emit("openShop", vec![json!(npc), json!(0)])?;
        Ok(self.source.get("shop") != Some(&J::Bool(false)))
    }
    fn diary_is_complete(
        &mut self,
        _: &NodeHandle,
        diary: &str,
        level: i32,
        index: i32,
    ) -> Result<bool> {
        self.emit(
            "diaryComplete",
            vec![json!(diary), json!(level), json!(index)],
        )?;
        Ok(self.source["diaryComplete"] == J::Bool(true))
    }
    fn diary_update_task(
        &mut self,
        _: &NodeHandle,
        diary: &str,
        level: i32,
        index: i32,
        complete: bool,
    ) -> Result<()> {
        self.emit(
            "diaryUpdateTask",
            vec![
                json!(diary),
                json!(0),
                json!(level),
                json!(index),
                json!(complete),
            ],
        )
    }
}

/// An item's recorded ref: the kit's Item stand-in records a content
/// constant (`constant_item`, which the dialogue-dsl Model numbers from 1 << 32)
/// as -1.
fn item_ref(item: usize) -> J {
    if item >= 1 << 32 {
        json!(-1)
    } else {
        json!(item)
    }
}

/// The ironman mode as the kit's IronmanManager stand-in holds it: the
/// case's `ironman` (absent: NONE, null: a null mode), rewritten by
/// setIronmanMode for the rest of the case.
fn ironman(model: &Model) -> Option<&str> {
    match model.source.get("ironman") {
        None => Some("NONE"),
        Some(mode) => mode.as_str(),
    }
}

fn ironman_name(mode: Mode) -> &'static str {
    match mode {
        Mode::None => "NONE",
        Mode::Standard => "STANDARD",
        Mode::Hardcore => "HARDCORE",
        Mode::Ultimate => "ULTIMATE",
    }
}

/// The kit's Player, IronmanManager, Properties, AchievementDiaryManager,
/// ModeratorZone and Graphics stand-ins.
impl content::lumbridge::lumbridge_guide_dialogue::Host for Model {
    fn guide_quest_stage(&mut self, player: &NodeHandle, quest: &str) -> Result<i32> {
        // The dialogue-dsl QuestRepository stand-in's record and answer.
        rs09_server::world::dialogue_dsl::Host::quest_stage(self, player, quest)
    }
    fn is_staff(&mut self, _: &NodeHandle) -> Result<bool> {
        self.emit("isStaff", vec![json!(0)])?;
        Ok(self.source["staff"] == json!(true))
    }
    fn is_ironman(&mut self, _: &NodeHandle) -> Result<bool> {
        self.emit("isIronman", vec![json!(0)])?;
        Ok(ironman(self) != Some("NONE"))
    }
    fn ironman_mode(&mut self, _: &NodeHandle) -> Result<Option<Mode>> {
        self.emit("ironmanMode", vec![json!(0)])?;
        Ok(ironman(self).map(|name| match name {
            "NONE" => Mode::None,
            "STANDARD" => Mode::Standard,
            "HARDCORE" => Mode::Hardcore,
            "ULTIMATE" => Mode::Ultimate,
            other => panic!("unknown ironman mode {other}"),
        }))
    }
    fn set_ironman_mode(&mut self, _: &NodeHandle, mode: Option<Mode>) -> Result<()> {
        let name = mode.map(ironman_name);
        self.emit("setIronmanMode", vec![json!(0), json!(name)])?;
        self.source["ironman"] = json!(name);
        Ok(())
    }
    fn current_combat_level(&mut self, _: &NodeHandle) -> Result<i32> {
        self.emit("combatLevel", vec![json!(0)])?;
        Ok(self.source["combatLevel"].as_i64().map_or(3, |v| v as i32))
    }
    fn finish_diary_task(
        &mut self,
        _: &NodeHandle,
        diary: usize,
        level: i32,
        index: i32,
    ) -> Result<()> {
        let kind = TYPES[diary].constant;
        let args = vec![json!(0), json!(0), json!(kind), json!(level), json!(index)];
        self.emit("finishTask", args)
    }
    fn moderator_teleport(&mut self, _: &NodeHandle) -> Result<()> {
        self.emit("moderatorTeleport", vec![json!(0)])
    }
    fn send_graphics(&mut self, id: i32, l: &(i32, i32, i32)) -> Result<()> {
        self.emit("graphicsSend", vec![json!(id), json!([l.0, l.1, l.2])])
    }
}

/// The kit's per-case state: a container's items, from the case's
/// "inventory", "bankItems" or "equipment" (id -> amount), changed by adds.
fn container(model: &mut Model, kind: &str) -> serde_json::Map<String, J> {
    let key = format!("container:{kind}");
    if !model.kit.contains_key(&key) {
        let source = if kind == "bank" { "bankItems" } else { kind };
        let items = model.source[source]
            .as_object()
            .cloned()
            .unwrap_or_default();
        model.kit.insert(key.clone(), J::Object(items));
    }
    model.kit[&key].as_object().unwrap().clone()
}
/// The case's ground items ([id, x, y, z, uidMatches, dropper]), whose
/// dropper droppedBy changes.
fn ground(model: &mut Model) -> &mut Vec<J> {
    if !model.kit.contains_key("ground") {
        let ground = model.source["ground"].clone();
        model.kit.insert(
            "ground".into(),
            if ground.is_null() { json!([]) } else { ground },
        );
    }
    model.kit.get_mut("ground").unwrap().as_array_mut().unwrap()
}

impl content::lumbridge::tutors::Host for Model {
    fn constant_item(&mut self, id: i32, amount: i32) -> Result<usize> {
        Ok(Model::constant_item(self, id, amount))
    }
    fn contains_item(&mut self, _: &NodeHandle, c: Container, item: &usize) -> Result<bool> {
        let (id, amount) = (
            d::Host::item_id(self, item)?,
            d::Host::item_amount(self, item)?,
        );
        self.emit(
            "containsItem",
            vec![json!(c.name()), json!(id), json!(amount)],
        )?;
        let held = container(self, c.name())
            .get(&id.to_string())
            .and_then(J::as_i64)
            .unwrap_or(0);
        Ok(held >= i64::from(amount))
    }
    fn add_item(&mut self, _: &NodeHandle, c: Container, item: &usize) -> Result<bool> {
        let (id, amount) = (
            d::Host::item_id(self, item)?,
            d::Host::item_amount(self, item)?,
        );
        self.emit("add", vec![json!(c.name()), json!(id), json!(amount)])?;
        let room = match self.kit.get("room") {
            Some(room) => room.as_i64().unwrap(),
            None => self.source["room"].as_i64().unwrap_or(i64::MAX),
        };
        if room <= 0 {
            return Ok(false);
        }
        self.kit.insert("room".into(), json!(room - 1));
        let mut items = container(self, c.name());
        let held = items.get(&id.to_string()).and_then(J::as_i64).unwrap_or(0);
        items.insert(id.to_string(), json!(held + i64::from(amount)));
        self.kit
            .insert(format!("container:{}", c.name()), J::Object(items));
        Ok(true)
    }
    fn free_slots(&mut self, _: &NodeHandle, c: Container) -> Result<i32> {
        self.emit("freeSlots", vec![json!(c.name())])?;
        Ok(self.source["freeSlots"].as_i64().unwrap_or(28) as i32)
    }
    // The Woodsman tutor's, from the kit's Skills and Container stand-ins
    // (the player's oid is 0, and so is its inventory's).
    fn skill_level(&mut self, _: &NodeHandle, skill: i32) -> Result<i32> {
        self.emit("skillLevel", vec![json!(0), json!(skill)])?;
        let level = &self.source["skills"][skill.to_string()];
        Ok(level.as_i64().map_or(1, |v| v as i32))
    }
    fn mastered_skills(&mut self, _: &NodeHandle) -> Result<i32> {
        self.emit("masteredSkills", vec![json!(0)])?;
        Ok(self.source["mastered"].as_i64().map_or(0, |v| v as i32))
    }
    fn inventory_contains(&mut self, _: &NodeHandle, id: i32, amount: i32) -> Result<bool> {
        self.emit("invContains", vec![json!(0), json!(id), json!(amount)])?;
        let held = self.source["inventory"][id.to_string()]
            .as_i64()
            .unwrap_or(0);
        Ok(held >= i64::from(amount))
    }
    fn inventory_remove(&mut self, _: &NodeHandle, item: &usize) -> Result<bool> {
        self.emit("invRemove", vec![json!(0), item_ref(*item)])?;
        Ok(true)
    }
    fn static_level(&mut self, _: &NodeHandle, skill: i32) -> Result<i32> {
        self.emit("staticLevel", vec![json!(skill)])?;
        Ok(self.source["levels"][skill.to_string()]
            .as_i64()
            .unwrap_or(1) as i32)
    }
    fn skillcape_purchase(&mut self, _: &NodeHandle, skill: i32) -> Result<bool> {
        self.emit("skillcapePurchase", vec![json!(0), json!(skill)])?;
        Ok(self.source["bank"]["skillcape"] == json!(true))
    }
    fn tutor_claim(&mut self, _: &NodeHandle) -> Result<i64> {
        self.emit("tutorClaim", vec![json!(0)])?;
        Ok(match self.kit.get("tutorClaim") {
            Some(v) => v.as_i64().unwrap(),
            None => self.source["tutorClaim"].as_i64().unwrap_or(0),
        })
    }
    fn set_tutor_claim(&mut self, _: &NodeHandle, value: i64) -> Result<()> {
        self.emit("setTutorClaim", vec![json!(0), json!(value)])?;
        self.kit.insert("tutorClaim".into(), json!(value));
        Ok(())
    }
    fn current_time_millis(&mut self) -> Result<i64> {
        self.emit("now", vec![])?;
        Ok(self.source["now"].as_i64().unwrap_or(1_700_000_000_000))
    }
    fn transform(&mut self, l: &(i32, i32, i32), dx: i32, dy: i32, dz: i32) -> (i32, i32, i32) {
        (l.0 + dx, l.1 + dy, l.2 + dz)
    }
    type GroundItem = usize;
    fn ground_item(
        &mut self,
        id: i32,
        l: &(i32, i32, i32),
        player: Option<&NodeHandle>,
    ) -> Result<Option<usize>> {
        let who = player.map_or(J::Null, |_| json!(0));
        self.emit(
            "groundItem",
            vec![json!(id), json!(l.0), json!(l.1), json!(l.2), who],
        )?;
        let at = |g: &J| [0, 1, 2, 3].map(|i| g[i].as_i64().unwrap() as i32) == [id, l.0, l.1, l.2];
        Ok(ground(self).iter().position(at))
    }
    fn dropped_by(&mut self, item: &usize, _: &NodeHandle) -> Result<bool> {
        self.emit("droppedBy", vec![json!(item), json!(0)])?;
        let g = &mut ground(self)[*item];
        if g[4] == json!(true) {
            g[5] = json!("self");
            return Ok(true);
        }
        Ok(false)
    }
    fn put_npc_option_handler(&mut self, npc: i32, key: &str, class: &'static str) -> Result<()> {
        // Describe.value(handler): the class's simple name.
        let simple = class.rsplit('.').next().unwrap_or(class);
        self.emit("npcDef", vec![json!(npc)])?;
        self.emit("npcHandlerPut", vec![json!(npc), json!(key), json!(simple)])?;
        self.kit
            .insert(format!("npcHandler:{npc}:{key}"), json!(class));
        Ok(())
    }
    fn dropper_is(&mut self, item: &usize, _: &NodeHandle) -> Result<Option<bool>> {
        self.emit("dropper", vec![json!(item)])?;
        Ok(ground(self)[*item][5].as_str().map(|who| who == "self"))
    }
}

impl content::lumbridge::harlan_dialogue::Host for Model {}

impl content::lumbridge::ranged_tutor_dialogue::Host for Model {}

impl content::lumbridge::magic_tutor_dialogue::Host for Model {}

// content-scaffold: recording hosts
