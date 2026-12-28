//! SheepBehavior's "shear" option in the live world (`world::creatures::sheep`,
//! replayed against the equipment-registers oracle): the catch-all NPC
//! option registered by `defineListeners`, the shearing (three draws in
//! four), the sheared sheep's 80-tick re-transform pulse and the penguin
//! sheep that marks Sheep Shearer's `is-penguin-sheep-sheared`.
//!
//! The library's calls are `creatures::Host` methods of the live world
//! (super::milking); the ones only sheep reach are answered here. The
//! re-transform pulse runs from [`Live::sheep_pulses`] each tick, not on the
//! world pulser; its sheep is its only check. SheepBehavior's tick (the
//! bleat) is an NPCBehavior the live world does not install: named in
//! docs/sheep-shearer.md, not refused (nothing calls it).
use super::{super::host::Live, Node, P};
use crate::world::{
    action_locks,
    combat_swing::{Error, Result},
    content::{self, Actor, Anim},
    creatures::{CreaturePulse, sheep},
    interaction_listeners::{Function, FunctionKind, Kind},
};

/// SheepBehavior's class.
pub const CLASS: &str = "content.global.handlers.npc.SheepBehavior";
/// The "shear" lambda.
const LAMBDA: &str = "content.global.handlers.npc.SheepBehavior$defineListeners$1";

/// The "shear" listener function.
pub struct SheepFn;
impl crate::world::component_objects::NativeObject for SheepFn {}

fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

impl Live {
    /// `SheepBehavior.defineListeners` if the class scan names it.
    pub fn define_sheep_listener(&mut self) -> std::result::Result<(), String> {
        self.round.milking.sheep_defining = true;
        let result = sheep::define_listeners(self).map_err(|e| format!("{CLASS}: {e:?}"));
        self.round.milking.sheep_defining = false;
        result
    }

    /// `on(IntType.NPC, "shear")`: the catch-all.
    pub(super) fn sheep_on_npc(&mut self, options: &[&str]) -> Result<()> {
        let registry = self.item_actions.listeners.clone();
        let options: Vec<Vec<u16>> = options.iter().map(|o| o.encode_utf16().collect()).collect();
        let function = Function::new(FunctionKind::On, LAMBDA, SheepFn);
        registry
            .add_generics(&super::Ctx(self), &options, Kind::Npc.ordinal(), function)
            .map_err(bind)
    }

    /// The "shear" lambda on `node`.
    pub fn sheep_shear(&mut self, player: &Node, node: &Node) -> std::result::Result<bool, String> {
        let (Node::Player(handle), Node::Npc(npc)) = (player, node) else {
            return Err(format!("{CLASS}: shear of a node that is not an NPC"));
        };
        let p = P(handle.clone());
        let result = sheep::shear(self, &p, &P(npc.clone()));
        self.inner.drain(&p);
        result.map_err(|e| format!("{CLASS}: {e:?}"))
    }

    /// `GameWorld.Pulser.submit(pulse)` of the sheep's re-transform.
    pub(super) fn submit_sheep_pulse(&mut self, pulse: CreaturePulse<Self>) -> Result<()> {
        self.round.milking.sheep_pulses.push(pulse);
        Ok(())
    }

    /// Runs the sheep's pulses once (each tick).
    pub fn sheep_pulses(&mut self) {
        let pulses = std::mem::take(&mut self.round.milking.sheep_pulses);
        for mut pulse in pulses {
            match pulse.update(self) {
                Ok(true) => {}
                Ok(false) => self.round.milking.sheep_pulses.push(pulse),
                Err(e) => self
                    .inner
                    .log_line(format!("SheepBehavior's pulse failed: {e:?}")),
            }
        }
    }

    fn is_npc(&self, e: &P) -> bool {
        self.inner.npcs.rows.contains_key(&e.node())
    }
    fn creature_actor<'a>(&self, e: &'a P) -> Actor<'a, P> {
        if self.is_npc(e) {
            Actor::Npc(e)
        } else {
            Actor::Player(&e.0)
        }
    }

    /// ContentAPI `animate(entity, id)`.
    pub(super) fn creature_animate(&mut self, e: &P, id: i32) -> Result<()> {
        let actor = self.creature_actor(e);
        content::Services::api_animate(self, actor, Anim::new(id), false).map_err(bind)
    }
    /// ContentAPI `sendChat(entity, message)`.
    pub(super) fn creature_chat(&mut self, e: &P, text: &str) -> Result<()> {
        let actor = self.creature_actor(e);
        content::Services::api_send_chat(self, actor, text, -1).map_err(bind)
    }
    /// ContentAPI `lock(entity, duration)`: `entity.lock(duration)`.
    pub(super) fn creature_lock(&mut self, e: &P, ticks: i32) -> Result<()> {
        let state = &mut self.inner.state;
        let locks = state.locks(&e.0).map_err(bind)?;
        locks
            .lock(ticks, state, &mut action_locks::Clock)
            .map_err(bind)
    }
    /// ContentAPI `unlock(entity)`.
    pub(super) fn creature_unlock(&mut self, e: &P) -> Result<()> {
        let state = &mut self.inner.state;
        state.locks(&e.0).map_err(bind)?.unlock();
        Ok(())
    }
    /// ContentAPI `forceWalk(entity, dest, type)`: `Pathfinder.find(entity,
    /// dest, true, SMART or DUMB).walk(entity)`.
    pub(super) fn creature_force_walk(&mut self, e: &P, to: [i32; 3], kind: &str) -> Result<()> {
        let node = e.node();
        let finder = if kind.eq_ignore_ascii_case("smart") {
            crate::world::movement::SMART
        } else {
            crate::world::movement::DUMB
        };
        let at = crate::world::doors::Location::new(to[0], to[1], to[2]);
        self.with_walk(|world| {
            let path = world.find_path(node, at, finder, true)?;
            world.walk_path(node, path)
        })
        .map_err(bind)
    }
    /// ContentAPI `freeSlots(player)`.
    pub(super) fn creature_free_slots(&mut self, p: &P) -> Result<i32> {
        let canonical = self.inner.canonical(p);
        Ok(canonical.player.inventory().free_slots())
    }
    /// ContentAPI `hasOption(npc, option)`: `npc.definition.hasAction(option)`.
    pub(super) fn creature_has_option(&mut self, npc: &P, option: &str) -> Result<bool> {
        let row = self.inner.npcs.rows.get(&npc.node()).ok_or(Error::Null)?;
        Ok(row.definition.read().has_action(Some(option)))
    }
    /// `npc.transform(id)`.
    pub(super) fn creature_transform(&mut self, npc: &P, id: i32) -> Result<()> {
        self.npc_transform(npc.node(), id).map_err(bind)
    }
    /// `npc.reTransform()`: back to the original id (nothing when it is
    /// the current one).
    pub(super) fn creature_re_transform(&mut self, npc: &P) -> Result<()> {
        let node = npc.node();
        let Some(original) = self.content.spawning.original.get(&node).copied() else {
            return Ok(());
        };
        let current = self.inner.npcs.rows.get(&node).ok_or(Error::Null)?.id;
        if original == current {
            return Ok(());
        }
        self.npc_transform(node, original).map_err(bind)
    }
}
