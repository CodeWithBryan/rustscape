//! The live world's answer to `world::content::varrock::dr_harlow_dialogue::Host`
//! (content/region/misthalin/varrock/dialogue/DrHarlowDialogue.java): the
//! NPC's location, where the stake is dropped when the pack is full.
use super::super::{P, host::Live};
use crate::world::{
    content::varrock::dr_harlow_dialogue,
    dialogue::{Error, Result},
    doors::Location,
};

fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

impl dr_harlow_dialogue::Host for Live {
    /// `npc.getLocation()`.
    fn harlow_npc_location(&mut self, npc: &P) -> Result<Location> {
        self.inner
            .state
            .node_location(npc.node())
            .map_err(bind)?
            .ok_or(Error::Null)
    }
}
