//! The canoes along the River Lum, ported from the pinned
//! `content/global/travel/canoe/CanoeListener.kt` (`CanoeListener`: the
//! canoe stations' chop-down, shape-canoe, float and paddle options, their
//! destination overrides, the shaping interface 52, the station map 53 and
//! the travel interface 758).
//!
//! Differential corpus: `fixtures/canoe` (oracle/canoe), replayed by
//! `tests/canoe.rs` over these functions with the oracle's declared state.
//! Every call outside the class is a [`Host`] method. docs/canoe.md has the
//! scope.
use crate::world::gathering::tools::Tool;

pub type Loc = [i32; 3];

/// The listener class (`scan.contentInterfaces`).
pub const CLASS: &str = "content.global.travel.canoe.CanoeListener";
/// The attributes the class keeps on the player.
pub const STATION_VARBIT_ATTRIBUTE: &str = "canoeStationVarbit";
pub const SELECTED_ATTRIBUTE: &str = "canoeSelected";
/// `Components.CANOE_52`, `CANOE_STATIONS_MAP_53`, `CANOE_TRAVEL_758`.
pub const SHAPING_INTERFACE: i32 = 52;
pub const DESTINATION_INTERFACE: i32 = 53;
pub const TRAVEL_INTERFACE: i32 = 758;
/// The black overlay and `Components.FADE_FROM_BLACK_170` (read as an
/// animation id for its duration, as the original does).
pub const BLACK_OVERLAY: i32 = 333;
pub const FADE_FROM_BLACK: i32 = 170;
pub const SHAPING_SILHOUETTE: [i32; 4] = [0, 9, 10, 8];
pub const SHAPING_TEXT: [i32; 4] = [0, 3, 2, 5];
pub const SHAPING_BUTTONS: [i32; 4] = [30, 31, 32, 33];
pub const DESTINATION_BUTTONS: [i32; 5] = [47, 48, 3, 6, 49];
pub const DESTINATION_HIDE_ROW: [i32; 5] = [10, 11, 12, 20, 18];
pub const DESTINATION_YOU_ARE_HERE: [i32; 5] = [25, 24, 23, 19, 0];
pub const TREE_FALLING_ANIMATION: i32 = 3304;
pub const PLAYER_PUSHING_ANIMATION: i32 = 3301;
pub const PUSHING_ANIMATION: i32 = 3304;
pub const SINKING_ANIMATION: i32 = 3305;
/// `Sounds.CANOE_ROLL_2731`.
pub const CANOE_ROLL: i32 = 2731;
/// `Skills.WOODCUTTING`.
pub const WOODCUTTING: i32 = 8;
/// `Scenery.A_SINKING_CANOE_12159` (the only sinking canoe the ride adds).
pub const SINKING_CANOE: i32 = 12159;
/// The tabs the ride removes.
pub const REMOVED_TABS: [i32; 9] = [0, 1, 2, 3, 4, 5, 6, 11, 12];
/// `CANOE_TRAVEL_ANIMATIONS[origin][destination]`.
pub const TRAVEL_ANIMATIONS: [[i32; 5]; 5] = [
    [0, 9890, 9889, 9888, 9887],
    [9906, 0, 9893, 9892, 9891],
    [9904, 9905, 0, 9895, 9894],
    [9901, 9902, 9903, 0, 9896],
    [9897, 9898, 9899, 9900, 0],
];
/// The shaping pulse's and the ride's anonymous classes.
pub const SHAPE_PULSE_CLASS: &str =
    "content.global.travel.canoe.CanoeListener$defineInterfaceListeners$2$1";
pub const TRAVEL_PULSE_CLASS: &str =
    "content.global.travel.canoe.CanoeListener$defineInterfaceListeners$4$1";

/// `CanoeStationSceneries`: (scenery id, varbit value), in declaration order.
pub const STATION_SCENERIES: [(i32, i32); 19] = [
    (12144, 0),
    (12145, 9),
    (12146, 10),
    (12147, 1),
    (12148, 2),
    (12149, 3),
    (12150, 4),
    (12151, 5),
    (12152, 6),
    (12153, 7),
    (12154, 8),
    (12155, 11),
    (12156, 12),
    (12157, 13),
    (12158, 14),
    (12159, 0),
    (12160, 0),
    (12161, 0),
    (12162, 0),
];
/// `CanoeStationSceneries.stationIdArray`.
pub const STATION_IDS: [i32; 19] = [
    12144, 12145, 12146, 12147, 12148, 12149, 12150, 12151, 12152, 12153, 12154, 12155, 12156,
    12157, 12158, 12159, 12160, 12161, 12162,
];
const TREE_FALLING: i32 = 9;
const TREE_FALLEN: i32 = 10;

/// `Canoes`, in declaration order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Canoe {
    pub level: i32,
    pub experience: f64,
    pub max_distance: i32,
    pub base_low: f64,
    pub base_high: f64,
    pub tier_mod_low: f64,
    pub tier_mod_high: f64,
    /// The varbit values of `treeShaped`, `canoePushing`, `canoeFloating`.
    pub shaped: i32,
    pub pushing: i32,
    pub floating: i32,
}
pub const CANOES: [Canoe; 4] = [
    canoe(12, 30.0, 1, 32.0, 100.0, 16.0, 50.0, [1, 5, 11]),
    canoe(27, 60.0, 2, 16.0, 50.0, 8.0, 25.0, [2, 6, 12]),
    canoe(42, 90.0, 3, 8.0, 25.0, 4.0, 12.5, [3, 7, 13]),
    canoe(57, 150.0, 4, 4.0, 12.5, 2.0, 6.25, [4, 8, 14]),
];
pub const LOG: usize = 0;
pub const WAKA: usize = 3;

#[allow(clippy::too_many_arguments)]
const fn canoe(
    level: i32,
    experience: f64,
    max_distance: i32,
    base_low: f64,
    base_high: f64,
    tier_mod_low: f64,
    tier_mod_high: f64,
    [shaped, pushing, floating]: [i32; 3],
) -> Canoe {
    Canoe {
        level,
        experience,
        max_distance,
        base_low,
        base_high,
        tier_mod_low,
        tier_mod_high,
        shaped,
        pushing,
        floating,
    }
}

/// `CanoeStationLocations`, in declaration order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Station {
    pub region: i32,
    pub varbit: i32,
    pub chop: Loc,
    pub float: Loc,
    pub facing: Loc,
    pub sink: Loc,
    pub destination: Loc,
    pub name: &'static str,
}
pub const STATIONS: [Station; 5] = [
    Station {
        region: 12850,
        varbit: 1839,
        chop: [3243, 3235, 0],
        float: [3243, 3237, 0],
        facing: [-1, 0, 0],
        sink: [3239, 3242, 0],
        destination: [3240, 3242, 0],
        name: "Lumbridge",
    },
    Station {
        region: 12852,
        varbit: 1840,
        chop: [3204, 3343, 0],
        float: [3202, 3343, 0],
        facing: [0, -1, 0],
        sink: [3199, 3344, 0],
        destination: [3199, 3344, 0],
        name: "the Champion's Guild",
    },
    Station {
        region: 12341,
        varbit: 1841,
        chop: [3112, 3409, 0],
        float: [3112, 3411, 0],
        facing: [-1, 0, 0],
        sink: [3109, 3411, 0],
        destination: [3109, 3415, 0],
        name: "Barbarian Village",
    },
    Station {
        region: 12342,
        varbit: 1842,
        chop: [3132, 3508, 0],
        float: [3132, 3510, 0],
        facing: [-1, 0, 0],
        sink: [3132, 3510, 0],
        destination: [3132, 3510, 0],
        name: "Edgeville",
    },
    Station {
        region: 12603,
        varbit: 0,
        chop: [0, 0, 0],
        float: [0, 0, 0],
        facing: [0, 0, 0],
        sink: [3142, 3795, 0],
        destination: [3139, 3796, 0],
        name: "the Wilderness Pond",
    },
];
pub const WILDERNESS: usize = 4;

/// `Location.regionId`: `(x >> 6) << 8 | (y >> 6)`.
pub fn region_id([x, y, _]: Loc) -> i32 {
    ((x >> 6) << 8) | (y >> 6)
}

/// `getCanoeStationbyLocation`: the station of the location's region (the
/// `!!` throws for any other).
pub fn station_by_location(at: Loc) -> Result<usize> {
    let region = region_id(at);
    STATIONS
        .iter()
        .position(|s| s.region == region)
        .ok_or(Error::Null)
}

/// `Location.transform(Location)`: the sum of the coordinates.
fn transform([x, y, z]: Loc, [dx, dy, dz]: Loc) -> Loc {
    [x + dx, y + dy, z + dz]
}

/// The agility binding's errors (a `!!` is [`Error::Null`]); the live
/// binding is the agility one's.
pub use crate::world::agility::{Error, Result};

/// One of the class's registrations, in its order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Registration {
    /// `setDest(SCENERY, stationIdArray, options...)`: false the chop-down
    /// location, true the float location.
    Dest(bool, &'static [&'static str]),
    /// `on(stationIdArray, SCENERY, options...)`.
    On(Handler, &'static [&'static str]),
    /// `onOpen(id)`.
    Open(i32),
    /// `on(id)` (an interface).
    Button(i32),
}

/// The scenery listeners' lambdas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Handler {
    Chop,
    Shape,
    Float,
    Paddle,
}

pub const CHOP_OPTIONS: &[&str] = &["chop-down"];
pub const FLOAT_DEST_OPTIONS: &[&str] = &["shape-canoe", "float canoe", "float log", "float waka"];

/// `defineDestinationOverrides`, then `defineListeners`, then
/// `defineInterfaceListeners`, as the class scan runs them.
pub const REGISTRATIONS: [Registration; 10] = [
    Registration::Dest(false, CHOP_OPTIONS),
    Registration::Dest(true, FLOAT_DEST_OPTIONS),
    Registration::On(Handler::Chop, CHOP_OPTIONS),
    Registration::On(Handler::Shape, &["shape-canoe"]),
    Registration::On(Handler::Float, &["float canoe", "float log", "float waka"]),
    Registration::On(Handler::Paddle, &["paddle log", "paddle canoe"]),
    Registration::Open(SHAPING_INTERFACE),
    Registration::Button(SHAPING_INTERFACE),
    Registration::Open(DESTINATION_INTERFACE),
    Registration::Button(DESTINATION_INTERFACE),
];

/// The clicked station: its id and tile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Target {
    pub id: i32,
    pub location: Loc,
}

/// A queued script and what its lambda captured.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Script {
    /// The chop-down's: the tree and its definition's varbit (`configFile`).
    Chop { tree: Target, varbit: Option<i32> },
    /// The float's: the station scenery, the station and the canoe.
    Float {
        node: Target,
        station: usize,
        canoe: usize,
    },
}

/// An individual pulse and its fields.
#[derive(Clone, Debug, PartialEq)]
pub enum CanoePulse {
    /// The shaping `Pulse(3)`: the button, the canoe, the station varbit and
    /// the axe.
    Shape {
        button: i32,
        canoe: usize,
        varbit: i32,
        axe: Tool,
    },
    /// The ride's `Pulse()`: origin, destination, the interface animation
    /// and the counter.
    Travel {
        origin: usize,
        destination: usize,
        animation: i32,
        counter: i32,
    },
}
impl CanoePulse {
    pub fn delay(&self) -> i32 {
        match self {
            CanoePulse::Shape { .. } => 3,
            CanoePulse::Travel { .. } => 1,
        }
    }
    pub fn class(&self) -> &'static str {
        match self {
            CanoePulse::Shape { .. } => SHAPE_PULSE_CLASS,
            CanoePulse::Travel { .. } => TRAVEL_PULSE_CLASS,
        }
    }
}

/// The calls the class makes outside itself. Every method acts on the
/// player the handler was given.
pub trait Host {
    /// The registrations, as the class scan makes them.
    fn register(&mut self, r: Registration) -> Result<()>;
    /// `player.location`.
    fn location(&mut self) -> Result<Loc>;
    /// `SkillingTool.getHatchet(player)`.
    fn hatchet(&mut self) -> Result<Option<Tool>>;
    /// `node.asScenery().definition.configFile`: the varbit id, if any.
    fn config_file(&mut self, scenery: Target) -> Result<Option<i32>>;
    fn message(&mut self, text: &str) -> Result<()>;
    /// `getStatLevel`, `getDynLevel`, `getFamiliarBoost`.
    fn static_level(&mut self, skill: i32) -> Result<i32>;
    fn dynamic_level(&mut self, skill: i32) -> Result<i32>;
    fn familiar_boost(&mut self, skill: i32) -> Result<i32>;
    /// `Animation(id).duration` (the definition's ticks).
    fn duration(&mut self, animation: i32) -> Result<i32>;
    fn lock(&mut self, ticks: i32) -> Result<()>;
    fn unlock(&mut self) -> Result<()>;
    /// `face(player, location)`.
    fn face(&mut self, at: Loc) -> Result<()>;
    /// ContentAPI `animate(player, animation)`.
    fn animate(&mut self, animation: i32) -> Result<()>;
    /// `player.animator.stop()`.
    fn animator_stop(&mut self) -> Result<()>;
    /// `queueScript(player, delay, QueueStrength.SOFT) { .. }`.
    fn queue_script(&mut self, delay: i32, script: Script) -> Result<()>;
    fn delay_script(&mut self, ticks: i32) -> Result<bool>;
    fn stop_executing(&mut self) -> Result<bool>;
    fn set_varbit(&mut self, varbit: i32, value: i32) -> Result<()>;
    /// `animateScenery(player, scenery, id)`: the player's own packet.
    fn animate_scenery_for(&mut self, scenery: Target, animation: i32) -> Result<()>;
    fn attribute(&mut self, key: &str, default: i32) -> Result<i32>;
    fn set_attribute(&mut self, key: &str, value: i32) -> Result<()>;
    fn open_interface(&mut self, id: i32) -> Result<()>;
    fn close_interface(&mut self) -> Result<()>;
    fn open_overlay(&mut self, id: i32) -> Result<()>;
    fn close_overlay(&mut self) -> Result<()>;
    fn play_audio(&mut self, id: i32) -> Result<()>;
    fn set_component_visibility(&mut self, iface: i32, child: i32, hide: bool) -> Result<()>;
    /// `submitIndividualPulse(player, pulse)`.
    fn submit_individual_pulse(&mut self, pulse: CanoePulse) -> Result<()>;
    /// `RandomFunction.randomDouble(max)`.
    fn random_double(&mut self, max: f64) -> Result<f64>;
    fn reward_xp(&mut self, skill: i32, xp: f64) -> Result<()>;
    /// `player.familiarManager.hasFamiliar()`.
    fn has_familiar(&mut self) -> Result<bool>;
    fn teleport(&mut self, at: Loc) -> Result<()>;
    fn animate_interface(&mut self, iface: i32, child: i32, animation: i32) -> Result<()>;
    /// `PacketRepository.send(MinimapState, MinimapStateContext(player, state))`.
    fn minimap_state(&mut self, state: i32) -> Result<()>;
    fn remove_tabs(&mut self, tabs: &[i32]) -> Result<()>;
    fn restore_tabs(&mut self) -> Result<()>;
    /// `SceneryBuilder.add(Scenery(id, at, rotation), ticks)`, then
    /// `animateScenery(it, animation)` (the region's flag).
    fn add_animated_scenery(
        &mut self,
        id: i32,
        at: Loc,
        rotation: i32,
        ticks: i32,
        animation: i32,
    ) -> Result<()>;
}

/// The class scan: `defineDestinationOverrides`, `defineListeners`,
/// `defineInterfaceListeners`.
pub fn define<H: Host + ?Sized>(h: &mut H) -> Result<()> {
    for r in REGISTRATIONS {
        h.register(r)?;
    }
    Ok(())
}

/// A destination override: the station's chop-down or float location.
pub fn destination(float: bool, node: Target) -> Result<Loc> {
    let station = &STATIONS[station_by_location(node.location)?];
    Ok(if float { station.float } else { station.chop })
}

/// `getAxeAnimation(axe)`.
pub fn axe_animation(axe: &Tool) -> i32 {
    match axe.name {
        "BRONZE_AXE" => 6744,
        "IRON_AXE" => 6743,
        "STEEL_AXE" => 6742,
        "BLACK_AXE" => 6741,
        "MITHRIL_AXE" => 6740,
        "ADAMANT_AXE" => 6739,
        "RUNE_AXE" => 6738,
        "DRAGON_AXE" => 6745,
        _ => axe.animation,
    }
}

/// `checkSuccess(player, resource, tool)`.
fn check_success<H: Host + ?Sized>(h: &mut H, canoe: &Canoe, tool: &Tool) -> Result<bool> {
    let level = h
        .dynamic_level(WOODCUTTING)?
        .wrapping_add(h.familiar_boost(WOODCUTTING)?);
    let host_ratio = h.random_double(100.0)?;
    let black = tool.name == "BLACK_AXE";
    let low_mod = if black {
        canoe.tier_mod_low / 2.0
    } else {
        canoe.tier_mod_low
    };
    let low = canoe.base_low + tool.ordinal as f64 * low_mod;
    let high_mod = if black {
        canoe.tier_mod_high / 2.0
    } else {
        canoe.tier_mod_high
    };
    let high = canoe.base_high + tool.ordinal as f64 * high_mod;
    let client_ratio = crate::world::gathering::random::skill_success_chance(low, high, level);
    Ok(host_ratio < client_ratio)
}

/// A scenery listener's lambda.
pub fn handle<H: Host + ?Sized>(h: &mut H, handler: Handler, node: Target) -> Result<bool> {
    match handler {
        Handler::Chop => chop(h, node),
        Handler::Shape => {
            let station = STATIONS[station_by_location(node.location)?];
            h.set_attribute(STATION_VARBIT_ATTRIBUTE, station.varbit)?;
            h.face(transform(station.float, station.facing))?;
            h.open_interface(SHAPING_INTERFACE)?;
            h.open_overlay(BLACK_OVERLAY)?;
            Ok(true)
        }
        Handler::Float => {
            let station = station_by_location(node.location)?;
            let canoe = canoe_of(h.attribute(SELECTED_ATTRIBUTE, 0)?)?;
            let s = STATIONS[station];
            h.set_varbit(s.varbit, CANOES[canoe].pushing)?;
            let ticks = h.duration(PLAYER_PUSHING_ANIMATION)?;
            h.lock(ticks)?;
            h.play_audio(CANOE_ROLL)?;
            h.face(transform(s.float, s.facing))?;
            h.queue_script(
                0,
                Script::Float {
                    node,
                    station,
                    canoe,
                },
            )?;
            Ok(true)
        }
        Handler::Paddle => {
            h.close_interface()?;
            h.open_interface(DESTINATION_INTERFACE)?;
            h.open_overlay(BLACK_OVERLAY)?;
            Ok(true)
        }
    }
}

/// `Canoes.indexMap[index]!!`.
fn canoe_of(index: i32) -> Result<usize> {
    usize::try_from(index)
        .ok()
        .filter(|&i| i < CANOES.len())
        .ok_or(Error::Null)
}

fn chop<H: Host + ?Sized>(h: &mut H, node: Target) -> Result<bool> {
    let station = STATIONS[station_by_location(node.location)?];
    let axe = h.hatchet()?;
    let varbit = h.config_file(node)?;
    let Some(axe) = axe else {
        h.message("You do not have an axe which you have the woodcutting level to use.")?;
        return Ok(true);
    };
    if h.static_level(WOODCUTTING)? < 12 {
        h.message("You need a woodcutting level of at least 12 to chop down this tree.")?;
        return Ok(true);
    }
    let ticks = h
        .duration(axe.animation)?
        .wrapping_add(h.duration(TREE_FALLING_ANIMATION)?);
    h.lock(ticks)?;
    h.face(transform(station.chop, station.facing))?;
    h.animate(axe.animation)?;
    let delay = h.duration(axe.animation)?;
    h.queue_script(delay, Script::Chop { tree: node, varbit })?;
    Ok(true)
}

/// A queued script's body at its stage.
pub fn script<H: Host + ?Sized>(h: &mut H, script: Script, stage: i32) -> Result<bool> {
    match (script, stage) {
        (Script::Chop { tree, varbit }, 0) => {
            h.animator_stop()?;
            h.set_varbit(varbit.ok_or(Error::Null)?, TREE_FALLING)?;
            h.animate_scenery_for(tree, TREE_FALLING_ANIMATION)?;
            let ticks = h.duration(TREE_FALLING_ANIMATION)?;
            h.delay_script(ticks)
        }
        (Script::Chop { varbit, .. }, 1) => {
            h.set_varbit(varbit.ok_or(Error::Null)?, TREE_FALLEN)?;
            h.unlock()?;
            h.stop_executing()
        }
        (Script::Float { node, .. }, 0) => {
            h.animate(PLAYER_PUSHING_ANIMATION)?;
            h.animate_scenery_for(node, PUSHING_ANIMATION)?;
            let ticks = h.duration(PLAYER_PUSHING_ANIMATION)?;
            h.delay_script(ticks)
        }
        (Script::Float { station, canoe, .. }, 1) => {
            h.set_varbit(STATIONS[station].varbit, CANOES[canoe].floating)?;
            h.unlock()?;
            h.animator_stop()?;
            h.stop_executing()
        }
        _ => h.stop_executing(),
    }
}

/// `onOpen(CANOE_SHAPING_INTERFACE)`.
pub fn open_shaping<H: Host + ?Sized>(h: &mut H) -> Result<bool> {
    for (i, canoe) in CANOES.iter().enumerate() {
        if h.static_level(WOODCUTTING)? >= canoe.level && i != LOG {
            h.set_component_visibility(SHAPING_INTERFACE, SHAPING_SILHOUETTE[i], true)?;
            h.set_component_visibility(SHAPING_INTERFACE, SHAPING_TEXT[i], false)?;
        }
    }
    Ok(true)
}

/// `on(CANOE_SHAPING_INTERFACE)`: a button.
pub fn shaping_button<H: Host + ?Sized>(h: &mut H, button: i32) -> Result<bool> {
    h.close_interface()?;
    let index = SHAPING_BUTTONS.iter().position(|&b| b == button);
    let canoe = index.ok_or(Error::Null)?;
    let varbit = h.attribute(STATION_VARBIT_ATTRIBUTE, 1839)?;
    let Some(axe) = h.hatchet()? else {
        h.message("You do not have an axe which you have the woodcutting level to use.")?;
        return Ok(true);
    };
    h.lock(4)?;
    h.animate(axe_animation(&axe))?;
    h.submit_individual_pulse(CanoePulse::Shape {
        button,
        canoe,
        varbit,
        axe,
    })?;
    Ok(true)
}

/// `onOpen(CANOE_DESTINATION_INTERFACE)` with the opened component's id.
pub fn open_destinations<H: Host + ?Sized>(h: &mut H, component: i32) -> Result<bool> {
    let canoe = canoe_of(h.attribute(SELECTED_ATTRIBUTE, 0)?)?;
    let at = h.location()?;
    let origin = station_by_location(at)?;
    for i in 0..STATIONS.len() {
        h.set_component_visibility(component, DESTINATION_HIDE_ROW[i], true)?;
        if i == WILDERNESS {
            if canoe == WAKA {
                h.set_component_visibility(component, DESTINATION_HIDE_ROW[i], false)?;
            }
        } else if i == origin {
            h.set_component_visibility(component, DESTINATION_YOU_ARE_HERE[i], false)?;
        } else if (i as i32 - origin as i32).abs() <= CANOES[canoe].max_distance {
            h.set_component_visibility(component, DESTINATION_HIDE_ROW[i], false)?;
        }
    }
    Ok(true)
}

/// `on(CANOE_DESTINATION_INTERFACE)`: a button.
pub fn destination_button<H: Host + ?Sized>(h: &mut H, button: i32) -> Result<bool> {
    let at = h.location()?;
    let origin = station_by_location(at)?;
    let destination = DESTINATION_BUTTONS
        .iter()
        .position(|&b| b == button)
        .unwrap_or(0);
    let animation = TRAVEL_ANIMATIONS[origin][destination];
    if h.has_familiar()? {
        h.message("You can't take a follower on a canoe.")?;
        return Ok(true);
    }
    let ticks = h
        .duration(animation)?
        .wrapping_add(1)
        .wrapping_add(h.duration(FADE_FROM_BLACK)?);
    h.lock(ticks)?;
    h.submit_individual_pulse(CanoePulse::Travel {
        origin,
        destination,
        animation,
        counter: 0,
    })?;
    Ok(true)
}

/// An individual pulse's `pulse()`.
pub fn pulse<H: Host + ?Sized>(h: &mut H, pulse: &mut CanoePulse) -> Result<bool> {
    match pulse {
        CanoePulse::Shape {
            button,
            canoe,
            varbit,
            axe,
        } => {
            let c = CANOES[*canoe];
            if check_success(h, &c, axe)? {
                let index = SHAPING_BUTTONS
                    .iter()
                    .position(|b| b == button)
                    .map_or(-1, |i| i as i32);
                h.set_attribute(SELECTED_ATTRIBUTE, index)?;
                h.set_varbit(*varbit, c.shaped)?;
                h.reward_xp(WOODCUTTING, c.experience)?;
                h.unlock()?;
                return Ok(true);
            }
            h.animate(axe_animation(axe))?;
            Ok(false)
        }
        CanoePulse::Travel {
            origin,
            destination,
            animation,
            counter,
        } => {
            let at = *counter;
            *counter = counter.wrapping_add(1);
            let dest = STATIONS[*destination];
            if at == 0 {
                h.open_interface(TRAVEL_INTERFACE)?;
                h.open_overlay(BLACK_OVERLAY)?;
                h.animate_interface(TRAVEL_INTERFACE, 3, *animation)?;
                h.minimap_state(2)?;
                h.remove_tabs(&REMOVED_TABS)?;
                return Ok(false);
            }
            let ride = h.duration(*animation)?.wrapping_add(1);
            if at == ride {
                h.teleport(dest.destination)?;
                h.close_interface()?;
                h.close_overlay()?;
                h.open_overlay(FADE_FROM_BLACK)?;
                return Ok(false);
            }
            let end = h
                .duration(*animation)?
                .wrapping_add(1)
                .wrapping_add(h.duration(FADE_FROM_BLACK)?);
            if at == end {
                h.unlock()?;
                h.restore_tabs()?;
                h.minimap_state(0)?;
                h.add_animated_scenery(SINKING_CANOE, dest.sink, 1, 3, SINKING_ANIMATION)?;
                h.message(&format!("You arrive at {}.", dest.name))?;
                h.message("Your canoe sinks from the long journey.")?;
                if *destination == WILDERNESS {
                    h.message(
                        "There are no trees nearby to make a new canoe. Guess you're walking.",
                    )?;
                }
                h.set_varbit(STATIONS[*origin].varbit, 0)?;
                return Ok(true);
            }
            Ok(false)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stations_are_found_by_region() {
        assert_eq!(station_by_location([3243, 3235, 0]), Ok(0));
        assert_eq!(station_by_location([3132, 3510, 0]), Ok(3));
        assert_eq!(station_by_location([3142, 3795, 0]), Ok(4));
        assert_eq!(station_by_location([3222, 3222, 0]), Ok(0));
        assert_eq!(station_by_location([2000, 2000, 0]), Err(Error::Null));
    }

    #[test]
    fn the_destination_overrides_name_the_station_tiles() {
        let tree = Target {
            id: 12144,
            location: [3241, 3235, 0],
        };
        assert_eq!(destination(false, tree), Ok([3243, 3235, 0]));
        assert_eq!(destination(true, tree), Ok([3243, 3237, 0]));
    }
}
