//! The live world's answers to `world::content::varrock::asyff_dialogue::Host`
//! (content/region/misthalin/varrock/dialogue/AsyffDialogue.kt): interface
//! 477 opened with the world's interface context (as player death's), then
//! FurClothingInterface's `open` (Component.open's `plugin.open`, after the
//! open packet) where the scan registered it on 477's definition
//! (world::skill_items::fur, live/items/skill_items.rs).
use super::super::{P, host::Live};
use crate::world::{
    content::varrock::asyff_dialogue,
    dialogue::{Error, NodeHandle, Result},
};

fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

impl asyff_dialogue::Host for Live {
    fn open_fur_component(&mut self, player: &NodeHandle, id: i32) -> Result<()> {
        crate::world::player_death::Host::open_component(self, player, id).map_err(bind)?;
        let fur = self
            .inner
            .registry
            .for_id(id)
            .read()
            .plugin
            .as_ref()
            .is_some_and(|p| {
                p.value::<super::super::items::skill_items::FurPlugin>()
                    .is_some()
            });
        if fur {
            self.fur_clothing_open(&P(player.clone())).map_err(bind)?;
        }
        Ok(())
    }
}
