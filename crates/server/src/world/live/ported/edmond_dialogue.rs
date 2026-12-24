//! The live world's answer to `world::content::ardougne::edmond_dialogue::Host`
//! (content/region/kandarin/ardougne/quest/plaguecity/dialogue/EdmondDialogue.kt).
use super::super::host::Live;
use crate::world::{
    content::{self, ardougne::edmond_dialogue},
    dialogue::{NodeHandle, Result},
};

impl edmond_dialogue::Host for Live {
    /// `UndergroundCutscene(player).start()`: refused by name. The cutscene
    /// is not ported, and the Kotlin `Cutscene` utility's services it runs on
    /// (`loadRegion`, `addNPC`, `move`, the camera, `addScenery`) are not
    /// bound live (docs/activities.md).
    fn underground_cutscene_start(&mut self, _: &NodeHandle) -> Result<()> {
        Err(content::refused(
            "UndergroundCutscene (Plague City's grill cutscene; the Kotlin Cutscene utility is not bound live)",
        ))
    }
}
