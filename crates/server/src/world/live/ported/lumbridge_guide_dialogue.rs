//! The live world's answers to `world::content::lumbridge::lumbridge_guide_dialogue::Host`
//! (content/region/misthalin/lumbridge/dialogue/LumbridgeGuideDialogue.kt). An answer that needs a system without a port refuses
//! (and is listed in docs/live-world.md); none fabricates a success.
use super::super::host::Live;
use crate::world::{
    content::lumbridge::lumbridge_guide_dialogue,
    dialogue::{Error, Result},
};

impl lumbridge_guide_dialogue::Host for Live {
    fn player_is_staff(&mut self) -> Result<()> {
        Err(Error::Binding(
            "player.isStaff is not answered in the live world yet".into(),
        ))
    }
    fn player_ironman_manager_is_ironman(&mut self) -> Result<()> {
        Err(Error::Binding(
            "player.ironmanManager.isIronman is not answered in the live world yet".into(),
        ))
    }
    fn player_properties_current_combat_level(&mut self) -> Result<()> {
        Err(Error::Binding(
            "player.properties.currentCombatLevel is not answered in the live world yet".into(),
        ))
    }
    fn player_achievement_diary_manager_finish_task(&mut self) -> Result<()> {
        Err(Error::Binding("player.achievementDiaryManager.finishTask(player,DiaryType.LUMBRIDGE,0,17) is not answered in the live world yet".into()))
    }
    fn moderator_zone_teleport(&mut self) -> Result<()> {
        Err(Error::Binding(
            "ModeratorZone.teleport(player) is not answered in the live world yet".into(),
        ))
    }
    fn player_ironman_manager_mode(&mut self) -> Result<()> {
        Err(Error::Binding(
            "player.ironmanManager.mode is not answered in the live world yet".into(),
        ))
    }
    fn ironman_mode_hardcore(&mut self) -> Result<()> {
        Err(Error::Binding(
            "IronmanMode.HARDCORE is not answered in the live world yet".into(),
        ))
    }
    fn player_location(&mut self) -> Result<()> {
        Err(Error::Binding(
            "player.location is not answered in the live world yet".into(),
        ))
    }
    fn ironman_mode_none(&mut self) -> Result<()> {
        Err(Error::Binding(
            "IronmanMode.NONE is not answered in the live world yet".into(),
        ))
    }
    fn is_quest_complete(&mut self) -> Result<()> {
        Err(Error::Binding(
            "isQuestComplete(...) is not answered in the live world yet".into(),
        ))
    }
    fn send_graphics(&mut self) -> Result<()> {
        Err(Error::Binding(
            "sendGraphics(...) is not answered in the live world yet".into(),
        ))
    }
}
