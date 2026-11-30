//! The live world's answers to `world::content::lumbridge::tutors::Host`, the
//! calls the Lumbridge combat tutors make outside the dialogue library:
//! the player's canonical inventory, bank and equipment (through their
//! InventoryListeners, as an add in the original sends its container
//! update), the static level of the canonical skills, the saved
//! GlobalData.tutorClaim, the wall clock, and the ground item manager.
//! Skillcape.purchase is refused by name: no skillcape content is ported.
use super::super::{
    P,
    host::Live,
    items::{Ctx, Node},
};
use crate::{
    definitions::item::Shared,
    inventory::item::{Handle as ItemHandle, Item},
    world::{
        content::lumbridge::tutors::{self, Container},
        dialogue::{self as d, NodeHandle},
        doors::Location,
        packet_handlers::Container as Held,
    },
};

fn bind(e: impl std::fmt::Debug) -> d::Error {
    d::Error::Binding(format!("{e:?}"))
}

impl Live {
    fn tutor_player(&self, player: &NodeHandle) -> d::Result<P> {
        if self.inner.players.contains_key(&player.node) {
            Ok(P(player.clone()))
        } else {
            Err(d::Error::Cast)
        }
    }
    fn tutor_container<T>(
        &mut self,
        player: &NodeHandle,
        container: Container,
        f: impl FnOnce(
            &mut crate::inventory::container::Container,
            &crate::definitions::item::Registry,
            &mut crate::inventory::player_binding::Context<
                '_,
                '_,
                crate::player::owned::Services<'_>,
            >,
        ) -> crate::inventory::Result<T>,
    ) -> d::Result<T> {
        self.tutor_player(player)?;
        let held = match container {
            Container::Inventory => Held::Inventory,
            Container::Bank => Held::Bank,
            Container::Equipment => Held::Equipment,
        };
        Ctx(self)
            .with_container(&Node::Player(player.clone()), held, f)
            .map_err(bind)
    }
}

impl tutors::Host for Live {
    fn constant_item(&mut self, id: i32, amount: i32) -> d::Result<ItemHandle> {
        // new Item(id, amount): charge 1000.
        Ok(Shared::new(Item::new(id, amount, 1000, &self.inner.items)))
    }
    fn contains_item(
        &mut self,
        player: &NodeHandle,
        container: Container,
        item: &ItemHandle,
    ) -> d::Result<bool> {
        self.tutor_container(player, container, |c, _, _| c.contains_item(Some(item)))
    }
    fn add_item(
        &mut self,
        player: &NodeHandle,
        container: Container,
        item: &ItemHandle,
    ) -> d::Result<bool> {
        // Container.add(item): add(item, true, -1).
        self.tutor_container(player, container, |c, defs, ctx| {
            c.add(Some(item), true, -1, defs, ctx)
        })
    }
    fn free_slots(&mut self, player: &NodeHandle, container: Container) -> d::Result<i32> {
        self.tutor_container(player, container, |c, _, _| Ok(c.free_slots()))
    }
    fn static_level(&mut self, player: &NodeHandle, skill: i32) -> d::Result<i32> {
        let p = self.tutor_player(player)?;
        self.inner
            .with_profile(&p, |profile| {
                usize::try_from(skill)
                    .ok()
                    .and_then(|slot| profile.skills.static_levels.get(slot).copied())
            })
            .map_err(bind)?
            .ok_or(d::Error::Index)
    }
    fn skill_level(&mut self, player: &NodeHandle, skill: i32) -> d::Result<i32> {
        let p = self.tutor_player(player)?;
        crate::world::combat_swing::Host::level(self, &p, skill).map_err(bind)
    }
    fn mastered_skills(&mut self, player: &NodeHandle) -> d::Result<i32> {
        let p = self.tutor_player(player)?;
        self.inner
            .with_profile(&p, |profile| profile.skills.mastered_skills())
            .map_err(bind)
    }
    fn inventory_contains(&mut self, player: &NodeHandle, id: i32, amount: i32) -> d::Result<bool> {
        let p = self.tutor_player(player)?;
        Ok(self
            .inner
            .canonical(&p)
            .player
            .inventory()
            .contains(id, amount))
    }
    fn inventory_remove(&mut self, player: &NodeHandle, item: &ItemHandle) -> d::Result<bool> {
        let p = self.tutor_player(player)?;
        self.remove_from_inventory(&p, item).map_err(bind)
    }
    fn skillcape_purchase(&mut self, _: &NodeHandle, _: i32) -> d::Result<bool> {
        Err(crate::world::content::refused(
            "Skillcape.purchase (skillcape content)",
        ))
    }
    fn tutor_claim(&mut self, player: &NodeHandle) -> d::Result<i64> {
        let p = self.tutor_player(player)?;
        self.inner
            .with_profile(&p, |profile| profile.saved.global.tutor_claim)
            .map_err(bind)
    }
    fn set_tutor_claim(&mut self, player: &NodeHandle, value: i64) -> d::Result<()> {
        let p = self.tutor_player(player)?;
        self.inner
            .with_profile(&p, |profile| profile.saved.global.tutor_claim = value)
            .map_err(bind)
    }
    fn current_time_millis(&mut self) -> d::Result<i64> {
        Ok(super::super::now_millis())
    }
    fn transform(&mut self, location: &Location, dx: i32, dy: i32, dz: i32) -> Location {
        let [x, y, z] = location.coordinates();
        Location::new(x + dx, y + dy, z + dz)
    }
    type GroundItem = crate::world::ground_item::Handle;
    fn ground_item(
        &mut self,
        id: i32,
        location: &Location,
        player: Option<&NodeHandle>,
    ) -> d::Result<Option<Self::GroundItem>> {
        let [x, y, z] = location.coordinates();
        let player = player.cloned();
        super::super::ground_items::World::with(self, |w| {
            crate::world::ground_manager::get(w, id, Some(Location::new(x, y, z)), player)
        })
        .map_err(bind)
    }
    fn dropped_by(&mut self, item: &Self::GroundItem, player: &NodeHandle) -> d::Result<bool> {
        let player = player.clone();
        super::super::ground_items::World::with(self, |w| {
            crate::world::ground_item::dropped_by(w, item, &player)
        })
        .map_err(bind)
    }
    fn put_npc_option_handler(
        &mut self,
        npc: i32,
        key: &str,
        class: &'static str,
    ) -> d::Result<()> {
        self.put_content_npc_handler(npc, key, class);
        Ok(())
    }
    fn dropper_is(
        &mut self,
        item: &Self::GroundItem,
        player: &NodeHandle,
    ) -> d::Result<Option<bool>> {
        // `getDropper() == player`: the stored player object, compared by
        // reference (the same canonical node).
        Ok(item.read().dropper.as_ref().map(|d| d.node == player.node))
    }
}
