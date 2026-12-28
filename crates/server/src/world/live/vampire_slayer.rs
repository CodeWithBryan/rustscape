//! Vampire Slayer's live state (docs/vampire-slayer.md): VampireSlayerPlugin's
//! answers (`world::content::draynor::vampire_slayer_plugin::Host`) and what
//! the Count Draynor it makes keeps.
//!
//! - The player's "count" attribute (the Count Draynor last made for them)
//!   and the NPC's "player" attribute are kept by node here: the live
//!   attribute store holds no NPC values. A player's logout drops its
//!   "count" ([`Live::vampire_slayer_logout`]); the NPC's own tick clears
//!   it once its player is gone.
//! - `npc.setRespawn(false)` is the start-up's no-respawn attribute, as
//!   KoscheiNPC's is (world/live/fremennik_trials.rs).
use super::{P, host::Live};
use crate::world::{
    content::draynor::vampire_slayer_plugin as vsp,
    dialogue::{Error, NodeHandle, Result},
    player_walk::Node,
};
use std::collections::BTreeMap;

/// What the live world keeps for Vampire Slayer.
#[derive(Default)]
pub struct VampireWorld {
    /// Each player's "count" (by the player's node).
    pub count: BTreeMap<Node, P>,
    /// Each Count Draynor's "player" (by the NPC's node).
    pub owner: BTreeMap<Node, P>,
}

fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

impl Live {
    /// A player left the world: its "count" goes.
    pub fn vampire_slayer_logout(&mut self, node: Node) {
        self.content.vampire_slayer.count.remove(&node);
    }
    /// The "player" attribute of a Count Draynor this world made.
    pub fn vampire_owner(&self, npc: Node) -> Option<P> {
        self.content.vampire_slayer.owner.get(&npc).cloned()
    }
}

impl vsp::Host for Live {
    fn vs_count(&mut self, player: &NodeHandle) -> Result<Option<P>> {
        Ok(self.content.vampire_slayer.count.get(&player.node).cloned())
    }
    fn vs_set_count(&mut self, player: &NodeHandle, npc: &P) -> Result<()> {
        self.content
            .vampire_slayer
            .count
            .insert(player.node, npc.clone());
        Ok(())
    }
    fn vs_npc_active(&mut self, npc: &P) -> Result<bool> {
        Ok(self
            .inner
            .npcs
            .rows
            .get(&npc.node())
            .is_some_and(|row| row.active))
    }
    fn vs_npc_set_respawn(&mut self, npc: &P, respawn: bool) -> Result<()> {
        if respawn {
            self.inner.remove_attribute(npc.node(), "npc:no-respawn");
        } else {
            self.inner.set_attribute(
                npc.node(),
                "npc:no-respawn",
                super::combat::Attr::Bool(true),
            );
        }
        Ok(())
    }
    fn vs_npc_set_player(&mut self, npc: &P, player: &NodeHandle) -> Result<()> {
        self.content
            .vampire_slayer
            .owner
            .insert(npc.node(), P(player.clone()));
        Ok(())
    }
    fn vs_npc_init(&mut self, npc: &P) -> Result<()> {
        self.npc_init(npc.node()).map_err(bind)
    }
    fn vs_npc_attack(&mut self, npc: &P, player: &NodeHandle) -> Result<()> {
        self.combat_attack(npc, &P(player.clone())).map_err(bind)?;
        self.inner.drain(&P(player.clone()));
        Ok(())
    }
}
