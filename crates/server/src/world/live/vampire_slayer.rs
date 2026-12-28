//! Vampire Slayer's live state (docs/vampire-slayer.md): VampireSlayerPlugin's
//! answers (`world::content::draynor::vampire_slayer_plugin::Host`) and what
//! the Count Draynor it makes keeps.
//!
//! - The player's "count" attribute (the Count Draynor last made for them)
//!   and the NPC's "player" attribute are kept by node here: the live
//!   attribute store holds no NPC values. A player's logout drops its
//!   "count" and clears the Count made for it
//!   ([`Live::vampire_slayer_logout`]); a Count that has left the world
//!   (killed or cleared) loses its "player" ([`Live::vampire_slayer_reclaim`]),
//!   so no departed player stays reachable through it.
//! - `npc.setRespawn(false)` is the start-up's no-respawn attribute, as
//!   KoscheiNPC's is (world/live/fremennik_trials.rs).
use super::{P, host::Live, subclasses::Classes};
use crate::world::{
    content::draynor::vampire_slayer_plugin as vsp,
    dialogue::{Error, NodeHandle, Result},
    npc_classes::classes as nc_classes,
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
    /// A player left the world: its "count" goes, and so does the "player"
    /// of each Count Draynor made for it (a retaining handle of the departed
    /// player). Its Count, still in the world, is cleared as its tick would
    /// clear it with its player gone (DesertTreasure's bosses go the same
    /// way, `desert_treasure_logout`).
    pub fn vampire_slayer_logout(&mut self, node: Node) {
        let world = &mut self.content.vampire_slayer;
        let count = world.count.remove(&node);
        world.owner.retain(|_, player| player.node() != node);
        if let Some(npc) = count
            && self
                .inner
                .npcs
                .rows
                .get(&npc.node())
                .is_some_and(|row| row.active)
        {
            let _ = self.npc_clear(&npc.0);
        }
    }
    /// The "player" of each Count Draynor that has left the world (killed,
    /// or cleared by its tick or a logout) goes: nothing reads it again, and
    /// the handle would keep its player's state. Runs each tick before the
    /// transient NPCs are reclaimed, so a reused node never finds an old
    /// entry.
    pub fn vampire_slayer_reclaim(&mut self) {
        let npcs = &self.inner.npcs.rows;
        self.content
            .vampire_slayer
            .owner
            .retain(|npc, _| npcs.get(npc).is_some_and(|row| row.active));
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

/// VampireSlayerNPC's `isAttackable` and `checkImpact`
/// (`world::npc_classes::classes::is_attackable`, `check_impact`) as the
/// NPC's runtime class in the combat kernel.
pub struct VampireClass;
fn class_error(e: crate::world::npc_classes::Error) -> crate::world::npc_behaviour::Error {
    crate::world::npc_behaviour::Error::Binding(format!("{e:?}"))
}
impl crate::world::npc_behaviour::NpcClass<Live> for VampireClass {
    fn is_attackable(
        &self,
        h: &mut Live,
        npc: &P,
        attacker: &P,
        style: Option<crate::world::combat_swing::CombatStyle>,
        message: bool,
    ) -> crate::world::npc_behaviour::Result<bool> {
        match nc_classes::is_attackable(&mut Classes::new(h), npc, Some(attacker))
            .map_err(class_error)?
        {
            Some(answer) => Ok(answer),
            None => crate::world::npc_behaviour::combat::npc_is_attackable(
                h, npc, attacker, style, message,
            ),
        }
    }
    fn check_impact(
        &self,
        h: &mut Live,
        npc: &P,
        state: &mut crate::world::combat_swing::BattleState<Live>,
    ) -> crate::world::npc_behaviour::Result<()> {
        let attacker = state.entity.clone();
        let hits = [state.estimated_hit, state.secondary_hit];
        match nc_classes::check_impact(&mut Classes::new(h), npc, attacker.as_ref(), hits)
            .map_err(class_error)?
        {
            Some([estimated, secondary]) => {
                state.estimated_hit = estimated;
                state.secondary_hit = secondary;
                Ok(())
            }
            None => crate::world::npc_behaviour::combat::npc_check_impact(h, npc, state),
        }
    }
}
