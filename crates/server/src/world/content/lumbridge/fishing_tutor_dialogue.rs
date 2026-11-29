//! `FishingTutorDialogue` (content/region/misthalin/lumbridge/dialogue/FishingTutorDialogue.java).
//! TODO: one sentence on what the content does.
//!
//! Checked against fixtures/fishing-tutor-dialogue (oracle/fishing-tutor-dialogue); docs/fishing-tutor-dialogue.md has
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
pub const NPC_4901: i32 = 4901;

/// The calls FishingTutorDialogue.java makes outside the dialogue library, as the
/// scaffold found them: give each its original signature, move one that other
/// content shares to [`content::Services`], delete what is not a service.
pub trait Host: content::Services {
    /// `interpreter.sendItemMessage(303,"")`.
    fn interpreter_send_item_message(&mut self) -> Result<()>;
    /// `interpreter.sendItemMessage(305,"")`.
    fn interpreter_send_item_message_(&mut self) -> Result<()>;
    /// `interpreter.sendItemMessage(307,"")`.
    fn interpreter_send_item_message__(&mut self) -> Result<()>;
    /// `interpreter.sendItemMessage(315,"")`.
    fn interpreter_send_item_message___(&mut self) -> Result<()>;
    /// `interpreter.sendItemMessage(355,"")`.
    fn interpreter_send_item_message____(&mut self) -> Result<()>;
    /// `interpreter.sendItemMessage(351,"")`.
    fn interpreter_send_item_message_____(&mut self) -> Result<()>;
    /// `interpreter.sendItemMessage(309,"")`.
    fn interpreter_send_item_message______(&mut self) -> Result<()>;
    /// `interpreter.sendItemMessage(329,"")`.
    fn interpreter_send_item_message_______(&mut self) -> Result<()>;
    /// `switch(...)`.
    fn switch(&mut self) -> Result<()>;
}

/// `FishingTutorDialogue`, the registered prototype (ClassScanner: `FishingTutorDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(FishingTutorDialogue)
}

/// `FishingTutorDialogue`.
pub struct FishingTutorDialogue;
impl<H: content::Host> PluginBody<H> for FishingTutorDialogue {
    fn class_name(&self) -> &str {
        "FishingTutorDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![NPC_4901])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, FishingTutorDialogue).map(Some)
    }
    fn handle(
        &self,
        _host: &mut H,
        _this: &Plugin<H>,
        _interface_id: i32,
        _button_id: i32,
    ) -> Result<bool> {
        // TODO: FishingTutorDialogue.handle.
        Err(d::Error::Binding(
            "FishingTutorDialogue.handle is not ported yet".into(),
        ))
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
