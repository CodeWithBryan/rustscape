//! The house's seats and fireplaces: ChairBenchPlugin ("sit-on" on the
//! chairs, the dining benches and the thrones: a ForceMovement onto the
//! seat, interactions locked, and a Pulse(2) on the pulse manager that
//! animates the seated loop until it is stopped, when the lock is lifted and
//! the stand animation plays) and FireplacePlugin ("light" on the three
//! fireplaces: logs and a tinderbox, a lock of 2, and a world Pulse(2,
//! player) that takes the logs, gives 80 Firemaking experience and puts the
//! lit form in place for 1000 ticks).
//!
//! Checked by fixtures/construction-house (cases flagged `seats`).
use super::{Result, chapel::Chapel};
use crate::world::{
    doors::{Handle as Scenery, Location},
    force_movement::Direction,
};

/// ChairBenchPlugin's class.
pub const CHAIR_CLASS: &str = "content.global.skill.construction.decoration.ChairBenchPlugin";
/// ChairBenchPlugin's anonymous Pulse(2).
pub const SEAT_PULSE_CLASS: &str =
    "content.global.skill.construction.decoration.ChairBenchPlugin$1";
/// FireplacePlugin's class.
pub const FIREPLACE_CLASS: &str = "content.global.skill.construction.decoration.FireplacePlugin";
/// FireplacePlugin's anonymous Pulse(2, player).
pub const FIRE_PULSE_CLASS: &str = "content.global.skill.construction.decoration.FireplacePlugin$1";

/// ChairBenchPlugin.CHAIRS: the decoration's object, the seated loop and
/// the sitting animation (in the original's order: the first match wins).
pub const CHAIRS: [(i32, i32, i32); 24] = [
    (13581, 4073, 4103),
    (13582, 4075, 4103),
    (13583, 4079, 4103),
    (13584, 4081, 4103),
    (13585, 4083, 4103),
    (13586, 4085, 4103),
    (13587, 4087, 4103),
    (13300, 4089, 4104),
    (13301, 4091, 4104),
    (13302, 4093, 4104),
    (13303, 4095, 4104),
    (13304, 4097, 4104),
    (13305, 4099, 4104),
    (13306, 4101, 4104),
    // CARVED_TEAK_BENCH, MAHOGANY_BENCH and GILDED_BENCH.
    (13694, 4097, 4104),
    (13695, 4099, 4104),
    (13696, 4101, 4104),
    (13665, 4111, 4103),
    (13666, 4112, 4103),
    (13667, 4113, 4103),
    (13668, 4114, 4103),
    (13669, 4115, 4103),
    (13670, 4116, 4103),
    (13671, 4117, 4103),
];
/// The three fireplaces with "light" (clay, stone, marble).
pub const FIREPLACES: [i32; 3] = [13609, 13611, 13613];
/// ForceMovement.WALK_ANIMATION and WALKING_SPEED.
pub const WALK_ANIMATION: i32 = 819;
pub const WALKING_SPEED: i32 = 10;
/// The fireplace's animation.
pub const LIGHT_ANIMATION: i32 = 3658;
pub const LOGS: i32 = 1511;
pub const TINDERBOX: i32 = 590;
/// Skills.FIREMAKING.
pub const FIREMAKING: i32 = 11;
/// The lit form's restore ticks.
pub const LIT_TICKS: i32 = 1000;

/// ChairBenchPlugin's Pulse(2): the seated loop and the sitting animation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SeatPulse {
    pub animation: i32,
    pub sit: i32,
}

/// The player and world services of the seats and the fireplaces beyond
/// furnishing's (the chapel's `add_xp`: `addExperience(skill, xp)`, no
/// player modifier).
pub trait Seats: Chapel {
    /// `ForceMovement.run(player, start, destination, WALK_ANIMATION,
    /// Animation.create(animation), direction, WALKING_SPEED,
    /// WALKING_SPEED)`.
    fn force_movement(
        &mut self,
        player: &Self::P,
        start: Location,
        destination: Location,
        animation: i32,
        direction: Direction,
    ) -> Result<()>;
    /// `player.getLocks().lockInteractions(ticks)`.
    fn lock_interactions(&mut self, player: &Self::P, ticks: i32) -> Result<()>;
    /// `player.getLocks().unlockInteraction()`.
    fn unlock_interaction(&mut self, player: &Self::P) -> Result<()>;
    /// `player.getPulseManager().run(pulse)`.
    fn run_seat_pulse(&mut self, player: &Self::P, pulse: SeatPulse) -> Result<()>;
    /// `GameWorld.getPulser().submit(new Pulse(2, player) {..})`.
    fn submit_fire_pulse(&mut self, player: &Self::P, fireplace: &Scenery) -> Result<()>;
    /// `SceneryBuilder.replace(new Scenery(id, location), new Scenery(id +
    /// 1, location, rotation), ticks)`: the removed object is looked up by
    /// a type-10 scenery at its location.
    fn replace_lit(&mut self, fireplace: &Scenery, ticks: i32) -> Result<()>;
}

/// `Direction.get(value)` of a rotation (0 N, 1 E, 2 S, 3 W).
fn direction_of(value: i32) -> Direction {
    match value & 3 {
        0 => Direction::North,
        1 => Direction::East,
        2 => Direction::South,
        _ => Direction::West,
    }
}

/// Every option ChairBenchPlugin and FireplacePlugin register.
pub fn registrations() -> Vec<(i32, &'static str)> {
    let mut out: Vec<(i32, &'static str)> = CHAIRS.iter().map(|c| (c.0, "sit-on")).collect();
    out.extend(FIREPLACES.iter().map(|&id| (id, "light")));
    out
}

/// ChairBenchPlugin.handle.
pub fn sit<H: Seats>(host: &mut H, player: &H::P, object: &Scenery) -> Result<bool> {
    let (id, shape, rotation, destination) = {
        let o = object.read();
        (o.id, o.shape, o.rotation, o.location.clone())
    };
    let (mut animation, sit) = CHAIRS
        .iter()
        .find(|c| c.0 == id)
        .map_or((-1, -1), |c| (c.1, c.2));
    if shape == 11 {
        animation += 1;
    }
    let start = host.location(player)?.ok_or(super::Error::Null)?;
    // object.getDirection().getOpposite(): Direction.get(rotation), then
    // Direction.get(toInteger() + 2 & 3).
    let direction = direction_of(direction_of(rotation).to_integer() + 2);
    host.force_movement(player, start, destination, sit, direction)?;
    host.lock_interactions(player, 600000)?;
    host.run_seat_pulse(player, SeatPulse { animation, sit })
        .map(|_| true)
}

impl SeatPulse {
    /// `pulse()`: the seated loop; never finishes.
    pub fn pulse<H: Seats>(&self, host: &mut H, player: &H::P) -> Result<bool> {
        host.animate(player, self.animation)?;
        Ok(false)
    }
    /// `stop()`: the interaction lock lifted and the stand animation.
    pub fn stop<H: Seats>(&self, host: &mut H, player: &H::P) -> Result<()> {
        host.unlock_interaction(player)?;
        host.animate(player, self.sit + 2)
    }
}

/// FireplacePlugin.handle.
pub fn light<H: Seats>(host: &mut H, player: &H::P, fireplace: &Scenery) -> Result<bool> {
    if !host.contains(player, LOGS, 1)? || !host.contains(player, TINDERBOX, 1)? {
        host.message(
            player,
            "You need some logs and a tinderbox in order to light the fireplace.",
        )?;
        return Ok(true);
    }
    host.lock(player, 2)?;
    host.animate(player, LIGHT_ANIMATION)?;
    host.submit_fire_pulse(player, fireplace)?;
    Ok(true)
}

/// FireplacePlugin's Pulse(2, player) `pulse()`: always finishes.
pub fn fire_pulse<H: Seats>(host: &mut H, player: &H::P, fireplace: &Scenery) -> Result<bool> {
    if !fireplace.read().active {
        return Ok(true);
    }
    host.remove(player, LOGS, 1)?;
    host.add_xp(player, FIREMAKING, 80.0)?;
    host.replace_lit(fireplace, LIT_TICKS)?;
    host.message(player, "You light the fireplace.")?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opposites_of_the_rotations() {
        let opposite = |r: i32| direction_of(direction_of(r).to_integer() + 2);
        assert_eq!(opposite(0), Direction::South);
        assert_eq!(opposite(1), Direction::West);
        assert_eq!(opposite(2), Direction::North);
        assert_eq!(opposite(3), Direction::East);
    }

    #[test]
    fn every_seat_and_fireplace_is_registered() {
        let r = registrations();
        assert_eq!(r.len(), 27);
        assert!(r.contains(&(13671, "sit-on")));
        assert!(r.contains(&(13613, "light")));
    }
}
