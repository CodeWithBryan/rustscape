//! `CapelessMasterCrafterDialogue` (content/region/asgarnia/dialogue/CapelessMasterCrafterDialogue.kt).
//! The Crafting Guild's master crafter without a cape (2732) welcomes the
//! player in one line; every handle says it again and sets END_DIALOGUE.
//!
//! Checked against fixtures/capeless-master-crafter-dialogue
//! (oracle/capeless-master-crafter-dialogue); docs/capeless-master-crafter-dialogue.md
//! has the scope. It calls nothing outside the dialogue library.
use crate::world::{
    content,
    dialogue::{END_DIALOGUE, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result, text},
};

/// `NPCs.MASTER_CRAFTER_2732`.
pub const MASTER_CRAFTER: i32 = 2732;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.asgarnia.dialogue.CapelessMasterCrafterDialogue",
    topic: "capeless-master-crafter-dialogue",
    live: true,
};

/// `CapelessMasterCrafterDialogue`, the registered prototype (ClassScanner: `CapelessMasterCrafterDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(CapelessMasterCrafterDialogue)
}

/// `CapelessMasterCrafterDialogue`.
pub struct CapelessMasterCrafterDialogue;
impl<H: content::Host> PluginBody<H> for CapelessMasterCrafterDialogue {
    fn class_name(&self) -> &str {
        "CapelessMasterCrafterDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![MASTER_CRAFTER])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, CapelessMasterCrafterDialogue).map(Some)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        // `npcl(FRIENDLY, ...).also { stage = END_DIALOGUE }`.
        this.npcl(
            host,
            Some(F::Friendly),
            Some(&text(
                "Hello, and welcome to the Crafting Guild. Accomplished crafters from all over the land come here to use our top notch workshops.",
            )),
        )?;
        this.set_stage(END_DIALOGUE);
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
