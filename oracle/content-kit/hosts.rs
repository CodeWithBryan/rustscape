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
        content,
        dialogue::{NodeHandle, Result, Text},
        player_managers::diary_data::TYPES,
    },
};
use serde_json::json;

impl content::Services for Model {
    fn settings_name(&mut self) -> Result<Option<Text>> {
        kit::settings_name(self)
    }
}

impl content::lumbridge::donie_dialogue::Host for Model {}

impl content::lumbridge::crafting_tutor_dialogue::Host for Model {}

/// The kit's Skills and Container stand-ins (oracle/content-kit/stand-ins):
/// the player's oid is 0, and so is its inventory's.
impl content::lumbridge::woodsman_tutor_dialogue::Host for Model {
    fn skill_level(&mut self, _: &NodeHandle, skill: i32) -> Result<i32> {
        self.emit("skillLevel", vec![json!(0), json!(skill)])?;
        let level = &self.source["skills"][skill.to_string()];
        Ok(level.as_i64().map_or(1, |v| v as i32))
    }
    fn mastered_skills(&mut self, _: &NodeHandle) -> Result<i32> {
        self.emit("masteredSkills", vec![json!(0)])?;
        Ok(self.source["mastered"].as_i64().map_or(0, |v| v as i32))
    }
    fn free_slots(&mut self, _: &NodeHandle) -> Result<i32> {
        self.emit("invFreeSlots", vec![json!(0)])?;
        Ok(self.source["freeSlots"].as_i64().map_or(28, |v| v as i32))
    }
    fn inventory_contains(&mut self, _: &NodeHandle, id: i32, amount: i32) -> Result<bool> {
        self.emit("invContains", vec![json!(0), json!(id), json!(amount)])?;
        let held = self.source["inventory"][id.to_string()]
            .as_i64()
            .unwrap_or(0);
        Ok(held >= i64::from(amount))
    }
    fn inventory_remove(&mut self, _: &NodeHandle, item: &usize) -> Result<bool> {
        self.emit("invRemove", vec![json!(0), json!(item)])?;
        Ok(true)
    }
    fn inventory_add(&mut self, _: &NodeHandle, item: &usize) -> Result<bool> {
        self.emit("invAdd", vec![json!(0), json!(item)])?;
        Ok(true)
    }
}

impl content::lumbridge::fishing_tutor_dialogue::Host for Model {}

impl content::lumbridge::miningtutor_dialogue::Host for Model {}

impl content::lumbridge::cooking_tutor_dialogue::Host for Model {}

impl content::lumbridge::prayer_tutor_dialogue::Host for Model {}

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

// content-scaffold: recording hosts
