//! The live world's answers to `world::content::lumbridge::woodsman_tutor_dialogue::Host`
//! (content/region/misthalin/lumbridge/dialogue/WoodsmanTutorDialogue.java),
//! all from the canonical player: `Skills.getLevel` through the combat
//! host's level read (the assist rule included), `getMasteredSkills` from
//! the profile's skills, and the inventory's `freeSlots`, `contains`,
//! `remove(item)` and `add(item)` on the native container (`add` is the
//! virtual two-argument add, as the original's `Container.add(Item)`).
//! The live binding has no corpus of its own.
use super::super::{P, host::Live, now_millis};
use crate::{
    inventory::item::Handle as ItemHandle,
    world::{
        content::lumbridge::woodsman_tutor_dialogue,
        dialogue::{Error, NodeHandle, Result},
    },
};

fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

impl Live {
    /// A player of this world, or the ClassCastException of a node that is
    /// not one.
    fn woodsman_player(&self, player: &NodeHandle) -> Result<P> {
        if self.inner.players.contains_key(&player.node) {
            Ok(P(player.clone()))
        } else {
            Err(Error::Cast)
        }
    }
}

impl woodsman_tutor_dialogue::Host for Live {
    fn skill_level(&mut self, player: &NodeHandle, skill: i32) -> Result<i32> {
        let p = self.woodsman_player(player)?;
        crate::world::combat_swing::Host::level(self, &p, skill).map_err(bind)
    }
    fn mastered_skills(&mut self, player: &NodeHandle) -> Result<i32> {
        let p = self.woodsman_player(player)?;
        self.inner
            .with_profile(&p, |profile| profile.skills.mastered_skills())
            .map_err(bind)
    }
    fn free_slots(&mut self, player: &NodeHandle) -> Result<i32> {
        let p = self.woodsman_player(player)?;
        Ok(self.inner.canonical(&p).player.inventory().free_slots())
    }
    fn inventory_contains(&mut self, player: &NodeHandle, id: i32, amount: i32) -> Result<bool> {
        let p = self.woodsman_player(player)?;
        Ok(self
            .inner
            .canonical(&p)
            .player
            .inventory()
            .contains(id, amount))
    }
    fn inventory_remove(&mut self, player: &NodeHandle, item: &ItemHandle) -> Result<bool> {
        let p = self.woodsman_player(player)?;
        self.remove_from_inventory(&p, item).map_err(bind)
    }
    fn inventory_add(&mut self, player: &NodeHandle, item: &ItemHandle) -> Result<bool> {
        let p = self.woodsman_player(player)?;
        let owner = self.inner.canonical(&p).player.clone();
        let inner = &mut self.inner;
        let result = owner.apply(
            &mut inner.state,
            &mut inner.frames,
            now_millis,
            |inventory, defs, ctx| inventory.add_two(Some(item), true, defs, ctx),
        );
        inner.drain(&p);
        result.map_err(bind)
    }
}
