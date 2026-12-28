//! `MotherTrollDialogue`
//! (content/region/desert/quest/deserttreasure/FatherAndMotherTrollDialogue.kt):
//! the troll mother (1950) answers as the father does
//! (super::father_troll_dialogue's `handle_parent`) with her own lines.
//!
//! Checked against fixtures/mother-troll-dialogue
//! (oracle/mother-troll-dialogue), the same source and kit as the father's;
//! docs/desert-treasure.md has the scope. Her `println` of the stage-9
//! check makes its reads; the printed line is not modelled.
use super::father_troll_dialogue::{Lines, TROLL_MOTHER, handle_parent};
use crate::world::{
    content,
    dialogue::{NodeHandle, Plugin, PluginBody, Result},
};

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.desert.quest.deserttreasure.MotherTrollDialogue",
    topic: "mother-troll-dialogue",
    live: true,
};

/// The mother's lines.
pub const MOTHER_LINES: Lines = Lines {
    freed_alone: "Wow, thanks for breaking me out of that ice! But please, my husband is still trapped in there!",
    after: "Thanks again for freeing me from that ice block! I don't know what my little snookums would have done without us!",
};

/// `MotherTrollDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(MotherTrollDialogue)
}

/// `MotherTrollDialogue`.
pub struct MotherTrollDialogue;
impl<H: content::Host> PluginBody<H> for MotherTrollDialogue {
    fn class_name(&self) -> &str {
        "MotherTrollDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![TROLL_MOTHER])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, MotherTrollDialogue).map(Some)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        handle_parent(host, this, &MOTHER_LINES, true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
