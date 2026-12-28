//! The live world's answers to
//! `world::content::digsite::archaeological_expert_listener::Host`:
//! `replaceAll`'s `player.inventory.getSlot(item)` (the canonical
//! inventory's first slot of the id) and ContentAPI `replaceSlot` (the
//! content API's body over the canonical inventory).
use super::super::{
    host::Live,
    items::{Ctx, Node},
};
use super::content_api::Node as ApiNode;
use crate::{
    inventory::item::Handle as ItemHandle,
    world::{
        content::digsite::archaeological_expert_listener as ae,
        content_api as api,
        dialogue::{Error, NodeHandle, Result},
        packet_handlers::Container,
    },
};

impl ae::Host for Live {
    fn expert_inventory_slot(&mut self, player: &NodeHandle, item: &ItemHandle) -> Result<i32> {
        let node = Node::Player(player.clone());
        Ctx(self)
            .with_container(&node, Container::Inventory, |c, _, _| {
                Ok(c.slot(Some(item), false))
            })
            .map_err(|e| Error::Binding(format!("getSlot: {e:?}")))
    }
    fn expert_replace_slot(
        &mut self,
        player: &NodeHandle,
        slot: i32,
        item: &ItemHandle,
    ) -> Result<()> {
        let with = ApiNode::Item(item.clone());
        self.content_api_call(player, |h, p| {
            api::items::replace_slot(h, p, slot, &with, None, api::Container::Inventory).map(|_| ())
        })
    }
}
