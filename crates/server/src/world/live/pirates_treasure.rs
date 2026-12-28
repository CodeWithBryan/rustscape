//! Pirate's Treasure's live state (docs/pirates-treasure.md):
//! PiratesTreasurePlugin's answers
//! (`world::content::portsarim::pirates_treasure_plugin::Host`) and what the
//! gardener (GardenerNPC, 1217) its dig makes keeps.
//!
//! - The item handlers (the message's "read", the casket's "open") are
//!   [`ContentItemOption`]s in the item definitions' handlers, dispatched
//!   from the item option path (`items.rs`) to
//!   `content::item_option_handler`.
//! - The dig spots are DigSpadeHandler registrations of the everyday
//!   statics (`NoCallback::ContentDig`), run from the dig pulse through
//!   `content::dig_action`.
//! - The gardener's "target" (a Player) is kept by node here: the live
//!   attribute store holds no player values. A player's logout drops the
//!   gardeners it targets from the map; GardenerNPC's tick clears them.
//! - `npc.setRespawn(false)` is Vampire Slayer's no-respawn attribute.
use super::{P, host::Live};
use crate::world::{
    content::portsarim::pirates_treasure_plugin as ptp,
    dialogue::{Error, NodeHandle, Result},
    player_managers::hint_icons::{self, Target},
    player_walk::Node,
};
use std::collections::BTreeMap;

/// What the live world keeps for Pirate's Treasure.
#[derive(Default)]
pub struct PiratesWorld {
    /// Each gardener's "target" (by the NPC's node).
    pub target: BTreeMap<Node, P>,
}

/// PiratesTreasurePlugin's handler object in an item definition's handlers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContentItemOption(pub &'static str);
impl crate::definitions::option_handler::NativeOptionHandler for ContentItemOption {}

fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

impl Live {
    /// A player left the world: the gardeners it was the target of lose it.
    pub fn pirates_treasure_logout(&mut self, node: Node) {
        self.content
            .pirates_treasure
            .target
            .retain(|_, p| p.node() != node);
    }
    /// The "target" attribute of a gardener this world made.
    pub fn gardener_target(&self, npc: Node) -> Option<P> {
        self.content.pirates_treasure.target.get(&npc).cloned()
    }
    /// `handle(player, item, option)` of a [`ContentItemOption`] handler.
    pub fn content_item_option(
        &mut self,
        class: &str,
        player: &P,
        id: i32,
        option: &str,
    ) -> Result<bool> {
        let handler = crate::world::content::item_option_handler::<Live>(class)
            .ok_or_else(|| Error::Binding(format!("no item side of {class}")))?;
        let result = (handler.handle)(self, &player.0, id, option);
        self.inner.drain(player);
        result
    }
    /// A content DigAction's `run(player)` (`content::dig_action`).
    pub fn content_dig(&mut self, class: &str, player: &P) -> Result<()> {
        let run = crate::world::content::dig_action::<Live>(class)
            .ok_or_else(|| Error::Binding(format!("no dig action of {class}")))?;
        let result = run(self, &player.0);
        self.inner.drain(player);
        result
    }
}

impl ptp::Host for Live {
    fn pt_put_item_option_handler(
        &mut self,
        id: i32,
        key: &str,
        class: &'static str,
    ) -> Result<()> {
        let handler =
            crate::definitions::option_handler::Handler::new(class, ContentItemOption(class));
        self.inner.items.for_id(id).write().handlers.insert(
            key.to_owned(),
            crate::definitions::property::Property::OptionHandler(handler),
        );
        Ok(())
    }
    fn pt_register_dig(&mut self, at: [i32; 3], class: &'static str) -> Result<bool> {
        self.register_content_dig(at, class).map_err(Error::Binding)
    }
    fn pt_gardener_attack(&mut self, player: &NodeHandle) -> Result<bool> {
        let p = P(player.clone());
        self.inner
            .with_profile(&p, |profile| profile.saved.quest.gardener_attack)
            .map_err(bind)
    }
    fn pt_npc_set_target(&mut self, npc: &P, player: &NodeHandle) -> Result<()> {
        self.content
            .pirates_treasure
            .target
            .insert(npc.node(), P(player.clone()));
        Ok(())
    }
    fn pt_npc_init(&mut self, npc: &P) -> Result<()> {
        self.npc_init(npc.node()).map_err(bind)
    }
    fn pt_npc_attack(&mut self, npc: &P, player: &NodeHandle) -> Result<()> {
        self.combat_attack(npc, &P(player.clone())).map_err(bind)?;
        self.inner.drain(&P(player.clone()));
        Ok(())
    }
    fn pt_open_message(&mut self, player: &NodeHandle) -> Result<()> {
        crate::world::player_death::Host::open_component(self, player, ptp::MESSAGE_COMPONENT)
            .map_err(bind)
    }
    fn pt_hint_icon(&mut self, player: &NodeHandle, npc: &P) -> Result<i32> {
        let p = P(player.clone());
        hint_icons::register(self, &p, Some(&Target::Entity(npc.0.clone()))).map_err(bind)
    }
}
