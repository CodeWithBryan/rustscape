//! NechryaelBehavior and DeathspawnBehavior in the live world
//! (`world::nechryael`): the behaviour objects `NPCBehavior.forId` answers
//! for the nechryael (1613) and the death spawn (1614), and the library's
//! `Host` over the live world.
//!
//! - `afterDamageReceived` and `shouldIgnoreMultiRestrictions` run from the
//!   NPC's live AI (combat/behaviour.rs); a spawn is `NPC.create` through
//!   the runtime NPCs (super::runtime_npcs) with its `parent` and `target`
//!   entity attributes, `npc:no-respawn` (`isRespawn = false`) and `init`,
//!   whose `behavior.onCreation` runs the death spawn's here
//!   ([`Live::live_behaviour_created`]).
//! - The death spawn's `tick` runs from the NPC tick (super::npcs), where the
//!   kernel reaches `behavior.tick`; `onRemoval` from `NPC.clear`;
//!   `canBeAttackedBy` from the combat checks.
//! - The nechryael's `deathSpawns` list is kept by node in
//!   `ContentWorld::death_spawns` (the attribute's `ArrayList<NPC>`).
use super::{P, combat::Attr, host::Live};
use crate::world::{
    combat_swing::{self as cs, BattleState, CombatStyle},
    doors::Location,
    nechryael::{self as lib, Error, Host, Result},
    npc_behaviour as nb,
};
use rs09_game_core::direction::Direction;
use std::sync::Arc;

fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}
fn to_cs(e: Error) -> cs::Error {
    match e {
        Error::Null => cs::Error::Null,
        Error::Binding(text) => cs::Error::Binding(text),
    }
}

/// `Direction.stepX`, `stepY`.
fn step(d: Direction) -> (i32, i32) {
    match d {
        Direction::North => (0, 1),
        Direction::East => (1, 0),
        Direction::South => (0, -1),
        Direction::West => (-1, 0),
        Direction::NorthEast => (1, 1),
        Direction::SouthEast => (1, -1),
        Direction::SouthWest => (-1, -1),
        Direction::NorthWest => (-1, 1),
    }
}

impl Host for Live {
    type N = P;
    fn is_player(&self, entity: &P) -> bool {
        self.inner.is_player_node(entity.node())
    }
    fn same(&self, a: &P, b: &P) -> bool {
        a == b
    }
    fn ticks(&mut self) -> Result<i32> {
        Ok(self.inner.ticks)
    }
    fn int_attribute(&mut self, entity: &P, key: &str, default: i32) -> Result<i32> {
        match self.inner.attribute(entity.node(), key) {
            None => Ok(default),
            Some(Attr::Int(v)) => Ok(v),
            Some(_) => Err(bind(format!("{key} is not an int"))),
        }
    }
    fn set_int_attribute(&mut self, entity: &P, key: &str, value: i32) -> Result<()> {
        self.inner
            .set_attribute(entity.node(), key, Attr::Int(value));
        Ok(())
    }
    fn node_attribute(&mut self, entity: &P, key: &str) -> Result<Option<P>> {
        match self.inner.attribute(entity.node(), key) {
            None => Ok(None),
            Some(Attr::Entity(p)) => Ok(Some(p)),
            Some(_) => Err(bind(format!("{key} is not an entity"))),
        }
    }
    fn set_node_attribute(&mut self, entity: &P, key: &str, value: &P) -> Result<()> {
        self.inner
            .set_attribute(entity.node(), key, Attr::Entity(value.clone()));
        Ok(())
    }
    fn spawns(&mut self, nechryael: &P) -> Result<Vec<P>> {
        Ok(self
            .content
            .death_spawns
            .get(&nechryael.node())
            .cloned()
            .unwrap_or_default())
    }
    fn set_spawns(&mut self, nechryael: &P, list: Vec<P>) -> Result<()> {
        self.content.death_spawns.insert(nechryael.node(), list);
        Ok(())
    }
    fn roll(&mut self, chance: i32) -> Result<bool> {
        // RandomFunction.roll(chance): chance <= 1, or random(chance) == 1.
        if chance <= 1 {
            return Ok(true);
        }
        Ok(cs::Host::next_int(self, chance).map_err(bind)? == 1)
    }
    fn location(&mut self, entity: &P) -> Result<Option<[i32; 3]>> {
        Ok(self
            .inner
            .state
            .node_location(entity.node())
            .map_err(bind)?
            .map(|l| l.coordinates()))
    }
    fn direction(&mut self, entity: &P) -> Result<Option<(i32, i32)>> {
        Ok(self
            .inner
            .state
            .actor(entity.node())
            .map_err(bind)?
            .queue
            .entity()
            .direction
            .map(step))
    }
    fn create(&mut self, id: i32, [x, y, z]: [i32; 3]) -> Result<P> {
        // NPC.create(id, location): the registered class or a base NPC,
        // facing south. A death spawn never respawns: once cleared and let
        // go (removeSpawn, its target's combat) it is reclaimed with the
        // other transient NPCs.
        let handle = self
            .npc_construct_transient(id, Some(Location::new(x, y, z)), Some(Direction::South))
            .map_err(bind)?;
        Ok(P(handle))
    }
    fn set_respawn(&mut self, npc: &P, value: bool) -> Result<()> {
        self.inner
            .set_attribute(npc.node(), "npc:no-respawn", Attr::Bool(!value));
        Ok(())
    }
    fn init(&mut self, npc: &P) -> Result<()> {
        self.npc_init(npc.node()).map_err(bind)
    }
    fn animate(&mut self, entity: &P, id: i32) -> Result<()> {
        // animate(entity, id): entity.animator.animate(Animation(id)).
        self.npc_animate(
            entity.node(),
            Some(crate::world::animation::Animation::new(id)),
            None,
        )
        .map(|_| ())
        .map_err(bind)
    }
    fn victim(&mut self, entity: &P) -> Result<Option<P>> {
        Ok(self.inner.combat_entry(entity).state.victim.clone())
    }
    fn attack(&mut self, npc: &P, target: &P) -> Result<()> {
        self.combat_attack(npc, target).map_err(bind)
    }
    fn is_active(&mut self, entity: &P) -> Result<bool> {
        Ok(self.inner.node_active(entity.node()))
    }
    fn is_dead(&mut self, entity: &P) -> Result<bool> {
        crate::world::npc_death::is_dead(self, &entity.0).map_err(bind)
    }
    fn clear(&mut self, npc: &P) -> Result<()> {
        self.npc_clear(&npc.0).map_err(bind)
    }
    fn is_nechryael(&mut self, npc: &P) -> Result<bool> {
        Ok(self
            .inner
            .npcs
            .rows
            .get(&npc.node())
            .is_some_and(|row| lib::NECHRYAELS.contains(&row.id)))
    }
}

/// `NechryaelBehavior`.
pub struct Nechryael;
/// `DeathspawnBehavior`.
pub struct Deathspawn;

impl nb::Behaviour<Live> for Nechryael {
    fn after_damage_received(
        &self,
        h: &mut Live,
        npc: &P,
        attacker: &P,
        _: &mut BattleState<Live>,
    ) -> cs::Result<()> {
        lib::after_damage_received(h, npc, attacker).map_err(to_cs)
    }
    fn should_ignore_multi_restrictions(
        &self,
        h: &mut Live,
        npc: &P,
        victim: &P,
    ) -> cs::Result<bool> {
        lib::nechryael_ignores_multi(h, npc, victim).map_err(to_cs)
    }
}

impl nb::Behaviour<Live> for Deathspawn {
    fn tick(&self, h: &mut Live, npc: &P) -> cs::Result<bool> {
        lib::deathspawn_tick(h, npc).map_err(to_cs)
    }
    fn on_creation(&self, h: &mut Live, npc: &P) -> cs::Result<()> {
        lib::deathspawn_created(h, npc).map_err(to_cs)
    }
    fn on_removal(&self, h: &mut Live, npc: &P) -> cs::Result<()> {
        lib::deathspawn_removed(h, npc).map_err(to_cs)
    }
    fn can_be_attacked_by(
        &self,
        h: &mut Live,
        npc: &P,
        attacker: &P,
        _: CombatStyle,
        _: bool,
    ) -> cs::Result<bool> {
        lib::deathspawn_attackable_by(h, npc, attacker).map_err(to_cs)
    }
    fn should_ignore_multi_restrictions(
        &self,
        h: &mut Live,
        npc: &P,
        victim: &P,
    ) -> cs::Result<bool> {
        lib::deathspawn_ignores_multi(h, npc, victim).map_err(to_cs)
    }
}

/// The behaviour `NPCBehavior.forId` answers for these ids.
pub fn behaviour_for(id: i32) -> Option<Arc<dyn nb::Behaviour<Live>>> {
    if lib::NECHRYAELS.contains(&id) {
        return Some(Arc::new(Nechryael));
    }
    if id == lib::DEATH_SPAWN {
        return Some(Arc::new(Deathspawn));
    }
    None
}

impl Live {
    /// `behavior.onCreation(this)` of a runtime NPC whose behaviour the live
    /// world owns (the death spawn): run after the start-up's, which knows
    /// only the default behaviour for these ids.
    pub fn live_behaviour_created(&mut self, node: usize) -> cs::Result<()> {
        let Some(id) = self.inner.npcs.rows.get(&node).map(|row| row.id) else {
            return Ok(());
        };
        if behaviour_for(id).is_none() {
            return Ok(());
        }
        let npc = P(self
            .inner
            .state
            .retain_node(node)
            .map_err(|e| cs::Error::Binding(format!("{e:?}")))?);
        let behaviour = nb::behaviour(self, &npc)?;
        behaviour.on_creation(self, &npc)
    }

    /// `DeathspawnBehavior.tick` from `NPC.tick` (true: the tick goes on).
    pub fn deathspawn_tick(&mut self, npc: &P) -> cs::Result<bool> {
        lib::deathspawn_tick(self, npc).map_err(to_cs)
    }
}
