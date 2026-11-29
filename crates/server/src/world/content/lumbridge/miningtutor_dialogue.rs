//! `MiningtutorDialogue` (content/region/misthalin/lumbridge/dialogue/MiningtutorDialogue.java).
//! TODO: one sentence on what the content does.
//!
//! Checked against fixtures/miningtutor-dialogue (oracle/miningtutor-dialogue); docs/miningtutor-dialogue.md has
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
pub const NPC_4902: i32 = 4902;

/// The calls MiningtutorDialogue.java makes outside the dialogue library, as the
/// scaffold found them: give each its original signature, move one that other
/// content shares to [`content::Services`], delete what is not a service.
pub trait Host: content::Services {
    /// `switch(...)`.
    fn switch(&mut self) -> Result<()>;
}

/// `MiningtutorDialogue`, the registered prototype (ClassScanner: `MiningtutorDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(MiningtutorDialogue)
}

/// `MiningtutorDialogue`.
pub struct MiningtutorDialogue;
impl<H: content::Host> PluginBody<H> for MiningtutorDialogue {
    fn class_name(&self) -> &str {
        "MiningtutorDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![NPC_4902])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, MiningtutorDialogue).map(Some)
    }
    fn handle(
        &self,
        _host: &mut H,
        _this: &Plugin<H>,
        _interface_id: i32,
        _button_id: i32,
    ) -> Result<bool> {
        // TODO: MiningtutorDialogue.handle.
        Err(d::Error::Binding(
            "MiningtutorDialogue.handle is not ported yet".into(),
        ))
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
