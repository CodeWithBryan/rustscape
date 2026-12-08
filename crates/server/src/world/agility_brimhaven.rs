//! The Brimhaven agility arena: the pinned
//! `content/global/skill/agility/brimhaven/BrimhavenCourse.java`,
//! `BrimhavenArena.java`, `FloorSpikes.java`, `SpinningBlades.java`,
//! `BladeTrap.java`, `DartTrap.java` and `PressurePad.java`, and
//! `content/global/handlers/iface/AgilityTicketInterface.java` (the ticket
//! exchange).
//!
//! The bodies are functions over [`BrimHost`], which extends the pyramid's
//! host; every call the original makes outside these classes is a required
//! method with no default. The anonymous Pulses are [`BrimPulse`] values a
//! world runs ([`pulse`]). The arena's statics (`LOCATION_TRAPS`,
//! `DISPENSERS` and `sawBladeActive`) are the host's.
use crate::world::agility::{
    AGILITY, Logout, Result, Walk, animation, fail, fail_walk, force_walk, force_walk_delayed,
    has_failed, hit_amount, walk,
};
use crate::world::agility_pyramid::{PyramidHost, direction_of, logical_direction, steps, toward};
use crate::world::force_movement::{self as fm, Direction, Location, Node, Priority, RunForm};
use crate::world::prayer::transform;

/// The classes' names.
pub const COURSE_CLASS: &str = "content.global.skill.agility.brimhaven.BrimhavenCourse";
pub const ARENA_CLASS: &str = "content.global.skill.agility.brimhaven.BrimhavenArena";
pub const TICKET_CLASS: &str = "content.global.handlers.iface.AgilityTicketInterface";
/// The zone's name (`super("Brimhaven agility arena", true)`) and region.
pub const ZONE_NAME: &str = "Brimhaven agility arena";
pub const REGION: i32 = 11157;
/// `OVERLAY` (`new Component(5)`) and the ticket (2996).
pub const OVERLAY: i32 = 5;
pub const TICKET: i32 = 2996;
/// The ticket exchange's component (`ComponentDefinition.forId(6)`).
pub const EXCHANGE: i32 = 6;
/// `DiaryType.KARAMJA`'s ordinal.
pub const KARAMJA: usize = 0;
/// The arena's varp (`setVarp(player, 309, ...)`).
pub const TAG_VARP: i32 = 309;

/// `BrimhavenCourse.newInstance`'s handlers, in order.
pub const COURSE_OPTIONS: [(i32, &str); 13] = [
    (3566, "swing-on"),
    (3578, "jump-on"),
    (3565, "climb-over"),
    (3553, "walk-on"),
    (3557, "walk-on"),
    (3570, "walk-on"),
    (3571, "walk-on"),
    (3572, "walk-on"),
    (3559, "walk-across"),
    (3561, "walk-across"),
    (3564, "swing-across"),
    (3551, "walk-on"),
    (3583, "climb-across"),
];

/// A MovementHook of `LOCATION_TRAPS`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trap {
    PressurePad,
    FloorSpikes,
    DartTrap,
    SpinningBlades,
    BladeTrap,
}

/// `configure()`'s `LOCATION_TRAPS.put` calls, in order.
pub const TRAPS: [(Location, Trap); 27] = [
    ([2800, 9579, 3], Trap::PressurePad),
    ([2799, 9579, 3], Trap::PressurePad),
    ([2800, 9557, 3], Trap::PressurePad),
    ([2799, 9557, 3], Trap::PressurePad),
    ([2772, 9585, 3], Trap::PressurePad),
    ([2772, 9584, 3], Trap::PressurePad),
    ([2800, 9568, 3], Trap::FloorSpikes),
    ([2799, 9568, 3], Trap::FloorSpikes),
    ([2772, 9552, 3], Trap::FloorSpikes),
    ([2772, 9551, 3], Trap::FloorSpikes),
    ([2761, 9573, 3], Trap::FloorSpikes),
    ([2761, 9574, 3], Trap::FloorSpikes),
    ([2788, 9557, 3], Trap::DartTrap),
    ([2789, 9557, 3], Trap::DartTrap),
    ([2794, 9573, 3], Trap::DartTrap),
    ([2794, 9574, 3], Trap::DartTrap),
    ([2777, 9568, 3], Trap::DartTrap),
    ([2778, 9568, 3], Trap::DartTrap),
    ([2778, 9579, 3], Trap::SpinningBlades),
    ([2783, 9574, 3], Trap::SpinningBlades),
    ([2778, 9557, 3], Trap::SpinningBlades),
    ([2788, 9579, 3], Trap::BladeTrap),
    ([2789, 9579, 3], Trap::BladeTrap),
    ([2783, 9551, 3], Trap::BladeTrap),
    ([2783, 9552, 3], Trap::BladeTrap),
    ([2761, 9584, 3], Trap::BladeTrap),
    ([2761, 9585, 3], Trap::BladeTrap),
];

/// `PlankSet`: each set's entrance and exit tiles of its three planks.
pub const PLANK_SETS: [([Location; 3], [Location; 3]); 2] = [
    (
        [[2797, 9591, 3], [2797, 9590, 3], [2797, 9589, 3]],
        [[2802, 9591, 3], [2802, 9590, 3], [2802, 9589, 3]],
    ),
    (
        [[2764, 9558, 3], [2764, 9557, 3], [2764, 9556, 3]],
        [[2769, 9558, 3], [2769, 9557, 3], [2769, 9556, 3]],
    ),
];

/// The saw blades `configure`'s pulse swaps: each blade's two tiles.
const SAW_BLADES: [(Location, Location); 3] = [
    ([2788, 9579, 3], [2789, 9579, 3]),
    ([2783, 9551, 3], [2783, 9552, 3]),
    ([2761, 9584, 3], [2761, 9585, 3]),
];

/// `DISPENSERS` as `configure` fills it: x from 2761 and y from 9546 by
/// 11, without (2805, 9590).
pub fn dispensers() -> Vec<Location> {
    let mut all = Vec::with_capacity(24);
    let mut x = 2761;
    while x < 2815 {
        let mut y = 9546;
        while y < 9600 {
            if !(x == 2805 && y == 9590) {
                all.push([x, y, 3]);
            }
            y += 11;
        }
        x += 11;
    }
    all
}

/// A scenery node as the course reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Object {
    pub id: i32,
    pub location: Location,
    pub rotation: i32,
}

/// An object `RegionManager.getObject` answered: its id, location, type
/// and rotation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placed {
    pub id: i32,
    pub location: Location,
    pub kind: i32,
    pub rotation: i32,
}

/// The anonymous Pulses, by the class they are.
#[derive(Debug, Clone, PartialEq)]
pub enum BrimPulse {
    /// The rope swing's `Pulse(1, player)` (`BrimhavenCourse$1`).
    RopeAnimation { object: Object, finish: bool },
    /// `handleHandHolds`' `Pulse(3, player)` (`$2`).
    HandHolds {
        last: Location,
        count: i32,
        dir: Direction,
        face: Direction,
        m: i32,
    },
    /// `handleBalancingRope`'s `Pulse(2, player)` (`$3`).
    RopeFall { dir: Direction },
    /// `handleMonkeyBars`' `Pulse(2, player)` (`$4`).
    MonkeyBars {
        dir: Direction,
        failed: bool,
        count: i32,
        delay: i32,
    },
    /// `handleBalancingLedge`'s `Pulse(2, player)` (`$5`).
    LedgeFall { dir: Direction, diff: i32 },
    /// `handlePlankObstacle`'s `Pulse(3)` (`$6`).
    PlankFall {
        start: Location,
        dir: Direction,
        finish: bool,
        delay: i32,
    },
    /// `handlePillarObstacle`'s `Pulse(2, player)` (`$7`).
    Pillar { dir: Direction, count: i32 },
    /// `handleLogBalance`'s `Pulse(2, player)` (`$8`).
    LogFall { dir: Direction },
    /// `BrimhavenArena.configure`'s `Pulse(1)` (`BrimhavenArena$1`).
    Arena,
    /// `FloorSpikes$1` (`Pulse(3, e)`).
    Spikes {
        l: Location,
        dir: Direction,
        start: Location,
    },
    /// `SpinningBlades$1` (`Pulse(3, e)`).
    Blades {
        l: Location,
        dir: Direction,
        start: Location,
    },
    /// `BladeTrap$1` (`Pulse(2, e)`).
    Saw { dir: Direction },
    /// `DartTrap$1` (`Pulse(2, e)`).
    Darts {
        l: Location,
        dir: Direction,
        start: Location,
        start_proj: Location,
        failed: bool,
        count: i32,
        delay: i32,
    },
    /// `PressurePad$1` (`Pulse(3, e)`).
    Pad {
        dest: Location,
        dir: Direction,
        start: Location,
    },
}

const PACKAGE: &str = "content.global.skill.agility.brimhaven.";

impl BrimPulse {
    /// `getClass().getName()`.
    pub fn class(&self) -> String {
        let name = match self {
            Self::RopeAnimation { .. } => "BrimhavenCourse$1",
            Self::HandHolds { .. } => "BrimhavenCourse$2",
            Self::RopeFall { .. } => "BrimhavenCourse$3",
            Self::MonkeyBars { .. } => "BrimhavenCourse$4",
            Self::LedgeFall { .. } => "BrimhavenCourse$5",
            Self::PlankFall { .. } => "BrimhavenCourse$6",
            Self::Pillar { .. } => "BrimhavenCourse$7",
            Self::LogFall { .. } => "BrimhavenCourse$8",
            Self::Arena => "BrimhavenArena$1",
            Self::Spikes { .. } => "FloorSpikes$1",
            Self::Blades { .. } => "SpinningBlades$1",
            Self::Saw { .. } => "BladeTrap$1",
            Self::Darts { .. } => "DartTrap$1",
            Self::Pad { .. } => "PressurePad$1",
        };
        format!("{PACKAGE}{name}")
    }
    /// `getDelay()`: the constructor's, or the last `setDelay`.
    pub fn delay(&self) -> i32 {
        match self {
            Self::RopeAnimation { .. } | Self::Arena => 1,
            Self::HandHolds { .. }
            | Self::Spikes { .. }
            | Self::Blades { .. }
            | Self::Pad { .. } => 3,
            Self::RopeFall { .. }
            | Self::LedgeFall { .. }
            | Self::Pillar { .. }
            | Self::LogFall { .. }
            | Self::Saw { .. } => 2,
            Self::MonkeyBars { delay, .. }
            | Self::PlankFall { delay, .. }
            | Self::Darts { delay, .. } => *delay,
        }
    }
    /// The `count` field of the classes that have one.
    pub fn counter(&self) -> Option<i32> {
        match self {
            Self::HandHolds { count, .. }
            | Self::MonkeyBars { count, .. }
            | Self::Pillar { count, .. }
            | Self::Darts { count, .. } => Some(*count),
            _ => None,
        }
    }
    /// Whether the pulse was made with a node (`Pulse(delay, node)`).
    pub fn has_node(&self) -> bool {
        !matches!(self, Self::PlankFall { .. } | Self::Arena)
    }
}

/// `CameraContext.CameraType` of the dart trap.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Camera {
    Position,
    Rotation,
    Reset,
}
impl Camera {
    pub fn name(self) -> &'static str {
        match self {
            Self::Position => "POSITION",
            Self::Rotation => "ROTATION",
            Self::Reset => "RESET",
        }
    }
}

/// What the arena asks of the world, for one player at a time.
pub trait BrimHost: PyramidHost {
    /// `getAchievementDiaryManager().getKaramjaGlove()`.
    fn karamja_glove(&mut self) -> Result<i32>;
    /// `getAttribute(key, fail)` of a Boolean, `setAttribute` of one and
    /// `removeAttribute(key)`.
    fn attribute_bool(&mut self, key: &str, fail: bool) -> Result<bool>;
    fn set_attribute_bool(&mut self, key: &str, value: bool) -> Result<()>;
    fn remove_attribute(&mut self, key: &str) -> Result<()>;
    /// `RandomFunction.randomize(value)`.
    fn randomize(&mut self, value: i32) -> Result<i32>;
    /// `HintIconManager.removeHintIcon(player, slot)`.
    fn remove_hint_icon(&mut self, slot: i32) -> Result<()>;
    /// `HintIconManager.registerHeightHintIcon(player, target, height)`.
    fn height_hint_icon(&mut self, target: Option<Location>, height: i32) -> Result<i32>;
    /// `getInterfaceManager().openOverlay(new Component(id))` and
    /// `closeOverlay()`.
    fn open_overlay(&mut self, id: i32) -> Result<()>;
    fn close_overlay(&mut self) -> Result<()>;
    /// `ClimbActionHandler.climb(player, Animation.create(id), destination)`.
    fn climb_animated(&mut self, animation: i32, destination: Location) -> Result<()>;
    /// `getInventory().add(new Item(id, amount))`.
    fn inventory_add_amount(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `GroundItemManager.create(new GroundItem(new Item(id, amount), at,
    /// player))`.
    fn ground_item(&mut self, id: i32, amount: i32, at: Location) -> Result<()>;
    /// `getInventory().contains(id, amount)`, `containsItem(new Item(id,
    /// amount))` and `remove(new Item(id, amount))`.
    fn inventory_contains(&mut self, id: i32, amount: i32) -> Result<bool>;
    fn inventory_contains_item(&mut self, id: i32, amount: i32) -> Result<bool>;
    fn inventory_remove(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `item.getName()`.
    fn item_name(&mut self, id: i32) -> Result<String>;
    /// MapZone `registerRegion(id)`.
    fn zone_region(&mut self, region: i32) -> Result<()>;
    /// `RegionManager.forId(id).isActive()` and
    /// `assemblePlayerList(plane)`.
    fn region_active(&mut self, region: i32) -> Result<bool>;
    fn region_players(&mut self, region: i32, plane: i32) -> Result<Vec<Node>>;
    /// `RegionManager.getObject(location)` with its type and rotation.
    fn placed_object(&mut self, at: Location) -> Result<Option<Placed>>;
    /// `SceneryBuilder.replace(remove, construct)` (`ticks` None) and
    /// `replace(remove, construct, ticks)`: the construct's id, rotation
    /// and type.
    fn replace_object(
        &mut self,
        remove: Placed,
        id: i32,
        rotation: i32,
        kind: i32,
        ticks: Option<i32>,
    ) -> Result<bool>;
    /// The course's object's `getCharge()`.
    fn charge(&mut self, object: Object) -> Result<i32>;
    /// `setCharge(charge)` of the object `getObject` answered.
    fn set_charge(&mut self, object: Placed, charge: i32) -> Result<()>;
    /// `GameWorld.getPulser().submit(pulse)` of one of these classes.
    fn submit_brim_pulse(&mut self, pulse: BrimPulse) -> Result<()>;
    /// The arena's statics: `LOCATION_TRAPS.get` and `put`, `DISPENSERS[i]`
    /// and its store, `sawBladeActive` and its store.
    fn brim_trap(&mut self, at: Location) -> Result<Option<Trap>>;
    fn put_brim_trap(&mut self, at: Location, trap: Trap) -> Result<()>;
    fn dispenser(&mut self, index: i32) -> Result<Option<Location>>;
    fn set_dispenser(&mut self, index: usize, at: Location) -> Result<()>;
    fn saw_blade_active(&mut self) -> Result<bool>;
    fn set_saw_blade_active(&mut self, active: bool) -> Result<()>;
    /// `getPulseManager().clear()` and `isMovingPulse()`.
    fn pulse_clear(&mut self) -> Result<()>;
    fn moving_pulse(&mut self) -> Result<bool>;
    /// `PacketRepository.send(ClearMinimapFlag.class, new PlayerContext(player))`.
    fn clear_minimap_flag(&mut self) -> Result<()>;
    /// `PacketRepository.send(CameraViewPacket.class, new CameraContext(...))`.
    fn camera(
        &mut self,
        kind: Camera,
        x: i32,
        y: i32,
        height: i32,
        speed: i32,
        zoom_speed: i32,
    ) -> Result<()>;
    /// `Projectile.create(start, end, id, startHeight, endHeight,
    /// startDelay, speed, angle, distance).send()`.
    fn projectile(&mut self, start: Location, end: Location, args: [i32; 7]) -> Result<()>;
    /// `Graphics.send(Graphics.create(id), at)`.
    fn graphics_at(&mut self, id: i32, at: Location) -> Result<()>;
    /// `player.animate(new Animation(id, delay))`.
    fn animate_delayed(&mut self, id: i32, delay: i32) -> Result<()>;
    /// `getSkills().updateLevel(skill, amount, maximum)`.
    fn update_level(&mut self, skill: i32, amount: i32, maximum: i32) -> Result<()>;
    /// `ComponentDefinition.forId(id).setPlugin(this)`.
    fn component_plugin(&mut self, id: i32) -> Result<()>;
}

fn required<T>(value: Option<T>) -> Result<T> {
    value.ok_or(crate::world::agility::Error::Null)
}

fn rotation_direction(object: &Object) -> Result<Direction> {
    direction_of(object.rotation)
}

/// `getExp(player, exp)`: ten per cent more above the first glove.
fn exp<H: BrimHost + ?Sized>(h: &mut H, exp: f64) -> Result<f64> {
    Ok(if h.karamja_glove()? > 1 {
        exp + exp * 0.10
    } else {
        exp
    })
}

/// `BrimhavenCourse.newInstance(null)`.
pub fn course_configure<H: BrimHost + ?Sized>(h: &mut H) -> Result<()> {
    for (id, option) in COURSE_OPTIONS {
        h.register_option(id, option)?;
    }
    Ok(())
}

/// `BrimhavenCourse.handle(player, node, option)`.
pub fn course_handle<H: BrimHost + ?Sized>(h: &mut H, object: Object) -> Result<bool> {
    let dir = rotation_direction(&object);
    let _start = h.player_location()?;
    match object.id {
        3566 => {
            let dir = dir?;
            let (sx, sy) = steps(dir);
            let start = transform(object.location, sx << 1, sy << 1, 0);
            let end = transform(object.location, -sx * 3, -sy * 3, 0);
            if has_failed(h, 1, 0.1)? {
                let mid = transform(start, -sx, -sy, 0);
                let dest = transform(h.player_location()?, 0, 0, -3);
                let hit = hit_amount(h)?;
                let m = fail_walk(
                    h,
                    2,
                    Some(start),
                    Some(mid),
                    Some(dest),
                    Some(animation(1105)),
                    26,
                    hit,
                    Some("You missed the rope!"),
                    None,
                )?;
                m.fm.write().end_animation = Some(h.shortcut_statics().reset);
                return Ok(true);
            }
            let xp = exp(h, 20.0)?;
            force_walk(
                h,
                -1,
                Some(start),
                Some(end),
                Some(animation(751)),
                25,
                xp,
                None,
                None,
            )?;
            h.submit_brim_pulse(BrimPulse::RopeAnimation {
                object,
                finish: false,
            })?;
        }
        3578 => pillar(h, object)?,
        3565 => {
            let here = h.player_location()?;
            let dir = logical_direction(here, object.location);
            let start = h.player_location()?;
            if has_failed(h, 1, 0.05)? {
                let end = toward(start, dir, 1);
                let hit = hit_amount(h)?;
                fail_walk(
                    h,
                    2,
                    Some(start),
                    Some(end),
                    Some(end),
                    Some(animation(1106)),
                    15,
                    hit,
                    Some("You lost your balance!"),
                    None,
                )?;
                let back = h.player_location()?;
                let walk_animation = h.statics().walk_animation;
                force_walk_delayed(
                    h,
                    -1,
                    Some(end),
                    Some(back),
                    Some(walk_animation),
                    10,
                    0.0,
                    None,
                    4,
                )?;
                return Ok(true);
            }
            let (sx, sy) = steps(dir);
            let end = transform(start, sx * 3, sy * 3, 0);
            let xp = exp(h, 8.0)?;
            force_walk(
                h,
                -1,
                Some(start),
                Some(end),
                Some(animation(1252)),
                6,
                xp,
                None,
                None,
            )?;
        }
        3553 | 3557 => balance(h, object, false)?,
        3570..=3572 => plank(h, object)?,
        3559 | 3561 => ledge(h, object)?,
        3564 => monkey_bars(h, object)?,
        3551 => balance(h, object, true)?,
        3583 => hand_holds(h, object)?,
        _ => return Ok(false),
    }
    Ok(true)
}

fn hand_holds<H: BrimHost + ?Sized>(h: &mut H, object: Object) -> Result<()> {
    if h.level(AGILITY)? < 20 {
        return h.message("You need an agility of at least 20 to get past this obstacle!");
    }
    let mut m = 0;
    let mut direction = rotation_direction(&object)?;
    let [x, y, _] = object.location;
    if (x == 2785 && y == 9544) || (x == 2759 && y == 9566) || (x == 2792 && y == 9592) {
        m = 4;
        direction = direction_of(direction.to_integer().wrapping_add(2) & 3)?;
    }
    h.lock_for(5)?;
    let dir = direction;
    let face = direction_of(rotation_direction(&object)?.to_integer().wrapping_sub(1) & 3)?;
    let start = h.player_location()?;
    h.set_direction(face)?;
    h.face_location(toward(start, face, 1))?;
    h.set_render(Some(1118 + m))?;
    h.appearance_sync()?;
    crate::world::agility::climb(
        h,
        -1,
        Some(animation(1117 + m)),
        Some(toward(start, dir, 1)),
        0.0,
        None,
        2,
    )?;
    h.logout_put("brimcourse", Logout::Agility(start))?;
    h.submit_brim_pulse(BrimPulse::HandHolds {
        last: toward(start, dir, 1),
        count: 0,
        dir,
        face,
        m,
    })
}

/// The balancing rope (`walk`, 10) and the log balance (12): the rope's
/// direction is the object's, the log's the player's toward it.
fn balance<H: BrimHost + ?Sized>(h: &mut H, object: Object, rope: bool) -> Result<()> {
    let dir = if rope {
        rotation_direction(&object)?
    } else {
        let here = h.player_location()?;
        logical_direction(here, object.location)
    };
    if has_failed(h, 1, 0.1)? {
        let end = toward(h.player_location()?, dir, 1);
        let start = h.player_location()?;
        force_walk(
            h,
            -1,
            Some(start),
            Some(end),
            Some(animation(762)),
            10,
            0.0,
            None,
            None,
        )?;
        return h.submit_brim_pulse(if rope {
            BrimPulse::RopeFall { dir }
        } else {
            BrimPulse::LogFall { dir }
        });
    }
    let start = h.player_location()?;
    let (sx, sy) = steps(dir);
    let end = transform(h.player_location()?, sx * 7, sy * 7, 0);
    let experience = exp(h, if rope { 10.0 } else { 12.0 })?;
    walk(
        h,
        Walk {
            course_index: -1,
            start,
            end,
            animation: Some(155),
            experience,
            message: None,
            infinite_run: false,
        },
    )
}

fn monkey_bars<H: BrimHost + ?Sized>(h: &mut H, object: Object) -> Result<()> {
    h.lock_for(5)?;
    let dir = direction_of((rotation_direction(&object)?.to_integer() + 2) % 4)?;
    h.set_render(Some(745))?;
    let start = h.player_location()?;
    let (sx, sy) = steps(dir);
    let statics = h.statics();
    let player = h.player();
    fm::run_static(
        &mut crate::world::agility::Fm(h),
        &statics,
        Some(player),
        Some(toward(start, dir, 1)),
        Some(transform(start, sx << 1, sy << 1, 0)),
        RunForm::Animations(Some(animation(742)), Some(animation(744))),
    )?;
    h.logout_put("brimcourse", Logout::Agility(start))?;
    h.submit_brim_pulse(BrimPulse::MonkeyBars {
        dir,
        failed: false,
        count: 0,
        delay: 2,
    })
}

fn ledge<H: BrimHost + ?Sized>(h: &mut H, object: Object) -> Result<()> {
    let diff = if object.id == 3561 { 0 } else { 1 };
    let start = h.player_location()?;
    let dir = logical_direction(start, object.location);
    let mut end = object.location;
    let mut xp = 0.0;
    if has_failed(h, 1, 0.15)? {
        h.lock_for(3)?;
        h.submit_brim_pulse(BrimPulse::LedgeFall { dir, diff })?;
    } else {
        xp = 16.0;
        let (sx, sy) = steps(dir);
        end = transform(object.location, sx * 6, sy * 6, 0);
    }
    let here = h.player_location()?;
    let experience = exp(h, xp)?;
    walk(
        h,
        Walk {
            course_index: -1,
            start: here,
            end,
            animation: Some(157 - diff),
            experience,
            message: None,
            infinite_run: false,
        },
    )
}

fn plank<H: BrimHost + ?Sized>(h: &mut H, object: Object) -> Result<()> {
    let here = h.player_location()?;
    let dir = logical_direction(here, object.location);
    let start = h.player_location()?;
    let (sx, sy) = steps(dir);
    let end = transform(start, sx * 7, sy * 7, 0);
    h.face_location(end)?;
    if h.charge(object)? == 500 {
        h.lock_for(7)?;
        walk(
            h,
            Walk {
                course_index: -1,
                start,
                end: transform(start, sx * 2, sy * 2, 0),
                animation: Some(1426),
                experience: 0.0,
                message: None,
                infinite_run: false,
            },
        )?;
        return h.submit_brim_pulse(BrimPulse::PlankFall {
            start,
            dir,
            finish: false,
            delay: 3,
        });
    }
    let experience = exp(h, 6.0)?;
    walk(
        h,
        Walk {
            course_index: -1,
            start,
            end,
            animation: Some(1426),
            experience,
            message: None,
            infinite_run: false,
        },
    )
}

fn pillar<H: BrimHost + ?Sized>(h: &mut H, object: Object) -> Result<()> {
    let here = h.player_location()?;
    let dir = logical_direction(here, object.location);
    let from = h.player_location()?;
    force_walk(
        h,
        -1,
        Some(from),
        Some(object.location),
        Some(animation(741)),
        10,
        0.0,
        None,
        None,
    )?;
    let start = h.player_location()?;
    h.logout_put("brimcourse", Logout::Agility(start))?;
    h.lock_for(12)?;
    h.submit_brim_pulse(BrimPulse::Pillar { dir, count: 0 })
}

/// `BrimhavenCourse.getDestination(node, n)`.
pub fn course_destination(n: Object) -> Result<Option<Location>> {
    let dir = rotation_direction(&n);
    let l = n.location;
    Ok(match n.id {
        3566 => {
            let (sx, sy) = steps(dir?);
            Some(transform(l, sx << 1, sy << 1, 0))
        }
        3564 => match [l[0], l[1]] {
            [2771, 9570] => Some([2772, 9569, 3]),
            [2771, 9577] => Some([2772, 9578, 3]),
            [2793, 9566] => Some([2794, 9567, 3]),
            [2793, 9559] => Some([2794, 9558, 3]),
            [2781, 9545] => Some([2782, 9546, 3]),
            [2774, 9545] => Some([2773, 9546, 3]),
            _ => None,
        },
        3551 | 3583 => Some(l),
        _ => None,
    })
}

/// `setDispenser(player)`.
pub fn set_dispenser<H: BrimHost + ?Sized>(h: &mut H) -> Result<()> {
    if !h.attribute_bool("brim-tagged", false)? {
        h.set_attribute_int("brim-tagcount", 0)?;
    }
    h.set_attribute_bool("brim-tagged", false)?;
    h.set_varp(TAG_VARP, 0, false)?;
    let mut index = h.randomize(24)?;
    if index == h.attribute_int("brim-tag", -1)? {
        index = (index + 1) % 24;
    }
    let icon = h.attribute_int("brim-icon", -1)?;
    if icon > -1 {
        h.remove_hint_icon(icon)?;
    }
    h.set_attribute_int("brim-tag", index)?;
    let target = h.dispenser(index)?;
    let slot = h.height_hint_icon(target, 50)?;
    h.set_attribute_int("brim-icon", slot)
}

/// The zone's `newInstance`: `ZoneBuilder.configure(this)`, whose
/// `configure()` registers the region, puts the traps, fills `DISPENSERS`
/// and submits the arena's pulse.
pub fn arena_configure<H: BrimHost + ?Sized>(h: &mut H) -> Result<()> {
    h.zone_uid(crate::world::zones::string_hash(ZONE_NAME))?;
    h.zone_region(REGION)?;
    for (at, trap) in TRAPS {
        h.put_brim_trap(at, trap)?;
    }
    for (i, at) in dispensers().into_iter().enumerate() {
        h.set_dispenser(i, at)?;
    }
    h.submit_brim_pulse(BrimPulse::Arena)
}

/// `BrimhavenArena.enter(entity)` of a player.
pub fn arena_enter<H: BrimHost + ?Sized>(h: &mut H) -> Result<bool> {
    h.open_overlay(OVERLAY)?;
    set_dispenser(h)?;
    Ok(true)
}

/// `BrimhavenArena.leave(entity, logout)` of a player.
pub fn arena_leave<H: BrimHost + ?Sized>(h: &mut H, logout: bool) -> Result<bool> {
    if !logout {
        h.close_overlay()?;
        h.remove_attribute("brim-tag")?;
        h.remove_attribute("brim-tagcount")?;
        let icon = h.attribute_int("brim-icon", -1)?;
        if icon > -1 {
            h.remove_hint_icon(icon)?;
            h.remove_attribute("brim-icon")?;
        }
    }
    // `return super.enter(entity)`: MapZone.enter of a player.
    Ok(true)
}

/// `BrimhavenArena.interact(entity, node, option)` of a player on a
/// scenery (`None` for any other node).
pub fn arena_interact<H: BrimHost + ?Sized>(h: &mut H, object: Option<Object>) -> Result<bool> {
    let Some(object) = object else {
        return Ok(false);
    };
    if object.id == 3610 {
        h.climb_animated(828, transform(object.location, 0, 0, 3))?;
        return Ok(true);
    }
    if object.id == 3608 || object.id == 3581 {
        let tag = h.attribute_int("brim-tag", 0)?;
        if Some(object.location) != h.dispenser(tag)? {
            h.message("Tag the pillar indicated by the yellow arrow to get an Agility ticket.")?;
            return Ok(true);
        }
        if h.attribute_bool("brim-tagged", false)? {
            h.message("You have already tagged this pillar.")?;
            return Ok(true);
        }
        h.set_attribute_bool("brim-tagged", true)?;
        let tags = h.attribute_int("brim-tagcount", 0)?.wrapping_add(1);
        h.set_attribute_int("brim-tagcount", tags)?;
        h.set_varp(TAG_VARP, 4, false)?;
        if tags > 1 {
            if !h.inventory_add_amount(TICKET, 1)? {
                let at = h.player_location()?;
                h.ground_item(TICKET, 1, at)?;
            }
            h.diary_finish(KARAMJA, 1, 0)?;
            h.item_message(TICKET, &["You have received an Agility Arena Ticket!"])?;
            h.message("You have received an Agility Arena Ticket!")?;
            return Ok(true);
        }
        h.message(
            "You get tickets by tagging more than one pillar in a row, tag the next pillar!",
        )?;
        h.send_dialogue_lines(&[
            "You get tickets by tagging more than one pillar in a row. <col=C04000>Tag the",
            "<col=C04000>next pillar for a ticket!</col>",
        ])?;
        return Ok(true);
    }
    Ok(false)
}

/// `BrimhavenArena.move(entity, loc, dest)` of a player.
pub fn arena_move<H: BrimHost + ?Sized>(h: &mut H, at: Location, dest: Location) -> Result<bool> {
    if !h.movement_locked()?
        && let Some(trap) = h.brim_trap(at)?
    {
        h.set_direction(logical_direction(at, dest))?;
        return trap_handle(h, trap, at);
    }
    Ok(true)
}

/// `BrimhavenArena.locationUpdate(entity, last)` of a player.
pub fn arena_location_update<H: BrimHost + ?Sized>(h: &mut H) -> Result<()> {
    if !h.movement_locked()? {
        let here = h.player_location()?;
        if let Some(trap) = h.brim_trap(here)? {
            let at = h.player_location()?;
            if !trap_handle(h, trap, at)? {
                if h.moving_pulse()? {
                    h.pulse_clear()?;
                }
                h.walking_reset()?;
            }
        }
    }
    Ok(())
}

/// `handlePlankSwitching()`.
fn plank_switching<H: BrimHost + ?Sized>(h: &mut H) -> Result<()> {
    let mut available = [false; 3];
    let mut i = 0;
    while i < 1 + h.randomize(2)? {
        let at = h.randomize(3)?;
        *available
            .get_mut(at as usize)
            .ok_or(crate::world::agility::Error::Index)? = true;
        i += 1;
    }
    for (i, avail) in available.into_iter().enumerate() {
        for (entrance, exit) in PLANK_SETS {
            let l = entrance[i];
            for x in 1..exit[i][0] - l[0] {
                if let Some(object) = h.placed_object(transform(l, x, 0, 0))? {
                    let id = if avail { 3573 } else { 3576 };
                    h.replace_object(object, id, object.rotation, object.kind, None)?;
                }
            }
            let charge = if avail { 1000 } else { 500 };
            let entry = required(h.placed_object(entrance[i])?)?;
            h.set_charge(entry, charge)?;
            let end = required(h.placed_object(exit[i])?)?;
            h.set_charge(end, charge)?;
        }
    }
    Ok(())
}

/// The trap's `handle(e, l)`.
pub fn trap_handle<H: BrimHost + ?Sized>(h: &mut H, trap: Trap, l: Location) -> Result<bool> {
    if trap == Trap::BladeTrap && !h.saw_blade_active()? {
        return Ok(true);
    }
    let dir = required(h.direction()?)?;
    let (sx, sy) = steps(dir);
    let start = transform(l, -sx, -sy, 0);
    h.pulse_clear()?;
    h.walking_reset()?;
    h.clear_minimap_flag()?;
    h.lock_for(if trap == Trap::DartTrap { 6 } else { 5 })?;
    let key = match trap {
        Trap::FloorSpikes => "floor-spikes",
        Trap::SpinningBlades => "spin-blades",
        Trap::BladeTrap => "blade-trap",
        Trap::DartTrap => "dart-trap",
        Trap::PressurePad => "pressure-pad",
    };
    h.logout_put(key, Logout::Agility(start))?;
    h.submit_brim_pulse(match trap {
        Trap::FloorSpikes => BrimPulse::Spikes { l, dir, start },
        Trap::SpinningBlades => BrimPulse::Blades { l, dir, start },
        Trap::BladeTrap => BrimPulse::Saw { dir },
        Trap::DartTrap => BrimPulse::Darts {
            l,
            dir,
            start,
            start_proj: transform(l, sx * 5, sy * 5, 0),
            failed: false,
            count: 0,
            delay: 2,
        },
        Trap::PressurePad => BrimPulse::Pad {
            dest: l,
            dir,
            start,
        },
    })?;
    Ok(false)
}

/// The animated object of `RegionManager.getObject(l)` (null throws).
fn object_animation<H: BrimHost + ?Sized>(h: &mut H, at: Location, id: i32) -> Result<()> {
    let object = required(h.placed_object(at)?)?;
    h.scenery_animation(
        crate::world::agility::Scenery {
            id: object.id,
            location: object.location,
        },
        id,
    )
}

/// The floor spikes', the blades' and the pad's shared body: a failure
/// (and the level message below `level`) walks back to `start` for the
/// hit, a success jumps two tiles on.
#[allow(clippy::too_many_arguments)]
fn jump_or_hit<H: BrimHost + ?Sized>(
    h: &mut H,
    l: Location,
    dir: Direction,
    start: Location,
    level: i32,
    chance: f64,
    message: &str,
    key: &str,
) -> Result<bool> {
    if has_failed(h, level, chance)? {
        if h.level(AGILITY)? < level {
            h.message(&format!(
                "You need an agility of at least {level} to get past this trap!"
            ))?;
        }
        let hit = (h.lifepoints()? / 12).max(2);
        let here = h.player_location()?;
        let m = fail_walk(
            h,
            1,
            Some(here),
            Some(start),
            Some(start),
            Some(animation(1114)),
            10,
            hit,
            Some(message),
            None,
        )?;
        m.fm.write().direction = Some(dir);
    } else {
        let (sx, sy) = steps(dir);
        force_walk(
            h,
            -1,
            Some(l),
            Some(transform(l, sx << 1, sy << 1, 0)),
            Some(animation(1115)),
            20,
            26.0,
            None,
            None,
        )?;
    }
    h.logout_remove(key)?;
    Ok(true)
}

/// SpinningBlades' `sendObjectAnimation(player, l)`'s object tile.
fn blade_tile(l: Location) -> Location {
    match l {
        [2778, 9579, 3] => [2777, 9580, 3],
        [2783, 9574, 3] => [2782, 9573, 3],
        [2778, 9557, 3] => [2777, 9556, 3],
        other => other,
    }
}

/// The `pulse()` of one of these pulses: whether it is done.
pub fn pulse<H: BrimHost + ?Sized>(h: &mut H, p: &mut BrimPulse) -> Result<bool> {
    match p {
        BrimPulse::RopeAnimation { object, finish } => {
            let scenery = crate::world::agility::Scenery {
                id: object.id,
                location: object.location,
            };
            if !*finish {
                h.scenery_animation(scenery, 1052)?;
                *finish = true;
                return Ok(false);
            }
            h.scenery_animation(scenery, -1)?;
            Ok(true)
        }
        BrimPulse::HandHolds {
            last,
            count,
            dir,
            face,
            m,
        } => {
            *count += 1;
            if *count == 1 {
                if has_failed(h, 1, 0.15)? {
                    h.set_render(None)?;
                    h.appearance_sync()?;
                    let hit = hit_amount(h)?;
                    fail(
                        h,
                        transform(*last, 0, 0, -3),
                        Some((1119 + *m, Priority::Mid)),
                        hit,
                        Some("You missed a hand hold!"),
                    )?;
                    h.logout_remove("brimcourse")?;
                    return Ok(true);
                }
            } else if *count == 6 {
                h.set_render(None)?;
                h.appearance_sync()?;
                let xp = exp(h, 22.0)?;
                force_walk(
                    h,
                    -1,
                    Some(*last),
                    Some(toward(*last, *dir, 1)),
                    Some(animation(1120 + *m)),
                    5,
                    xp,
                    None,
                    Some(*face),
                )?;
                h.logout_remove("brimcourse")?;
                return Ok(true);
            }
            h.logout_remove("brimcourse")?;
            let from = *last;
            *last = toward(*last, *dir, 1);
            force_walk(
                h,
                -1,
                Some(from),
                Some(*last),
                Some(animation(1118 + *m)),
                5,
                0.0,
                None,
                Some(*face),
            )?;
            Ok(false)
        }
        BrimPulse::RopeFall { dir } | BrimPulse::LogFall { dir } => {
            let d = direction_of((dir.to_integer() + 3) % 4)?;
            let (sx, sy) = steps(d);
            let dest = transform(h.player_location()?, sx << 1, sy << 1, -3);
            let hit = hit_amount(h)?;
            fail(
                h,
                dest,
                Some((764, Priority::Mid)),
                hit,
                Some("You lost your balance!"),
            )?;
            Ok(true)
        }
        BrimPulse::MonkeyBars {
            dir,
            failed,
            count,
            delay,
        } => {
            *count += 1;
            if *count == 1 {
                *failed = has_failed(h, 1, 0.15)?;
                if *failed {
                    *delay = 1;
                    h.player_animate(743)?;
                    return Ok(false);
                }
                *delay = 7;
                let (sx, sy) = steps(*dir);
                let start = toward(h.player_location()?, *dir, 1);
                let end = transform(h.player_location()?, sx * 7, sy * 7, 0);
                walk(
                    h,
                    Walk {
                        course_index: -1,
                        start,
                        end,
                        animation: Some(662),
                        experience: 0.0,
                        message: None,
                        infinite_run: false,
                    },
                )?;
            } else if *count == 2 {
                if *failed {
                    h.set_render(None)?;
                    h.appearance_sync()?;
                    let dest = transform(h.player_location()?, 0, 0, -3);
                    let hit = hit_amount(h)?;
                    fail(
                        h,
                        dest,
                        Some((768, Priority::Mid)),
                        hit,
                        Some("You missed a hand hold!"),
                    )?;
                    h.logout_remove("brimcourse")?;
                    return Ok(true);
                }
                h.logout_remove("brimcourse")?;
                let start = h.player_location()?;
                let end = toward(h.player_location()?, *dir, 1);
                let xp = exp(h, 14.0)?;
                force_walk(
                    h,
                    -1,
                    Some(start),
                    Some(end),
                    Some(animation(743)),
                    10,
                    xp,
                    None,
                    None,
                )?;
                return Ok(true);
            }
            Ok(false)
        }
        BrimPulse::LedgeFall { dir, diff } => {
            let d = direction_of((dir.to_integer() + 1) % 4)?;
            let (sx, sy) = steps(d);
            let dest = transform(h.player_location()?, sx, sy, -3);
            let hit = hit_amount(h)?;
            fail(
                h,
                dest,
                Some((761 - *diff, Priority::Mid)),
                hit,
                Some("You lost your balance!"),
            )?;
            Ok(true)
        }
        BrimPulse::PlankFall {
            start,
            dir,
            finish,
            delay,
        } => {
            if !*finish {
                *delay = 2;
                let dest = transform(h.player_location()?, 0, 0, -3);
                let hit = hit_amount(h)?;
                fail(
                    h,
                    dest,
                    Some((768, Priority::Mid)),
                    hit,
                    Some("You stepped on a broken piece of plank!"),
                )?;
                *finish = true;
                return Ok(false);
            }
            let here = h.player_location()?;
            walk(
                h,
                Walk {
                    course_index: -1,
                    start: here,
                    end: toward(*start, *dir, 1),
                    animation: None,
                    experience: 0.0,
                    message: None,
                    infinite_run: false,
                },
            )?;
            Ok(true)
        }
        BrimPulse::Pillar { dir, count } => {
            if *count == 0 && has_failed(h, 1, 0.15)? {
                let d = direction_of((dir.to_integer() + 3) % 4)?;
                let player = h.player();
                h.unlock(player)?;
                h.lock_for(2)?;
                let (sx, sy) = steps(d);
                let dest = transform(h.player_location()?, sx << 1, sy << 1, -3);
                let hit = hit_amount(h)?;
                fail(
                    h,
                    dest,
                    Some((764, Priority::Mid)),
                    hit,
                    Some("You lost your balance!"),
                )?;
                h.logout_remove("brimcourse")?;
                return Ok(true);
            }
            let start = h.player_location()?;
            let end = toward(h.player_location()?, *dir, 1);
            let xp = if *count == 5 { exp(h, 18.0)? } else { 0.0 };
            force_walk(
                h,
                -1,
                Some(start),
                Some(end),
                Some(animation(741)),
                10,
                xp,
                None,
                None,
            )?;
            h.logout_remove("brimcourse")?;
            *count += 1;
            Ok(*count == 6)
        }
        BrimPulse::Arena => {
            if !h.region_active(REGION)? {
                return Ok(false);
            }
            if h.world_ticks()? % 100 == 0 {
                for z in 0..4 {
                    for player in h.region_players(REGION, z)? {
                        let before = h.switch_player(player)?;
                        let result = set_dispenser(h);
                        h.switch_player(before)?;
                        result?;
                    }
                }
                plank_switching(h)?;
            }
            let ticks = 3;
            if h.world_ticks()? % ticks == 0 {
                let active = !h.saw_blade_active()?;
                h.set_saw_blade_active(active)?;
                if active {
                    for (blade, rest) in SAW_BLADES {
                        let object = required(h.placed_object(blade)?)?;
                        h.replace_object(object, 3567, object.rotation, 10, Some(ticks))?;
                        let object = required(h.placed_object(rest)?)?;
                        h.replace_object(object, 0, object.rotation, object.kind, Some(ticks))?;
                    }
                }
            }
            Ok(false)
        }
        BrimPulse::Spikes { l, dir, start } => {
            object_animation(h, *l, 1111)?;
            jump_or_hit(
                h,
                *l,
                *dir,
                *start,
                20,
                0.25,
                "You were hit by some floor spikes!",
                "floor-spikes",
            )
        }
        BrimPulse::Blades { l, dir, start } => {
            object_animation(h, blade_tile(*l), 1107)?;
            jump_or_hit(
                h,
                *l,
                *dir,
                *start,
                40,
                0.15,
                "You were hit by the spinning blades.",
                "spin-blades",
            )
        }
        BrimPulse::Pad { dest, dir, start } => {
            h.graphics_at(271, *dest)?;
            jump_or_hit(
                h,
                *dest,
                *dir,
                *start,
                20,
                0.25,
                "You were hit by some falling rocks!",
                "pressure-pad",
            )
        }
        BrimPulse::Saw { dir } => {
            let mut direction = *dir;
            let mut d = direction_of(direction.to_integer().wrapping_add(2) & 3)?;
            let ahead = toward(h.player_location()?, *dir, 1);
            if h.placed_object(ahead)?.is_some() {
                std::mem::swap(&mut d, &mut direction);
            }
            let at = h.player_location()?;
            let to = toward(at, direction, 1);
            let m = fail_walk(
                h,
                1,
                Some(at),
                Some(to),
                Some(to),
                Some(animation(846)),
                10,
                3,
                Some("You were hit by the saw blade!"),
                None,
            )?;
            m.fm.write().direction = Some(d);
            h.logout_remove("blade-trap")?;
            Ok(true)
        }
        BrimPulse::Darts {
            l,
            dir,
            start,
            start_proj,
            failed,
            count,
            delay,
        } => {
            *count += 1;
            let (sx, sy) = steps(*dir);
            let l = *l;
            match *count {
                1 => {
                    *failed = has_failed(h, 40, 0.15)?;
                    if *failed {
                        if h.level(AGILITY)? < 40 {
                            h.message("You need an agility of at least 40 to get past this trap!")?;
                        }
                        h.projectile(*start_proj, l, [270, 0, 10, 46, 85, 5, 11])?;
                        *delay = 3;
                    } else {
                        h.camera(
                            Camera::Position,
                            start_proj[0] + sx * 4,
                            start_proj[1] + sy * 4,
                            350,
                            1,
                            100,
                        )?;
                        h.camera(Camera::Rotation, l[0], l[1], 350, 1, 100)?;
                        h.projectile(
                            *start_proj,
                            transform(l, -sx * 4, -sy * 4, 0),
                            [270, 0, 0, 46, 200, 5, 11],
                        )?;
                    }
                }
                2 => {
                    if *failed {
                        let hit = (h.lifepoints()? / 12).max(2);
                        *delay = 1;
                        let m = fail_walk(
                            h,
                            1,
                            Some(l),
                            Some(*start),
                            Some(*start),
                            Some(animation(1114)),
                            10,
                            hit,
                            None,
                            None,
                        )?;
                        m.fm.write().direction = Some(*dir);
                    } else {
                        if dir.to_integer() % 2 != 0 {
                            let m = if *dir == Direction::West { -1 } else { 1 };
                            h.camera(Camera::Position, l[0] - 5 * m, l[1] - 5 * m, 400, 8, 6)?;
                            h.camera(Camera::Rotation, l[0] + 2 * m, l[1], 350, 8, 1)?;
                        } else {
                            let m = if *dir == Direction::South { -1 } else { 1 };
                            h.camera(Camera::Position, l[0] + 5 * m, l[1] - 5 * m, 400, 8, 6)?;
                            h.camera(Camera::Rotation, l[0], l[1] + 2 * m, 350, 8, 1)?;
                        }
                        h.lock_for(7)?;
                        h.animate_delayed(1110, 20)?;
                        *delay = 5;
                    }
                }
                3 => {
                    if *failed {
                        h.message(
                            "You were hit by some darts, something on them makes you feel dizzy!",
                        )?;
                        let drain = 2 + h.randomize(2)?;
                        h.update_level(AGILITY, -drain, 0)?;
                        h.logout_remove("dart-trap")?;
                        return Ok(true);
                    }
                    *delay = 2;
                    walk(
                        h,
                        Walk {
                            course_index: -1,
                            start: l,
                            end: transform(l, sx << 1, sy << 1, 0),
                            animation: None,
                            experience: 30.0,
                            message: None,
                            infinite_run: false,
                        },
                    )?;
                }
                4 => {
                    h.camera(Camera::Reset, 0, 0, 0, 0, 0)?;
                    h.logout_remove("dart-trap")?;
                    return Ok(true);
                }
                _ => {}
            }
            Ok(false)
        }
    }
}

/// `AgilityTicketInterface.newInstance(null)`.
pub fn ticket_configure<H: BrimHost + ?Sized>(h: &mut H) -> Result<()> {
    h.component_plugin(EXCHANGE)
}

/// `StringUtils.formatDisplayName(name)`.
pub fn format_display_name(name: &str) -> String {
    let name = name.replace('_', " ").to_lowercase();
    let mut out = String::with_capacity(name.len());
    let mut was_space = true;
    for c in name.chars() {
        if was_space {
            out.extend(c.to_uppercase());
            was_space = false;
        } else {
            out.push(c);
        }
        if c == ' ' {
            was_space = true;
        }
    }
    out
}

/// `reward.getName().replace("Clean", "").trim()` formatted.
fn reward_name<H: BrimHost + ?Sized>(h: &mut H, id: i32) -> Result<String> {
    let name = h.item_name(id)?;
    Ok(format_display_name(name.replace("Clean", "").trim()))
}

/// `AgilityTicketInterface.handle(player, component, opcode, button,
/// slot, itemId)`.
pub fn ticket_handle<H: BrimHost + ?Sized>(h: &mut H, button: i32) -> Result<bool> {
    let (mut experience, tickets, reward) = match button {
        21 => (240.0, 1, None),
        22 => (2480.0, 10, None),
        23 => (6500.0, 25, None),
        24 => (28000.0, 100, None),
        25 => (320000.0, 1000, None),
        8 => (0.0, 3, Some(2998)),
        9 => (0.0, 10, Some(3000)),
        10 => (0.0, 800, Some(2997)),
        _ => (0.0, 0, None),
    };
    if experience > 0.0 && !h.inventory_contains(TICKET, tickets)? {
        h.message(&format!("This Agility experience costs {tickets} tickets."))?;
    }
    if let Some(reward) = reward
        && !h.inventory_contains(TICKET, tickets)?
    {
        let name = reward_name(h, reward)?;
        h.message(&format!("{name} costs {tickets} tickets."))?;
    }
    if !h.inventory_contains(TICKET, tickets)? {
        return Ok(true);
    }
    if experience > 0.0 {
        if !h.inventory_contains_item(TICKET, tickets)? {
            return Ok(false);
        }
        if h.inventory_remove(TICKET, tickets)? {
            if h.karamja_glove()? >= 1 {
                experience *= 1.1;
            }
            h.add_experience_unmodified(AGILITY, experience)?;
            h.message("You have been granted some Agility experience!")?;
        }
    }
    if let Some(reward) = reward
        && h.inventory_remove(TICKET, tickets)?
    {
        h.inventory_add_amount(reward, 1)?;
        let name = reward_name(h, reward)?;
        h.message(&format!("You have been granted a {name}."))?;
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tables_are_the_pinned_ones() {
        let all = dispensers();
        assert_eq!(all.len(), 24);
        assert_eq!(all[0], [2761, 9546, 3]);
        assert!(!all.contains(&[2805, 9590, 3]));
        assert_eq!(format_display_name("pirate's hook"), "Pirate's Hook");
        assert_eq!(format_display_name("toadflax"), "Toadflax");
        assert_eq!(blade_tile([2783, 9574, 3]), [2782, 9573, 3]);
    }
}
