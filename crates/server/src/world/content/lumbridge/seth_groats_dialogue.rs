//! `SethGroatsDialogue` (content/region/misthalin/lumbridge/dialogue/SethGroatsDialogue.java).
//! Seth Groats (452), at the farm north of Lumbridge: one line on his way to
//! milk his cows, and any Continue ends it.
//!
//! Checked against fixtures/seth-groats-dialogue (oracle/seth-groats-dialogue);
//! docs/seth-groats-dialogue.md has the scope. It calls nothing outside the
//! dialogue library, so it has no `Host` of its own.
use crate::world::{
    content::{self, java_plugin as j},
    dialogue::{Arg, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result},
};

/// `SethGroatsDialogue.getIds()`: Seth Groats.
pub const SETH_GROATS: i32 = 452;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.lumbridge.dialogue.SethGroatsDialogue",
    topic: "seth-groats-dialogue",
    live: true,
};

/// `SethGroatsDialogue`, the registered prototype (ClassScanner: `SethGroatsDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(SethGroatsDialogue)
}

/// `SethGroatsDialogue`.
pub struct SethGroatsDialogue;
impl<H: content::Host> PluginBody<H> for SethGroatsDialogue {
    fn class_name(&self) -> &str {
        "SethGroatsDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![SETH_GROATS])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, SethGroatsDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        j::npc_arg(this, args)?;
        let l = j::lines(&["M'arnin'... going to milk me cowsies!"]);
        j::npc(host, this, Some(F::HalfGuilty), &l)?;
        this.set_stage(0);
        Ok(true)
    }
    /// Any Continue ends it: neither the stage nor the button is read.
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        this.end(host)?;
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
