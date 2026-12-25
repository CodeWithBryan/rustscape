//! The live world's answer to `world::content::ardougne::edmond_dialogue::Host`
//! (content/region/kandarin/ardougne/quest/plaguecity/dialogue/EdmondDialogue.kt).
use super::super::host::Live;
use crate::world::{
    content::ardougne::edmond_dialogue,
    dialogue::{NodeHandle, Result},
};

impl edmond_dialogue::Host for Live {
    /// `UndergroundCutscene(player).start()` on the Kotlin Cutscene utility
    /// (super::super::plague_city, super::super::activities).
    fn underground_cutscene_start(&mut self, player: &NodeHandle) -> Result<()> {
        Live::underground_cutscene_start(self, player).map_err(|e| {
            crate::world::dialogue::Error::Binding(format!("UndergroundCutscene: {e:?}"))
        })
    }
}
