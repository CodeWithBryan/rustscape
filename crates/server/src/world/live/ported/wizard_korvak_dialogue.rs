//! The live world's answer to `world::content::wiztower::wizard_korvak_dialogue::Host`
//! (content/region/misthalin/wiztower/handlers/rcguild/WizardKorvakDialogue.kt):
//! `player.pouchManager.repair(targetPouchId)` runs `world::runecrafting::pouch::repair`
//! for that pouch over the player's persisted pouches (live/items/runecrafting.rs).
use super::super::{P, host::Live};
use crate::world::{
    content::wiztower::wizard_korvak_dialogue,
    dialogue::{Error, NodeHandle, Result},
};

impl wizard_korvak_dialogue::Host for Live {
    fn player_pouch_manager_repair_pouch(&mut self, player: &NodeHandle, id: i32) -> Result<bool> {
        if !self.inner.players.contains_key(&player.node) {
            return Err(Error::Cast);
        }
        self.pouch_repair(&P(player.clone()), id)
            .map_err(|e| Error::Binding(format!("pouchManager.repair: {e:?}")))
    }
}
