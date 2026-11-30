//! `SmithingApparenticeDialogue` (content/region/misthalin/varrock/dialogue/SmithingApparenticeDialogue.java).
//! One class for two NPCs, the Varrock Smithing apprentice (7959) and the
//! Lumbridge Smelting tutor (4904): the player asks to be taught smelting,
//! the NPC sends them to the mining tutor, and the dialogue ends. It gives
//! no items.
//!
//! Checked against fixtures/smithing-apparentice-dialogue
//! (oracle/smithing-apparentice-dialogue); docs/lumbridge-tutors.md has the
//! scope. The class calls nothing outside the dialogue library. It lives
//! under `varrock` because the original does (the kit lays content out by
//! the source's region folder).
use crate::world::{
    content::{self, java_plugin as j},
    dialogue::{Arg, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result},
};

/// `NPCs.SMITHING_APPRENTICE_7959`, Varrock.
pub const SMITHING_APPRENTICE: i32 = 7959;
/// `NPCs.SMELTING_TUTOR_4904`, Lumbridge.
pub const SMELTING_TUTOR: i32 = 4904;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.varrock.dialogue.SmithingApparenticeDialogue",
    topic: "smithing-apparentice-dialogue",
    live: true,
};

/// `SmithingApparenticeDialogue`, the registered prototype (ClassScanner: `SmithingApparenticeDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(SmithingApparenticeDialogue)
}

/// `SmithingApparenticeDialogue`.
pub struct SmithingApparenticeDialogue;
impl<H: content::Host> PluginBody<H> for SmithingApparenticeDialogue {
    fn class_name(&self) -> &str {
        "SmithingApparenticeDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        // `new int[] { 7959,4904 }`.
        Ok(vec![SMITHING_APPRENTICE, SMELTING_TUTOR])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, SmithingApparenticeDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        j::npc_arg(this, args)?;
        let l = j::lines(&["Can you teach me the basics of smelting please?"]);
        j::player(host, this, Some(F::HalfGuilty), &l)?;
        this.set_stage(0);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        // The button is never read.
        match this.stage() {
            0 => {
                let l = j::lines(&[
                    "You'll need to have mined some ore to smelt first. Go",
                    "see the mining tutor to the south if you're not sure",
                    "how to do this.",
                ]);
                j::npc(host, this, Some(F::HalfGuilty), &l)?;
                this.set_stage(1);
            }
            // `end(); break;`: the stage stays 1.
            1 => this.end(host)?,
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
