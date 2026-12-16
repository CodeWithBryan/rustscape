//! The Brimhaven Dungeon's listeners, ported from the pinned
//! `content/region/karamja/brimhaven/handlers/BrimhavenDungeonListeners.kt`
//! (an InteractionListener: the entrance 5083 behind Saniboch's fee, the
//! exit 5084, the stairs, the stepping stones, the vines, Saniboch's "pay"
//! and the logs) and `BrimhavenUtils.kt` (the stairs' climbs, the stepping
//! stones' forced walks and their `Pulse(3, player)`, the vines' chop
//! `Pulse(3, player)`). Checked by the agility corpus (`fixtures/agility`).
//!
//! Every call outside these classes is a [`Host`] method; the walks are
//! `AgilityHandler`'s (world::agility).
use crate::world::agility::{self as ag, Logout, Result, Walk};
use crate::world::agility_werewolf as ww;
use crate::world::force_movement::{Direction, Location, Node};

/// The listener class (`scan.contentInterfaces`).
pub const CLASS: &str = "content.region.karamja.brimhaven.handlers.BrimhavenDungeonListeners";
/// `Scenery.DUNGEON_ENTRANCE_5083`, `Scenery.EXIT_5084`, `NPCs.SANIBOCH_1595`.
pub const ENTRANCE: i32 = 5083;
pub const EXIT: i32 = 5084;
pub const SANIBOCH: i32 = 1595;
pub const VINES: [i32; 5] = [5103, 5104, 5105, 5106, 5107];
pub const STEPPING_STONES: [i32; 2] = [5110, 5111];
pub const STAIRS: [i32; 4] = [5094, 5096, 5097, 5098];
pub const LOGS: [i32; 2] = [5088, 5090];
/// Where the entrance and the exit lead.
pub const INSIDE: Location = [2713, 9564, 0];
pub const OUTSIDE: Location = [2745, 3152, 0];
/// The attribute SanibochDialogue sets when the fee is paid.
pub const PAID: &str = "saniboch:paid";
/// `DiaryType.KARAMJA.ordinal()`.
pub const KARAMJA: usize = 0;
/// `Skills.AGILITY`, `Skills.WOODCUTTING`.
pub const AGILITY: i32 = 16;
pub const WOODCUTTING: i32 = 8;
/// The stepping stones' jump animation.
pub const JUMP: i32 = 769;
/// The stage Saniboch's "pay" opens his dialogue at.
pub const PAY_STAGE: i32 = 10;
/// The logout listener the stepping stones put.
pub const STONE_LOGOUT: &str = "steppingstone";

/// One of `defineListeners`' lambdas, in its order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Handler {
    Entrance,
    Exit,
    Stairs,
    SteppingStones,
    Vines,
    Pay,
    Logs,
}

/// `IntType` of a registration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Scenery,
    Npc,
}
impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Scenery => "SCENERY",
            Kind::Npc => "NPC",
        }
    }
}

/// One `on(...)` registration: whether it passed one id (`on`) or an
/// array (`on_ids`), its ids, type, options and lambda.
pub struct Registration {
    pub single: bool,
    pub ids: &'static [i32],
    pub kind: Kind,
    pub options: &'static [&'static str],
    pub handler: Handler,
}

/// `defineListeners()`'s registrations, in its order.
pub const REGISTRATIONS: [Registration; 7] = [
    Registration {
        single: true,
        ids: &[ENTRANCE],
        kind: Kind::Scenery,
        options: &["enter"],
        handler: Handler::Entrance,
    },
    Registration {
        single: true,
        ids: &[EXIT],
        kind: Kind::Scenery,
        options: &["leave"],
        handler: Handler::Exit,
    },
    Registration {
        single: false,
        ids: &STAIRS,
        kind: Kind::Scenery,
        options: &["walk-up", "walk-down"],
        handler: Handler::Stairs,
    },
    Registration {
        single: false,
        ids: &STEPPING_STONES,
        kind: Kind::Scenery,
        options: &["jump-from"],
        handler: Handler::SteppingStones,
    },
    Registration {
        single: false,
        ids: &VINES,
        kind: Kind::Scenery,
        options: &["chop-down"],
        handler: Handler::Vines,
    },
    Registration {
        single: true,
        ids: &[SANIBOCH],
        kind: Kind::Npc,
        options: &["pay"],
        handler: Handler::Pay,
    },
    Registration {
        single: false,
        ids: &LOGS,
        kind: Kind::Scenery,
        options: &["walk-across"],
        handler: Handler::Logs,
    },
];

impl Handler {
    /// The Kotlin lambda's class name.
    pub fn lambda(self) -> String {
        let n = match self {
            Handler::Entrance => 1,
            Handler::Exit => 2,
            Handler::Stairs => 3,
            Handler::SteppingStones => 4,
            Handler::Vines => 5,
            Handler::Pay => 6,
            Handler::Logs => 7,
        };
        format!("{CLASS}$defineListeners${n}")
    }
}

/// The node a lambda is given: the scenery (with its rotation) or the NPC.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Scenery {
        id: i32,
        location: Location,
        rotation: i32,
    },
    Npc(Node),
}

/// The anonymous Pulses of BrimhavenUtils.
#[derive(Clone, Debug, PartialEq)]
pub enum DungeonPulse {
    /// `handleSteppingStones`' `Pulse(3, player)` (`BrimhavenUtils$handleSteppingStones$2`):
    /// its `stage` and `direction` fields.
    Stones { stage: i32, direction: Direction },
    /// `handleVines`' `Pulse(3, player)` (`BrimhavenUtils$handleVines$1`):
    /// the vine.
    Vines {
        id: i32,
        location: Location,
        rotation: i32,
    },
    /// YanilleAgilityDungeonListeners' balancing ledge failure
    /// `Pulse(2, player)` (world::yanille_dungeon): its `diff`.
    YanilleLedge { diff: i32 },
}
impl DungeonPulse {
    pub fn class(&self) -> &'static str {
        match self {
            DungeonPulse::Stones { .. } => {
                "content.region.karamja.brimhaven.handlers.BrimhavenUtils$handleSteppingStones$2"
            }
            DungeonPulse::Vines { .. } => {
                "content.region.karamja.brimhaven.handlers.BrimhavenUtils$handleVines$1"
            }
            DungeonPulse::YanilleLedge { .. } => crate::world::yanille_dungeon::LEDGE_PULSE,
        }
    }
    pub fn delay(&self) -> i32 {
        match self {
            DungeonPulse::YanilleLedge { .. } => 2,
            _ => 3,
        }
    }
}

/// The calls these classes make outside themselves.
pub trait Host: ww::Host {
    /// InteractionListener `on(id or ids, type, options...)`: one
    /// registration.
    fn bd_listen(&mut self, r: &Registration) -> Result<()>;
    /// ContentAPI `getAttribute(player, key, default)` of a Boolean.
    fn attribute_flag(&mut self, key: &str, default: bool) -> Result<bool>;
    /// ContentAPI `removeAttribute(player, key)`.
    fn remove_flag(&mut self, key: &str) -> Result<()>;
    /// `achievementDiaryManager.getDiary(type).isComplete()`.
    fn diary_all_complete(&mut self, kind: usize) -> Result<bool>;
    /// `ClimbActionHandler.climb(player, animation, destination)` (no
    /// messages).
    fn bd_climb(&mut self, animation: Option<i32>, destination: Location) -> Result<()>;
    /// `player.dialogueInterpreter.open(id, npc, stage)`.
    fn open_npc_dialogue(&mut self, id: i32, npc: Node, stage: i32) -> Result<()>;
    /// `GameWorld.Pulser.submit(pulse)` of one of these pulses.
    fn submit_dungeon_pulse(&mut self, pulse: DungeonPulse) -> Result<()>;
    /// `player.pulseManager.run(pulse)` (PulseType.STANDARD).
    fn run_dungeon_pulse(&mut self, pulse: DungeonPulse) -> Result<()>;
    /// `SkillingTool.getHatchet(player)`: the tool's animation, if any.
    fn hatchet(&mut self) -> Result<Option<i32>>;
    /// `SceneryBuilder.replace(node, node.transform(id), ticks)`.
    fn replace_for(
        &mut self,
        id: i32,
        location: Location,
        rotation: i32,
        to: i32,
        ticks: i32,
    ) -> Result<bool>;
}

/// `defineListeners()`.
pub fn define_listeners<H: Host + ?Sized>(h: &mut H) -> Result<()> {
    for r in &REGISTRATIONS {
        h.bd_listen(r)?;
    }
    Ok(())
}

fn transform([x, y, z]: Location, dx: i32, dy: i32) -> Location {
    [x.wrapping_add(dx), y.wrapping_add(dy), z]
}

/// `Direction.get(value)` of a value 0 to 3.
fn cardinal(value: i32) -> Direction {
    match value & 3 {
        0 => Direction::North,
        1 => Direction::East,
        2 => Direction::South,
        _ => Direction::West,
    }
}

/// `Location.transform(direction)`: one step.
fn step(l: Location, d: Direction) -> Location {
    let (dx, dy) = match d {
        Direction::NorthWest => (-1, 1),
        Direction::North => (0, 1),
        Direction::NorthEast => (1, 1),
        Direction::West => (-1, 0),
        Direction::East => (1, 0),
        Direction::SouthWest => (-1, -1),
        Direction::South => (0, -1),
        Direction::SouthEast => (1, -1),
    };
    transform(l, dx, dy)
}

/// A lambda's body `(player, node) -> Boolean`: always true.
pub fn handle<H: Host + ?Sized>(h: &mut H, handler: Handler, node: Target) -> Result<bool> {
    let scenery = match node {
        Target::Scenery {
            id,
            location,
            rotation,
        } => Some((id, location, rotation)),
        Target::Npc(_) => None,
    };
    match handler {
        Handler::Entrance => {
            if h.attribute_flag(PAID, false)? || h.diary_all_complete(KARAMJA)? {
                h.bd_climb(Some(ag::CLIMB_UP), INSIDE)?;
                h.remove_flag(PAID)?;
            } else {
                h.npc_dialogue(
                    SANIBOCH,
                    "You can't go in there without paying!",
                    "NEUTRAL",
                    false,
                )?;
            }
        }
        Handler::Exit => h.teleport_location(OUTSIDE)?,
        Handler::Stairs => {
            let (id, _, _) = scenery.ok_or(ag::Error::Cast)?;
            stairs(h, id)?;
        }
        Handler::SteppingStones => {
            let (_, location, _) = scenery.ok_or(ag::Error::Cast)?;
            stepping_stones(h, location)?;
        }
        Handler::Vines => {
            let (id, location, rotation) = scenery.ok_or(ag::Error::Cast)?;
            vines(h, id, location, rotation)?;
        }
        Handler::Pay => {
            let Target::Npc(npc) = node else {
                return Err(ag::Error::Cast);
            };
            h.open_npc_dialogue(SANIBOCH, npc, PAY_STAGE)?;
        }
        Handler::Logs => {
            let (id, _, _) = scenery.ok_or(ag::Error::Cast)?;
            if h.level(AGILITY)? < 30 {
                h.message("You need an agility level of 30 to cross this.")?;
                return Ok(true);
            }
            let start = h.player_location()?;
            let end = if id == 5088 {
                [2687, 9506, 0]
            } else {
                [2682, 9506, 0]
            };
            ag::walk(
                h,
                Walk {
                    course_index: -1,
                    start,
                    end,
                    animation: Some(155),
                    experience: 0.0,
                    message: None,
                    infinite_run: false,
                },
            )?;
        }
    }
    Ok(true)
}

/// `BrimhavenUtils.handleStairs(node, player)`.
fn stairs<H: Host + ?Sized>(h: &mut H, id: i32) -> Result<()> {
    match id {
        5094 => h.bd_climb(None, [2643, 9594, 2]),
        5096 => h.bd_climb(None, [2649, 9591, 0]),
        5097 => {
            // Climb the stairs within Brimhaven Dungeon.
            h.diary_finish(KARAMJA, 1, 16)?;
            h.bd_climb(None, [2636, 9510, 2])
        }
        5098 => h.bd_climb(None, [2636, 9517, 0]),
        _ => Ok(()),
    }
}

/// `BrimhavenUtils.handleSteppingStones(player, node)`.
fn stepping_stones<H: Host + ?Sized>(h: &mut H, stone: Location) -> Result<()> {
    if h.level(AGILITY)? < 12 {
        h.message("You need an agility level of 12 to cross this.")?;
        return Ok(());
    }
    h.lock_for(12)?;
    let start = h.player_location()?;
    let m = ag::force_walk(
        h,
        -1,
        Some(start),
        Some(stone),
        Some(ag::animation(JUMP)),
        10,
        0.0,
        None,
        None,
    )?;
    let dir = m.fm.read().direction.ok_or(ag::Error::Null)?;
    let loc = h.player_location()?;
    h.logout_put(STONE_LOGOUT, Logout::Teleport(loc))?;
    h.submit_dungeon_pulse(DungeonPulse::Stones {
        stage: if dir == Direction::North { -1 } else { 0 },
        direction: dir,
    })
}

/// `BrimhavenUtils.handleVines(player, node)`.
fn vines<H: Host + ?Sized>(h: &mut H, id: i32, location: Location, rotation: i32) -> Result<()> {
    let level = 10i32.wrapping_add(id.wrapping_sub(5103).wrapping_mul(6));
    if h.level(WOODCUTTING)? < level {
        h.message(&format!(
            "You need a woodcutting level of {level} to chop down this vine."
        ))?;
        return Ok(());
    }
    let Some(animation) = h.hatchet()? else {
        h.message("You don't have an axe to cut these vines.")?;
        return Ok(());
    };
    h.player_animate(animation)?;
    h.run_dungeon_pulse(DungeonPulse::Vines {
        id,
        location,
        rotation,
    })
}

/// `BrimhavenUtils.getVineDestination(player, node)`.
pub fn vine_destination<H: Host + ?Sized>(
    h: &mut H,
    location: Location,
    rotation: i32,
) -> Result<Location> {
    if rotation % 2 != 0 {
        return Ok(if h.player_location()?[0] > location[0] {
            transform(location, -1, 0)
        } else {
            transform(location, 1, 0)
        });
    }
    Ok(if h.player_location()?[1] > location[1] {
        transform(location, 0, -1)
    } else {
        transform(location, 0, 1)
    })
}

/// A pulse's `pulse()`: whether it is done. The stepping stones' pulse
/// keeps its stage and direction.
pub fn pulse<H: Host + ?Sized>(h: &mut H, p: &mut DungeonPulse) -> Result<bool> {
    match p {
        DungeonPulse::Stones { stage, direction } => {
            let l = h.player_location()?;
            let was = *stage;
            *stage = was.wrapping_add(1);
            match was {
                1 => *direction = cardinal(direction.to_integer().wrapping_add(1)),
                3 => *direction = cardinal(direction.to_integer().wrapping_sub(1)),
                5 if *direction == Direction::North => return Ok(true),
                _ => {}
            }
            if *stage == 6 {
                h.diary_finish(KARAMJA, 1, 15)?;
            }
            let to = step(l, *direction);
            ag::force_walk(
                h,
                -1,
                Some(l),
                Some(to),
                Some(ag::animation(JUMP)),
                10,
                0.0,
                None,
                None,
            )?;
            Ok(*stage == 6)
        }
        DungeonPulse::Vines {
            id,
            location,
            rotation,
        } => {
            let (id, location, rotation) = (*id, *location, *rotation);
            if h.replace_for(id, location, rotation, 0, 2)? {
                let destination = vine_destination(h, location, rotation)?;
                h.lock_for(3)?;
                h.walking_reset()?;
                // Chop the vines to gain deeper access to Brimhaven Dungeon.
                h.diary_finish(KARAMJA, 1, 14)?;
                h.walking_add_path(destination[0], destination[1], true)?;
            }
            Ok(true)
        }
        DungeonPulse::YanilleLedge { diff } => crate::world::yanille_dungeon::ledge_fail(h, *diff),
    }
}

/// A pulse's `stop()`: the stepping stones' clears its logout listener
/// first; `super.stop()` (the running flag) is the runner's.
pub fn stop<H: Host + ?Sized>(h: &mut H, p: &DungeonPulse) -> Result<()> {
    if let DungeonPulse::Stones { .. } = p {
        h.logout_remove(STONE_LOGOUT)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stones_turn_through_the_cardinals() {
        assert_eq!(cardinal(Direction::North.to_integer() + 1), Direction::East);
        assert_eq!(cardinal(Direction::West.to_integer() + 1), Direction::North);
        assert_eq!(cardinal(Direction::North.to_integer() - 1), Direction::West);
        assert_eq!(step([10, 10, 0], Direction::SouthWest), [9, 9, 0]);
    }

    #[test]
    fn the_lambdas_are_numbered_in_order() {
        assert!(Handler::Pay.lambda().ends_with("$defineListeners$6"));
        assert_eq!(REGISTRATIONS.len(), 7);
    }
}
