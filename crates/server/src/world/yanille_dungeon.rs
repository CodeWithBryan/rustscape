//! The Yanille Agility Dungeon's listeners, ported from the pinned
//! `content/region/kandarin/yanille/handlers/YanilleAgilityDungeon.kt`
//! (`YanilleAgilityDungeonListeners`: the zone `YanilleAgilityDungeon`'s
//! configure, the ladders 1728, 1729 and 2316, the rubble 2317 and 2318,
//! the balancing ledges 35969 and 2303 with their failure `Pulse(2,
//! player)`, and the sinister chest 377 and 378). Checked by the agility
//! corpus (`fixtures/agility`). `SalarinTwistedNPC`, in the same file, is
//! compiled there and not ported.
//!
//! Every call outside the class is a [`Host`] method; the walks and the
//! failure are `AgilityHandler`'s (world::agility).
use crate::world::agility::{self as ag, Result, Walk};
use crate::world::agility_brimhaven as br;
use crate::world::brimhaven_dungeon::{self as bd, DungeonPulse};
use crate::world::force_movement::{Direction, Location, Priority};

/// The listener class (`scan.contentInterfaces`).
pub const CLASS: &str = "content.region.kandarin.yanille.handlers.YanilleAgilityDungeonListeners";
/// The MapZone `defineListeners` configures, its name and borders.
pub const ZONE_CLASS: &str = "content.region.kandarin.yanille.handlers.YanilleAgilityDungeon";
pub const ZONE_NAME: &str = "Yanille agility";
pub const ZONE_BORDERS: [i32; 4] = [2544, 9481, 2631, 9587];
/// The failure pulse's class.
pub const LEDGE_PULSE: &str = "content.region.kandarin.yanille.handlers.YanilleAgilityDungeonListeners$handleBalancingLedge$1";
/// `Skills.AGILITY`.
pub const AGILITY: i32 = 16;
/// `Items.SINISTER_KEY_993`.
pub const SINISTER_KEY: i32 = 993;
/// `SINISTER_CHEST_HERBS`: id and amount, in order.
pub const HERBS: [(i32, i32); 6] = [(205, 2), (207, 3), (209, 1), (211, 1), (213, 1), (219, 1)];
/// `ClimbActionHandler.CLIMB_UP` and `CLIMB_DOWN`.
pub const CLIMB_UP: i32 = 828;
pub const CLIMB_DOWN: i32 = 827;

/// One of `defineListeners`' lambdas, in its order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Handler {
    LadderDown,
    LadderUp,
    LadderOut,
    Rubble,
    Ledge,
    ChestOpen,
    ChestSearch,
    ChestShut,
}

/// One `on(...)` registration: one id (`on`) or an array (`on_ids`), its
/// options and lambda; every one is `IntType.SCENERY`.
pub struct Registration {
    pub single: bool,
    pub ids: &'static [i32],
    pub options: &'static [&'static str],
    pub handler: Handler,
}

/// `defineListeners()`'s registrations, in its order.
pub const REGISTRATIONS: [Registration; 8] = [
    Registration {
        single: true,
        ids: &[1728],
        options: &["climb-down"],
        handler: Handler::LadderDown,
    },
    Registration {
        single: true,
        ids: &[1729],
        options: &["climb-up"],
        handler: Handler::LadderUp,
    },
    Registration {
        single: true,
        ids: &[2316],
        options: &["climb-up"],
        handler: Handler::LadderOut,
    },
    Registration {
        single: false,
        ids: &[2318, 2317],
        options: &["climb-up", "climb-down"],
        handler: Handler::Rubble,
    },
    Registration {
        single: false,
        ids: &[35969, 2303],
        options: &["walk-across"],
        handler: Handler::Ledge,
    },
    Registration {
        single: true,
        ids: &[377],
        options: &["open"],
        handler: Handler::ChestOpen,
    },
    Registration {
        single: true,
        ids: &[378],
        options: &["search"],
        handler: Handler::ChestSearch,
    },
    Registration {
        single: true,
        ids: &[378],
        options: &["shut"],
        handler: Handler::ChestShut,
    },
];

impl Handler {
    /// The Kotlin lambda's class name.
    pub fn lambda(self) -> String {
        let n = match self {
            Handler::LadderDown => 1,
            Handler::LadderUp => 2,
            Handler::LadderOut => 3,
            Handler::Rubble => 4,
            Handler::Ledge => 5,
            Handler::ChestOpen => 6,
            Handler::ChestSearch => 7,
            Handler::ChestShut => 8,
        };
        format!("{CLASS}$defineListeners${n}")
    }
}

/// The clicked scenery.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Target {
    pub id: i32,
    pub location: Location,
    pub rotation: i32,
}

/// The calls the class makes outside itself.
pub trait Host: bd::Host + br::BrimHost {
    /// InteractionListener `on(id or ids, SCENERY, options...)`.
    fn ya_listen(&mut self, r: &Registration) -> Result<()>;
    /// `ZoneBuilder.configure(YanilleAgilityDungeon())`'s new zone, before
    /// its uid and borders.
    fn ya_zone(&mut self) -> Result<()>;
    /// `player.inventory.freeSlots()`.
    fn free_slots(&mut self) -> Result<i32>;
    /// ContentAPI `applyPoison(player, player, severity)`.
    fn poison_self(&mut self, severity: i32) -> Result<()>;
    /// ContentAPI `addItemOrDrop(player, id, amount)`.
    fn add_item_or_drop(&mut self, id: i32, amount: i32) -> Result<()>;
}

/// `defineListeners()`: the zone, then the registrations.
pub fn define_listeners<H: Host + ?Sized>(h: &mut H) -> Result<()> {
    // ZoneBuilder.configure(zone): setUid(name.hashCode()), configure().
    h.ya_zone()?;
    h.zone_uid(crate::world::zones::string_hash(ZONE_NAME))?;
    h.zone_register(ZONE_BORDERS)?;
    for r in &REGISTRATIONS {
        h.ya_listen(r)?;
    }
    Ok(())
}

fn steps(d: Direction) -> (i32, i32) {
    match d {
        Direction::NorthWest => (-1, 1),
        Direction::North => (0, 1),
        Direction::NorthEast => (1, 1),
        Direction::West => (-1, 0),
        Direction::East => (1, 0),
        Direction::SouthWest => (-1, -1),
        Direction::South => (0, -1),
        Direction::SouthEast => (1, -1),
    }
}

/// A lambda's body `(player, node) -> Boolean`: always true.
pub fn handle<H: Host + ?Sized>(h: &mut H, handler: Handler, node: Target) -> Result<bool> {
    match handler {
        Handler::LadderDown => h.teleport_location([2620, 9565, 0])?,
        Handler::LadderUp => h.teleport_location([2620, 9496, 0])?,
        Handler::LadderOut => h.teleport_location([2569, 9525, 0])?,
        Handler::Rubble => {
            if h.level(AGILITY)? < 67 {
                h.send_dialogue("You need an Agility level of at least 67 in order to do this.")?;
                return Ok(true);
            }
            let up = node.id == 2317;
            let loc = if up { [2615, 9503, 0] } else { [2617, 9572, 0] };
            h.climb_animated(if up { CLIMB_UP } else { CLIMB_DOWN }, loc)?;
            h.message(&format!(
                "You climb {} the pile of rubble...",
                if up { "up" } else { "down" }
            ))?;
            h.add_experience(AGILITY, 5.5)?;
        }
        Handler::Ledge => ledge(h, node.location)?,
        Handler::ChestOpen => chest(h, node)?,
        Handler::ChestSearch => h.message("The chest is empty.")?,
        Handler::ChestShut => {}
    }
    Ok(true)
}

/// `handleBalancingLedge(player, scenery)`.
fn ledge<H: Host + ?Sized>(h: &mut H, scenery: Location) -> Result<()> {
    if h.level(AGILITY)? < 40 {
        h.send_dialogue("You need an Agility level of at least 40 in order to do this.")?;
        return Ok(());
    }
    let dir = crate::world::agility_pyramid::logical_direction(h.player_location()?, scenery);
    let diff = if h.player_location()?[1] == 9512 {
        0
    } else {
        1
    };
    let mut end = scenery;
    let mut xp = 0.0;
    if ag::has_failed(h, 40, 0.01)? {
        h.lock_for(3)?;
        h.submit_dungeon_pulse(DungeonPulse::YanilleLedge { diff })?;
    } else {
        xp = 22.5;
        let (dx, dy) = steps(dir);
        end = [
            scenery[0].wrapping_add(dx.wrapping_mul(7)),
            scenery[1].wrapping_add(dy.wrapping_mul(7)),
            scenery[2],
        ];
    }
    let start = h.player_location()?;
    ag::walk(
        h,
        Walk {
            course_index: -1,
            start,
            end,
            animation: Some(157 - diff),
            experience: xp,
            message: None,
            infinite_run: false,
        },
    )
}

/// The failure pulse's `pulse()`: `AgilityHandler.fail(player, 1, (2572,
/// 9570, 0), Animation.create(761 - diff), RandomFunction.random(1, 3),
/// "You lost your balance!")`, done.
pub fn ledge_fail<H: bd::Host + ?Sized>(h: &mut H, diff: i32) -> Result<bool> {
    let hit = crate::world::agility_shortcuts::ShortcutHost::random_range(h, 1, 3)?;
    ag::fail(
        h,
        [2572, 9570, 0],
        Some((761 - diff, Priority::Mid)),
        hit,
        Some("You lost your balance!"),
    )?;
    Ok(true)
}

/// The sinister chest's "open".
fn chest<H: Host + ?Sized>(h: &mut H, node: Target) -> Result<()> {
    if !h.inventory_contains(SINISTER_KEY, 1)? {
        h.message("The chest is locked.")?;
        return Ok(());
    }
    if h.free_slots()? == 0 {
        h.message("You don't have enough inventory space.")?;
        return Ok(());
    }
    h.lock_for(1)?;
    if h.inventory_remove(SINISTER_KEY, 1)? {
        h.message("You unlock the chest with your key...")?;
        h.message("A foul gas seeps from the chest")?;
        h.poison_self(2)?;
        for (id, amount) in HERBS {
            h.add_item_or_drop(id, amount)?;
        }
        h.replace_for(
            node.id,
            node.location,
            node.rotation,
            node.id.wrapping_add(1),
            5,
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lambdas_are_numbered_in_order() {
        assert!(Handler::ChestOpen.lambda().ends_with("$defineListeners$6"));
        assert!(Handler::ChestShut.lambda().ends_with("$defineListeners$8"));
        assert_eq!(steps(Direction::South), (0, -1));
    }
}
