//! The Lost Tribe in the live world (world::content::dorgeshuun, docs/lost-tribe.md).
use super::host::Live;

impl Live {
    /// `GoblinFollower.sendToMines(player)` (`to_mines`) or
    /// `sendToLumbridge(player)`: its pulse.
    pub fn goblin_follower(
        &mut self,
        _p: &crate::world::dialogue::NodeHandle,
        _to_mines: bool,
    ) -> Result<(), String> {
        Err("GoblinFollower: not bound yet".into())
    }
    /// `LostTribeCutscene(player).start()`.
    pub fn lost_tribe_cutscene_start(
        &mut self,
        _p: &crate::world::dialogue::NodeHandle,
    ) -> Result<(), String> {
        Err("LostTribeCutscene: not bound yet".into())
    }
}
