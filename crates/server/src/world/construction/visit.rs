//! HouseManager's visits and HouseZone: `preEnter`, `enter`, `postEnter`,
//! `leave`, `toggleBuildingMode`, `reload`, `expelGuests`, `enterDungeon`,
//! `isInHouse`, `isLoaded`, and the zone's `configure`, `enter`, `move`,
//! `death`, `leave` and its teardown pulse.
//!
//! A house is a [`House`]: the owner's manager and its region state, both
//! shared, so a guest's `poh_entry` reaches the house it entered while the
//! owner's call holds its own. No lock is held across a [`Visit`] call.
//! Checked by fixtures/construction-house.
use super::{
    Error, Result,
    build::{Builder, Regions},
    house::Manager,
    tables,
};
use crate::{
    definitions::item::Shared,
    world::{doors::Location, region},
};

/// Interface 399: the house loading screen.
pub const LOAD_INTERFACE: i32 = 399;
/// Sounds.POH_TELEPORT_984.
pub const TELEPORT_SOUND: i32 = 984;
/// Varp 261 (building mode) and 262 (the room count).
pub const BUILDING_VARP: i32 = 261;
pub const ROOMS_VARP: i32 = 262;
/// The house music track.
pub const MUSIC: i32 = 454;
/// The PoH tea and beer items HouseZone.leave removes (KETTLE_7688 to
/// CHEFS_DELIGHT_7755).
pub const HOUSE_ITEMS: std::ops::RangeInclusive<i32> = 7688..=7755;
/// StaySeated's attributes and timer.
pub const SEATED: &str = "con:stay-seated:seated";
pub const STANDING_UP: &str = "con:stay-seated:standing";
pub const STAY_SEATED: &str = "con:stay-seated";
/// The logout listener HouseZone.enter registers.
pub const LOGOUT_KEY: &str = "houselogout";
pub const ORIGINAL_LOCATION: &str = "/save:original-loc";

/// The house's region state: HouseManager's regions and HouseZone's
/// `previousRegion` and `previousDungeon` (-1: none).
#[derive(Clone)]
pub struct State {
    pub regions: Regions,
    pub previous_region: i32,
    pub previous_dungeon: i32,
}
impl Default for State {
    fn default() -> Self {
        Self {
            regions: Regions::default(),
            previous_region: -1,
            previous_dungeon: -1,
        }
    }
}

/// A player's HouseManager with its region and zone state.
#[derive(Clone)]
pub struct House {
    pub manager: Shared<Manager>,
    pub state: Shared<State>,
}
impl House {
    pub fn new(manager: Manager) -> Self {
        Self {
            manager: Shared::new(manager),
            state: Shared::new(State::default()),
        }
    }
    pub fn same(&self, other: &House) -> bool {
        self.manager.same(&other.manager)
    }
    pub fn regions(&self) -> Regions {
        self.state.read().regions.clone()
    }
}

/// The player and world services of a visit.
pub trait Visit: Builder {
    type P: Clone + PartialEq;
    /// `player.getHouseManager()`.
    fn own_house(&mut self, player: &Self::P) -> Result<House>;
    /// `player.getAttribute("poh_entry", fallback)`'s stored house.
    fn entry_house(&mut self, player: &Self::P) -> Result<Option<House>>;
    /// `player.setAttribute("poh_entry", house)`.
    fn set_entry_house(&mut self, player: &Self::P, house: &House) -> Result<()>;
    /// `setAttribute("/save:original-loc", location)`.
    fn set_original_location(&mut self, player: &Self::P, location: Option<Location>)
    -> Result<()>;
    /// `removeAttribute(player, "/save:original-loc")`.
    fn remove_original_location(&mut self, player: &Self::P) -> Result<()>;
    /// `getAttribute(player, key, false)` of a boolean attribute.
    fn attribute(&mut self, player: &Self::P, key: &str) -> Result<bool>;
    fn location(&mut self, player: &Self::P) -> Result<Option<Location>>;
    /// `player.getProperties().getTeleportLocation()`.
    fn teleport_location(&mut self, player: &Self::P) -> Result<Option<Location>>;
    fn set_teleport(&mut self, player: &Self::P, location: Option<Location>) -> Result<()>;
    fn lock(&mut self, player: &Self::P, ticks: i32) -> Result<()>;
    fn debug(&mut self, player: &Self::P, text: &str) -> Result<()>;
    fn message(&mut self, player: &Self::P, text: &str) -> Result<()>;
    /// `player.animate(Animation.RESET)`.
    fn animate_reset(&mut self, player: &Self::P) -> Result<()>;
    /// `openComponent(399)`, `playAudio(984)` and the 1-tick pulse that
    /// closes the interface (HouseManager.openLoadInterface).
    fn open_load_interface(&mut self, player: &Self::P) -> Result<()>;
    /// checkForAndSpawnServant's pulse, for a house with a servant.
    fn spawn_servant(&mut self, player: &Self::P, house: &House) -> Result<()>;
    fn set_varp(&mut self, player: &Self::P, varp: i32, value: i32) -> Result<()>;
    /// `getMusicPlayer().unlock(id, true)`.
    fn unlock_music(&mut self, player: &Self::P, id: i32) -> Result<()>;
    /// `StaySeated.unseat(player, forced)`.
    fn unseat(&mut self, player: &Self::P, forced: bool) -> Result<()>;
    /// `region.assemblePlayerList(z)`.
    fn players_on(&mut self, region: &region::Handle, z: usize) -> Result<Vec<Self::P>>;
    /// `location.getRegion()`: RegionManager.forId of its region id.
    fn region_at(&mut self, location: &Location) -> Result<region::Handle>;
    /// `region.isActive()`.
    fn is_active(&mut self, region: &region::Handle) -> Result<bool>;
    // HouseZone.
    /// MapZone.registerRegion(id) / unregisterRegion(id) of the house's zone.
    fn register_region(&mut self, house: &House, id: i32) -> Result<()>;
    fn unregister_region(&mut self, house: &House, id: i32) -> Result<()>;
    /// `registerLogoutListener(player, "houselogout", ...)`: at logout the
    /// player is put at this exit location.
    fn register_logout(&mut self, player: &Self::P, exit: Option<Location>) -> Result<()>;
    fn clear_logout(&mut self, player: &Self::P) -> Result<()>;
    fn remove_timer(&mut self, player: &Self::P, identifier: &str) -> Result<()>;
    /// `removeAll(player, item, container)` (INVENTORY, then BoB).
    fn remove_all(&mut self, player: &Self::P, item: i32, beast_of_burden: bool) -> Result<()>;
    /// `getPulseManager().clear()`, `getWalkingQueue().reset()` and the
    /// ClearMinimapFlag packet.
    fn stop_moving(&mut self, player: &Self::P) -> Result<()>;
    /// `submitWorldPulse` of the teardown pulse (HouseZone's anonymous
    /// Pulse(1)), which runs [`teardown`] once.
    fn submit_teardown(&mut self, house: &House, region: i32, dungeon: i32) -> Result<()>;
    /// RegionManager.removeRegion(id): out of the map, then
    /// `flagInactive(true)`.
    fn remove_region(&mut self, id: i32) -> Result<()>;
    /// `RegionManager.forId(id)`.
    fn region_by_id(&mut self, id: i32) -> Result<region::Handle>;
    /// `region.flagInactive()`.
    fn flag_inactive(&mut self, region: &region::Handle) -> Result<()>;
}

/// `HouseLocation.getExitLocation()`.
pub fn exit_location(location: usize) -> Option<Location> {
    tables::HOUSE_LOCATIONS[location]
        .exit
        .map(|(x, y, z)| Location::new(x, y, z))
}

/// Location.toString.
pub fn location_text(l: Option<&Location>) -> String {
    match l {
        None => "null".into(),
        Some(l) => {
            let [x, y, z] = l.coordinates();
            format!("[{x}, {y}, {z}]")
        }
    }
}

/// `isLoaded()`: an active house or dungeon region.
pub fn is_loaded(host: &mut impl Visit, house: &House) -> Result<bool> {
    let regions = house.regions();
    if let Some(h) = &regions.house
        && host.is_active(h)?
    {
        return Ok(true);
    }
    match &regions.dungeon {
        Some(d) => host.is_active(d),
        None => Ok(false),
    }
}

/// `isInHouse(player)`: loaded, and the player's region is the house's or
/// the dungeon's.
pub fn is_in_house<V: Visit>(host: &mut V, house: &House, player: &V::P) -> Result<bool> {
    if !is_loaded(host, house)? {
        return Ok(false);
    }
    let location = host.location(player)?.ok_or(Error::Null)?;
    let region = host.region_at(&location)?;
    let regions = house.regions();
    Ok(regions.house.as_ref().is_some_and(|h| h.same(&region))
        || regions.dungeon.as_ref().is_some_and(|d| d.same(&region)))
}

/// `construct()` of the house.
pub fn construct(host: &mut impl Visit, house: &House) -> Result<region::Handle> {
    let mut regions = house.regions();
    let mut manager = house.manager.read().clone();
    let result = manager.construct(&mut regions, &mut Constructing { host, house });
    *house.manager.write() = manager;
    house.state.write().regions = regions;
    result
}

/// The builder while a house is constructed: the zone is configured with
/// the house's regions as construct set them.
struct Constructing<'h, V> {
    host: &'h mut V,
    house: &'h House,
}
impl<V: Visit> super::Host for Constructing<'_, V> {
    fn region_load(&mut self, region: i32) -> Result<()> {
        self.host.region_load(region)
    }
    fn log(&mut self, origin: &str, level: &str, message: &str) {
        self.host.log(origin, level, message)
    }
    fn static_level(&mut self, skill: i32) -> Result<i32> {
        self.host.static_level(skill)
    }
}
impl<V: Visit> Builder for Constructing<'_, V> {
    type A = V::A;
    type S = V::S;
    type B = V::B;
    fn with_world<T>(
        &mut self,
        f: impl FnOnce(&mut crate::world::scene::World<'_, Self::A, Self::S>, &mut Self::B) -> Result<T>,
    ) -> Result<T> {
        self.host.with_world(f)
    }
    fn flag_active(&mut self, region: &region::Handle) -> Result<()> {
        self.host.flag_active(region)
    }
    fn link(&mut self, house: &region::Handle, dungeon: &region::Handle) -> Result<()> {
        self.host.link(house, dungeon)
    }
    fn configure_zone(&mut self, regions: &Regions) -> Result<()> {
        self.house.state.write().regions = regions.clone();
        zone_configure(self.host, self.house)
    }
}

/// `preEnter(player, buildingMode)`.
pub fn pre_enter<V: Visit>(
    host: &mut V,
    house: &House,
    player: &V::P,
    building: bool,
) -> Result<()> {
    let mode = house.manager.read().building_mode;
    if mode != building || !is_loaded(host, house)? {
        house.manager.write().building_mode = building;
        construct(host, house)?;
    }
    host.set_entry_house(player, house)?;
    let location = house.manager.read().location;
    host.set_original_location(player, exit_location(location))?;
    host.lock(player, 1)?;
    let base = house
        .regions()
        .house
        .map(|h| crate::world::dynamic_region::base_location(&h))
        .ok_or(Error::Null)?;
    let entry = enter_location(host, house)?;
    host.debug(
        player,
        &format!(
            "House location: {}, entry: {}",
            location_text(Some(&base)),
            location_text(entry.as_ref())
        ),
    )
}

/// `getEnterLocation()`.
pub fn enter_location(host: &mut impl Visit, house: &House) -> Result<Option<Location>> {
    let regions = house.regions();
    let manager = house.manager.read().clone();
    manager.enter_location(&regions, host)
}

/// `enter(player, buildingMode)`.
pub fn enter<V: Visit>(host: &mut V, house: &House, player: &V::P, building: bool) -> Result<()> {
    pre_enter(host, house, player, building)?;
    let entry = enter_location(host, house)?;
    host.set_teleport(player, entry)?;
    host.open_load_interface(player)?;
    post_enter(host, house, player, building)
}

/// `postEnter(player, buildingMode)`: the servant, varps 261 and 262 and
/// the house music.
pub fn post_enter<V: Visit>(
    host: &mut V,
    house: &House,
    player: &V::P,
    building: bool,
) -> Result<()> {
    if house.manager.read().servant.is_some() {
        host.spawn_servant(player, house)?;
    }
    host.set_varp(player, BUILDING_VARP, i32::from(building))?;
    let rooms = house.manager.read().room_amount();
    host.set_varp(player, ROOMS_VARP, rooms)?;
    host.unlock_music(player, MUSIC)
}

/// `HouseManager.leave(player)`: out of the house the player entered (else
/// their own) to its exit, when that house was built and they are in it.
pub fn leave<V: Visit>(host: &mut V, player: &V::P) -> Result<()> {
    let house = match host.entry_house(player)? {
        Some(house) => house,
        None => host.own_house(player)?,
    };
    if house.regions().house.is_none() {
        return Ok(());
    }
    if is_in_house(host, &house, player)? {
        host.animate_reset(player)?;
        let location = house.manager.read().location;
        host.set_teleport(player, exit_location(location))?;
    }
    Ok(())
}

/// `toggleBuildingMode(player, enable)`.
pub fn toggle_building_mode<V: Visit>(
    host: &mut V,
    house: &House,
    player: &V::P,
    enable: bool,
) -> Result<()> {
    if !is_in_house(host, house, player)? {
        return host.message(
            player,
            "Building mode really only helps if you're in a house.",
        );
    }
    if house.manager.read().building_mode != enable {
        if enable {
            expel_guests(host, house, player)?;
        }
        enter(host, house, player, enable)?;
        let mode = house.manager.read().building_mode;
        host.message(
            player,
            &format!("Building mode is now {}", if mode { "on." } else { "off." }),
        )?;
    }
    host.unseat(player, true)
}

/// `reload(player, buildingMode)`: rebuilt, the player at the same local
/// tile of the new house (or dungeon).
pub fn reload<V: Visit>(host: &mut V, house: &House, player: &V::P, building: bool) -> Result<()> {
    let location = host.location(player)?.ok_or(Error::Null)?;
    let [x, y, z] = location.coordinates();
    let (dx, dy) = (x - ((x >> 6) << 6), y - ((y >> 6) << 6));
    let region = host.region_at(&location)?;
    let in_dungeon = match &house.regions().dungeon {
        Some(d) => d.same(&region),
        None => false,
    };
    house.manager.write().building_mode = building;
    construct(host, house)?;
    let regions = house.regions();
    let target = match (&regions.dungeon, in_dungeon) {
        (Some(d), true) => d.clone(),
        _ => regions.house.clone().ok_or(Error::Null)?,
    };
    let [bx, by, _] = crate::world::dynamic_region::base_location(&target).coordinates();
    host.set_teleport(player, Some(Location::new(bx + dx, by + dy, z)))
}

/// `expelGuests(player)`: every other player on the house (and dungeon)
/// region leaves, plane by plane.
pub fn expel_guests<V: Visit>(host: &mut V, house: &House, player: &V::P) -> Result<()> {
    if !is_loaded(host, house)? {
        return Ok(());
    }
    let regions = house.regions();
    let house_region = regions.house.clone().ok_or(Error::Null)?;
    for z in 0..4 {
        let mut players = host.players_on(&house_region, z)?;
        if let Some(d) = &regions.dungeon {
            players.extend(host.players_on(d, z)?);
        }
        for p in players {
            if p != *player {
                leave(host, &p)?;
            }
        }
    }
    Ok(())
}

/// `enterDungeon(player)`.
pub fn enter_dungeon<V: Visit>(host: &mut V, house: &House, player: &V::P) -> Result<()> {
    if !house.manager.read().has_dungeon {
        return Ok(());
    }
    let location = host.location(player)?.ok_or(Error::Null)?;
    let [x, y, _] = location.coordinates();
    let dungeon = house.regions().dungeon.ok_or(Error::Null)?;
    let [bx, by, _] = crate::world::dynamic_region::base_location(&dungeon).coordinates();
    host.set_teleport(
        player,
        Some(Location::new(
            bx + (x - ((x >> 6) << 6)),
            by + (y - ((y >> 6) << 6)),
            0,
        )),
    )
}

// ------------------------------------------------------------ HouseZone

/// `HouseZone.configure()` (ZoneBuilder.configure): the zone type, the
/// previous regions unregistered, the house (and dungeon) registered.
pub fn zone_configure(host: &mut impl Visit, house: &House) -> Result<()> {
    let (previous_region, previous_dungeon, regions) = {
        let s = house.state.read();
        (s.previous_region, s.previous_dungeon, s.regions.clone())
    };
    if previous_region != -1 {
        host.unregister_region(house, previous_region)?;
    }
    if previous_dungeon != -1 {
        host.unregister_region(house, previous_dungeon)?;
    }
    let id = regions.house.as_ref().ok_or(Error::Null)?.read().id();
    host.register_region(house, id)?;
    if let Some(d) = &regions.dungeon {
        let id = d.read().id();
        host.register_region(house, id)?;
    }
    Ok(())
}

/// `HouseZone.enter(e)` for a player: the owner's regions remembered, the
/// logout listener registered, the seated timer removed; then MapZone's
/// enter (true).
pub fn zone_enter<V: Visit>(host: &mut V, house: &House, player: &V::P) -> Result<bool> {
    if host.own_house(player)?.same(house) {
        let regions = house.regions();
        let id = regions.house.as_ref().ok_or(Error::Null)?.read().id();
        house.state.write().previous_region = id;
        if let Some(d) = &regions.dungeon {
            let id = d.read().id();
            house.state.write().previous_dungeon = id;
        }
    }
    let location = house.manager.read().location;
    host.register_logout(player, exit_location(location))?;
    host.remove_timer(player, STAY_SEATED)?;
    Ok(true)
}

/// `HouseZone.move(e, from, to)` for a player: a seated player stays put
/// (and stands up unless already standing).
pub fn zone_move<V: Visit>(host: &mut V, player: &V::P) -> Result<bool> {
    if host.attribute(player, SEATED)? {
        host.stop_moving(player)?;
        if !host.attribute(player, STANDING_UP)? {
            host.unseat(player, false)?;
        }
        return Ok(false);
    }
    Ok(true)
}

/// `HouseZone.death(e, killer)` for a player: out of the house.
pub fn zone_death<V: Visit>(host: &mut V, player: &V::P) -> Result<bool> {
    leave(host, player)?;
    Ok(true)
}

/// `HouseZone.leave(e, logout)` for a player.
pub fn zone_leave<V: Visit>(
    host: &mut V,
    house: &House,
    player: &V::P,
    logout: bool,
) -> Result<bool> {
    let regions = house.regions();
    if let Some(dungeon) = &regions.dungeon
        && !logout
    {
        let destination = host.teleport_location(player)?;
        let location = host.location(player)?.ok_or(Error::Null)?;
        let [x, y, _] = location.coordinates();
        let current = ((x >> 6) << 8) | (y >> 6);
        let house_id = regions.house.as_ref().ok_or(Error::Null)?.read().id();
        let dungeon_id = dungeon.read().id();
        let in_house = current == house_id || current == dungeon_id;
        let dest = destination.map_or(-1, |d| {
            let [x, y, _] = d.coordinates();
            ((x >> 6) << 8) | (y >> 6)
        });
        if in_house || dest == house_id || dest == dungeon_id {
            return Ok(true);
        }
    }
    for item in HOUSE_ITEMS {
        host.remove_all(player, item, false)?;
        host.remove_all(player, item, true)?;
    }
    if host.own_house(player)?.same(house) {
        expel_guests(host, house, player)?;
        let (region, dungeon) = {
            let s = house.state.read();
            (s.previous_region, s.previous_dungeon)
        };
        host.submit_teardown(house, region, dungeon)?;
    }
    host.clear_logout(player)?;
    if !host.attribute(player, "kidnapped-by-random")? {
        host.remove_original_location(player)?;
    }
    Ok(true)
}

/// The teardown pulse's body: the house (and dungeon) region removed from
/// the map, unregistered from the zone and flagged inactive.
pub fn teardown(host: &mut impl Visit, house: &House, region: i32, dungeon: i32) -> Result<()> {
    let r = host.region_by_id(region)?;
    let dr = if dungeon != -1 {
        Some(host.region_by_id(dungeon)?)
    } else {
        None
    };
    host.remove_region(region)?;
    host.unregister_region(house, region)?;
    host.flag_inactive(&r)?;
    if let Some(dr) = dr {
        host.remove_region(dungeon)?;
        host.unregister_region(house, dungeon)?;
        host.flag_inactive(&dr)?;
    }
    Ok(())
}
