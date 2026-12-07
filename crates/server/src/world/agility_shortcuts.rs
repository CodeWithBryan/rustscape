//! Agility shortcuts: the pinned
//! `content/global/skill/agility/AgilityShortcut.java` and the shortcut
//! classes `CrumblingWallShortcut`, `LogBalanceShortcut`,
//! `FenceJumpShortcut`, `AlKharidPitShortcut`, `ZanarisSqueezeShortcut`,
//! `StrangeFloorShortcut`, `PipeShortcut`, `MonkeyBarShortcut`,
//! `TunnelShortcut`, `RockClimbShortcut`, `BarSqueezeShortcut`,
//! `BasaltRockShortcut`, `SteppingStoneShortcut` (an OptionHandler of its
//! own) and `RopeSwing` (a UseWithHandler). The stiles and the grapples
//! (InteractionListeners) are not ported.
//!
//! The bodies are functions over [`ShortcutHost`], which extends
//! `agility::Host`; every call the original makes outside these classes is
//! a required method with no default. None of these shortcuts sets
//! `canFail`, so `checkFail` never draws; the Yanille monkey bars draw
//! `hasFailed` in their own pulse.
use crate::world::agility::{self as ag, AGILITY, Host, Result, Scenery, Walk};
use crate::world::force_movement::{
    self as fm, AnimationHandle, Direction, Location, Priority, RunForm,
};
use crate::world::prayer::{distance, location, transform};

/// `DiaryType.VARROCK`.
pub const VARROCK: usize = 1;
/// `DiaryType.SEERS_VILLAGE`.
pub const SEERS_VILLAGE: usize = 5;
/// `DiaryType.FALADOR`.
pub const FALADOR: usize = 3;
/// `UseWithHandler.OBJECT_TYPE`.
pub const OBJECT_TYPE: i32 = 2;

/// One shortcut object (an `AgilityShortcut` instance).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shortcut {
    CrumblingWall,
    /// The `LogBalanceShortcut` of [`LOG_BALANCES`] at this index.
    LogBalance(usize),
    FenceJump,
    AlKharidPit,
    Zanaris,
    StrangeFloor,
    /// The `PipeShortcut` of [`PIPES`] at this index.
    Pipe(usize),
    /// The `MonkeyBarShortcut` of [`MONKEY_BARS`] at this index.
    MonkeyBar(usize),
    /// The `TunnelShortcut` of [`TUNNELS`] at this index.
    Tunnel(usize),
    RockClimb,
    /// The `BarSqueezeShortcut` of [`BAR_SQUEEZES`] at this index.
    BarSqueeze(usize),
    /// The `BasaltRockShortcut` of [`BASALT_ROCKS`] at this index.
    BasaltRock(usize),
    /// SteppingStoneShortcut (an OptionHandler, not an AgilityShortcut).
    SteppingStone,
    /// RopeSwing (a UseWithHandler on 2327).
    RopeSwing,
}

/// `TunnelShortcut.newInstance`'s tunnels: ids, level, `offset` and
/// options.
pub const TUNNELS: [(&[i32], i32, i32, &[&str]); 3] = [
    (&[9309, 9310], 26, 0, &["climb-into"]),
    (&[9302, 9301], 16, 1, &["climb-into", "climb-under"]),
    (&[14922], 1, 1, &["enter"]),
];

/// `RockClimbShortcut`'s ids.
pub const ROCK_CLIMBS: [i32; 10] = [
    9335, 9336, 2231, 26327, 26328, 26324, 26323, 19849, 9296, 9297,
];

/// `BarSqueezeShortcut.newInstance`'s shortcuts in the order it configures
/// them: the one it makes, then itself.
pub const BAR_SQUEEZES: [(&[i32], i32, f64); 2] = [(&[2186], 1, 0.0), (&[9334, 9337], 66, 1.0)];

/// `BasaltRockShortcut.newInstance`'s rocks: id, option and
/// `getDestination`.
pub const BASALT_ROCKS: [(i32, &str, Location); 10] = [
    (4550, "jump-to", [2522, 3597, 0]),
    (4551, "jump-across", [2522, 3595, 0]),
    (4552, "jump-across", [2522, 3602, 0]),
    (4553, "jump-across", [2522, 3600, 0]),
    (4554, "jump-across", [2516, 3611, 0]),
    (4555, "jump-across", [2518, 3611, 0]),
    (4556, "jump-across", [2514, 3615, 0]),
    (4557, "jump-across", [2514, 3613, 0]),
    (4558, "jump-across", [2514, 3619, 0]),
    (4559, "jump-to", [2514, 3617, 0]),
];

/// `SteppingStoneShortcut.newInstance`'s stones: ids, point A, point B,
/// option and level.
pub const STEPPING_STONES: [(&[i32], Location, Location, &str, i32); 2] = [
    (&[2335, 2333], [2925, 2947, 0], [2925, 2951, 0], "cross", 30),
    (&[9315], [3149, 3363, 0], [3154, 3363, 0], "jump-onto", 31),
];

/// `PipeShortcut.newInstance`'s pipes, in order: id, level and experience
/// (the experience is never paid: each pipe's forceWalk pays 0).
pub const PIPES: [(i32, i32, f64); 6] = [
    (2290, 49, 0.0),
    (5099, 22, 8.5),
    (5100, 34, 10.0),
    (9293, 70, 10.0),
    (20210, 35, 10.0),
    (29370, 51, 10.0),
];

/// `MonkeyBarShortcut.newInstance`'s bars, in order: the Yanille bars it
/// configures, then itself (the default constructor's Edgeville bars).
pub const MONKEY_BARS: [(i32, i32, f64); 2] = [(2321, 57, 20.0), (29375, 1, 14.0)];

/// `MonkeyBarShortcut.MBAR_LOCATIONS`.
const MBAR_LOCATIONS: [[Location; 2]; 8] = [
    [[3120, 9969, 0], [3121, 9969, 0]],
    [[3119, 9969, 0], [3120, 9969, 0]],
    [[3120, 9964, 0], [3121, 9964, 0]],
    [[3120, 9963, 0], [3120, 9964, 0]],
    [[2598, 9489, 0], [2597, 9488, 0]],
    [[2598, 9489, 0], [2600, 9488, 0]],
    [[2598, 9494, 0], [2597, 9495, 0]],
    [[2599, 9494, 0], [2600, 9495, 0]],
];

/// A `LogBalanceShortcut` made by its `newInstance`.
#[derive(Clone, Copy, Debug)]
pub struct LogBalance {
    pub ids: &'static [i32],
    pub level: i32,
    pub experience: f64,
    pub start: Location,
    pub end: Location,
    pub option: &'static str,
}

/// `LogBalanceShortcut.newInstance`'s seven shortcuts, in order.
pub const LOG_BALANCES: [LogBalance; 7] = [
    LogBalance {
        ids: &[2296],
        level: 20,
        experience: 5.0,
        start: [2598, 3477, 0],
        end: [2603, 3477, 0],
        option: "walk-across",
    },
    LogBalance {
        ids: &[9322, 9324],
        level: 48,
        experience: 1.0,
        start: [2722, 3592, 0],
        end: [2722, 3596, 0],
        option: "walk-across",
    },
    LogBalance {
        ids: &[35997, 35999],
        level: 33,
        experience: 1.0,
        start: [2602, 3336, 0],
        end: [2598, 3336, 0],
        option: "walk-across",
    },
    LogBalance {
        ids: &[2332],
        level: 1,
        experience: 1.0,
        start: [2910, 3049, 0],
        end: [2906, 3049, 0],
        option: "cross",
    },
    LogBalance {
        ids: &[3933],
        level: 45,
        experience: 1.0,
        start: [2290, 3232, 0],
        end: [2290, 3239, 0],
        option: "cross",
    },
    LogBalance {
        ids: &[3932],
        level: 45,
        experience: 1.0,
        start: [2258, 3250, 0],
        end: [2264, 3250, 0],
        option: "cross",
    },
    LogBalance {
        ids: &[3931],
        level: 45,
        experience: 1.0,
        start: [2202, 3237, 0],
        end: [2196, 3237, 0],
        option: "cross",
    },
];

/// The plugin classes in the order this port installs them.
pub const CLASSES: [&str; 14] = [
    "content.global.skill.agility.shortcuts.CrumblingWallShortcut",
    "content.global.skill.agility.shortcuts.LogBalanceShortcut",
    "content.global.skill.agility.shortcuts.FenceJumpShortcut",
    "content.global.skill.agility.shortcuts.AlKharidPitShortcut",
    "content.global.skill.agility.shortcuts.ZanarisSqueezeShortcut",
    "content.global.skill.agility.shortcuts.StrangeFloorShortcut",
    "content.global.skill.agility.shortcuts.PipeShortcut",
    "content.global.skill.agility.shortcuts.MonkeyBarShortcut",
    "content.global.skill.agility.shortcuts.TunnelShortcut",
    "content.global.skill.agility.shortcuts.RockClimbShortcut",
    "content.global.skill.agility.shortcuts.BarSqueezeShortcut",
    "content.global.skill.agility.shortcuts.BasaltRockShortcut",
    "content.global.skill.agility.shortcuts.SteppingStoneShortcut",
    "content.global.skill.agility.shortcuts.RopeSwing",
];

impl Shortcut {
    /// `getClass().getName()`.
    pub fn class(self) -> &'static str {
        match self {
            Self::CrumblingWall => CLASSES[0],
            Self::LogBalance(_) => CLASSES[1],
            Self::FenceJump => CLASSES[2],
            Self::AlKharidPit => CLASSES[3],
            Self::Zanaris => CLASSES[4],
            Self::StrangeFloor => CLASSES[5],
            Self::Pipe(_) => CLASSES[6],
            Self::MonkeyBar(_) => CLASSES[7],
            Self::Tunnel(_) => CLASSES[8],
            Self::RockClimb => CLASSES[9],
            Self::BarSqueeze(_) => CLASSES[10],
            Self::BasaltRock(_) => CLASSES[11],
            Self::SteppingStone => CLASSES[12],
            Self::RopeSwing => CLASSES[13],
        }
    }
    /// The constructor's `ids`, `level`, `experience` and `options`.
    fn fields(self) -> (&'static [i32], i32, f64, &'static [&'static str]) {
        match self {
            Self::CrumblingWall => (&[11844], 5, 0.0, &["climb-over"]),
            Self::LogBalance(i) => {
                let l = &LOG_BALANCES[i];
                let option: &'static [&'static str] = match l.option {
                    "cross" => &["cross"],
                    _ => &["walk-across"],
                };
                (l.ids, l.level, l.experience, option)
            }
            Self::FenceJump => (&[9300], 13, 0.0, &["jump-over"]),
            Self::AlKharidPit => (&[9331, 9332], 38, 0.0, &["climb"]),
            Self::Zanaris => (&[12127], 46, 0.0, &["squeeze-past"]),
            Self::StrangeFloor => (&[9294], 80, 0.0, &["jump-over"]),
            Self::Pipe(i) => {
                let (id, level, xp) = &PIPES[i];
                (std::slice::from_ref(id), *level, *xp, &["squeeze-through"])
            }
            Self::MonkeyBar(i) => {
                let (id, level, xp) = &MONKEY_BARS[i];
                (std::slice::from_ref(id), *level, *xp, &["swing across"])
            }
            Self::Tunnel(i) => (TUNNELS[i].0, TUNNELS[i].1, 0.0, TUNNELS[i].3),
            Self::RockClimb => (&ROCK_CLIMBS, 1, 0.0, &["climb"]),
            Self::BarSqueeze(i) => (
                BAR_SQUEEZES[i].0,
                BAR_SQUEEZES[i].1,
                BAR_SQUEEZES[i].2,
                &["squeeze-through"],
            ),
            Self::BasaltRock(i) => {
                let (id, option, _) = &BASALT_ROCKS[i];
                let option: &'static [&'static str] = match *option {
                    "jump-to" => &["jump-to"],
                    _ => &["jump-across"],
                };
                (std::slice::from_ref(id), 1, 0.0, option)
            }
            // Not AgilityShortcuts: their own configure.
            Self::SteppingStone | Self::RopeSwing => (&[], 0, 0.0, &[]),
        }
    }
    pub fn level(self) -> i32 {
        self.fields().1
    }
    pub fn experience(self) -> f64 {
        self.fields().2
    }
    /// The class's shortcuts made by its `newInstance` (only
    /// LogBalanceShortcut makes more than itself).
    pub fn instances(class: &str) -> Vec<Shortcut> {
        match class {
            c if c == CLASSES[0] => vec![Self::CrumblingWall],
            c if c == CLASSES[1] => (0..LOG_BALANCES.len()).map(Self::LogBalance).collect(),
            c if c == CLASSES[2] => vec![Self::FenceJump],
            c if c == CLASSES[3] => vec![Self::AlKharidPit],
            c if c == CLASSES[4] => vec![Self::Zanaris],
            c if c == CLASSES[5] => vec![Self::StrangeFloor],
            c if c == CLASSES[6] => (0..PIPES.len()).map(Self::Pipe).collect(),
            c if c == CLASSES[7] => (0..MONKEY_BARS.len()).map(Self::MonkeyBar).collect(),
            c if c == CLASSES[8] => (0..TUNNELS.len()).map(Self::Tunnel).collect(),
            c if c == CLASSES[9] => vec![Self::RockClimb],
            c if c == CLASSES[10] => (0..BAR_SQUEEZES.len()).map(Self::BarSqueeze).collect(),
            c if c == CLASSES[11] => (0..BASALT_ROCKS.len()).map(Self::BasaltRock).collect(),
            c if c == CLASSES[12] => vec![Self::SteppingStone],
            c if c == CLASSES[13] => vec![Self::RopeSwing],
            _ => Vec::new(),
        }
    }
}

/// The shortcuts' static `Animation` objects, whose priority
/// `ForceMovement.run` raises: one set per world, like the class statics.
#[derive(Clone)]
pub struct Statics {
    /// FenceJumpShortcut's `RUNNING_ANIM` (1995).
    pub fence_running: AnimationHandle,
    /// FenceJumpShortcut's `JUMP_ANIM` (1603).
    pub fence_jump: AnimationHandle,
    /// StrangeFloorShortcut's `RUNNING_ANIM` (1995).
    pub floor_running: AnimationHandle,
    /// StrangeFloorShortcut's `JUMP_ANIM` (1603).
    pub floor_jump: AnimationHandle,
    /// AlKharidPitShortcut's `ANIMATION` (1148) and `SCALE` (740).
    pub pit: AnimationHandle,
    pub pit_scale: AnimationHandle,
    /// ZanarisSqueezeShortcut's `ANIMATION` (2240).
    pub zanaris: AnimationHandle,
    /// `Animation.RESET`: -1 at VERY_HIGH.
    pub reset: AnimationHandle,
    /// TunnelShortcut's `CLIMB_DOWN` (2589), `CRAWL_THROUGH` (2590) and
    /// `CLIMB_UP` (2591).
    pub tunnel_down: AnimationHandle,
    pub tunnel_crawl: AnimationHandle,
    pub tunnel_up: AnimationHandle,
    /// SteppingStoneShortcut's `ANIMATION` (741).
    pub stepping: AnimationHandle,
}
impl Default for Statics {
    fn default() -> Self {
        let reset = ag::animation(-1);
        reset.write().priority = Priority::VeryHigh;
        Self {
            fence_running: ag::animation(1995),
            fence_jump: ag::animation(1603),
            floor_running: ag::animation(1995),
            floor_jump: ag::animation(1603),
            pit: ag::animation(1148),
            pit_scale: ag::animation(740),
            zanaris: ag::animation(2240),
            reset,
            tunnel_down: ag::animation(2589),
            tunnel_crawl: ag::animation(2590),
            tunnel_up: ag::animation(2591),
            stepping: ag::animation(741),
        }
    }
}

/// The anonymous Pulses the shortcuts submit to `GameWorld.Pulser`.
#[derive(Clone, Debug)]
pub enum ShortcutPulse {
    /// FenceJumpShortcut$1: `Pulse(2, player)`: the jump animation and the
    /// Varrock diary task.
    FenceJump { jump: AnimationHandle },
    /// StrangeFloorShortcut$1 (`Pulse(1, player)`) and $2 (`Pulse(2,
    /// player)`): a forced animation.
    ForceAnimate {
        delay: i32,
        second: bool,
        animation: AnimationHandle,
    },
    /// PipeShortcut's `object : Pulse(1, player)` (`PipeShortcut$run$1`).
    Pipe { object: Scenery },
    /// MonkeyBarShortcut$1: `Pulse(2, player)` with its `count` and
    /// `failed`, and the delays it sets.
    MonkeyBar {
        id: i32,
        experience: f64,
        dir: Direction,
        delay: i32,
        count: i32,
        failed: bool,
    },
    /// TunnelShortcut$1: `Pulse(1, player)` with its `count`, over the
    /// tunnel object of [`TUNNELS`] at `index` (whose `offset` it reads).
    Tunnel {
        index: usize,
        id: i32,
        start: Location,
        dir: Direction,
        count: i32,
    },
    /// BasaltRockShortcut's `object : Pulse(1, player)`.
    Basalt { id: i32 },
}
impl ShortcutPulse {
    pub fn class(&self) -> String {
        match self {
            Self::FenceJump { .. } => format!("{}$1", CLASSES[2]),
            Self::ForceAnimate { second, .. } => {
                format!("{}${}", CLASSES[5], if *second { 2 } else { 1 })
            }
            Self::Pipe { .. } => format!("{}$run$1", CLASSES[6]),
            Self::MonkeyBar { .. } => format!("{}$1", CLASSES[7]),
            Self::Tunnel { .. } => format!("{}$1", CLASSES[8]),
            Self::Basalt { .. } => format!("{}$run$1", CLASSES[11]),
        }
    }
    pub fn delay(&self) -> i32 {
        match self {
            Self::FenceJump { .. } => 2,
            Self::ForceAnimate { delay, .. } => *delay,
            Self::Pipe { .. } => 1,
            Self::MonkeyBar { delay, .. } => *delay,
            Self::Tunnel { .. } | Self::Basalt { .. } => 1,
        }
    }
}

/// Everything the shortcuts reach outside these classes.
pub trait ShortcutHost: Host {
    /// `getAchievementDiaryManager().finishTask(player, type, level, index)`.
    fn diary_finish(&mut self, kind: usize, level: i32, index: i32) -> Result<()>;
    /// `getAchievementDiaryManager().getDiary(type).isComplete(level, index)`.
    fn diary_complete(&mut self, kind: usize, level: i32, index: i32) -> Result<bool>;
    /// `getDiary(type).updateTask(player, level, index, complete)`.
    fn diary_update(&mut self, kind: usize, level: i32, index: i32, complete: bool) -> Result<()>;
    /// `GameWorld.getPulser().submit(pulse)` of a shortcut's own pulse.
    fn submit_shortcut_pulse(&mut self, pulse: ShortcutPulse) -> Result<()>;
    /// `SceneryDefinition.forId(id).getHandlers().put("option:" + option,
    /// shortcut)`.
    fn register_shortcut(&mut self, shortcut: Shortcut, id: i32, option: &str) -> Result<()>;
    /// The shortcuts' statics.
    fn shortcut_statics(&self) -> Statics;
    /// `player.animate(animation, delay)`: Entity's `Pulse(delay, this)`
    /// that animates.
    fn animate_after(&mut self, animation: &AnimationHandle, delay: i32) -> Result<()>;
    /// `RandomFunction.random(a, b)`.
    fn random_range(&mut self, a: i32, b: i32) -> Result<i32>;
    /// ContentAPI `hasRequirement(player, Quests.X, message)`.
    fn has_requirement(&mut self, quest: &str, message: bool) -> Result<bool>;
    /// `player.getQuestRepository().isComplete(Quests.X)`.
    fn quest_complete(&mut self, quest: &str) -> Result<bool>;
    /// `player.skills.hasLevel(skill, level)`: the static level.
    fn has_level(&mut self, skill: i32, level: i32) -> Result<bool>;
    /// A TunnelShortcut object's `offset` field.
    fn tunnel_offset(&mut self, index: usize) -> Result<i32>;
    fn set_tunnel_offset(&mut self, index: usize, value: i32) -> Result<()>;
    /// `player.debug(text)`.
    fn debug(&mut self, text: &str) -> Result<()>;
    /// ContentAPI `closeAllInterfaces(player)`.
    fn close_all_interfaces(&mut self) -> Result<()>;
    /// `player.locks.lockTeleport(ticks)`.
    fn lock_teleport(&mut self, ticks: i32) -> Result<()>;
    /// `queueScript(player, delay, QueueStrength.SOFT) { ... }` of
    /// SteppingStoneShortcut with what it captured.
    fn queue_stepping(&mut self, delay: i32, dest: Location, offset: (i32, i32)) -> Result<()>;
    /// `UseWithHandler.addHandler(id, type, handler)`.
    fn register_use_with(&mut self, shortcut: Shortcut, id: i32, kind: i32) -> Result<()>;
}

/// The class's `newInstance(null)`: `configure` of each shortcut it makes.
pub fn configure<H: ShortcutHost + ?Sized>(h: &mut H, class: &str) -> Result<()> {
    for shortcut in Shortcut::instances(class) {
        if shortcut == Shortcut::SteppingStone {
            // Its own `configure(objects, a, b, option, level)`.
            for (ids, _, _, option, _) in STEPPING_STONES {
                for &id in ids {
                    h.register_shortcut(shortcut, id, option)?;
                }
            }
            continue;
        }
        if shortcut == Shortcut::RopeSwing {
            h.register_use_with(shortcut, 2327, OBJECT_TYPE)?;
            continue;
        }
        let (ids, _, _, options) = shortcut.fields();
        if shortcut == Shortcut::StrangeFloor {
            // Its own `configure`: the first id's "jump-over" only.
            h.register_shortcut(shortcut, ids[0], "jump-over")?;
            continue;
        }
        for &id in ids {
            for option in options {
                h.register_shortcut(shortcut, id, option)?;
            }
        }
    }
    Ok(())
}

/// `checkRequirements(player)`.
fn check_requirements<H: ShortcutHost + ?Sized>(h: &mut H, s: Shortcut) -> Result<bool> {
    let level = s.level();
    if h.level(AGILITY)? < level {
        h.send_dialogue(&format!(
            "You need an Agility level of at least {level} to negotiate this obstacle."
        ))?;
        return Ok(false);
    }
    Ok(true)
}

/// BarSqueezeShortcut's `checkRequirements`: Priest in Peril, except
/// between y 3159 and 3161.
fn bar_squeeze_requirements<H: ShortcutHost + ?Sized>(h: &mut H, s: Shortcut) -> Result<bool> {
    if !h.quest_complete("PRIEST_IN_PERIL")?
        && !{ player_location(h)?[1] >= 3159 && player_location(h)?[1] <= 3161 }
    {
        h.send_dialogue("You need to have completed Priest in Peril in order to do this.")?;
        return Ok(false);
    }
    check_requirements(h, s)
}

/// `AgilityShortcut.handle(player, node, option)`: always true.
/// `rotation` is the scenery's (`getDirection()` is `Direction.get(rotation)`).
/// SteppingStoneShortcut's own `handle` may answer false.
pub fn handle<H: ShortcutHost + ?Sized>(
    h: &mut H,
    s: Shortcut,
    object: Scenery,
    rotation: i32,
) -> Result<bool> {
    if s == Shortcut::SteppingStone {
        return stepping_handle(h);
    }
    let met = if matches!(s, Shortcut::BarSqueeze(_)) {
        bar_squeeze_requirements(h, s)?
    } else {
        check_requirements(h, s)?
    };
    if !met {
        return Ok(true);
    }
    // checkFail: no ported shortcut sets canFail.
    run(h, s, object, rotation)?;
    Ok(true)
}

/// `Direction.get(value)`: the constant whose `value` is this.
pub(crate) fn direction_of(value: i32) -> Result<Direction> {
    Direction::ALL
        .into_iter()
        .find(|d| d.to_integer() == value)
        .ok_or_else(|| ag::Error::Binding(format!("Invalid direction value - {value}")))
}

/// `Direction.getStepX()` and `getStepY()`.
pub(crate) fn step(d: Direction) -> (i32, i32) {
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

/// `Location.transform(direction)`: one step.
fn toward(l: Location, d: Direction) -> Location {
    let (x, y) = step(d);
    transform(l, x, y, 0)
}

/// `AgilityShortcut.pipeDestination(player, object, steps)`, its
/// `diffX = 1` for a large `diffY` kept.
fn pipe_destination<H: Host + ?Sized>(h: &mut H, object: Scenery, steps: i32) -> Result<Location> {
    h.face_location(object.location)?;
    let mut diff_x = object.location[0]
        .wrapping_sub(player_location(h)?[0])
        .clamp(-1, 1);
    let mut diff_y = object.location[1].wrapping_sub(player_location(h)?[1]);
    if diff_y < -1 {
        diff_y = -1;
    }
    if diff_y > 1 {
        diff_x = 1;
    }
    Ok(transform(
        player_location(h)?,
        diff_x.wrapping_mul(steps),
        diff_y.wrapping_mul(steps),
        0,
    ))
}

fn player_location<H: Host + ?Sized>(h: &mut H) -> Result<Location> {
    h.player_location()
}

/// `ForceMovement.run(...)` with the player.
fn force_run<H: Host + ?Sized>(
    h: &mut H,
    start: Location,
    destination: Location,
    form: RunForm,
) -> Result<fm::Handle> {
    let statics = h.statics();
    let player = h.player();
    Ok(fm::run_static(
        &mut ag::Fm(h),
        &statics,
        Some(player),
        Some(start),
        Some(destination),
        form,
    )?)
}

/// The shortcut's `run(player, object, option, failed)`.
fn run<H: ShortcutHost + ?Sized>(
    h: &mut H,
    s: Shortcut,
    object: Scenery,
    rotation: i32,
) -> Result<()> {
    let statics = h.shortcut_statics();
    match s {
        Shortcut::CrumblingWall => {
            let east = player_location(h)?[0] >= 2936;
            let second = player_location(h)?[0] >= 2936;
            let (a, b) = ([2936, 3355, 0], [2934, 3355, 0]);
            force_run(
                h,
                if east { a } else { b },
                if second { b } else { a },
                RunForm::AnimationSpeed(Some(ag::animation(839)), 10),
            )?;
        }
        Shortcut::LogBalance(i) => {
            let l = LOG_BALANCES[i];
            let to_start = distance(player_location(h)?, l.start);
            let to_end = distance(player_location(h)?, l.end);
            let destination = if to_start < to_end { l.end } else { l.start };
            let at = player_location(h)?;
            ag::walk(
                h,
                Walk {
                    course_index: -1,
                    start: at,
                    end: destination,
                    animation: Some(155),
                    experience: l.experience,
                    message: None,
                    infinite_run: false,
                },
            )?;
            // Seers' Village diary.
            if destination == location(2722, 3596, 0) && !h.diary_complete(SEERS_VILLAGE, 1, 0)? {
                h.diary_update(SEERS_VILLAGE, 1, 0, true)?;
            }
        }
        Shortcut::FenceJump => {
            h.face_location(object.location)?;
            h.submit_shortcut_pulse(ShortcutPulse::FenceJump {
                jump: statics.fence_jump.clone(),
            })?;
            let north = player_location(h)?[1] >= 3335;
            let second = player_location(h)?[1] >= 3335;
            force_run(
                h,
                if north {
                    [3240, 3338, 0]
                } else {
                    [3240, 3331, 0]
                },
                if second {
                    [3240, 3334, 0]
                } else {
                    [3240, 3335, 0]
                },
                RunForm::AnimationSpeed(Some(statics.fence_running.clone()), 18),
            )?;
        }
        Shortcut::AlKharidPit => {
            let (to, anim) = match object.id {
                9331 => ([3303, 3315, 0], statics.pit.clone()),
                9332 => ([3307, 3315, 0], statics.pit_scale.clone()),
                _ => return Ok(()),
            };
            let at = player_location(h)?;
            let m = force_run(
                h,
                at,
                to,
                RunForm::PathSpeed(Some(anim.clone()), Some(anim), Some(Direction::East), 13),
            )?;
            m.write().end_animation = Some(statics.reset.clone());
        }
        Shortcut::Zanaris => {
            if h.level(AGILITY)? < 66
                && (object.location == location(2408, 4395, 0)
                    || object.location == location(2415, 4402, 0))
            {
                return h.send_dialogue(
                    "You need an Agility level of at least 66 to negotiate this obstacle.",
                );
            }
            let to = if player_location(h)?[1] < object.location[1] {
                transform(object.location, 0, 1, 0)
            } else {
                transform(object.location, 0, -1, 0)
            };
            let dir = if player_location(h)?[1] < object.location[1] {
                Direction::North
            } else {
                Direction::South
            };
            let at = player_location(h)?;
            let anim = statics.zanaris.clone();
            let m = force_run(
                h,
                at,
                to,
                RunForm::PathSpeed(Some(anim.clone()), Some(anim), Some(dir), 13),
            )?;
            m.write().end_animation = Some(statics.reset.clone());
        }
        Shortcut::StrangeFloor => {
            h.submit_shortcut_pulse(ShortcutPulse::ForceAnimate {
                delay: 1,
                second: false,
                animation: statics.floor_jump.clone(),
            })?;
            h.submit_shortcut_pulse(ShortcutPulse::ForceAnimate {
                delay: 2,
                second: true,
                animation: statics.floor_running.clone(),
            })?;
            let east = player_location(h)?[0] >= 2880;
            let second = player_location(h)?[0] >= 2880;
            force_run(
                h,
                if east {
                    [2881, 9813, 0]
                } else {
                    [2877, 9813, 0]
                },
                if second {
                    [2877, 9813, 0]
                } else {
                    [2881, 9813, 0]
                },
                RunForm::AnimationSpeed(Some(statics.floor_running.clone()), 13),
            )?;
        }
        Shortcut::Pipe(_) => h.submit_shortcut_pulse(ShortcutPulse::Pipe { object })?,
        Shortcut::Tunnel(index) => {
            if object.id == 14922 && !h.has_requirement("SWAN_SONG", true)? {
                return Ok(());
            }
            h.lock_for(6)?;
            let start = player_location(h)?;
            let dir = Direction::get(
                object.location[0].wrapping_sub(start[0]),
                object.location[1].wrapping_sub(start[1]),
            );
            if object.location[0] == 2575 {
                h.set_tunnel_offset(index, 1)?;
            }
            force_run(
                h,
                start,
                object.location,
                RunForm::AnimationSpeed(Some(statics.tunnel_down.clone()), 8),
            )?;
            h.submit_shortcut_pulse(ShortcutPulse::Tunnel {
                index,
                id: object.id,
                start,
                dir,
                count: 0,
            })?;
        }
        Shortcut::RockClimb => rock_climb(h, object, &statics)?,
        Shortcut::BarSqueeze(_) => {
            let at = player_location(h)?;
            let mut dir = logical_direction(at, object.location);
            let mut start = player_location(h)?;
            if object.id == 9334 && dir == Direction::North {
                dir = Direction::West;
                start = [3424, 3476, 0];
            } else if object.id == 9337 && dir == Direction::North {
                dir = Direction::South;
                if player_location(h)?[1] < object.location[1] {
                    dir = Direction::North;
                }
            } else if object.id == 2186 && player_location(h)?[1] >= 3161 {
                dir = Direction::South;
            }
            let end = toward(player_location(h)?, dir);
            ag::force_walk(
                h,
                -1,
                Some(start),
                Some(end),
                Some(ag::animation(2240)),
                10,
                0.0,
                None,
                None,
            )?;
        }
        Shortcut::BasaltRock(_) => {
            h.submit_shortcut_pulse(ShortcutPulse::Basalt { id: object.id })?;
        }
        // Not reached: their own handlers.
        Shortcut::SteppingStone | Shortcut::RopeSwing => {}
        Shortcut::MonkeyBar(_) => {
            h.lock_for(5)?;
            let mut direct = direction_of((direction_of(rotation)?.to_integer() + 2) % 4)?;
            if object.id == 29375 {
                if direct == Direction::South && player_location(h)?[1] < 9969 {
                    direct = Direction::North;
                } else if direct == Direction::North && player_location(h)?[1] >= 9969 {
                    direct = Direction::South;
                }
            } else if object.id == 2321 {
                direct = if player_location(h)?[1] >= 9494 {
                    Direction::South
                } else {
                    Direction::North
                };
            }
            h.set_render(Some(745))?;
            let start = player_location(h)?;
            let dir = direct;
            let (x, y) = step(dir);
            force_run(
                h,
                toward(start, dir),
                transform(start, x << 1, y << 1, 0),
                RunForm::Animations(Some(ag::animation(742)), Some(ag::animation(744))),
            )?;
            h.logout_put("monkey-bar", ag::Logout::Agility(start))?;
            h.submit_shortcut_pulse(ShortcutPulse::MonkeyBar {
                id: object.id,
                experience: s.experience(),
                dir,
                delay: 2,
                count: 0,
                failed: false,
            })?;
        }
    }
    Ok(())
}

/// The shortcut's `getDestination(node, n)` with the player's location as a
/// service (the location is read once per `getLocation()` call).
pub fn destination_with(
    mut player_location: impl FnMut() -> Result<Location>,
    s: Shortcut,
    object: Scenery,
    rotation: i32,
) -> Result<Option<Location>> {
    Ok(match s {
        Shortcut::Tunnel(_) => {
            let dir = direction_of(rotation)?;
            if object.id == 14922 {
                Some(toward(object.location, object_direction(dir)))
            } else {
                Some(tunnel_start(object.location, dir))
            }
        }
        // OptionHandler's null.
        Shortcut::RockClimb
        | Shortcut::BarSqueeze(_)
        | Shortcut::SteppingStone
        | Shortcut::RopeSwing => None,
        Shortcut::BasaltRock(_) => BASALT_ROCKS
            .iter()
            .find(|(id, ..)| *id == object.id)
            .map(|(.., at)| *at),
        Shortcut::CrumblingWall | Shortcut::Zanaris => None,
        Shortcut::LogBalance(i) => {
            let l = LOG_BALANCES[i];
            let to_start = distance(player_location()?, l.start);
            let to_end = distance(player_location()?, l.end);
            Some(if to_start < to_end { l.start } else { l.end })
        }
        Shortcut::FenceJump => Some(if player_location()?[1] >= 3335 {
            [3240, 3338, 0]
        } else {
            [3240, 3331, 0]
        }),
        Shortcut::AlKharidPit => (object.id == 9331).then(|| transform(object.location, 1, 0, 0)),
        Shortcut::StrangeFloor => Some(if player_location()?[0] >= 2880 {
            [2881, 9813, 0]
        } else {
            [2877, 9813, 0]
        }),
        // AgilityShortcut has none.
        Shortcut::Pipe(_) => None,
        Shortcut::MonkeyBar(_) => {
            let at = object.location;
            if at == [2598, 9489, 0] {
                Some([2597, 9488, 0])
            } else if at == [2598, 9494, 0] {
                Some([2597, 9495, 0])
            } else if at == [2599, 9489, 0] {
                Some([2600, 9488, 0])
            } else {
                // `n.getLocation()`: the player's, once per row compared.
                let mut found = None;
                for locations in MBAR_LOCATIONS {
                    if player_location()? == locations[0] {
                        found = Some(locations[1]);
                        break;
                    }
                }
                // The last test repeats two of the first three: never true here.
                found
            }
        }
    })
}

/// [`destination_with`] over the host.
pub fn destination<H: Host + ?Sized>(
    h: &mut H,
    s: Shortcut,
    object: Scenery,
    rotation: i32,
) -> Result<Option<Location>> {
    destination_with(|| h.player_location(), s, object, rotation)
}

/// `AgilityShortcut.getObjectDirection(direction)`.
fn object_direction(d: Direction) -> Direction {
    match d {
        Direction::North => Direction::East,
        Direction::South => Direction::West,
        Direction::East => Direction::North,
        _ => Direction::South,
    }
}

/// `TunnelShortcut.getStart(location, dir)`.
fn tunnel_start(l: Location, d: Direction) -> Location {
    match d {
        Direction::East => transform(l, 0, if l[1] == 3111 { 1 } else { -1 }, 0),
        Direction::West => transform(l, 0, 1, 0),
        _ => l,
    }
}

/// `Direction.getLogicalDirection(location, l)`.
fn logical_direction(from: Location, to: Location) -> Direction {
    let dx = to[0].wrapping_sub(from[0]).wrapping_abs();
    let dy = to[1].wrapping_sub(from[1]).wrapping_abs();
    if dx > dy {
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

/// `Location.transform(direction, steps)`.
fn toward_steps(l: Location, d: Direction, steps: i32) -> Location {
    let (x, y) = step(d);
    transform(l, x.wrapping_mul(steps), y.wrapping_mul(steps), 0)
}

/// RockClimbShortcut's `run`.
fn rock_climb<H: ShortcutHost + ?Sized>(h: &mut H, object: Scenery, st: &Statics) -> Result<()> {
    // Made in each run: `Animation(1148)` and `Animation(740)`.
    let down = ag::animation(1148);
    let up = ag::animation(740);
    let at = |h: &mut H, x: i32, y: i32| -> Result<bool> { Ok(player_location(h)? == [x, y, 0]) };
    let req = if at(h, 2346, 3300)? || at(h, 2344, 3294)? {
        59
    } else if at(h, 2338, 3281)? || at(h, 2338, 3286)? {
        85
    } else if at(h, 2332, 3252)? || at(h, 2338, 3253)? {
        68
    } else {
        0
    };
    let climb = |h: &mut H, start: Location, to: Location, a: &AnimationHandle, d: Direction| {
        let m = force_run(
            h,
            start,
            to,
            RunForm::PathSpeed(Some(a.clone()), Some(a.clone()), Some(d), 13),
        )?;
        m.write().end_animation = Some(st.reset.clone());
        Ok::<(), ag::Error>(())
    };
    let (n, w, s) = (Direction::North, Direction::West, Direction::South);
    match object.id {
        2231 => {
            let l = object.location;
            if player_location(h)?[0] <= 2791 {
                climb(h, l, transform(l, 3, 0, 0), &up, w)?;
            } else {
                climb(h, l, transform(l, -3, 0, 0), &down, w)?;
            }
        }
        19849 => {
            let (to, a) = if player_location(h)?[0] <= 2322 {
                ([2324, 3497, 0], &up)
            } else {
                ([2322, 3502, 0], &down)
            };
            if h.has_level(AGILITY, 25)? {
                let start = player_location(h)?;
                climb(h, start, to, a, s)?;
            } else {
                h.send_dialogue("You need an Agility level of at least 25 to do this.")?;
            }
        }
        9335 | 9336 => {
            let (to, a) = if object.id == 9335 {
                ([3427, 3478, 0], &up)
            } else {
                ([3424, 3476, 0], &down)
            };
            let start = player_location(h)?;
            climb(h, start, to, a, w)?;
        }
        26327 | 26328 | 26324 | 26323 => {
            let (to, a, d) = match object.id {
                26327 => ([2942, 3768, 0], &up, w),
                26328 => ([2950, 3767, 0], &down, w),
                26324 => ([2928, 3757, 0], &up, n),
                _ => ([2927, 3761, 0], &down, n),
            };
            if h.has_level(AGILITY, 60)? {
                let start = player_location(h)?;
                climb(h, start, to, a, d)?;
            } else {
                h.send_dialogue("You need an Agility level of at least 60 to do this.")?;
            }
        }
        9297 | 9296 => {
            let a = if object.id == 9297 { &up } else { &down };
            let spots: [(i32, Location, Direction); 3] = if object.id == 9297 {
                [
                    (59, [2346, 3300, 0], n),
                    (85, [2338, 3281, 0], s),
                    (68, [2332, 3252, 0], w),
                ]
            } else {
                [
                    (59, [2344, 3294, 0], n),
                    (85, [2338, 3286, 0], s),
                    (68, [2338, 3253, 0], w),
                ]
            };
            for (level, to, d) in spots {
                if h.has_level(AGILITY, level)? && req == level {
                    let start = player_location(h)?;
                    return climb(h, start, to, a, d);
                }
            }
            h.send_dialogue(&format!(
                "You need an Agility level of at least {req} to do this."
            ))?;
        }
        _ => {}
    }
    Ok(())
}

/// SteppingStoneShortcut's `handle(player, node, option)`.
fn stepping_handle<H: ShortcutHost + ?Sized>(h: &mut H) -> Result<bool> {
    let at = player_location(h)?;
    let Some(&(_, a, b, _, level)) = STEPPING_STONES
        .iter()
        .find(|(_, a, b, ..)| *a == at || *b == at)
    else {
        return Ok(false);
    };
    if h.level(AGILITY)? < level {
        h.message(&format!(
            "You need an agility level of {level} for this shortcut."
        ))?;
        return Ok(true);
    }
    let here = player_location(h)?;
    let dest = if here == a {
        b
    } else if here == b {
        a
    } else {
        player_location(h)?
    };
    let dx = dest[0].wrapping_sub(player_location(h)?[0]).clamp(-1, 1);
    let dy = dest[1].wrapping_sub(player_location(h)?[1]).clamp(-1, 1);
    h.debug(&format!("Offset: {dx},{dy}"))?;
    h.close_all_interfaces()?;
    h.lock_for(3)?;
    h.lock_teleport(3)?;
    h.queue_stepping(2, dest, (dx, dy))?;
    Ok(true)
}

/// SteppingStoneShortcut's queued script: its answer.
pub fn stepping_script<H: ShortcutHost + ?Sized>(
    h: &mut H,
    dest: Location,
    (dx, dy): (i32, i32),
) -> Result<bool> {
    if player_location(h)? != dest {
        h.lock_for(3)?;
        h.lock_teleport(3)?;
        let start = player_location(h)?;
        let to = transform(player_location(h)?, dx, dy, 0);
        let animation = h.shortcut_statics().stepping;
        force_run(h, start, to, RunForm::AnimationSpeed(Some(animation), 10))?;
        return h.delay_script(2);
    }
    h.stop_executing()
}

/// RopeSwing's `handle(event)`: the rope (954) on the swing (2327).
/// `with` is the used-with node when it is a scenery.
pub fn rope_swing_use<H: ShortcutHost + ?Sized>(
    h: &mut H,
    with: Option<Scenery>,
    used: i32,
) -> Result<bool> {
    let Some(object) = with else {
        return Ok(false);
    };
    if object.id == 2327 && used == 954 {
        let at = player_location(h)?;
        if !(at[2] == object.location[2] && distance(at, object.location) <= 2.0) {
            h.message("I can't reach that.")?;
            return Ok(true);
        }
        h.scenery_animation(object, 497)?;
        let at = player_location(h)?;
        ag::force_walk_delayed(
            h,
            0,
            Some(at),
            Some([2505, 3087, 0]),
            Some(ag::animation(751)),
            50,
            22.0,
            Some("You skillfully swing across."),
            1,
        )?;
        return Ok(true);
    }
    Ok(false)
}

/// BasaltRockShortcut's pulse: (`from`, `to`, the side check, delayed).
fn basalt_pulse<H: ShortcutHost + ?Sized>(h: &mut H, id: i32) -> Result<bool> {
    const NO_JUMP: &str = "I can't jump from here.";
    let (from, to, delayed, face): (Location, Location, bool, bool) = match id {
        4550 => ([2522, 3597, 0], [2522, 3595, 0], true, false),
        4551 => ([2522, 3595, 0], [2522, 3597, 0], true, false),
        4552 => ([2522, 3602, 0], [2522, 3600, 0], false, false),
        4553 => ([2522, 3600, 0], [2522, 3602, 0], false, false),
        4554 => ([2516, 3611, 0], [2518, 3611, 0], true, true),
        4555 => ([2518, 3611, 0], [2516, 3611, 0], true, true),
        4556 => ([2514, 3615, 0], [2514, 3613, 0], false, false),
        4557 => ([2514, 3613, 0], [2514, 3615, 0], false, false),
        4558 => ([2514, 3619, 0], [2514, 3617, 0], false, false),
        4559 => ([2514, 3617, 0], [2514, 3619, 0], true, false),
        _ => return Ok(false),
    };
    let refused = match id {
        4550 => player_location(h)?[1] <= 3596,
        4559 => player_location(h)?[1] >= 3618,
        // The other side's tile: where the jump lands.
        _ => player_location(h)? == to,
    };
    if refused {
        h.message(NO_JUMP)?;
        return Ok(true);
    }
    h.lock_for(3)?;
    if face {
        h.face_location(to)?;
    }
    let anim = Some(ag::animation(769));
    if delayed {
        ag::force_walk_delayed(h, -1, Some(from), Some(to), anim, 20, 0.0, None, 1)?;
    } else {
        ag::force_walk(h, -1, Some(from), Some(to), anim, 20, 0.0, None, None)?;
    }
    Ok(true)
}

/// PipeShortcut's pulse: false (and again next tick) for an id it does not
/// list.
fn pipe_pulse<H: ShortcutHost + ?Sized>(h: &mut H, object: Scenery) -> Result<bool> {
    let (lock, steps, speed, animations): (i32, i32, i32, &[(i32, i32)]) = match object.id {
        2290 | 9293 => (7, 6, 10, &[(844, 4), (10579, 5)]),
        5099 | 5100 => (5, 7, 10, &[(844, 5), (10579, 6)]),
        20210 => {
            if player_location(h)?[0] != 2552 {
                h.message("I can't get into this pipe at that angle.")?;
                return Ok(true);
            }
            (3, 3, 15, &[])
        }
        29370 => {
            if player_location(h)?[1] != 9906 {
                h.message("I can't get into this pipe at that angle.")?;
                return Ok(true);
            }
            (7, 6, 10, &[(844, 4), (10579, 5)])
        }
        _ => return Ok(false),
    };
    h.lock_for(lock)?;
    let at = player_location(h)?;
    let dest = pipe_destination(h, object, steps)?;
    ag::force_walk(
        h,
        -1,
        Some(at),
        Some(dest),
        Some(ag::animation(10580)),
        speed,
        0.0,
        None,
        None,
    )?;
    for &(id, delay) in animations {
        h.animate_after(&ag::animation(id), delay)?;
    }
    Ok(true)
}

/// A shortcut pulse's `pulse()`: whether it is done.
pub fn pulse<H: ShortcutHost + ?Sized>(h: &mut H, p: &mut ShortcutPulse) -> Result<bool> {
    match p {
        ShortcutPulse::Pipe { object } => return pipe_pulse(h, *object),
        ShortcutPulse::MonkeyBar {
            id,
            experience,
            dir,
            delay,
            count,
            failed,
        } => {
            *count += 1;
            let (x, y) = step(*dir);
            if *count == 1 {
                if *id == 2321 && {
                    *failed = ag::has_failed(h, 57, 0.01)?;
                    *failed
                } {
                    *delay = 1;
                    h.player_animate(743)?;
                    return Ok(false);
                }
                *delay = 4;
                let start = toward(player_location(h)?, *dir);
                let end = transform(player_location(h)?, x * 4, y * 4, 0);
                ag::walk(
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
                    let hit = h.random_range(1, 3)?;
                    ag::fail(h, [2599, 9564, 0], Some((768, Priority::Mid)), hit, None)?;
                    h.logout_remove("monkey-bar")?;
                    return Ok(true);
                }
                let at = player_location(h)?;
                let end = toward(player_location(h)?, *dir);
                ag::force_walk(
                    h,
                    -1,
                    Some(at),
                    Some(end),
                    Some(ag::animation(743)),
                    10,
                    *experience,
                    None,
                    None,
                )?;
                h.logout_remove("monkey-bar")?;
                return Ok(true);
            }
            return Ok(false);
        }
        ShortcutPulse::FenceJump { jump } => {
            // player.animate(JUMP_ANIM).
            let player = h.player();
            h.animate(player, Some(jump))?;
            h.diary_finish(VARROCK, 0, 5)?;
        }
        ShortcutPulse::Tunnel {
            index,
            id,
            start,
            dir,
            count,
        } => {
            *count = count.wrapping_add(1);
            match *count {
                2 => {
                    let player = h.player();
                    let crawl = h.shortcut_statics().tunnel_crawl;
                    h.animate(player, Some(&crawl))?;
                    let offset = h.tunnel_offset(*index)?;
                    let to = toward_steps(*start, *dir, 2i32.wrapping_add(offset));
                    h.set_teleport_location(player, Some(to))?;
                }
                5 => {
                    let at = player_location(h)?;
                    let offset = h.tunnel_offset(*index)?;
                    let to = toward_steps(*start, *dir, 4i32.wrapping_add(offset));
                    let up = h.shortcut_statics().tunnel_up;
                    force_run(h, at, to, RunForm::AnimationSpeed(Some(up), 19))?;
                }
                6 => {
                    let player = h.player();
                    let walk = h.statics().walk_animation.clone();
                    h.animate(player, Some(&walk))?;
                    if (*id == 9309 || *id == 9310) && !h.diary_complete(FALADOR, 1, 1)? {
                        h.diary_update(FALADOR, 1, 1, true)?;
                    }
                    return Ok(true);
                }
                _ => {}
            }
            return Ok(false);
        }
        ShortcutPulse::Basalt { id } => return basalt_pulse(h, *id),
        ShortcutPulse::ForceAnimate { animation, .. } => {
            let (id, priority) = {
                let a = animation.read();
                (a.id, a.priority)
            };
            h.force_animate(id, priority)?;
        }
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_makes_its_shortcuts() {
        assert_eq!(Shortcut::instances(CLASSES[1]).len(), 7);
        assert_eq!(Shortcut::LogBalance(1).level(), 48);
    }
}
