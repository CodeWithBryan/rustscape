//! The live world's answer to `world::content::varrock::ned_dialogue::Host`
//! (content/region/misthalin/varrock/quest/dragonslayer/NedDialogue.kt).
use super::super::host::Live;
use crate::world::{
    content::{self, varrock::ned_dialogue},
    dialogue::{NodeHandle, Result},
};

impl ned_dialogue::Host for Live {
    /// `NedDiaryDialogue` (the Lumbridge diary's rewards, AchievementDiary's
    /// claim and replace checks): not ported, a named refusal.
    fn ned_diary_handle(&mut self, _: &NodeHandle, _: i32, _: i32) -> Result<()> {
        Err(content::refused(
            "NedDiaryDialogue (the Lumbridge achievement diary's rewards are not ported)",
        ))
    }
}
