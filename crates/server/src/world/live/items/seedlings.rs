//! SeedlingListener in the live world (`world::farming::seedlings`, corpus
//! `fixtures/farming`): its two `onUseWith(IntType.ITEM, ...)` lambdas
//! (registered at boot in the class scan's order, super::everyday), a tree
//! seed on a plant pot and a seedling on a watering can, over
//! [`Farm`]; the SeedlingGrowth they start is super::super::farming's.
//! [`Garden`] answers SeedlingGrowth's run: `inventory.get(Item(id))` (the
//! first slot holding the id), `inventory.replace(sapling, slot)` with its
//! listeners, and the bank's `get`, `remove` and `add`.
use super::{
    super::{P, farming::LiveFarm, host::Live},
    Ctx, Node,
    everyday::Everyday,
    farming::Farm,
};
use crate::world::{
    farming::{
        Error, Host, Result,
        seedlings::{self, Garden, Nursery},
    },
    packet_handlers::Container as Held,
};

/// One of SeedlingListener's `onUseWith` lambdas: 0 `addSeedToPot`, 1
/// `waterSeedling`.
#[derive(Clone, Copy, Debug)]
pub struct SeedUse(pub usize);
impl crate::world::component_objects::NativeObject for SeedUse {}

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

impl Nursery for Farm<'_, '_> {
    fn add_seedling(&mut self, watered: i32) -> Result<()> {
        let p = self.farm.p.clone();
        self.farm.live.with_seedlings(&p, |s, h| {
            let now = h.now()?;
            s.add_seedling(now, watered);
            Ok(())
        })
    }
}

impl LiveFarm<'_> {
    fn native(&mut self, id: i32, amount: i32) -> crate::inventory::item::Handle {
        Everyday(Ctx(self.live)).native(id, amount)
    }
}

impl Garden for LiveFarm<'_> {
    fn inventory_slot(&mut self, id: i32) -> Result<Option<i32>> {
        let item = self.native(id, 1);
        let player = &self.live.inner.canonical(&self.p).player;
        let found = player.inventory().get_by_item(Some(&item)).map_err(fail)?;
        Ok(found.map(|i| i.read().index))
    }
    fn inventory_replace(&mut self, id: i32, slot: i32) -> Result<()> {
        let item = self.native(id, 1);
        let node = Node::Player(self.p.0.clone());
        Ctx(self.live)
            .with_container(&node, Held::Inventory, |c, defs, ctx| {
                c.replace(Some(&item), slot, true, defs, ctx)
            })
            .map_err(fail)?;
        Ok(())
    }
    fn bank_holds(&mut self, id: i32) -> Result<bool> {
        let item = self.native(id, 1);
        let player = &self.live.inner.canonical(&self.p).player;
        let found = player
            .bank()
            .container()
            .get_by_item(Some(&item))
            .map_err(fail)?;
        Ok(found.is_some())
    }
    fn bank_remove(&mut self, id: i32, amount: i32) -> Result<bool> {
        let item = self.native(id, amount);
        let node = Node::Player(self.p.0.clone());
        Ctx(self.live)
            .with_container(&node, Held::Bank, |c, defs, ctx| {
                c.remove(Some(&item), None, true, defs, ctx)
            })
            .map_err(fail)
    }
    fn bank_add(&mut self, id: i32) -> Result<bool> {
        let item = self.native(id, 1);
        let node = Node::Player(self.p.0.clone());
        Ctx(self.live)
            .with_container(&node, Held::Bank, |c, defs, ctx| {
                c.add(Some(&item), true, -1, defs, ctx)
            })
            .map_err(fail)
    }
}

impl Live {
    /// A SeedlingListener lambda: `used` and `with` inventory items.
    pub fn seed_use(
        &mut self,
        which: SeedUse,
        player: &Node,
        used: &Node,
        with: &Node,
    ) -> Result<bool> {
        let (Node::Player(player), Node::Item(used), Node::Item(with)) = (player, used, with)
        else {
            return Err(Error::Cast);
        };
        let p = P(player.clone());
        let item = |i: &crate::inventory::item::Handle| {
            let i = i.read();
            (i.id(), i.amount())
        };
        let (used, with) = (item(used), item(with));
        self.with_farm_host(&p, |h| match which.0 {
            0 => seedlings::add_seed_to_pot(h, used, with),
            _ => seedlings::water_seedling(h, used, with),
        })
    }
}
