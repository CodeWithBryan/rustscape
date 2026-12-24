//! The live world's answer to `world::content::ardougne::bravek_dialogue::Host`
//! (content/region/kandarin/ardougne/quest/plaguecity/dialogue/BravekDialogue.kt).
use super::super::{P, host::Live};
use crate::world::{
    content::ardougne::bravek_dialogue,
    dialogue::{Error, NodeHandle, Result},
    entity_regions::Select,
};

fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

impl bravek_dialogue::Host for Live {
    /// ContentAPI `findLocalNPC(entity, id)`:
    /// `RegionManager.getLocalNPCs(entity.location)` (MapDistance
    /// RENDERING, 15) over the region index, the first of the id.
    fn find_local_npc(&mut self, entity: &NodeHandle, id: i32) -> Result<Option<P>> {
        let at = self
            .inner
            .state
            .node_location(entity.node)
            .map_err(bind)?
            .ok_or(Error::Null)?;
        for npc in self.local(at, 15, Select::Npcs).map_err(bind)? {
            if self.inner.npcs.rows.get(&npc.node).map(|r| r.id) == Some(id) {
                return Ok(Some(P(npc)));
            }
        }
        Ok(None)
    }
}
