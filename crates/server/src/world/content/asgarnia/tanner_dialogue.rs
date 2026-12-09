//! `TannerDialogue` (content/region/asgarnia/dialogue/TannerDialogue.kt).
//! The tanner (804) in the Crafting Guild: his greeting, the hide check, the
//! offer to tan (which opens the tanning interface through
//! `TanningProduct.open`) and, without hides, his talk about leather.
//!
//! Checked against fixtures/tanner-dialogue (oracle/tanner-dialogue);
//! docs/tanner-dialogues.md has the scope and the services. The body is
//! global::tanners' (the same text as TannerDialogue's), whose [`Host`]
//! (`TanningProduct.open`) is its one call outside the shared services.
//!
//! [`Host`]: crate::world::content::global::tanners::Host
use crate::world::{
    content::{self, global::tanners},
    dialogue::{Arg, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result},
};

/// `NPCs.TANNER_804`.
pub const TANNER: i32 = 804;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.asgarnia.dialogue.TannerDialogue",
    topic: "tanner-dialogue",
    live: true,
};

/// `TannerDialogue`, the registered prototype (ClassScanner: `TannerDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(TannerDialogue)
}

/// `TannerDialogue`.
pub struct TannerDialogue;
impl<H: content::Host> PluginBody<H> for TannerDialogue {
    fn class_name(&self) -> &str {
        "TannerDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![TANNER])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, TannerDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        tanners::npc_arg(this, args)?;
        let l = "Greetings friend. I am a manufacturer of leather.";
        tanners::npcl(host, this, F::Neutral, l)?;
        this.set_stage(0);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        tanners::leather_handle(host, this, button, TANNER)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
