//! The Agility Pyramid: the pinned
//! `content/global/skill/agility/pyramid/AgilityPyramidCourse.java`,
//! `AgilityPyramidZone.java`, `MovingBlockNPC.java` and `RollingBlock.java`.
//!
//! The bodies are functions over [`PyramidHost`], which extends the
//! shortcuts' host (the course drives AgilityHandler, the ported
//! ForceMovement and `Entity.animate(animation, delay)`); every call the
//! original makes outside these classes is a required method with no
//! default. The anonymous Pulses are [`PyramidPulse`] values a world runs
//! ([`pulse`]); a moving block's own fields are a [`BlockHandle`].
use crate::definitions::item::Shared;
use crate::world::agility::{
    self as ag, AGILITY, AgilityCourse, Error, Logout, Result, Walk, animation, fail, fail_walk,
    force_walk, force_walk_delayed, get_course, has_failed, hit_amount, walk,
};
use crate::world::agility_shortcuts::ShortcutHost;
use crate::world::force_movement::{self as fm, Direction, Location, Node, Priority, RunForm};
use crate::world::prayer::{distance, location, transform};

/// `AgilityPyramidCourse`'s class name, obstacle count and lap experience.
pub const PYRAMID_CLASS: &str = "content.global.skill.agility.pyramid.AgilityPyramidCourse";
pub const PYRAMID_SIZE: usize = 5;
pub const PYRAMID_COMPLETION: f64 = 0.0;
/// The classes `configure` defines.
pub const BLOCK_NPC_CLASS: &str = "content.global.skill.agility.pyramid.MovingBlockNPC";
pub const ZONE_CLASS: &str = "content.global.skill.agility.pyramid.AgilityPyramidZone";
/// The zone's name and borders (`configure`).
pub const ZONE_NAME: &str = "agility pyramid";
pub const ZONE_BORDERS: [[i32; 4]; 2] = [[3352, 2826, 3378, 2854], [3007, 4672, 3071, 4735]];
/// `CONFIG_ID` and `PYRAMID_TOP`.
pub const CONFIG_ID: i32 = 640;
pub const PYRAMID_TOP: i32 = 6970;
/// The moving blocks' NPC ids (`getIds`).
pub const BLOCK_IDS: [i32; 2] = [3124, 3125];

/// `configure()`'s handlers, in order.
pub const PYRAMID_OPTIONS: [(i32, &str); 24] = [
    (16535, "climb"),
    (16536, "climb"),
    (10851, "climb"),
    (10855, "enter"),
    (10856, "enter"),
    (10860, "cross"),
    (10861, "cross"),
    (10862, "cross"),
    (10863, "cross"),
    (10864, "cross"),
    (10868, "cross"),
    (10867, "cross"),
    (10882, "cross"),
    (10883, "cross"),
    (10884, "cross"),
    (10885, "cross"),
    (10886, "cross"),
    (10887, "cross"),
    (10888, "cross"),
    (10889, "cross"),
    (10859, "jump"),
    (10857, "climb-up"),
    (10858, "climb-down"),
    (10865, "climb-over"),
];

type Row = [Location; 6];

/// `GAP_LOCATIONS`.
pub const GAP_LOCATIONS: [Row; 6] = [
    [
        [3356, 2847, 2],
        [3357, 2847, 2],
        [3356, 2846, 2],
        [3357, 2846, 2],
        [3356, 2849, 2],
        [3357, 2849, 2],
    ],
    [
        [3364, 2833, 2],
        [3364, 2834, 2],
        [3366, 2834, 2],
        [3366, 2833, 2],
        [3363, 2834, 2],
        [3363, 2833, 2],
    ],
    [
        [3370, 2841, 3],
        [3371, 2841, 3],
        [3370, 2840, 3],
        [3371, 2840, 3],
        [3370, 2843, 3],
        [3371, 2843, 3],
    ],
    [
        [3040, 4697, 2],
        [3041, 4697, 2],
        [3041, 4696, 2],
        [3040, 4696, 2],
        [3041, 4699, 2],
        [3040, 4699, 2],
    ],
    [
        [3048, 4695, 2],
        [3049, 4695, 2],
        [3048, 4694, 2],
        [3049, 4694, 2],
        [3048, 4697, 2],
        [3049, 4697, 2],
    ],
    [
        [3046, 4697, 3],
        [3047, 4697, 3],
        [3046, 4696, 3],
        [3047, 4696, 3],
        [3046, 4699, 3],
        [3047, 4699, 3],
    ],
];
/// `LEDGE_LOCATIONS`.
pub const LEDGE_LOCATIONS: [Row; 4] = [
    [
        [3366, 2851, 1],
        [3364, 2851, 1],
        [3368, 2851, 1],
        [3363, 2851, 1],
        [3367, 2851, 1],
        [3364, 2851, 1],
    ],
    [
        [3362, 2831, 1],
        [3360, 2831, 1],
        [3364, 2832, 1],
        [3359, 2832, 1],
        [3360, 2832, 1],
        [3363, 2832, 1],
    ],
    [
        [3372, 2837, 2],
        [3372, 2839, 2],
        [3372, 2841, 2],
        [3372, 2836, 2],
        [3372, 2837, 2],
        [3372, 2840, 2],
    ],
    [
        [3358, 2843, 3],
        [3358, 2845, 3],
        [3359, 2842, 3],
        [3359, 2847, 3],
        [3359, 2846, 3],
        [3359, 2843, 3],
    ],
];
/// `GAP_CROSS_LOCATIONS`.
pub const GAP_CROSS_LOCATIONS: [Row; 3] = [
    [
        [3368, 2831, 1],
        [3370, 2831, 1],
        [3372, 2832, 1],
        [3367, 2832, 1],
        [3371, 2832, 1],
        [3368, 2832, 1],
    ],
    [
        [3356, 2837, 2],
        [3356, 2839, 2],
        [3357, 2841, 2],
        [3357, 2836, 2],
        [3357, 2840, 2],
        [3357, 2837, 2],
    ],
    [
        [3360, 2849, 2],
        [3362, 2849, 2],
        [3359, 2849, 2],
        [3364, 2849, 2],
        [3363, 2849, 2],
        [3360, 2849, 2],
    ],
];

/// `RollingBlock.BlockSets`: the block's location and its tiles, in order.
pub const BLOCK_SETS: [(Location, [Location; 4]); 5] = [
    (
        [3354, 2841, 0],
        [
            [3354, 2842, 1],
            [3355, 2842, 1],
            [3355, 2841, 1],
            [3354, 2841, 1],
        ],
    ),
    (
        [3374, 2835, 0],
        [
            [3374, 2835, 1],
            [3374, 2836, 1],
            [3375, 2836, 1],
            [3375, 2835, 1],
        ],
    ),
    (
        [3368, 2849, 1],
        [
            [3368, 2849, 2],
            [3369, 2849, 2],
            [3369, 2850, 2],
            [3368, 2850, 2],
        ],
    ),
    (
        [3048, 4699, 1],
        [
            [3048, 4700, 2],
            [3049, 4700, 2],
            [3049, 4699, 2],
            [3048, 4699, 2],
        ],
    ),
    (
        [3044, 4699, 2],
        [
            [3044, 4700, 3],
            [3045, 4700, 3],
            [3045, 4699, 3],
            [3044, 4699, 3],
        ],
    ),
];
/// `BlockSets.FOUR`'s index.
const SET_FOUR: usize = 3;

/// MovingBlockNPC's `LOCATIONS`: 3125's tiles, then 3124's.
pub const BLOCK_TILES: [[Location; 8]; 2] = [
    [
        [3366, 2847, 3],
        [3367, 2847, 3],
        [3367, 2848, 3],
        [3366, 2848, 3],
        [3365, 2847, 3],
        [3365, 2848, 3],
        [3368, 2847, 3],
        [3368, 2848, 3],
    ],
    [
        [3374, 2847, 1],
        [3374, 2848, 1],
        [3375, 2848, 1],
        [3375, 2847, 1],
        [3374, 2849, 1],
        [3375, 2849, 1],
        [3374, 2846, 1],
        [3375, 2846, 1],
    ],
];

/// A scenery node as the course reads it: its id, location and rotation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Object {
    pub id: i32,
    pub location: Location,
    pub rotation: i32,
}

/// A `MovementHook` of `LOCATION_TRAPS`.
#[derive(Debug, Clone)]
pub enum Trap {
    /// The one RollingBlock of `BlockSets`' static block.
    Rolling,
    /// A moving block NPC's `MovingBlockTrap`.
    Moving(BlockHandle),
}

/// A MovingBlockNPC's own fields.
#[derive(Debug, Clone, PartialEq)]
pub struct MovingBlock {
    /// The NPC's node.
    pub node: Node,
    pub id: i32,
    /// `nextMove`.
    pub next_move: i32,
    /// `moving`.
    pub moving: bool,
}
pub type BlockHandle = Shared<MovingBlock>;

/// The anonymous Pulses, by the class they are.
#[derive(Debug, Clone)]
pub enum PyramidPulse {
    /// `handleLedge`'s `Pulse(3, player)` (`AgilityPyramidCourse$1`).
    Ledge {
        end: Location,
        dir: Direction,
        rotation: i32,
        diff: i32,
    },
    /// `handlePlank`'s `Pulse(2, player)` (`$2`).
    Plank { end: Location, custom: bool },
    /// `handleGapCross`'s `Pulse(3, player)` (`$3`).
    GapCross { dest: Location, modifier: i32 },
    /// `handlePyramidTop`'s `Pulse(3, player)` (`$4`).
    Top,
    /// MovingBlockNPC's `tick` `Pulse(1, this)` (`MovingBlockNPC$1`).
    BlockMove { block: BlockHandle, counter: i32 },
    /// `checkBlock`'s `Pulse(1, player)` (`MovingBlockNPC$2`): its player.
    BlockHit { block: BlockHandle, player: Node },
    /// RollingBlock's failure `Pulse(1, player)` (`RollingBlock$1`).
    RollFail {
        counter: i32,
        set: usize,
        stone: Object,
        dest: Location,
        backwards: bool,
    },
    /// RollingBlock's `Pulse(3, player)` (`RollingBlock$2`).
    RollReset { stone: Object },
}

impl PyramidPulse {
    /// `getClass().getName()`.
    pub fn class(&self) -> &'static str {
        match self {
            Self::Ledge { .. } => "content.global.skill.agility.pyramid.AgilityPyramidCourse$1",
            Self::Plank { .. } => "content.global.skill.agility.pyramid.AgilityPyramidCourse$2",
            Self::GapCross { .. } => "content.global.skill.agility.pyramid.AgilityPyramidCourse$3",
            Self::Top => "content.global.skill.agility.pyramid.AgilityPyramidCourse$4",
            Self::BlockMove { .. } => "content.global.skill.agility.pyramid.MovingBlockNPC$1",
            Self::BlockHit { .. } => "content.global.skill.agility.pyramid.MovingBlockNPC$2",
            Self::RollFail { .. } => "content.global.skill.agility.pyramid.RollingBlock$1",
            Self::RollReset { .. } => "content.global.skill.agility.pyramid.RollingBlock$2",
        }
    }
    /// The constructor's delay (none of these changes it).
    pub fn delay(&self) -> i32 {
        match self {
            Self::Ledge { .. } | Self::GapCross { .. } | Self::Top | Self::RollReset { .. } => 3,
            Self::Plank { .. } => 2,
            Self::BlockMove { .. } | Self::BlockHit { .. } | Self::RollFail { .. } => 1,
        }
    }
    /// The `counter` field of the classes that have one.
    pub fn counter(&self) -> Option<i32> {
        match self {
            Self::BlockMove { counter, .. } | Self::RollFail { counter, .. } => Some(*counter),
            _ => None,
        }
    }
    /// The player the pulse is for (`None` for the NPC's own).
    pub fn player(&self) -> Option<Node> {
        match self {
            Self::BlockMove { .. } => None,
            Self::BlockHit { player, .. } => Some(*player),
            _ => None,
        }
    }
}

/// What the pyramid asks of the world, for one player at a time.
pub trait PyramidHost: ShortcutHost {
    /// ContentAPI `playAudio(player, id, delay, loops)`.
    fn play_audio(&mut self, id: i32, delay: i32, loops: i32) -> Result<()>;
    /// ContentAPI `getVarp(player, index)`.
    fn varp(&mut self, index: i32) -> Result<i32>;
    /// ContentAPI `setVarp(player, index, value, save)`.
    fn set_varp(&mut self, index: i32, value: i32, save: bool) -> Result<()>;
    /// `SceneryDefinition.forId(id).getVarbitID()`.
    fn scenery_varbit(&mut self, object_id: i32) -> Result<i32>;
    /// `VarbitDefinition.forObjectID(varbit).getValue(player)`.
    fn varbit_value(&mut self, varbit: i32) -> Result<i32>;
    /// `VarbitDefinition.forObjectID(varbit).getStartBit()`.
    fn varbit_start_bit(&mut self, varbit: i32) -> Result<i32>;
    /// `player.getSkills().getStaticLevel(skill)`.
    fn static_level(&mut self, skill: i32) -> Result<i32>;
    /// `player.getSkills().addExperience(skill, experience)` (playerMod false).
    fn add_experience_unmodified(&mut self, skill: i32, xp: f64) -> Result<()>;
    /// `getDialogueInterpreter().sendDialogue(lines...)`.
    fn send_dialogue_lines(&mut self, lines: &[&str]) -> Result<()>;
    /// `ClimbActionHandler.climb(player, null, destination)`.
    fn climb_to(&mut self, destination: Option<Location>) -> Result<()>;
    /// `getSavedData().getActivityData().isTopGrabbed()` and its setter.
    fn top_grabbed(&mut self) -> Result<bool>;
    fn set_top_grabbed(&mut self, grabbed: bool) -> Result<()>;
    /// `getInventory().add(new Item(id), player)`.
    fn inventory_add(&mut self, id: i32) -> Result<bool>;
    /// `getDialogueInterpreter().sendItemMessage(item, lines...)`.
    fn item_message(&mut self, id: i32, lines: &[&str]) -> Result<()>;
    /// ContentAPI `playJingle(player, id)`.
    fn play_jingle(&mut self, id: i32) -> Result<()>;
    /// `getAppearance().setDefaultAnimations()`.
    fn default_animations(&mut self) -> Result<()>;
    /// `player.setDirection(direction)` and `player.getDirection()`.
    fn set_direction(&mut self, direction: Direction) -> Result<()>;
    fn direction(&mut self) -> Result<Option<Direction>>;
    /// `player.getAttribute(key, fail)` of an Integer and `setAttribute`.
    fn attribute_int(&mut self, key: &str, fail: i32) -> Result<i32>;
    fn set_attribute_int(&mut self, key: &str, value: i32) -> Result<()>;
    /// `player.getLocks().isMovementLocked()`.
    fn movement_locked(&mut self) -> Result<bool>;
    /// `RegionManager.getLocalPlayers(location, distance)`.
    fn local_players(&mut self, at: Location, distance: i32) -> Result<Vec<Node>>;
    /// Makes `player` the one the host's player calls are about; answers
    /// the one before.
    fn switch_player(&mut self, player: Node) -> Result<Node>;
    /// `RegionManager.getObject(location)` with its rotation.
    fn rotated_object(&mut self, at: Location) -> Result<Option<Object>>;
    /// `GameWorld.getPulser().submit(pulse)` of one of these classes.
    fn submit_pyramid_pulse(&mut self, pulse: PyramidPulse) -> Result<()>;
    /// `AgilityPyramidZone.LOCATION_TRAPS.get(location)` and `put`.
    fn trap(&mut self, at: Location) -> Result<Option<Trap>>;
    fn put_trap(&mut self, at: Location, trap: Trap) -> Result<()>;
    /// The NPC's `getLocation()` and `getProperties().getSpawnLocation()`.
    fn npc_location(&mut self, npc: Node) -> Result<Option<Location>>;
    fn npc_spawn(&mut self, npc: Node) -> Result<Option<Location>>;
    /// The NPC's walking queue `reset()` and `addPath(x, y)`.
    fn npc_walk_reset(&mut self, npc: Node) -> Result<()>;
    fn npc_add_path(&mut self, npc: Node, x: i32, y: i32) -> Result<()>;
    /// `NPC.tick()` and `NPC.init()` (`super`).
    fn npc_tick_super(&mut self, npc: Node) -> Result<()>;
    fn npc_init_super(&mut self, npc: Node) -> Result<()>;
    /// `ClassScanner.definePlugin(plugin)` of the class.
    fn define_plugin(&mut self, class: &str) -> Result<()>;
    /// MapZone `setUid` and `register(new ZoneBorders(...))`.
    fn zone_uid(&mut self, uid: i32) -> Result<()>;
    fn zone_register(&mut self, borders: [i32; 4]) -> Result<()>;
}

fn required<T>(value: Option<T>) -> Result<T> {
    value.ok_or(Error::Null)
}

/// `Direction.getLogicalDirection(location, l)`.
pub fn logical_direction(from: Location, to: Location) -> Direction {
    let ox = to[0].wrapping_sub(from[0]).wrapping_abs();
    let oy = to[1].wrapping_sub(from[1]).wrapping_abs();
    if ox > oy {
        if to[0] > from[0] {
            Direction::East
        } else {
            Direction::West
        }
    } else if to[1] < from[1] {
        Direction::South
    } else {
        Direction::North
    }
}

/// `Direction.getDirection(location, l)`.
pub fn direction_between(from: Location, to: Location) -> Direction {
    Direction::get(to[0].wrapping_sub(from[0]), to[1].wrapping_sub(from[1]))
}

/// `Direction.get(rotation)`: by the constructor's value.
pub fn direction_of(rotation: i32) -> Result<Direction> {
    Direction::ALL
        .into_iter()
        .find(|d| d.to_integer() == rotation)
        .ok_or_else(|| Error::Binding(format!("Invalid direction value - {rotation}")))
}

/// The direction's `stepX` and `stepY`.
pub fn steps(d: Direction) -> (i32, i32) {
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

/// `getOpposite()`.
fn opposite(d: Direction) -> Result<Direction> {
    direction_of(d.to_integer().wrapping_add(2) & 3)
}

/// `location.transform(direction, steps)`.
pub fn toward(l: Location, d: Direction, n: i32) -> Location {
    let (x, y) = steps(d);
    transform(l, x.wrapping_mul(n), y.wrapping_mul(n), 0)
}

/// `AgilityPyramidCourse.transformLevel(location)`.
pub fn transform_level(l: Location) -> Location {
    let region = (l[0] >> 6) << 8 | (l[1] >> 6);
    if region == 12105 && l[2] == 2 {
        return location(l[0].wrapping_add(320), l[1].wrapping_sub(1856), 3);
    }
    transform(l, 0, 0, -1)
}

/// `getLocationData(data, location)`.
fn location_data(data: &[Row], l: Location) -> Option<Row> {
    data.iter().find(|row| row.contains(&l)).copied()
}

/// `getClosest(data, location)`: the first of the nearest.
fn closest(data: &[Location], l: Location) -> Option<Location> {
    let mut best: Option<Location> = None;
    for &c in data {
        if best.is_none_or(|b| distance(c, l) < distance(b, l)) {
            best = Some(c);
        }
    }
    best
}

fn pyramid_has_failed<H: PyramidHost + ?Sized>(h: &mut H) -> Result<bool> {
    has_failed(h, 10, 0.009)
}

/// `level >= 75 ? false : hasFailed(player)`.
fn fails<H: PyramidHost + ?Sized>(h: &mut H) -> Result<bool> {
    if h.level(AGILITY)? >= 75 {
        return Ok(false);
    }
    pyramid_has_failed(h)
}

/// `AgilityPyramidCourse.addConfig(player, objectId, value, save)`.
pub fn add_config<H: PyramidHost + ?Sized>(
    h: &mut H,
    object_id: i32,
    value: i32,
    save: bool,
) -> Result<()> {
    let varbit = h.scenery_varbit(object_id)?;
    let current = h.varbit_value(varbit)?;
    let start = h.varbit_start_bit(varbit)?;
    let old = current.wrapping_shl(start as u32);
    let new = value.wrapping_shl(h.varbit_start_bit(varbit)? as u32);
    let varp = h.varp(CONFIG_ID)?;
    h.set_varp(CONFIG_ID, varp.wrapping_sub(old).wrapping_add(new), save)
}

/// `AgilityPyramidCourse.configure()` (`newInstance(null)`).
pub fn configure<H: PyramidHost + ?Sized>(h: &mut H) -> Result<()> {
    for (id, option) in PYRAMID_OPTIONS {
        h.register_option(id, option)?;
    }
    h.define_plugin(BLOCK_NPC_CLASS)?;
    h.define_plugin(ZONE_CLASS)
}

/// The zone's `newInstance`: `ZoneBuilder.configure(this)`.
pub fn zone_configure<H: PyramidHost + ?Sized>(h: &mut H) -> Result<()> {
    h.zone_uid(crate::world::zones::string_hash(ZONE_NAME))?;
    for borders in ZONE_BORDERS {
        h.zone_register(borders)?;
    }
    Ok(())
}

/// `AgilityPyramidZone.enter(entity)` of a player.
pub fn zone_enter<H: PyramidHost + ?Sized>(h: &mut H) -> Result<bool> {
    add_config(h, 10872, 1, true)?;
    add_config(h, 10873, 3, true)?;
    Ok(true)
}

/// `AgilityPyramidZone.move(entity, loc, dest)` of a player.
pub fn zone_move<H: PyramidHost + ?Sized>(h: &mut H, at: Location, dest: Location) -> Result<bool> {
    if !h.movement_locked()?
        && let Some(trap) = h.trap(at)?
    {
        h.set_direction(logical_direction(at, dest))?;
        return match trap {
            Trap::Rolling => rolling_block(h, at),
            Trap::Moving(block) => Ok(!block.read().moving),
        };
    }
    Ok(true)
}

/// `AgilityPyramidCourse.handle(player, node, option)`.
pub fn handle<H: PyramidHost + ?Sized>(h: &mut H, object: Object) -> Result<bool> {
    get_course(h, PYRAMID_CLASS)?;
    let here = h.player_location()?;
    if distance(object.location, here) >= 3.0 {
        h.message("I can't reach that!")?;
        return Ok(true);
    }
    match object.id {
        16535 | 16536 => rock_climb(h, object)?,
        10865 => low_wall(h, object)?,
        10888 | 10889 | 10860 | 10886 | 10887 => ledge(h, object)?,
        10868 | 10867 => plank(h, object)?,
        10882..=10885 | 10861..=10864 => gap_cross(h, object)?,
        10857 | 10858 => stairs(h, object)?,
        10851 => top(h)?,
        10859 => jump_gap(h, object)?,
        10855 | 10856 => {
            add_config(h, 10869, 0, true)?;
            if h.varp(CONFIG_ID)? == 505 || h.varp(CONFIG_ID)? == 515 {
                h.add_experience(AGILITY, 300.0)?;
            }
            h.send_dialogue_lines(&[
                "You climb down the steep passage. It leads to the base of the",
                "pyramid.",
            ])?;
            let player = h.player();
            h.set_teleport_location(player, Some(location(3364, 2830, 0)))?;
            h.set_top_grabbed(false)?;
        }
        _ => {}
    }
    Ok(true)
}

fn stairs<H: PyramidHost + ?Sized>(h: &mut H, object: Object) -> Result<()> {
    let here = h.player_location()?;
    let dir = logical_direction(here, object.location);
    let mut dest = match dir {
        Direction::North => Some(transform(object.location, 0, 2, 1)),
        Direction::South => Some(transform(object.location, 0, -1, -1)),
        _ => None,
    };
    if object.location == [3360, 2837, 3] {
        dest = Some(location(3040, 4695, 2));
    } else if object.location == [3040, 4693, 2] {
        dest = Some(location(3360, 2836, 3));
    } else if object.location == [3354, 2831, 0] {
        add_config(h, 10869, 0, true)?;
    }
    h.climb_to(dest)
}

fn rock_climb<H: PyramidHost + ?Sized>(h: &mut H, object: Object) -> Result<()> {
    let scale = h.player_location()?[0] < object.location[0];
    let end = transform(object.location, if scale { 2 } else { -2 }, 0, 0);
    if object.id == 16536 && h.static_level(AGILITY)? < 30 {
        return h.message("You must be level 30 agility or higher to climb down the rocks.");
    }
    h.play_audio(2454, 0, 6)?;
    let id = if scale { 1148 } else { 740 };
    let start = h.player_location()?;
    let statics = h.statics();
    let player = h.player();
    let m = fm::run_static(
        &mut ag::Fm(h),
        &statics,
        Some(player),
        Some(start),
        Some(end),
        RunForm::PathSpeed(
            Some(animation(id)),
            Some(animation(id)),
            Some(Direction::West),
            13,
        ),
    )?;
    m.write().end_animation = Some(h.shortcut_statics().reset);
    Ok(())
}

fn low_wall<H: PyramidHost + ?Sized>(h: &mut H, object: Object) -> Result<()> {
    let here = h.player_location()?;
    let mut d = direction_between(here, object.location);
    let failed = fails(h)?;
    let is = |h: &mut H, l: Location| -> Result<bool> { Ok(h.player_location()? == l) };
    if is(h, [3355, 2848, 1])? || is(h, [3359, 2838, 3])? {
        d = Direction::North;
    } else if is(h, [3355, 2850, 1])? || is(h, [3359, 2840, 3])? {
        d = Direction::South;
    } else if is(h, [3046, 4694, 2])?
        || is(h, [3355, 2850, 1])?
        || is(h, [3041, 4702, 2])?
        || is(h, [3369, 2834, 2])?
    {
        d = Direction::East;
    } else if is(h, [3048, 4694, 2])? || is(h, [3371, 2834, 2])? || is(h, [3043, 4702, 2])? {
        d = Direction::West;
    }
    h.lock_for(4)?;
    h.message("You climb the low wall...")?;
    h.play_audio(2453, 40, 1)?;
    if failed {
        let end = toward(h.player_location()?, d, 1);
        h.lock_for(3)?;
        let start = h.player_location()?;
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
        return Ok(());
    }
    let start = h.player_location()?;
    let end = toward(h.player_location()?, d, 2);
    force_walk(
        h,
        0,
        Some(start),
        Some(end),
        Some(animation(1252)),
        6,
        8.0,
        Some("... and make it over."),
        None,
    )?;
    let reset = h.shortcut_statics().reset;
    h.animate_after(&reset, 4)
}

fn ledge<H: PyramidHost + ?Sized>(h: &mut H, object: Object) -> Result<()> {
    let here = h.player_location()?;
    let data = required(location_data(&LEDGE_LOCATIONS, object.location))?;
    let near = h.player_location()?;
    let target = required(closest(&[data[4], data[5]], near))?;
    let d = logical_direction(here, target);
    let rot = object.rotation;
    let diff = if rot == 3 && d == Direction::East {
        1
    } else if (rot == 3 && d == Direction::West)
        || d == Direction::East
        || (d == Direction::South && rot != 0)
        || d == Direction::North
    {
        0
    } else {
        1
    };
    let failed = h.level(AGILITY)? < 75 && pyramid_has_failed(h)?;
    let n = if failed { 3 } else { 5 };
    let (sx, sy) = steps(d);
    let end = transform(
        h.player_location()?,
        sx.wrapping_mul(n),
        sy.wrapping_mul(n),
        0,
    );
    h.message("You put your foot on the ledge and try to edge across...")?;
    h.play_audio(2451, 0, 5)?;
    let start_walk = |h: &mut H, index: i32, xp: f64, message: &str| -> Result<()> {
        let start = h.player_location()?;
        walk(
            h,
            Walk {
                course_index: index,
                start,
                end,
                animation: Some(157 - diff),
                experience: xp,
                message: Some(message.into()),
                infinite_run: false,
            },
        )
    };
    if failed {
        h.lock_for(4)?;
        h.play_audio(2455, 125, 1)?;
        start_walk(h, -1, 0.0, "You slip and fall to the level below.")?;
        return h.submit_pyramid_pulse(PyramidPulse::Ledge {
            end,
            dir: d,
            rotation: rot,
            diff,
        });
    }
    start_walk(h, 3, 52.0, "You skillfully edge across the gap.")
}

fn plank<H: PyramidHost + ?Sized>(h: &mut H, object: Object) -> Result<()> {
    let custom = object.location == [3365, 2835, 3] || object.location == [3370, 2835, 3];
    let dir = if custom {
        Direction::East
    } else {
        logical_direction(h.player_location()?, object.location)
    };
    let failed = fails(h)?;
    let way = if object.id != 10868 {
        dir
    } else {
        opposite(dir)?
    };
    let end = toward(object.location, way, if failed { 2 } else { 5 });
    let start = h.player_location()?;
    walk(
        h,
        Walk {
            course_index: if failed { -1 } else { 1 },
            start,
            end,
            animation: Some(155),
            experience: if failed { 0.0 } else { 56.4 },
            message: (!failed).then(|| "You walk carefully across the slippery plank...".into()),
            infinite_run: false,
        },
    )?;
    h.play_audio(2480, 0, 3)?;
    if failed {
        h.submit_pyramid_pulse(PyramidPulse::Plank { end, custom })?;
    }
    Ok(())
}

fn jump_gap<H: PyramidHost + ?Sized>(h: &mut H, object: Object) -> Result<()> {
    let here = h.player_location()?;
    let data = required(location_data(&GAP_LOCATIONS, object.location))?;
    let near = h.player_location()?;
    let target = required(closest(&[data[0], data[1]], near))?;
    let dir = direction_between(here, target);
    let failed = fails(h)?;
    h.message("You jump the gap...")?;
    if failed {
        let regular = object.rotation == 0 || object.rotation == 3;
        let end = toward(h.player_location()?, dir, 1);
        let mut dest = toward(object.location, dir, 1);
        let ns = dir == Direction::North || dir == Direction::South;
        if !regular {
            dest = transform(
                dest,
                if ns { 2 } else { 0 },
                i32::from(dir == Direction::South),
                0,
            );
        } else {
            let x = if ns {
                -1
            } else if dir == Direction::West {
                1
            } else {
                0
            };
            let y = if dir == Direction::South {
                1
            } else if dir == Direction::West || dir == Direction::East {
                -1
            } else {
                0
            };
            dest = transform(dest, x, y, 0);
        }
        dest = transform_level(dest);
        h.lock_for(8)?;
        h.play_audio(2467, 30, 1)?;
        h.play_audio(2455, 200, 1)?;
        let start = h.player_location()?;
        force_walk(
            h,
            -1,
            Some(start),
            Some(end),
            Some(animation(3068)),
            10,
            0.0,
            Some("... and miss your footing."),
            None,
        )?;
        return fail(h, dest, Some((3068, Priority::Mid)), 8, None);
    }
    h.play_audio(2462, 30, 1)?;
    h.lock_for(4)?;
    let start = h.player_location()?;
    let end = toward(h.player_location()?, dir, 3);
    force_walk(
        h,
        2,
        Some(start),
        Some(end),
        Some(animation(3067)),
        20,
        22.0,
        None,
        None,
    )?;
    Ok(())
}

fn gap_cross<H: PyramidHost + ?Sized>(h: &mut H, object: Object) -> Result<()> {
    let here = h.player_location()?;
    let data = required(location_data(&GAP_CROSS_LOCATIONS, object.location))?;
    let near = h.player_location()?;
    let target = required(closest(&[data[4], data[5]], near))?;
    let dir = logical_direction(here, target);
    let failed = fails(h)?;
    let end = toward(h.player_location()?, dir, if failed { 4 } else { 5 });
    let rot = object.rotation;
    let is = |h: &mut H, l: Location| -> Result<bool> { Ok(h.player_location()? == l) };
    let (w, e, s) = (
        dir == Direction::West,
        dir == Direction::East,
        dir == Direction::South,
    );
    let modifier = if is(h, [3359, 2849, 2])? {
        0
    } else if is(h, [3357, 2841, 2])? || is(h, [3367, 2832, 1])? {
        1
    } else if is(h, [3372, 2832, 1])? || object.location == [3370, 2831, 1] || (rot == 1 && e) {
        0
    } else if (rot == 3 && (w || e)) || (rot == 0 && s) || (w && rot != 3) || e {
        1
    } else {
        0
    };
    let anim = 387 - modifier;
    h.play_audio(2450, 0, 1)?;
    h.play_audio(2455, 170, 1)?;
    if failed {
        let dest = toward(object.location, dir, 1);
        let dest = if rot == 1 && e {
            transform(dest, 1, 2, 0)
        } else if rot == 1 && w && h.player_location()?[1] < 2841 {
            transform(dest, 0, -2, 0)
        } else if rot == 1 && w {
            transform(dest, 0, 2, 0)
        } else {
            let ns = dir == Direction::North || s;
            let x = if ns {
                -1
            } else if w {
                1
            } else {
                0
            };
            let y = if s {
                1
            } else if w || e {
                -1
            } else {
                0
            };
            transform(dest, x, y, 0)
        };
        let start = h.player_location()?;
        walk(
            h,
            Walk {
                course_index: -1,
                start,
                end,
                animation: Some(anim),
                experience: 10.0,
                message: None,
                infinite_run: false,
            },
        )?;
        return h.submit_pyramid_pulse(PyramidPulse::GapCross { dest, modifier });
    }
    let start = h.player_location()?;
    walk(
        h,
        Walk {
            course_index: 4,
            start,
            end,
            animation: Some(anim),
            experience: 22.0,
            message: None,
            infinite_run: false,
        },
    )
}

fn top<H: PyramidHost + ?Sized>(h: &mut H) -> Result<()> {
    if h.top_grabbed()? {
        return h.message("You've already claimed this!");
    }
    h.player_animate(3063)?;
    h.submit_pyramid_pulse(PyramidPulse::Top)
}

/// `AgilityPyramidCourse.getDestination(node, n)`.
pub fn destination<H: PyramidHost + ?Sized>(h: &mut H, n: Object) -> Result<Option<Location>> {
    destination_with(|| h.player_location(), n)
}

/// [`destination`] with the player's location from `player`.
pub fn destination_with(
    mut player: impl FnMut() -> Result<Location>,
    n: Object,
) -> Result<Option<Location>> {
    let l = n.location;
    let mut nearest = |rows: &[Row]| -> Result<Option<Location>> {
        let data = location_data(rows, l);
        let at = player()?;
        Ok(closest(&required(data)?, at))
    };
    Ok(match n.id {
        16535 | 16536 => {
            let x = if player()?[0] < l[0] { -1 } else { 1 };
            Some(transform(l, x, 0, 0))
        }
        10857 => Some(transform(l, 0, -1, 0)),
        10858 => Some(transform(l, 0, 2, 0)),
        10859 => nearest(&GAP_LOCATIONS)?,
        10860 | 10886..=10889 => nearest(&LEDGE_LOCATIONS)?,
        10868 | 10867 => Some(l),
        10882..=10885 | 10861..=10864 => {
            if n.id == 10863 && l == [3372, 2832, 1] {
                return Ok(Some(location(3372, 2832, 1)));
            }
            nearest(&GAP_CROSS_LOCATIONS)?
        }
        _ => None,
    })
}

/// `RollingBlock.handle(entity, dest)`.
pub fn rolling_block<H: PyramidHost + ?Sized>(h: &mut H, dest: Location) -> Result<bool> {
    let set = BLOCK_SETS
        .iter()
        .position(|(_, tiles)| tiles.contains(&dest));
    let set = required(set)?;
    let stone = required(h.rotated_object(BLOCK_SETS[set].0)?)?;
    let stone_dir = direction_of(stone.rotation)?;
    let facing = h.direction()?;
    let backwards = match stone_dir {
        Direction::South => stone.rotation == 2 && facing == Some(Direction::West),
        Direction::East => stone.rotation == 1 && facing == Some(Direction::South),
        Direction::West => stone.rotation == 3 && facing == Some(Direction::North),
        _ => false,
    };
    let failed = backwards || has_failed(h, 2, 0.3)?;
    h.lock_for(5)?;
    add_config(h, stone.id, 1, false)?;
    h.play_audio(1396, 0, 1)?;
    h.play_audio(2469, 40, 1)?;
    h.logout_put("rolling-block", Logout::ForceWalk)?;
    if failed {
        h.submit_pyramid_pulse(PyramidPulse::RollFail {
            counter: 0,
            set,
            stone,
            dest,
            backwards,
        })?;
        return Ok(false);
    }
    let facing = required(h.direction()?)?;
    force_walk(
        h,
        -1,
        Some(dest),
        Some(toward(dest, facing, 2)),
        Some(animation(1115)),
        20,
        12.0,
        None,
        None,
    )?;
    h.submit_pyramid_pulse(PyramidPulse::RollReset { stone })?;
    Ok(false)
}

/// The block's `getTileLocations()`.
fn tiles(id: i32) -> Result<&'static [Location; 8]> {
    BLOCK_TILES
        .get(usize::try_from(3125i32.wrapping_sub(id)).map_err(|_| Error::Index)?)
        .ok_or(Error::Index)
}

/// `MovingBlockNPC.init()`.
pub fn block_init<H: PyramidHost + ?Sized>(h: &mut H, block: &BlockHandle) -> Result<()> {
    let (node, id) = {
        let b = block.read();
        (b.node, b.id)
    };
    h.npc_init_super(node)?;
    for &l in tiles(id)? {
        h.put_trap(l, Trap::Moving(block.clone()))?;
    }
    Ok(())
}

/// `MovingBlockNPC.tick()`.
pub fn block_tick<H: PyramidHost + ?Sized>(h: &mut H, block: &BlockHandle) -> Result<()> {
    let (node, id, next_move) = {
        let b = block.read();
        (b.node, b.id, b.next_move)
    };
    h.npc_tick_super(node)?;
    if next_move < h.world_ticks()? && next_move != -1 {
        let dir = if id == 3124 {
            Direction::East
        } else {
            Direction::North
        };
        let to = toward(required(h.npc_location(node)?)?, dir, 2);
        h.npc_walk_reset(node)?;
        h.npc_add_path(node, to[0], to[1])?;
        for p in h.local_players(tiles(id)?[0], 4)? {
            let before = h.switch_player(p)?;
            let result = check_block(h, block).and_then(|()| h.play_audio(1395, 30, 1));
            h.switch_player(before)?;
            result?;
        }
        block.write().moving = true;
        h.submit_pyramid_pulse(PyramidPulse::BlockMove {
            block: block.clone(),
            counter: 0,
        })?;
        block.write().next_move = -1;
    }
    Ok(())
}

/// `MovingBlockNPC.checkBlock(player)`.
pub fn check_block<H: PyramidHost + ?Sized>(h: &mut H, block: &BlockHandle) -> Result<()> {
    if h.attribute_int("block-move", -1)? > h.world_ticks()? {
        return Ok(());
    }
    let id = block.read().id;
    let locs = tiles(id)?;
    for l in &locs[..4] {
        if *l == h.player_location()? {
            let player = h.player();
            return h.submit_pyramid_pulse(PyramidPulse::BlockHit {
                block: block.clone(),
                player,
            });
        }
    }
    Ok(())
}

/// The `pulse()` of one of these pulses: whether it is done.
pub fn pulse<H: PyramidHost + ?Sized>(h: &mut H, p: &mut PyramidPulse) -> Result<bool> {
    match p {
        PyramidPulse::Ledge {
            end,
            dir,
            rotation,
            diff,
        } => {
            let (mut x, mut y) = (0, 0);
            match dir {
                Direction::North | Direction::South => x = if *rotation == 2 { 2 } else { -2 },
                Direction::West | Direction::East => {
                    if *rotation == 3 {
                        y = -2;
                    } else if *rotation == 1 {
                        y = 2;
                    }
                }
                _ => {}
            }
            let dest = transform_level(transform(*end, x, y, 0));
            fail(h, dest, Some((761 - *diff, Priority::Mid)), 10, None)?;
            Ok(true)
        }
        PyramidPulse::Plank { end, custom } => {
            let dest = transform_level(transform(
                *end,
                if *custom { 0 } else { 2 },
                if *custom { -2 } else { 0 },
                0,
            ));
            h.play_audio(2455, 50, 1)?;
            fail_walk(
                h,
                2,
                Some(*end),
                Some(dest),
                Some(dest),
                Some(animation(764)),
                10,
                10,
                None,
                None,
            )?;
            Ok(true)
        }
        PyramidPulse::GapCross { dest, modifier } => {
            fail(
                h,
                transform_level(*dest),
                Some((3056 - *modifier, Priority::Mid)),
                8,
                None,
            )?;
            h.default_animations()?;
            h.appearance_sync()?;
            Ok(true)
        }
        PyramidPulse::Top => {
            h.add_experience_unmodified(AGILITY, 1000.0)?;
            if h.varp(CONFIG_ID)? == 505 || h.varp(CONFIG_ID)? == 515 {
                h.message("You find nothing on top of the pyramid.")?;
                return Ok(true);
            }
            add_config(h, 10869, 1, true)?;
            h.set_top_grabbed(true)?;
            h.inventory_add(PYRAMID_TOP)?;
            h.item_message(PYRAMID_TOP, &["You find a golden pyramid!"])?;
            h.play_jingle(151)?;
            Ok(true)
        }
        PyramidPulse::BlockMove { block, counter } => {
            *counter = counter.wrapping_add(1);
            let (node, id) = {
                let b = block.read();
                (b.node, b.id)
            };
            match *counter {
                1 => {
                    for p in h.local_players(tiles(id)?[0], 2)? {
                        let before = h.switch_player(p)?;
                        let result = check_block(h, block);
                        h.switch_player(before)?;
                        result?;
                    }
                }
                3 => {
                    h.npc_walk_reset(node)?;
                    let x = required(h.npc_spawn(node)?)?[0];
                    let y = required(h.npc_spawn(node)?)?[1];
                    h.npc_add_path(node, x, y)?;
                    let next = h.world_ticks()?.wrapping_add(13);
                    block.write().next_move = next;
                }
                5 => {
                    block.write().moving = false;
                    return Ok(true);
                }
                _ => {}
            }
            Ok(false)
        }
        PyramidPulse::BlockHit { block, .. } => {
            let (node, id) = {
                let b = block.read();
                (b.node, b.id)
            };
            let spawn = required(h.npc_spawn(node)?)?;
            let here = h.player_location()?;
            let close = distance(spawn, here) > if id == 3124 { 2.0 } else { 2.3 };
            let dest = if id == 3124 {
                if h.player_location()?[1] == 2847 {
                    Some(location(3376, 2847, 1))
                } else if h.player_location()?[1] == 2848 {
                    Some(location(3376, 2848, 1))
                } else {
                    None
                }
            } else if h.player_location()?[0] == 3366 {
                Some(location(3366, 2849, 3))
            } else if h.player_location()?[0] == 3367 {
                Some(location(3367, 2849, 3))
            } else {
                None
            };
            h.lock_for(4)?;
            h.play_audio(2469, 50, 1)?;
            let until = h.world_ticks()?.wrapping_add(4);
            h.set_attribute_int("block-move", until)?;
            if let Some(dest) = dest {
                let start = h.player_location()?;
                fail_walk(
                    h,
                    if close { 1 } else { 3 },
                    Some(start),
                    Some(dest),
                    Some(transform_level(dest)),
                    Some(animation(3066)),
                    10,
                    8,
                    None,
                    Some(if id == 3124 {
                        Direction::West
                    } else {
                        Direction::South
                    }),
                )?;
            }
            Ok(true)
        }
        PyramidPulse::RollFail {
            counter,
            set,
            stone,
            dest,
            backwards,
        } => {
            *counter = counter.wrapping_add(1);
            match *counter {
                1 => {
                    let end = toward(h.player_location()?, direction_of(stone.rotation)?, -2);
                    let hit = if *backwards { 1 } else { 6 };
                    if *set == SET_FOUR {
                        fail_walk(
                            h,
                            3,
                            Some(*dest),
                            Some(end),
                            Some(transform_level(end)),
                            Some(animation(1116)),
                            10,
                            hit,
                            None,
                            None,
                        )?;
                    } else {
                        fail_walk(
                            h,
                            -1,
                            Some(*dest),
                            Some(transform_level(end)),
                            Some(transform_level(end)),
                            Some(animation(1116)),
                            10,
                            hit,
                            None,
                            None,
                        )?;
                    }
                }
                3 => {
                    add_config(h, stone.id, 0, true)?;
                    h.logout_remove("rolling-block")?;
                    return Ok(true);
                }
                _ => {}
            }
            Ok(false)
        }
        PyramidPulse::RollReset { stone } => {
            add_config(h, stone.id, 0, true)?;
            Ok(true)
        }
    }
}

/// `AgilityPyramidCourse(player)`.
pub fn course() -> AgilityCourse {
    AgilityCourse {
        class: PYRAMID_CLASS,
        passed: vec![false; PYRAMID_SIZE],
        completion_experience: PYRAMID_COMPLETION,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_and_directions() {
        // Region 12105's second plane moves to the top (x + 320, y - 1856,
        // plane 3); anywhere else is one plane down.
        assert_eq!(transform_level([3040, 4697, 2]), [3360, 2841, 3]);
        assert_eq!(transform_level([3354, 2841, 2]), [3354, 2841, 1]);
        assert_eq!(logical_direction([0, 0, 0], [3, 1, 0]), Direction::East);
        assert_eq!(opposite(Direction::East).unwrap(), Direction::West);
        assert_eq!(tiles(3124).unwrap()[0], [3374, 2847, 1]);
        assert!(tiles(3126).is_err());
    }
}
