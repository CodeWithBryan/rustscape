//! Agility: the pinned `content/global/skill/agility/AgilityHandler.java`,
//! `AgilityCourse.java`, `GnomeStrongholdCourse.kt`,
//! `BarbarianOutpostCourse.kt` (its `BarbarianGuardDialogue` is only
//! registered here, not ported) and `WildernessCourse.kt`.
//!
//! The bodies are functions over [`Host`], which extends
//! `force_movement::Host` (the obstacles drive the ported ForceMovement and
//! its anonymous subclasses override `stop`). Every call the original makes
//! outside these classes is a required method with no default. The pulses
//! the handler submits are values ([`AgilityPulse`], [`AgilityMovement`])
//! a world runs; their bodies are [`pulse`] and [`movement_stop`].
use crate::definitions::item::Shared;
use crate::pulses;
use crate::world::force_movement::{
    self as fm, AnimationHandle, Direction, ForceMovement, Location, Node, Priority, Statics,
};
use crate::world::prayer::{distance, location, transform};

/// `Skills.AGILITY`.
pub const AGILITY: i32 = 16;
/// The course class names (`course.getClass()`).
pub const GNOME_CLASS: &str = "content.global.skill.agility.GnomeStrongholdCourse";
/// `GnomeStrongholdCourse`'s obstacle count and lap experience.
pub const GNOME_SIZE: usize = 7;
pub const GNOME_COMPLETION: f64 = 39.0;
/// `BarbarianOutpostCourse`'s class name, obstacle count and lap experience.
pub const BARB_CLASS: &str = "content.global.skill.agility.BarbarianOutpostCourse";
pub const BARB_SIZE: usize = 6;
pub const BARB_COMPLETION: f64 = 46.2;
/// `WildernessCourse`'s class name, obstacle count and lap experience.
pub const WILD_CLASS: &str = "content.global.skill.agility.WildernessCourse";
pub const WILD_SIZE: usize = 5;
pub const WILD_COMPLETION: f64 = 499.0;
/// `WildernessCourse.configure()`'s handlers, in order.
pub const WILD_OPTIONS: [(i32, &str); 8] = [
    (2309, "open"),
    (2308, "open"),
    (2307, "open"),
    (2288, "squeeze-through"),
    (2283, "swing-on"),
    (37704, "cross"),
    (2297, "walk-across"),
    (2328, "climb"),
];
/// `BarbarianGuardDialogue`'s class name and its dialogue id.
pub const BARB_GUARD_CLASS: &str =
    "content.global.skill.agility.BarbarianOutpostCourse$BarbarianGuardDialogue";
pub const BARB_GUARD: i32 = 384;
/// `BarbarianOutpostCourse.configure`'s handlers, in order: the scenery
/// options, then the barcrawl card's and the scorpions' (`Kind`).
pub const BARB_SCENERY_OPTIONS: [(i32, &str); 7] = [
    (2115, "open"),
    (2116, "open"),
    (2282, "swing-on"),
    (2294, "walk-across"),
    (20211, "climb-over"),
    (2302, "walk-across"),
    (1948, "climb-over"),
];
/// `BarcrawlManager.BARCRAWL_CARD`'s id (its "read" option).
pub const BARCRAWL_CARD: i32 = 455;
/// The three scorpions' "pick-up" option.
pub const SCORPIONS: [i32; 3] = [385, 386, 387];
/// `ClimbActionHandler.CLIMB_UP`'s id.
pub const CLIMB_UP: i32 = 828;
/// The gnome trainer NPC and its five spawns (`configure`).
pub const TRAINER: i32 = 162;
pub const TRAINERS: [Location; 5] = [
    [2473, 3438, 0],
    [2478, 3426, 0],
    [2474, 3422, 1],
    [2472, 3419, 2],
    [2489, 3425, 0],
];
/// `configure`'s option handlers, in order: scenery id and option.
pub const GNOME_OPTIONS: [(i32, &str); 10] = [
    (2295, "walk-across"),
    (2285, "climb-over"),
    (35970, "climb"),
    (2312, "walk-on"),
    (4059, "walk-on"),
    (2314, "climb-down"),
    (2315, "climb-down"),
    (2286, "climb-over"),
    (4058, "squeeze-through"),
    (154, "squeeze-through"),
];

#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    /// A NullPointerException.
    Null,
    /// An ArrayIndexOutOfBoundsException.
    Index,
    /// A ClassCastException.
    Cast,
    /// A failure of the binding, not of the original.
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

impl From<pulses::Error> for Error {
    fn from(e: pulses::Error) -> Self {
        match e {
            pulses::Error::Null => Error::Null,
            pulses::Error::Index => Error::Index,
            other => Error::Binding(format!("{other:?}")),
        }
    }
}

fn required<T>(value: Option<T>) -> Result<T> {
    value.ok_or(Error::Null)
}

/// A logout listener the handler puts (`player.logoutListeners`).
#[derive(Debug, Clone, PartialEq)]
pub enum Logout {
    /// "forcewalk": `p.setLocation(player.getLocation().transform(0,0,0))`.
    ForceWalk,
    /// "agility": `p.setLocation(start)`.
    Agility(Location),
    /// BrimhavenUtils' "steppingstone": ContentAPI `teleport(p, loc)`
    /// (world::brimhaven_dungeon).
    Teleport(Location),
}

/// An `AgilityCourse` instance: a player's extension.
#[derive(Debug, Clone, PartialEq)]
pub struct AgilityCourse {
    /// `getClass()`.
    pub class: &'static str,
    pub passed: Vec<bool>,
    pub completion_experience: f64,
}
pub type CourseHandle = Shared<AgilityCourse>;

impl AgilityCourse {
    /// `GnomeStrongholdCourse(player)`.
    pub fn gnome() -> Self {
        Self {
            class: GNOME_CLASS,
            passed: vec![false; GNOME_SIZE],
            completion_experience: GNOME_COMPLETION,
        }
    }
    /// `BarbarianOutpostCourse(player)`.
    pub fn barbarian() -> Self {
        Self {
            class: BARB_CLASS,
            passed: vec![false; BARB_SIZE],
            completion_experience: BARB_COMPLETION,
        }
    }
    /// `WildernessCourse(player)`.
    pub fn wilderness() -> Self {
        Self {
            class: WILD_CLASS,
            passed: vec![false; WILD_SIZE],
            completion_experience: WILD_COMPLETION,
        }
    }
    /// `isCompleted()`.
    pub fn is_completed(&self) -> bool {
        self.passed.iter().all(|p| *p)
    }
    /// `reset()`.
    pub fn reset(&mut self) {
        self.passed.iter_mut().for_each(|p| *p = false);
    }
}

/// `flag(index)`: the obstacle is passed, and the last one finishes the lap.
pub fn flag<H: Host + ?Sized>(h: &mut H, course: &CourseHandle, index: i32) -> Result<()> {
    let len = course.read().passed.len() as i32;
    if !(0..len).contains(&index) {
        return Err(Error::Index);
    }
    course.write().passed[index as usize] = true;
    if index == len - 1 {
        finish(h, course)?;
    }
    Ok(())
}

/// `finish()`: the lap's experience when every obstacle was passed, then a
/// reset.
pub fn finish<H: Host + ?Sized>(h: &mut H, course: &CourseHandle) -> Result<()> {
    let (done, xp) = {
        let c = course.read();
        (c.is_completed(), c.completion_experience)
    };
    if done {
        h.add_experience(AGILITY, xp)?;
    }
    course.write().reset();
    Ok(())
}

/// `AgilityCourse.getHitAmount(player)`.
pub fn hit_amount<H: Host + ?Sized>(h: &mut H) -> Result<i32> {
    Ok((h.lifepoints()? / 12).max(2))
}

/// `getCourse(player)`: the player's course of this class, made and added
/// when the extension is missing or of another class.
pub fn get_course<H: Host + ?Sized>(h: &mut H, class: &'static str) -> Result<CourseHandle> {
    match h.course()? {
        Some(course) if course.read().class == class => Ok(course),
        _ => {
            let course = Shared::new(match class {
                GNOME_CLASS => AgilityCourse::gnome(),
                BARB_CLASS => AgilityCourse::barbarian(),
                WILD_CLASS => AgilityCourse::wilderness(),
                crate::world::agility_pyramid::PYRAMID_CLASS => {
                    crate::world::agility_pyramid::course()
                }
                other => return Err(Error::Binding(format!("no course {other}"))),
            });
            h.set_course(course.clone())?;
            Ok(course)
        }
    }
}

/// What an `AgilityMovement`'s `stop` adds after `super.stop()`.
#[derive(Debug, Clone, PartialEq)]
pub enum After {
    /// `failWalk`'s: the teleport, the hit and the message.
    FailWalk {
        dest: Option<Location>,
        hit: i32,
        message: Option<String>,
    },
    /// `forceWalk`'s: the message, the experience, the flag and the
    /// listener's removal.
    ForceWalk {
        course_index: i32,
        experience: f64,
        message: Option<String>,
        /// Made by the delayed form (its own anonymous class).
        delayed: bool,
    },
}

/// One of the handler's anonymous ForceMovement subclasses.
#[derive(Clone)]
pub struct AgilityMovement {
    pub fm: fm::Handle,
    pub after: After,
}

/// `stop()` of an `AgilityMovement`: `super.stop()`, then its own part.
pub fn movement_stop<H: Host + ?Sized>(h: &mut H, m: &AgilityMovement) -> Result<()> {
    fm::stop(&mut Fm(h), &m.fm)?;
    match &m.after {
        After::FailWalk { dest, hit, message } => {
            h.set_teleport_location(h.player(), *dest)?;
            if *hit > 0 {
                h.set_disabled_ticks(h.player(), 0)?;
                h.impact(*hit)?;
            }
            if let Some(message) = message {
                h.message(message)?;
            }
        }
        After::ForceWalk {
            course_index,
            experience,
            message,
            ..
        } => {
            if let Some(message) = message {
                h.message(message)?;
            }
            if *experience > 0.0 {
                h.add_experience(AGILITY, *experience)?;
            }
            set_obstacle_flag(h, *course_index)?;
            h.logout_remove("forcewalk")?;
        }
    }
    Ok(())
}

/// A pulse the handler submits, by the anonymous class it is.
#[derive(Clone, Debug, PartialEq)]
pub enum AgilityPulse {
    /// `fail`'s `Pulse(animationDuration(anim), player)`.
    Fail {
        delay: i32,
        dest: Location,
        hit: i32,
        message: Option<String>,
        dmg: bool,
    },
    /// `forceWalk`'s delayed `Pulse(delay, player)`: starts and submits the
    /// movement.
    Delayed { delay: i32, movement: Mover },
    /// `climb`'s `Pulse(delay)` (no node).
    Climb {
        delay: i32,
        course_index: i32,
        destination: Option<Location>,
        experience: f64,
        message: Option<String>,
    },
    /// `walk`'s `Pulse(ticks, player)`.
    Walk {
        delay: i32,
        course_index: i32,
        start: Location,
        animation: Option<i32>,
        experience: f64,
        message: Option<String>,
    },
    /// `walk`'s `MovementPulse(player, start)`, whose `pulse` walks again.
    Approach { walk: Walk },
    /// BarbarianOutpostCourse's `getSwimPulse`: `Pulse(1, player)` with its
    /// counter.
    Swim { counter: i32 },
    /// WildernessCourse's `handleEntranceObstacle` `Pulse(1, player)`: its
    /// counter, its `fail` (drawn when the pulse is made) and the gate.
    WildEntrance {
        counter: i32,
        fail: bool,
        object_id: i32,
    },
    /// WildernessCourse's `handlePipe` `Pulse(1, player)` and its counter.
    WildPipe { counter: i32 },
    /// WildernessCourse's `handleLogBalance` `Pulse(5, player)`.
    WildLogFail,
    /// WildernessCourse's `handleRockClimb` `Pulse(4, player)`.
    WildRockReset,
}

/// An `AgilityMovement` inside a pulse value.
#[derive(Clone)]
pub struct Mover(pub AgilityMovement);
impl std::fmt::Debug for Mover {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Mover({:?})", self.0.after)
    }
}
impl PartialEq for Mover {
    fn eq(&self, other: &Self) -> bool {
        self.0.fm.same(&other.0.fm)
    }
}

/// `walk`'s arguments.
#[derive(Clone, Debug, PartialEq)]
pub struct Walk {
    pub course_index: i32,
    pub start: Location,
    pub end: Location,
    pub animation: Option<i32>,
    pub experience: f64,
    pub message: Option<String>,
    pub infinite_run: bool,
}

/// What the bodies ask of the world, for one player.
pub trait Host: fm::Host {
    /// The player as a pulse node.
    fn player(&self) -> Node;
    /// `player.getLocation()`.
    fn player_location(&mut self) -> Result<Location>;
    /// `player.getSkills().getLevel(skill)`.
    fn level(&mut self, skill: i32) -> Result<i32>;
    /// `player.getSkills().getLifepoints()`.
    fn lifepoints(&mut self) -> Result<i32>;
    /// `Math.random()`.
    fn random(&mut self) -> Result<f64>;
    /// `player.getPacketDispatch().sendMessage(message)`.
    fn message(&mut self, message: &str) -> Result<()>;
    /// ContentAPI `sendMessage(player, message)`.
    fn api_message(&mut self, message: &str) -> Result<()>;
    /// `player.getSkills().addExperience(skill, xp, true)`.
    fn add_experience(&mut self, skill: i32, xp: f64) -> Result<()>;
    /// ContentAPI `impact(player, hit, NORMAL)`.
    fn impact(&mut self, hit: i32) -> Result<()>;
    /// ContentAPI `animate(player, anim, true)`: `animator.forceAnimation`.
    fn force_animate(&mut self, id: i32, priority: Priority) -> Result<()>;
    /// ContentAPI `animationDuration(anim)`.
    fn animation_duration(&mut self, id: i32) -> Result<i32>;
    /// ContentAPI `teleport(player, dest, INSTANT)`.
    fn teleport(&mut self, dest: Location) -> Result<bool>;
    /// `player.lock(ticks)` and ContentAPI `lock(player, ticks)`.
    fn lock_for(&mut self, ticks: i32) -> Result<()>;
    /// `player.logoutListeners.put(key, ...)`.
    fn logout_put(&mut self, key: &str, action: Logout) -> Result<()>;
    /// `player.logoutListeners.remove(key)`.
    fn logout_remove(&mut self, key: &str) -> Result<()>;
    /// `GameWorld.getPulser().submit(pulse)` of an agility pulse.
    fn submit_pulse(&mut self, pulse: AgilityPulse) -> Result<()>;
    /// `GameWorld.getPulser().submit(movement)` of an agility movement.
    fn submit_movement(&mut self, movement: AgilityMovement) -> Result<()>;
    /// `player.getPulseManager().run(movementPulse, PulseType.STANDARD)`.
    fn run_approach(&mut self, pulse: AgilityPulse) -> Result<()>;
    /// `player.getWalkingQueue().reset()`.
    fn walking_reset(&mut self) -> Result<()>;
    /// `player.getWalkingQueue().addPath(x, y, runDisabled)`.
    fn walking_add_path(&mut self, x: i32, y: i32, run_disabled: bool) -> Result<()>;
    /// `player.getWalkingQueue().getQueue().size()`.
    fn walking_size(&mut self) -> Result<i32>;
    /// `player.getAppearance().setAnimations(animation)` (`None`:
    /// `setAnimations()`).
    fn set_render(&mut self, animation: Option<i32>) -> Result<()>;
    /// `player.getAppearance().sync()`.
    fn appearance_sync(&mut self) -> Result<()>;
    /// `player.getSettings().setRunEnergy(energy)`.
    fn set_run_energy(&mut self, energy: f64) -> Result<()>;
    /// `player.getExtension(AgilityCourse.class)`.
    fn course(&mut self) -> Result<Option<CourseHandle>>;
    /// `player.addExtension(AgilityCourse.class, course)`.
    fn set_course(&mut self, course: CourseHandle) -> Result<()>;
    /// `TRAINERS[index]!!.sendChat(text)`: `Err(Null)` for a trainer not
    /// made.
    fn trainer_chat(&mut self, index: usize, text: &str) -> Result<()>;
    /// `player.faceLocation(location)`.
    fn face_location(&mut self, at: Location) -> Result<()>;
    /// `GameWorld.getTicks()`.
    fn world_ticks(&mut self) -> Result<i32>;
    /// `USED_PIPES[index]`.
    fn used_pipe(&mut self, index: usize) -> Result<i32>;
    /// `USED_PIPES[index] = value`.
    fn set_used_pipe(&mut self, index: usize, value: i32) -> Result<()>;
    /// The world's ForceMovement statics (`WALK_ANIMATION`).
    fn statics(&self) -> Statics;
    /// `TRAINERS[index] = NPC.create(id, at)`.
    fn create_trainer(&mut self, index: usize, id: i32, at: Location) -> Result<()>;
    /// `TRAINERS[index].init()`.
    fn trainer_init(&mut self, index: usize) -> Result<()>;
    /// `TRAINERS[index].walkRadius = radius`.
    fn trainer_walk_radius(&mut self, index: usize, radius: i32) -> Result<()>;
    /// `SceneryDefinition.forId(id).handlers["option:" + option] = this`.
    fn register_option(&mut self, id: i32, option: &str) -> Result<()>;
    /// `p.setLocation(at)` (a logout listener's body).
    fn set_location(&mut self, at: Location) -> Result<()>;
    /// `player.getProperties().setTeleportLocation(at)` (the swim pulse's
    /// own, not ForceMovement's).
    fn teleport_location(&mut self, at: Location) -> Result<()>;
    /// `player.animate(Animation.create(id))`.
    fn player_animate(&mut self, id: i32) -> Result<()>;
    /// `player.graphics(Graphics.create(id))`.
    fn graphics(&mut self, id: i32) -> Result<()>;
    /// `player.getImpactHandler().manualHit(player, hit, NORMAL)`.
    fn manual_hit(&mut self, hit: i32) -> Result<()>;
    /// `player.getPacketDispatch().sendSceneryAnimation(object,
    /// Animation.create(id), true)`.
    fn scenery_animation(&mut self, object: Scenery, id: i32) -> Result<()>;
    /// `BarcrawlManager.getInstance(player).isFinished()`.
    fn barcrawl_finished(&mut self) -> Result<bool>;
    /// `BarcrawlManager.getInstance(player).isStarted()`.
    fn barcrawl_started(&mut self) -> Result<bool>;
    /// `BarcrawlManager.getInstance(player).read()`.
    fn barcrawl_read(&mut self) -> Result<()>;
    /// `player.getDialogueInterpreter().open(id)`.
    fn open_dialogue(&mut self, id: i32) -> Result<()>;
    /// ContentAPI `handleAutowalkDoor(player, door)`.
    fn autowalk_door(&mut self, door: Scenery) -> Result<()>;
    /// BarbarianOutpostCourse's companion `ropeDelay`.
    fn rope_delay(&mut self) -> Result<i32>;
    fn set_rope_delay(&mut self, value: i32) -> Result<()>;
    /// `ItemDefinition.forId(id).getHandlers()["option:" + option] = this`.
    fn register_item_option(&mut self, id: i32, option: &str) -> Result<()>;
    /// `NPCDefinition.forId(id).getHandlers()["option:" + option] = this`.
    fn register_npc_option(&mut self, id: i32, option: &str) -> Result<()>;
    /// `ClassScanner.definePlugin(new BarbarianGuardDialogue())`.
    fn define_guard_dialogue(&mut self) -> Result<()>;
    /// `player.getDialogueInterpreter().sendDialogue(text)`.
    fn send_dialogue(&mut self, text: &str) -> Result<()>;
    /// WildernessCourse's companion `ropeDelay`.
    fn wild_rope_delay(&mut self) -> Result<i32>;
    fn set_wild_rope_delay(&mut self, value: i32) -> Result<()>;
    /// `player.teleporter.send(at, INSTANT, TeleportManager.WILDY_TELEPORT)`.
    fn teleport_wildy(&mut self, at: Location) -> Result<bool>;
    /// `RegionManager.getObject(at)`.
    fn region_object(&mut self, at: Location) -> Result<Option<Scenery>>;
    /// `player.animator.reset()`.
    fn animator_reset(&mut self) -> Result<()>;
    /// `queueScript(player, delay, QueueStrength.SOFT) { stage -> ... }` of
    /// WildernessCourse's stepping stones, with the `fail` it captured.
    fn queue_stones(&mut self, delay: i32, fail: bool) -> Result<()>;
    /// ContentAPI `delayScript(player, ticks)`.
    fn delay_script(&mut self, ticks: i32) -> Result<bool>;
    /// ContentAPI `stopExecuting(player)`.
    fn stop_executing(&mut self) -> Result<bool>;
}

/// The host as a `force_movement::Host` for the ported movement's bodies.
pub struct Fm<'a, H: ?Sized>(pub &'a mut H);
impl<H: Host + ?Sized> fm::Host for Fm<'_, H> {
    fn is_player(&self, entity: Node) -> bool {
        self.0.is_player(entity)
    }
    fn location(&mut self, entity: Node) -> pulses::Result<Option<Location>> {
        self.0.location(entity)
    }
    fn animate(
        &mut self,
        entity: Node,
        animation: Option<&AnimationHandle>,
    ) -> pulses::Result<bool> {
        self.0.animate(entity, animation)
    }
    fn set_disabled_ticks(&mut self, entity: Node, ticks: i32) -> pulses::Result<()> {
        self.0.set_disabled_ticks(entity, ticks)
    }
    fn register_force_move(
        &mut self,
        entity: Node,
        context: fm::ForceMoveCtx,
    ) -> pulses::Result<bool> {
        self.0.register_force_move(entity, context)
    }
    fn update_region(
        &mut self,
        entity: Node,
        start: Location,
        destination: Location,
        forced: bool,
    ) -> pulses::Result<bool> {
        self.0.update_region(entity, start, destination, forced)
    }
    fn set_teleport_location(
        &mut self,
        entity: Node,
        location: Option<Location>,
    ) -> pulses::Result<()> {
        self.0.set_teleport_location(entity, location)
    }
    fn lock(&mut self, entity: Node) -> pulses::Result<()> {
        self.0.lock(entity)
    }
    fn unlock(&mut self, entity: Node) -> pulses::Result<()> {
        self.0.unlock(entity)
    }
    fn submit(&mut self, movement: &fm::Handle) -> pulses::Result<()> {
        self.0.submit(movement)
    }
    fn node_active(&mut self, node: Node) -> pulses::Result<bool> {
        self.0.node_active(node)
    }
    fn exception(&mut self, error: &pulses::Error) -> pulses::Result<()> {
        self.0.exception(error)
    }
}

/// `Animation.create(id)`: a new animation object (priority MID).
pub fn animation(id: i32) -> AnimationHandle {
    fm::create_animation(id)
}

/// `(int) start.getDistance(end)`.
fn int_distance(a: Location, b: Location) -> i32 {
    distance(a, b) as i32
}

/// `AgilityHandler.hasFailed(player, level, failChance)`.
pub fn has_failed<H: Host + ?Sized>(h: &mut H, level: i32, fail_chance: f64) -> Result<bool> {
    let diff = h.level(AGILITY)?.wrapping_sub(level);
    if diff > 69 {
        return Ok(false);
    }
    let mut chance = f64::from(1i32.wrapping_add(diff)) * 0.01;
    chance *= h.random()?;
    Ok(chance <= h.random()? * fail_chance)
}

/// `new ForceMovement(player, start, end, animation, speed)` of one of the
/// handler's subclasses.
fn movement<H: Host + ?Sized>(
    h: &mut H,
    start: Option<Location>,
    end: Option<Location>,
    anim: Option<AnimationHandle>,
    speed: i32,
    after: After,
) -> Result<AgilityMovement> {
    let statics = h.statics();
    let fm = ForceMovement::with_speed(&statics, Some(h.player()), start, end, anim, speed)?;
    Ok(AgilityMovement { fm, after })
}

/// `AgilityHandler.failWalk(player, delay, start, end, dest, anim, speed,
/// hit, message, direction)`.
#[allow(clippy::too_many_arguments)]
pub fn fail_walk<H: Host + ?Sized>(
    h: &mut H,
    delay: i32,
    start: Option<Location>,
    end: Option<Location>,
    dest: Option<Location>,
    anim: Option<AnimationHandle>,
    speed: i32,
    hit: i32,
    message: Option<&str>,
    direction: Option<Direction>,
) -> Result<AgilityMovement> {
    let after = After::FailWalk {
        dest,
        hit,
        message: message.map(Into::into),
    };
    let m = movement(h, start, end, anim, speed, after)?;
    if direction.is_some() {
        m.fm.write().direction = direction;
    }
    fm::start(&mut Fm(h), &m.fm)?;
    m.fm.read().pulse.write().delay = delay;
    h.submit_movement(m.clone())?;
    Ok(m)
}

/// `AgilityHandler.fail(player, delay, dest, anim, hit, message)`: nothing
/// without an animation.
pub fn fail<H: Host + ?Sized>(
    h: &mut H,
    dest: Location,
    anim: Option<(i32, Priority)>,
    hit: i32,
    message: Option<&str>,
) -> Result<()> {
    if let Some((id, priority)) = anim {
        h.force_animate(id, priority)?;
        let delay = h.animation_duration(id)?;
        h.submit_pulse(AgilityPulse::Fail {
            delay,
            dest,
            hit,
            message: message.map(Into::into),
            dmg: false,
        })?;
    }
    Ok(())
}

/// `AgilityHandler.forceWalk(player, courseIndex, start, end, animation,
/// speed, experience, message, direction)` (the eight-argument form is
/// `direction` null).
#[allow(clippy::too_many_arguments)]
pub fn force_walk<H: Host + ?Sized>(
    h: &mut H,
    course_index: i32,
    start: Option<Location>,
    end: Option<Location>,
    anim: Option<AnimationHandle>,
    speed: i32,
    experience: f64,
    message: Option<&str>,
    direction: Option<Direction>,
) -> Result<AgilityMovement> {
    h.logout_put("forcewalk", Logout::ForceWalk)?;
    h.lock_for(int_distance(required(start)?, required(end)?).wrapping_mul(3))?;
    let after = After::ForceWalk {
        course_index,
        experience,
        message: message.map(Into::into),
        delayed: false,
    };
    let m = movement(h, start, end, anim, speed, after)?;
    if direction.is_some() {
        m.fm.write().direction = direction;
    }
    fm::start(&mut Fm(h), &m.fm)?;
    h.submit_movement(m.clone())?;
    Ok(m)
}

/// `AgilityHandler.forceWalk(player, courseIndex, start, end, animation,
/// speed, experience, message, delay)`.
#[allow(clippy::too_many_arguments)]
pub fn force_walk_delayed<H: Host + ?Sized>(
    h: &mut H,
    course_index: i32,
    start: Option<Location>,
    end: Option<Location>,
    anim: Option<AnimationHandle>,
    speed: i32,
    experience: f64,
    message: Option<&str>,
    delay: i32,
) -> Result<AgilityMovement> {
    h.logout_put("forcewalk", Logout::ForceWalk)?;
    h.lock_for(int_distance(required(start)?, required(end)?).wrapping_mul(3))?;
    if delay < 1 {
        return force_walk(
            h,
            course_index,
            start,
            end,
            anim,
            speed,
            experience,
            message,
            None,
        );
    }
    let after = After::ForceWalk {
        course_index,
        experience,
        message: message.map(Into::into),
        delayed: true,
    };
    let m = movement(h, start, end, anim, speed, after)?;
    h.submit_pulse(AgilityPulse::Delayed {
        delay,
        movement: Mover(m.clone()),
    })?;
    Ok(m)
}

/// `AgilityHandler.climb(player, courseIndex, animation, destination,
/// experience, message, delay)` (the six-argument form is `delay` 2).
#[allow(clippy::too_many_arguments)]
pub fn climb<H: Host + ?Sized>(
    h: &mut H,
    course_index: i32,
    anim: Option<AnimationHandle>,
    destination: Option<Location>,
    experience: f64,
    message: Option<&str>,
    delay: i32,
) -> Result<()> {
    h.lock_for(delay.wrapping_add(1))?;
    let player = h.player();
    h.animate(player, anim.as_ref())?;
    h.submit_pulse(AgilityPulse::Climb {
        delay,
        course_index,
        destination,
        experience,
        message: message.map(Into::into),
    })
}

/// `AgilityHandler.walk(player, courseIndex, start, end, animation,
/// experience, message, infiniteRun)`.
pub fn walk<H: Host + ?Sized>(h: &mut H, w: Walk) -> Result<()> {
    if h.player_location()? != w.start {
        return h.run_approach(AgilityPulse::Approach { walk: w });
    }
    h.walking_reset()?;
    h.walking_add_path(w.end[0], w.end[1], !w.infinite_run)?;
    let ticks = h.walking_size()?;
    h.set_disabled_ticks(h.player(), ticks)?;
    h.lock_for(1i32.wrapping_add(ticks))?;
    h.logout_put("agility", Logout::Agility(w.start))?;
    if let Some(anim) = w.animation {
        h.set_render(Some(anim))?;
    }
    h.set_run_energy(100.0)?;
    h.submit_pulse(AgilityPulse::Walk {
        delay: ticks,
        course_index: w.course_index,
        start: w.start,
        animation: w.animation,
        experience: w.experience,
        message: w.message,
    })
}

/// `AgilityHandler.setObstacleFlag(player, courseIndex)`.
pub fn set_obstacle_flag<H: Host + ?Sized>(h: &mut H, course_index: i32) -> Result<()> {
    if course_index < 0 {
        return Ok(());
    }
    if let Some(course) = h.course()?
        && (course_index as usize) < course.read().passed.len()
    {
        flag(h, &course, course_index)?;
    }
    Ok(())
}

/// The `pulse()` of a submitted agility pulse: whether it is done. A
/// `Fail` pulse sets its own delay to 0.
pub fn pulse<H: Host + ?Sized>(h: &mut H, p: &mut AgilityPulse) -> Result<bool> {
    match p {
        AgilityPulse::Fail {
            delay,
            dest,
            hit,
            message,
            dmg,
        } => {
            h.teleport(*dest)?;
            // Animation.RESET: (-1, VERY_HIGH).
            h.force_animate(-1, Priority::VeryHigh)?;
            if !*dmg {
                if *hit > 0 {
                    h.set_disabled_ticks(h.player(), 0)?;
                    h.impact(*hit)?;
                }
                if let Some(message) = message {
                    h.api_message(message)?;
                }
                *dmg = true;
            }
            *delay = 0;
            Ok(h.player_location()? == *dest)
        }
        AgilityPulse::Delayed { movement, .. } => {
            fm::start(&mut Fm(h), &movement.0.fm)?;
            h.submit_movement(movement.0.clone())?;
            Ok(true)
        }
        AgilityPulse::Climb {
            course_index,
            destination,
            experience,
            message,
            ..
        } => {
            if let Some(message) = message {
                h.message(message)?;
            }
            if *experience > 0.0 {
                h.add_experience(AGILITY, *experience)?;
            }
            h.set_teleport_location(h.player(), *destination)?;
            set_obstacle_flag(h, *course_index)?;
            Ok(true)
        }
        AgilityPulse::Walk {
            course_index,
            animation,
            experience,
            message,
            ..
        } => {
            if animation.is_some() {
                h.set_render(None)?;
                h.appearance_sync()?;
            }
            if let Some(message) = message {
                h.message(message)?;
            }
            if *experience > 0.0 {
                h.add_experience(AGILITY, *experience)?;
            }
            set_obstacle_flag(h, *course_index)?;
            h.logout_remove("agility")?;
            Ok(true)
        }
        AgilityPulse::Approach { walk: w } => {
            walk(h, w.clone())?;
            Ok(true)
        }
        AgilityPulse::Swim { counter } => {
            *counter = counter.wrapping_add(1);
            match *counter {
                6 => {
                    h.player_animate(771)?;
                    h.message("...You loose your footing and fall into the water.")?;
                    h.message("Something in the water bites you.")?;
                }
                7 => {
                    h.graphics(68)?;
                    h.teleport_location(location(2545, 3545, 0))?;
                    let hit = hit_amount(h)?;
                    h.manual_hit(hit)?;
                    walk(
                        h,
                        Walk {
                            course_index: -1,
                            start: location(2545, 3545, 0),
                            end: location(2545, 3543, 0),
                            animation: Some(152),
                            experience: 0.0,
                            message: None,
                            infinite_run: false,
                        },
                    )?;
                }
                11 => {
                    h.teleport_location(location(2545, 3542, 0))?;
                    return Ok(true);
                }
                _ => {}
            }
            Ok(false)
        }
        AgilityPulse::WildEntrance {
            counter,
            fail: failed,
            object_id,
        } => {
            *counter = counter.wrapping_add(1);
            let north = *object_id < 2309;
            match *counter {
                2 => {
                    let end = if *failed {
                        location(2998, 3924, 0)
                    } else if north {
                        location(2998, 3917, 0)
                    } else {
                        location(2998, 3930, 0)
                    };
                    let start = if north {
                        h.player_location()?
                    } else {
                        location(2998, 3917, 0)
                    };
                    h.api_message("You go through the gate and try to edge over the ridge...")?;
                    walk(
                        h,
                        Walk {
                            course_index: -1,
                            start,
                            end,
                            animation: Some(155),
                            experience: if *failed { 0.0 } else { 15.0 },
                            message: Some(
                                if *failed {
                                    "You lose your footing and fail into the wolf pit."
                                } else {
                                    "You skillfully balance across the ridge..."
                                }
                                .into(),
                            ),
                            infinite_run: false,
                        },
                    )?;
                }
                9 => {
                    if *failed {
                        let at = h.player_location()?;
                        let dest = transform(at, if north { -2 } else { 2 }, 0, 0);
                        let hit = hit_amount(h)?;
                        fail(h, dest, Some((771, Priority::Mid)), hit, None)?;
                    }
                    return Ok(*failed);
                }
                15 => h.lock_for(3)?,
                16 => {
                    let door = if north {
                        location(2998, 3917, 0)
                    } else {
                        location(2998, 3931, 0)
                    };
                    let object = h.region_object(door)?;
                    h.autowalk_door(required(object)?)?;
                    return Ok(true);
                }
                _ => {}
            }
            Ok(false)
        }
        AgilityPulse::WildPipe { counter } => {
            let current = *counter;
            *counter = counter.wrapping_add(1);
            let x = 3004;
            let out = |h: &mut H| {
                force_walk_delayed(
                    h,
                    0,
                    Some(location(x, 3948, 0)),
                    Some(location(x, 3950, 0)),
                    Some(animation(10579)),
                    20,
                    12.5,
                    None,
                    5,
                )
            };
            match current {
                0 => {
                    force_walk_delayed(
                        h,
                        -1,
                        Some(location(x, 3937, 0)),
                        Some(location(x, 3940, 0)),
                        Some(animation(10580)),
                        15,
                        0.0,
                        None,
                        1,
                    )?;
                    h.teleport_wildy(location(3004, 3947, 0))?;
                    *counter = counter.wrapping_add(1);
                    out(h)?;
                }
                2 => {
                    h.teleport_wildy(location(3004, 3947, 0))?;
                    *counter = counter.wrapping_add(1);
                    out(h)?;
                }
                3 => {
                    out(h)?;
                }
                _ => {}
            }
            Ok(true)
        }
        AgilityPulse::WildLogFail => {
            h.face_location(location(2998, 3944, 0))?;
            let hit = hit_amount(h)?;
            fail(
                h,
                location(2998, 10345, 0),
                Some((770, Priority::Mid)),
                hit,
                Some("You slip and fall onto the spikes below."),
            )?;
            Ok(true)
        }
        AgilityPulse::WildRockReset => {
            h.animator_reset()?;
            Ok(true)
        }
    }
}

/// A scenery node as the course reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Scenery {
    pub id: i32,
    pub location: Location,
}

/// `GnomeStrongholdCourse.handle(player, node, option)`.
pub fn gnome_handle<H: Host + ?Sized>(h: &mut H, scenery: Scenery) -> Result<bool> {
    get_course(h, GNOME_CLASS)?;
    match scenery.id {
        2295 => {
            h.trainer_chat(0, "Okay get over that log, quick quick!")?;
            h.api_message("You walk carefully across the slippery log...")?;
            walk(
                h,
                Walk {
                    course_index: 0,
                    start: location(2474, 3436, 0),
                    end: location(2474, 3429, 0),
                    animation: Some(155),
                    experience: 7.5,
                    message: Some("...You make it safely to the other side.".into()),
                    infinite_run: false,
                },
            )?;
            Ok(true)
        }
        2285 => {
            h.trainer_chat(1, "Move it, move it, move it!")?;
            h.api_message("You climb the netting...")?;
            let to = transform(scenery.location, 0, -1, 1);
            climb(h, 1, Some(animation(828)), Some(to), 7.5, None, 2)?;
            Ok(true)
        }
        35970 => {
            h.trainer_chat(2, "That's it - straight up.")?;
            h.api_message("You climb the tree..")?;
            let to = location(2473, 3420, 2);
            climb(
                h,
                2,
                Some(animation(828)),
                Some(to),
                5.0,
                Some("...To the platform above."),
                2,
            )?;
            Ok(true)
        }
        2312 => {
            h.trainer_chat(3, "Come on scaredy cat, get across that rope!")?;
            h.api_message("You carefully cross the tightrope.")?;
            walk(
                h,
                Walk {
                    course_index: 3,
                    start: location(2477, 3420, 2),
                    end: location(2483, 3420, 2),
                    animation: Some(155),
                    experience: 7.5,
                    message: None,
                    infinite_run: false,
                },
            )?;
            Ok(true)
        }
        4059 => {
            h.api_message("You can't do that from here.")?;
            Ok(true)
        }
        2314 | 2315 => {
            h.api_message("You climb down the tree..")?;
            let to = location(2487, 3420, 0);
            climb(
                h,
                4,
                Some(animation(828)),
                Some(to),
                5.0,
                Some("You land on the ground."),
                2,
            )?;
            Ok(true)
        }
        2286 => {
            h.trainer_chat(4, "My Granny can move faster than you.")?;
            let at = h.player_location()?;
            h.face_location(transform(at, 0, 2, 0))?;
            h.api_message("You climb the netting...")?;
            let at = h.player_location()?;
            climb(
                h,
                5,
                Some(animation(828)),
                Some(transform(at, 0, 2, 0)),
                7.5,
                None,
                2,
            )?;
            Ok(true)
        }
        4058 | 154 => {
            let index = if scenery.id == 154 { 0 } else { 1 };
            let x = 2484 + index as i32 * 3;
            if scenery.location[1] == 3435 {
                h.api_message("You can't do that from here.")?;
                return Ok(true);
            }
            if h.used_pipe(index)? > h.world_ticks()? {
                h.api_message("The pipe is being used.")?;
                return Ok(true);
            }
            let ticks = h.world_ticks()?;
            h.set_used_pipe(index, ticks.wrapping_add(10))?;
            let player = h.player();
            h.lock(player)?;
            let (a, b, c, d) = (
                location(x, 3430, 0),
                location(x, 3433, 0),
                location(x, 3435, 0),
                location(x, 3437, 0),
            );
            force_walk(
                h,
                -1,
                Some(a),
                Some(b),
                Some(animation(10580)),
                10,
                0.0,
                None,
                None,
            )?;
            h.lock(player)?;
            force_walk_delayed(
                h,
                -1,
                Some(b),
                Some(c),
                Some(animation(844)),
                10,
                0.0,
                None,
                5,
            )?;
            h.lock(player)?;
            force_walk_delayed(
                h,
                6,
                Some(c),
                Some(d),
                Some(animation(10579)),
                20,
                7.5,
                None,
                8,
            )?;
            Ok(true)
        }
        _ => Ok(false),
    }
}

/// `GnomeStrongholdCourse.getDestination(node, n)`: `node` is the player,
/// whose location only the net reads.
pub fn gnome_destination<H: Host + ?Sized>(h: &mut H, n: Scenery) -> Result<Option<Location>> {
    gnome_destination_with(|| h.player_location(), n)
}

/// [`gnome_destination`] with the player's location as a service.
pub fn gnome_destination_with(
    player_location: impl FnOnce() -> Result<Location>,
    n: Scenery,
) -> Result<Option<Location>> {
    Ok(match n.id {
        2295 => Some(location(2474, 3436, 0)),
        2286 => {
            let mut x = player_location()?[0];
            if x < n.location[0] {
                x = n.location[0];
            } else if x > n.location[0].wrapping_add(1) {
                x = n.location[0].wrapping_add(1);
            }
            Some(location(x, n.location[1].wrapping_sub(1), 0))
        }
        4058 | 154 if n.location[1] == 3431 => Some(transform(n.location, 0, -1, 0)),
        _ => None,
    })
}

/// `GnomeStrongholdCourse.configure()`: the five trainers, then the option
/// handlers.
pub fn gnome_configure<H: Host + ?Sized>(h: &mut H) -> Result<()> {
    for (index, at) in TRAINERS.iter().enumerate() {
        h.create_trainer(index, TRAINER, *at)?;
    }
    for index in 0..TRAINERS.len() {
        h.trainer_init(index)?;
        h.trainer_walk_radius(index, 3)?;
    }
    for (id, option) in GNOME_OPTIONS {
        h.register_option(id, option)?;
    }
    Ok(())
}

/// The node `BarbarianOutpostCourse.handle` is given.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Scenery(Scenery),
    /// An item (the barcrawl card): its id.
    Item(i32),
    /// An NPC (a scorpion): its id.
    Npc(i32),
}
impl Target {
    fn id(self) -> i32 {
        match self {
            Self::Scenery(s) => s.id,
            Self::Item(id) | Self::Npc(id) => id,
        }
    }
    /// `node as Scenery`: a ClassCastException for another node.
    fn scenery(self) -> Result<Scenery> {
        match self {
            Self::Scenery(s) => Ok(s),
            _ => Err(Error::Cast),
        }
    }
    /// `node.location`: the scenery's; an item or NPC node of the course
    /// has none (the NullPointerException of reading it).
    fn location(self) -> Result<Location> {
        match self {
            Self::Scenery(s) => Ok(s.location),
            _ => Err(Error::Null),
        }
    }
}

/// `BarbarianOutpostCourse.handle(player, node, option)`: always true.
pub fn barbarian_handle<H: Host + ?Sized>(h: &mut H, node: Target) -> Result<bool> {
    get_course(h, BARB_CLASS)?;
    match node.id() {
        2115 | 2116 => {
            if !h.barcrawl_finished()? || h.barcrawl_started()? {
                h.open_dialogue(BARB_GUARD)?;
            } else {
                h.autowalk_door(node.scenery()?)?;
            }
        }
        2282 => rope_swing(h, node.scenery()?)?,
        2294 => log_balance(h)?,
        2302 => ledge_balance(h)?,
        20211 => {
            if h.player_location()?[0] < node.location()?[0] {
                return Ok(true);
            }
            // `player.location` is read again for the destination.
            let at = h.player_location()?;
            climb(
                h,
                2,
                Some(animation(CLIMB_UP)),
                Some(transform(at, -1, 0, 1)),
                8.0,
                Some("You climb the netting..."),
                2,
            )?;
        }
        1948 => {
            let x = h.player_location()?[0];
            let wall = node.location()?;
            if x > wall[0] {
                h.message("You cannot climb from this side.")?;
                return Ok(true);
            }
            let flag = if wall == location(2536, 3553, 0) {
                4
            } else if wall == location(2539, 3553, 0) {
                5
            } else {
                6
            };
            h.api_message("You climb the low wall...")?;
            force_walk(
                h,
                flag,
                Some(transform(wall, -1, 0, 0)),
                Some(transform(wall, 1, 0, 0)),
                Some(animation(839)),
                10,
                13.5,
                None,
                None,
            )?;
        }
        455 => h.barcrawl_read()?,
        385..=387 => {
            h.api_message("The scorpion stings you!")?;
            h.manual_hit(3)?;
        }
        _ => {}
    }
    Ok(true)
}

/// `handleRopeSwing(player, object)`.
fn rope_swing<H: Host + ?Sized>(h: &mut H, object: Scenery) -> Result<()> {
    if h.player_location()?[1] < 3554 {
        return h.api_message("You cannot do that from here.");
    }
    if h.rope_delay()? > h.world_ticks()? {
        return h.api_message("The rope is being used.");
    }
    if has_failed(h, 1, 0.1)? {
        let hit = hit_amount(h)?;
        return fail(
            h,
            location(2549, 9951, 0),
            None,
            hit,
            Some("You slip and fall to the pit below."),
        );
    }
    let ticks = h.world_ticks()?;
    h.set_rope_delay(ticks.wrapping_add(2))?;
    h.scenery_animation(object, 497)?;
    let at = h.player_location()?;
    force_walk_delayed(
        h,
        0,
        Some(at),
        Some(location(2551, 3549, 0)),
        Some(animation(751)),
        50,
        22.0,
        Some("You skillfully swing across."),
        1,
    )?;
    Ok(())
}

/// `handleLogBalance(player, object)`.
fn log_balance<H: Host + ?Sized>(h: &mut H) -> Result<()> {
    let failed = has_failed(h, 1, 0.5)?;
    let end = if failed {
        location(2545, 3546, 0)
    } else {
        location(2541, 3546, 0)
    };
    h.api_message("You walk carefully across the slippery log...")?;
    walk(
        h,
        Walk {
            course_index: if failed { -1 } else { 1 },
            start: location(2551, 3546, 0),
            end,
            animation: Some(155),
            experience: if failed { 0.0 } else { 13.5 },
            message: (!failed).then(|| "...You make it safely to the other side.".into()),
            infinite_run: false,
        },
    )?;
    if failed {
        let at = h.player_location()?;
        walk(
            h,
            Walk {
                course_index: -1,
                start: at,
                end: location(2545, 3546, 0),
                animation: Some(155),
                experience: 0.0,
                message: None,
                infinite_run: false,
            },
        )?;
        h.submit_pulse(AgilityPulse::Swim { counter: 0 })?;
    }
    Ok(())
}

/// `handleLedgeBalance(player, object)`.
fn ledge_balance<H: Host + ?Sized>(h: &mut H) -> Result<()> {
    let failed = has_failed(h, 1, 0.3)?;
    let end = if failed {
        location(2534, 3547, 1)
    } else {
        location(2532, 3547, 1)
    };
    walk(
        h,
        Walk {
            course_index: if failed { -1 } else { 3 },
            start: location(2536, 3547, 1),
            end,
            animation: Some(157),
            experience: if failed { 0.0 } else { 22.0 },
            message: (!failed).then(|| "You skillfully edge across the gap.".into()),
            infinite_run: false,
        },
    )?;
    h.api_message("You put your foot on the ledge and try to edge across..")?;
    if failed {
        let hit = hit_amount(h)?;
        // `new Animation(760)`: priority MID.
        fail(
            h,
            location(2534, 3545, 0),
            Some((760, Priority::Mid)),
            hit,
            Some("You slip and fall to the pit below."),
        )?;
    }
    Ok(())
}

/// `BarbarianOutpostCourse.getDestination(node, n)`: the rope swing's tile.
pub fn barbarian_destination(n: Target) -> Option<Location> {
    match n {
        Target::Scenery(s) if s.id == 2282 => Some(location(2551, 3554, 0)),
        _ => None,
    }
}

/// `BarbarianOutpostCourse.configure()`.
pub fn barbarian_configure<H: Host + ?Sized>(h: &mut H) -> Result<()> {
    for (id, option) in BARB_SCENERY_OPTIONS {
        h.register_option(id, option)?;
    }
    h.register_item_option(BARCRAWL_CARD, "read")?;
    for id in SCORPIONS {
        h.register_npc_option(id, "pick-up")?;
    }
    h.define_guard_dialogue()
}

/// `WildernessCourse.handle(player, node, option)`: always true.
pub fn wild_handle<H: Host + ?Sized>(h: &mut H, object: Scenery) -> Result<bool> {
    get_course(h, WILD_CLASS)?;
    match object.id {
        2309 => {
            if h.player_location()?[1] > 3916 || h.level(AGILITY)? >= 52 {
                h.autowalk_door(object)?;
                if h.player_location()?[1] <= 3916 {
                    wild_entrance_obstacle(h, object)?;
                }
            } else {
                h.send_dialogue("You need an Agility level of at least 52 to enter.")?;
            }
        }
        2307 | 2308 => {
            h.autowalk_door(object)?;
            wild_entrance_obstacle(h, object)?;
        }
        2288 => {
            if object.location[1] == 3948 {
                h.api_message("You can't do that from here.")?;
                return Ok(true);
            }
            if h.level(AGILITY)? < 49 {
                h.send_dialogue("You need an Agility level of at least 49 to do this.")?;
                return Ok(true);
            }
            h.lock_for(10)?;
            h.submit_pulse(AgilityPulse::WildPipe { counter: 0 })?;
        }
        2283 => wild_rope_swing(h, object)?,
        37704 => {
            h.lock_for(50)?;
            let failed = has_failed(h, 1, 0.3)?;
            h.queue_stones(0, failed)?;
        }
        2297 => {
            let failed = has_failed(h, 1, 0.5)?;
            let end = if failed {
                location(2998, 3945, 0)
            } else {
                location(2994, 3945, 0)
            };
            h.api_message("You walk carefully across the slippery log...")?;
            let start = h.player_location()?;
            walk(
                h,
                Walk {
                    course_index: if failed { -1 } else { 3 },
                    start,
                    end,
                    animation: Some(155),
                    experience: if failed { 0.0 } else { 20.0 },
                    message: (!failed).then(|| "You skillfully edge across the gap.".into()),
                    infinite_run: false,
                },
            )?;
            if failed {
                h.submit_pulse(AgilityPulse::WildLogFail)?;
            }
        }
        2328 => {
            force_walk(
                h,
                4,
                Some(location(2994, 3937, 0)),
                Some(location(2994, 3933, 0)),
                Some(animation(740)),
                8,
                0.0,
                Some("You reach the top."),
                None,
            )?;
            h.submit_pulse(AgilityPulse::WildRockReset)?;
        }
        _ => {}
    }
    Ok(true)
}

/// `handleEntranceObstacle(player, object)`: the pulse draws its `fail`
/// when it is made.
fn wild_entrance_obstacle<H: Host + ?Sized>(h: &mut H, object: Scenery) -> Result<()> {
    let failed = has_failed(h, 1, 0.3)?;
    h.submit_pulse(AgilityPulse::WildEntrance {
        counter: 0,
        fail: failed,
        object_id: object.id,
    })
}

/// WildernessCourse's `handleRopeSwing(player, object)`.
fn wild_rope_swing<H: Host + ?Sized>(h: &mut H, object: Scenery) -> Result<()> {
    if h.player_location()?[1] < 3554 {
        return h.api_message("You cannot do that from here.");
    }
    if h.wild_rope_delay()? > h.world_ticks()? {
        return h.api_message("The rope is being used.");
    }
    if has_failed(h, 1, 0.1)? {
        let hit = hit_amount(h)?;
        return fail(
            h,
            location(3005, 10357, 0),
            None,
            hit,
            Some("You slip and fall to the pit below."),
        );
    }
    let ticks = h.world_ticks()?;
    h.set_wild_rope_delay(ticks.wrapping_add(2))?;
    h.scenery_animation(object, 497)?;
    let at = h.player_location()?;
    force_walk_delayed(
        h,
        1,
        Some(at),
        Some(location(3005, 3958, 0)),
        Some(animation(751)),
        50,
        20.0,
        Some("You skillfully swing across."),
        1,
    )?;
    Ok(())
}

/// The stepping stones' queued script at `stage`, with the `fail` it
/// captured: the script's answer.
pub fn wild_stones<H: Host + ?Sized>(h: &mut H, stage: i32, failed: bool) -> Result<bool> {
    let course_index = if stage == 5 { 2 } else { -1 };
    let start = h.player_location()?;
    let end = transform(h.player_location()?, -1, 0, 0);
    let xp = if stage == 5 { 20.0 } else { 0.0 };
    let message = (stage == 0).then_some("You carefully start crossing the stepping stones...");
    force_walk(
        h,
        course_index,
        Some(start),
        Some(end),
        Some(animation(741)),
        10,
        xp,
        message,
        None,
    )?;
    if stage == 2 && failed {
        let hit = (f64::from(h.lifepoints()?) * 0.26) as i32;
        fail(
            h,
            location(3001, 3963, 0),
            Some((771, Priority::Mid)),
            hit,
            Some("... You lose your footing and fall into the lava."),
        )?;
        return h.stop_executing();
    }
    if stage == 5 {
        let player = h.player();
        h.unlock(player)?;
        return h.stop_executing();
    }
    h.delay_script(2)
}

/// `WildernessCourse.getDestination(node, n)`.
pub fn wild_destination(n: Scenery) -> Option<Location> {
    match n.id {
        2283 => Some(location(3005, 3953, 0)),
        37704 => Some(location(3002, 3960, 0)),
        2297 => Some(location(3002, 3945, 0)),
        2328 => Some(transform(n.location, 0, 1, 0)),
        _ => None,
    }
}

/// `WildernessCourse.configure()`.
pub fn wild_configure<H: Host + ?Sized>(h: &mut H) -> Result<()> {
    for (id, option) in WILD_OPTIONS {
        h.register_option(id, option)?;
    }
    Ok(())
}

/// A logout listener's body.
pub fn logout<H: Host + ?Sized>(h: &mut H, action: &Logout) -> Result<()> {
    let at = match action {
        Logout::ForceWalk => transform(h.player_location()?, 0, 0, 0),
        Logout::Agility(start) => *start,
        Logout::Teleport(to) => return h.teleport(*to).map(drop),
    };
    h.set_location(at)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tables_are_the_pinned_lists() {
        assert_eq!(GNOME_OPTIONS.len(), 10);
        assert_eq!(TRAINERS[2], [2474, 3422, 1]);
        assert!(!AgilityCourse::gnome().is_completed());
    }
}
