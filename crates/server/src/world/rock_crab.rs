//! `RockCrabNPC` (content/region/fremennik/rellekka/handlers/RockCrabNPC.java):
//! the rocks (1266, 1268), the boulder (2453) and the large rock (2890) that
//! turn into the crab one id below when they attack, and back when their
//! target walks away.
//!
//! | original | here |
//! |---|---|
//! | `RockCrabNPC(id, location)` | [`construct`] |
//! | `AGGRO_BEHAVIOR.ignoreCombatLevelDifference`, `canSelectTarget` | [`ignore_combat_level_difference`], [`can_select_target`] |
//! | `onAttack(target)` | [`on_attack`] |
//! | `handleTickActions()` (after `super`) | [`tick_actions`] |
//! | `sendImpact(state)` | [`send_impact`] |
//! | `getIds()` | [`IDS`] |
//! | the `aggressor` and `target` fields | [`Crab`] |
//!
//! The private `getTransformId()` is never called. The constructor's
//! `AggressiveHandler(this, AGGRO_BEHAVIOR)` is replaced by `NPC.init`'s
//! `setDefaultBehavior()` for any crab whose definition has a combat level
//! (all four ids), so a spawned crab selects its targets with
//! `AggressiveBehavior.DEFAULT`: the behaviour's members only run for an NPC
//! that was never initialised or has combat level 0.
//!
//! Every call outside these bodies is a [`Host`] method with no default,
//! made in the original's order. Differential corpus: `fixtures/rock-crab`.

/// `getIds()`.
pub const IDS: [i32; 4] = [1266, 1268, 2453, 2890];
/// `AGGRO_BEHAVIOR.canSelectTarget`'s `withinDistance(.., 3)`.
pub const SELECT_DISTANCE: i32 = 3;
/// `handleTickActions`' `getDistance(..) > 12`.
pub const LEASH: f64 = 12.0;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// A null dereference.
    Null,
    /// A binding failure.
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

/// What the class reaches outside itself.
pub trait Host {
    /// An entity.
    type E: Clone;
    /// `getId()`.
    fn id(&mut self, npc: &Self::E) -> Result<i32>;
    /// `getOriginalId()`.
    fn original_id(&mut self, npc: &Self::E) -> Result<i32>;
    /// `transform(id)`.
    fn transform(&mut self, npc: &Self::E, id: i32) -> Result<()>;
    /// `reTransform()`.
    fn re_transform(&mut self, npc: &Self::E) -> Result<()>;
    /// `setAggressiveHandler(new AggressiveHandler(this, AGGRO_BEHAVIOR))`.
    fn set_crab_aggressive_handler(&mut self, npc: &Self::E) -> Result<()>;
    /// `setAggressive(value)`.
    fn set_aggressive(&mut self, npc: &Self::E, value: bool) -> Result<()>;
    /// `setWalks(value)`.
    fn set_walks(&mut self, npc: &Self::E, value: bool) -> Result<()>;
    /// `AggressiveBehavior.canSelectTarget(entity, target)` (the base body).
    fn base_can_select_target(&mut self, entity: &Self::E, target: &Self::E) -> Result<bool>;
    /// `getLocation()`.
    fn location(&mut self, entity: &Self::E) -> Result<Option<[i32; 3]>>;
    /// `inCombat()`.
    fn in_combat(&mut self, npc: &Self::E) -> Result<bool>;
    /// `isInvisible()`.
    fn is_invisible(&mut self, npc: &Self::E) -> Result<bool>;
    /// `getWalkingQueue().reset()`.
    fn walking_reset(&mut self, npc: &Self::E) -> Result<()>;
    /// `RandomFunction.random(bound)`.
    fn random(&mut self, bound: i32) -> Result<i32>;
}

/// The crab's own fields.
#[derive(Clone, Debug)]
pub struct Crab<E> {
    /// `aggressor`.
    pub aggressor: bool,
    /// `target`.
    pub target: Option<E>,
}

impl<E> Default for Crab<E> {
    fn default() -> Self {
        Self {
            aggressor: false,
            target: None,
        }
    }
}

/// `new RockCrabNPC(id, location)` after `super(id, location, false)`
/// (whose `setWalks(false)` the host has made): the handler, then
/// `setAggressive(true)` and `setWalks(false)`.
pub fn construct<H: Host>(h: &mut H, npc: &H::E) -> Result<Crab<H::E>> {
    h.set_crab_aggressive_handler(npc)?;
    h.set_aggressive(npc, true)?;
    h.set_walks(npc, false)?;
    Ok(Crab::default())
}

/// `AGGRO_BEHAVIOR.ignoreCombatLevelDifference()`.
pub fn ignore_combat_level_difference() -> bool {
    true
}

/// `Location.getDistance(first, second)`: Kotlin's `Int` arithmetic.
pub fn distance(a: [i32; 3], b: [i32; 3]) -> f64 {
    let dx = a[0].wrapping_sub(b[0]);
    let dy = a[1].wrapping_sub(b[1]);
    f64::from(dx.wrapping_mul(dx).wrapping_add(dy.wrapping_mul(dy))).sqrt()
}

/// `Location.withinDistance(other, dist)`.
pub fn within_distance(a: [i32; 3], other: [i32; 3], dist: i32) -> bool {
    if other[2] != a[2] {
        return false;
    }
    distance(a, other) <= f64::from(dist)
}

/// `AGGRO_BEHAVIOR.canSelectTarget(entity, target)`.
pub fn can_select_target<H: Host>(h: &mut H, entity: &H::E, target: &H::E) -> Result<bool> {
    if !h.base_can_select_target(entity, target)? {
        return Ok(false);
    }
    let from = h.location(entity)?;
    let to = h.location(target)?;
    // entity.getLocation().withinDistance(target.getLocation(), 3): both
    // are read before either is dereferenced.
    let (from, to) = (from.ok_or(Error::Null)?, to.ok_or(Error::Null)?);
    Ok(within_distance(from, to, SELECT_DISTANCE))
}

/// `onAttack(target)`.
pub fn on_attack<H: Host>(
    h: &mut H,
    crab: &mut Crab<H::E>,
    npc: &H::E,
    target: Option<&H::E>,
) -> Result<()> {
    crab.aggressor = true;
    crab.target = target.cloned();
    if h.id(npc)? == h.original_id(npc)? {
        let id = h.original_id(npc)?.wrapping_sub(1);
        h.transform(npc, id)?;
    }
    Ok(())
}

/// `handleTickActions()` after its `super.handleTickActions()`.
pub fn tick_actions<H: Host>(h: &mut H, crab: &mut Crab<H::E>, npc: &H::E) -> Result<()> {
    let leashed = if crab.aggressor && !h.in_combat(npc)? {
        let target = crab.target.clone().ok_or(Error::Null)?;
        let at = h.location(&target)?;
        let here = h.location(npc)?;
        // target.getLocation().getDistance(getLocation()): both are read
        // before either is dereferenced.
        let (at, here) = (at.ok_or(Error::Null)?, here.ok_or(Error::Null)?);
        distance(at, here) > LEASH
    } else {
        false
    };
    if leashed || h.is_invisible(npc)? {
        h.re_transform(npc)?;
        crab.aggressor = false;
        crab.target = None;
        h.walking_reset(npc)?;
        h.set_walks(npc, false)?;
    }
    Ok(())
}

/// `sendImpact(state)`: the crab's own hit of 3 or more, then of exactly 2,
/// becomes 0 unless `random(30)` draws 5. `super.sendImpact` is not called.
pub fn send_impact<H: Host>(h: &mut H, estimated_hit: &mut i32) -> Result<()> {
    if *estimated_hit >= 3 && h.random(30)? != 5 {
        *estimated_hit = 0;
    }
    if *estimated_hit == 2 && h.random(30)? != 5 {
        *estimated_hit = 0;
    }
    Ok(())
}
