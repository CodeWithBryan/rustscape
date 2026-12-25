//! The live world's answer to `world::content::rellekka::chieftan_brundt::Host`
//! (content/region/fremennik/rellekka/quest/thefremenniktrials/ChieftanBrundtDialogue.kt).
use super::super::host::Live;
use crate::world::{
    content::rellekka::chieftan_brundt,
    dialogue::{Error, Result},
};

impl chieftan_brundt::Host for Live {
    /// `Random.nextInt(from, until)`: Kotlin's Random.Default is an unseeded
    /// ThreadLocalRandom, the live world's thread-local generator.
    fn ft_kotlin_random(&mut self, from: i32, until: i32) -> Result<i32> {
        let draw = self
            .inner
            .generators
            .thread_local
            .next_int(until.wrapping_sub(from))
            .ok_or(Error::Index)?;
        Ok(from.wrapping_add(draw))
    }
}
