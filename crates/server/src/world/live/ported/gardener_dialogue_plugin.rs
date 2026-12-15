//! The live world's answers to `world::content::global::gardener_dialogue_plugin::Host`
//! (content/global/dialogue/GardenerDialoguePlugin.kt): the player's patches
//! are world::farming's CropGrowth map (`Live::gardener_patch`,
//! items/farmers.rs), the payment is the native FarmerPayOptionDialogue
//! file the "pay" option opens too, and Kotlin's `Array.random()` draws
//! from the world's ThreadLocalRandom stand-in (not RandomFunction.RANDOM).
use super::super::{P, host::Live, items::farmers::GardenerPatch};
use crate::world::{
    content::global::gardener_dialogue_plugin,
    dialogue::{Error, File, NodeHandle, Result},
    farming::FarmingPatch,
};

fn patch(live: &mut Live, p: &NodeHandle, fp: FarmingPatch, what: GardenerPatch) -> Result<bool> {
    live.gardener_patch(&P(p.clone()), fp, what)
        .map_err(|e| Error::Binding(format!("GardenerDialoguePlugin: {e:?}")))
}

impl gardener_dialogue_plugin::Host for Live {
    fn farming_patch_for(&mut self, p: &NodeHandle, fp: FarmingPatch) -> Result<()> {
        patch(self, p, fp, GardenerPatch::Get).map(|_| ())
    }
    fn patch_plantable(&mut self, p: &NodeHandle, fp: FarmingPatch) -> Result<bool> {
        patch(self, p, fp, GardenerPatch::Plantable)
    }
    fn patch_is_grown(&mut self, p: &NodeHandle, fp: FarmingPatch) -> Result<bool> {
        patch(self, p, fp, GardenerPatch::Grown)
    }
    fn patch_clear(&mut self, p: &NodeHandle, fp: FarmingPatch) -> Result<()> {
        patch(self, p, fp, GardenerPatch::Clear).map(|_| ())
    }
    fn farmer_pay_option_dialogue(
        &mut self,
        _: &NodeHandle,
        fp: FarmingPatch,
    ) -> Result<File<Self>> {
        Ok(Live::gardener_pay_file(fp))
    }
    fn kotlin_random(&mut self, size: i32) -> Result<i32> {
        self.inner
            .generators
            .thread_local
            .next_int(size)
            .ok_or(Error::Index)
    }
}
