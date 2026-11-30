//! Agility shortcuts: the pinned
//! `content/global/skill/agility/AgilityShortcut.java` and the shortcut
//! classes `CrumblingWallShortcut`, `LogBalanceShortcut`,
//! `FenceJumpShortcut`, `AlKharidPitShortcut`, `ZanarisSqueezeShortcut` and
//! `StrangeFloorShortcut`. The other shortcuts of the package (bar squeeze,
//! monkey bars, tunnels, pipes, stepping stones, rock climbs, basalt rocks,
//! stiles, the rope swing and the grapples) are not ported.
//!
//! The bodies are functions over [`ShortcutHost`], which extends
//! `agility::Host`; every call the original makes outside these classes is
//! a required method with no default. None of these shortcuts can fail
//! (`canFail` is false for each), so `checkFail` never draws.
use crate::world::agility::{self as ag, AGILITY, Host, Result, Scenery, Walk};
use crate::world::force_movement::{
    self as fm, AnimationHandle, Direction, Location, Priority, RunForm,
};
use crate::world::prayer::{distance, location, transform};

/// `DiaryType.VARROCK`.
pub const VARROCK: usize = 1;
/// `DiaryType.SEERS_VILLAGE`.
pub const SEERS_VILLAGE: usize = 5;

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
}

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
pub const CLASSES: [&str; 6] = [
    "content.global.skill.agility.shortcuts.CrumblingWallShortcut",
    "content.global.skill.agility.shortcuts.LogBalanceShortcut",
    "content.global.skill.agility.shortcuts.FenceJumpShortcut",
    "content.global.skill.agility.shortcuts.AlKharidPitShortcut",
    "content.global.skill.agility.shortcuts.ZanarisSqueezeShortcut",
    "content.global.skill.agility.shortcuts.StrangeFloorShortcut",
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
}
impl ShortcutPulse {
    pub fn class(&self) -> String {
        match self {
            Self::FenceJump { .. } => format!("{}$1", CLASSES[2]),
            Self::ForceAnimate { second, .. } => {
                format!("{}${}", CLASSES[5], if *second { 2 } else { 1 })
            }
        }
    }
    pub fn delay(&self) -> i32 {
        match self {
            Self::FenceJump { .. } => 2,
            Self::ForceAnimate { delay, .. } => *delay,
        }
    }
}

/// Everything the shortcuts reach outside these classes.
pub trait ShortcutHost: Host {
    /// `player.getDialogueInterpreter().sendDialogue(text)`.
    fn send_dialogue(&mut self, text: &str) -> Result<()>;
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
}

/// The class's `newInstance(null)`: `configure` of each shortcut it makes.
pub fn configure<H: ShortcutHost + ?Sized>(h: &mut H, class: &str) -> Result<()> {
    for shortcut in Shortcut::instances(class) {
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

/// `AgilityShortcut.handle(player, node, option)`: always true.
pub fn handle<H: ShortcutHost + ?Sized>(h: &mut H, s: Shortcut, object: Scenery) -> Result<bool> {
    if !check_requirements(h, s)? {
        return Ok(true);
    }
    // checkFail: no ported shortcut can fail.
    run(h, s, object)?;
    Ok(true)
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
fn run<H: ShortcutHost + ?Sized>(h: &mut H, s: Shortcut, object: Scenery) -> Result<()> {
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
    }
    Ok(())
}

/// The shortcut's `getDestination(node, n)` with the player's location as a
/// service (the location is read once per `getLocation()` call).
pub fn destination_with(
    mut player_location: impl FnMut() -> Result<Location>,
    s: Shortcut,
    object: Scenery,
) -> Result<Option<Location>> {
    Ok(match s {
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
    })
}

/// [`destination_with`] over the host.
pub fn destination<H: Host + ?Sized>(
    h: &mut H,
    s: Shortcut,
    object: Scenery,
) -> Result<Option<Location>> {
    destination_with(|| h.player_location(), s, object)
}

/// A shortcut pulse's `pulse()`: true (each runs once).
pub fn pulse<H: ShortcutHost + ?Sized>(h: &mut H, p: &ShortcutPulse) -> Result<bool> {
    match p {
        ShortcutPulse::FenceJump { jump } => {
            // player.animate(JUMP_ANIM).
            let player = h.player();
            h.animate(player, Some(jump))?;
            h.diary_finish(VARROCK, 0, 5)?;
        }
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
