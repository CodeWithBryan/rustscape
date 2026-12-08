//! The live world's answer to `world::content::global::dark_mage_dialogue::Host`
//! (content/global/skill/runecrafting/abyss/DarkMageDialogue.java):
//! `player.pouchManager.repair()` runs `world::runecrafting::pouch::repair`
//! over the player's persisted pouches (live/items/runecrafting.rs).
use super::super::{P, host::Live};
use crate::world::{
    content::global::dark_mage_dialogue,
    dialogue::{Error, NodeHandle, Result},
};

impl dark_mage_dialogue::Host for Live {
    fn player_pouch_manager_repair(&mut self, player: &NodeHandle) -> Result<bool> {
        if !self.inner.players.contains_key(&player.node) {
            return Err(Error::Cast);
        }
        self.pouch_repair_all(&P(player.clone()))
            .map_err(|e| Error::Binding(format!("pouchManager.repair: {e:?}")))
    }
}
