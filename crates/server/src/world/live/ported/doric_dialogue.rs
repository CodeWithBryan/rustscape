//! The live world's answer to `world::content::falador::doric_dialogue::Host`
//! (content/region/asgarnia/falador/quest/doricsquest/DoricDialogue.kt).
use super::super::host::Live;
use crate::world::{
    content::{self, falador::doric_dialogue},
    dialogue::{NodeHandle, Result},
};

impl doric_dialogue::Host for Live {
    /// `PDC(player).start()` (the Cutscene of Doric's lesson in manners, after
    /// the third rude reply): not ported, a named refusal.
    fn doric_cutscene_start(&mut self, _: &NodeHandle) -> Result<()> {
        Err(content::refused(
            "DoricDialogue's PDC cutscene (the Kotlin Cutscene utility's PDC is not ported)",
        ))
    }
}
