//! The live world's answer to `world::content::global::tool_leprechaun_dialogue::Host`
//! (content/global/skill/farming/ToolLeprechaunDialogue.kt). Refused by
//! name, listed in docs/live-world.md: `Vinesweeper.VinesweeperTeleport.teleport`
//! (the Vinesweeper minigame and Winkin's Farm are not ported), so "Can you
//! take me to Winkin's Farm?" ends the dialogue without a teleport.
use super::super::{P, host::Live};
use crate::world::{
    content::{global::tool_leprechaun_dialogue, refused},
    dialogue::{NodeHandle, Result},
};

impl tool_leprechaun_dialogue::Host for Live {
    fn vinesweeper_teleport(&mut self, _: &P, _: &NodeHandle) -> Result<()> {
        Err(refused(
            "Vinesweeper.VinesweeperTeleport.teleport (the Vinesweeper minigame: Winkin's Farm)",
        ))
    }
}
