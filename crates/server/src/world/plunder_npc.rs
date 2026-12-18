//! Pyramid Plunder's attacking NPCs: `PyramidPlunderNPC` (the abstract
//! follower adapted from AntiMacroNPC), `PyramidPlunderMummyNPC` (1958, the
//! sarcophagus) and `PyramidPlunderSwarmNPC` (2001, the grand gold chest),
//! with the minigame's spawn sequence (`new X(player.location, player)`,
//! `isRespawn = false`, `init()`, `attack(player)`).
//!
//! Replayed by `fixtures/pyramid-plunder-npc` (oracle/pyramid-plunder-npc).
//! Every outside call goes through [`Host`].
//!
//! `quotes` is private, never assigned and so always `null`: the speech
//! branch of `handleTickActions` (its `count`, `nextSpeech` and the
//! `setTimeUp`/`handleTimeUp` call) is unreachable and is not modelled;
//! `timeUp` stays false.

pub const NPC_CLASS: &str = "content.minigame.pyramidplunder.PyramidPlunderNPC";
pub const MUMMY_CLASS: &str = "content.minigame.pyramidplunder.PyramidPlunderMummyNPC";
pub const SWARM_CLASS: &str = "content.minigame.pyramidplunder.PyramidPlunderSwarmNPC";
/// `isAttackable`'s refusal to any other player.
pub const NOT_AFTER_YOU: &str = "It's not after you.";

pub type Loc = [i32; 3];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    Null,
    /// A failure of the binding (a refusal in the live world).
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

/// Which subclass.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Mummy,
    Swarm,
}

impl Kind {
    /// `IDS[0]`.
    pub const fn id(self) -> i32 {
        match self {
            Self::Mummy => 1958,
            Self::Swarm => 2001,
        }
    }
    /// The subclass's `init()` chat.
    pub const fn greeting(self) -> &'static str {
        match self {
            Self::Mummy => "How dare you disturb my rest!",
            Self::Swarm => "bzzzzz",
        }
    }
    /// The subclass's chat in `handleTickActions` (`random(40) < 2`).
    pub const fn taunt(self) -> &'static str {
        match self {
            Self::Mummy => "Leave this place!",
            Self::Swarm => "bzzzzz",
        }
    }
    pub const fn class(self) -> &'static str {
        match self {
            Self::Mummy => MUMMY_CLASS,
            Self::Swarm => SWARM_CLASS,
        }
    }
}

/// One attacker's fields: the subclass, `player` and `endTime`.
#[derive(Clone, Debug, PartialEq)]
pub struct Attacker<P> {
    pub kind: Kind,
    pub player: P,
    pub end_time: i32,
}

pub trait Host {
    type P: Clone;
    type N: Clone;
    /// `CombatStyle` (nullable), passed through to the super call.
    type Style;
    /// `GameWorld.getTicks()`.
    fn ticks(&mut self) -> Result<i32>;
    /// `RegionManager.getSpawnLocation(player, npc)`.
    fn spawn_location(&mut self, player: &Self::P, npc: &Self::N) -> Result<Option<Loc>>;
    /// `location = value` (the NPC's field, before `super.init()`; `null`
    /// when there is no spawn location).
    fn set_location(&mut self, npc: &Self::N, at: Option<Loc>) -> Result<()>;
    /// `getLocation()`.
    fn npc_location(&mut self, npc: &Self::N) -> Result<Option<Loc>>;
    /// `player.getLocation()`.
    fn player_location(&mut self, p: &Self::P) -> Result<Loc>;
    /// `AbstractNPC.init()` (NPC's).
    fn init_super(&mut self, npc: &Self::N) -> Result<()>;
    /// `clear()` (AbstractNPC's).
    fn clear(&mut self, npc: &Self::N) -> Result<()>;
    /// `getPulseManager().run(new MovementPulse(this, player, DUMB) {
    /// pulse() = false }, STANDARD)`.
    fn follow(&mut self, npc: &Self::N, p: &Self::P) -> Result<()>;
    /// `face(player)`.
    fn face(&mut self, npc: &Self::N, p: &Self::P) -> Result<()>;
    /// `setRespawn(value)`.
    fn set_respawn(&mut self, npc: &Self::N, value: bool) -> Result<()>;
    /// `getProperties().getCombatPulse().attack(player)`.
    fn combat_attack(&mut self, npc: &Self::N, p: &Self::P) -> Result<()>;
    /// `Entity.attack(player)` (the minigame's call after `init()`).
    fn attack(&mut self, npc: &Self::N, p: &Self::P) -> Result<()>;
    /// `getProperties().getCombatPulse().isAttacking()`.
    fn is_attacking(&mut self, npc: &Self::N) -> Result<bool>;
    /// `sendChat(text)`.
    fn send_chat(&mut self, npc: &Self::N, text: &str) -> Result<()>;
    /// `getLocks().isMovementLocked()`.
    fn movement_locked(&mut self, npc: &Self::N) -> Result<bool>;
    /// `dialoguePlayer` (the NPC's field).
    fn dialogue_player(&mut self, npc: &Self::N) -> Result<Option<Self::P>>;
    /// `dialoguePlayer = null`.
    fn clear_dialogue_player(&mut self, npc: &Self::N) -> Result<()>;
    /// `player.isActive()`.
    fn player_active(&mut self, p: &Self::P) -> Result<bool>;
    /// `player.getInterfaceManager().hasChatbox()`.
    fn has_chatbox(&mut self, p: &Self::P) -> Result<bool>;
    /// `getPulseManager().hasPulseRunning()`.
    fn has_pulse_running(&mut self, npc: &Self::N) -> Result<bool>;
    /// `RandomFunction.random(bound)` (`RANDOM.nextInt`, 0 for a bound <= 0).
    fn random(&mut self, bound: i32) -> Result<i32>;
    /// `player.getPacketDispatch().sendMessage(text)`.
    fn send_message(&mut self, p: &Self::P, text: &str) -> Result<()>;
    /// `AbstractNPC.isAttackable(entity, style, message)` (NPC's).
    fn super_attackable(
        &mut self,
        npc: &Self::N,
        entity: &Self::N,
        style: Self::Style,
        message: bool,
    ) -> Result<bool>;
    /// `AbstractNPC.onRegionInactivity()` (NPC's).
    fn super_region_inactivity(&mut self, npc: &Self::N) -> Result<()>;
    /// `entity instanceof Player`, and the player it is.
    fn as_player(&mut self, entity: &Self::N) -> Result<Option<Self::P>>;
    /// Identity of two players.
    fn same(&self, a: &Self::P, b: &Self::P) -> bool;
}

/// `Location.withinDistance(other, dist)`: same plane, Euclidean distance.
pub fn within_distance(a: Loc, b: Loc, dist: i32) -> bool {
    if b[2] != a[2] {
        return false;
    }
    // Location.getDistance: the Int products wrap, then toDouble.
    let dx = a[0].wrapping_sub(b[0]);
    let dy = a[1].wrapping_sub(b[1]);
    let sum = dx.wrapping_mul(dx).wrapping_add(dy.wrapping_mul(dy));
    (sum as f64).sqrt() <= dist as f64
}

/// The constructor: `endTime = (int) (GameWorld.getTicks() + (1000 / 0.6))`.
pub fn construct<H: Host + ?Sized>(h: &mut H, kind: Kind, player: H::P) -> Result<Attacker<H::P>> {
    let ticks = h.ticks()?;
    // The double cast saturates as Java's (int) does.
    let end_time = (ticks as f64 + 1000.0 / 0.6) as i32;
    Ok(Attacker {
        kind,
        player,
        end_time,
    })
}

/// PyramidPlunderNPC's `startFollowing()`.
pub fn start_following<H: Host + ?Sized>(h: &mut H, npc: &H::N, a: &Attacker<H::P>) -> Result<()> {
    h.follow(npc, &a.player)?;
    h.face(npc, &a.player)
}

/// The subclass's `init()`: PyramidPlunderNPC's (the spawn location, which
/// is stored even when null, and clears the NPC when there is none; `super.init()`,
/// `startFollowing()`), then, whatever happened, `setRespawn(false)`,
/// `attack(player)` and the greeting.
pub fn init<H: Host + ?Sized>(h: &mut H, npc: &H::N, a: &Attacker<H::P>) -> Result<()> {
    let at = h.spawn_location(&a.player, npc)?;
    h.set_location(npc, at)?;
    match at {
        None => h.clear(npc)?,
        Some(_) => {
            h.init_super(npc)?;
            start_following(h, npc, a)?;
        }
    }
    h.set_respawn(npc, false)?;
    h.combat_attack(npc, &a.player)?;
    h.send_chat(npc, a.kind.greeting())
}

/// The minigame's spawn: the constructor at the player's location,
/// `isRespawn = false`, `init()`, `attack(player)`. The NPC itself is the
/// host's (made at `player.location` before this runs).
pub fn spawn<H: Host + ?Sized>(
    h: &mut H,
    npc: &H::N,
    kind: Kind,
    player: H::P,
) -> Result<Attacker<H::P>> {
    let a = construct(h, kind, player)?;
    h.set_respawn(npc, false)?;
    init(h, npc, &a)?;
    h.attack(npc, &a.player)?;
    Ok(a)
}

/// The subclass's `handleTickActions()`: PyramidPlunderNPC's, then the
/// combat and the taunt.
pub fn tick<H: Host + ?Sized>(h: &mut H, npc: &H::N, a: &Attacker<H::P>) -> Result<()> {
    if h.ticks()? > a.end_time {
        h.clear(npc)?;
    }
    if !h.movement_locked(npc)? {
        let drop = match h.dialogue_player(npc)? {
            None => true,
            Some(d) => !h.player_active(&d)? || !h.has_chatbox(&d)?,
        };
        if drop {
            h.clear_dialogue_player(npc)?;
        }
    }
    let leave = !h.player_active(&a.player)? || {
        // `getLocation().withinDistance(player.getLocation(), 10)`: a
        // null location (no spawn location) throws.
        let at = h.npc_location(npc)?;
        let target = h.player_location(&a.player)?;
        !within_distance(at.ok_or(Error::Null)?, target, 10)
    };
    if leave {
        // handlePlayerLeave().
        h.clear(npc)?;
    }
    if !h.has_pulse_running(npc)? {
        start_following(h, npc, a)?;
    }
    // `quotes` is always null: nothing more in PyramidPlunderNPC's.
    if !h.is_attacking(npc)? {
        h.combat_attack(npc, &a.player)?;
    }
    if h.is_attacking(npc)? && h.random(40)? < 2 {
        h.send_chat(npc, a.kind.taunt())?;
    }
    Ok(())
}

/// `isAttackable(entity, style, message)`.
pub fn attackable<H: Host + ?Sized>(
    h: &mut H,
    npc: &H::N,
    a: &Attacker<H::P>,
    entity: &H::N,
    style: H::Style,
    message: bool,
) -> Result<bool> {
    if let Some(other) = h.as_player(entity)?
        && !h.same(&other, &a.player)
    {
        h.send_message(&other, NOT_AFTER_YOU)?;
        return Ok(false);
    }
    h.super_attackable(npc, entity, style, message)
}

/// `isIgnoreMultiBoundaries(victim)`: `victim == player`.
pub fn ignore_multi<H: Host + ?Sized>(
    h: &mut H,
    a: &Attacker<H::P>,
    victim: &H::N,
) -> Result<bool> {
    Ok(h.as_player(victim)?.is_some_and(|v| h.same(&v, &a.player)))
}

/// `onRegionInactivity()`: the super call, then `clear()`.
pub fn region_inactivity<H: Host + ?Sized>(h: &mut H, npc: &H::N) -> Result<()> {
    h.super_region_inactivity(npc)?;
    h.clear(npc)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distance_is_euclidean_on_one_plane() {
        assert!(within_distance([0, 0, 0], [6, 8, 0], 10));
        assert!(!within_distance([0, 0, 0], [8, 7, 0], 10));
        assert!(!within_distance([0, 0, 0], [0, 0, 1], 10));
    }

    #[test]
    fn ids_and_lines() {
        assert_eq!(Kind::Mummy.id(), 1958);
        assert_eq!(Kind::Swarm.id(), 2001);
        assert_eq!(Kind::Swarm.taunt(), "bzzzzz");
    }
}
