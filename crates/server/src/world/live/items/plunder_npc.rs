//! Pyramid Plunder's attackers in the live world: `world::plunder_npc`
//! (PyramidPlunderNPC, PyramidPlunderMummyNPC, PyramidPlunderSwarmNPC) over
//! the live NPCs, spawned by the sarcophagus and the grand gold chest
//! (`pyramid_plunder::Host::spawn_attacker`).
//!
//! - The NPC is a transient runtime NPC (`npc_new_transient`) made at the
//!   player's location; `location = getSpawnLocation(...)` writes its field
//!   before `NPC.init()` (`npc_init_base`). `RegionManager.getSpawnLocation`
//!   and `startFollowing()`'s `MovementPulse(this, player, DUMB)` (whose
//!   `pulse()` answers false) are the familiars' ports of the same calls.
//! - Its `handleTickActions` runs in place of NPC's
//!   ([`Live::plunder_npc_tick`] from `npc_tick_of`; the kernel's behaviour
//!   query answers false for it, `Walk::plunder_attackers`).
//! - `isAttackable` and `isIgnoreMultiBoundaries` are joined to the combat
//!   and zone hosts; `onRegionInactivity` runs NPC's in the walking kernel,
//!   then the deferred `clear()` ([`Live::plunder_npc_inactive`]).
use super::super::host::Live;
use super::P;
use crate::world::player_walk::Node;
use crate::world::{
    action_locks,
    combat_swing::CombatStyle,
    doors::Location,
    plunder_npc::{self as pn, Attacker, Error, Kind, Loc, Result},
};
use std::collections::HashMap;

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

/// The attackers alive in the world, by NPC node.
#[derive(Default)]
pub struct AttackerWorld {
    pub attackers: HashMap<Node, Attacker<P>>,
}

/// `plunder_npc::Host` over the live world.
pub struct Attackers<'a> {
    pub live: &'a mut Live,
}

impl pn::Host for Attackers<'_> {
    type P = P;
    type N = P;
    type Style = Option<CombatStyle>;
    fn ticks(&mut self) -> Result<i32> {
        Ok(self.live.inner.ticks)
    }
    fn spawn_location(&mut self, player: &P, npc: &P) -> Result<Option<Loc>> {
        self.live.familiar_spawn_location(player, npc).map_err(fail)
    }
    fn set_location(&mut self, npc: &P, at: Option<Loc>) -> Result<()> {
        let location = at.map(|[x, y, z]| Location::new(x, y, z));
        self.live.npc_set_location_field(npc.node(), location);
        Ok(())
    }
    fn npc_location(&mut self, npc: &P) -> Result<Option<Loc>> {
        Ok(self
            .live
            .inner
            .state
            .node_location(npc.node())
            .map_err(fail)?
            .map(|l| l.coordinates()))
    }
    fn player_location(&mut self, p: &P) -> Result<Loc> {
        self.npc_location(p)?.ok_or(Error::Null)
    }
    fn init_super(&mut self, npc: &P) -> Result<()> {
        self.live.npc_init_base(npc.node()).map_err(fail)
    }
    fn clear(&mut self, npc: &P) -> Result<()> {
        let node = npc.node();
        self.live.round.plunder.attackers.attackers.remove(&node);
        self.live.walk.plunder_attackers.retain(|n| *n != node);
        self.live.walk.familiar_follows.retain(|(_, n)| *n != node);
        self.live.npc_clear(&npc.0).map_err(fail)
    }
    fn follow(&mut self, npc: &P, p: &P) -> Result<()> {
        self.live.familiar_follow(npc, Some(p)).map_err(fail)
    }
    fn face(&mut self, npc: &P, p: &P) -> Result<()> {
        self.live.entity_face(npc, Some(p)).map_err(fail)
    }
    fn set_respawn(&mut self, npc: &P, value: bool) -> Result<()> {
        self.live.inner.set_attribute(
            npc.node(),
            "npc:no-respawn",
            super::super::combat::Attr::Bool(!value),
        );
        Ok(())
    }
    fn combat_attack(&mut self, npc: &P, p: &P) -> Result<()> {
        self.live.combat_attack(npc, p).map_err(fail)
    }
    fn attack(&mut self, npc: &P, p: &P) -> Result<()> {
        // Entity.attack(node): getProperties().getCombatPulse().attack(node).
        self.live.combat_attack(npc, p).map_err(fail)
    }
    fn is_attacking(&mut self, npc: &P) -> Result<bool> {
        crate::world::npc_behaviour::Host::is_attacking(self.live, npc).map_err(fail)
    }
    fn send_chat(&mut self, npc: &P, text: &str) -> Result<()> {
        self.live
            .npc_chat(npc.node(), text.to_owned())
            .map(|_| ())
            .map_err(fail)
    }
    fn movement_locked(&mut self, npc: &P) -> Result<bool> {
        let locks = self.live.inner.state.locks(&npc.0).map_err(fail)?;
        let state = &mut self.live.inner.state;
        locks
            .is_kind_locked(
                action_locks::Kind::Movement,
                state,
                &mut action_locks::Clock,
            )
            .map_err(fail)
    }
    fn dialogue_player(&mut self, npc: &P) -> Result<Option<P>> {
        let row = self
            .live
            .inner
            .npcs
            .rows
            .get(&npc.node())
            .ok_or(Error::Null)?;
        let dialogue = row.brain.fields.read().dialogue;
        match dialogue {
            None => Ok(None),
            Some(node) => self
                .live
                .inner
                .state
                .retain_node(node)
                .map(|h| Some(P(h)))
                .map_err(fail),
        }
    }
    fn clear_dialogue_player(&mut self, npc: &P) -> Result<()> {
        if let Some(row) = self.live.inner.npcs.rows.get(&npc.node()) {
            row.brain.fields.write().dialogue = None;
        }
        Ok(())
    }
    fn player_active(&mut self, p: &P) -> Result<bool> {
        Ok(self.live.inner.node_active(p.node()))
    }
    fn has_chatbox(&mut self, p: &P) -> Result<bool> {
        let manager = self.live.inner.canonical(p).player.manager();
        Ok(crate::world::interfaces::has_chatbox(&manager))
    }
    fn has_pulse_running(&mut self, npc: &P) -> Result<bool> {
        let n = npc.node();
        self.live
            .with_walk(|world| world.manager_running(n))
            .map_err(fail)
    }
    fn random(&mut self, bound: i32) -> Result<i32> {
        // RandomFunction.random(maxValue): 0 for a bound <= 0, else
        // RANDOM.nextInt(maxValue).
        if bound <= 0 {
            return Ok(0);
        }
        Ok(crate::world::drop_tables::random::Source::next_int(
            &mut self.live.inner.generators,
            bound,
        ))
    }
    fn send_message(&mut self, p: &P, text: &str) -> Result<()> {
        let node = super::Node::Player(p.0.clone());
        let sent = super::everyday::Everyday(super::Ctx(self.live)).message(&node, text);
        self.live.inner.drain(p);
        sent.map_err(fail)
    }
    fn super_attackable(
        &mut self,
        npc: &P,
        entity: &P,
        style: Option<CombatStyle>,
        message: bool,
    ) -> Result<bool> {
        crate::world::npc_behaviour::combat::is_attackable(self.live, npc, entity, style, message)
            .map_err(fail)
    }
    fn super_region_inactivity(&mut self, _: &P) -> Result<()> {
        // NPC.onRegionInactivity ran in the walking kernel before this
        // deferred call (Live::plunder_npc_inactive).
        Ok(())
    }
    fn as_player(&mut self, entity: &P) -> Result<Option<P>> {
        Ok(self
            .live
            .inner
            .is_player_node(entity.node())
            .then(|| entity.clone()))
    }
    fn same(&self, a: &P, b: &P) -> bool {
        a.node() == b.node()
    }
}

impl Live {
    /// `new PyramidPlunder{Mummy,Swarm}NPC(player.location, player)`,
    /// `isRespawn = false`, `init()`, `attack(player)`.
    pub fn plunder_npc_spawn(&mut self, kind: Kind, player: &P) -> Result<()> {
        let at = self
            .inner
            .state
            .node_location(player.node())
            .map_err(fail)?
            .ok_or(Error::Null)?;
        let npc = self
            .npc_new_transient(kind.id(), Some(at), None)
            .map(P)
            .map_err(fail)?;
        let node = npc.node();
        let a = pn::construct(&mut Attackers { live: self }, kind, player.clone())?;
        self.round
            .plunder
            .attackers
            .attackers
            .insert(node, a.clone());
        self.walk.plunder_attackers.push(node);
        let mut host = Attackers { live: self };
        let result = (|| {
            pn::Host::set_respawn(&mut host, &npc, false)?;
            pn::init(&mut host, &npc, &a)?;
            pn::Host::attack(&mut host, &npc, &a.player)
        })();
        self.inner.drain(player);
        self.drain_all();
        result
    }

    fn plunder_attacker(&self, node: Node) -> Option<Attacker<P>> {
        self.round.plunder.attackers.attackers.get(&node).cloned()
    }

    /// Whether `npc` is one of Pyramid Plunder's attackers.
    pub fn plunder_is_npc(&self, npc: Node) -> bool {
        self.round.plunder.attackers.attackers.contains_key(&npc)
    }

    /// The attacker's `handleTickActions` in place of NPC's.
    pub fn plunder_npc_tick(&mut self, npc: &P) -> Option<crate::world::npc::Result<()>> {
        let a = self.plunder_attacker(npc.node())?;
        let result = pn::tick(&mut Attackers { live: self }, npc, &a);
        self.drain_all();
        Some(
            result.map_err(|e| {
                crate::world::npc::Error::Binding(format!("{}: {e:?}", a.kind.class()))
            }),
        )
    }

    /// The attacker's `isAttackable(entity, style, message)`.
    pub fn plunder_npc_attackable(
        &mut self,
        npc: &P,
        attacker: &P,
        style: Option<CombatStyle>,
        message: bool,
    ) -> Option<std::result::Result<bool, String>> {
        let a = self.plunder_attacker(npc.node())?;
        let answer = pn::attackable(
            &mut Attackers { live: self },
            npc,
            &a,
            attacker,
            style,
            message,
        );
        if self.inner.is_player_node(attacker.node()) {
            self.inner.drain(attacker);
        }
        Some(answer.map_err(|e| format!("{}.isAttackable: {e:?}", a.kind.class())))
    }

    /// The attacker's `isIgnoreMultiBoundaries(victim)`.
    pub fn plunder_npc_ignore_multi(
        &mut self,
        npc: &P,
        victim: &P,
    ) -> Option<std::result::Result<bool, String>> {
        let a = self.plunder_attacker(npc.node())?;
        let answer = pn::ignore_multi(&mut Attackers { live: self }, &a, victim);
        Some(answer.map_err(|e| format!("{}.isIgnoreMultiBoundaries: {e:?}", a.kind.class())))
    }

    /// The attacker's `onRegionInactivity()` after NPC's (run in the
    /// walking kernel): `clear()`.
    pub fn plunder_npc_inactive(&mut self, node: Node) -> std::result::Result<(), String> {
        let Some(a) = self.plunder_attacker(node) else {
            return Ok(());
        };
        let npc = self
            .inner
            .state
            .retain_node(node)
            .map(P)
            .map_err(|e| format!("{e:?}"))?;
        let result = pn::region_inactivity(&mut Attackers { live: self }, &npc);
        self.drain_all();
        result.map_err(|e| format!("{}.onRegionInactivity: {e:?}", a.kind.class()))
    }

    /// Forgets an attacker that died (NPC's death clears it; no respawn).
    pub fn plunder_npc_forget(&mut self, node: Node) {
        self.round.plunder.attackers.attackers.remove(&node);
        self.walk.plunder_attackers.retain(|n| *n != node);
    }
}
