//! The skill-side item handlers in the live world (`world::skill_items`,
//! whose library has the JVM corpus `fixtures/skill-items`; this binding
//! has none): PickaxeRepairPlugin's and GraniteSplittingPlugin's
//! `UseWithHandler` registrations, reached through `UseWithHandler.run`'s
//! item-on-item pulse (super::use_with) and super::milking's
//! `use_handler_handle`.
//!
//! Joined: the canonical inventory (`freeSlots`, `remove`, `add`), the
//! packet dispatch's message and the synth sound.
use super::{
    super::host::Live,
    Ctx, Node, P,
    everyday::Everyday,
    woodcutting::{Bound, bind},
};
use crate::{
    definitions::item::Shared,
    world::{
        packet_handlers::use_with::{Event, HandlerData, ITEM_TYPE},
        skill_items::{Error, Host, Result, granite, pickaxe},
    },
};
use rs09_protocol::game::updates;

/// The plugins' handler ids in this world (`UseWithHandler.handle`,
/// super::milking's `use_handler_handle`).
pub const PICKAXE_REPAIR_HANDLER: usize = 60;
pub const GRANITE_HANDLER: usize = 61;

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

/// `skill_items::Host` over the live world, for one player.
pub(super) struct ItemHost<'a> {
    pub(super) live: &'a mut Live,
    pub(super) p: P,
}
impl ItemHost<'_> {
    fn node(&self) -> Node {
        Node::Player(self.p.0.clone())
    }
}
impl Host for ItemHost<'_> {
    fn free_slots(&mut self) -> Result<i32> {
        Ok(self
            .live
            .inner
            .canonical(&self.p)
            .player
            .inventory()
            .free_slots())
    }
    fn remove(&mut self, id: i32, amount: i32) -> Result<bool> {
        let node = self.node();
        let mut everyday = Everyday(Ctx(self.live));
        let item = everyday.native(id, amount);
        let removed = everyday.remove_from_inventory(&node, &item);
        self.live.inner.drain(&self.p);
        removed.map_err(fail)
    }
    fn add(&mut self, id: i32, amount: i32) -> Result<bool> {
        let node = self.node();
        let added = Everyday(Ctx(self.live)).add_to_inventory(&node, id, amount);
        self.live.inner.drain(&self.p);
        added.map_err(fail)
    }
    fn message(&mut self, text: &str) -> Result<()> {
        self.live.inner.message(&self.p, text).map_err(fail)
    }
    fn send_message(&mut self, text: &str) -> Result<()> {
        // `Player.sendMessage`: the packet dispatch's.
        self.live.inner.message(&self.p, text).map_err(fail)
    }
    fn play_audio(&mut self, id: i32) -> Result<()> {
        // `playAudio(player, id)`: the synth sound, once, no delay.
        self.live
            .inner
            .queue_native(&self.p, updates::synth_sound(id, 1, 0));
        Ok(())
    }
}

impl Live {
    /// `PickaxeRepairPlugin.newInstance(null)` and
    /// `GraniteSplittingPlugin.newInstance(null)`, each if the class scan
    /// names it, in the scan's order.
    pub fn install_skill_items(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.initializable");
        let plugins: [(&str, &str, &[i32], &[i32], usize); 2] = [
            (
                granite::CLASS,
                "GraniteSplittingPlugin",
                &granite::ALLOWED,
                &granite::KEYS,
                GRANITE_HANDLER,
            ),
            (
                pickaxe::CLASS,
                "PickaxeRepairPlugin",
                &pickaxe::ALLOWED,
                &[pickaxe::HANDLE],
                PICKAXE_REPAIR_HANDLER,
            ),
        ];
        let mut ordered: Vec<_> = plugins
            .into_iter()
            .filter_map(|p| scanned.iter().position(|c| *c == p.0).map(|at| (at, p)))
            .collect();
        ordered.sort_by_key(|(at, _)| *at);
        for (_, (_, name, allowed, keys, handler)) in ordered {
            let handler = Shared::new(HandlerData {
                name: name.into(),
                allowed_nodes: Some(allowed.to_vec()),
                dynamic: false,
                handler,
            });
            for key in keys {
                self.item_actions
                    .use_handlers
                    .add_handler(*key, ITEM_TYPE, &handler);
            }
        }
        Ok(())
    }

    /// `handle(event)` of one of the plugins.
    pub fn skill_item_handle(
        &mut self,
        handler: usize,
        player: &P,
        event: &Event<Node>,
    ) -> Bound<bool> {
        // `event.used` / `event.getUsedItem()`: an item, the handlers are
        // keyed by ITEM_TYPE.
        let Node::Item(used) = &event.used else {
            return Err(bind(Error::Null));
        };
        let (id, amount) = {
            let used = used.read();
            (used.id(), used.amount())
        };
        let mut host = ItemHost {
            live: self,
            p: player.clone(),
        };
        let result = match handler {
            PICKAXE_REPAIR_HANDLER => pickaxe::handle(&mut host, id, amount),
            _ => granite::handle(&mut host, id),
        };
        self.inner.drain(player);
        result.map_err(bind)
    }
}
