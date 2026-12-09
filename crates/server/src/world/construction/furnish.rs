//! Building and removing furniture: BuildOptionPlugin's "build" and
//! "remove" options with its RemoveDialogue ("con:removedec"), the build
//! interface (`BuildingUtils.openBuildInterface`, ConstructionInterface's
//! on(396) build button with its level, material and tool checks),
//! `BuildingUtils.buildDecoration` (nails, the watering can, the 3-tick
//! pulse, the experience), `setDecoration` and `removeDecoration` for every
//! hotspot type, `Decoration.getDecoration`, `Room.updateProperties` and
//! the door hotspot's room queries
//! (`roomExists`, `getRoomPosition`).
//!
//! The house is the player's own (`player.getHouseManager()`), as in the
//! original. Every effect on the scene is `scenery`'s over the [`Furnish`]
//! host's world. No lock of a `House` is held across a host call.
//! Checked by fixtures/construction-house.
use super::{
    CONSTRUCTION, Error, FARMING, Result,
    build::{Regions, chunk_of, crest_adjusted_id, dynamic_error, is_door_hotspot, replace},
    decoration_object, hotspot_object,
    house::{Manager, Room},
    nail_amount, reqs_text, tables,
    types::HotspotType,
    visit::{self, House, Visit},
};
use crate::world::{chunk, doors::Handle as Scenery, doors::Location, region};

/// POH_DECORATION_396, POH_ROOMS_402.
pub const BUILD_INTERFACE: i32 = 396;
pub const ROOM_INTERFACE: i32 = 402;
/// ConstructionInterface's DECO_BUTTON_BUILD.
pub const BUILD_BUTTON: i32 = 132;
/// ConstructionInterface's attributes.
pub const ATTRIBUTE_HOTSPOT: &str = "con:hotspot";
pub const ATTRIBUTE_HOTSPOT_OBJ: &str = "con:hsobject";
/// WorkbenchListeners.ATTRIBUTE_FLATPACK_MODE.
pub const ATTRIBUTE_FLATPACK_MODE: &str = "con:workbench:active";
/// BuildingUtils.REMOVE_ANIMATION.
pub const REMOVE_ANIMATION: i32 = 3685;
/// BuildingUtils.WATERING_CAN: the watering can (8).
pub const WATERING_CAN: i32 = 5340;
/// The varps openBuildInterface sets: 1485 + menu index, and 261.
pub const MENU_VARP: i32 = 1485;
pub const MENU_MASK_VARP: i32 = 261;
/// The PORTAL decoration's object.
pub const PORTAL: i32 = 13405;
/// BuildingUtils.BUILD_INDEXES: the interface slot of each menu index.
const BUILD_INDEXES: [usize; 7] = [0, 2, 4, 6, 1, 3, 5];
/// ConstructionInterface.upgradeOnly.
const UPGRADE_ONLY: [&str; 2] = ["WORKBENCH_WITH_VICE", "WORKBENCH_WITH_LATHE"];
/// The decorations that also give Farming experience.
const FARMING_OBJECTS: [i32; 26] = [
    13411, 13412, 13413, 13414, 13415, 13416, 13417, 13418, 13419, 13420, 13421, 13422, 13423,
    13424, 13425, 13426, 13427, 13428, 13429, 13430, 13431, 13432, 13433, 13434, 13435, 13436,
];

/// A hotspot of a room of the manager: `rooms[z][x][y].hotspots[index]`
/// (the Hotspot object the original's attribute holds).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spot {
    pub z: usize,
    pub x: usize,
    pub y: usize,
    pub index: usize,
}

/// The player and world services furnishing reaches beyond a visit's.
pub trait Furnish: Visit {
    /// `sendString(text, interface, child)`.
    fn send_string(
        &mut self,
        player: &Self::P,
        interface: i32,
        child: i32,
        text: &str,
    ) -> Result<()>;
    /// `ContainerPacket` of `ContainerContext(player, interface, child, key,
    /// items, false)`.
    fn send_items(
        &mut self,
        player: &Self::P,
        interface: i32,
        child: i32,
        key: i32,
        items: &[Option<i32>],
    ) -> Result<()>;
    /// `getInterfaceManager().open(new Component(id))`.
    fn open_component(&mut self, player: &Self::P, id: i32) -> Result<()>;
    /// `closeInterface(player)`.
    fn close_interface(&mut self, player: &Self::P) -> Result<()>;
    /// `getSkills().getLevel(skill)` (getDynLevel).
    fn level(&mut self, player: &Self::P, skill: i32) -> Result<i32>;
    /// `getSkills().getStaticLevel(skill)` of the player.
    fn player_static_level(&mut self, player: &Self::P, skill: i32) -> Result<i32>;
    /// `getInventory().contains(id, amount)`.
    fn contains(&mut self, player: &Self::P, id: i32, amount: i32) -> Result<bool>;
    /// `getInventory().remove(new Item(id, amount))`.
    fn remove(&mut self, player: &Self::P, id: i32, amount: i32) -> Result<bool>;
    /// `getInventory().remove(items...)`: each removed in turn, true when
    /// all were.
    fn remove_all_of(&mut self, player: &Self::P, items: &[(i32, i32)]) -> Result<bool>;
    /// `getInventory().getItem(new Item(id, 1))`'s slot, if it holds one.
    fn slot_of(&mut self, player: &Self::P, id: i32) -> Result<Option<i32>>;
    /// `getInventory().replace(new Item(id, 1), slot)`.
    fn replace_slot(&mut self, player: &Self::P, id: i32, slot: i32) -> Result<()>;
    /// `addItemOrDrop(player, id, amount)`.
    fn add_or_drop(&mut self, player: &Self::P, id: i32, amount: i32) -> Result<()>;
    fn is_admin(&mut self, player: &Self::P) -> Result<bool>;
    fn is_staff(&mut self, player: &Self::P) -> Result<bool>;
    /// `player.animate(Animation.create(id))`.
    fn animate(&mut self, player: &Self::P, id: i32) -> Result<()>;
    fn unlock(&mut self, player: &Self::P) -> Result<()>;
    /// `getSkills().addExperience(skill, xp, true)`.
    fn add_experience(&mut self, player: &Self::P, skill: i32, xp: f64) -> Result<()>;
    /// `RandomFunction.getRandom(max)`.
    fn random(&mut self, max: i32) -> Result<i32>;
    /// `ItemDefinition.forId(id).getName()`.
    fn item_name(&mut self, id: i32) -> Result<String>;
    /// `Item.getName()` of a decoration's item when the Decoration enum was
    /// initialised (its default requirement text).
    fn requirement_name(&mut self, id: i32) -> Result<String>;
    /// `sendDialogueLines(player, lines...)`.
    fn dialogue_lines(&mut self, player: &Self::P, lines: &[&str]) -> Result<()>;
    /// `setAttribute(player, "con:hotspot", hotspot)`.
    fn set_hotspot(&mut self, player: &Self::P, spot: Spot) -> Result<()>;
    /// `setAttribute(player, "con:hsobject", object)` (null for a missing
    /// node).
    fn set_hotspot_object(&mut self, player: &Self::P, object: Option<&Scenery>) -> Result<()>;
    /// The two attributes, as `getAttribute(player, key, null)`.
    fn hotspot(&mut self, player: &Self::P) -> Result<Option<Spot>>;
    fn hotspot_object(&mut self, player: &Self::P) -> Result<Option<Scenery>>;
    /// `getAttribute(player, ATTRIBUTE_FLATPACK_MODE, false)`.
    fn flatpack_mode(&mut self, player: &Self::P) -> Result<bool>;
    /// `getPulseManager().run(pulse)` of the build pulse.
    fn run_build(&mut self, player: &Self::P, pulse: BuildPulse) -> Result<()>;
    /// `getDialogueInterpreter().open("con:removedec", object)`.
    fn open_remove_decoration(&mut self, player: &Self::P, object: &Scenery) -> Result<()>;
    /// `getDialogueInterpreter().open("con:remove", "room", pos)`.
    fn open_remove_room(&mut self, player: &Self::P, pos: [i32; 2]) -> Result<()>;
}

/// A Hotspot's `toString()` (Object's, its identity hash written `hash`).
fn hotspot_text(some: bool) -> &'static str {
    if some {
        "content.global.skill.construction.Hotspot@hash"
    } else {
        "null"
    }
}

/// `Scenery.toString()`.
pub fn scenery_text(object: Option<&Scenery>) -> String {
    match object {
        None => "null".into(),
        Some(o) => {
            let o = o.read();
            let [x, y, z] = o.location.coordinates();
            format!(
                "[Scenery {}, [{x}, {y}, {z}], type={}, rot={}]",
                o.id, o.shape, o.rotation
            )
        }
    }
}

pub(super) fn object_parts(object: &Scenery) -> (i32, Location) {
    let o = object.read();
    (o.id, o.location.clone())
}

pub(super) fn chunk_coords(l: &Location) -> (i32, i32, i32, i32, i32) {
    let [x, y, z] = l.coordinates();
    let (lx, ly) = (x - ((x >> 6) << 6), y - ((y >> 6) << 6));
    (lx >> 3, ly >> 3, lx & 7, ly & 7, z)
}

pub(super) fn idx(v: i32) -> Result<usize> {
    usize::try_from(v).map_err(|_| Error::Index)
}

/// `HouseManager.isInDungeon(player)`: the player's region is the
/// dungeon's (both null counts).
pub fn is_in_dungeon<V: Visit>(host: &mut V, house: &House, player: &V::P) -> Result<bool> {
    let location = host.location(player)?.ok_or(Error::Null)?;
    let region = host.region_at(&location)?;
    Ok(house.regions().dungeon.is_some_and(|d| d.same(&region)))
}

/// `rooms[z][x][y]` (ArrayIndexOutOfBounds past the edges).
pub(super) fn room_slot(m: &Manager, z: i32, x: i32, y: i32) -> Result<&Option<Room>> {
    m.rooms
        .get(idx(z)?)
        .and_then(|p| p.get(usize::try_from(x).ok()?))
        .and_then(|c| c.get(usize::try_from(y).ok()?))
        .ok_or(Error::Index)
}

/// The object a hotspot's decoration index shows: the crest adjusted id
/// for a crest, the decoration's object otherwise.
fn decoration_id(m: &Manager, hotspot: usize, decoration_index: i32) -> Result<i32> {
    let build = &tables::HOTSPOTS[hotspot];
    let d = build
        .decorations
        .get(idx(decoration_index)?)
        .ok_or(Error::Index)?
        .ok_or(Error::Null)?;
    Ok(if build.kind == HotspotType::Crest {
        crest_adjusted_id(d, m.style, m.crest)
    } else {
        decoration_object(&tables::DECORATIONS[d], m.style)
    })
}

/// `Decoration.getDecoration(player, object)`: the decoration built on the
/// hotspot at the object's tile, if it shows the object.
pub fn decoration_of<V: Visit>(
    host: &mut V,
    house: &House,
    player: &V::P,
    object: &Scenery,
) -> Result<Option<usize>> {
    let (id, l) = object_parts(object);
    let (cx, cy, ox, oy, mut z) = chunk_coords(&l);
    if is_in_dungeon(host, house, player)? {
        z = 3;
    }
    let m = house.manager.read().clone();
    let room = room_slot(&m, z, cx, cy)?.as_ref().ok_or(Error::Null)?;
    for h in &room.hotspots {
        if h.current_x == ox && h.current_y == oy && h.decoration_index != -1 {
            let d = tables::HOTSPOTS[h.hotspot]
                .decorations
                .get(idx(h.decoration_index)?)
                .ok_or(Error::Index)?
                .ok_or(Error::Null)?;
            if decoration_id(&m, h.hotspot, h.decoration_index)? == id {
                return Ok(Some(d));
            }
        }
    }
    Ok(None)
}

/// `getHotspot(object)` as a [`Spot`].
pub fn spot_of(m: &Manager, regions: &Regions, object: &Scenery) -> Result<Option<Spot>> {
    let (id, l) = object_parts(object);
    let Some(index) = m.hotspot_at(regions, &l, id)? else {
        return Ok(None);
    };
    let [x, y, mut z] = l.coordinates();
    if let Some(dungeon) = &regions.dungeon
        && ((x >> 6) << 8 | (y >> 6)) == dungeon.read().id()
    {
        z = 3;
    }
    let (cx, cy, ..) = chunk_coords(&l);
    Ok(Some(Spot {
        z: idx(z)?,
        x: idx(cx)?,
        y: idx(cy)?,
        index,
    }))
}

impl Manager {
    /// The BuildHotspot of a spot (`hotspot.getHotspot()`).
    pub fn hotspot(&self, s: Spot) -> Result<usize> {
        Ok(self.spot(s)?.hotspot)
    }
    fn spot(&self, s: Spot) -> Result<&super::Hotspot> {
        self.rooms[s.z][s.x][s.y]
            .as_ref()
            .ok_or(Error::Null)?
            .hotspots
            .get(s.index)
            .ok_or(Error::Index)
    }
    fn spot_mut(&mut self, s: Spot) -> Result<&mut super::Hotspot> {
        self.rooms[s.z][s.x][s.y]
            .as_mut()
            .ok_or(Error::Null)?
            .hotspots
            .get_mut(s.index)
            .ok_or(Error::Index)
    }
}

impl Room {
    /// `isBuilt(hotspot)`: the first hotspot of that kind holds a decoration.
    pub fn is_built(&self, hotspot: &str) -> bool {
        self.hotspots
            .iter()
            .find(|h| tables::HOTSPOTS[h.hotspot].name == hotspot)
            .is_some_and(|h| h.decoration_index > -1)
    }
    /// `getHotspot(build, x, y)`: the hotspot of that kind now at (x, y).
    pub fn hotspot_at(&self, build: usize, x: i32, y: i32) -> Option<usize> {
        self.hotspots
            .iter()
            .position(|h| h.current_x == x && h.current_y == y && h.hotspot == build)
    }
    /// `getStairs()`.
    pub fn stairs(&self) -> Option<usize> {
        self.hotspots.iter().position(|h| {
            let b = &tables::HOTSPOTS[h.hotspot];
            b.kind == HotspotType::Staircase
                || b.name == "LADDER"
                || b.name == "TRAPDOOR"
                || (b.name == "CENTREPIECE_1" && h.decoration_index == 4)
                || (b.name == "CENTREPIECE_2" && h.decoration_index == 2)
        })
    }
    /// `updateProperties(player, properties)`: redecorated, and the
    /// hotspots copied from the new properties keeping their positions and
    /// decorations when they are as many.
    pub fn update_properties(
        &mut self,
        host: &mut impl super::Host,
        properties: usize,
        style: usize,
    ) -> Result<()> {
        self.properties = properties;
        self.decorate(host, style)?;
        let fresh = tables::ROOMS[properties].hotspots;
        if self.hotspots.len() != fresh.len() {
            return Ok(());
        }
        for (h, &(hotspot, chunk_x, chunk_y, chunk_x2, chunk_y2)) in
            self.hotspots.iter_mut().zip(fresh)
        {
            h.hotspot = hotspot;
            h.chunk_x = chunk_x;
            h.chunk_y = chunk_y;
            h.chunk_x2 = chunk_x2;
            h.chunk_y2 = chunk_y2;
        }
        Ok(())
    }
}

pub(super) fn room_named(name: &str) -> usize {
    tables::ROOMS
        .iter()
        .position(|r| r.name == name)
        .expect("a RoomProperties of the table")
}

/// BuildOptionPlugin.isBuildable: rugs and staircases exclude each other.
fn is_buildable<F: Furnish>(
    host: &mut F,
    player: &F::P,
    room: &Room,
    hotspot: usize,
) -> Result<bool> {
    let (blocked, text) = match tables::HOTSPOTS[hotspot].name {
        "STAIRWAYS" | "STAIRS_DOWN" | "STAIRWAYS_DUNGEON" => (
            room.is_built("HALL_RUG"),
            "You can't build a staircase on a rug.",
        ),
        "HALL_RUG" | "HALL_RUG2" | "HALL_RUG3" => (
            room.is_built("STAIRWAYS")
                || room.is_built("STAIRS_DOWN")
                || room.is_built("STAIRWAYS_DUNGEON"),
            "You can't build a rug under a staircase.",
        ),
        "QUEST_STAIRWAYS" | "STAIRS_DOWN2" => (
            room.is_built("Q_HALL_RUG"),
            "You can't build a staircase on a rug.",
        ),
        "Q_HALL_RUG" | "Q_HALL_RUG2" | "Q_HALL_RUG3" => (
            room.is_built("QUEST_STAIRWAYS") || room.is_built("STAIRS_DOWN2"),
            "You can't build a rug under a staircase.",
        ),
        _ => (false, ""),
    };
    if blocked {
        host.message(player, text)?;
    }
    Ok(!blocked)
}

/// `BuildOptionPlugin.handle(player, node, option)` for "build" and
/// "remove".
pub fn handle_option<F: Furnish>(
    host: &mut F,
    player: &F::P,
    object: Option<&Scenery>,
    option: &str,
) -> Result<bool> {
    let house = host.own_house(player)?;
    if !house.manager.read().building_mode {
        host.message(player, "You have to be in building mode to do this.")?;
        return Ok(true);
    }
    if option == "remove" {
        let object = object.ok_or(Error::Null)?;
        let decoration = decoration_of(host, &house, player, object)?;
        if decoration.is_none() || !object.read().active {
            return Ok(false);
        }
        host.open_remove_decoration(player, object)?;
        return Ok(true);
    }
    host.set_hotspot_object(player, object)?;
    let object = object.ok_or(Error::Null)?;
    let (id, l) = object_parts(object);
    if is_door_hotspot(id) {
        if let Some(pos) = room_exists(host, &house, player, object)? {
            host.open_remove_room(player, pos)?;
            return Ok(true);
        }
        let amount = house.manager.read().room_amount();
        let maximum = {
            let level = host.player_static_level(player, CONSTRUCTION)?;
            Manager::maximum_rooms(&mut Level(level))?
        };
        if amount < maximum {
            host.open_component(player, ROOM_INTERFACE)?;
        } else {
            host.message(
                player,
                "You currently have the maximum amount of rooms available.",
            )?;
        }
        return Ok(true);
    }
    let regions = house.regions();
    let m = house.manager.read().clone();
    let spot = spot_of(&m, &regions, object)?;
    let buildable = match spot {
        None => false,
        Some(s) => {
            let room = m.room_at(&regions, &l)?.ok_or(Error::Null)?.clone();
            is_buildable(host, player, &room, m.spot(s)?.hotspot)?
        }
    };
    let Some(spot) = spot.filter(|_| buildable) else {
        let (cx, cy, ..) = chunk_coords(&l);
        let text = format!(
            "Construction (building):  {} : {} chunkX = {cx}, chunkY = {cy}",
            hotspot_text(spot.is_some()),
            scenery_text(Some(object)),
        );
        host.log("BuildOptionPlugin", "WARN", &text);
        return Ok(true);
    };
    let build = m.spot(spot)?.hotspot;
    if let Some(group) = tables::HOTSPOTS[build].linked {
        let linked = tables::LINKED[group];
        if linked[0] != build {
            let Some(room) = m.room_at(&regions, &l)? else {
                return Ok(true);
            };
            let (_, _, ox, oy, _) = chunk_coords(&l);
            if let Some(index) = room.hotspots.iter().position(|h| h.hotspot == linked[0]) {
                let h = &room.hotspots[index];
                let [x, y, z] = l.coordinates();
                let at = Location::new(x + (h.current_x - ox), y + (h.current_y - oy), z);
                // `RegionManager.getObject(location)`.
                let primary =
                    host.with_world(|w, _| w.object(at, -1, -1).map_err(dynamic_error))?;
                if let Some(primary) = primary {
                    host.set_hotspot_object(player, Some(&primary))?;
                    host.set_hotspot(player, Spot { index, ..spot })?;
                    open_build_interface(host, player, linked[0])?;
                }
            }
            return Ok(true);
        }
    }
    host.set_hotspot(player, spot)?;
    open_build_interface(host, player, build)?;
    Ok(true)
}

/// A level as the data's `Host` (getMaximumRooms reads the static level).
pub(super) struct Level(pub(super) i32);
impl super::Host for Level {
    fn region_load(&mut self, _: i32) -> Result<()> {
        Err(Error::Service("no region is loaded for a level".into()))
    }
    fn log(&mut self, _: &str, _: &str, _: &str) {}
    fn static_level(&mut self, _: i32) -> Result<i32> {
        Ok(self.0)
    }
}

/// `BuildingUtils.openBuildInterface(player, hotspot)`.
pub fn open_build_interface<F: Furnish>(host: &mut F, player: &F::P, hotspot: usize) -> Result<()> {
    host.open_component(player, BUILD_INTERFACE)?;
    let mut items: [Option<i32>; 7] = [None; 7];
    let mut mask = 0;
    let decorations = tables::HOTSPOTS[hotspot].decorations;
    for menu in 0..7usize {
        let offset = 97 + menu as i32 * 5;
        let invisible = decorations
            .get(menu)
            .is_none_or(|d| d.is_some_and(|d| tables::DECORATIONS[d].invisible));
        if invisible {
            for j in 0..5 {
                host.send_string(player, BUILD_INTERFACE, offset + j, "")?;
            }
            host.send_string(player, BUILD_INTERFACE, 140 + menu as i32, "")?;
            mask += 1 << (menu + 1);
            continue;
        }
        let d = decorations[menu].ok_or(Error::Null)?;
        let decoration = &tables::DECORATIONS[d];
        items[BUILD_INDEXES[menu]] = Some(decoration.interface_item);
        let name = host.item_name(decoration.interface_item)?;
        host.send_string(player, BUILD_INTERFACE, offset, &name)?;
        let mut has = host.level(player, CONSTRUCTION)? >= decoration.level;
        let mut names = std::collections::BTreeMap::new();
        if decoration.reqs_text.is_none() {
            for &(id, _) in decoration.items {
                let name = host.requirement_name(id)?;
                names.insert(id, name);
            }
        }
        let text = reqs_text(decoration, |id| names.get(&id).cloned().unwrap_or_default());
        for (j, line) in text.iter().enumerate() {
            if let Some(&(id, amount)) = decoration.items.get(j)
                && !host.contains(player, id, amount)?
            {
                has = false;
            }
            host.send_string(player, BUILD_INTERFACE, offset + 1 + j as i32, line)?;
        }
        if has {
            mask += 1 << (menu + 1);
        }
        let staff = has || host.is_staff(player)?;
        host.set_varp(player, MENU_VARP + menu as i32, i32::from(staff))?;
        host.send_string(
            player,
            BUILD_INTERFACE,
            140 + menu as i32,
            &format!("Level {}", decoration.level),
        )?;
    }
    host.set_varp(player, MENU_MASK_VARP, mask)?;
    host.send_items(player, BUILD_INTERFACE, 132, 8, &items)
}

/// ConstructionInterface's on(396): the build button of a slot.
pub fn build_button<W: super::workshop::Workshop>(
    host: &mut W,
    player: &W::P,
    button: i32,
    slot: i32,
) -> Result<bool> {
    use super::workshop;
    if button != BUILD_BUTTON {
        return Ok(false);
    }
    let spot = host.hotspot(player)?;
    let object = host.hotspot_object(player)?;
    let flatpack = host.flatpack_mode(player)?;
    if !flatpack {
        host.close_interface(player)?;
    }
    if (spot.is_none() || object.is_none()) && !flatpack {
        let text = format!(
            "Failed building decoration {} : {}",
            hotspot_text(spot.is_some()),
            scenery_text(object.as_ref()),
        );
        host.log("ConstructionInterface", "ERR", &text);
        return Ok(false);
    }
    // Slots are not in level order in the interface.
    let index = (if slot % 2 != 0 { 4 } else { 0 }) + (slot >> 1);
    let build = if flatpack {
        match host.selection(player)? {
            Some(build) => build,
            None => return Ok(false),
        }
    } else {
        let house = host.own_house(player)?;
        house.manager.read().hotspot(spot.ok_or(Error::Null)?)?
    };
    let decorations = tables::HOTSPOTS[build].decorations;
    if index >= decorations.len() as i32 {
        return Ok(false);
    }
    let d = decorations[idx(index)?].ok_or(Error::Null)?;
    let decoration = &tables::DECORATIONS[d];
    if !host.is_admin(player)? {
        if host.level(player, CONSTRUCTION)? < decoration.level {
            host.close_interface(player)?;
            host.message(
                player,
                &format!(
                    "You need to have a Construction level of {} to build that.",
                    decoration.level
                ),
            )?;
            return Ok(true);
        }
        if UPGRADE_ONLY.contains(&decoration.name) {
            host.close_interface(player)?;
            host.message(
                player,
                "That can only be built by upgrading the previous piece of furniture.",
            )?;
            return Ok(true);
        }
        for &(id, amount) in decoration.items {
            if !host.contains(player, id, amount)? {
                host.close_interface(player)?;
                host.message(player, "You don't have the right materials.")?;
                return Ok(true);
            }
        }
        for &tool in decoration.tools {
            if tool == WATERING_CAN {
                let mut water = false;
                for i in 0..=8 {
                    if host.contains(player, tool - i, 1)? {
                        water = true;
                        break;
                    }
                }
                if !water {
                    host.message(player, "You need a watering can to plant this.")?;
                    return Ok(true);
                }
                continue;
            }
            if !host.contains(player, tool, 1)? {
                host.close_interface(player)?;
                let name = host.item_name(tool)?;
                host.message(player, &format!("You need a {name} to build this."))?;
                return Ok(true);
            }
        }
        if flatpack {
            let bench = host
                .int_attribute(player, workshop::ATTRIBUTE_WORKBENCH_ID)?
                .unwrap_or(workshop::WORKBENCHES[0]);
            if workshop::bench_level(bench) < decoration.level {
                host.close_interface(player)?;
                host.message(player, "You cannot make this with this workbench.")?;
                return Ok(true);
            }
        }
    }
    if flatpack {
        workshop::produce_flatpack(host, player, d)?;
    } else {
        let (Some(spot), Some(object)) = (spot, object) else {
            return Err(Error::Null);
        };
        build_decoration(host, player, spot, d, &object, false, false)?;
    }
    Ok(true)
}

/// `NailType.get(player, amount)`: the best nails the player has enough of.
fn nail_type<F: Furnish>(host: &mut F, player: &F::P, amount: i32) -> Result<Option<usize>> {
    for i in (0..tables::NAILS.len()).rev() {
        if host.contains(player, tables::NAILS[i].item_id, amount)? {
            return Ok(Some(i));
        }
    }
    Ok(None)
}

/// BuildingUtils.canBuildDecoration.
fn can_build<F: Furnish>(
    host: &mut F,
    player: &F::P,
    room: &Room,
    decoration: usize,
) -> Result<bool> {
    match tables::DECORATIONS[decoration].name {
        "TENTACLE_MID" | "TENTACLE_SIDE" | "TENTACLE_CORNER" | "TENTACLE_FL" => {
            if !room.is_built("PRISON") {
                host.message(player, "You can't build a tentacle pool without a cage.")?;
                return Ok(false);
            }
            Ok(true)
        }
        "ROUND_SHIELD" | "SQUARE_SHIELD" | "KITE_SHIELD" => {
            let crest = host.own_house(player)?.manager.read().crest;
            if crest == super::house::NULL_CREST {
                host.dialogue_lines(
                    player,
                    &[
                        "You must speak to the chief herald of Falador before you can build",
                        "heraldic shields.",
                    ],
                )?;
                return Ok(false);
            }
            Ok(true)
        }
        _ => Ok(true),
    }
}

/// BuildingUtils.buildDecoration's pulse.
#[derive(Clone)]
pub struct BuildPulse {
    /// The hotspot of the room built in; `None` for a hotspot of no room
    /// (WorkbenchListeners' upgrade: `Hotspot(WORKBENCH, 3, 4, 4, 4)`).
    pub spot: Option<Spot>,
    /// The hotspot's BuildHotspot (an index of `HOTSPOTS`).
    pub hotspot: usize,
    /// The decoration (an index of `DECORATIONS`).
    pub decoration: usize,
    /// The hotspot's object.
    pub object: Scenery,
    /// The room's coordinates (`rooms[z][chunkX][chunkY]`).
    pub room: (usize, usize, usize),
    /// The dungeon region is the one built in.
    pub dungeon: bool,
    pub nails: i32,
    /// The nails' type (an index of `NAILS`).
    pub nail: Option<usize>,
    pub bypass_cost: bool,
    pub bypass_xp: bool,
}

/// `BuildingUtils.buildDecoration(player, hotspot, deco, object, bypassCost,
/// bypassXp)`.
pub fn build_decoration<F: Furnish>(
    host: &mut F,
    player: &F::P,
    spot: Spot,
    decoration: usize,
    object: &Scenery,
    bypass_cost: bool,
    bypass_xp: bool,
) -> Result<()> {
    let build = host.own_house(player)?.manager.read().spot(spot)?.hotspot;
    build_at(
        host,
        player,
        Some(spot),
        build,
        decoration,
        object,
        bypass_cost,
        bypass_xp,
    )
}

/// `buildDecoration(player, hotspot, deco, object, true, false)` for a
/// hotspot of no room: WorkbenchListeners' upgrade.
pub fn build_detached<F: Furnish>(
    host: &mut F,
    player: &F::P,
    hotspot: usize,
    decoration: usize,
    object: &Scenery,
) -> Result<()> {
    build_at(host, player, None, hotspot, decoration, object, true, false)
}

#[allow(clippy::too_many_arguments)]
fn build_at<F: Furnish>(
    host: &mut F,
    player: &F::P,
    spot: Option<Spot>,
    build: usize,
    decoration: usize,
    object: &Scenery,
    bypass_cost: bool,
    bypass_xp: bool,
) -> Result<()> {
    let nails = nail_amount(&tables::DECORATIONS[decoration]);
    let nail = if nails > 0 {
        nail_type(host, player, nails)?
    } else {
        None
    };
    if nails > 0 && nail.is_none() && !bypass_cost {
        host.message(player, "You don't have the right materials.")?;
        return Ok(());
    }
    let (_, l) = object_parts(object);
    let (cx, cy, _, _, mut z) = chunk_coords(&l);
    let house = host.own_house(player)?;
    let dungeon = is_in_dungeon(host, &house, player)?;
    if dungeon {
        z = 3;
    }
    let room = room_slot(&house.manager.read(), z, cx, cy)?.clone();
    let Some(room) = room else {
        return Err(Error::Null);
    };
    if !can_build(host, player, &room, decoration)? {
        return Ok(());
    }
    host.lock(player, 3)?;
    if let Some(animation) = tables::HOTSPOTS[build].animation {
        host.animate(player, animation)?;
    }
    host.run_build(
        player,
        BuildPulse {
            spot,
            hotspot: build,
            decoration,
            object: object.clone(),
            room: (idx(z)?, idx(cx)?, idx(cy)?),
            dungeon,
            nails,
            nail,
            bypass_cost,
            bypass_xp,
        },
    )
}

impl BuildPulse {
    /// One run of `pulse()`: true when it ends.
    pub fn pulse<F: Furnish>(&mut self, host: &mut F, player: &F::P) -> Result<bool> {
        let house = host.own_house(player)?;
        let build = self.hotspot;
        let animation = tables::HOTSPOTS[build].animation;
        let decoration = &tables::DECORATIONS[self.decoration];
        if self.nails > 0 && !self.bypass_cost {
            let nail = &tables::NAILS[self.nail.ok_or(Error::Null)?];
            if host.random(nail.bend_rate)? != 0 {
                host.message(player, "You use a nail.")?;
                self.nails -= 1;
            } else {
                host.message(player, "You accidently bend a nail.")?;
            }
            if let Some(animation) = animation {
                host.animate(player, animation)?;
            }
            if !host.remove(player, nail.item_id, 1)? {
                return Ok(true);
            }
            if self.nails > 0 {
                host.lock(player, 4)?;
                return Ok(false);
            }
        } else if decoration.tools.first() == Some(&WATERING_CAN) {
            for i in (0..=7).rev() {
                if let Some(slot) = host.slot_of(player, WATERING_CAN - i)?
                    && slot > -1
                {
                    let next = WATERING_CAN - if i == 7 { i + 2 } else { i + 1 };
                    host.replace_slot(player, next, slot)?;
                    break;
                }
            }
        }
        if self.bypass_cost
            || host.is_admin(player)?
            || host.remove_all_of(player, decoration.items)?
        {
            set_decoration(host, &house, player, self)?;
            if !self.bypass_xp {
                let xp = f64::from(decoration.experience);
                host.add_experience(player, CONSTRUCTION, xp)?;
                let id = decoration_object(decoration, house.manager.read().style);
                if FARMING_OBJECTS.contains(&id) {
                    host.add_experience(player, FARMING, xp)?;
                }
            }
            host.unlock(player)?;
        }
        Ok(true)
    }
}

/// The chunk's objects at (x, y) (`chunk.getObjects(x, y)`).
fn objects_at(chunk: &chunk::HandleChunk, x: i32, y: i32) -> Result<Vec<Option<Scenery>>> {
    let (x, y) = (idx(x)?, idx(y)?);
    let c = chunk.read();
    let objects = c.objects.read();
    Ok(objects
        .get(x)
        .and_then(|c| c.get(y))
        .ok_or(Error::Index)?
        .to_vec())
}

fn replace_with<A, S>(
    world: &mut crate::world::scene::World<'_, A, S>,
    object: &Scenery,
    id: i32,
) -> Result<()>
where
    A: crate::world::scene::Assets,
    S: crate::world::scene::Services<A>,
{
    // `SceneryBuilder.replace(o, o.transform(id))`.
    let (rotation, shape, location) = {
        let o = object.read();
        (o.rotation, o.shape, o.location.clone())
    };
    replace(world, object, id, rotation, shape, location)
}

/// What a staircase change leaves to do after the scene: the rooms on the
/// upper plane changed properties and the house reloads.
struct StairWork {
    reload: bool,
}

/// The region of `rooms[plane]`: the dungeon's for plane 3.
fn plane_region(regions: &Regions, plane: usize) -> Option<region::Handle> {
    if plane == 3 {
        regions.dungeon.clone()
    } else {
        regions.house.clone()
    }
}

/// `setDecoration(player, region, room, hotspot, object, deco)`.
fn set_decoration<F: Furnish>(
    host: &mut F,
    house: &House,
    player: &F::P,
    pulse: &BuildPulse,
) -> Result<()> {
    let regions = house.regions();
    let region = if pulse.dungeon {
        regions.dungeon.clone()
    } else {
        regions.house.clone()
    };
    let mut m = house.manager.read().clone();
    let style = m.style;
    let crest = m.crest;
    let spot = pulse.spot;
    let build = pulse.hotspot;
    let b = &tables::HOTSPOTS[build];
    let dec_index = b
        .decorations
        .iter()
        .position(|d| *d == Some(pulse.decoration))
        .map_or(-1, |i| i as i32);
    let object = pulse.object.clone();
    let (_, l) = object_parts(&object);
    let (lcx, lcy, _, _, lz) = chunk_coords(&l);
    let (rz, rx, ry) = pulse.room;
    let mut stairs = StairWork { reload: false };
    let mut updates = Vec::new();
    host.with_world(|world, _| {
        match b.kind {
            HotspotType::Staircase => {
                let z = if pulse.dungeon { 3 } else { lz };
                let rotation = m.rooms[rz][rx][ry].as_ref().ok_or(Error::Null)?.rotation;
                for i in -1..=1 {
                    let plane = ((z + if i == -1 { 3 } else { i }) % 4) as usize;
                    let (cx, cy) = (idx(lcx)?, idx(lcy)?);
                    let Some(r) = room_slot(&m, plane as i32, lcx, lcy)?.clone() else {
                        continue;
                    };
                    if r.rotation != rotation || r.properties().land {
                        continue;
                    }
                    let Some(h) = r.stairs() else {
                        updates.push(format!("Couldn't find stairs! {plane}"));
                        continue;
                    };
                    m.rooms[plane][cx][cy].as_mut().unwrap().hotspots[h].decoration_index =
                        dec_index;
                    let Some(reg) = plane_region(&regions, plane) else {
                        continue;
                    };
                    let chunk = chunk_of(&reg, cx, cy, plane % 3)?;
                    let hs = &r.hotspots[h];
                    let objects = objects_at(&chunk, hs.current_x, hs.current_y)?;
                    let hb = &tables::HOTSPOTS[hs.hotspot];
                    let shape = object.read().shape;
                    for o in objects.into_iter().flatten() {
                        if o.read().shape != shape {
                            continue;
                        }
                        let d = hb
                            .decorations
                            .get(idx(dec_index)?)
                            .ok_or(Error::Index)?
                            .ok_or(Error::Null)?;
                        replace_with(world, &o, decoration_object(&tables::DECORATIONS[d], style))?;
                        if plane == 1 {
                            let upper = match r.properties().name {
                                "SKILL_HALL" => Some("SKILL_HALL_2"),
                                "QUEST_HALL" => Some("QUEST_HALL_2"),
                                _ => None,
                            };
                            if let Some(upper) = upper {
                                updates.push(format!("update {plane} {cx} {cy} {upper}"));
                                stairs.reload = true;
                            }
                        }
                        break;
                    }
                }
            }
            HotspotType::Individual => {
                let id = decoration_object(&tables::DECORATIONS[pulse.decoration], style);
                replace_with(world, &object, id)?;
                // A hotspot of no room keeps its index to itself.
                if let Some(spot) = spot {
                    m.spot_mut(spot)?.decoration_index = dec_index;
                }
            }
            HotspotType::Crest | HotspotType::Recursive => {
                let region = region.clone().ok_or(Error::Null)?;
                let chunk = chunk_of(&region, idx(lcx)?, idx(lcy)?, idx(lz)?)?;
                for x in 0..8 {
                    for y in 0..8 {
                        let room = m.rooms[rz][rx][ry].as_ref().ok_or(Error::Null)?;
                        let Some(h) = room.hotspot_at(build, x, y) else {
                            continue;
                        };
                        m.rooms[rz][rx][ry].as_mut().unwrap().hotspots[h].decoration_index =
                            dec_index;
                        let object_id = hotspot_object(b, style);
                        let index =
                            chunk::get_index(&chunk, x, y, object_id, -1).map_err(dynamic_error)?;
                        if index == -1 {
                            continue;
                        }
                        let o = objects_at(&chunk, x, y)?[index as usize]
                            .clone()
                            .ok_or(Error::Null)?;
                        if o.read().id != object_id {
                            continue;
                        }
                        let id = if b.kind == HotspotType::Crest {
                            crest_adjusted_id(pulse.decoration, style, crest)
                        } else {
                            let d = b
                                .decorations
                                .get(idx(dec_index)?)
                                .ok_or(Error::Index)?
                                .ok_or(Error::Null)?;
                            decoration_object(&tables::DECORATIONS[d], style)
                        };
                        replace_with(world, &o, id)?;
                    }
                }
            }
            HotspotType::Linked => {
                let linked = b.linked.map(|g| tables::LINKED[g]).ok_or(Error::Null)?;
                let region = region.clone().ok_or(Error::Null)?;
                let chunk = chunk_of(&region, idx(lcx)?, idx(lcy)?, idx(lz)?)?;
                for x in 0..8 {
                    for y in 0..8 {
                        for &bh in linked {
                            let room = m.rooms[rz][rx][ry].as_ref().ok_or(Error::Null)?;
                            let Some(h) = room.hotspot_at(bh, x, y) else {
                                continue;
                            };
                            m.rooms[rz][rx][ry].as_mut().unwrap().hotspots[h].decoration_index =
                                dec_index;
                            let hb = &tables::HOTSPOTS[bh];
                            let object_id = hotspot_object(hb, style);
                            let index = chunk::get_index(&chunk, x, y, object_id, -1)
                                .map_err(dynamic_error)?;
                            if index == -1 {
                                continue;
                            }
                            let o = objects_at(&chunk, x, y)?[index as usize]
                                .clone()
                                .ok_or(Error::Null)?;
                            if o.read().id != object_id {
                                continue;
                            }
                            let d = hb
                                .decorations
                                .get(idx(dec_index)?)
                                .ok_or(Error::Index)?
                                .ok_or(Error::Null)?;
                            replace_with(
                                world,
                                &o,
                                decoration_object(&tables::DECORATIONS[d], style),
                            )?;
                        }
                    }
                }
            }
        }
        Ok(())
    })?;
    *house.manager.write() = m;
    finish_stairs(host, house, player, updates, stairs.reload)
}

/// The staircase's logged errors and upper-hall property changes, then
/// the reload (`player.getHouseManager().reload(player, true)`).
fn finish_stairs<F: Furnish>(
    host: &mut F,
    house: &House,
    player: &F::P,
    updates: Vec<String>,
    reload: bool,
) -> Result<()> {
    for update in updates {
        if let Some(rest) = update.strip_prefix("update ") {
            let parts: Vec<&str> = rest.split(' ').collect();
            let (z, x, y) = (
                parts[0].parse::<usize>().map_err(|_| Error::Index)?,
                parts[1].parse::<usize>().map_err(|_| Error::Index)?,
                parts[2].parse::<usize>().map_err(|_| Error::Index)?,
            );
            let mut room = house.manager.read().rooms[z][x][y]
                .clone()
                .ok_or(Error::Null)?;
            let style = house.manager.read().style;
            room.update_properties(host, room_named(parts[3]), style)?;
            house.manager.write().rooms[z][x][y] = Some(room);
            if reload {
                visit::reload(host, house, player, true)?;
            }
        } else {
            host.log("BuildingUtils", "ERR", &update);
        }
    }
    Ok(())
}

/// `BuildingUtils.removeDecoration(player, object)`.
pub fn remove_decoration<F: Furnish>(host: &mut F, player: &F::P, object: &Scenery) -> Result<()> {
    let house = host.own_house(player)?;
    let (id, l) = object_parts(object);
    if id == PORTAL && house.manager.read().portal_amount() <= 1 {
        return host.message(
            player,
            "You need at least one portal, how else would you leave your house?",
        );
    }
    let (cx, cy, ox, oy, lz) = chunk_coords(&l);
    let regions = house.regions();
    let mut z = lz;
    // The plane-z room is read before the dungeon check, as in the original.
    room_slot(&house.manager.read(), lz, cx, cy)?;
    let dungeon = is_in_dungeon(host, &house, player)?;
    if dungeon {
        z = 3;
    }
    let m = house.manager.read().clone();
    let room = room_slot(&m, z, cx, cy)?.as_ref().ok_or(Error::Null)?;
    for (i, h) in room.hotspots.iter().enumerate() {
        let object_id = if h.decoration_index < 0 {
            -1
        } else {
            decoration_id(&m, h.hotspot, h.decoration_index)?
        };
        if object_id == id && h.current_x == ox && h.current_y == oy {
            let d = tables::HOTSPOTS[h.hotspot]
                .decorations
                .get(idx(h.decoration_index)?)
                .ok_or(Error::Index)?
                .ok_or(Error::Null)?;
            host.animate(player, REMOVE_ANIMATION)?;
            let spot = Spot {
                z: idx(z)?,
                x: idx(cx)?,
                y: idx(cy)?,
                index: i,
            };
            unset_decoration(host, &house, player, &regions, dungeon, spot, object)?;
            for &(item, amount) in tables::DECORATIONS[d].refund_items {
                host.add_or_drop(player, item, amount)?;
            }
            break;
        }
    }
    Ok(())
}

/// The private `removeDecoration(player, region, room, hotspot, object,
/// style)`.
fn unset_decoration<F: Furnish>(
    host: &mut F,
    house: &House,
    player: &F::P,
    regions: &Regions,
    dungeon: bool,
    spot: Spot,
    object: &Scenery,
) -> Result<()> {
    let region = if dungeon {
        regions.dungeon.clone()
    } else {
        regions.house.clone()
    };
    let mut m = house.manager.read().clone();
    let style = m.style;
    let build = m.spot(spot)?.hotspot;
    let b = &tables::HOTSPOTS[build];
    let (_, l) = object_parts(object);
    let (lcx, lcy, _, _, lz) = chunk_coords(&l);
    let (rz, rx, ry) = (spot.z, spot.x, spot.y);
    let mut logs = Vec::new();
    let mut lower = None;
    host.with_world(|world, _| {
        match b.kind {
            HotspotType::Staircase => {
                let z = if dungeon { 3 } else { lz };
                let rotation = m.rooms[rz][rx][ry].as_ref().ok_or(Error::Null)?.rotation;
                for i in -1..=1 {
                    let plane = ((z + if i == -1 { 3 } else { i }) % 4) as usize;
                    let (cx, cy) = (idx(lcx)?, idx(lcy)?);
                    let Some(r) = room_slot(&m, plane as i32, lcx, lcy)?.clone() else {
                        continue;
                    };
                    if r.rotation != rotation {
                        continue;
                    }
                    let Some(h) = r.stairs() else {
                        logs.push(format!("Couldn't find stairs! {plane}"));
                        continue;
                    };
                    m.rooms[plane][cx][cy].as_mut().unwrap().hotspots[h].decoration_index = -1;
                    let Some(reg) = plane_region(regions, plane) else {
                        continue;
                    };
                    let chunk = chunk_of(&reg, cx, cy, plane % 3)?;
                    let hs = &r.hotspots[h];
                    let shape = object.read().shape;
                    for o in objects_at(&chunk, hs.current_x, hs.current_y)?
                        .into_iter()
                        .flatten()
                    {
                        if o.read().shape == shape {
                            let id = hotspot_object(&tables::HOTSPOTS[hs.hotspot], style);
                            replace_with(world, &o, id)?;
                            break;
                        }
                    }
                }
                if lz == 1 {
                    lower = match m.rooms[rz][rx][ry]
                        .as_ref()
                        .ok_or(Error::Null)?
                        .properties()
                        .name
                    {
                        "SKILL_HALL_2" => Some("SKILL_HALL"),
                        "QUEST_HALL_2" => Some("QUEST_HALL"),
                        _ => None,
                    };
                }
            }
            HotspotType::Individual => {
                replace_with(world, object, hotspot_object(b, style))?;
                m.spot_mut(spot)?.decoration_index = -1;
            }
            HotspotType::Crest | HotspotType::Recursive => {
                let region = region.clone().ok_or(Error::Null)?;
                let chunk = chunk_of(&region, idx(lcx)?, idx(lcy)?, idx(lz)?)?;
                for x in 0..8 {
                    for y in 0..8 {
                        let room = m.rooms[rz][rx][ry].as_ref().ok_or(Error::Null)?;
                        let Some(h) = room.hotspot_at(build, x, y) else {
                            continue;
                        };
                        let dec = room.hotspots[h].decoration_index;
                        if dec < 0 {
                            continue;
                        }
                        // The crest id is computed with the hotspot's own
                        // decoration list, as the original does.
                        let object_id = decoration_id(&m, build, dec)?;
                        let index =
                            chunk::get_index(&chunk, x, y, object_id, -1).map_err(dynamic_error)?;
                        m.rooms[rz][rx][ry].as_mut().unwrap().hotspots[h].decoration_index = -1;
                        if index == -1 {
                            continue;
                        }
                        if let Some(o) = objects_at(&chunk, x, y)?[index as usize].clone()
                            && o.read().id == object_id
                        {
                            replace_with(world, &o, hotspot_object(b, style))?;
                        }
                    }
                }
            }
            HotspotType::Linked => {
                let linked = b.linked.map(|g| tables::LINKED[g]).ok_or(Error::Null)?;
                let region = region.clone().ok_or(Error::Null)?;
                let chunk = chunk_of(&region, idx(lcx)?, idx(lcy)?, idx(lz)?)?;
                for x in 0..8 {
                    for y in 0..8 {
                        for &bh in linked {
                            let room = m.rooms[rz][rx][ry].as_ref().ok_or(Error::Null)?;
                            let Some(h) = room.hotspot_at(bh, x, y) else {
                                continue;
                            };
                            let dec = room.hotspots[h].decoration_index;
                            if dec < 0 {
                                continue;
                            }
                            let hb = &tables::HOTSPOTS[bh];
                            let d = hb
                                .decorations
                                .get(idx(dec)?)
                                .ok_or(Error::Index)?
                                .ok_or(Error::Null)?;
                            let object_id = decoration_object(&tables::DECORATIONS[d], style);
                            m.rooms[rz][rx][ry].as_mut().unwrap().hotspots[h].decoration_index = -1;
                            let index = chunk::get_index(&chunk, x, y, object_id, -1)
                                .map_err(dynamic_error)?;
                            if index == -1 {
                                continue;
                            }
                            if let Some(o) = objects_at(&chunk, x, y)?[index as usize].clone()
                                && o.read().id == object_id
                            {
                                replace_with(world, &o, hotspot_object(hb, style))?;
                            }
                        }
                    }
                }
            }
        }
        Ok(())
    })?;
    *house.manager.write() = m;
    for line in logs {
        host.log("BuildingUtils", "ERR", &line);
    }
    if let Some(lower) = lower {
        let mut room = house.manager.read().rooms[rz][rx][ry]
            .clone()
            .ok_or(Error::Null)?;
        let style = house.manager.read().style;
        room.update_properties(host, room_named(lower), style)?;
        house.manager.write().rooms[rz][rx][ry] = Some(room);
        visit::reload(host, house, player, true)?;
    }
    Ok(())
}

/// RemoveDialogue's answer: "Yes" (button 1) removes the decoration.
pub fn remove_answer<F: Furnish>(
    host: &mut F,
    player: &F::P,
    object: &Scenery,
    button: i32,
) -> Result<()> {
    if button == 1 {
        remove_decoration(host, player, object)?;
    }
    Ok(())
}

/// `BuildingUtils.getRoomPosition(player, door)`: the room beyond the door
/// (by its rotation) when the player stands in the door's room, else the
/// door's own room.
pub fn room_position<V: Visit>(
    host: &mut V,
    player: &V::P,
    door: &Scenery,
) -> Result<Option<[i32; 2]>> {
    let (_, l) = object_parts(door);
    let rotation = door.read().rotation;
    let at = host.location(player)?.ok_or(Error::Null)?;
    let (pcx, pcy, ..) = chunk_coords(&at);
    let (cx, cy, ..) = chunk_coords(&l);
    if pcx != cx || pcy != cy {
        return Ok(Some([cx, cy]));
    }
    Ok(match rotation {
        0 => Some([cx - 1, cy]),
        1 => Some([cx, cy + 1]),
        2 => Some([cx + 1, cy]),
        3 => Some([cx, cy - 1]),
        _ => None,
    })
}

/// `BuildingUtils.roomExists(player, door)`.
pub fn room_exists<V: Visit>(
    host: &mut V,
    house: &House,
    player: &V::P,
    door: &Scenery,
) -> Result<Option<[i32; 2]>> {
    let location = room_position(host, player, door)?.ok_or(Error::Null)?;
    let at = host.location(player)?.ok_or(Error::Null)?;
    let mut z = at.coordinates()[2];
    if is_in_dungeon(host, house, player)? {
        z = 3;
    }
    if house
        .manager
        .read()
        .has_room_at(z, location[0], location[1])?
    {
        return Ok(Some(location));
    }
    Ok(None)
}
