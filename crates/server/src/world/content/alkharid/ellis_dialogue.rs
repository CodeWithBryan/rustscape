//! `EllisDialogue` (content/region/desert/alkharid/dialogue/EllisDialogue.kt).
//! Ellis (2824), the Al Kharid tanner: his greeting, the hide check, the
//! offer to tan (which opens the tanning interface through
//! `TanningProduct.open`) and, without hides, his talk about leather.
//!
//! Checked against fixtures/ellis-dialogue (oracle/ellis-dialogue);
//! docs/tanner-dialogues.md has the scope and the services. The body is
//! global::tanners' (the same text as TannerDialogue's), whose [`Host`]
//! (`TanningProduct.open`) is its one call outside the shared services.
//!
//! [`Host`]: crate::world::content::global::tanners::Host
use crate::world::{
    content::{self, global::tanners},
    dialogue::{Arg, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result},
};

/// `NPCs.ELLIS_2824`.
pub const ELLIS: i32 = 2824;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.desert.alkharid.dialogue.EllisDialogue",
    topic: "ellis-dialogue",
    live: true,
};

/// `EllisDialogue`, the registered prototype (ClassScanner: `EllisDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(EllisDialogue)
}

/// `EllisDialogue`.
pub struct EllisDialogue;
impl<H: content::Host> PluginBody<H> for EllisDialogue {
    fn class_name(&self) -> &str {
        "EllisDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![ELLIS])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, EllisDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        tanners::npc_arg(this, args)?;
        let l = "Greetings friend. I am a manufacturer of leather.";
        tanners::npcl(host, this, F::Friendly, l)?;
        this.set_stage(0);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        tanners::leather_handle(host, this, button, ELLIS)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
