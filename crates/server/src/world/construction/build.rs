//! HouseManager's house region: `construct` (a reserved 8 by 8 chunk
//! instance filled through the region specification DSL from the style's
//! template region, the dungeon linked to it), `Room.loadDecorations`
//! (hotspot objects replaced by their built decorations, windows by the
//! style's, the chunk rotated, then outside building mode the doors placed
//! and the bare hotspots removed), `getEnterLocation`, `getRoom`,
//! `getHotspot`, `hasExit` and `RoomProperties.getExits`.
//!
//! Every effect on the scene is `dynamic_region`'s and `scenery`'s over the
//! [`Builder`]'s world; activation, linking and the house zone are the
//! builder's services. Checked by fixtures/construction-house.
use super::{
    Error, Host, Result, decoration_object, hotspot_object,
    house::{FORMAL_GARDEN, GARDEN, Manager, Room},
    tables,
    types::HotspotType,
};
use crate::world::{
    chunk::{self, HandleChunk},
    doors::{Handle as Scenery, Location},
    dynamic_region::{self, Build},
    region,
    regionspec::{self, Fill, FillChunk, RegionContract, With},
    scene::{Assets, Services, World},
    scenery::{self, ReplaceMode},
    scenery_node,
};

/// RegionChunk.SIZE.
const SIZE: i32 = 8;
/// The door hotspot objects (BuildingUtils.isDoorHotspot).
const DOOR_HOTSPOTS: std::ops::RangeInclusive<i32> = 15305..=15322;
/// The exit objects RoomProperties.isExit looks for.
const EXITS: [i32; 3] = [15313, 15314, 15317];
/// The template region of RoomProperties.getExits.
const EXIT_TEMPLATE: i32 = 7503;
/// The dungeon wall Room.getReplaceId places.
const DUNGEON_WALL: i32 = 13065;

/// The house's regions: `houseRegion` and `dungeonRegion`.
#[derive(Clone, Default)]
pub struct Regions {
    pub house: Option<region::Handle>,
    pub dungeon: Option<region::Handle>,
}

/// What constructing a house needs beyond the data's [`Host`].
pub trait Builder: Host {
    type A: Assets;
    type S: Services<Self::A>;
    type B: Build<Self::A>;
    /// The scene (RegionManager, SceneryBuilder, LandscapeParser) and the
    /// services building instances reaches.
    fn with_world<T>(
        &mut self,
        f: impl FnOnce(&mut World<'_, Self::A, Self::S>, &mut Self::B) -> Result<T>,
    ) -> Result<T>;
    /// `region.flagActive()`.
    fn flag_active(&mut self, region: &region::Handle) -> Result<()>;
    /// `house.link(dungeon)`.
    fn link(&mut self, house: &region::Handle, dungeon: &region::Handle) -> Result<()>;
    /// `ZoneBuilder.configure(zone)` of the house zone, given the house's
    /// regions as they are now.
    fn configure_zone(&mut self, regions: &Regions) -> Result<()>;
}

pub fn dynamic_error(error: impl std::fmt::Debug) -> Error {
    Error::Service(format!("{error:?}"))
}

/// `BuildingUtils.isDoorHotspot(object)`.
pub fn is_door_hotspot(id: i32) -> bool {
    DOOR_HOTSPOTS.contains(&id)
}

pub(super) fn hotspot_named(name: &str) -> usize {
    tables::HOTSPOTS
        .iter()
        .position(|h| h.name == name)
        .expect("a BuildHotspot of the table")
}
pub(super) fn decoration_named(name: &str) -> usize {
    tables::DECORATIONS
        .iter()
        .position(|d| d.name == name)
        .expect("a Decoration of the table")
}

/// `Decoration.getCrestAdjustedId(style, crest)`.
pub fn crest_adjusted_id(decoration: usize, style: usize, crest: usize) -> i32 {
    if crest == super::house::NULL_CREST {
        let plain = match tables::DECORATIONS[decoration].name {
            "OAK_DECO" => "OAK_DECORATION",
            "TEAK_DECO" => "TEAK_DECORATION",
            "GILDED_DECO" => "GILDED_DECORATION",
            _ => return -1,
        };
        return decoration_object(&tables::DECORATIONS[decoration_named(plain)], style);
    }
    decoration_object(&tables::DECORATIONS[decoration], style).wrapping_add(crest as i32)
}

pub(super) fn chunk_of(
    region: &region::Handle,
    x: usize,
    y: usize,
    z: usize,
) -> Result<HandleChunk> {
    let chunks = region.read().chunks.clone().ok_or(Error::Null)?;
    let chunk = chunks.read()[x][y][z].clone().ok_or(Error::Null)?;
    Ok(chunk)
}

/// A room's template chunk (`room.getChunk()`), its region loaded.
pub(super) fn template_chunk<A: Assets, S: Services<A>>(
    world: &mut World<'_, A, S>,
    room: &Room,
) -> Result<HandleChunk> {
    let region = world
        .load(room.chunk.region, Some(true))
        .map_err(dynamic_error)?;
    chunk_of(
        &region,
        usize::try_from(room.chunk.x).map_err(|_| Error::Index)?,
        usize::try_from(room.chunk.y).map_err(|_| Error::Index)?,
        usize::try_from(room.chunk.plane).map_err(|_| Error::Index)?,
    )
}

/// `RoomProperties.getExits()`: region 7503 loaded (as a build region),
/// the plane-0 chunk of the room's template offsets, and whether an exit
/// object stands east (7, 3), south (3, 0), west (0, 3) and north (3, 7).
pub fn property_exits<A: Assets, S: Services<A>>(
    world: &mut World<'_, A, S>,
    properties: usize,
) -> Result<[bool; 4]> {
    let p = &tables::ROOMS[properties];
    let region = world
        .load(EXIT_TEMPLATE, Some(true))
        .map_err(dynamic_error)?;
    let chunk = chunk_of(
        &region,
        usize::try_from(p.chunk_x).map_err(|_| Error::Index)?,
        usize::try_from(p.chunk_y).map_err(|_| Error::Index)?,
        0,
    )?;
    let is_exit = |x: usize, y: usize| {
        chunk.read().objects.read()[x][y]
            .iter()
            .flatten()
            .any(|o| EXITS.contains(&o.read().id))
    };
    Ok([is_exit(7, 3), is_exit(3, 0), is_exit(0, 3), is_exit(3, 7)])
}

/// `Room.getExits()`: the properties' exits turned by the room's rotation
/// less its template chunk's.
pub fn room_exits<A: Assets, S: Services<A>>(
    world: &mut World<'_, A, S>,
    room: &Room,
) -> Result<[bool; 4]> {
    let exits = property_exits(world, room.properties)?;
    let chunk_rotation = template_chunk(world, room)?.read().rotation;
    if chunk_rotation == room.rotation {
        return Ok(exits);
    }
    let offset = room.rotation - chunk_rotation;
    let mut exit = [false; 4];
    for (i, value) in exits.iter().enumerate() {
        // Java's `%` keeps the sign: a negative index fails the store.
        let index = usize::try_from((i as i32 + offset) % 4).map_err(|_| Error::Index)?;
        exit[index] = *value;
    }
    Ok(exit)
}

pub(super) fn replace<A: Assets, S: Services<A>>(
    world: &mut World<'_, A, S>,
    object: &Scenery,
    id: i32,
    rotation: i32,
    shape: i32,
    location: Location,
) -> Result<()> {
    let construct =
        scenery::Context::construct(world, id, location, shape, rotation).map_err(dynamic_error)?;
    scenery::replace(
        world,
        Some(object),
        Some(&construct),
        ReplaceMode::default(),
    )
    .map_err(dynamic_error)?;
    Ok(())
}

/// `Room.loadDecorations(housePlane, chunk, house)` for the room at
/// `rooms[z][x][y]` of the manager.
#[allow(clippy::too_many_arguments)]
pub fn load_decorations<A: Assets, S: Services<A>, B: Build<A>>(
    world: &mut World<'_, A, S>,
    build: &mut B,
    manager: &mut Manager,
    (z, rx, ry): (usize, usize, usize),
    house_plane: usize,
    chunk: &HandleChunk,
) -> Result<()> {
    let style = manager.style;
    let crest = manager.crest;
    let building = manager.building_mode;
    let window = hotspot_object(&tables::HOTSPOTS[hotspot_named("WINDOW")], style);
    let chapel_window = hotspot_object(&tables::HOTSPOTS[hotspot_named("CHAPEL_WINDOW")], style);
    let style_window = decoration_object(
        &tables::DECORATIONS[tables::HOUSING_STYLES[style].window],
        style,
    );
    let room = manager.rooms[z][rx][ry].as_mut().ok_or(Error::Null)?;
    let rotation = room.rotation;
    for spot in room.hotspots.iter_mut() {
        let (x, y) = (spot.chunk_x, spot.chunk_y);
        let build_hotspot = &tables::HOTSPOTS[spot.hotspot];
        let mut id = hotspot_object(build_hotspot, style);
        let index = chunk::get_index(chunk, x, y, id, -1).map_err(dynamic_error)?;
        if index == -1 {
            continue;
        }
        let (ux, uy) = (
            usize::try_from(x).map_err(|_| Error::Index)?,
            usize::try_from(y).map_err(|_| Error::Index)?,
        );
        let object = chunk.read().objects.read()[ux][uy][index as usize]
            .clone()
            .ok_or(Error::Null)?;
        let (object_id, object_rotation, object_shape) = {
            let o = object.read();
            (o.id, o.rotation, o.shape)
        };
        if object_id != hotspot_object(build_hotspot, style) {
            continue;
        }
        let decorations = build_hotspot.decorations;
        if spot.decoration_index > -1 && (spot.decoration_index as usize) < decorations.len() {
            let decoration = decorations[spot.decoration_index as usize].ok_or(Error::Null)?;
            if build_hotspot.kind == HotspotType::Crest {
                id = crest_adjusted_id(decoration, style, crest);
                if id == -1 {
                    spot.decoration_index = -1;
                    continue;
                }
            } else {
                id = decoration_object(&tables::DECORATIONS[decoration], style);
            }
            let [bx, by, bz] = chunk.read().current_base.coordinates();
            let location = Location::new(bx.wrapping_add(x), by.wrapping_add(y), bz);
            replace(world, &object, id, object_rotation, object_shape, location)?;
        } else if object_id == window || (!building && object_id == chapel_window) {
            let location = object.read().location.clone();
            replace(
                world,
                &object,
                style_window,
                object_rotation,
                object_shape,
                location,
            )?;
        }
        let size_x = scenery_node::size_x(&object).map_err(dynamic_error)?;
        let size_y = scenery_node::size_y(&object).map_err(dynamic_error)?;
        let [cx, cy] = chunk::rotated_position(x, y, size_x, size_y, 0, rotation);
        spot.current_x = cx;
        spot.current_y = cy;
    }
    if rotation != 0 {
        dynamic_region::rotate(world, build, chunk, rotation).map_err(dynamic_error)?;
    }
    if !building {
        place_doors(world, build, manager, (z, rx, ry), house_plane, chunk)?;
        remove_hotspots(world, manager, (z, rx, ry), chunk)?;
    }
    Ok(())
}

/// `Room.removeHotspots(house, chunk)`: every build or door hotspot object
/// of the chunk removed, unless the room is a roof.
fn remove_hotspots<A: Assets, S: Services<A>>(
    world: &mut World<'_, A, S>,
    manager: &Manager,
    (z, rx, ry): (usize, usize, usize),
    chunk: &HandleChunk,
) -> Result<()> {
    let room = manager.rooms[z][rx][ry].as_ref().ok_or(Error::Null)?;
    if room.properties().roof {
        return Ok(());
    }
    let mut remove = Vec::new();
    for x in 0..chunk::SIZE {
        for y in 0..chunk::SIZE {
            for i in 0..chunk::ARRAY_SIZE {
                let object = chunk.read().objects.read()[x][y][i].clone();
                if let Some(object) = object {
                    let id = object.read().id;
                    if super::hotspot_for_id(id, manager.style).is_some() || is_door_hotspot(id) {
                        remove.push(object);
                    }
                }
            }
        }
    }
    for object in remove {
        scenery::remove(world, Some(&object)).map_err(dynamic_error)?;
    }
    Ok(())
}

/// `Room.placeDoors(housePlane, house, chunk)`: each door hotspot (index,
/// then x, then y) becomes a door, a wall or stays, by its facing room.
fn place_doors<A: Assets, S: Services<A>, B: Build<A>>(
    world: &mut World<'_, A, S>,
    build: &mut B,
    manager: &Manager,
    (z, rx0, ry0): (usize, usize, usize),
    house_plane: usize,
    chunk: &HandleChunk,
) -> Result<()> {
    let [bx, by, _] = chunk.read().current_base.coordinates();
    // `getCurrentBase().getChunkX()`: the chunk within its region.
    let rx = (bx >> 3) - ((bx >> 6) << 3);
    let ry = (by >> 3) - ((by >> 6) << 3);
    let room = manager.rooms[z][rx0][ry0].as_ref().ok_or(Error::Null)?;
    for i in 0..chunk::ARRAY_SIZE {
        for x in 0..chunk::SIZE {
            for y in 0..chunk::SIZE {
                let object = chunk.read().objects.read()[x][y][i].clone();
                let Some(object) = object else { continue };
                let (id, rotation, shape) = {
                    let o = object.read();
                    (o.id, o.rotation, o.shape)
                };
                if !is_door_hotspot(id) {
                    continue;
                }
                let at = |x: i32, y: i32| -> Result<Option<&Room>> {
                    let plane = manager.rooms.get(house_plane).ok_or(Error::Index)?;
                    let column = plane.get(usize::try_from(x).map_err(|_| Error::Index)?);
                    let column = column.ok_or(Error::Index)?;
                    Ok(column
                        .get(usize::try_from(y).map_err(|_| Error::Index)?)
                        .ok_or(Error::Index)?
                        .as_ref())
                };
                let (edge, other) = match rotation {
                    0 => (rx == 0, if rx == 0 { None } else { at(rx - 1, ry)? }),
                    1 => (ry == 7, if ry == 7 { None } else { at(rx, ry + 1)? }),
                    2 => (rx == 7, if rx == 7 { None } else { at(rx + 1, ry)? }),
                    3 => (ry == 0, if ry == 0 { None } else { at(rx, ry - 1)? }),
                    _ => {
                        build
                            .log_error(world.scene, "Impossible rotation when placing doors??")
                            .map_err(dynamic_error)?;
                        (false, None)
                    }
                };
                let replace_id =
                    replace_id(world, manager, house_plane, room, edge, other, id, rotation)?;
                if replace_id == -1 {
                    continue;
                }
                let location = object.read().location.clone();
                replace(world, &object, replace_id, rotation, shape, location)?;
            }
        }
    }
    Ok(())
}

/// `Room.getReplaceId(housePlane, house, room, edge, otherRoom, object)`.
#[allow(clippy::too_many_arguments)]
fn replace_id<A: Assets, S: Services<A>>(
    world: &mut World<'_, A, S>,
    manager: &Manager,
    house_plane: usize,
    room: &Room,
    edge: bool,
    other: Option<&Room>,
    id: i32,
    rotation: i32,
) -> Result<i32> {
    let style = &tables::HOUSING_STYLES[manager.style];
    let this_outside = !room.properties().chamber;
    if edge && this_outside {
        return Ok(-1);
    }
    if !edge {
        let other_outside = other.is_none_or(|o| !o.properties().chamber);
        if this_outside == other_outside {
            let Some(other) = other else {
                return Ok(-1);
            };
            let exits = room_exits(world, other)?;
            let exit = *exits
                .get(usize::try_from(rotation).map_err(|_| Error::Index)?)
                .ok_or(Error::Index)?;
            if exit {
                return Ok(-1);
            }
        }
        if this_outside != other_outside && house_plane == 0 {
            if this_outside {
                return Ok(-1);
            }
            return Ok(if id % 2 != 0 {
                style.door_id
            } else {
                style.second_door_id
            });
        }
    }
    Ok(if room.properties().dungeon {
        DUNGEON_WALL
    } else {
        style.wall_id
    })
}

/// The room contract: `RoomLoadContract` (the room's template chunk copied,
/// its decorations loaded after it is set) under the house's condition
/// (a room stands there). `planes` maps the contract's plane to the
/// manager's (the dungeon is plane 3 of the rooms).
struct RoomLoad<'m> {
    manager: &'m mut Manager,
    rooms_plane: fn(usize) -> usize,
    dungeon: Option<region::Handle>,
}
impl<A: Assets, S: Services<A>, B: Build<A>> Fill<A, S, B> for RoomLoad<'_> {
    fn condition(&mut self, x: usize, y: usize, plane: usize) -> dynamic_region::Result<bool> {
        Ok(self.manager.rooms[(self.rooms_plane)(plane)][x][y].is_some())
    }
    fn get_chunk(
        &mut self,
        world: &mut World<'_, A, S>,
        x: usize,
        y: usize,
        plane: usize,
        _: &region::Handle,
    ) -> dynamic_region::Result<Option<HandleChunk>> {
        let room = self.manager.rooms[(self.rooms_plane)(plane)][x][y]
            .clone()
            .ok_or(dynamic_region::Error::Null)?;
        let template = template_chunk(world, &room).map_err(back)?;
        chunk::copy(world, &template)
            .map(Some)
            .map_err(|e| dynamic_region::Error::Binding(format!("{e:?}")))
    }
    fn after_setting(
        &mut self,
        world: &mut World<'_, A, S>,
        build: &mut B,
        chunk: &HandleChunk,
        x: usize,
        y: usize,
        plane: usize,
        dynamic: &region::Handle,
    ) -> dynamic_region::Result<()> {
        let house_plane = match &self.dungeon {
            Some(d) if d.same(dynamic) => 3,
            _ => plane,
        };
        let z = (self.rooms_plane)(plane);
        load_decorations(world, build, self.manager, (z, x, y), house_plane, chunk).map_err(back)
    }
}
fn back(error: Error) -> dynamic_region::Error {
    match error {
        Error::Null => dynamic_region::Error::Null,
        other => dynamic_region::Error::Binding(format!("{other:?}")),
    }
}

/// `getPreparedRegion()`: an 8 by 8 chunk area reserved, an empty build
/// instance (-1) over it, given the borders and registered.
fn prepared_region<A: Assets, S: Services<A>>(
    world: &mut World<'_, A, S>,
) -> Result<region::Handle> {
    let reserved = world.scene.reserved_areas.clone();
    let borders = dynamic_region::reserve_area(&reserved, 8, 8).map_err(dynamic_error)?;
    let region = dynamic_region::construct(
        world,
        -1,
        borders.south_west_x() >> 6,
        borders.south_west_y() >> 6,
    )
    .map_err(dynamic_error)?;
    dynamic_region::set_borders(&region, Some(borders)).map_err(dynamic_error)?;
    region.write().build = true;
    let id = region.read().id();
    dynamic_region::add_region(world.scene, id, &region);
    Ok(region)
}

/// `prepareHouseChunks(style, target, buildingMode, rooms)`.
fn prepare_house_chunks<A: Assets, S: Services<A>, B: Build<A>>(
    world: &mut World<'_, A, S>,
    build: &mut B,
    manager: &mut Manager,
    target: &region::Handle,
    dungeon: Option<region::Handle>,
) -> Result<()> {
    let style = &tables::HOUSING_STYLES[manager.style];
    let from = world
        .load(style.region_id, Some(true))
        .map_err(dynamic_error)?;
    let default_chunk = chunk_of(&from, 1, 0, style.plane as usize)?;
    let default_sky = chunk_of(&from, 0, 0, 1)?;
    let mut ground = regionspec::fill_with(Some(default_chunk))
        .from(&from)
        .on_planes(&[0]);
    let mut sky = regionspec::fill_with(Some(default_sky))
        .from(&from)
        .on_planes(&[1, 2, 3]);
    let mut rooms = FillChunk::new(RoomLoad {
        manager,
        rooms_plane: |plane| plane,
        dungeon,
    })
    .from(&from)
    .on_planes(&[0, 1, 2]);
    regionspec::build(
        world,
        build,
        RegionContract::Existing(target.clone()),
        &mut [&mut ground, &mut sky, &mut rooms],
    )
    .map_err(dynamic_error)?;
    Ok(())
}

/// `prepareDungeonChunks(style, target, house, buildingMode, rooms[3])`,
/// before the link (the builder's).
fn prepare_dungeon_chunks<A: Assets, S: Services<A>, B: Build<A>>(
    world: &mut World<'_, A, S>,
    build: &mut B,
    manager: &mut Manager,
    target: &region::Handle,
) -> Result<()> {
    let style = &tables::HOUSING_STYLES[manager.style];
    let from = world
        .load(style.region_id, Some(true))
        .map_err(dynamic_error)?;
    let default_chunk = chunk_of(&from, 3, 0, style.plane as usize)?;
    let building = manager.building_mode;
    let empty: [[bool; 8]; 8] =
        std::array::from_fn(|x| std::array::from_fn(|y| manager.rooms[3][x][y].is_none()));
    let mut fill = FillChunk::new(With {
        delegate: move |_, _, _, _: &region::Handle| {
            if building {
                None
            } else {
                Some(default_chunk.clone())
            }
        },
        condition: move |x: usize, y: usize, _| empty[x][y],
    })
    .from(&from)
    .on_planes(&[0]);
    let mut rooms = FillChunk::new(RoomLoad {
        manager,
        rooms_plane: |_| 3,
        dungeon: Some(target.clone()),
    })
    .from(&from)
    .on_planes(&[0]);
    regionspec::build(
        world,
        build,
        RegionContract::Existing(target.clone()),
        &mut [&mut fill, &mut rooms],
    )
    .map_err(dynamic_error)?;
    Ok(())
}

impl Manager {
    /// `construct()`: a new house region from the rooms (and a dungeon
    /// region linked to it when the house has one), then the house zone
    /// configured. Answers the house region.
    pub fn construct(
        &mut self,
        regions: &mut Regions,
        host: &mut impl Builder,
    ) -> Result<region::Handle> {
        let old_dungeon = regions.dungeon.clone();
        let house = host.with_world(|world, _| prepared_region(world))?;
        regions.house = Some(house.clone());
        host.with_world(|world, build| {
            prepare_house_chunks(world, build, self, &house, old_dungeon)
        })?;
        host.flag_active(&house)?;
        if self.has_dungeon {
            let dungeon = host.with_world(|world, _| prepared_region(world))?;
            regions.dungeon = Some(dungeon.clone());
            host.with_world(|world, build| prepare_dungeon_chunks(world, build, self, &dungeon))?;
            host.link(&house, &dungeon)?;
            host.flag_active(&dungeon)?;
        }
        host.configure_zone(regions)?;
        Ok(house)
    }

    /// `getEnterLocation()`: two tiles north of the first exit portal of a
    /// ground-plane garden, in x then y order; logged and null before the
    /// house is built.
    pub fn enter_location(
        &self,
        regions: &Regions,
        host: &mut impl Host,
    ) -> Result<Option<Location>> {
        let Some(house) = &regions.house else {
            host.log("HouseManager", "ERR", "House wasn't constructed yet!");
            return Ok(None);
        };
        let base = dynamic_region::base_location(house);
        for x in 0..8 {
            for y in 0..8 {
                let Some(room) = &self.rooms[0][x][y] else {
                    continue;
                };
                if room.properties != GARDEN && room.properties != FORMAL_GARDEN {
                    continue;
                }
                for h in &room.hotspots {
                    if h.decoration_index > -1 {
                        let decorations = tables::HOTSPOTS[h.hotspot].decorations;
                        let d = *decorations
                            .get(h.decoration_index as usize)
                            .ok_or(Error::Index)?;
                        if d.is_some_and(|d| tables::DECORATIONS[d].name == "PORTAL") {
                            let [bx, by, bz] = base.coordinates();
                            return Ok(Some(Location::new(
                                bx.wrapping_add(x as i32 * SIZE + h.chunk_x),
                                by.wrapping_add(y as i32 * SIZE + h.chunk_y + 2),
                                bz,
                            )));
                        }
                    }
                }
            }
        }
        Ok(None)
    }

    /// `getRoom(l)`: the room at the location's chunk (plane 3 in the
    /// dungeon region).
    pub fn room_at(&self, regions: &Regions, l: &Location) -> Result<Option<&Room>> {
        let [x, y, mut z] = l.coordinates();
        let region_id = ((x >> 6) << 8) | (y >> 6);
        if let Some(dungeon) = &regions.dungeon
            && region_id == dungeon.read().id()
        {
            z = 3;
        }
        let cx = ((x >> 3) - ((x >> 6) << 3)) as usize;
        let cy = ((y >> 3) - ((y >> 6) << 3)) as usize;
        Ok(self
            .rooms
            .get(usize::try_from(z).map_err(|_| Error::Index)?)
            .ok_or(Error::Index)?[cx][cy]
            .as_ref())
    }

    /// `getHotspot(object)`: the room's hotspot at the object's chunk
    /// offsets turned back by the room's rotation, holding its object id.
    /// Answers the hotspot's index in the room.
    pub fn hotspot_at(
        &self,
        regions: &Regions,
        l: &Location,
        object_id: i32,
    ) -> Result<Option<usize>> {
        let Some(room) = self.room_at(regions, l)? else {
            return Ok(None);
        };
        let [x, y, _] = l.coordinates();
        let (mut chunk_x, mut chunk_y) = (x & 7, y & 7);
        match room.rotation {
            3 => {
                let temp = chunk_y;
                chunk_y = 7 - chunk_x;
                chunk_x = temp;
            }
            1 => {
                let temp = chunk_x;
                chunk_x = 7 - chunk_y;
                chunk_y = temp;
            }
            2 => {
                chunk_x = 7 - chunk_x;
                chunk_y = 7 - chunk_y;
            }
            _ => {}
        }
        Ok(room.hotspots.iter().position(|h| {
            (h.chunk_x == chunk_x || h.chunk_x2 == chunk_x)
                && (h.chunk_y == chunk_y || h.chunk_y2 == chunk_y)
                && hotspot_object(&tables::HOTSPOTS[h.hotspot], self.style) == object_id
        }))
    }

    /// `hasExit(z, roomX, roomY, direction)`.
    pub fn has_exit<A: Assets, S: Services<A>>(
        &self,
        world: &mut World<'_, A, S>,
        z: i32,
        x: i32,
        y: i32,
        direction: i32,
    ) -> Result<bool> {
        let index = (direction + 3) % 4;
        let room = self
            .rooms
            .get(usize::try_from(z).map_err(|_| Error::Index)?)
            .and_then(|p| p.get(usize::try_from(x).ok()?))
            .and_then(|c| c.get(usize::try_from(y).ok()?))
            .ok_or(Error::Index)?;
        match room {
            None => Ok(false),
            Some(room) => {
                let exits = room_exits(world, room)?;
                exits
                    .get(usize::try_from(index).map_err(|_| Error::Index)?)
                    .copied()
                    .ok_or(Error::Index)
            }
        }
    }
}
