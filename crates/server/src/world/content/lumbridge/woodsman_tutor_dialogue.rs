//! `WoodsmanTutorDialogue` (content/region/misthalin/lumbridge/dialogue/WoodsmanTutorDialogue.java).
//! TODO: one sentence on what the content does.
//!
//! Checked against fixtures/woodsman-tutor-dialogue (oracle/woodsman-tutor-dialogue); docs/woodsman-tutor-dialogue.md has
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

/// An NPC id of getIds.
pub const NPC_4906: i32 = 4906;

/// The calls WoodsmanTutorDialogue.java makes outside the dialogue library, as the
/// scaffold found them: give each its original signature, move one that other
/// content shares to [`content::Services`], delete what is not a service.
pub trait Host: content::Services {
    /// `player.getSkills().getLevel(Skills.WOODCUTTING)`.
    fn player_get_skills(&mut self) -> Result<()>;
    /// `player.getInventory().freeSlots()`.
    fn player_get_inventory(&mut self) -> Result<()>;
    /// `player.getInventory().contains(995,99000)`.
    fn player_get_inventory_(&mut self) -> Result<()>;
    /// `player.getInventory().remove`.
    fn player_get_inventory__(&mut self) -> Result<()>;
    /// `player.getInventory().add`.
    fn player_get_inventory___(&mut self) -> Result<()>;
    /// `player.getSkills().getMasteredSkills()`.
    fn player_get_skills_(&mut self) -> Result<()>;
    /// `interpreter.sendDoubleItemMessage(1511,1521,"")`.
    fn interpreter_send_double_item_message(&mut self) -> Result<()>;
    /// `interpreter.sendItemMessage(1517,"")`.
    fn interpreter_send_item_message(&mut self) -> Result<()>;
    /// `interpreter.sendItemMessage(1513,"")`.
    fn interpreter_send_item_message_(&mut self) -> Result<()>;
    /// `interpreter.sendItemMessage(1351,"")`.
    fn interpreter_send_item_message__(&mut self) -> Result<()>;
    /// `interpreter.sendDoubleItemMessage(1349,1353,"")`.
    fn interpreter_send_double_item_message_(&mut self) -> Result<()>;
    /// `interpreter.sendItemMessage(1359,"")`.
    fn interpreter_send_item_message___(&mut self) -> Result<()>;
    /// `interpreter.sendItemMessage(1515,"")`.
    fn interpreter_send_item_message____(&mut self) -> Result<()>;
    /// `interpreter.sendItemMessage(1519,"")`.
    fn interpreter_send_item_message_____(&mut self) -> Result<()>;
    /// `switch(...)`.
    fn switch(&mut self) -> Result<()>;
}

/// `WoodsmanTutorDialogue`, the registered prototype (ClassScanner: `WoodsmanTutorDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(WoodsmanTutorDialogue)
}

/// `WoodsmanTutorDialogue`.
pub struct WoodsmanTutorDialogue;
impl<H: content::Host> PluginBody<H> for WoodsmanTutorDialogue {
    fn class_name(&self) -> &str {
        "WoodsmanTutorDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![NPC_4906])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, WoodsmanTutorDialogue).map(Some)
    }
    fn handle(
        &self,
        _host: &mut H,
        _this: &Plugin<H>,
        _interface_id: i32,
        _button_id: i32,
    ) -> Result<bool> {
        // TODO: WoodsmanTutorDialogue.handle.
        Err(d::Error::Binding(
            "WoodsmanTutorDialogue.handle is not ported yet".into(),
        ))
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
