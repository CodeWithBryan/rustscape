//! The live world's answer to `world::content::rellekka::manni_dialogue::Host`
//! (content/region/fremennik/rellekka/quest/thefremenniktrials/ManniDialogue.kt).
use super::super::{P, host::Live};
use crate::world::{
    content::rellekka::manni_dialogue,
    dialogue::{NodeHandle, Result},
};

impl manni_dialogue::Host for Live {
    /// `GameWorld.submit(DrinkingPulse(player, curNPC, lowAlcohol))`: the
    /// drinking contest's pulse, run with The Fremennik Trials' world pulses
    /// (super::super::fremennik_trials, docs/fremennik-trials.md).
    fn manni_submit_drinking_pulse(
        &mut self,
        player: &NodeHandle,
        npc: Option<&P>,
        low: bool,
    ) -> Result<()> {
        self.fremennik_trials_drinking(&P(player.clone()), npc, low);
        Ok(())
    }
}
