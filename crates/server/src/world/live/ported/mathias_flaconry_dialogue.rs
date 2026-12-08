//! The live world's answers to `world::content::pisc::mathias_flaconry_dialogue::Host`
//! (content/region/kandarin/pisc/dialogue/MathiasFlaconryDialogue.java): the
//! equipment's add(item, fire, fromInventory) is EquipmentContainer's
//! (`live::equipment::add`, the item's inventory slot as the original's
//! `getSlot`), remove(item, fire) and update() are the player's container's.
use super::{super::host::Live, ItemHandle};
use crate::world::{
    content::{Container, pisc::mathias_flaconry_dialogue},
    dialogue::{self as d, NodeHandle, Result},
};

impl mathias_flaconry_dialogue::Host for Live {
    fn equipment_add(
        &mut self,
        player: &NodeHandle,
        item: &ItemHandle,
        fire: bool,
        from_inventory: bool,
    ) -> Result<bool> {
        let p = self.content_player(player)?;
        // add(item, fire, fromInventory): add(item, inventory.getSlot(item), ...).
        let slot = self
            .inner
            .canonical(&p)
            .player
            .inventory()
            .slot(Some(item), false);
        let added = super::super::equipment::add(self, &p, item, slot, fire, from_inventory)
            .map_err(|e| d::Error::Binding(format!("EquipmentContainer.add: {e:?}")));
        self.inner.drain(&p);
        added
    }
    fn container_remove_fire(
        &mut self,
        player: &NodeHandle,
        c: Container,
        item: &ItemHandle,
        fire: bool,
    ) -> Result<bool> {
        // Container.remove(item, fireListener) at the item's slot; the
        // equipment's listeners are the live equipment context's.
        if c == Container::Equipment {
            let p = self.content_player(player)?;
            return super::super::equipment::with(self, &p, |c, defs, ctx| {
                c.remove(Some(item), None, fire, defs, ctx)
            })
            .map_err(|e| d::Error::Binding(format!("EquipmentContainer.remove: {e:?}")));
        }
        self.content_container(player, c, |c, defs, ctx| {
            c.remove(Some(item), None, fire, defs, ctx)
        })
    }
    fn container_update(&mut self, player: &NodeHandle, c: Container) -> Result<()> {
        if c == Container::Equipment {
            let p = self.content_player(player)?;
            return super::super::equipment::with(self, &p, |c, defs, ctx| {
                c.update(None, defs, ctx)
            })
            .map_err(|e| d::Error::Binding(format!("EquipmentContainer.update: {e:?}")));
        }
        self.content_container(player, c, |c, defs, ctx| c.update(None, defs, ctx))
    }
}
