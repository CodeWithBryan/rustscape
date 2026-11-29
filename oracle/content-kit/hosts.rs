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
use rs09_server::world::{
    content,
    dialogue::{Result, Text},
};

impl content::Services for Model {
    fn settings_name(&mut self) -> Result<Option<Text>> {
        kit::settings_name(self)
    }
}

impl content::lumbridge::donie_dialogue::Host for Model {}

impl content::lumbridge::crafting_tutor_dialogue::Host for Model {
    /// `switch(...)`.
    fn switch(&mut self) -> Result<()> {
        self.emit("switch(...)", vec![])
    }
}

impl content::lumbridge::woodsman_tutor_dialogue::Host for Model {
    /// `player.getSkills().getLevel(Skills.WOODCUTTING)`.
    fn player_get_skills(&mut self) -> Result<()> {
        self.emit("player.getSkills().getLevel(Skills.WOODCUTTING)", vec![])
    }
    /// `player.getInventory().freeSlots()`.
    fn player_get_inventory(&mut self) -> Result<()> {
        self.emit("player.getInventory().freeSlots()", vec![])
    }
    /// `player.getInventory().contains(995,99000)`.
    fn player_get_inventory_(&mut self) -> Result<()> {
        self.emit("player.getInventory().contains(995,99000)", vec![])
    }
    /// `player.getInventory().remove`.
    fn player_get_inventory__(&mut self) -> Result<()> {
        self.emit("player.getInventory().remove", vec![])
    }
    /// `player.getInventory().add`.
    fn player_get_inventory___(&mut self) -> Result<()> {
        self.emit("player.getInventory().add", vec![])
    }
    /// `player.getSkills().getMasteredSkills()`.
    fn player_get_skills_(&mut self) -> Result<()> {
        self.emit("player.getSkills().getMasteredSkills()", vec![])
    }
    /// `interpreter.sendDoubleItemMessage(1511,1521,"")`.
    fn interpreter_send_double_item_message(&mut self) -> Result<()> {
        self.emit("interpreter.sendDoubleItemMessage(1511,1521,\"\")", vec![])
    }
    /// `interpreter.sendItemMessage(1517,"")`.
    fn interpreter_send_item_message(&mut self) -> Result<()> {
        self.emit("interpreter.sendItemMessage(1517,\"\")", vec![])
    }
    /// `interpreter.sendItemMessage(1513,"")`.
    fn interpreter_send_item_message_(&mut self) -> Result<()> {
        self.emit("interpreter.sendItemMessage(1513,\"\")", vec![])
    }
    /// `interpreter.sendItemMessage(1351,"")`.
    fn interpreter_send_item_message__(&mut self) -> Result<()> {
        self.emit("interpreter.sendItemMessage(1351,\"\")", vec![])
    }
    /// `interpreter.sendDoubleItemMessage(1349,1353,"")`.
    fn interpreter_send_double_item_message_(&mut self) -> Result<()> {
        self.emit("interpreter.sendDoubleItemMessage(1349,1353,\"\")", vec![])
    }
    /// `interpreter.sendItemMessage(1359,"")`.
    fn interpreter_send_item_message___(&mut self) -> Result<()> {
        self.emit("interpreter.sendItemMessage(1359,\"\")", vec![])
    }
    /// `interpreter.sendItemMessage(1515,"")`.
    fn interpreter_send_item_message____(&mut self) -> Result<()> {
        self.emit("interpreter.sendItemMessage(1515,\"\")", vec![])
    }
    /// `interpreter.sendItemMessage(1519,"")`.
    fn interpreter_send_item_message_____(&mut self) -> Result<()> {
        self.emit("interpreter.sendItemMessage(1519,\"\")", vec![])
    }
    /// `switch(...)`.
    fn switch(&mut self) -> Result<()> {
        self.emit("switch(...)", vec![])
    }
}

impl content::lumbridge::fishing_tutor_dialogue::Host for Model {
    /// `interpreter.sendItemMessage(303,"")`.
    fn interpreter_send_item_message(&mut self) -> Result<()> {
        self.emit("interpreter.sendItemMessage(303,\"\")", vec![])
    }
    /// `interpreter.sendItemMessage(305,"")`.
    fn interpreter_send_item_message_(&mut self) -> Result<()> {
        self.emit("interpreter.sendItemMessage(305,\"\")", vec![])
    }
    /// `interpreter.sendItemMessage(307,"")`.
    fn interpreter_send_item_message__(&mut self) -> Result<()> {
        self.emit("interpreter.sendItemMessage(307,\"\")", vec![])
    }
    /// `interpreter.sendItemMessage(315,"")`.
    fn interpreter_send_item_message___(&mut self) -> Result<()> {
        self.emit("interpreter.sendItemMessage(315,\"\")", vec![])
    }
    /// `interpreter.sendItemMessage(355,"")`.
    fn interpreter_send_item_message____(&mut self) -> Result<()> {
        self.emit("interpreter.sendItemMessage(355,\"\")", vec![])
    }
    /// `interpreter.sendItemMessage(351,"")`.
    fn interpreter_send_item_message_____(&mut self) -> Result<()> {
        self.emit("interpreter.sendItemMessage(351,\"\")", vec![])
    }
    /// `interpreter.sendItemMessage(309,"")`.
    fn interpreter_send_item_message______(&mut self) -> Result<()> {
        self.emit("interpreter.sendItemMessage(309,\"\")", vec![])
    }
    /// `interpreter.sendItemMessage(329,"")`.
    fn interpreter_send_item_message_______(&mut self) -> Result<()> {
        self.emit("interpreter.sendItemMessage(329,\"\")", vec![])
    }
    /// `switch(...)`.
    fn switch(&mut self) -> Result<()> {
        self.emit("switch(...)", vec![])
    }
}

impl content::lumbridge::miningtutor_dialogue::Host for Model {
    /// `switch(...)`.
    fn switch(&mut self) -> Result<()> {
        self.emit("switch(...)", vec![])
    }
}

impl content::lumbridge::cooking_tutor_dialogue::Host for Model {
    /// `interpreter.sendDoubleItemMessage(2132,2142,"")`.
    fn interpreter_send_double_item_message(&mut self) -> Result<()> {
        self.emit("interpreter.sendDoubleItemMessage(2132,2142,\"\")", vec![])
    }
    /// `interpreter.sendDoubleItemMessage(1911,1905,"")`.
    fn interpreter_send_double_item_message_(&mut self) -> Result<()> {
        self.emit("interpreter.sendDoubleItemMessage(1911,1905,\"\")", vec![])
    }
    /// `interpreter.sendDoubleItemMessage(1942,7058,"")`.
    fn interpreter_send_double_item_message__(&mut self) -> Result<()> {
        self.emit("interpreter.sendDoubleItemMessage(1942,7058,\"\")", vec![])
    }
    /// `interpreter.sendDoubleItemMessage(1929,1933,"")`.
    fn interpreter_send_double_item_message___(&mut self) -> Result<()> {
        self.emit("interpreter.sendDoubleItemMessage(1929,1933,\"\")", vec![])
    }
    /// `interpreter.sendDoubleItemMessage(6697,1985,"")`.
    fn interpreter_send_double_item_message____(&mut self) -> Result<()> {
        self.emit("interpreter.sendDoubleItemMessage(6697,1985,\"\")", vec![])
    }
    /// `interpreter.sendDoubleItemMessage(2313,1953,"")`.
    fn interpreter_send_double_item_message_____(&mut self) -> Result<()> {
        self.emit("interpreter.sendDoubleItemMessage(2313,1953,\"\")", vec![])
    }
    /// `switch(...)`.
    fn switch(&mut self) -> Result<()> {
        self.emit("switch(...)", vec![])
    }
}

impl content::lumbridge::prayer_tutor_dialogue::Host for Model {
    /// `interpreter.sendItemMessage(526,"")`.
    fn interpreter_send_item_message(&mut self) -> Result<()> {
        self.emit("interpreter.sendItemMessage(526,\"\")", vec![])
    }
    /// `interpreter.sendItemMessage(532,"")`.
    fn interpreter_send_item_message_(&mut self) -> Result<()> {
        self.emit("interpreter.sendItemMessage(532,\"\")", vec![])
    }
    /// `interpreter.sendItemMessage(536,"")`.
    fn interpreter_send_item_message__(&mut self) -> Result<()> {
        self.emit("interpreter.sendItemMessage(536,\"\")", vec![])
    }
    /// `switch(...)`.
    fn switch(&mut self) -> Result<()> {
        self.emit("switch(...)", vec![])
    }
}

impl content::lumbridge::lumbridge_guide_dialogue::Host for Model {
    /// `player.isStaff`.
    fn player_is_staff(&mut self) -> Result<()> {
        self.emit("player.isStaff", vec![])
    }
    /// `player.ironmanManager.isIronman`.
    fn player_ironman_manager_is_ironman(&mut self) -> Result<()> {
        self.emit("player.ironmanManager.isIronman", vec![])
    }
    /// `player.properties.currentCombatLevel`.
    fn player_properties_current_combat_level(&mut self) -> Result<()> {
        self.emit("player.properties.currentCombatLevel", vec![])
    }
    /// `player.achievementDiaryManager.finishTask(player,DiaryType.LUMBRIDGE,0,17)`.
    fn player_achievement_diary_manager_finish_task(&mut self) -> Result<()> {
        self.emit(
            "player.achievementDiaryManager.finishTask(player,DiaryType.LUMBRIDGE,0,17)",
            vec![],
        )
    }
    /// `ModeratorZone.teleport(player)`.
    fn moderator_zone_teleport(&mut self) -> Result<()> {
        self.emit("ModeratorZone.teleport(player)", vec![])
    }
    /// `player.ironmanManager.mode`.
    fn player_ironman_manager_mode(&mut self) -> Result<()> {
        self.emit("player.ironmanManager.mode", vec![])
    }
    /// `IronmanMode.HARDCORE`.
    fn ironman_mode_hardcore(&mut self) -> Result<()> {
        self.emit("IronmanMode.HARDCORE", vec![])
    }
    /// `player.location`.
    fn player_location(&mut self) -> Result<()> {
        self.emit("player.location", vec![])
    }
    /// `IronmanMode.NONE`.
    fn ironman_mode_none(&mut self) -> Result<()> {
        self.emit("IronmanMode.NONE", vec![])
    }
    /// `isQuestComplete(...)`.
    fn is_quest_complete(&mut self) -> Result<()> {
        self.emit("isQuestComplete(...)", vec![])
    }
    /// `sendGraphics(...)`.
    fn send_graphics(&mut self) -> Result<()> {
        self.emit("sendGraphics(...)", vec![])
    }
}

// content-scaffold: recording hosts
