//! `CraftingTutorDialogue` (content/region/misthalin/lumbridge/dialogue/CraftingTutorDialogue.java).
//! The Lumbridge crafting tutor (4900): the player asks for the basics and
//! the tutor answers in three lines, then the dialogue ends. It gives no
//! items.
//!
//! Checked against fixtures/crafting-tutor-dialogue (oracle/crafting-tutor-dialogue);
//! docs/lumbridge-tutors.md has the scope. It calls nothing outside the
//! dialogue library.
use crate::world::{
    content::{self, java_plugin as j},
    dialogue::{Arg, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result},
};

/// `NPCs.CRAFTING_TUTOR_4900`.
pub const CRAFTING_TUTOR: i32 = 4900;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.lumbridge.dialogue.CraftingTutorDialogue",
    topic: "crafting-tutor-dialogue",
    live: true,
};

/// `CraftingTutorDialogue`, the registered prototype (ClassScanner: `CraftingTutorDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(CraftingTutorDialogue)
}

/// `CraftingTutorDialogue`.
pub struct CraftingTutorDialogue;
impl<H: content::Host> PluginBody<H> for CraftingTutorDialogue {
    fn class_name(&self) -> &str {
        "CraftingTutorDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![CRAFTING_TUTOR])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, CraftingTutorDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        j::npc_arg(this, args)?;
        let l = j::lines(&["Can you teach me the basics of crafting please?"]);
        j::player(host, this, Some(F::HalfGuilty), &l)?;
        this.set_stage(0);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let g = Some(F::HalfGuilty);
        let next = match this.stage() {
            0 => {
                let l = j::lines(&[
                    "Firstly, you should know that not all places associated",
                    "with crafting will be marked on your mini map. Some",
                    "take quite a bit of hunting down to find, don't lose",
                    "heart!",
                ]);
                j::npc(host, this, g, &l)?;
                1
            }
            1 => {
                let l = j::lines(&["I see... so where should I start?"]);
                j::player(host, this, g, &l)?;
                2
            }
            2 => {
                let l = j::lines(&[
                    "When you have a full inventory, take it to the bank,",
                    "you can find it on the roof of this very castle.",
                ]);
                j::npc(host, this, g, &l)?;
                3
            }
            3 => {
                this.end(host)?;
                return Ok(true);
            }
            _ => return Ok(true),
        };
        this.set_stage(next);
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
