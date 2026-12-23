//! `BreocaDialogue` (content/region/asgarnia/burthorpe/dialogue/BreocaDialogue.kt).
//! Breoca (1084), a Burthorpe villager: a line drawn at random, thankful once
//! Death Plateau is complete (burthorpe::villagers).
//!
//! Checked against fixtures/burthorpe-villagers (oracle/burthorpe-villagers);
//! docs/death-plateau.md has the scope.
use super::files::Line::N;
use super::villagers::Villager;
use crate::world::{
    content,
    dialogue::{FacialExpression as F, Plugin},
};

/// `NPCs.BREOCA_1084`.
pub const BREOCA: i32 = 1084;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.asgarnia.burthorpe.dialogue.BreocaDialogue",
    topic: "burthorpe-villagers",
    live: true,
};

/// `BreocaDialogue`, the registered prototype (ClassScanner: `BreocaDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(villager())
}

/// `BreocaDialogue`.
pub fn villager() -> Villager {
    Villager {
        class: "BreocaDialogue",
        npc: BREOCA,
        complete: &[
            N(F::Happy, "I heard about what you did, thank you!"),
            N(F::Happy, "Thank you so much!"),
            N(F::Happy, "Surely we are safe now!"),
        ],
        before: &[
            N(F::Friendly, "Hello stranger."),
            N(F::Friendly, "Hi!"),
            N(F::Friendly, "Welcome to Burthorpe!"),
        ],
        instance: villager,
    }
}
