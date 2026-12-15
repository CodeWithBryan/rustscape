//! The live world's answer to `world::content::global::tool_leprechaun_dialogue::Host`
//! (content/global/skill/farming/ToolLeprechaunDialogue.kt):
//! `Vinesweeper.VinesweeperTeleport.teleport` is the Vinesweeper binding's
//! (super::super::items::vinesweeper). It is refused by name when the class
//! scan does not name `Vinesweeper`.
use super::super::{P, host::Live};
use crate::world::{
    content::{global::tool_leprechaun_dialogue, refused},
    dialogue::{NodeHandle, Result},
};

impl tool_leprechaun_dialogue::Host for Live {
    // The library calls `teleport(npc, player)`: the leprechaun first.
    fn vinesweeper_teleport(&mut self, npc: &P, player: &NodeHandle) -> Result<()> {
        if !self.walk.vinesweeper.installed {
            return Err(refused(
                "Vinesweeper.VinesweeperTeleport.teleport (the Vinesweeper minigame: Winkin's Farm)",
            ));
        }
        self.vinesweeper_teleport(&P(player.clone()), npc.node())
            .map_err(|e| crate::world::dialogue::Error::Binding(format!("{e:?}")))
    }
}
