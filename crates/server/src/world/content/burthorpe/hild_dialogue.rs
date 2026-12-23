//! `HildDialogue` (content/region/asgarnia/burthorpe/dialogue/HildDialogue.kt).
//! Hild (1090), a Burthorpe villager: a line drawn at random, thankful once
//! Death Plateau is complete (burthorpe::villagers).
//!
//! `newInstance` returns a `CeolburgDialogue` (as the original writes it), so
//! talking to Hild runs Ceolburg's class with Ceolburg's NPC ids.
//!
//! Checked against fixtures/burthorpe-villagers (oracle/burthorpe-villagers);
//! docs/death-plateau.md has the scope.
use super::files::Line::N;
use super::villagers::Villager;
use crate::world::{
    content,
    dialogue::{FacialExpression as F, Plugin},
};

/// `NPCs.HILD_1090`.
pub const HILD: i32 = 1090;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.asgarnia.burthorpe.dialogue.HildDialogue",
    topic: "burthorpe-villagers",
    live: true,
};

/// `HildDialogue`, the registered prototype (ClassScanner: `HildDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(villager())
}

/// `HildDialogue`.
pub fn villager() -> Villager {
    Villager {
        class: "HildDialogue",
        npc: HILD,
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
        instance: super::ceolburg_dialogue::villager,
    }
}
