//! The house staircases (`decoration/StaircasePlugin`): "climb",
//! "climb-up", "climb-down" and "remove-room" on the staircases
//! 13497-13506, "enter" on the dungeon entrance 13409, "climb" on the
//! oubliette's ladders 13328-13330, "open" on the trapdoors 13675-13677 and
//! "go-down" and "close" on their open forms 13678-13680 (with
//! "remove-room" on each), `climb` (the room on the other plane or in the
//! dungeon, its staircase built), its ClimbPohLadder dialogue
//! ("con:climbdial": "Climb Up." or "Climb Down." after a 1-tick world
//! pulse) and BuildDialogue ("con:nfroom": a skill or quest hall, the
//! dungeon stairs, an oubliette or a throne room built on the plane the
//! stairs lead to, the staircase's decoration carried over).
//!
//! Checked against fixtures/construction-house (the unchanged original on
//! JDK 11, cases flagged `stairs`). Every call outside this library is a
//! required [`Stairs`] service.
use super::{
    Error, Result,
    build::room_exits,
    furnish::{chunk_coords, idx, is_in_dungeon, room_named, room_slot},
    house::Room,
    rooms::{Next, Rooms, available_rotations, build_room},
    visit::{self, House},
};
use crate::world::{
    doors::{Handle as Scenery, Location},
    dynamic_region,
};

/// The plugin's class, as the class scan names it.
pub const CLASS: &str = "content.global.skill.construction.decoration.StaircasePlugin";
/// ClimbPohLadder's and BuildDialogue's keys.
pub const CLIMB_DIALOGUE: &str = "con:climbdial";
pub const BUILD_DIALOGUE: &str = "con:nfroom";
/// The staircases (13497-13502 straight, 13503-13506 spiral).
pub const STAIRCASES: std::ops::RangeInclusive<i32> = 13497..=13506;
/// The dungeon entrance.
pub const DUNGEON_ENTRANCE: i32 = 13409;
/// The oubliette's ladders.
pub const LADDERS: std::ops::RangeInclusive<i32> = 13328..=13330;
/// The trapdoors (13675-13677 closed, 13678-13680 open).
pub const TRAPDOORS: std::ops::RangeInclusive<i32> = 13675..=13680;
/// The world pulses ClimbPohLadder submits: climbing up, climbing down.
pub const CLIMB_UP_PULSE: &str =
    "content.global.skill.construction.decoration.StaircasePlugin$ClimbPohLadder$1";
pub const CLIMB_DOWN_PULSE: &str =
    "content.global.skill.construction.decoration.StaircasePlugin$ClimbPohLadder$2";

/// The systems the staircases reach outside this library.
pub trait Stairs: Rooms {
    /// `SceneryBuilder.replace(object, object.transform(id), ticks)` (no
    /// restore when `ticks` is None).
    fn replace_transformed(&mut self, object: &Scenery, id: i32, ticks: Option<i32>) -> Result<()>;
    /// `interpreter.sendPlainMessage(false, lines)`.
    fn plain_lines(&mut self, player: &Self::P, lines: &[&str]) -> Result<()>;
    /// `getDialogueInterpreter().open("con:remove", null, pos, plane)`.
    fn open_removal_at(&mut self, player: &Self::P, pos: [i32; 2], plane: i32) -> Result<()>;
    /// `getDialogueInterpreter().addAction(...)`: [`removal_action`] with
    /// the position and plane when an option is chosen.
    fn add_removal_action(&mut self, player: &Self::P, pos: [i32; 2], z: i32) -> Result<()>;
    /// `getDialogueInterpreter().open("con:climbdial", house, object)`.
    fn open_climb_dialogue(&mut self, player: &Self::P, object: &Scenery) -> Result<()>;
    /// `getDialogueInterpreter().open("con:nfroom", plane, x, y, room,
    /// object)`.
    fn open_build_dialogue(
        &mut self,
        player: &Self::P,
        build: Nfroom,
        object: &Scenery,
    ) -> Result<()>;
    /// `GameWorld.getPulser().submit(new Pulse(1) {...})`: [`climb`] with
    /// `dz` when it runs.
    fn submit_climb(&mut self, player: &Self::P, dz: i32, object: &Scenery) -> Result<()>;
    /// The open staircase dialogue's `end()`.
    fn end_stairs_dialogue(&mut self, player: &Self::P) -> Result<()>;
}

/// Whether `newInstance` puts the plugin on `option` of scenery `id`.
pub fn registered(id: i32, option: &str) -> bool {
    if STAIRCASES.contains(&id) {
        return matches!(option, "climb" | "climb-up" | "climb-down" | "remove-room");
    }
    if id == DUNGEON_ENTRANCE {
        return matches!(option, "enter" | "remove-room");
    }
    if LADDERS.contains(&id) {
        return matches!(option, "climb" | "remove-room");
    }
    if TRAPDOORS.contains(&id) {
        return match option {
            "open" => id < 13678,
            "go-down" | "close" => id >= 13678,
            "remove-room" => true,
            _ => false,
        };
    }
    false
}

fn object_id(object: &Scenery) -> i32 {
    object.read().id
}

/// StaircasePlugin.handle.
pub fn handle<H: Stairs>(
    host: &mut H,
    player: &H::P,
    object: &Scenery,
    option: &str,
) -> Result<bool> {
    let Some(house) = host.entry_house(player)? else {
        host.message(player, "You're not in your house right now (REPORT).")?;
        return Ok(true);
    };
    let id = object_id(object);
    match option {
        "open" => {
            host.replace_transformed(object, id + 3, Some(200))?;
            Ok(true)
        }
        "close" => {
            host.replace_transformed(object, id - 3, None)?;
            Ok(true)
        }
        "remove-room" => {
            let at = host.location(player)?.ok_or(Error::Null)?;
            let (cx, cy, .., z) = chunk_coords(&at);
            let own = host.own_house(player)?;
            if !own.manager.read().building_mode {
                host.message(player, "You can only do this in building mode.")?;
                return Ok(true);
            }
            if is_in_dungeon(host, &own, player)? {
                host.open_removal_at(player, [cx, cy], 0)?;
            } else if id == DUNGEON_ENTRANCE || TRAPDOORS.contains(&id) {
                host.open_removal_at(player, [cx, cy], 3)?;
            } else {
                host.send_options(
                    player,
                    "Remove which room?",
                    &["Room Above", "Room Below", "Cancel"],
                )?;
                host.add_removal_action(player, [cx, cy], z)?;
            }
            Ok(true)
        }
        "climb" => {
            let own = host.own_house(player)?;
            if is_in_dungeon(host, &own, player)? {
                climb_in(host, player, 1, &house, object)?;
                return Ok(true);
            }
            if object.read().location.coordinates()[2] > 0 {
                climb_in(host, player, -1, &house, object)?;
                return Ok(true);
            }
            host.open_climb_dialogue(player, object)?;
            Ok(true)
        }
        "climb-up" => {
            climb_in(host, player, 1, &house, object)?;
            Ok(true)
        }
        "enter" | "climb-down" | "go-down" => {
            climb_in(host, player, -1, &house, object)?;
            Ok(true)
        }
        _ => Ok(false),
    }
}

/// The "Remove which room?" action: the room above (child 2) or below
/// (child 3, the dungeon below the ground plane).
pub fn removal_action<H: Stairs>(
    host: &mut H,
    player: &H::P,
    pos: [i32; 2],
    z: i32,
    button: i32,
) -> Result<()> {
    match button {
        2 => host.open_removal_at(player, pos, z + 1),
        3 if z - 1 == -1 => host.open_removal_at(player, pos, 3),
        3 => host.open_removal_at(player, pos, z - 1),
        _ => Ok(()),
    }
}

/// `climb(player, z, house, object)` with the house the player entered
/// (`poh_entry`); none is the original's NPE.
pub fn climb<H: Stairs>(host: &mut H, player: &H::P, dz: i32, object: &Scenery) -> Result<()> {
    let house = host.entry_house(player)?.ok_or(Error::Null)?;
    climb_in(host, player, dz, &house, object)
}

/// Whether the player stands in the house's dungeon region.
fn in_region_of_dungeon<H: Stairs>(host: &mut H, house: &House, l: &Location) -> Result<bool> {
    let region = host.region_at(l)?;
    Ok(house.regions().dungeon.is_some_and(|d| d.same(&region)))
}

fn climb_in<H: Stairs>(
    host: &mut H,
    player: &H::P,
    dz: i32,
    house: &House,
    object: &Scenery,
) -> Result<()> {
    let l = host.location(player)?.ok_or(Error::Null)?;
    let (x, y, .., z) = chunk_coords(&l);
    let mut plane = z + dz;
    let current = room_slot(&house.manager.read(), z, x, y)?.clone();
    let in_dungeon = in_region_of_dungeon(host, house, &l)?;
    if plane < 0 {
        plane = 3;
    } else if in_dungeon && plane == 1 {
        plane = 0;
    }
    let room = room_slot(&house.manager.read(), plane, x, y)?.clone();
    if room.as_ref().is_none_or(|r| r.properties().roof) {
        let own = host.own_house(player)?;
        if visit::is_in_house(host, &own, player)? && own.manager.read().building_mode {
            let build = Nfroom {
                stage: 0,
                plane,
                x,
                y,
                room: current,
                stairs: object_id(object),
            };
            host.open_build_dialogue(player, build, object)?;
        } else {
            host.message(player, "This doesn't seem to lead anywhere.")?;
        }
        return Ok(());
    }
    let [lx, ly, lz] = l.coordinates();
    let (local_x, local_y) = (lx & 63, ly & 63);
    let regions = house.regions();
    let destination = if in_dungeon {
        let base = dynamic_region::base_location(&regions.house.ok_or(Error::Null)?);
        let [bx, by, _] = base.coordinates();
        Location::new(bx + local_x, by + local_y, 0)
    } else if plane == 3 {
        let base = dynamic_region::base_location(&regions.dungeon.ok_or(Error::Null)?);
        let [bx, by, _] = base.coordinates();
        Location::new(bx + local_x, by + local_y, 0)
    } else {
        Location::new(lx, ly, lz + dz)
    };
    // house.getRoom(destination): plane 3 in the dungeon region.
    let (rx, ry, .., mut rz) = chunk_coords(&destination);
    if in_region_of_dungeon(host, house, &destination)? {
        rz = 3;
    }
    let built = {
        let m = house.manager.read();
        let r = room_slot(&m, rz, rx, ry)?.as_ref().ok_or(Error::Null)?;
        r.stairs()
            .is_some_and(|s| r.hotspots[s].decoration_index > -1)
    };
    if built {
        host.set_teleport(player, Some(destination))
    } else {
        host.message(player, "This doesn't seem to lead anywhere.")
    }
}

/// ClimbPohLadder.open.
pub fn climb_open<H: Stairs>(host: &mut H, player: &H::P) -> Result<()> {
    host.send_options(
        player,
        "What would you like to do?",
        &["Climb Up.", "Climb Down."],
    )
}

/// ClimbPohLadder.handle (stage 0): a 1-tick lock and the climb a tick
/// later, then `end()`.
pub fn climb_handle<H: Stairs>(
    host: &mut H,
    player: &H::P,
    object: &Scenery,
    button: i32,
) -> Result<()> {
    let dz = match button {
        1 => 1,
        2 => -1,
        _ => return Ok(()),
    };
    host.lock(player, 1)?;
    host.submit_climb(player, dz, object)?;
    host.end_stairs_dialogue(player)
}

/// BuildDialogue's fields between its screens.
#[derive(Clone, Debug)]
pub struct Nfroom {
    pub stage: i32,
    pub plane: i32,
    pub x: i32,
    pub y: i32,
    /// The room the player stands in (`rooms[z][x][y]`).
    pub room: Option<Room>,
    /// The stairs object's id.
    pub stairs: i32,
}

const OPTIONS: &str = "Select an option";

impl Nfroom {
    fn room(&self) -> Result<&Room> {
        self.room.as_ref().ok_or(Error::Null)
    }

    /// BuildDialogue.open.
    pub fn open<H: Stairs>(&mut self, host: &mut H, player: &H::P) -> Result<()> {
        self.stage = 0;
        const FIRST: &str = "These stairs don't seem to lead anywhere. Do you";
        if LADDERS.contains(&self.stairs) {
            host.plain_lines(player, &[FIRST, "want to build a throne room upstairs?"])?;
            self.stage = 5;
            return Ok(());
        }
        if self.plane == 3 {
            let second = if self.room()?.properties().name == "THRONE_ROOM" {
                "want to build an Oubilette?"
            } else {
                "want to build a dungeon room?"
            };
            return host.plain_lines(player, &[FIRST, second]);
        }
        host.plain_lines(player, &[FIRST, "want to build a room at the top?"])
    }

    /// BuildDialogue.handle.
    pub fn handle<H: Stairs>(&mut self, host: &mut H, player: &H::P, button: i32) -> Result<Next> {
        let dungeon = self.plane == 3;
        match self.stage {
            0 => {
                host.send_options(player, OPTIONS, &["Yes", "No"])?;
                self.stage = 1;
                Ok(Next::Open)
            }
            1 => {
                if button != 1 {
                    return Ok(Next::End);
                }
                if self.room()?.properties().name == "THRONE_ROOM" {
                    return self.build(host, player, "OUBILETTE", After, "doesn't fit.");
                }
                if dungeon {
                    host.send_options(
                        player,
                        OPTIONS,
                        &["Skill Hall", "Quest Hall", "Dungeon Stairs"],
                    )?;
                } else {
                    host.send_options(player, OPTIONS, &["Skill Hall", "Quest Hall"])?;
                }
                self.stage = 2;
                Ok(Next::Open)
            }
            2 => {
                if dungeon && button == 3 {
                    self.stage = 3;
                    return self.handle(host, player, 1);
                }
                let name = match (self.plane == 3, button == 2) {
                    (true, true) => "QUEST_HALL",
                    (true, false) => "SKILL_HALL",
                    (false, true) => "QUEST_HALL_2",
                    (false, false) => "SKILL_HALL_2",
                };
                self.build(host, player, name, Before, "doesn't seem to fit.")
            }
            3 => match button {
                1 => self.build(host, player, "DUNGEON_STAIRS", One, "doesn't fit."),
                2 => Ok(Next::End),
                _ => Ok(Next::Open),
            },
            4 => Ok(Next::End),
            5 => {
                host.send_options(player, OPTIONS, &["Yes", "No"])?;
                self.stage = 6;
                Ok(Next::Open)
            }
            6 => match button {
                1 => self.build(host, player, "THRONE_ROOM", After, "doesn't fit."),
                2 => Ok(Next::End),
                _ => Ok(Next::Open),
            },
            _ => Ok(Next::Open),
        }
    }

    /// `Room.create(player, properties)`, turned as the room the player
    /// stands in when the rotations allow it, then built (the house
    /// reloaded) with the staircase's decoration set before or after.
    fn build<H: Stairs>(
        &mut self,
        host: &mut H,
        player: &H::P,
        properties: &str,
        when: Stairway,
        refusal: &str,
    ) -> Result<Next> {
        let house = host.own_house(player)?;
        let mut r = {
            let m = house.manager.read().clone();
            m.create_room(host, room_named(properties))?
        };
        let exits = host.with_world(|w, _| room_exits(w, &r))?;
        let directions = available_rotations(host, player, exits, self.x, self.y)?;
        let rotation = self.room()?.rotation;
        if !directions.contains(&Some(rotation)) {
            host.plain_message(
                player,
                &format!("The room you're trying to build {refusal}"),
            )?;
            self.stage = 4;
            return Ok(Next::Open);
        }
        r.rotation = rotation;
        let index = {
            let current = self.room()?;
            current
                .stairs()
                .map_or(-1, |s| current.hotspots[s].decoration_index)
        };
        if when == Before {
            let s = r.stairs().ok_or(Error::Null)?;
            r.hotspots[s].decoration_index = index;
        }
        let exits = host.with_world(|w, _| room_exits(w, &r))?;
        build_room(host, player, r, (self.plane, self.x, self.y), exits, true)?;
        let index = match when {
            Before => return Ok(Next::End),
            After => index,
            One => 1,
        };
        // `r.getStairs().setDecorationIndex(index)` on the stored room.
        let mut m = house.manager.write();
        let stored = m
            .rooms
            .get_mut(idx(self.plane)?)
            .and_then(|p| p.get_mut(usize::try_from(self.x).ok()?))
            .and_then(|c| c.get_mut(usize::try_from(self.y).ok()?))
            .ok_or(Error::Index)?
            .as_mut()
            .ok_or(Error::Null)?;
        let s = stored.stairs().ok_or(Error::Null)?;
        stored.hotspots[s].decoration_index = index;
        Ok(Next::End)
    }
}

/// When BuildDialogue sets the new room's staircase decoration.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Stairway {
    /// The current staircase's, before `buildRoom`.
    Before,
    /// The current staircase's, after `buildRoom` (and its reload).
    After,
    /// Decoration 1, after `buildRoom` (the dungeon stairs' TODO).
    One,
}
use Stairway::{After, Before, One};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registrations() {
        assert!(registered(13497, "climb"));
        assert!(registered(13506, "remove-room"));
        assert!(!registered(13409, "climb"));
        assert!(registered(13409, "enter"));
        assert!(registered(13675, "open"));
        assert!(!registered(13678, "open"));
        assert!(registered(13680, "go-down"));
        assert!(registered(13329, "climb"));
        assert!(!registered(13329, "climb-up"));
        for name in [
            "OUBILETTE",
            "THRONE_ROOM",
            "DUNGEON_STAIRS",
            "SKILL_HALL_2",
            "QUEST_HALL",
        ] {
            room_named(name);
        }
    }
}
