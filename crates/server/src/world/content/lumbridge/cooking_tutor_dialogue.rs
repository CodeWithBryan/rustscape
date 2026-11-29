//! `CookingTutorDialogue` (content/region/misthalin/lumbridge/dialogue/CookingTutorDialogue.java).
//! TODO: one sentence on what the content does.
//!
//! Checked against fixtures/cooking-tutor-dialogue (oracle/cooking-tutor-dialogue); docs/cooking-tutor-dialogue.md has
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
pub const NPC_4899: i32 = 4899;

/// The calls CookingTutorDialogue.java makes outside the dialogue library, as the
/// scaffold found them: give each its original signature, move one that other
/// content shares to [`content::Services`], delete what is not a service.
pub trait Host: content::Services {
    /// `interpreter.sendDoubleItemMessage(2132,2142,"")`.
    fn interpreter_send_double_item_message(&mut self) -> Result<()>;
    /// `interpreter.sendDoubleItemMessage(1911,1905,"")`.
    fn interpreter_send_double_item_message_(&mut self) -> Result<()>;
    /// `interpreter.sendDoubleItemMessage(1942,7058,"")`.
    fn interpreter_send_double_item_message__(&mut self) -> Result<()>;
    /// `interpreter.sendDoubleItemMessage(1929,1933,"")`.
    fn interpreter_send_double_item_message___(&mut self) -> Result<()>;
    /// `interpreter.sendDoubleItemMessage(6697,1985,"")`.
    fn interpreter_send_double_item_message____(&mut self) -> Result<()>;
    /// `interpreter.sendDoubleItemMessage(2313,1953,"")`.
    fn interpreter_send_double_item_message_____(&mut self) -> Result<()>;
    /// `switch(...)`.
    fn switch(&mut self) -> Result<()>;
}

/// `CookingTutorDialogue`, the registered prototype (ClassScanner: `CookingTutorDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(CookingTutorDialogue)
}

/// `CookingTutorDialogue`.
pub struct CookingTutorDialogue;
impl<H: content::Host> PluginBody<H> for CookingTutorDialogue {
    fn class_name(&self) -> &str {
        "CookingTutorDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![NPC_4899])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, CookingTutorDialogue).map(Some)
    }
    fn handle(
        &self,
        _host: &mut H,
        _this: &Plugin<H>,
        _interface_id: i32,
        _button_id: i32,
    ) -> Result<bool> {
        // TODO: CookingTutorDialogue.handle.
        Err(d::Error::Binding(
            "CookingTutorDialogue.handle is not ported yet".into(),
        ))
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
