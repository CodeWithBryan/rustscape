//! The live world's answers to
//! `world::content::misthalin::priest_in_peril_use_listener::Host`: the cell
//! door's Drezel. `NPC.create` is the registered class's construct without
//! `init` (as DruidicRitual's lesson makes Kaqemeex); the NPC never enters
//! the world, so its name, which nothing reads afterwards (the chathead is
//! drawn from the id), is not stored anywhere observable. It is constructed
//! transient, so its actor, rows and AI are reclaimed once the dialogue lets
//! go of it.
use super::super::{P, host::Live};
use crate::world::{
    content::misthalin::priest_in_peril_use_listener as pip,
    dialogue::{Error, Result},
    doors::Location,
};

impl pip::Host for Live {
    fn pip_npc_create(&mut self, id: i32, location: Option<Location>) -> Result<P> {
        self.npc_construct_transient(id, location, None)
            .map(P)
            .map_err(|e| Error::Binding(format!("NPC.create({id}): {e:?}")))
    }
    fn pip_npc_set_name(&mut self, _: &P, _: &str) -> Result<()> {
        // `npc.setName`: the field of an NPC that is never initialised nor
        // added to the world; no later read reaches it.
        Ok(())
    }
}
