//! `WiloughDialogue` (content/region/misthalin/varrock/dialogue/WiloughDialogue.java).
//! Wilough (783), Shilop's brother: the same conversation, ported once as
//! [`shilop_dialogue::Lad`] with the class's differences as its `wilough`
//! branches.
//!
//! Checked against fixtures/wilough-dialogue (oracle/wilough-dialogue);
//! docs/gertrudes-cat.md has the scope.
use super::shilop_dialogue::{self, Lad};
use crate::world::{content, dialogue::Plugin};

pub use shilop_dialogue::WILOUGH;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.varrock.dialogue.WiloughDialogue",
    topic: "wilough-dialogue",
    live: true,
};

/// `WiloughDialogue`, the registered prototype (ClassScanner: `WiloughDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(Lad::new(true))
}
