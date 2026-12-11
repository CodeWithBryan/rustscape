//! `NechryaelBehavior` and `DeathspawnBehavior` (content/global/skill/slayer/
//! NechryaelBehavior.kt): a nechryael hit by a player may summon a death
//! spawn (1614) one tile ahead of it, which attacks that player alone and
//! vanishes after 100 ticks or when its target is gone.
//!
//! | original | here |
//! |---|---|
//! | `NechryaelBehavior.afterDamageReceived` | [`after_damage_received`] |
//! | `spawnDeathSpawn`, `canSpawnDeathspawn`, `getNextSpawn`, `setNextSpawn`, `getSpawns`, `addSpawn`, `removeSpawn` | [`spawn_death_spawn`], [`can_spawn`], [`next_spawn`], [`set_next_spawn`], `Host::spawns`, [`add_spawn`], [`remove_spawn`] |
//! | `NechryaelBehavior.shouldIgnoreMultiRestrictions` | [`nechryael_ignores_multi`] |
//! | `DeathspawnBehavior.onCreation`, `onRemoval`, `tick`, `shouldIgnoreMultiRestrictions`, `canBeAttackedBy` | [`deathspawn_created`], [`deathspawn_removed`], [`deathspawn_tick`], [`deathspawn_ignores_multi`], [`deathspawn_attackable_by`] |
//!
//! Every call outside these bodies is a [`Host`] method with no default,
//! made in the original's order. Differential corpus: `fixtures/nechryael`.

/// `Tasks.NECHRYAELS.getNpcs()`.
pub const NECHRYAELS: [i32; 1] = [1613];
/// `NPCs.DEATH_SPAWN_1614`.
pub const DEATH_SPAWN: i32 = 1614;
/// `ATTR_SPAWNS`.
pub const ATTR_SPAWNS: &str = "deathSpawns";
/// `ATTR_NEXTSPAWN`.
pub const ATTR_NEXTSPAWN: &str = "deathSpawnNextTick";
/// The nechryael's animation as it summons.
pub const SUMMON_ANIMATION: i32 = 9491;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// A null dereference.
    Null,
    /// A binding failure.
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

/// What the two behaviours reach outside themselves.
pub trait Host {
    /// An entity.
    type N: Clone;
    /// `attacker is Player`.
    fn is_player(&self, entity: &Self::N) -> bool;
    /// `==` on entities.
    fn same(&self, a: &Self::N, b: &Self::N) -> bool;
    /// `GameWorld.ticks`.
    fn ticks(&mut self) -> Result<i32>;
    /// `getAttribute(entity, key, default)` of an int attribute.
    fn int_attribute(&mut self, entity: &Self::N, key: &str, default: i32) -> Result<i32>;
    /// `setAttribute(entity, key, value)` of an int.
    fn set_int_attribute(&mut self, entity: &Self::N, key: &str, value: i32) -> Result<()>;
    /// `getAttribute<T?>(entity, key, null)` of an entity attribute.
    fn node_attribute(&mut self, entity: &Self::N, key: &str) -> Result<Option<Self::N>>;
    /// `setAttribute(entity, key, node)`.
    fn set_node_attribute(&mut self, entity: &Self::N, key: &str, value: &Self::N) -> Result<()>;
    /// `getAttribute(self, ATTR_SPAWNS, ArrayList())`: the stored list (a
    /// copy), or a new empty one.
    fn spawns(&mut self, nechryael: &Self::N) -> Result<Vec<Self::N>>;
    /// `setAttribute(self, ATTR_SPAWNS, list)`.
    fn set_spawns(&mut self, nechryael: &Self::N, list: Vec<Self::N>) -> Result<()>;
    /// `RandomFunction.roll(chance)`.
    fn roll(&mut self, chance: i32) -> Result<bool>;
    /// `self.location` (a null location is `Err(Null)` at the transform).
    fn location(&mut self, entity: &Self::N) -> Result<Option<[i32; 3]>>;
    /// `self.direction`: its `(stepX, stepY)`.
    fn direction(&mut self, entity: &Self::N) -> Result<Option<(i32, i32)>>;
    /// `NPC.create(id, location)`.
    fn create(&mut self, id: i32, location: [i32; 3]) -> Result<Self::N>;
    /// `npc.isRespawn = value`.
    fn set_respawn(&mut self, npc: &Self::N, value: bool) -> Result<()>;
    /// `npc.init()`.
    fn init(&mut self, npc: &Self::N) -> Result<()>;
    /// `animate(entity, id)`.
    fn animate(&mut self, entity: &Self::N, id: i32) -> Result<()>;
    /// `entity.properties.combatPulse.getVictim()`.
    fn victim(&mut self, entity: &Self::N) -> Result<Option<Self::N>>;
    /// `self.attack(target)`.
    fn attack(&mut self, npc: &Self::N, target: &Self::N) -> Result<()>;
    /// `entity.isActive`.
    fn is_active(&mut self, entity: &Self::N) -> Result<bool>;
    /// `DeathTask.isDead(entity)`.
    fn is_dead(&mut self, entity: &Self::N) -> Result<bool>;
    /// `self.clear()`.
    fn clear(&mut self, npc: &Self::N) -> Result<()>;
    /// `parent.behavior as? NechryaelBehavior != null`.
    fn is_nechryael(&mut self, npc: &Self::N) -> Result<bool>;
}

/// `afterDamageReceived(self, attacker, state)`.
pub fn after_damage_received<H: Host>(h: &mut H, npc: &H::N, attacker: &H::N) -> Result<()> {
    if !h.is_player(attacker) {
        return Ok(());
    }
    if !can_spawn(h, npc)? {
        return Ok(());
    }
    if !h.roll(5)? {
        return Ok(());
    }
    spawn_death_spawn(h, npc, attacker).map(|_| ())
}

/// `spawnDeathSpawn(self, player)`: the death spawn it made.
pub fn spawn_death_spawn<H: Host>(h: &mut H, npc: &H::N, player: &H::N) -> Result<H::N> {
    // self.location.transform(self.direction, 1): both are read before
    // either null is noticed.
    let location = h.location(npc)?;
    let direction = h.direction(npc)?;
    let [x, y, z] = location.ok_or(Error::Null)?;
    let (dx, dy) = direction.ok_or(Error::Null)?;
    let at = [x.wrapping_add(dx), y.wrapping_add(dy), z];
    let spawn = h.create(DEATH_SPAWN, at)?;
    h.set_node_attribute(&spawn, "parent", npc)?;
    h.set_node_attribute(&spawn, "target", player)?;
    h.set_respawn(&spawn, false)?;
    h.init(&spawn)?;
    add_spawn(h, npc, &spawn)?;
    set_next_spawn(h, npc)?;
    h.animate(npc, SUMMON_ANIMATION)?;
    Ok(spawn)
}

/// `canSpawnDeathspawn(self)`.
pub fn can_spawn<H: Host>(h: &mut H, npc: &H::N) -> Result<bool> {
    if h.spawns(npc)?.len() >= 2 {
        set_next_spawn(h, npc)?;
        return Ok(false);
    }
    Ok(next_spawn(h, npc)? <= h.ticks()?)
}

/// `getNextSpawn(self)`.
pub fn next_spawn<H: Host>(h: &mut H, npc: &H::N) -> Result<i32> {
    h.int_attribute(npc, ATTR_NEXTSPAWN, 0)
}

/// `setNextSpawn(self)`: `GameWorld.ticks + 50`.
pub fn set_next_spawn<H: Host>(h: &mut H, npc: &H::N) -> Result<()> {
    let at = h.ticks()?.wrapping_add(50);
    h.set_int_attribute(npc, ATTR_NEXTSPAWN, at)
}

/// `addSpawn(self, spawn)`.
pub fn add_spawn<H: Host>(h: &mut H, npc: &H::N, spawn: &H::N) -> Result<()> {
    let mut list = h.spawns(npc)?;
    list.push(spawn.clone());
    h.set_spawns(npc, list)
}

/// `removeSpawn(self, spawn)`: `ArrayList.remove(Object)`, the first equal
/// element.
pub fn remove_spawn<H: Host>(h: &mut H, npc: &H::N, spawn: &H::N) -> Result<()> {
    let mut list = h.spawns(npc)?;
    if let Some(i) = list.iter().position(|s| h.same(s, spawn)) {
        list.remove(i);
    }
    h.set_spawns(npc, list)
}

/// `NechryaelBehavior.shouldIgnoreMultiRestrictions(self, victim)`.
pub fn nechryael_ignores_multi<H: Host>(h: &mut H, npc: &H::N, victim: &H::N) -> Result<bool> {
    let list = h.spawns(npc)?;
    let own = h.victim(npc)?;
    if own.as_ref().is_some_and(|v| h.same(victim, v)) {
        return Ok(true);
    }
    let theirs = h.victim(victim)?;
    Ok(match theirs {
        Some(v) => list.iter().any(|s| h.same(s, &v)),
        // ArrayList.contains(null): no element is null.
        None => false,
    })
}

/// `DeathspawnBehavior.onCreation(self)`.
pub fn deathspawn_created<H: Host>(h: &mut H, npc: &H::N) -> Result<()> {
    let at = h.ticks()?.wrapping_add(100);
    h.set_int_attribute(npc, "despawn-time", at)?;
    let Some(target) = h.node_attribute(npc, "target")? else {
        return Ok(());
    };
    h.attack(npc, &target)
}

/// `DeathspawnBehavior.onRemoval(self)`.
pub fn deathspawn_removed<H: Host>(h: &mut H, npc: &H::N) -> Result<()> {
    let Some(parent) = h.node_attribute(npc, "parent")? else {
        return Ok(());
    };
    if h.is_nechryael(&parent)? {
        remove_spawn(h, &parent, npc)?;
    }
    Ok(())
}

/// `DeathspawnBehavior.tick(self)`: always true.
pub fn deathspawn_tick<H: Host>(h: &mut H, npc: &H::N) -> Result<bool> {
    let Some(target) = h.node_attribute(npc, "target")? else {
        return Ok(true);
    };
    let gone = !h.is_active(&target)?
        || h.is_dead(&target)?
        || h.int_attribute(npc, "despawn-time", 0)? <= h.ticks()?;
    if gone {
        h.clear(npc)?;
    }
    Ok(true)
}

/// `DeathspawnBehavior.shouldIgnoreMultiRestrictions(self, victim)`.
pub fn deathspawn_ignores_multi<H: Host>(h: &mut H, npc: &H::N, victim: &H::N) -> Result<bool> {
    let target = h.node_attribute(npc, "target")?;
    Ok(target.is_some_and(|t| h.same(victim, &t)))
}

/// `DeathspawnBehavior.canBeAttackedBy(self, attacker, style, message)`.
pub fn deathspawn_attackable_by<H: Host>(h: &mut H, npc: &H::N, attacker: &H::N) -> Result<bool> {
    let target = h.node_attribute(npc, "target")?;
    Ok(target.is_some_and(|t| h.same(attacker, &t)))
}
