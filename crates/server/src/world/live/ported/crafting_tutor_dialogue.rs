//! The live world's answers to `world::content::lumbridge::crafting_tutor_dialogue::Host`
//! (content/region/misthalin/lumbridge/dialogue/CraftingTutorDialogue.java). An answer that needs a system without a port refuses
//! (and is listed in docs/live-world.md); none fabricates a success.
use super::super::host::Live;
use crate::world::{
    content::lumbridge::crafting_tutor_dialogue,
    dialogue::{Error, Result},
};

impl crafting_tutor_dialogue::Host for Live {
    fn switch(&mut self) -> Result<()> {
        Err(Error::Binding(
            "switch(...) is not answered in the live world yet".into(),
        ))
    }
}
