//! Kebbit tracking (`content.global.skill.hunter.tracking`): HunterTracking
//! (an OptionHandler) with its two subclasses, CommonKebbitEast and
//! PolarKebbitHunting, and TrailDefinition. `CommonKebbitWest` is an empty
//! class in the original.
//!
//! Differential corpus: `fixtures/hunter` (oracle/hunter, group 7). Every
//! outside call is a [`Host`] method, in the original's order; the Kotlin
//! collections' `random()` is [`Host::kotlin_random`].
use super::{Error, HUNTER, Loc, Result, distance};

/// The subclasses' names (the class scan's).
pub const COMMON_CLASS: &str = "content.global.skill.hunter.tracking.CommonKebbitEast";
pub const POLAR_CLASS: &str = "content.global.skill.hunter.tracking.PolarKebbitHunting";

/// `MISS_ANIM`.
pub const MISS_ANIMATION: i32 = 5255;
/// `Sounds.HUNTING_NOOSE_2637`.
pub const NOOSE_SOUND: i32 = 2637;
/// `Items.NOOSE_WAND_10150`.
pub const NOOSE_WAND: i32 = 10150;

pub const NOTHING: &str = "You search but find nothing.";
pub const NOTHING_OF_INTEREST: &str = "You search but find nothing of interest.";
pub const MOVING: &str = "It looks like something is moving around in there.";
pub const TRACKS: &str = "You discover some tracks nearby.";
pub const NO_WAND: &str = "You need a noose wand to catch the kebbit.";

/// `TrailType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrailType {
    Linking,
    Initial,
    Tunnel,
}
impl TrailType {
    pub fn name(self) -> &'static str {
        match self {
            TrailType::Linking => "LINKING",
            TrailType::Initial => "INITIAL",
            TrailType::Tunnel => "TUNNEL",
        }
    }
}

/// `TrailDefinition` (no `equals`: the original compares them by
/// identity, which no port path needs).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TrailDefinition {
    pub varbit: i32,
    pub kind: TrailType,
    pub inverted: bool,
    pub start: Loc,
    pub end: Loc,
    /// `triggerObjectLocation` (the end location by default).
    pub trigger: Loc,
}
const fn trail(
    varbit: i32,
    kind: TrailType,
    inverted: bool,
    start: Loc,
    end: Loc,
) -> TrailDefinition {
    TrailDefinition {
        varbit,
        kind,
        inverted,
        start,
        end,
        trigger: end,
    }
}
const fn trail_at(
    varbit: i32,
    kind: TrailType,
    inverted: bool,
    start: Loc,
    end: Loc,
    trigger: Loc,
) -> TrailDefinition {
    TrailDefinition {
        varbit,
        kind,
        inverted,
        start,
        end,
        trigger,
    }
}
use TrailType::{Linking, Tunnel};

/// A tracker's class name.
pub fn class_of(kind: Kind) -> &'static str {
    match kind {
        Kind::Common => COMMON_CLASS,
        Kind::Polar => POLAR_CLASS,
    }
}

/// The two trackers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// CommonKebbitEast.
    Common,
    /// PolarKebbitHunting.
    Polar,
}

/// A tracker's fields after its `init` block and `newInstance`
/// (`addExtraTrails`).
#[derive(Clone, Debug)]
pub struct Tracker {
    pub kind: Kind,
    pub kebbit_animation: i32,
    pub trail_limit: i32,
    pub attribute: &'static str,
    pub index_attribute: &'static str,
    pub rewards: &'static [i32],
    pub tunnel_entrances: &'static [Loc],
    /// `initialMap` in its HashMap's iteration order (an Integer's bucket
    /// is its value modulo 16 here: 19440 before 19439, 19640 before
    /// 19641).
    pub initial: Vec<(i32, Vec<TrailDefinition>)>,
    pub linking: Vec<TrailDefinition>,
    pub experience: f64,
    pub varp: i32,
    pub required_level: i32,
}

impl Tracker {
    /// The `init` block (before `newInstance`).
    pub fn new(kind: Kind) -> Tracker {
        match kind {
            Kind::Common => Tracker {
                kind,
                kebbit_animation: 5259,
                trail_limit: 3,
                attribute: "hunter:tracking:commontrail",
                index_attribute: "hunter:tracking:commonIndex",
                rewards: &[10121, 526, 9986],
                tunnel_entrances: &[],
                initial: vec![
                    (
                        19440,
                        vec![
                            trail(2980, Linking, true, [2361, 3611, 0], [2360, 3602, 0]),
                            trail(2981, Linking, true, [2360, 3612, 0], [2357, 3607, 0]),
                        ],
                    ),
                    (
                        19439,
                        vec![
                            trail(2974, Linking, false, [2354, 3595, 0], [2360, 3602, 0]),
                            trail(2975, Linking, false, [2354, 3595, 0], [2355, 3601, 0]),
                            trail(2976, Linking, false, [2354, 3594, 0], [2349, 3604, 0]),
                        ],
                    ),
                ],
                linking: vec![
                    trail_at(
                        2982,
                        Linking,
                        false,
                        [2357, 3607, 0],
                        [2354, 3609, 0],
                        [2355, 3608, 0],
                    ),
                    trail_at(
                        2983,
                        Linking,
                        false,
                        [2354, 3609, 0],
                        [2349, 3604, 0],
                        [2351, 3608, 0],
                    ),
                    trail_at(
                        2977,
                        Linking,
                        false,
                        [2360, 3602, 0],
                        [2355, 3601, 0],
                        [2358, 3599, 0],
                    ),
                    trail_at(
                        2978,
                        Linking,
                        false,
                        [2355, 3601, 0],
                        [2349, 3604, 0],
                        [2352, 3603, 0],
                    ),
                    trail_at(
                        2979,
                        Linking,
                        false,
                        [2360, 3602, 0],
                        [2357, 3607, 0],
                        [2358, 3603, 0],
                    ),
                ],
                experience: 36.0,
                varp: 919,
                required_level: 1,
            },
            Kind::Polar => Tracker {
                kind,
                kebbit_animation: 5256,
                trail_limit: 3,
                attribute: "hunter:tracking:polartrail",
                index_attribute: "hunter:tracking:polarindex",
                rewards: &[9986, 10117, 526],
                tunnel_entrances: &[
                    [2711, 3819, 1],
                    [2714, 3821, 1],
                    [2718, 3829, 1],
                    [2721, 3827, 1],
                    [2718, 3832, 1],
                    [2715, 3820, 1],
                ],
                initial: vec![
                    (
                        19640,
                        vec![
                            trail(3061, Tunnel, false, [2712, 3831, 1], [2718, 3832, 1]),
                            trail_at(
                                3060,
                                Linking,
                                true,
                                [2712, 3831, 1],
                                [2716, 3827, 1],
                                [2713, 3827, 1],
                            ),
                            trail_at(
                                3057,
                                Linking,
                                false,
                                [2712, 3831, 1],
                                [2708, 3819, 1],
                                [2708, 3825, 1],
                            ),
                        ],
                    ),
                    (
                        19641,
                        vec![
                            trail_at(
                                3053,
                                Linking,
                                true,
                                [2718, 3820, 1],
                                [2708, 3819, 1],
                                [2712, 3815, 1],
                            ),
                            trail(3055, Tunnel, false, [2718, 3820, 1], [2715, 3820, 1]),
                            trail(3056, Tunnel, false, [2718, 3820, 1], [2721, 3827, 1]),
                        ],
                    ),
                ],
                linking: vec![
                    trail(3058, Linking, true, [2714, 3821, 1], [2716, 3827, 1]),
                    trail(3059, Tunnel, true, [2716, 3827, 1], [2718, 3829, 1]),
                    trail(3054, Tunnel, false, [2708, 3819, 1], [2711, 3819, 1]),
                ],
                experience: 30.0,
                varp: 926,
                required_level: 1,
            },
        }
    }

    pub fn class(&self) -> &'static str {
        class_of(self.kind)
    }

    /// The scenery handlers `newInstance` registers, in its order.
    pub fn handlers(&self) -> &'static [(i32, &'static str)] {
        match self.kind {
            Kind::Common => &[
                (19439, "inspect"),
                (19440, "inspect"),
                (19360, "inspect"),
                (19361, "inspect"),
                (19362, "inspect"),
                (19363, "inspect"),
                (19364, "inspect"),
                (19365, "inspect"),
                (19356, "inspect"),
                (19357, "inspect"),
                (19358, "inspect"),
                (19359, "inspect"),
                (19375, "inspect"),
                (19376, "inspect"),
                (19377, "inspect"),
                (19378, "inspect"),
                (19379, "inspect"),
                (19372, "inspect"),
                (19380, "inspect"),
                (19374, "inspect"),
                (19373, "inspect"),
                (19428, "search"),
                (19428, "attack"),
            ],
            Kind::Polar => &[
                (19640, "inspect"),
                (19641, "inspect"),
                (19435, "inspect"),
                (36689, "inspect"),
                (36690, "inspect"),
                (19421, "inspect"),
                (19424, "inspect"),
                (19426, "inspect"),
                (19419, "inspect"),
                (19420, "inspect"),
                (19423, "inspect"),
                (36688, "inspect"),
                (19435, "search"),
                (19435, "attack"),
            ],
        }
    }

    fn initial_for(&self, id: i32) -> Option<&Vec<TrailDefinition>> {
        self.initial.iter().find(|(k, _)| *k == id).map(|(_, v)| v)
    }

    /// `newInstance`: CommonKebbitEast's
    /// `!linkingTrails.contains(initialMap.values.random()[0])` (always
    /// true: TrailDefinition has no `equals`) and PolarKebbitHunting's
    /// unconditional `addExtraTrails()`.
    pub fn new_instance<H: Host>(&mut self, h: &mut H) -> Result<()> {
        if self.kind == Kind::Common {
            // The drawn list's first trail is never in `linkingTrails`.
            self.initial
                .get(h.kotlin_random(self.initial.len() as i32)? as usize)
                .ok_or(Error::Index)?;
            self.add_extra_trails();
        } else {
            self.add_extra_trails();
        }
        Ok(())
    }

    /// `getTrailInverse(trail, swapLocations)`.
    pub fn inverse(&self, t: &TrailDefinition, swap: bool) -> TrailDefinition {
        let kind = if self.tunnel_entrances.contains(&t.start) {
            Tunnel
        } else {
            Linking
        };
        if swap {
            trail_at(t.varbit, kind, !t.inverted, t.end, t.start, t.trigger)
        } else {
            trail(t.varbit, kind, !t.inverted, t.start, t.end)
        }
    }

    /// `addExtraTrails()`.
    pub fn add_extra_trails(&mut self) {
        let manual: Vec<_> = self.linking.clone();
        for t in &manual {
            let inverse = self.inverse(t, true);
            self.linking.push(inverse);
        }
        if self.kind == Kind::Polar {
            for (_, trails) in self.initial.clone() {
                self.linking.extend(trails.iter().copied());
                for t in &trails {
                    let inverse = self.inverse(t, true);
                    self.linking.push(inverse);
                }
            }
        }
    }
}

/// The outside calls of HunterTracking.
pub trait Host {
    type Player: Clone;
    /// Kotlin's `Collection.random()`: `Random.Default.nextInt(size)` (an
    /// empty collection fails before it, [`Error::NoSuchElement`]).
    fn kotlin_random(&mut self, size: i32) -> Result<i32>;
    /// `RandomFunction.RANDOM.nextInt(bound)`.
    fn next_int(&mut self, bound: i32) -> Result<i32>;
    /// `player.getAttribute(attribute, default)` of the trail list: `None`
    /// when unset.
    fn trail(&mut self, p: &Self::Player, key: &str) -> Result<Option<Vec<TrailDefinition>>>;
    /// `player.setAttribute(attribute, trail)`.
    fn set_trail(&mut self, p: &Self::Player, key: &str, trail: &[TrailDefinition]) -> Result<()>;
    /// The stored list changed through its reference (no call).
    fn sync_trail(&mut self, p: &Self::Player, key: &str, trail: &[TrailDefinition]) -> Result<()>;
    /// `player.getAttribute(key, default)` of an Integer.
    fn int_attribute(&mut self, p: &Self::Player, key: &str, default: i32) -> Result<i32>;
    fn set_int_attribute(&mut self, p: &Self::Player, key: &str, value: i32) -> Result<()>;
    fn remove_attribute(&mut self, p: &Self::Player, key: &str) -> Result<()>;
    /// `player.skills.getLevel(skill)`.
    fn level(&mut self, p: &Self::Player, skill: i32) -> Result<i32>;
    /// `player.dialogueInterpreter.sendDialogue(text)`.
    fn send_dialogue(&mut self, p: &Self::Player, text: &str) -> Result<()>;
    /// ContentAPI `log(class, Log.WARN, message)`.
    fn log_warn(&mut self, class: &str, message: &str) -> Result<()>;
    /// ContentAPI `getVarp(player, varp)`.
    fn varp(&mut self, p: &Self::Player, varp: i32) -> Result<i32>;
    /// ContentAPI `setVarp(player, varp, value)` (save false).
    fn set_varp(&mut self, p: &Self::Player, varp: i32, value: i32) -> Result<()>;
    /// ContentAPI `setVarbit(player, varbit, value)` (save false).
    fn set_varbit(&mut self, p: &Self::Player, varbit: i32, value: i32) -> Result<()>;
    /// `player.equipment.contains(id, amount)`.
    fn equipment_contains(&mut self, p: &Self::Player, id: i32, amount: i32) -> Result<bool>;
    /// `player.inventory.contains(id, amount)`.
    fn inventory_contains(&mut self, p: &Self::Player, id: i32, amount: i32) -> Result<bool>;
    /// `player.lock()`.
    fn lock(&mut self, p: &Self::Player) -> Result<()>;
    fn unlock(&mut self, p: &Self::Player) -> Result<()>;
    /// `player.animator.animate(new Animation(id))`.
    fn animate(&mut self, p: &Self::Player, id: i32) -> Result<()>;
    /// ContentAPI `playAudio(player, id)`.
    fn audio(&mut self, p: &Self::Player, id: i32) -> Result<()>;
    /// `new Animation(id).getDuration()`: the definition's ticks.
    fn animation_duration(&mut self, id: i32) -> Result<i32>;
    /// `GameWorld.Pulser.submit(new Pulse(delay) { .. })`: the host runs
    /// [`reward_pulse`] with `success` at the pulse's first run.
    fn submit_reward(&mut self, p: &Self::Player, delay: i32, success: bool) -> Result<()>;
    /// `player.inventory.add(new Item(id))`.
    fn add_item(&mut self, p: &Self::Player, id: i32) -> Result<bool>;
    /// `GroundItemManager.create(new Item(id), player)`.
    fn create_ground(&mut self, p: &Self::Player, id: i32) -> Result<()>;
    /// `player.skills.addExperience(skill, xp)`.
    fn add_experience(&mut self, p: &Self::Player, skill: i32, xp: f64) -> Result<()>;
}

/// `Collection.random()`.
fn pick<H: Host, T: Copy>(h: &mut H, items: &[T]) -> Result<T> {
    if items.is_empty() {
        return Err(Error::NoSuchElement);
    }
    let n = h.kotlin_random(items.len() as i32)?;
    items.get(n as usize).copied().ok_or(Error::Index)
}

/// `Location.withinDistance(other, dist)`.
fn within(a: Loc, b: Loc, dist: i32) -> bool {
    a[2] == b[2] && distance(a, b) <= f64::from(dist)
}

fn trail_or_new<H: Host>(h: &mut H, t: &Tracker, p: &H::Player) -> Result<Vec<TrailDefinition>> {
    Ok(h.trail(p, t.attribute)?.unwrap_or_default())
}

/// `hasTrail(player)`.
pub fn has_trail<H: Host>(h: &mut H, t: &Tracker, p: &H::Player) -> Result<bool> {
    Ok(h.trail(p, t.attribute)?.is_some())
}

/// `clearTrail(player)`.
pub fn clear_trail<H: Host>(h: &mut H, t: &Tracker, p: &H::Player) -> Result<()> {
    h.remove_attribute(p, t.attribute)?;
    h.remove_attribute(p, t.index_attribute)?;
    h.set_varp(p, t.varp, 0)
}

/// `getLinkingTrail(player)`.
fn linking_trail<H: Host>(h: &mut H, t: &Tracker, p: &H::Player) -> Result<TrailDefinition> {
    let trail = trail_or_new(h, t, p)?;
    let previous = *trail.last().ok_or(Error::Index)?;
    let mut possible = Vec::new();
    if previous.kind == Tunnel {
        for l in &t.linking {
            let inverse = t.inverse(l, false);
            if inverse.kind == Tunnel
                && within(previous.end, inverse.start, 5)
                && previous.end != inverse.start
                && previous.varbit != l.varbit
            {
                possible.push(*l);
            }
        }
        return pick(h, &possible);
    }
    for l in &t.linking {
        if l.start == previous.end && previous.varbit != l.varbit {
            possible.push(*l);
        }
    }
    pick(h, &possible)
}

/// `generateTrail(startobj, player)`.
fn generate_trail<H: Host>(
    h: &mut H,
    t: &Tracker,
    p: &H::Player,
    object: (i32, Loc),
) -> Result<()> {
    let mut trail = trail_or_new(h, t, p)?;
    let initial = match t.initial_for(object.0) {
        Some(trails) => pick(h, trails)?,
        None => {
            let [x, y, z] = object.1;
            let text = format!(
                "UNHANDLED STARTING OBJECT FOR HUNTER TRACKING Scenery {}, [{x}, {y}, {z}]",
                object.0
            );
            return h.log_warn(t.class(), &text);
        }
    };
    trail.push(initial);
    h.set_trail(p, t.attribute, &trail)?;
    // RandomFunction.random(2, trailLimit).
    let n = (t.trail_limit - 2).wrapping_abs();
    let mut spots = 2.min(t.trail_limit) + if n == 0 { 0 } else { random(h, n)? };
    let mut tries = spots.wrapping_mul(3);
    while spots > 0 {
        let left = tries;
        tries = tries.wrapping_sub(1);
        if left <= 0 {
            return clear_trail(h, t, p);
        }
        let next = linking_trail(h, t, p)?;
        if trail.iter().any(|i| i.varbit == next.varbit) {
            continue;
        }
        trail.push(next);
        if next.kind == Tunnel {
            h.sync_trail(p, t.attribute, &trail)?;
            continue;
        }
        h.set_trail(p, t.attribute, &trail)?;
        spots -= 1;
    }
    Ok(())
}

/// `RandomFunction.random(maxValue)`.
fn random<H: Host>(h: &mut H, max: i32) -> Result<i32> {
    if max <= 0 {
        return Ok(0);
    }
    h.next_int(max)
}

/// `updateTrail(player)`.
fn update_trail<H: Host>(h: &mut H, t: &Tracker, p: &H::Player) -> Result<()> {
    let trail = trail_or_new(h, t, p)?;
    let index = h.int_attribute(p, t.index_attribute, 0)?;
    for i in 0..=index {
        let trl = *usize::try_from(i)
            .ok()
            .and_then(|i| trail.get(i))
            .ok_or(Error::Index)?;
        h.varp(p, t.varp)?;
        h.set_varbit(p, trl.varbit, i32::from(trl.inverted) | (1 << 2))?;
    }
    Ok(())
}

/// `reward(player, success)`.
fn reward<H: Host>(h: &mut H, t: &Tracker, p: &H::Player, success: bool) -> Result<()> {
    h.lock(p)?;
    h.animate(
        p,
        if success {
            t.kebbit_animation
        } else {
            MISS_ANIMATION
        },
    )?;
    h.audio(p, NOOSE_SOUND)?;
    let delay = h.animation_duration(t.kebbit_animation)?;
    h.submit_reward(p, delay, success)
}

/// The reward pulse's `pulse()`.
pub fn reward_pulse<H: Host>(h: &mut H, t: &Tracker, p: &H::Player, success: bool) -> Result<bool> {
    if has_trail(h, t, p)? && success {
        for &item in t.rewards {
            if !h.add_item(p, item)? {
                h.create_ground(p, item)?;
            }
        }
        h.add_experience(p, HUNTER, t.experience)?;
        clear_trail(h, t, p)?;
    }
    h.unlock(p)?;
    Ok(true)
}

/// `hasNooseWand(player)`.
fn has_noose_wand<H: Host>(h: &mut H, p: &H::Player) -> Result<bool> {
    Ok(h.equipment_contains(p, NOOSE_WAND, 1)? || h.inventory_contains(p, NOOSE_WAND, 1)?)
}

/// `handle(player, node, option)` of a scenery (its id and location).
pub fn handle<H: Host>(
    h: &mut H,
    t: &Tracker,
    p: &H::Player,
    object: (i32, Loc),
    option: &str,
) -> Result<bool> {
    let trail = trail_or_new(h, t, p)?;
    let index = h.int_attribute(p, t.index_attribute, 0)?;
    if !has_trail(h, t, p)? && t.initial_for(object.0).is_none() {
        h.send_dialogue(p, NOTHING)?;
        return Ok(true);
    }
    let last = trail.len() as i32 - 1;
    let at = |i: i32| -> Result<TrailDefinition> {
        usize::try_from(i)
            .ok()
            .and_then(|i| trail.get(i))
            .copied()
            .ok_or(Error::Index)
    };
    let current = if has_trail(h, t, p)? {
        if index < last {
            at(index + 1)?
        } else {
            at(index)?
        }
    } else {
        self::trail(0, Linking, false, [0, 0, 0], [0, 0, 0])
    };
    match option {
        "attack" => {
            if !has_noose_wand(h, p)? {
                h.send_dialogue(p, NO_WAND)?;
                return Ok(true);
            }
            let success = index == last && current.end == object.1;
            reward(h, t, p, success)?;
        }
        "inspect" | "search" => {
            if !has_trail(h, t, p)? {
                if h.level(p, HUNTER)? < t.required_level {
                    let text = format!(
                        "You need a hunter level of {} to track these.",
                        t.required_level
                    );
                    h.send_dialogue(p, &text)?;
                    return Ok(true);
                }
                generate_trail(h, t, p, object)?;
                update_trail(h, t, p)?;
            } else if current.trigger == object.1 || (index == last && current.end == object.1) {
                if index == last {
                    h.send_dialogue(p, MOVING)?;
                } else {
                    h.send_dialogue(p, TRACKS)?;
                    let v = h.int_attribute(p, t.index_attribute, 0)?;
                    h.set_int_attribute(p, t.index_attribute, v.wrapping_add(1))?;
                    update_trail(h, t, p)?;
                }
            } else {
                h.send_dialogue(p, NOTHING_OF_INTEREST)?;
            }
        }
        _ => {}
    }
    Ok(true)
}
