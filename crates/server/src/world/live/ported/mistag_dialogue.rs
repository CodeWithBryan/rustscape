//! The live world's answer to `world::content::dorgeshuun::mistag_dialogue::Host`
//! (MistagDialogue's and KazgarDialogue's GoblinFollower, MistagLTDialogue's
//! LostTribeCutscene): the bodies are super::super::lost_tribe's.
use super::super::host::Live;
use crate::world::{
    content::dorgeshuun::mistag_dialogue,
    dialogue::{Error, NodeHandle, Result},
};

impl mistag_dialogue::Host for Live {
    /// `GoblinFollower.sendToMines(player)`: its pulse.
    fn goblin_follower_to_mines(&mut self, player: &NodeHandle) -> Result<()> {
        Live::goblin_follower(self, player, true)
            .map_err(|e| Error::Binding(format!("GoblinFollower: {e}")))
    }
    /// `GoblinFollower.sendToLumbridge(player)`: its pulse.
    fn goblin_follower_to_lumbridge(&mut self, player: &NodeHandle) -> Result<()> {
        Live::goblin_follower(self, player, false)
            .map_err(|e| Error::Binding(format!("GoblinFollower: {e}")))
    }
    /// `LostTribeCutscene(player).start()` on the Kotlin Cutscene utility.
    fn lost_tribe_cutscene_start(&mut self, player: &NodeHandle) -> Result<()> {
        Live::lost_tribe_cutscene_start(self, player)
            .map_err(|e| Error::Binding(format!("LostTribeCutscene: {e}")))
    }
}
