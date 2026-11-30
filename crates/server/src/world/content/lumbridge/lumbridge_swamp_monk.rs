//! `LumbridgeSwampMonk` (content/region/misthalin/lumbridge/dialogue/LumbridgeSwampMonk.java).
//! TODO: one sentence on what the content does.
//!
//! Checked against fixtures/lumbridge-swamp-monk (oracle/lumbridge-swamp-monk); docs/lumbridge-swamp-monk.md has
//! the scope and the services. Every call outside the dialogue library is
//! a required [`Host`] or [`content::Services`] service with no default.
//!
//! Scaffold output: the bodies are stubs ("not ported yet") and the `Host`
//! list is a text heuristic (it misses calls through locals, `it`, extension
//! receivers and call results). The class enters the live world only
//! through its `PORT` (`live: true`), set by hand once it is ported.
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
pub const NPC_651: i32 = 651;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.lumbridge.dialogue.LumbridgeSwampMonk",
    topic: "lumbridge-swamp-monk",
    live: false,
};

/// `LumbridgeSwampMonk`, the registered prototype (ClassScanner: `LumbridgeSwampMonk()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(LumbridgeSwampMonk)
}

/// `LumbridgeSwampMonk`.
pub struct LumbridgeSwampMonk;
impl<H: content::Host> PluginBody<H> for LumbridgeSwampMonk {
    fn class_name(&self) -> &str {
        "LumbridgeSwampMonk"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![NPC_651])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, LumbridgeSwampMonk).map(Some)
    }
    fn handle(
        &self,
        _host: &mut H,
        _this: &Plugin<H>,
        _interface_id: i32,
        _button_id: i32,
    ) -> Result<bool> {
        // TODO: LumbridgeSwampMonk.handle.
        Err(d::Error::Binding(
            "LumbridgeSwampMonk.handle is not ported yet".into(),
        ))
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
