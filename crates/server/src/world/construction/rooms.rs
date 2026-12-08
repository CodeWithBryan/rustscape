//! Adding and removing rooms: ConstructionInterface's on(402) room list,
//! BuildRoomDialogue ("con:room": the level, coin, boundary, plane and
//! dungeon checks, the rotations the neighbouring room allows, the ghost
//! room drawn from the template chunk's build hotspots, the purchase),
//! `BuildingUtils.buildRoom` (the roof put over a chamber below the top
//! plane, the house reloaded), `getAvailableRotations`,
//! `getExitRequirements` and RemovalDialogue ("con:remove").
//!
//! The dialogue screens are the [`Rooms`] host's; the state each dialogue
//! object keeps between its screens is [`RoomBuild`] and [`Removal`].
//! Every effect on the scene is `scenery`'s over the host's world.
//! Checked by fixtures/construction-house.
use super::{
    CONSTRUCTION, Error, Result,
    build::{dynamic_error, is_door_hotspot, room_exits},
    furnish::{
        Furnish, Level, chunk_coords, idx, is_in_dungeon, room_named, room_position, room_slot,
    },
    house::{Manager, Room},
    tables,
    visit::{self, House},
};
use crate::world::{
    chunk, doors::Handle as Scenery, doors::Location, dynamic_region, scenery, scenery_node,
};

/// ConstructionInterface's first room button (index = button - 160).
pub const FIRST_ROOM_BUTTON: i32 = 160;
/// The coins BuildRoomDialogue takes.
pub const COINS: i32 = 995;
/// BuildRoomDialogue's and RemovalDialogue's keys.
pub const ROOM_DIALOGUE: &str = "con:room";
pub const REMOVAL_DIALOGUE: &str = "con:remove";
/// BuildRoomDialogue's options.
const ROOM_OPTIONS: [&str; 4] = [
    "Rotate clockwise",
    "Rotate anticlockwise",
    "Build",
    "Cancel",
];
/// DialoguePlugin.options' title.
const OPTIONS_TITLE: &str = "Select an Option";

/// What the room dialogues need beyond furnishing.
pub trait Rooms: Furnish {
    /// `interpreter.sendPlainMessage(false, text)`.
    fn plain_message(&mut self, player: &Self::P, text: &str) -> Result<()>;
    /// `interpreter.sendOptions(title, options)`.
    fn send_options(&mut self, player: &Self::P, title: &str, options: &[&str]) -> Result<()>;
    /// `dialogueInterpreter.open("con:room", RoomProperties.values()[index])`.
    fn open_room_dialogue(&mut self, player: &Self::P, properties: usize) -> Result<()>;
}

/// ConstructionInterface's on(402): a room button opens BuildRoomDialogue.
pub fn room_button<R: Rooms>(host: &mut R, player: &R::P, button: i32) -> Result<bool> {
    let index = button - FIRST_ROOM_BUTTON;
    if index > -1 && (index as usize) < tables::ROOMS.len() {
        host.open_room_dialogue(player, index as usize)?;
    }
    Ok(true)
}

/// BuildRoomDialogue's fields between its screens.
#[derive(Clone)]
pub struct RoomBuild {
    pub stage: i32,
    /// The door hotspot (`con:hsobject`).
    pub door: Option<Scenery>,
    /// The rotations, NORTH, EAST, SOUTH, WEST (None: not allowed).
    pub directions: [Option<i32>; 4],
    pub exits: [bool; 4],
    pub index: usize,
    /// The ghost room's objects.
    pub boundaries: Vec<Scenery>,
    pub room: Option<Room>,
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

/// What a dialogue's `handle` asks for after its screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Next {
    /// `return true` with the dialogue left open.
    Open,
    /// `end()`, then `return true`.
    End,
    /// `return false`.
    Unhandled,
}

/// `BuildingUtils.getExitRequirements(player, z, roomX, roomY)`: the exit
/// facing the player's room is required (east, south, west, north).
fn exit_requirements<R: Rooms>(host: &mut R, player: &R::P, x: i32, y: i32) -> Result<[i32; 4]> {
    let at = host.location(player)?.ok_or(Error::Null)?;
    let (pcx, pcy, ..) = chunk_coords(&at);
    let (dx, dy) = (x - pcx, y - pcy);
    let mut exits = [0; 4];
    if dx > 0 {
        exits[2] = 1;
    } else if dx < 0 {
        exits[0] = 1;
    } else if dy > 0 {
        exits[1] = 1;
    } else if dy < 0 {
        exits[3] = 1;
    }
    Ok(exits)
}

/// `BuildingUtils.getAvailableRotations(player, exits, z, roomX, roomY)`.
pub fn available_rotations<R: Rooms>(
    host: &mut R,
    player: &R::P,
    exits: [bool; 4],
    x: i32,
    y: i32,
) -> Result<[Option<i32>; 4]> {
    let mut directions = [None; 4];
    let mut exit = exits;
    let info = exit_requirements(host, player, x, y)?;
    for (i, direction) in directions.iter_mut().enumerate() {
        let success = (0..4).all(|j| !((info[j] == 1 && !exit[j]) || (info[j] == -1 && exit[j])));
        if success {
            // BuildingUtils.DIRECTIONS: NORTH, EAST, SOUTH, WEST.
            *direction = Some(i as i32);
        }
        for (j, value) in exits.iter().enumerate() {
            exit[(j + i + 1) % 4] = *value;
        }
    }
    Ok(directions)
}

/// `inBounds()`: within the ground plane's rectangle, or the house is not
/// yet as wide (or high) as the level allows.
fn in_bounds<R: Rooms>(host: &mut R, player: &R::P, m: &Manager, x: i32, y: i32) -> Result<bool> {
    let (bx, by, width, height) = m.boundaries();
    let level = host.player_static_level(player, CONSTRUCTION)?;
    let max = Manager::maximum_dimension(&mut Level(level))?;
    if (x < bx || x >= bx + width) && width >= max {
        return Ok(false);
    }
    if (y < by || y >= by + height) && height >= max {
        return Ok(false);
    }
    Ok(true)
}

impl RoomBuild {
    /// A new dialogue object (`newInstance`) at `stage`.
    pub fn stopped(stage: i32) -> Self {
        RoomBuild {
            stage,
            door: None,
            directions: [None; 4],
            exits: [false; 4],
            index: 0,
            boundaries: Vec::new(),
            room: None,
            x: 0,
            y: 0,
            z: 0,
        }
    }

    /// `open(args)` with `args[0]` the room's properties (always true).
    pub fn open<R: Rooms>(host: &mut R, player: &R::P, properties: usize) -> Result<Self> {
        let mut this = Self::stopped(0);
        host.close_interface(player)?;
        let props = &tables::ROOMS[properties];
        let refuse = |host: &mut R, mut this: Self, text: &str| {
            host.plain_message(player, text)?;
            this.stage = 2;
            Ok(this)
        };
        if host.player_static_level(player, CONSTRUCTION)? < props.level {
            let text = format!(
                "You need a Construction level of {} to buy this room.",
                props.level
            );
            return refuse(host, this, &text);
        }
        if !host.contains(player, COINS, props.cost)? {
            let text = format!("You need {} coins to buy this room.", props.cost);
            return refuse(host, this, &text);
        }
        this.door = host.hotspot_object(player)?;
        let door = this.door.clone().ok_or(Error::Null)?;
        let [x, y] = room_position(host, player, &door)?.ok_or(Error::Null)?;
        this.x = x;
        this.y = y;
        let house = host.own_house(player)?;
        let m = house.manager.read().clone();
        if !in_bounds(host, player, &m, x, y)? {
            return refuse(host, this, "Your house is too large. TODO: correct message");
        }
        let at = host.location(player)?.ok_or(Error::Null)?;
        this.z = at.coordinates()[2];
        if this.z != 0 {
            let below = room_slot(&m, this.z - 1, x, y)?;
            if below.as_ref().is_none_or(|r| r.properties().land) {
                return refuse(
                    host,
                    this,
                    "You can't build a room here, you need a room to build on.",
                );
            }
        }
        if is_in_dungeon(host, &house, player)? {
            if props.land {
                return refuse(host, this, "You can't build this room inside your dungeon.");
            }
            this.z = 3;
        } else if props.dungeon {
            return refuse(host, this, "You can only build this room in your dungeon.");
        }
        if props.land && this.z != 0 {
            return refuse(host, this, "A garden can only be on ground floor.");
        }
        let room = m.create_room(host, properties)?;
        // `room.getExits(Direction.NORTH)`: a new room faces north.
        this.exits = host.with_world(|w, _| room_exits(w, &room))?;
        this.room = Some(room);
        this.index = 0;
        this.directions = available_rotations(host, player, this.exits, x, y)?;
        while this.directions[this.index].is_none() {
            this.index += 1;
            if this.index == this.directions.len() {
                return refuse(host, this, "There's no space to build this room.");
            }
        }
        host.send_options(player, OPTIONS_TITLE, &ROOM_OPTIONS)?;
        this.stage = 1;
        this.draw_ghost_room(host, player)?;
        Ok(this)
    }

    /// `handle(interfaceId, buttonId)`.
    pub fn handle<R: Rooms>(&mut self, host: &mut R, player: &R::P, button: i32) -> Result<Next> {
        match self.stage {
            1 => match button {
                1 | 2 => {
                    self.rotate(host, player, button == 2)?;
                    host.send_options(player, OPTIONS_TITLE, &ROOM_OPTIONS)?;
                    Ok(Next::Open)
                }
                3 => {
                    let cost = self.room.as_ref().ok_or(Error::Null)?.properties().cost;
                    if host.remove(player, COINS, cost)? {
                        let direction = self.directions[self.index].ok_or(Error::Null)?;
                        let mut room = self.room.clone().ok_or(Error::Null)?;
                        room.rotation = direction;
                        self.room = Some(room.clone());
                        let mut exit = [false; 4];
                        for (i, value) in self.exits.iter().enumerate() {
                            exit[(i + self.index) % 4] = *value;
                        }
                        build_room(host, player, room, (self.z, self.x, self.y), exit, true)?;
                        return Ok(Next::End);
                    }
                    let text = format!("You need {cost} coins to buy this room.");
                    host.plain_message(player, &text)?;
                    self.stage = 2;
                    Ok(Next::Open)
                }
                4 => Ok(Next::End),
                _ => Ok(Next::Unhandled),
            },
            2 => Ok(Next::End),
            _ => Ok(Next::Unhandled),
        }
    }

    /// `close()`: the ghost room's objects removed.
    pub fn close<R: Rooms>(&mut self, host: &mut R) -> Result<()> {
        let boundaries = std::mem::take(&mut self.boundaries);
        host.with_world(|w, _| {
            for object in &boundaries {
                scenery::remove(w, Some(object)).map_err(dynamic_error)?;
            }
            Ok(())
        })
    }

    /// `rotate(counter)`: the next allowed rotation either way.
    fn rotate<R: Rooms>(&mut self, host: &mut R, player: &R::P, counter: bool) -> Result<()> {
        let step = if counter { 3 } else { 1 };
        let direction = loop {
            self.index = (self.index + step) % 4;
            if let Some(d) = self.directions[self.index] {
                break d;
            }
        };
        self.room.as_mut().ok_or(Error::Null)?.rotation = direction;
        self.draw_ghost_room(host, player)
    }

    /// `drawGhostRoom()`: the template chunk's build hotspots (doors among
    /// the walls) added where the room would stand, turned.
    fn draw_ghost_room<R: Rooms>(&mut self, host: &mut R, player: &R::P) -> Result<()> {
        self.close(host)?;
        let rotation = self.directions[self.index].ok_or(Error::Null)?;
        let at = host.location(player)?.ok_or(Error::Null)?;
        let region = host.region_at(&at)?;
        let [bx, by, _] = dynamic_region::base_location(&region).coordinates();
        let z = at.coordinates()[2];
        let base = Location::new(bx + (self.x << 3), by + (self.y << 3), z);
        let room = self.room.clone().ok_or(Error::Null)?;
        let added = host.with_world(|w, _| {
            let chunk = super::build::template_chunk(w, &room)?;
            let mut added = Vec::new();
            for x in 0..chunk::SIZE {
                for y in 0..chunk::SIZE {
                    for i in 0..chunk::ARRAY_SIZE {
                        let object = chunk.read().objects.read()[x][y][i].clone();
                        let Some(object) = object else { continue };
                        let definition =
                            scenery_node::definition(&object).map_err(dynamic_error)?;
                        let (builds, size_x, size_y) = {
                            let d = definition.read();
                            (d.has_action(Some("build")), d.size_x, d.size_y)
                        };
                        if !builds {
                            continue;
                        }
                        let (id, object_rotation, shape) = {
                            let o = object.read();
                            (o.id, o.rotation, o.shape)
                        };
                        // `object.getLayer() == Layer.WALL`: shapes 0 to 3 and 9.
                        let wall = shape <= 3 || shape == 9;
                        if wall && !is_door_hotspot(id) {
                            continue;
                        }
                        let [px, py] = chunk::rotated_position(
                            x as i32,
                            y as i32,
                            size_x,
                            size_y,
                            object_rotation,
                            rotation,
                        );
                        let [lx, ly, lz] = base.coordinates();
                        let location = Location::new(lx + px, ly + py, lz);
                        let ghost = scenery::Context::construct(
                            w,
                            id,
                            location,
                            shape,
                            (object_rotation + rotation) % 4,
                        )
                        .map_err(dynamic_error)?;
                        added.push(scenery::add(w, Some(&ghost), -1, None).map_err(dynamic_error)?);
                    }
                }
            }
            Ok(added)
        })?;
        self.boundaries = added;
        Ok(())
    }
}

/// `BuildingUtils.buildRoom(player, room, z, x, y, exits, reload)`.
pub fn build_room<R: Rooms>(
    host: &mut R,
    player: &R::P,
    room: Room,
    (z, x, y): (i32, i32, i32),
    exits: [bool; 4],
    reload: bool,
) -> Result<()> {
    let house = host.own_house(player)?;
    let name = room.properties().name;
    let chamber = room.properties().chamber;
    set_room(&house, z, x, y, Some(room))?;
    host.message(player, &format!("Building room {name}."))?;
    if z == 3 {
        house.manager.write().has_dungeon = true;
    }
    if chamber && z < 2 {
        let count = exits.iter().filter(|e| **e).count();
        let roof = if count == 4 {
            "ROOF_4_EXIT"
        } else if count == 3 || exits[0] != exits[2] || exits[1] != exits[3] {
            "ROOF_3_EXIT"
        } else {
            "ROOF_2_EXIT"
        };
        let m = house.manager.read().clone();
        let roof = m.create_room(host, room_named(roof))?;
        set_room(&house, z + 1, x, y, Some(roof))?;
    }
    if reload {
        visit::reload(host, &house, player, true)?;
    }
    Ok(())
}

/// `rooms[z][x][y] = room` (ArrayIndexOutOfBounds past the edges).
fn set_room(house: &House, z: i32, x: i32, y: i32, room: Option<Room>) -> Result<()> {
    let mut m = house.manager.write();
    let slot = m
        .rooms
        .get_mut(idx(z)?)
        .and_then(|p| p.get_mut(usize::try_from(x).ok()?))
        .and_then(|c| c.get_mut(usize::try_from(y).ok()?))
        .ok_or(Error::Index)?;
    *slot = room;
    Ok(())
}

/// RemovalDialogue's fields between its screens.
#[derive(Clone, Debug)]
pub struct Removal {
    pub stage: i32,
    pub pos: [i32; 2],
    pub plane: i32,
    /// The room as it was when the dialogue opened.
    pub room: Room,
}

impl Removal {
    /// `open(args)`: `args[1]` the room's position, `args[2]` the plane if
    /// given. None is `open` returning false.
    pub fn open<R: Rooms>(
        host: &mut R,
        player: &R::P,
        pos: [i32; 2],
        plane: Option<i32>,
    ) -> Result<Option<Self>> {
        let house = host.own_house(player)?;
        let plane = match plane {
            Some(plane) => plane,
            None => {
                let at = host.location(player)?.ok_or(Error::Null)?;
                if is_in_dungeon(host, &house, player)? {
                    3
                } else {
                    at.coordinates()[2]
                }
            }
        };
        let room = room_slot(&house.manager.read(), plane, pos[0], pos[1])?.clone();
        let Some(room) = room.filter(|r| !r.properties().roof) else {
            host.plain_message(player, "There is no room there to remove.")?;
            return Ok(None);
        };
        let title = format!("Remove the {}?", room.properties().display_name);
        host.send_options(player, &title, &["Yes", "No"])?;
        Ok(Some(Removal {
            stage: 0,
            pos,
            plane,
            room,
        }))
    }

    /// `handle(interfaceId, buttonId)`.
    pub fn handle<R: Rooms>(&mut self, host: &mut R, player: &R::P, button: i32) -> Result<Next> {
        if self.stage == 0 && button == 1 {
            let house = host.own_house(player)?;
            let [x, y] = self.pos;
            if self.plane == 0 && house.manager.read().has_room_at(1, x, y)? {
                host.plain_message(player, "You can't remove a room supporting another room.")?;
                self.stage = 1;
                return Ok(Next::Open);
            }
            if self.room.properties().land {
                let h = self.room.hotspots.first().ok_or(Error::Index)?;
                if h.decoration_index == 0 && house.manager.read().portal_amount() <= 1 {
                    host.plain_message(
                        player,
                        "You can't remove the garden with your portal in it.",
                    )?;
                    self.stage = 1;
                    return Ok(Next::Open);
                }
            }
            set_room(&house, self.plane, x, y, None)?;
            for i in self.plane..3 {
                let roof = room_slot(&house.manager.read(), i, x, y)?
                    .as_ref()
                    .is_some_and(|r| r.properties().roof);
                if roof {
                    set_room(&house, i, x, y, None)?;
                }
            }
            visit::reload(host, &house, player, true)?;
        }
        Ok(Next::End)
    }
}
