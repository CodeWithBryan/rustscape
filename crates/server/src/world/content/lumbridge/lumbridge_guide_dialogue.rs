//! `LumbridgeGuideDialogue` (content/region/misthalin/lumbridge/dialogue/LumbridgeGuideDialogue.kt).
//! TODO: one sentence on what the content does.
//!
//! Checked against fixtures/lumbridge-guide-dialogue (oracle/lumbridge-guide-dialogue); docs/lumbridge-guide-dialogue.md has
//! the scope and the services. Every call outside the dialogue library is
//! a required [`Host`] or [`content::Services`] service with no default.
//!
//! Scaffold output: the bodies are stubs ("not ported yet") and the `Host`
//! list is a text heuristic (it misses calls through locals, `it`, extension
//! receivers and call results). The class enters the live world only
//! through `content::LIVE_DIALOGUES`, added by hand once it is ported.
#![allow(unused_imports)] // the scaffold imports what a port usually needs: trim it
use crate::world::{
    content,
    dialogue::{self as d, Arg, NodeHandle, Plugin, PluginBody, Result, Text},
    dialogue_dsl::{
        ChatAnim, Dialogue, api,
        labeller::{self, Conversation, DialogueOption, Dsl},
        texts,
    },
};

/// `NPCs.LUMBRIDGE_GUIDE_2244`.
pub const LUMBRIDGE_GUIDE: i32 = 2244;

/// The calls LumbridgeGuideDialogue.kt makes outside the dialogue library, as the
/// scaffold found them: give each its original signature, move one that other
/// content shares to [`content::Services`], delete what is not a service.
pub trait Host: content::Services {
    /// `player.isStaff`.
    fn player_is_staff(&mut self) -> Result<()>;
    /// `player.ironmanManager.isIronman`.
    fn player_ironman_manager_is_ironman(&mut self) -> Result<()>;
    /// `player.properties.currentCombatLevel`.
    fn player_properties_current_combat_level(&mut self) -> Result<()>;
    /// `player.achievementDiaryManager.finishTask(player,DiaryType.LUMBRIDGE,0,17)`.
    fn player_achievement_diary_manager_finish_task(&mut self) -> Result<()>;
    /// `ModeratorZone.teleport(player)`.
    fn moderator_zone_teleport(&mut self) -> Result<()>;
    /// `player.ironmanManager.mode`.
    fn player_ironman_manager_mode(&mut self) -> Result<()>;
    /// `IronmanMode.HARDCORE`.
    fn ironman_mode_hardcore(&mut self) -> Result<()>;
    /// `player.location`.
    fn player_location(&mut self) -> Result<()>;
    /// `IronmanMode.NONE`.
    fn ironman_mode_none(&mut self) -> Result<()>;
    /// `isQuestComplete(...)`.
    fn is_quest_complete(&mut self) -> Result<()>;
    /// `sendGraphics(...)`.
    fn send_graphics(&mut self) -> Result<()>;
}

/// `LumbridgeGuideDialogue`, the registered prototype (ClassScanner: `LumbridgeGuideDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(LumbridgeGuideDialogue)
}

/// `LumbridgeGuideDialogue`.
pub struct LumbridgeGuideDialogue;
impl<H: content::Host> PluginBody<H> for LumbridgeGuideDialogue {
    fn class_name(&self) -> &str {
        "LumbridgeGuideDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![LUMBRIDGE_GUIDE])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, LumbridgeGuideDialogue).map(Some)
    }
    fn handle(
        &self,
        _host: &mut H,
        _this: &Plugin<H>,
        _interface_id: i32,
        _button_id: i32,
    ) -> Result<bool> {
        // TODO: LumbridgeGuideDialogue.handle.
        Err(d::Error::Binding(
            "LumbridgeGuideDialogue.handle is not ported yet".into(),
        ))
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
