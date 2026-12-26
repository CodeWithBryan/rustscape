//! The live world's answer to `world::content::desert::malak_dialogue::Host`
//! (content/region/desert/quest/deserttreasure/MalakDialogue.kt).
use super::super::{P, host::Live};
use crate::world::{
    combat_pulse::{self as cp, impact},
    content::desert::malak_dialogue,
    dialogue::{Error, NodeHandle, Result},
};

impl malak_dialogue::Host for Live {
    /// `player.impactHandler.manualHit(player, amount, NORMAL)`: the combat
    /// port's ImpactHandler (the hitsplat queued, the lifepoints taken), as
    /// the barcrawl's drinks hit.
    fn malak_manual_hit(&mut self, player: &NodeHandle, amount: i32) -> Result<()> {
        let p = P(player.clone());
        impact::manual_hit(self, &p, Some(&p), amount, Some(cp::HitsplatType::Normal))
            .map(|_| ())
            .map_err(|e| Error::Binding(format!("{e:?}")))
    }
}
