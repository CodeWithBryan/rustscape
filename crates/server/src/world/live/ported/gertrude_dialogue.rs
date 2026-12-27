//! The live world's answers to `world::content::varrock::gertrude_dialogue::Host`
//! (content/region/misthalin/varrock/dialogue/GertrudeDialogue.java): the
//! player's FamiliarManager and Gertrude facing the player.
use super::super::{P, combat::masks::FaceTarget, host::Live};
use crate::world::{
    content::varrock::gertrude_dialogue::{self, Follower},
    dialogue::{Error, NodeHandle, Result},
    familiars::Item,
};

fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

impl gertrude_dialogue::Host for Live {
    fn has_familiar(&mut self, player: &NodeHandle) -> Result<bool> {
        Ok(self.has_familiar_of(player.node))
    }
    fn has_pet(&mut self, player: &NodeHandle) -> Result<bool> {
        Ok(self
            .inner
            .familiars
            .managers
            .get(&player.node)
            .is_some_and(|m| m.has_pet()))
    }
    fn get_familiar(&mut self, player: &NodeHandle) -> Result<Follower> {
        Ok(match self.familiar_of_player(player.node) {
            None => Follower::None,
            Some(f) if f.is_pet() => Follower::Pet,
            Some(_) => Follower::Familiar,
        })
    }
    fn pet_item_id(&mut self, player: &NodeHandle) -> Result<i32> {
        let familiar = self.familiar_of_player(player.node).ok_or(Error::Null)?;
        familiar.pet_item_id().map_err(bind)
    }
    fn summon(
        &mut self,
        player: &NodeHandle,
        item: i32,
        pet: bool,
        delete_item: bool,
    ) -> Result<()> {
        self.summon_dropped(&P(player.clone()), Item::one(item), pet, delete_item)
            .map_err(bind)
    }
    fn npc_face(&mut self, npc: &P, entity: &NodeHandle) -> Result<()> {
        self.npc_face(npc.node(), Some(FaceTarget::Player(entity.clone())))
            .map(|_| ())
            .map_err(bind)
    }
}
