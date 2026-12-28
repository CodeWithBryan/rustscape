//! Horror from the Deep's handlers in the live world (docs/horror-from-the-deep.md):
//! the injured Jossik's combat check and the two Dagannoth cutscenes
//! (`DagannothCutscene`, `DagannothBossCutscene`) on the Kotlin Cutscene
//! utility (world::activities::cutscene).
use super::{P, host::Live};
use crate::world::{
    content::lighthouse::jossik_lighthouse_dialogue,
    dialogue::{Error, NodeHandle, Result},
};

fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

impl jossik_lighthouse_dialogue::Host for Live {
    /// `player.inCombat()`: its "combat-time" attribute still ahead.
    fn jossik_in_combat(&mut self, player: &NodeHandle) -> Result<bool> {
        crate::world::npc_behaviour::combat::in_combat(self, &P(player.clone())).map_err(bind)
    }
    fn dagannoth_cutscene(&mut self, player: &NodeHandle, boss: bool) -> Result<()> {
        self.hftd_cutscene_start(P(player.clone()), boss)
            .map_err(Error::Binding)
    }
}

impl Live {
    /// `DagannothCutscene(player).start()` or `DagannothBossCutscene(player).start()`.
    pub fn hftd_cutscene_start(&mut self, _p: P, boss: bool) -> std::result::Result<(), String> {
        Err(format!(
            "{} is not ported yet",
            if boss { "DagannothBossCutscene" } else { "DagannothCutscene" }
        ))
    }
}
