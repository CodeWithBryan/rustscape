//! The live world's answer to `world::content::rellekka::manni_dialogue::Host`
//! (content/region/fremennik/rellekka/quest/thefremenniktrials/ManniDialogue.kt).
use super::super::{P, host::Live};
use crate::world::{
    content::{self, rellekka::manni_dialogue},
    dialogue::{NodeHandle, Result},
};

impl manni_dialogue::Host for Live {
    /// `GameWorld.submit(DrinkingPulse(player, curNPC, lowAlcohol))`: refused by name. The drinking contest's
    /// pulse (the locks, the faces, the two drinks, the drunk lines and, with the mixed keg, the vote) is not
    /// ported (docs/fremennik-trials.md).
    fn manni_submit_drinking_pulse(
        &mut self,
        _: &NodeHandle,
        _: Option<&P>,
        _: bool,
    ) -> Result<()> {
        Err(content::refused(
            "ManniDialogue.DrinkingPulse (The Fremennik Trials' drinking contest is not ported)",
        ))
    }
}
