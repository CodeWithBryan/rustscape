//! `PendaDialogue` (content/region/asgarnia/burthorpe/dialogue/PendaDialogue.kt).
//! Penda (1087), a Burthorpe villager: a line drawn at random, thankful once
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

/// `NPCs.PENDA_1087`.
pub const PENDA: i32 = 1087;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.asgarnia.burthorpe.dialogue.PendaDialogue",
    topic: "burthorpe-villagers",
    live: true,
};

/// `PendaDialogue`, the registered prototype (ClassScanner: `PendaDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(villager())
}

/// `PendaDialogue`.
pub fn villager() -> Villager {
    Villager {
        class: "PendaDialogue",
        npc: PENDA,
        complete: &[
            N(F::Happy, "I heard about what you did, thank you!"),
            N(
                F::Worried,
                "The White Knights are still going to take over.",
            ),
            N(
                F::Panicked,
                "I hear the Imperial Guard are preparing an attack!",
            ),
            N(F::Happy, "Thank you so much!"),
            N(F::Happy, "Surely we are safe now!"),
        ],
        before: &[
            N(F::Angry, "Let me at 'em!"),
            N(F::Angry, "Trolls? Schmolls!"),
            N(F::Panicked, "The trolls are coming!"),
            N(F::Panicked, "The trolls took my baby son!"),
            N(F::Panicked, "Trolls!"),
            N(F::Friendly, "Hello stranger."),
            N(F::Angry, "Go away!"),
            N(F::Panicked, "Run!"),
            N(F::Friendly, "Hi!"),
            N(F::Sad, "The Imperial Guard can no longer protect us!"),
            N(F::Worried, "The White Knights will soon have control!"),
            N(F::Friendly, "Welcome to Burthorpe!"),
        ],
        instance: villager,
    }
}
