//! `CeolburgDialogue` (content/region/asgarnia/burthorpe/dialogue/CeolburgDialogue.kt).
//! Ceolburg (1089), a Burthorpe villager: a line drawn at random, thankful once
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

/// `NPCs.CEOLBURG_1089`.
pub const CEOLBURG: i32 = 1089;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.asgarnia.burthorpe.dialogue.CeolburgDialogue",
    topic: "burthorpe-villagers",
    live: true,
};

/// `CeolburgDialogue`, the registered prototype (ClassScanner: `CeolburgDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(villager())
}

/// `CeolburgDialogue`.
pub fn villager() -> Villager {
    Villager {
        class: "CeolburgDialogue",
        npc: CEOLBURG,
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
