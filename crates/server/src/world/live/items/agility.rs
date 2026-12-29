//! Agility in the live world (`world::agility`, whose library has the JVM
//! corpus `fixtures/agility`; this binding has none): GnomeStrongholdCourse
//! and BarbarianOutpostCourse as the option handlers of their obstacles'
//! scenery definitions, their `getDestination`, the five gnome trainers of
//! `configure`, the AgilityHandler pulses, the swim pulse and the
//! ForceMovement subclasses on the world pulser, the player's course
//! extension and the "forcewalk" and "agility" logout listeners.
//!
//! Joined: the location, the walking queue (`reset`, `addPath(x, y,
//! runDisabled)` and its size), the impact handler's disabled ticks and
//! manual hits, the ForceMove mask (`prepared_masks`), `updateRegion`, the
//! teleport location, the locks, the animator (animations, forced
//! animations, graphics and animation durations), the render animation and
//! appearance sync, the run energy, messages, the dynamic level and
//! lifepoints, experience, the face mask, NPC creation and force chat,
//! `Math.random`, the hurt audio, the scenery animation chunk flag
//! (`AnimateObjectUpdateFlag`) and the world ticks.
//!
//! AgilityHandler.walk's MovementPulse to the start tile (a player who is
//! not on it) is a movement of the canonical state toward that location
//! whose arrival runs `walk` again.
//!
//! BarcrawlManager (the Barbarian Outpost gates and the barcrawl card's
//! "read", an item definition option handler dispatched by super::super::items)
//! and the guard's dialogue (registered by `define_guard_dialogue`) are
//! super::super::barcrawl's. The scorpions' "pick-up" (an NPC definition
//! option handler) is not registered: those have no live dispatch.
//!
//! The first AgilityShortcut classes (`world::agility_shortcuts`: the
//! crumbling wall, the log balances, the fence jump, the Al Kharid pit,
//! the Zanaris squeeze and the strange floor) are option handlers of their
//! objects too: their ForceMovement runs on the world pulser (`ForceMovement`
//! as its own pulse, stopped by its own `stop`), their anonymous pulses too,
//! `sendDialogue` opens the interpreter's one-line dialogue and the diary
//! calls read and change the player's diaries.
//!
//! AgilityPyramidCourse (`world::agility_pyramid`) is a course of the same
//! scan: its zone is registered with the others, the walking host asks
//! [`PyramidTraps`] for the zone's `move`, its moving blocks are the
//! spawned NPCs 3124 and 3125, and the ground drop of a full inventory's
//! golden pyramid is refused by name.
use super::{
    super::host::Live,
    P,
    woodcutting::{Bound, bind},
};
use crate::{
    definitions::{item::Shared, option_handler},
    pulses,
    world::{
        action_locks,
        agility::{
            self as ag, AgilityMovement, AgilityPulse, CourseHandle, Error, Host, Logout, Result,
            Scenery,
        },
        agility_brimhaven::{self as br, BrimHost, BrimPulse, Placed},
        agility_grapples as gr,
        agility_pyramid::{
            self as py, BlockHandle, MovingBlock, Object, PyramidHost, PyramidPulse, Trap,
        },
        agility_shortcuts::{self as sc, Shortcut, ShortcutHost, ShortcutPulse},
        animation::{Animation, Priority as AnimPriority},
        chunk_sync::{self, Buffer, Flag},
        combat_pulse::{self as cp, impact},
        combat_swing,
        doors::{self, Location},
        force_movement::{self as fm, AnimationHandle, ForceMoveCtx, Node, Priority, Statics},
        ground_manager as gm,
        player_managers::diary,
    },
};
use std::collections::{BTreeMap, HashMap};

pub mod ancient_cavern;
pub mod brimhaven_dungeon;
pub mod canoe;
pub mod werewolf;
pub mod yanille_dungeon;

/// The anonymous classes' names (`getClass().getName()`), for the pulse
/// runner's metrics.
const HANDLER: &str = "content.global.skill.agility.AgilityHandler";
/// RopeSwing's id among this world's UseWithHandlers
/// (`super::milking::use_handler_handle`).
pub const ROPE_SWING_HANDLER: usize = 27;
/// SteppingStoneShortcut's queued lambda.
const STEPPING_LAMBDA: &str =
    "content.global.skill.agility.shortcuts.SteppingStoneShortcut$handle$1";
/// The stepping stones' queued lambda.
const WILD_STONES_LAMBDA: &str =
    "content.global.skill.agility.WildernessCourse$handleSteppingStones$1";

/// The course object on its obstacles' scenery definitions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CoursePlugin {
    /// GnomeStrongholdCourse.
    Gnome,
    /// BarbarianOutpostCourse.
    Barbarian,
    /// WildernessCourse.
    Wilderness,
    /// AgilityPyramidCourse.
    Pyramid,
    /// BrimhavenCourse.
    Brimhaven,
    /// One AgilityShortcut object.
    Shortcut(Shortcut),
}
impl option_handler::NativeOptionHandler for CoursePlugin {}
impl CoursePlugin {
    pub fn class(self) -> &'static str {
        match self {
            Self::Gnome => ag::GNOME_CLASS,
            Self::Barbarian => ag::BARB_CLASS,
            Self::Wilderness => ag::WILD_CLASS,
            Self::Pyramid => py::PYRAMID_CLASS,
            Self::Brimhaven => br::COURSE_CLASS,
            Self::Shortcut(s) => s.class(),
        }
    }
}

/// Keys of the scenery animation chunk flags start here (above the
/// projectiles').
const ANIMATION_BASE: usize = 1 << 41;

/// What a submitted world pulse of this binding is.
#[derive(Clone)]
enum Kept {
    Pulse(AgilityPulse),
    Movement(AgilityMovement),
    /// A shortcut's `ForceMovement.run`: the movement is its own pulse.
    Plain(fm::Handle),
    /// A shortcut's anonymous Pulse.
    Shortcut(ShortcutPulse),
    /// `Entity.animate(animation, delay)`'s Pulse.
    Animate(AnimationHandle),
    /// One of the pyramid's anonymous Pulses.
    Pyramid(PyramidPulse),
    /// `ClimbActionHandler.climb`'s `Pulse(1)`: the destination.
    Climb(Option<fm::Location>),
    /// One of the Brimhaven arena's anonymous Pulses (the arena's own
    /// pulse has no player: its owner is `usize::MAX`).
    Brim(BrimPulse),
    /// One of BrimhavenUtils' anonymous Pulses (the Brimhaven Dungeon).
    Dungeon(crate::world::brimhaven_dungeon::DungeonPulse),
    /// CanoeListener's shaping pulse or ride (canoe).
    Canoe(crate::world::canoe::CanoePulse),
    /// One of AncientCavern's anonymous Pulses (ancient_cavern); the
    /// skeleton's has no player (its owner is `usize::MAX`).
    Cavern(ancient_cavern::CavernPulse),
}

/// BrimhavenArena's state the walking queue reads: whether the zone is
/// configured, `LOCATION_TRAPS` and `sawBladeActive`.
#[derive(Default)]
pub struct BrimTraps {
    pub configured: bool,
    pub saw: bool,
    pub traps: HashMap<fm::Location, br::Trap>,
}
impl BrimTraps {
    /// In the zone's region (`registerRegion(11157)`: any plane).
    pub fn inside(&self, [x, y, _]: &fm::Location) -> bool {
        self.configured && ((x >> 6) << 8 | (y >> 6)) == br::REGION
    }
}

/// BrimhavenArena as a MapZone of the live world.
pub struct BrimZone;
impl BrimZone {
    fn run<T>(
        host: &mut Live,
        entity: &crate::world::player_walk::NodeHandle,
        f: impl FnOnce(&mut Agile<'_>) -> Result<T>,
    ) -> crate::world::zones::Result<Option<T>> {
        if !host.inner.players.contains_key(&entity.node) {
            return Ok(None);
        }
        let p = P(entity.clone());
        let mut h = Agile::new(host, Some(p.clone()));
        let result = f(&mut h);
        host.inner.drain(&p);
        result
            .map(Some)
            .map_err(|e| crate::world::zones::Error::Binding(format!("{e:?}")))
    }
}
impl crate::world::zones::Behavior<Live> for BrimZone {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn enter(
        &self,
        _: &crate::world::zones::Zone<Live>,
        host: &mut Live,
        entity: &crate::world::player_walk::NodeHandle,
    ) -> crate::world::zones::Result<bool> {
        // `super.enter(entity)` of an NPC: true (no follower restriction).
        Ok(Self::run(host, entity, |h| br::arena_enter(h))?.unwrap_or(true))
    }
    fn leave(
        &self,
        _: &crate::world::zones::Zone<Live>,
        host: &mut Live,
        entity: &crate::world::player_walk::NodeHandle,
        logout: bool,
    ) -> crate::world::zones::Result<bool> {
        Ok(Self::run(host, entity, |h| br::arena_leave(h, logout))?.unwrap_or(true))
    }
    fn location_update(
        &self,
        _: &crate::world::zones::Zone<Live>,
        host: &mut Live,
        entity: &crate::world::player_walk::NodeHandle,
        _: Option<&Location>,
    ) -> crate::world::zones::Result<()> {
        Self::run(host, entity, |h| br::arena_location_update(h)).map(|_| ())
    }
}

/// AgilityTicketInterface on component 6.
pub struct TicketPlugin;
impl crate::world::component_objects::NativeObject for TicketPlugin {}

/// One of BrimhavenListeners' `on` handlers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BrimListener {
    /// The arena's exit ladder (3618, "climb-up").
    ExitLadder,
    /// The entrance ladder (3617, "climb-down").
    EntranceLadder,
    /// Cap'n Izzy No-Beard (437) "talk-to".
    IzzyTalk,
    /// Cap'n Izzy No-Beard (437) "pay".
    IzzyPay,
    /// Pirate Jackie the Fruit (1055) "talk-to".
    JackieTalk,
    /// Pirate Jackie the Fruit (1055) "trade".
    JackieTrade,
    /// The restaurant's rear door (1591, "open").
    RearDoor,
    /// Lubufu's karambwan fishing spot (NPC 1178, "fish").
    KarambwanSpot,
}
impl crate::world::component_objects::NativeObject for BrimListener {}

/// BrimhavenListeners' class.
pub const BRIM_LISTENERS: &str = "content.region.karamja.brimhaven.handlers.BrimhavenListeners";

/// AgilityPyramidZone's state the walking queue reads: whether the zone is
/// configured and LOCATION_TRAPS' moving block entries (the rolling blocks'
/// are `agility_pyramid::BLOCK_SETS`).
#[derive(Default)]
pub struct PyramidTraps {
    pub configured: bool,
    pub moving: HashMap<fm::Location, BlockHandle>,
}
impl PyramidTraps {
    /// Inside one of the zone's borders (`ZoneBorders(swX, swY, neX, neY)`:
    /// any plane).
    pub fn inside(&self, [x, y, _]: &fm::Location) -> bool {
        self.configured
            && py::ZONE_BORDERS
                .iter()
                .any(|[a, b, c, d]| (*a..=*c).contains(x) && (*b..=*d).contains(y))
    }
}

/// AgilityPyramidZone as a MapZone of the live world.
pub struct PyramidZone;
impl crate::world::zones::Behavior<Live> for PyramidZone {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn enter(
        &self,
        _: &crate::world::zones::Zone<Live>,
        host: &mut Live,
        entity: &crate::world::player_walk::NodeHandle,
    ) -> crate::world::zones::Result<bool> {
        // MapZone.enter of an NPC: no restriction here, true.
        if !host.inner.players.contains_key(&entity.node) {
            return Ok(true);
        }
        let p = P(entity.clone());
        let mut h = Agile::new(host, Some(p.clone()));
        let result = py::zone_enter(&mut h);
        host.inner.drain(&p);
        result.map_err(|e| crate::world::zones::Error::Binding(format!("{e:?}")))
    }
}

/// The state of agility in this world.
#[derive(Default)]
pub struct AgilityWorld {
    /// The GnomeStrongholdCourse plugin (`this` of `newInstance`).
    pub plugin: Option<option_handler::Handle>,
    /// The BarbarianOutpostCourse plugin.
    pub barbarian: Option<option_handler::Handle>,
    /// The WildernessCourse plugin.
    pub wilderness: Option<option_handler::Handle>,
    /// BarbarianOutpostCourse's companion `ropeDelay`.
    rope_delay: i32,
    /// WildernessCourse's companion `ropeDelay`.
    wild_rope_delay: i32,
    /// The TunnelShortcut objects' `offset` fields.
    tunnel_offsets: [i32; 3],
    /// The scenery animations flagged on chunks this tick
    /// (`AnimateObjectUpdateFlag`): the object's location, type and
    /// rotation and the animation id.
    animated: HashMap<usize, (crate::world::command_packets::AnimatedObject, i32)>,
    next_animated: usize,
    /// `TRAINERS`: the gnome trainers' NPC nodes.
    trainers: [Option<usize>; 5],
    /// `USED_PIPES`.
    used_pipes: [i32; 2],
    /// ForceMovement's `WALK_ANIMATION`.
    statics: Option<Statics>,
    /// The shortcuts' static animations.
    shortcut_statics: Option<sc::Statics>,
    /// The shortcut objects made by the classes' `newInstance`.
    shortcuts: Vec<(Shortcut, option_handler::Handle)>,
    /// `player.getExtension(AgilityCourse.class)`, by player.
    courses: BTreeMap<usize, CourseHandle>,
    /// `player.logoutListeners` of this content, by player and key.
    logout: BTreeMap<usize, BTreeMap<String, Logout>>,
    /// The world pulses with their player.
    pulses: Vec<(pulses::Handle, usize, Kept)>,
    /// The AgilityPyramidCourse plugin.
    pub pyramid: Option<option_handler::Handle>,
    /// AgilityPyramidZone, once configured.
    pyramid_zone: Option<crate::world::zones::Zone<Live>>,
    /// The moving block NPCs by node.
    pub blocks: BTreeMap<usize, BlockHandle>,
    /// StileShortcut's and the grapples' listener objects.
    listeners: Vec<gr::Instance>,
    /// The body of the forceMove script queued last (a callback is set on
    /// it after the queue).
    last_force_move: Option<Shared<ForceMove>>,
    /// The scenery the grapples' `getScenery` answered, by id and location.
    listener_objects: HashMap<(i32, fm::Location), doors::Handle>,
    /// The BrimhavenCourse plugin.
    pub brimhaven: Option<option_handler::Handle>,
    /// BrimhavenArena, once configured.
    brim_zone: Option<crate::world::zones::Zone<Live>>,
    /// BrimhavenArena.DISPENSERS.
    dispensers: [Option<fm::Location>; 24],
}

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}
fn pfail(e: impl std::fmt::Debug) -> pulses::Error {
    pulses::Error::Binding(format!("{e:?}"))
}
fn unbound<T>(what: &str) -> Result<T> {
    Err(Error::Binding(format!(
        "not ported in the live world: {what}"
    )))
}
fn loc([x, y, z]: [i32; 3]) -> Location {
    Location::new(x, y, z)
}
fn priority(p: Priority) -> AnimPriority {
    match p {
        Priority::Low => AnimPriority::Low,
        Priority::Mid => AnimPriority::Mid,
        Priority::High => AnimPriority::High,
        Priority::VeryHigh => AnimPriority::VeryHigh,
    }
}

/// `agility::Host` over the live world, for one player (none while the
/// course is configured, which asks for no player).
struct Agile<'a> {
    live: &'a mut Live,
    p: Option<P>,
    /// The plugin `configure` registers.
    plugin: Option<option_handler::Handle>,
    /// The scenery node of `handle`.
    object: Option<doors::Handle>,
    /// The scene objects `RegionManager.getObject` answered.
    region_objects: Vec<doors::Handle>,
    /// The Brimhaven objects `RegionManager.getObject` answered, by
    /// location.
    placed: HashMap<fm::Location, doors::Handle>,
    /// The zone `configure` builds (BrimhavenArena's).
    zone: Option<crate::world::zones::Zone<Live>>,
}
impl<'a> Agile<'a> {
    fn new(live: &'a mut Live, p: Option<P>) -> Self {
        Self {
            live,
            p,
            plugin: None,
            object: None,
            region_objects: Vec::new(),
            placed: HashMap::new(),
            zone: None,
        }
    }
    fn p(&self) -> Result<P> {
        self.p
            .clone()
            .ok_or_else(|| Error::Binding("an agility call without a player".into()))
    }
    fn player_of(&self, node: Node) -> pulses::Result<P> {
        match &self.p {
            Some(p) if p.node() == node => Ok(p.clone()),
            _ => Err(pulses::Error::Binding(format!(
                "an agility movement of node {node}, not its player"
            ))),
        }
    }
    fn trainer(&self, index: usize) -> Result<usize> {
        self.live.round.agility.trainers[index].ok_or(Error::Null)
    }
}

impl fm::Host for Agile<'_> {
    fn is_player(&self, entity: Node) -> bool {
        self.live.inner.players.contains_key(&entity)
    }
    fn location(&mut self, entity: Node) -> pulses::Result<Option<fm::Location>> {
        Ok(self
            .live
            .inner
            .state
            .node_location(entity)
            .map_err(pfail)?
            .map(|l| l.coordinates()))
    }
    fn animate(
        &mut self,
        entity: Node,
        animation: Option<&AnimationHandle>,
    ) -> pulses::Result<bool> {
        let p = self.player_of(entity)?;
        let animation = animation.ok_or(pulses::Error::Null)?.read().clone();
        // The animation object's id and priority as they are now (`run`
        // raises the priority of the callers' objects).
        let animation = Animation::with(animation.id, 0, Some(priority(animation.priority)));
        let animator = self.live.inner.canonical(&p).animator.clone();
        animator
            .animate(&mut self.live.walk.animations, Some(animation), None)
            .map_err(pfail)
    }
    fn set_disabled_ticks(&mut self, entity: Node, ticks: i32) -> pulses::Result<()> {
        let p = self.player_of(entity)?;
        impact::set_disabled_ticks(self.live, &p, ticks).map_err(pfail)
    }
    fn register_force_move(&mut self, entity: Node, context: ForceMoveCtx) -> pulses::Result<bool> {
        let p = self.player_of(entity)?;
        self.live
            .inner
            .canonical(&p)
            .player
            .masks()
            .force_move(context)
            .map_err(pfail)
    }
    fn update_region(
        &mut self,
        entity: Node,
        _start: fm::Location,
        destination: fm::Location,
        forced: bool,
    ) -> pulses::Result<bool> {
        // WalkingQueue.updateRegion(prevLocation, location, move): the
        // scene graph is flagged when the location is four chunks from the
        // last scene graph; `move` is false here, so nothing moves.
        if forced {
            return Err(pulses::Error::Binding(
                "WalkingQueue.updateRegion with move".into(),
            ));
        }
        let actor = self.live.inner.state.actor(entity).map_err(pfail)?;
        let mut state = actor.queue.state.write();
        if !state.entity.player {
            return Err(pulses::Error::Binding(
                "WalkingQueue.updateRegion of an NPC".into(),
            ));
        }
        let l = state
            .entity
            .last_scene
            .as_ref()
            .map(|l| l.coordinates())
            .unwrap_or(destination);
        let c = destination;
        if ((l[0] >> 3).wrapping_sub(c[0] >> 3)).wrapping_abs() >= 4
            || ((l[1] >> 3).wrapping_sub(c[1] >> 3)).wrapping_abs() >= 4
        {
            state.entity.update_scene = true;
        }
        Ok(false)
    }
    fn set_teleport_location(
        &mut self,
        entity: Node,
        location: Option<fm::Location>,
    ) -> pulses::Result<()> {
        // `getProperties().setTeleportLocation(location)`.
        let actor = self.live.inner.state.actor(entity).map_err(pfail)?;
        actor.queue.state.write().entity.teleport_location = location.map(loc);
        Ok(())
    }
    fn lock(&mut self, entity: Node) -> pulses::Result<()> {
        let p = self.player_of(entity)?;
        let state = &mut self.live.inner.state;
        let locks = state.locks(&p.0).map_err(pfail)?;
        locks
            .lock_forever(state, &mut action_locks::Clock)
            .map_err(pfail)
    }
    fn unlock(&mut self, entity: Node) -> pulses::Result<()> {
        let p = self.player_of(entity)?;
        self.live.inner.state.locks(&p.0).map_err(pfail)?.unlock();
        Ok(())
    }
    fn submit(&mut self, movement: &fm::Handle) -> pulses::Result<()> {
        // ForceMovement.run() of a shortcut: `GameWorld.getPulser().submit(fm)`.
        let p = self.p().map_err(pfail)?;
        let handle = movement.read().pulse.clone();
        handle.write().class_name = "core.game.node.entity.impl.ForceMovement".into();
        self.live
            .driver
            .pulser()
            .submit(Some(handle.clone()))
            .map_err(pfail)?;
        let kept = &mut self.live.round.agility.pulses;
        kept.push((handle, p.node(), Kept::Plain(movement.clone())));
        Ok(())
    }
    fn node_active(&mut self, node: Node) -> pulses::Result<bool> {
        Ok(self
            .live
            .inner
            .players
            .get(&node)
            .is_some_and(|slot| slot.active))
    }
    fn exception(&mut self, error: &pulses::Error) -> pulses::Result<()> {
        Err(pulses::Error::Binding(format!(
            "an agility movement failed: {error:?}"
        )))
    }
}

impl Host for Agile<'_> {
    fn player(&self) -> Node {
        // Only `configure` runs without a player, and it asks for none.
        self.p.as_ref().map_or(usize::MAX, P::node)
    }
    fn player_location(&mut self) -> Result<fm::Location> {
        let p = self.p()?;
        self.live
            .inner
            .state
            .node_location(p.node())
            .map_err(fail)?
            .map(|l| l.coordinates())
            .ok_or(Error::Null)
    }
    fn level(&mut self, skill: i32) -> Result<i32> {
        let p = self.p()?;
        combat_swing::Host::level(self.live, &p, skill).map_err(fail)
    }
    fn lifepoints(&mut self) -> Result<i32> {
        let p = self.p()?;
        combat_swing::Host::lifepoints(self.live, &p).map_err(fail)
    }
    fn random(&mut self) -> Result<f64> {
        // Math.random().
        Ok(self.live.inner.generators.math_random())
    }
    fn message(&mut self, message: &str) -> Result<()> {
        let p = self.p()?;
        self.live.inner.message(&p, message).map_err(fail)
    }
    fn api_message(&mut self, message: &str) -> Result<()> {
        let p = self.p()?;
        self.live.inner.message(&p, message).map_err(fail)
    }
    fn add_experience(&mut self, skill: i32, xp: f64) -> Result<()> {
        let p = self.p()?;
        let added = cp::Host::add_experience(self.live, &p, skill, xp, true);
        self.live.inner.drain(&p);
        added.map_err(fail)
    }
    fn impact(&mut self, hit: i32) -> Result<()> {
        // ContentAPI.impact: `manualHit(entity, amount, type)`, then
        // `playHurtAudio(entity)`.
        self.manual_hit(hit)?;
        let p = self.p()?;
        self.live.content_hurt_audio(&p, 0);
        Ok(())
    }
    fn force_animate(&mut self, id: i32, priority: Priority) -> Result<()> {
        // ContentAPI.animate(entity, anim, forced = true):
        // `animator.forceAnimation(anim)`.
        let p = self.p()?;
        let animation = Animation::with(id, 0, Some(self::priority(priority)));
        let animator = self.live.inner.canonical(&p).animator.clone();
        animator
            .force_animation(&mut self.live.walk.animations, Some(animation))
            .map(|_| ())
            .map_err(fail)
    }
    fn animation_duration(&mut self, id: i32) -> Result<i32> {
        Ok(Animation::new(id).duration(&mut self.live.walk.animations))
    }
    fn teleport(&mut self, dest: fm::Location) -> Result<bool> {
        // ContentAPI.teleport(entity, loc, INSTANT):
        // `entity.properties.teleportLocation = loc`, true.
        let p = self.p()?;
        fm::Host::set_teleport_location(self, p.node(), Some(dest)).map_err(Error::from)?;
        Ok(true)
    }
    fn lock_for(&mut self, ticks: i32) -> Result<()> {
        let p = self.p()?;
        let state = &mut self.live.inner.state;
        let locks = state.locks(&p.0).map_err(fail)?;
        locks
            .lock(ticks, state, &mut action_locks::Clock)
            .map_err(fail)
    }
    fn logout_put(&mut self, key: &str, action: Logout) -> Result<()> {
        let p = self.p()?;
        let listeners = self.live.round.agility.logout.entry(p.node()).or_default();
        listeners.insert(key.into(), action);
        Ok(())
    }
    fn logout_remove(&mut self, key: &str) -> Result<()> {
        let p = self.p()?;
        let all = &mut self.live.round.agility.logout;
        if let Some(listeners) = all.get_mut(&p.node()) {
            listeners.remove(key);
            if listeners.is_empty() {
                all.remove(&p.node());
            }
        }
        Ok(())
    }
    fn submit_pulse(&mut self, pulse: AgilityPulse) -> Result<()> {
        let p = self.p()?;
        // The anonymous Pulse's constructor: `Pulse(delay, player)`, or
        // `Pulse(delay)` (climb's, which checks no node).
        let (delay, checks, class) = match &pulse {
            AgilityPulse::Fail { delay, .. } => (*delay, true, "$2"),
            AgilityPulse::Delayed { delay, .. } => (*delay, true, "$5"),
            AgilityPulse::Climb { delay, .. } => (*delay, false, "$6"),
            AgilityPulse::Walk { delay, .. } => (*delay, true, "$8"),
            // BarbarianOutpostCourse.getSwimPulse: `Pulse(1, player)`.
            AgilityPulse::Swim { .. } => (1, true, "$swim"),
            AgilityPulse::WildEntrance { .. } => (1, true, "$handleEntranceObstacle$1"),
            AgilityPulse::WildPipe { .. } => (1, true, "$handlePipe$1"),
            AgilityPulse::WildLogFail => (5, true, "$handleLogBalance$1"),
            AgilityPulse::WildRockReset => (4, true, "$handleRockClimb$1"),
            AgilityPulse::Approach { .. } => {
                return unbound("AgilityHandler.walk's MovementPulse as a world pulse");
            }
        };
        let name = if class == "$swim" {
            format!("{}$getSwimPulse$1", ag::BARB_CLASS)
        } else if class.starts_with("$handle") {
            format!("{}{class}", ag::WILD_CLASS)
        } else {
            format!("{HANDLER}{class}")
        };
        let handle = Shared::new(pulses::Pulse::new(
            delay,
            checks.then(|| Shared::new(vec![Some(p.node())])),
            pulses::Class::Other,
            name,
        ));
        self.live
            .driver
            .pulser()
            .submit(Some(handle.clone()))
            .map_err(fail)?;
        let kept = &mut self.live.round.agility.pulses;
        kept.push((handle, p.node(), Kept::Pulse(pulse)));
        Ok(())
    }
    fn submit_movement(&mut self, movement: AgilityMovement) -> Result<()> {
        let p = self.p()?;
        let handle = movement.fm.read().pulse.clone();
        let class = match movement.after {
            ag::After::FailWalk { .. } => "$1",
            ag::After::ForceWalk { delayed: false, .. } => "$3",
            ag::After::ForceWalk { delayed: true, .. } => "$4",
        };
        handle.write().class_name = format!("{HANDLER}{class}");
        self.live
            .driver
            .pulser()
            .submit(Some(handle.clone()))
            .map_err(fail)?;
        let kept = &mut self.live.round.agility.pulses;
        kept.push((handle, p.node(), Kept::Movement(movement)));
        Ok(())
    }
    fn run_approach(&mut self, pulse: AgilityPulse) -> Result<()> {
        // `pulseManager.run(new MovementPulse(player, start) { ... },
        // STANDARD)`: a movement to the start tile whose arrival runs the
        // body (`walk` again) with the whole world.
        let p = self.p()?;
        let AgilityPulse::Approach { walk } = &pulse else {
            return Err(Error::Binding("an approach that is not walk's".into()));
        };
        let option = Shared::new(crate::world::interaction::OptionData::new(None, -1));
        let approaches = &mut self.live.walk.approaches;
        approaches.arrivals.retain(|a| a.player != p.node());
        approaches
            .arrivals
            .push(super::super::round::PendingArrival {
                option: option.clone(),
                player: p.node(),
                pending: super::super::round::Pending::Agility(pulse.clone()),
                lease: None,
            });
        let approach = crate::world::interaction::Approach {
            player: p.node(),
            target: None,
            option: Some(option),
            kind: crate::world::interaction::ApproachKind::Option,
        };
        let start = loc(walk.start);
        let node = p.node();
        let motion = self
            .live
            .with_walk(|world| world.location_motion(approach, start))
            .map_err(fail)?;
        motion.base().write().class_name = format!("{HANDLER}$7");
        self.live
            .with_walk(|world| world.run_motion(node, motion))
            .map_err(fail)
    }
    fn walking_reset(&mut self) -> Result<()> {
        let p = self.p()?;
        let node = p.node();
        self.live
            .with_walk(|world| crate::world::movement::Context::walk_reset(world, None, node, None))
            .map_err(fail)
    }
    fn walking_add_path(&mut self, x: i32, y: i32, run_disabled: bool) -> Result<()> {
        let p = self.p()?;
        let node = p.node();
        self.live
            .with_walk(|world| world.queue_add_run(node, x, y, run_disabled))
            .map_err(fail)
    }
    fn walking_size(&mut self) -> Result<i32> {
        let p = self.p()?;
        let actor = self.live.inner.state.actor(p.node()).map_err(fail)?;
        Ok(actor.queue.points().read().len() as i32)
    }
    fn set_render(&mut self, animation: Option<i32>) -> Result<()> {
        let p = self.p()?;
        let set = match animation {
            Some(id) => super::super::appearance::set_render(&self.live.inner, &p, id),
            None => super::super::appearance::set_animations(&self.live.inner, &p),
        };
        self.live.inner.drain(&p);
        set.map_err(fail)
    }
    fn appearance_sync(&mut self) -> Result<()> {
        let p = self.p()?;
        let synced = super::super::appearance::sync(&self.live.inner, &p);
        self.live.inner.drain(&p);
        synced.map_err(fail)
    }
    fn set_run_energy(&mut self, energy: f64) -> Result<()> {
        // Settings.setRunEnergy: the field only. The walking queue keeps
        // this world's copy of it.
        let p = self.p()?;
        let actor = self.live.inner.state.actor(p.node()).map_err(fail)?;
        actor.queue.state.write().entity.energy = energy;
        let settings = self.live.inner.canonical(&p).player.settings();
        settings.fields.write().run_energy = energy;
        Ok(())
    }
    fn course(&mut self) -> Result<Option<CourseHandle>> {
        let p = self.p()?;
        Ok(self.live.round.agility.courses.get(&p.node()).cloned())
    }
    fn set_course(&mut self, course: CourseHandle) -> Result<()> {
        let p = self.p()?;
        self.live.round.agility.courses.insert(p.node(), course);
        Ok(())
    }
    fn trainer_chat(&mut self, index: usize, text: &str) -> Result<()> {
        let npc = self.trainer(index)?;
        self.live.npc_chat(npc, text.into()).map_err(fail)?;
        Ok(())
    }
    fn face_location(&mut self, [x, y, z]: fm::Location) -> Result<()> {
        let p = self.p()?;
        self.live
            .inner
            .canonical(&p)
            .player
            .masks()
            .face_location(Some(Location::new(x, y, z)))
            .map_err(fail)?;
        Ok(())
    }
    fn world_ticks(&mut self) -> Result<i32> {
        Ok(self.live.inner.ticks)
    }
    fn used_pipe(&mut self, index: usize) -> Result<i32> {
        self.live
            .round
            .agility
            .used_pipes
            .get(index)
            .copied()
            .ok_or(Error::Index)
    }
    fn set_used_pipe(&mut self, index: usize, value: i32) -> Result<()> {
        let pipes = &mut self.live.round.agility.used_pipes;
        *pipes.get_mut(index).ok_or(Error::Index)? = value;
        Ok(())
    }
    fn statics(&self) -> Statics {
        self.live
            .round
            .agility
            .statics
            .clone()
            .expect("the statics are made when the course is installed")
    }
    fn create_trainer(&mut self, index: usize, id: i32, at: fm::Location) -> Result<()> {
        let npc = self
            .live
            .npc_construct(id, Some(loc(at)), None)
            .map_err(fail)?;
        self.live.round.agility.trainers[index] = Some(npc.node);
        Ok(())
    }
    fn trainer_init(&mut self, index: usize) -> Result<()> {
        let npc = self.trainer(index)?;
        self.live.npc_init(npc).map_err(fail)
    }
    fn trainer_walk_radius(&mut self, index: usize, radius: i32) -> Result<()> {
        let npc = self.trainer(index)?;
        let row = self.live.inner.npcs.rows.get(&npc).ok_or(Error::Null)?;
        row.brain.fields.write().radius = radius;
        Ok(())
    }
    fn register_option(&mut self, id: i32, option: &str) -> Result<()> {
        let plugin = self
            .plugin
            .clone()
            .ok_or_else(|| Error::Binding("the course is not installed".into()))?;
        let definition = self.live.walk.scene.definitions.for_id(id);
        let handlers = definition.read().handlers.clone();
        handlers.write().insert(
            format!("option:{option}"),
            crate::definitions::property::Property::OptionHandler(plugin),
        );
        Ok(())
    }
    fn set_location(&mut self, at: fm::Location) -> Result<()> {
        let p = self.p()?;
        let node = p.node();
        let slot = self.live.inner.players.get_mut(&node).ok_or(Error::Null)?;
        super::super::walk::place(&self.live.inner.state, node, slot, &loc(at)).map_err(fail)
    }
    fn teleport_location(&mut self, at: fm::Location) -> Result<()> {
        let p = self.p()?;
        fm::Host::set_teleport_location(self, p.node(), Some(at)).map_err(Error::from)
    }
    fn player_animate(&mut self, id: i32) -> Result<()> {
        // player.animate(Animation.create(id)).
        let p = self.p()?;
        self.live
            .entity_visualize(&p, Some(Animation::new(id)), None)
            .map_err(fail)
    }
    fn graphics(&mut self, id: i32) -> Result<()> {
        // player.graphics(Graphics.create(id)).
        let p = self.p()?;
        let graphics = crate::world::animation::Graphics::new(id, 0, 0);
        self.live
            .entity_visualize(&p, None, Some(graphics))
            .map_err(fail)
    }
    fn manual_hit(&mut self, hit: i32) -> Result<()> {
        let p = self.p()?;
        let kind = Some(cp::HitsplatType::Normal);
        impact::manual_hit(self.live, &p, Some(&p), hit, kind)
            .map(|_| ())
            .map_err(fail)
    }
    fn scenery_animation(&mut self, object: Scenery, id: i32) -> Result<()> {
        // sendSceneryAnimation(object, animation, global = true): a copy of
        // the animation with the object set, flagged on the object's chunk
        // as an AnimateObjectUpdateFlag.
        let handle = match self.object.clone().filter(|o| o.read().id == object.id) {
            Some(handle) => handle,
            // A Brimhaven object `RegionManager.getObject` answered, or the
            // course's object kept by a later pulse: the scene's object
            // there.
            None => {
                let found = match self.placed.get(&object.location) {
                    Some(o) => Some(o.clone()),
                    None => {
                        let walk = &mut self.live.walk;
                        walk.scene
                            .context(&mut walk.maps)
                            .object(loc(object.location), -1, -1)
                            .map_err(fail)?
                    }
                };
                found
                    .filter(|o| o.read().id == object.id)
                    .ok_or_else(|| Error::Binding("a scenery animation of another object".into()))?
            }
        };
        let animated = {
            let o = handle.read();
            crate::world::command_packets::AnimatedObject {
                location: o.location.coordinates(),
                kind: o.shape,
                rotation: o.rotation,
            }
        };
        self.live
            .flag_scenery_animation(animated, id)
            .map_err(Error::Binding)
    }
    // BarcrawlManager (super::super::barcrawl): getInstance's manager.
    fn barcrawl_finished(&mut self) -> Result<bool> {
        let p = self.p()?;
        Ok(self.live.barcrawl_manager(&p).is_finished())
    }
    fn barcrawl_started(&mut self) -> Result<bool> {
        let p = self.p()?;
        Ok(self.live.barcrawl_manager(&p).started)
    }
    fn barcrawl_read(&mut self) -> Result<()> {
        let p = self.p()?;
        self.live
            .barcrawl_read(&p)
            .map_err(|e| Error::Binding(format!("BarcrawlManager.read: {e:?}")))
    }
    fn open_dialogue(&mut self, id: i32) -> Result<()> {
        // player.getDialogueInterpreter().open(384): BarbarianGuardDialogue.
        let p = self.p()?;
        let interpreter = self.live.interpreter_of(&p);
        interpreter
            .open(self.live, id, &[])
            .map(|_| ())
            .map_err(|e| Error::Binding(format!("DialogueInterpreter.open({id}): {e:?}")))
    }
    fn autowalk_door(&mut self, door: Scenery) -> Result<()> {
        // ContentAPI handleAutowalkDoor(player, door): DoorActionHandler's
        // end location, then the walk-through (super::doors); the answer is
        // not read. The door is the option's node or an object
        // `RegionManager.getObject` answered.
        let p = self.p()?;
        let same = |o: &doors::Handle| {
            let o = o.read();
            o.id == door.id && o.location.coordinates() == door.location
        };
        let handle = self
            .object
            .iter()
            .chain(self.region_objects.iter())
            .find(|o| same(o))
            .cloned()
            .ok_or_else(|| Error::Binding("an autowalk door that is not a scene object".into()))?;
        let mut opener = super::doors::Opener { live: self.live };
        let end = doors::end_location(&mut opener, p.node(), &handle).map_err(fail)?;
        doors::autowalk(&mut opener, p.node(), &handle, end)
            .map(|_| ())
            .map_err(fail)
    }
    fn rope_delay(&mut self) -> Result<i32> {
        Ok(self.live.round.agility.rope_delay)
    }
    fn set_rope_delay(&mut self, value: i32) -> Result<()> {
        self.live.round.agility.rope_delay = value;
        Ok(())
    }
    fn register_item_option(&mut self, id: i32, option: &str) -> Result<()> {
        // ItemDefinition.forId(455).getHandlers()["option:read"] = the
        // course: dispatched by super::super::items' `handler_handle` to the
        // course's handle with the card (super::super::barcrawl).
        let plugin = option_handler::Handler::new(
            crate::world::agility::BARB_CLASS,
            super::super::barcrawl::CardOption,
        );
        self.live.inner.items.for_id(id).write().handlers.insert(
            format!("option:{option}"),
            crate::definitions::property::Property::OptionHandler(plugin),
        );
        Ok(())
    }
    fn register_npc_option(&mut self, _: i32, _: &str) -> Result<()> {
        self.live
            .inner
            .not_ported
            .skip("NPCDefinition option handlers (BarbarianOutpostCourse's scorpions \"pick-up\")");
        Ok(())
    }
    fn define_guard_dialogue(&mut self) -> Result<()> {
        // ClassScanner.definePlugin(new BarbarianGuardDialogue()): init()'s
        // failure is printed (super::super::barcrawl).
        if let Err(e) = self.live.barcrawl_register_guard() {
            self.live.inner.log_line(format!(
                "printStackTrace BarbarianGuardDialogue.init: {e:?}"
            ));
        }
        Ok(())
    }
    fn send_dialogue(&mut self, text: &str) -> Result<()> {
        // `getDialogueInterpreter().sendDialogue(text)`: one line.
        let p = self.p()?;
        let interpreter = self.live.interpreter_of(&p);
        let text: Vec<u16> = text.encode_utf16().collect();
        let line = crate::world::dialogue::line(&text);
        let sent = interpreter.send_dialogue(self.live, Some(&line));
        self.live.inner.drain(&p);
        sent.map(|_| ()).map_err(fail)
    }
    fn wild_rope_delay(&mut self) -> Result<i32> {
        Ok(self.live.round.agility.wild_rope_delay)
    }
    fn set_wild_rope_delay(&mut self, value: i32) -> Result<()> {
        self.live.round.agility.wild_rope_delay = value;
        Ok(())
    }
    fn teleport_wildy(&mut self, [x, y, z]: fm::Location) -> Result<bool> {
        // `player.teleporter.send(location, INSTANT, WILDY_TELEPORT)`.
        let p = self.p()?;
        let at = Location::new(x, y, z);
        self.live
            .with_teleports(|t| {
                let manager = crate::world::teleport::Host::teleporter(t, &p)?;
                manager.send(
                    t,
                    Some(&at),
                    Some(crate::world::teleport::TeleportType::Instant),
                    crate::world::teleport::WILDY_TELEPORT,
                )
            })
            .map_err(fail)
    }
    fn region_object(&mut self, [x, y, z]: fm::Location) -> Result<Option<Scenery>> {
        // RegionManager.getObject(location): the scene's object there.
        let walk = &mut self.live.walk;
        let object = walk
            .scene
            .context(&mut walk.maps)
            .object(Location::new(x, y, z), -1, -1)
            .map_err(fail)?;
        Ok(object.map(|o| {
            self.region_objects.push(o.clone());
            let o = o.read();
            Scenery {
                id: o.id,
                location: o.location.coordinates(),
            }
        }))
    }
    fn animator_reset(&mut self) -> Result<()> {
        let p = self.p()?;
        let animator = self.live.inner.canonical(&p).animator.clone();
        animator.reset(&mut self.live.walk.animations).map_err(fail)
    }
    fn queue_stones(&mut self, delay: i32, fail_: bool) -> Result<()> {
        // `queueScript(player, delay, QueueStrength.SOFT) { stage -> ... }`.
        let p = self.p()?;
        let function = crate::world::interaction_listeners::Function::new(
            crate::world::interaction_listeners::FunctionKind::Void,
            WILD_STONES_LAMBDA,
            super::super::scripts::Queued::WildStones(fail_),
        );
        let call = super::super::scripts::ScriptCall::Queue(
            function,
            delay,
            crate::scripts::Strength::Soft,
            false,
        );
        self.live.script_call(&p, call).map(|_| ()).map_err(fail)
    }
    fn delay_script(&mut self, ticks: i32) -> Result<bool> {
        let p = self.p()?;
        self.live
            .script_call(&p, super::super::scripts::ScriptCall::Delay(ticks))
            .map_err(fail)
    }
    fn stop_executing(&mut self) -> Result<bool> {
        let p = self.p()?;
        self.live
            .script_call(&p, super::super::scripts::ScriptCall::Stop)
            .map_err(fail)
    }
}

impl ShortcutHost for Agile<'_> {
    fn diary_finish(&mut self, kind: usize, level: i32, index: i32) -> Result<()> {
        let p = self.p()?;
        super::super::subclasses::with_diaries(self.live, &p, |h, owner| {
            diary::finish_task(h, owner, owner, Some(kind), level, index)
        })
        .map_err(fail)
    }
    fn diary_complete(&mut self, kind: usize, level: i32, index: i32) -> Result<bool> {
        // `getDiary(type).isComplete(level, index)`.
        let p = self.p()?;
        super::super::subclasses::with_diaries(self.live, &p, |h, owner| {
            let manager = diary::Host::diaries(h, owner)?;
            let d = manager
                .diaries
                .iter()
                .find(|d| d.kind == kind)
                .ok_or(crate::world::player_managers::Error::Null)?;
            diary::task_complete(d, level, index)
        })
        .map_err(fail)
    }
    fn diary_update(&mut self, kind: usize, level: i32, index: i32, complete: bool) -> Result<()> {
        let p = self.p()?;
        super::super::subclasses::with_diaries(self.live, &p, |h, owner| {
            diary::update_task(h, owner, owner, kind, level, index, complete)
        })
        .map_err(fail)
    }
    fn submit_shortcut_pulse(&mut self, pulse: ShortcutPulse) -> Result<()> {
        // `new Pulse(delay, player)` on `GameWorld.getPulser()`.
        let p = self.p()?;
        let handle = Shared::new(pulses::Pulse::new(
            pulse.delay(),
            Some(Shared::new(vec![Some(p.node())])),
            pulses::Class::Other,
            pulse.class(),
        ));
        self.live
            .driver
            .pulser()
            .submit(Some(handle.clone()))
            .map_err(fail)?;
        let kept = &mut self.live.round.agility.pulses;
        kept.push((handle, p.node(), Kept::Shortcut(pulse)));
        Ok(())
    }
    fn register_shortcut(&mut self, shortcut: Shortcut, id: i32, option: &str) -> Result<()> {
        let world = &mut self.live.round.agility;
        let plugin = match world.shortcuts.iter().find(|(s, _)| *s == shortcut) {
            Some((_, plugin)) => plugin.clone(),
            None => {
                let plugin = option_handler::Handler::new(
                    shortcut.class(),
                    CoursePlugin::Shortcut(shortcut),
                );
                world.shortcuts.push((shortcut, plugin.clone()));
                plugin
            }
        };
        let definition = self.live.walk.scene.definitions.for_id(id);
        let handlers = definition.read().handlers.clone();
        handlers.write().insert(
            format!("option:{option}"),
            crate::definitions::property::Property::OptionHandler(plugin),
        );
        Ok(())
    }
    fn animate_after(&mut self, animation: &AnimationHandle, delay: i32) -> Result<()> {
        // `GameWorld.getPulser().submit(new Pulse(delay, this) { animate })`.
        let p = self.p()?;
        let handle = Shared::new(pulses::Pulse::new(
            delay,
            Some(Shared::new(vec![Some(p.node())])),
            pulses::Class::Other,
            "core.game.node.entity.Entity$animate".into(),
        ));
        self.live
            .driver
            .pulser()
            .submit(Some(handle.clone()))
            .map_err(fail)?;
        let kept = &mut self.live.round.agility.pulses;
        kept.push((handle, p.node(), Kept::Animate(animation.clone())));
        Ok(())
    }
    fn random_range(&mut self, a: i32, b: i32) -> Result<i32> {
        Ok(crate::world::drop_tables::random::random_range(
            &mut self.live.inner.generators,
            a,
            b,
        ))
    }
    fn has_requirement(&mut self, quest: &str, message: bool) -> Result<bool> {
        // ContentAPI hasRequirement(player, quest, message) over the world's
        // quest registry (super::super::quests).
        let p = self.p()?;
        let met = crate::world::login::Host::has_requirement(self.live, &p, quest, message);
        self.live.inner.drain(&p);
        met.map_err(fail)
    }
    fn quest_complete(&mut self, quest: &str) -> Result<bool> {
        // QuestRepository.isComplete(Quests.X).
        let p = self.p()?;
        let ordinal = super::super::quests::ordinal(quest).map_err(fail)?;
        self.live
            .inner
            .quest_call(&p, |h, me| {
                crate::world::quests::repository::is_complete(h, me, ordinal)
            })
            .map_err(fail)
    }
    fn has_level(&mut self, skill: i32, level: i32) -> Result<bool> {
        // Skills.hasLevel: the static level.
        let p = self.p()?;
        let levels = self
            .live
            .inner
            .with_profile(&p, |profile| profile.skills.static_levels)
            .map_err(fail)?;
        let at = levels.get(skill as usize).copied().ok_or(Error::Index)?;
        Ok(at >= level)
    }
    fn tunnel_offset(&mut self, index: usize) -> Result<i32> {
        let offsets = &self.live.round.agility.tunnel_offsets;
        offsets.get(index).copied().ok_or(Error::Index)
    }
    fn set_tunnel_offset(&mut self, index: usize, value: i32) -> Result<()> {
        let offsets = &mut self.live.round.agility.tunnel_offsets;
        *offsets.get_mut(index).ok_or(Error::Index)? = value;
        Ok(())
    }
    fn debug(&mut self, text: &str) -> Result<()> {
        // Player.debug: the message only with the "debug" attribute.
        let p = self.p()?;
        let on = self
            .live
            .inner
            .canonical(&p)
            .player
            .attributes()
            .boolean("debug", false)
            .map_err(|_| Error::Cast)?;
        if on {
            self.live.inner.message(&p, text).map_err(fail)?;
        }
        Ok(())
    }
    fn close_all_interfaces(&mut self) -> Result<()> {
        // ContentAPI closeAllInterfaces: interfaceManager.close() with the
        // world's interface context, closeChatbox() and the dialogue
        // interpreter's close().
        let p = self.p()?;
        self.live
            .with_world_ui(&p, |ui, m| {
                crate::world::interfaces::close(ui, m).map(|_| ())
            })
            .map_err(fail)?;
        self.live.inner.current = Some(p.clone());
        let manager = self.live.inner.canonical(&p).player.manager();
        crate::world::interfaces::close_chatbox(&mut self.live.inner, &manager).map_err(fail)?;
        let interpreter = self.live.interpreter_of(&p);
        let closed = interpreter.close(self.live);
        self.live.inner.drain(&p);
        closed.map(|_| ()).map_err(fail)
    }
    fn lock_teleport(&mut self, ticks: i32) -> Result<()> {
        let p = self.p()?;
        let state = &mut self.live.inner.state;
        state
            .locks(&p.0)
            .map_err(fail)?
            .lock_kind(
                action_locks::Kind::Teleport,
                ticks,
                state,
                &mut action_locks::Clock,
            )
            .map_err(fail)
    }
    fn queue_stepping(&mut self, delay: i32, dest: fm::Location, offset: (i32, i32)) -> Result<()> {
        // `queueScript(player, delay, QueueStrength.SOFT) { ... }`.
        let p = self.p()?;
        let function = crate::world::interaction_listeners::Function::new(
            crate::world::interaction_listeners::FunctionKind::Void,
            STEPPING_LAMBDA,
            super::super::scripts::Queued::SteppingStones(dest, offset),
        );
        let call = super::super::scripts::ScriptCall::Queue(
            function,
            delay,
            crate::scripts::Strength::Soft,
            false,
        );
        self.live.script_call(&p, call).map(|_| ()).map_err(fail)
    }
    fn register_use_with(&mut self, _: Shortcut, id: i32, kind: i32) -> Result<()> {
        // RopeSwing: `UseWithHandler.addHandler(id, type, this)`; its
        // `allowedNodes` is the empty array of its no-argument constructor.
        let rope = Shared::new(crate::world::packet_handlers::use_with::HandlerData {
            name: "RopeSwing".into(),
            allowed_nodes: Some(Vec::new()),
            dynamic: false,
            handler: ROPE_SWING_HANDLER,
        });
        self.live
            .item_actions
            .use_handlers
            .add_handler(id, kind, &rope);
        Ok(())
    }
    fn shortcut_statics(&self) -> sc::Statics {
        self.live
            .round
            .agility
            .shortcut_statics
            .clone()
            .expect("the statics are made when the shortcuts are installed")
    }
}

impl Live {
    /// The courses' `newInstance(null)`: `configure()`, for each course the
    /// class scan names, in its order.
    pub fn install_agility(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.initializable");
        self.round.agility.statics = Some(Statics::default());
        self.round.agility.shortcut_statics = Some(sc::Statics::default());
        for class in scanned {
            let course = match class {
                ag::GNOME_CLASS => CoursePlugin::Gnome,
                ag::BARB_CLASS => CoursePlugin::Barbarian,
                ag::WILD_CLASS => CoursePlugin::Wilderness,
                py::PYRAMID_CLASS => CoursePlugin::Pyramid,
                br::COURSE_CLASS => CoursePlugin::Brimhaven,
                br::ARENA_CLASS => {
                    // `ZoneBuilder.configure(this)`.
                    let zone =
                        crate::world::zones::Zone::new(Some(br::ZONE_NAME), true, &[], BrimZone);
                    self.round.agility.brim_zone = Some(zone.clone());
                    let mut host = Agile::new(self, None);
                    host.zone = Some(zone);
                    br::arena_configure(&mut host).map_err(|e| format!("{class}: {e:?}"))?;
                    self.walk.brim.configured = true;
                    continue;
                }
                br::TICKET_CLASS => {
                    // `ComponentDefinition.forId(6).setPlugin(this)`.
                    let mut host = Agile::new(self, None);
                    br::ticket_configure(&mut host).map_err(|e| format!("{class}: {e:?}"))?;
                    continue;
                }
                c if sc::CLASSES.contains(&c) => {
                    if c == sc::CLASSES[8] {
                        // The tunnel objects' `offset` fields.
                        self.round.agility.tunnel_offsets = sc::TUNNELS.map(|t| t.2);
                    }
                    // The shortcut class's `newInstance(null)`.
                    let mut host = Agile::new(self, None);
                    sc::configure(&mut host, c).map_err(|e| format!("{c}.newInstance: {e:?}"))?;
                    continue;
                }
                _ => continue,
            };
            let plugin = option_handler::Handler::new(class, course);
            let world = &mut self.round.agility;
            match course {
                CoursePlugin::Gnome => world.plugin = Some(plugin.clone()),
                CoursePlugin::Barbarian => world.barbarian = Some(plugin.clone()),
                CoursePlugin::Pyramid => world.pyramid = Some(plugin.clone()),
                CoursePlugin::Brimhaven => world.brimhaven = Some(plugin.clone()),
                _ => world.wilderness = Some(plugin.clone()),
            }
            let mut host = Agile::new(self, None);
            host.plugin = Some(plugin);
            match course {
                CoursePlugin::Gnome => ag::gnome_configure(&mut host),
                CoursePlugin::Barbarian => ag::barbarian_configure(&mut host),
                CoursePlugin::Pyramid => py::configure(&mut host),
                CoursePlugin::Brimhaven => br::course_configure(&mut host),
                _ => ag::wild_configure(&mut host),
            }
            .map_err(|e| format!("{class}.configure: {e:?}"))?;
        }
        Ok(())
    }

    /// BarbarianOutpostCourse's `handle(player, item, option)` (the barcrawl
    /// card's "read").
    pub fn agility_item_handle(&mut self, player: &P, id: i32) -> Bound<bool> {
        let mut host = Agile::new(self, Some(player.clone()));
        let result = ag::barbarian_handle(&mut host, ag::Target::Item(id));
        self.inner.drain(player);
        result.map_err(bind)
    }

    /// The course's `handle(player, node, option)`.
    pub fn agility_handle(
        &mut self,
        course: CoursePlugin,
        player: &P,
        object: &doors::Handle,
    ) -> Bound<bool> {
        let scenery = {
            let o = object.read();
            Scenery {
                id: o.id,
                location: o.location.coordinates(),
            }
        };
        let mut host = Agile::new(self, Some(player.clone()));
        host.object = Some(object.clone());
        let result = match course {
            CoursePlugin::Gnome => ag::gnome_handle(&mut host, scenery),
            CoursePlugin::Barbarian => {
                ag::barbarian_handle(&mut host, ag::Target::Scenery(scenery))
            }
            CoursePlugin::Wilderness => ag::wild_handle(&mut host, scenery),
            CoursePlugin::Pyramid => {
                let rotation = object.read().rotation;
                py::handle(
                    &mut host,
                    Object {
                        id: scenery.id,
                        location: scenery.location,
                        rotation,
                    },
                )
            }
            CoursePlugin::Brimhaven => {
                let rotation = object.read().rotation;
                br::course_handle(
                    &mut host,
                    br::Object {
                        id: scenery.id,
                        location: scenery.location,
                        rotation,
                    },
                )
            }
            CoursePlugin::Shortcut(s) => {
                let rotation = object.read().rotation;
                sc::handle(&mut host, s, scenery, rotation)
            }
        };
        self.inner.drain(player);
        result.map_err(bind)
    }

    fn agility_owner(&mut self, owner: usize) -> Option<P> {
        if !self.inner.players.contains_key(&owner) {
            return None;
        }
        self.inner.state.retain_node(owner).ok().map(P)
    }

    /// An agility pulse or movement by identity: `Some` with whether the
    /// runner drops it.
    pub fn agility_pulse_body(&mut self, pulse: &pulses::Handle) -> Option<Bound<bool>> {
        let pulses = &mut self.round.agility.pulses;
        let at = pulses.iter().position(|(h, ..)| h.same(pulse))?;
        let (handle, owner, kept) = pulses[at].clone();
        if let Kept::Pyramid(PyramidPulse::BlockMove { .. }) = &kept {
            return Some(self.pyramid_npc_pulse(&handle, kept));
        }
        if let Kept::Brim(BrimPulse::Arena) = &kept {
            return Some(self.brim_arena_pulse());
        }
        if let Kept::Cavern(task @ crate::world::ancient_cavern::Pulse::Skeleton { .. }) = &kept {
            let done = self.cavern_skeleton_pulse(task);
            let pulses = &mut self.round.agility.pulses;
            if let Some(at) = pulses.iter().position(|(h, ..)| h.same(&handle)) {
                pulses.remove(at);
            }
            return Some(done.map_err(bind));
        }
        let Some(p) = self.agility_owner(owner) else {
            // The player left: its logout listeners already placed it.
            self.round.agility.pulses.remove(at);
            return Some(Ok(true));
        };
        let mut host = Agile::new(self, Some(p.clone()));
        let result = match kept {
            Kept::Pulse(mut task) => {
                let done = ag::pulse(&mut host, &mut task);
                // `fail`'s pulse sets its own delay.
                if let AgilityPulse::Fail { delay, .. } = &task {
                    handle.write().delay = *delay;
                }
                let pulses = &mut self.round.agility.pulses;
                if let Some(at) = pulses.iter().position(|(h, ..)| h.same(&handle)) {
                    if matches!(done, Ok(false)) {
                        pulses[at].2 = Kept::Pulse(task);
                    } else {
                        // The base stop follows; nothing else holds it.
                        pulses.remove(at);
                    }
                }
                done
            }
            // ForceMovement.pulse(); the runner calls `stop` when it is done.
            Kept::Movement(m) => fm::pulse(&mut host, &m.fm).map_err(Error::from),
            Kept::Plain(m) => fm::pulse(&mut host, &m).map_err(Error::from),
            Kept::Shortcut(mut task) => {
                let done = sc::pulse(&mut host, &mut task);
                // The monkey bars set their own delay.
                handle.write().delay = task.delay();
                let pulses = &mut self.round.agility.pulses;
                if let Some(at) = pulses.iter().position(|(h, ..)| h.same(&handle)) {
                    if matches!(done, Ok(false)) {
                        pulses[at].2 = Kept::Shortcut(task);
                    } else {
                        // The base stop follows.
                        pulses.remove(at);
                    }
                }
                done
            }
            Kept::Pyramid(mut task) => {
                let done = py::pulse(&mut host, &mut task);
                let pulses = &mut self.round.agility.pulses;
                if let Some(at) = pulses.iter().position(|(h, ..)| h.same(&handle)) {
                    if matches!(done, Ok(false)) {
                        pulses[at].2 = Kept::Pyramid(task);
                    } else {
                        pulses.remove(at);
                    }
                }
                done
            }
            Kept::Brim(mut task) => {
                let done = br::pulse(&mut host, &mut task);
                // The monkey bars, the plank fall and the darts set their
                // own delay.
                handle.write().delay = task.delay();
                let pulses = &mut self.round.agility.pulses;
                if let Some(at) = pulses.iter().position(|(h, ..)| h.same(&handle)) {
                    if matches!(done, Ok(false)) {
                        pulses[at].2 = Kept::Brim(task);
                    } else {
                        pulses.remove(at);
                    }
                }
                done
            }
            Kept::Canoe(mut task) => {
                let done = canoe::pulse_with(&mut host, &mut task);
                let pulses = &mut self.round.agility.pulses;
                if let Some(at) = pulses.iter().position(|(h, ..)| h.same(&handle)) {
                    if matches!(done, Ok(false)) {
                        pulses[at].2 = Kept::Canoe(task);
                    } else {
                        // The base stop follows; nothing else holds it.
                        pulses.remove(at);
                    }
                }
                done
            }
            Kept::Cavern(mut task) => {
                let done = ancient_cavern::pulse_with(&mut host, &mut task);
                let pulses = &mut self.round.agility.pulses;
                if let Some(at) = pulses.iter().position(|(h, ..)| h.same(&handle)) {
                    if matches!(done, Ok(false)) {
                        pulses[at].2 = Kept::Cavern(task);
                    } else {
                        pulses.remove(at);
                    }
                }
                done
            }
            Kept::Dungeon(mut task) => {
                let done = crate::world::brimhaven_dungeon::pulse(&mut host, &mut task);
                let pulses = &mut self.round.agility.pulses;
                // The stepping stones' pulse is kept when done too: its own
                // stop follows (agility_pulse_stop). The vines' and the
                // Yanille ledge's keep the base stop.
                let vines = !matches!(
                    task,
                    crate::world::brimhaven_dungeon::DungeonPulse::Stones { .. }
                );
                if let Some(at) = pulses.iter().position(|(h, ..)| h.same(&handle)) {
                    if vines && !matches!(done, Ok(false)) {
                        pulses.remove(at);
                    } else {
                        pulses[at].2 = Kept::Dungeon(task);
                    }
                }
                done
            }
            Kept::Climb(destination) => {
                // The climb pulse: the teleport location (the messages are
                // none here), finished.
                let node = p.node();
                let set = fm::Host::set_teleport_location(&mut host, node, destination);
                let pulses = &mut self.round.agility.pulses;
                if let Some(at) = pulses.iter().position(|(h, ..)| h.same(&handle)) {
                    pulses.remove(at);
                }
                set.map(|_| true).map_err(Error::from)
            }
            Kept::Animate(animation) => {
                let node = p.node();
                let animated = fm::Host::animate(&mut host, node, Some(&animation));
                let pulses = &mut self.round.agility.pulses;
                if let Some(at) = pulses.iter().position(|(h, ..)| h.same(&handle)) {
                    pulses.remove(at);
                }
                animated.map(|_| true).map_err(Error::from)
            }
        };
        self.inner.drain(&p);
        Some(result.map_err(bind))
    }

    /// `ForceMovement.run(entity, destination).setDirection(direction)` for
    /// other content (the Warriors' Guild's animator): the movement from the
    /// entity's location, then the direction set on the returned movement.
    pub fn force_movement_to(
        &mut self,
        p: &P,
        destination: fm::Location,
        direction: fm::Direction,
    ) -> Bound<()> {
        let statics = self.round.agility.statics.clone().unwrap_or_default();
        let mut host = Agile::new(self, Some(p.clone()));
        let ran = fm::run_static(
            &mut host,
            &statics,
            Some(p.node()),
            None,
            Some(destination),
            fm::RunForm::Destination,
        );
        self.inner.drain(p);
        ran.map(|movement| movement.write().direction = Some(direction))
            .map_err(bind)
    }

    /// `ForceMovement.run(e, start, destination, startAnim, animation,
    /// direction)` for other content (Horror from the Deep's bridge).
    pub fn force_movement_direction(
        &mut self,
        p: &P,
        start: fm::Location,
        destination: fm::Location,
        start_animation: i32,
        animation: i32,
        direction: fm::Direction,
    ) -> Bound<()> {
        let statics = self.round.agility.statics.clone().unwrap_or_default();
        let mut host = Agile::new(self, Some(p.clone()));
        let form = fm::RunForm::Direction(
            Some(fm::create_animation(start_animation)),
            Some(fm::create_animation(animation)),
            Some(direction),
        );
        let ran = fm::run_static(
            &mut host,
            &statics,
            Some(p.node()),
            Some(start),
            Some(destination),
            form,
        );
        self.inner.drain(p);
        ran.map(|_| ()).map_err(bind)
    }

    /// `ForceMovement.run(e, start, destination, animation)` for other
    /// content (Gertrude's Cat's fence): the movement is a world pulse kept
    /// and run as a shortcut's plain ForceMovement is.
    pub fn force_movement_animation(
        &mut self,
        p: &P,
        start: fm::Location,
        destination: fm::Location,
        animation: i32,
    ) -> Bound<()> {
        let statics = self.round.agility.statics.clone().unwrap_or_default();
        let mut host = Agile::new(self, Some(p.clone()));
        let form = fm::RunForm::Animation(Some(fm::create_animation(animation)));
        let ran = fm::run_static(
            &mut host,
            &statics,
            Some(p.node()),
            Some(start),
            Some(destination),
            form,
        );
        self.inner.drain(p);
        ran.map(|_| ()).map_err(bind)
    }

    /// `ForceMovement.run(player, start, destination, WALK_ANIMATION,
    /// animation, direction, pathSpeed)` for other content (the pitfall's
    /// jump): the movement is a world pulse kept and run as a shortcut's
    /// plain ForceMovement is.
    pub fn force_movement_run(
        &mut self,
        p: &P,
        start: fm::Location,
        destination: fm::Location,
        animation: i32,
        direction: fm::Direction,
        speed: i32,
    ) -> Bound<()> {
        let statics = self.round.agility.statics.clone().unwrap_or_default();
        let walk = statics.walk_animation.clone();
        let mut host = Agile::new(self, Some(p.clone()));
        let form = fm::RunForm::PathSpeed(
            Some(walk),
            Some(fm::create_animation(animation)),
            Some(direction),
            speed,
        );
        let ran = fm::run_static(
            &mut host,
            &statics,
            Some(p.node()),
            Some(start),
            Some(destination),
            form,
        );
        self.inner.drain(p);
        ran.map(|_| ()).map_err(bind)
    }

    /// `ForceMovement.run(e, start, destination, startAnim, animation,
    /// direction, pathSpeed)` with its own start animation, answering the
    /// movement (All Fired Up's climb sets its `endAnimation`).
    #[allow(clippy::too_many_arguments)]
    pub fn force_movement_anims(
        &mut self,
        p: &P,
        start: fm::Location,
        destination: fm::Location,
        start_anim: i32,
        animation: i32,
        direction: fm::Direction,
        speed: i32,
    ) -> Bound<fm::Handle> {
        let statics = self.round.agility.statics.clone().unwrap_or_default();
        let mut host = Agile::new(self, Some(p.clone()));
        let form = fm::RunForm::PathSpeed(
            Some(fm::create_animation(start_anim)),
            Some(fm::create_animation(animation)),
            Some(direction),
            speed,
        );
        let ran = fm::run_static(
            &mut host,
            &statics,
            Some(p.node()),
            Some(start),
            Some(destination),
            form,
        );
        self.inner.drain(p);
        ran.map_err(bind)
    }

    /// `ForceMovement.run(e, start, destination, animation, speed)` (the
    /// walk start animation, the direction from start to destination),
    /// answering the movement (the wilderness ditch clears its
    /// `endAnimation`).
    pub fn force_movement_speed(
        &mut self,
        p: &P,
        start: fm::Location,
        destination: fm::Location,
        animation: i32,
        speed: i32,
    ) -> Bound<fm::Handle> {
        let statics = self.round.agility.statics.clone().unwrap_or_default();
        let mut host = Agile::new(self, Some(p.clone()));
        let form = fm::RunForm::AnimationSpeed(Some(fm::create_animation(animation)), speed);
        let ran = fm::run_static(
            &mut host,
            &statics,
            Some(p.node()),
            Some(start),
            Some(destination),
            form,
        );
        self.inner.drain(p);
        ran.map_err(bind)
    }

    /// SteppingStoneShortcut's queued script.
    pub fn agility_stepping_queued(
        &mut self,
        p: &P,
        dest: fm::Location,
        offset: (i32, i32),
    ) -> crate::scripts::Result<bool> {
        let mut host = Agile::new(self, Some(p.clone()));
        let result = sc::stepping_script(&mut host, dest, offset);
        self.inner.drain(p);
        result.map_err(|e| crate::scripts::Error::Binding(format!("SteppingStoneShortcut: {e:?}")))
    }

    /// RopeSwing's `handle(event)`: the used item and the scenery it is
    /// used with.
    pub fn agility_rope_use(
        &mut self,
        player: &P,
        event: &crate::world::packet_handlers::use_with::Event<super::Node>,
    ) -> Bound<bool> {
        let super::Node::Item(used) = &event.used else {
            return Err(bind("RopeSwing: a used node that is not an item"));
        };
        let used = used.read().id();
        let object = match &event.with {
            super::Node::Scenery(o) => Some(o.clone()),
            _ => None,
        };
        let with = object.as_ref().map(|o| {
            let o = o.read();
            Scenery {
                id: o.id,
                location: o.location.coordinates(),
            }
        });
        let mut host = Agile::new(self, Some(player.clone()));
        host.object = object;
        let result = sc::rope_swing_use(&mut host, with, used);
        self.inner.drain(player);
        result.map_err(bind)
    }

    /// WildernessCourse's stepping stones' queued script at `stage`.
    pub fn agility_stones_queued(
        &mut self,
        p: &P,
        fail: bool,
        stage: i32,
    ) -> crate::scripts::Result<bool> {
        let mut host = Agile::new(self, Some(p.clone()));
        let result = ag::wild_stones(&mut host, stage, fail);
        self.inner.drain(p);
        result.map_err(|e| crate::scripts::Error::Binding(format!("WildernessCourse: {e:?}")))
    }

    /// AgilityHandler.walk's MovementPulse arrived: `walk(...)` again,
    /// `true`.
    pub fn agility_arrival(&mut self, owner: usize, mut pulse: AgilityPulse) -> Bound<()> {
        let Some(p) = self.agility_owner(owner) else {
            return Ok(());
        };
        let mut host = Agile::new(self, Some(p.clone()));
        let result = ag::pulse(&mut host, &mut pulse).map(|_| ());
        self.inner.drain(&p);
        result.map_err(bind)
    }

    /// An agility movement the runner stops: the subclass's `stop()`.
    pub fn agility_pulse_stop(&mut self, pulse: &pulses::Handle) -> Option<Bound<()>> {
        let pulses = &mut self.round.agility.pulses;
        let at = pulses.iter().position(|(h, ..)| h.same(pulse))?;
        let kept = pulses[at].2.clone();
        if matches!(
            kept,
            Kept::Pulse(_)
                | Kept::Shortcut(_)
                | Kept::Animate(_)
                | Kept::Pyramid(_)
                | Kept::Brim(_)
                | Kept::Canoe(_)
                | Kept::Cavern(_)
                | Kept::Climb(_)
        ) {
            // An agility Pulse keeps the base stop.
            pulses.remove(at);
            pulses::stop_base(pulse);
            return Some(Ok(()));
        }
        let owner = pulses.remove(at).1;
        let Some(p) = self.agility_owner(owner) else {
            pulses::stop_base(pulse);
            return Some(Ok(()));
        };
        let mut host = Agile::new(self, Some(p.clone()));
        let stopped = match &kept {
            Kept::Movement(m) => ag::movement_stop(&mut host, m),
            // ForceMovement.stop() itself.
            Kept::Plain(m) => fm::stop(&mut host, m).map_err(Error::from),
            // BrimhavenUtils' stepping stones: `clearLogoutListener`, then
            // `super.stop()`.
            Kept::Dungeon(task) => {
                let stopped = crate::world::brimhaven_dungeon::stop(&mut host, task);
                pulses::stop_base(pulse);
                stopped
            }
            // Handled above.
            Kept::Pulse(_)
            | Kept::Shortcut(_)
            | Kept::Animate(_)
            | Kept::Pyramid(_)
            | Kept::Brim(_)
            | Kept::Canoe(_)
            | Kept::Cavern(_)
            | Kept::Climb(_) => Ok(()),
        };
        self.inner.drain(&p);
        Some(stopped.map_err(bind))
    }

    /// The player's "forcewalk" and "agility" logout listeners.
    pub fn agility_logout_listeners(&mut self, p: &P) -> std::result::Result<(), String> {
        // The extension leaves with the player.
        self.round.agility.courses.remove(&p.node());
        let Some(listeners) = self.round.agility.logout.remove(&p.node()) else {
            return Ok(());
        };
        let mut host = Agile::new(self, Some(p.clone()));
        for action in listeners.values() {
            ag::logout(&mut host, action).map_err(|e| format!("{e:?}"))?;
        }
        Ok(())
    }

    /// `sendSceneryAnimation(object, animation)` with the global flag: an
    /// AnimateObjectUpdateFlag on the object's chunk (also summoning's
    /// CreatePulse, super::summoning).
    pub fn flag_scenery_animation(
        &mut self,
        animated: crate::world::command_packets::AnimatedObject,
        id: i32,
    ) -> std::result::Result<(), String> {
        let location = loc(animated.location);
        let world = &mut self.round.agility;
        let key = ANIMATION_BASE + world.next_animated;
        world.next_animated += 1;
        world.animated.insert(key, (animated, id));
        let chunk = gm::Context::chunk(self, location).map_err(|e| format!("{e:?}"))?;
        chunk_sync::flag_with(&chunk, Some(Shared::new(Flag::Foreign(key))), &mut |c| {
            gm::Context::flagged(self, c).map_err(|e| chunk_sync::Error::Binding(format!("{e:?}")))
        })
        .map_err(|e| format!("{e:?}"))
    }

    /// `AnimateObjectUpdateFlag.write(buffer)` for the flag `key`:
    /// `AnimateObjectPacket.write`.
    pub fn write_scenery_animation_flag(
        &mut self,
        key: usize,
        buffer: &Buffer,
    ) -> chunk_sync::Result<()> {
        let (object, animation) =
            *self.round.agility.animated.get(&key).ok_or_else(|| {
                chunk_sync::Error::Binding(format!("an unknown chunk flag {key}"))
            })?;
        let [x, y, _] = object.location;
        let mut w = rs09_protocol::buffer::Writer::new();
        w.p1(20);
        w.p1sub(((x & 7) << 4) | (y & 7));
        w.p1sub((object.kind << 2).wrapping_add(object.rotation & 0x3));
        w.ip2(animation);
        buffer.write().payload.extend(w.into_vec());
        Ok(())
    }

    /// `ChunkUpdateTracker.resetAll`: the scenery animation flags go with
    /// the other chunk flags.
    pub fn clear_scenery_animation_flags(&mut self) {
        self.round.agility.animated.clear();
    }
}

/// Whether a foreign chunk flag key is a scenery animation's.
pub fn owns_flag(key: usize) -> bool {
    key >= ANIMATION_BASE && !super::super::graphics::owns_flag(key)
}

/// A StileShortcut or grapple handler in the InteractionListeners registry.
pub struct ListenerFn {
    pub class: gr::Class,
    pub handler: gr::Handler,
}
impl crate::world::component_objects::NativeObject for ListenerFn {}

impl gr::Host for Agile<'_> {
    fn listen(
        &mut self,
        kind: gr::Listen,
        class: gr::Class,
        ids: &[i32],
        options: &[&str],
        handler: gr::Handler,
    ) -> Result<()> {
        use crate::world::interaction_listeners::{Function, FunctionKind, Kind};
        let lambda = format!("{}{}", class.name(), handler.lambda(class));
        let texts: Vec<Vec<u16>> = options.iter().map(|o| o.encode_utf16().collect()).collect();
        let registry = self.live.item_actions.listeners.clone();
        let kind_id = Kind::Scenery.ordinal();
        let ctx = super::Ctx(self.live);
        match kind {
            gr::Listen::DestIds => {
                let function = Function::new(
                    FunctionKind::Destination,
                    lambda,
                    ListenerFn { class, handler },
                );
                registry.add_destinations(&ctx, kind_id, Some(ids), &texts, function)
            }
            _ => {
                let function =
                    Function::new(FunctionKind::On, lambda, ListenerFn { class, handler });
                registry.add_ids(&ctx, ids, kind_id, &texts, function)
            }
        }
        .map_err(fail)
    }
    fn flag_instant(&mut self, class: gr::Class) -> Result<()> {
        self.live
            .item_actions
            .listeners
            .instant_classes
            .write()
            .insert(class.name().to_owned());
        Ok(())
    }
    fn add_path_own(&mut self, x: i32, y: i32) -> Result<()> {
        // walkingQueue.addPath(x, y): the queue's own runDisabled.
        let p = self.p()?;
        let node = p.node();
        self.live
            .with_walk(|world| world.queue_add(node, x, y))
            .map_err(fail)
    }
    fn animation_cycles(&mut self, id: i32) -> Result<i32> {
        // AnimationDefinition.forId(id).cycles.
        Animation::new(id)
            .definition(&mut self.live.walk.animations)
            .map(|d| d.read().cycles())
            .ok_or(Error::Null)
    }
    fn force_move(
        &mut self,
        start: fm::Location,
        dest: fm::Location,
        start_arrive: i32,
        dest_arrive: i32,
        dir: Option<fm::Direction>,
        anim: i32,
    ) -> Result<()> {
        // ContentAPI forceMove: delayEntity (the scripts' delay and a lock),
        // then a SOFT script queued at once that waits for the movement
        // clock, sets the ForceMove mask, animates until the end tick and
        // moves the player (agility_force_move_queued).
        let p = self.p()?;
        let direction = match dir {
            Some(d) => d,
            // `Location.getDelta(start, dest)`, then
            // `Direction.getDirection` of its larger axis (y on a tie).
            None => {
                let (dx, dy) = (
                    dest[0].wrapping_sub(start[0]),
                    dest[1].wrapping_sub(start[1]),
                );
                let (x, y) = if dx.wrapping_abs() > dy.wrapping_abs() {
                    (dx, 0)
                } else {
                    (0, dy)
                };
                match (x.signum(), y.signum()) {
                    (-1, -1) => fm::Direction::SouthWest,
                    (-1, 1) => fm::Direction::NorthWest,
                    (-1, _) => fm::Direction::West,
                    (1, -1) => fm::Direction::SouthEast,
                    (1, 1) => fm::Direction::NorthEast,
                    (1, _) => fm::Direction::East,
                    (_, -1) => fm::Direction::South,
                    _ => fm::Direction::North,
                }
            }
        };
        let ticks = self.live.inner.ticks;
        let cycles = crate::world::content_api::world::cycles_to_ticks;
        let start_tick = ticks.wrapping_add(cycles(start_arrive)).wrapping_add(1);
        let dest_tick = start_tick.wrapping_add(cycles(dest_arrive));
        let delay = dest_tick.wrapping_sub(ticks).wrapping_add(1);
        // delayEntity: `entity.scripts.delay = ticks + delay`, then
        // lock(entity, delay).
        let processor = self.live.inner.state.scripts(&p.0).map_err(fail)?;
        processor.fields.write().delay = ticks.wrapping_add(delay);
        self.lock_for(delay)?;
        let body = ForceMove {
            start,
            dest,
            start_arrive,
            dest_arrive,
            direction,
            anim,
            start_tick,
            dest_tick,
            mask_set: false,
            then: None,
        };
        let body = Shared::new(body);
        self.live.round.agility.last_force_move = Some(body.clone());
        self.queue_queued(
            0,
            "core.api.ContentAPIKt$forceMove$1",
            super::super::scripts::Queued::ForceMove(body),
        )
    }
    fn queue_listener_script(&mut self, delay: i32, script: gr::Script) -> Result<()> {
        self.queue_queued(
            delay,
            script.lambda(),
            super::super::scripts::Queued::AgilityListener(script),
        )
    }
    fn activity_start(&mut self, name: &str, login: bool) -> Result<bool> {
        // ActivityManager.start(player, "falconry", false) (super::falconry).
        let p = self.p()?;
        self.live
            .activity_start(&p, name, login)
            .map_err(|e| crate::world::agility::Error::Binding(format!("{e:?}")))
    }
    fn activity_leave(&mut self, name: &str, logout: bool) -> Result<bool> {
        // ActivityManager.getActivity("falconry").leave(player, false).
        let p = self.p()?;
        self.live
            .activity_leave(&p, name, logout)
            .map_err(|e| match e {
                crate::world::hunter::Error::Null => crate::world::agility::Error::Null,
                e => crate::world::agility::Error::Binding(format!("{e:?}")),
            })
    }
    fn in_equipment(&mut self, id: i32, amount: i32) -> Result<bool> {
        let p = self.p()?;
        let node = self.live.content_api_player(&p.0).map_err(fail)?;
        self.live
            .with_content_api(|h| {
                crate::world::content_api::items::in_equipment(h, &node, id, amount)
            })
            .map_err(fail)
    }
    fn any_in_equipment(&mut self, ids: &[i32]) -> Result<bool> {
        let p = self.p()?;
        self.live
            .content_api_any_in_equipment(&p.0, ids)
            .map_err(fail)
    }
    fn has_level_dyn(&mut self, skill: i32, level: i32) -> Result<bool> {
        // getDynLevel: skills.getLevel(skill).
        Ok(self.level(skill)? >= level)
    }
    fn in_borders(&mut self, sw_x: i32, sw_y: i32, ne_x: i32, ne_y: i32) -> Result<bool> {
        // ZoneBorders(swX, swY, neX, neY).insideBorder(player).
        let [x, y, z] = self.player_location()?;
        crate::world::zones::Borders::new(sw_x, sw_y, ne_x, ne_y)
            .inside(x, y, z)
            .map_err(fail)
    }
    fn api_force_walk(&mut self, dest: fm::Location, kind: &str) -> Result<()> {
        // Pathfinder.find(player, dest, true, SMART or DUMB).walk(player).
        let p = self.p()?;
        let node = p.node();
        let finder = if kind == "smart" {
            crate::world::movement::SMART
        } else {
            crate::world::movement::DUMB
        };
        self.live
            .with_walk(|world| {
                let path = world.find_path(node, loc(dest), finder, true)?;
                world.walk_path(node, path)
            })
            .map_err(fail)
    }
    fn api_dialogue(&mut self, message: &str) -> Result<()> {
        // dialogueInterpreter.sendDialogue(*splitLines(message)).
        let lines = crate::world::content_api::ui::split_lines(message, 54).map_err(fail)?;
        self.dialogue_lines(&lines)
    }
    fn dialogue_lines(&mut self, lines: &[String]) -> Result<()> {
        let p = self.p()?;
        let interpreter = self.live.interpreter_of(&p);
        let lines = crate::world::plain_dialogue::Lines::new(
            lines
                .iter()
                .map(|l| Some(l.encode_utf16().collect()))
                .collect(),
        );
        let sent = interpreter.send_dialogue(self.live, Some(&lines));
        self.live.inner.drain(&p);
        sent.map(|_| ()).map_err(fail)
    }
    fn replace_scenery(&mut self, scenery: Scenery, with: i32, ticks: i32) -> Result<()> {
        // The node getScenery answered (the same object, as the original
        // keeps the reference).
        let object = self
            .live
            .round
            .agility
            .listener_objects
            .get(&(scenery.id, scenery.location))
            .cloned()
            .ok_or_else(|| {
                Error::Binding("replaceScenery of a scenery getScenery did not answer".into())
            })?;
        crate::world::content::listener::ListenerHost::replace_scenery(
            self.live, &object, with, ticks, None,
        )
        .map_err(fail)
    }
    fn api_face(&mut self, at: fm::Location, _duration: i32) -> Result<()> {
        // face(player, location): faceLocation.
        self.face_location(at)
    }
    fn visualize(&mut self, animation: i32, graphics: i32, height: i32) -> Result<()> {
        let p = self.p()?;
        self.live
            .entity_visualize(
                &p,
                Some(Animation::new(animation)),
                Some(crate::world::animation::Graphics::new(graphics, height, 0)),
            )
            .map_err(fail)
    }
    fn get_scenery(&mut self, at: fm::Location) -> Result<Option<Scenery>> {
        // RegionManager.getObject(location).
        let walk = &mut self.live.walk;
        let object = walk
            .scene
            .context(&mut walk.maps)
            .object(loc(at), -1, -1)
            .map_err(fail)?;
        Ok(object.map(|o| {
            let (id, location) = {
                let r = o.read();
                (r.id, r.location.coordinates())
            };
            self.live
                .round
                .agility
                .listener_objects
                .insert((id, location), o.clone());
            Scenery { id, location }
        }))
    }
    fn single_tab(&mut self) -> Result<Option<i32>> {
        let p = self.p()?;
        let manager = self.live.inner.canonical(&p).player.manager();
        let tab = manager.fields.read().single_tab.clone();
        Ok(tab.map(|c| c.read().id))
    }
    fn open_overlay(&mut self, id: i32) -> Result<()> {
        let p = self.p()?;
        self.ui(&p, |inner, m| {
            let c = inner.registry.component(id);
            crate::world::interfaces::open_overlay(inner, m, Some(c))
        })
    }
    fn minimap_state(&mut self, state: i32) -> Result<()> {
        let p = self.p()?;
        let frame = crate::world::dynamic_scene::minimap_state(state);
        self.live.inner.queue_native(&p, frame);
        Ok(())
    }
    fn remove_tabs(&mut self, tabs: &[i32]) -> Result<()> {
        let p = self.p()?;
        self.ui(&p, |inner, m| {
            crate::world::interfaces::remove_tabs(inner, m, tabs)
        })
    }
    fn restore_tabs(&mut self) -> Result<()> {
        let p = self.p()?;
        self.ui(&p, crate::world::interfaces::restore_tabs)
    }
    fn open_tab(&mut self, _: i32) -> Result<()> {
        unbound("InterfaceManager.openTab of the single tab the wall grapple kept")
    }
    fn close_overlay(&mut self) -> Result<()> {
        let p = self.p()?;
        self.ui(&p, crate::world::interfaces::close_overlay)
    }
    fn close_interface(&mut self) -> Result<()> {
        let p = self.p()?;
        self.live
            .with_world_ui(&p, |ui, m| {
                crate::world::interfaces::close(ui, m).map(|_| ())
            })
            .map_err(fail)
    }
    fn print(&mut self, text: &str) -> Result<()> {
        // println(text): the server's standard output.
        println!("{text}");
        Ok(())
    }
}

/// ContentAPI forceMove's script state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ForceMove {
    start: fm::Location,
    dest: fm::Location,
    start_arrive: i32,
    dest_arrive: i32,
    direction: fm::Direction,
    anim: i32,
    start_tick: i32,
    dest_tick: i32,
    mask_set: bool,
    /// The callback: StaySeated's (super::super::workshop), the Blast
    /// Furnace's pump or pedals (super::blast_furnace), else none.
    then: Option<ForceThen>,
}

/// A forceMove callback this world runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ForceThen {
    Workshop(crate::world::construction::workshop::Arrival),
    Blast(crate::world::blast_furnace::PulseKind),
}

impl Live {
    /// ContentAPI `forceMove(player, start, dest, startArrive, destArrive,
    /// direction, anim)` without a callback, for content outside the
    /// courses (super::super::plague_city's pipe).
    /// `AgilityHandler.forceWalk(player, -1, start, end, Animation(anim), speed, 0.0, null)` for content outside
    /// the courses (super::super::tree_gnome_village's crumbled wall).
    pub fn plain_force_walk(
        &mut self,
        p: &P,
        start: fm::Location,
        end: fm::Location,
        anim: i32,
        speed: i32,
    ) -> std::result::Result<(), String> {
        let mut agile = Agile::new(self, Some(p.clone()));
        ag::force_walk(
            &mut agile,
            -1,
            Some(start),
            Some(end),
            Some(ag::animation(anim)),
            speed,
            0.0,
            None,
            None,
        )
        .map(drop)
        .map_err(|e| format!("{e:?}"))
    }
    #[allow(clippy::too_many_arguments)]
    pub fn plain_force_move(
        &mut self,
        p: &P,
        start: fm::Location,
        dest: fm::Location,
        start_arrive: i32,
        dest_arrive: i32,
        dir: Option<fm::Direction>,
        anim: i32,
    ) -> std::result::Result<(), String> {
        let mut agile = Agile::new(self, Some(p.clone()));
        gr::Host::force_move(
            &mut agile,
            start,
            dest,
            start_arrive,
            dest_arrive,
            dir,
            anim,
        )
        .map_err(|e| format!("{e:?}"))
    }
}

impl Agile<'_> {
    fn queue_queued(
        &mut self,
        delay: i32,
        lambda: &str,
        queued: super::super::scripts::Queued,
    ) -> Result<()> {
        let p = self.p()?;
        let function = crate::world::interaction_listeners::Function::new(
            crate::world::interaction_listeners::FunctionKind::Void,
            lambda,
            queued,
        );
        let call = super::super::scripts::ScriptCall::Queue(
            function,
            delay,
            crate::scripts::Strength::Soft,
            false,
        );
        self.live.script_call(&p, call).map(|_| ()).map_err(fail)
    }
    fn ui(
        &mut self,
        p: &P,
        f: impl FnOnce(
            &mut super::super::inner::Inner,
            &crate::world::interfaces::Manager,
        ) -> crate::world::interfaces::Result<()>,
    ) -> Result<()> {
        let manager = self.live.inner.canonical(p).player.manager();
        self.live.inner.current = Some(p.clone());
        let done = f(&mut self.live.inner, &manager);
        self.live.inner.drain(p);
        done.map_err(fail)
    }
}

impl Live {
    /// StileShortcut's and the grapples' construction and `defineListeners`,
    /// in `scan.contentInterfaces` order (the abstract classes skipped).
    pub fn install_agility_listeners(&mut self) -> std::result::Result<(), String> {
        for name in crate::startup::scan::section("scan.contentInterfaces") {
            if name == crate::world::agility_werewolf::COURSE_CLASS {
                if let Err(e) = self.install_werewolf_course() {
                    self.inner
                        .log_line(format!("Error loading content {name}: {e:?}"));
                }
                continue;
            }
            if name == crate::world::canoe::CLASS {
                if let Err(e) = self.install_canoe() {
                    self.inner
                        .log_line(format!("Error loading content {name}: {e:?}"));
                }
                continue;
            }
            if name == crate::world::yanille_dungeon::CLASS {
                if let Err(e) = self.install_yanille_dungeon() {
                    self.inner
                        .log_line(format!("Error loading content {name}: {e:?}"));
                }
                continue;
            }
            if name == crate::world::brimhaven_dungeon::CLASS {
                if let Err(e) = self.install_brimhaven_dungeon() {
                    self.inner
                        .log_line(format!("Error loading content {name}: {e:?}"));
                }
                continue;
            }
            if name == BRIM_LISTENERS {
                if let Err(e) = self.install_brimhaven_listeners() {
                    self.inner
                        .log_line(format!("Error loading content {name}: {e:?}"));
                }
                continue;
            }
            let Some(class) = gr::Class::by_name(name) else {
                continue;
            };
            let mut host = Agile::new(self, None);
            let made = gr::construct(&mut host, class)
                .and_then(|instance| gr::define_listeners(&mut host, class).map(|_| instance));
            match made {
                Ok(instance) => {
                    self.round.agility.listeners.retain(|i| i.class != class);
                    self.round.agility.listeners.push(instance);
                }
                // ClassScanner logs a class that fails and goes on.
                Err(e) => self
                    .inner
                    .log_line(format!("Error loading content {name}: {e:?}")),
            }
        }
        Ok(())
    }

    /// A StileShortcut or grapple handler at its arrival.
    pub fn agility_listener_on(
        &mut self,
        f: &ListenerFn,
        player: &P,
        object: &doors::Handle,
    ) -> Bound<bool> {
        let scenery = {
            let o = object.read();
            Scenery {
                id: o.id,
                location: o.location.coordinates(),
            }
        };
        let Some(at) = self
            .round
            .agility
            .listeners
            .iter()
            .position(|i| i.class == f.class)
        else {
            return Err(bind("an agility listener that was not defined"));
        };
        let mut instance = self.round.agility.listeners[at].clone();
        let mut host = Agile::new(self, Some(player.clone()));
        host.object = Some(object.clone());
        let result = gr::handle(&mut host, &mut instance, f.handler, scenery);
        self.round.agility.listeners[at] = instance;
        self.inner.drain(player);
        result.map_err(bind)
    }

    /// StileShortcut's destination override.
    pub fn agility_listener_dest(&mut self, player: &P, object: &doors::Handle) -> Bound<[i32; 3]> {
        let (scenery, rotation) = {
            let o = object.read();
            (
                Scenery {
                    id: o.id,
                    location: o.location.coordinates(),
                },
                o.rotation,
            )
        };
        let mut host = Agile::new(self, Some(player.clone()));
        gr::stile_destination(&mut host, scenery, rotation).map_err(bind)
    }

    /// A StileShortcut or grapple queued script at `stage`.
    pub fn agility_listener_queued(
        &mut self,
        p: &P,
        script: gr::Script,
        stage: i32,
    ) -> crate::scripts::Result<bool> {
        let at = match script {
            gr::Script::Grapple(class) => self
                .round
                .agility
                .listeners
                .iter()
                .position(|i| i.class == class),
            _ => None,
        };
        let mut instance = at.map(|at| self.round.agility.listeners[at].clone());
        let mut host = Agile::new(self, Some(p.clone()));
        let result = gr::script(&mut host, instance.as_mut(), script, stage);
        if let (Some(at), Some(instance)) = (at, instance) {
            self.round.agility.listeners[at] = instance;
        }
        self.inner.drain(p);
        result.map_err(|e| crate::scripts::Error::Binding(format!("agility listener: {e:?}")))
    }

    /// ContentAPI forceMove's script at one run.
    pub fn agility_force_move_queued(
        &mut self,
        p: &P,
        m: &mut ForceMove,
    ) -> crate::scripts::Result<bool> {
        let mut host = Agile::new(self, Some(p.clone()));
        let result = force_move_run(&mut host, m);
        self.inner.drain(p);
        let done =
            result.map_err(|e| crate::scripts::Error::Binding(format!("forceMove: {e:?}")))?;
        // The callback runs once the player has been moved.
        if done && let Some(then) = m.then.take() {
            let called = match then {
                ForceThen::Workshop(arrival) => self
                    .workshop_arrived(p, arrival)
                    .map_err(|e| format!("{e:?}")),
                ForceThen::Blast(kind) => self
                    .blast_force_arrived(p, kind)
                    .map_err(|e| format!("{e:?}")),
            };
            called.map_err(|e| {
                crate::scripts::Error::Binding(format!("forceMove's callback: {e}"))
            })?;
        }
        Ok(done)
    }

    /// ContentAPI `forceMove(player, start, dest, startArrive, destArrive,
    /// dir, anim) { then }` with StaySeated's callback.
    #[allow(clippy::too_many_arguments)]
    pub fn content_force_move(
        &mut self,
        p: &P,
        start: [i32; 3],
        dest: [i32; 3],
        start_arrive: i32,
        dest_arrive: i32,
        dir: fm::Direction,
        anim: i32,
        then: ForceThen,
    ) -> Result<()> {
        let mut host = Agile::new(self, Some(p.clone()));
        gr::Host::force_move(
            &mut host,
            start,
            dest,
            start_arrive,
            dest_arrive,
            Some(dir),
            anim,
        )?;
        host.live.inner.drain(p);
        // The script queued last is this one: its body takes the callback.
        let queued = host.live.round.agility.last_force_move.take();
        if let Some(body) = queued {
            body.write().then = Some(then);
        }
        Ok(())
    }
}

/// One run of ContentAPI forceMove's queued lambda.
fn force_move_run(h: &mut Agile<'_>, m: &mut ForceMove) -> Result<bool> {
    use super::super::scripts::ScriptCall;
    let p = h.p()?;
    // finishedMoving: clocks[MOVEMENT] < GameWorld.ticks.
    let moved = h
        .live
        .script_clock(&p, crate::world::script_runtime::MOVEMENT)
        .map_err(fail)?;
    if moved >= h.live.inner.ticks {
        return h
            .live
            .script_call(&p, ScriptCall::KeepRunning)
            .map_err(fail);
    }
    if !m.mask_set {
        let context = ForceMoveCtx {
            start: m.start,
            dest: m.dest,
            start_arrive: m.start_arrive,
            dest_arrive: m.dest_arrive,
            direction: m.direction,
        };
        fm::Host::register_force_move(h, p.node(), context).map_err(fail)?;
        m.mask_set = true;
    }
    let tick = h.live.inner.ticks;
    if tick < m.start_tick {
        return h
            .live
            .script_call(&p, ScriptCall::KeepRunning)
            .map_err(fail);
    } else if tick < m.dest_tick {
        // animationFinished: clocks[ANIMATION_END] < GameWorld.ticks.
        let end = h.live.script_clock(&p, 1).map_err(fail)?;
        if end < h.live.inner.ticks {
            h.player_animate(m.anim)?;
        }
        return h
            .live
            .script_call(&p, ScriptCall::KeepRunning)
            .map_err(fail);
    }
    // player.properties.teleportLocation = dest.
    fm::Host::set_teleport_location(h, p.node(), Some(m.dest)).map_err(fail)?;
    h.stop_executing()
}

impl Agile<'_> {
    /// The pyramid's player for a call: the player, or the one a moving
    /// block's local players loop switched to.
    fn pyramid_player(&self) -> Result<P> {
        self.p()
    }
    fn variables<T>(
        &mut self,
        f: impl FnOnce(
            &mut crate::player::owned::VariableServices<
                '_,
                std::sync::Arc<rs09_cache::archive::Archive>,
            >,
            &crate::world::player_walk::NodeHandle,
        ) -> crate::player::variables::Result<T>,
    ) -> Result<T> {
        let p = self.pyramid_player()?;
        self.live.inner.variables(&p, f).map_err(fail)
    }
    fn npc_handle(&mut self, npc: Node) -> Result<P> {
        self.live.inner.state.retain_node(npc).map(P).map_err(fail)
    }
}

impl PyramidHost for Agile<'_> {
    fn play_audio(&mut self, id: i32, delay: i32, loops: i32) -> Result<()> {
        // ContentAPI.playAudio: the AudioPacket (no location).
        let p = self.pyramid_player()?;
        self.live.inner.queue_native(
            &p,
            rs09_protocol::game::updates::synth_sound(id, loops, delay),
        );
        Ok(())
    }
    fn varp(&mut self, index: i32) -> Result<i32> {
        self.variables(|ctx, owner| crate::player::variables::get_varp(ctx, Some(owner), index))
    }
    fn set_varp(&mut self, index: i32, value: i32, save: bool) -> Result<()> {
        self.variables(|ctx, owner| {
            crate::player::variables::set_varp(ctx, Some(owner), index, value, save)
        })
    }
    fn scenery_varbit(&mut self, object_id: i32) -> Result<i32> {
        // SceneryDefinition.forId(id).getVarbitID().
        let definition = self.live.walk.scene.definitions.for_id(object_id);
        Ok(definition.read().config_file_id)
    }
    fn varbit_value(&mut self, varbit: i32) -> Result<i32> {
        self.variables(|ctx, owner| crate::player::variables::get_varbit(ctx, Some(owner), varbit))
    }
    fn varbit_start_bit(&mut self, varbit: i32) -> Result<i32> {
        self.variables(|ctx, _| {
            let definition = crate::player::variables::Context::definition(ctx, varbit)?;
            definition
                .map(|d| d.read().start_bit)
                .ok_or(crate::player::variables::Error::Null)
        })
    }
    fn static_level(&mut self, skill: i32) -> Result<i32> {
        let p = self.pyramid_player()?;
        combat_swing::Host::static_level(self.live, &p, skill).map_err(fail)
    }
    fn add_experience_unmodified(&mut self, skill: i32, xp: f64) -> Result<()> {
        let p = self.pyramid_player()?;
        let added = cp::Host::add_experience(self.live, &p, skill, xp, false);
        self.live.inner.drain(&p);
        added.map_err(fail)
    }
    fn send_dialogue_lines(&mut self, lines: &[&str]) -> Result<()> {
        // `getDialogueInterpreter().sendDialogue(lines...)`.
        let p = self.pyramid_player()?;
        let interpreter = self.live.interpreter_of(&p);
        let lines = crate::world::dialogue::Lines::new(
            lines
                .iter()
                .map(|l| Some(l.encode_utf16().collect()))
                .collect(),
        );
        let sent = interpreter.send_dialogue(self.live, Some(&lines));
        self.live.inner.drain(&p);
        sent.map(|_| ()).map_err(fail)
    }
    fn climb_to(&mut self, destination: Option<fm::Location>) -> Result<()> {
        // ClimbActionHandler.climb(player, null, destination): lock(2),
        // animate(null) (no animation), and a `Pulse(1)` that sets the
        // teleport location.
        let p = self.pyramid_player()?;
        self.lock_for(2)?;
        let handle = Shared::new(pulses::Pulse::new(
            1,
            None,
            pulses::Class::Other,
            "core.game.global.action.ClimbActionHandler$1".into(),
        ));
        self.live
            .driver
            .pulser()
            .submit(Some(handle.clone()))
            .map_err(fail)?;
        let kept = &mut self.live.round.agility.pulses;
        kept.push((handle, p.node(), Kept::Climb(destination)));
        Ok(())
    }
    fn top_grabbed(&mut self) -> Result<bool> {
        let p = self.pyramid_player()?;
        self.live
            .inner
            .with_profile(&p, |profile| profile.saved.activity.top_grabbed)
            .map_err(fail)
    }
    fn set_top_grabbed(&mut self, grabbed: bool) -> Result<()> {
        let p = self.pyramid_player()?;
        self.live
            .inner
            .with_profile(&p, |profile| profile.saved.activity.top_grabbed = grabbed)
            .map_err(fail)
    }
    fn inventory_add(&mut self, id: i32) -> Result<bool> {
        // getInventory().add(item, player): `add(item, true, -1)`; the
        // ground fallback of a full inventory is refused by name.
        let p = self.pyramid_player()?;
        let item = Shared::new(crate::inventory::item::Item::new(
            id,
            1,
            1000,
            &self.live.inner.items,
        ));
        let player = super::Node::Player(p.0.clone());
        let added = super::Ctx(self.live).with_container(
            &player,
            crate::world::packet_handlers::Container::Inventory,
            |c, defs, ctx| c.add(Some(&item), true, -1, defs, ctx),
        );
        self.live.inner.drain(&p);
        if !added.map_err(fail)? {
            return unbound(
                "Container.add(item, player)'s GroundItemManager.create (a full inventory)",
            );
        }
        Ok(true)
    }
    fn item_message(&mut self, id: i32, lines: &[&str]) -> Result<()> {
        let p = self.pyramid_player()?;
        let interpreter = self.live.interpreter_of(&p);
        let lines = crate::world::dialogue::Lines::new(
            lines
                .iter()
                .map(|l| Some(l.encode_utf16().collect()))
                .collect(),
        );
        let sent = interpreter.send_item_message_id(self.live, id, &lines);
        self.live.inner.drain(&p);
        sent.map(|_| ()).map_err(fail)
    }
    fn play_jingle(&mut self, id: i32) -> Result<()> {
        // ContentAPI.playJingle: the secondary MusicPacket.
        let p = self.pyramid_player()?;
        self.live
            .inner
            .queue_native(&p, super::super::tabs::music_frame(id, true));
        Ok(())
    }
    fn default_animations(&mut self) -> Result<()> {
        let p = self.pyramid_player()?;
        self.live
            .inner
            .canonical(&p)
            .player
            .appearance()
            .default_animations();
        Ok(())
    }
    fn set_direction(&mut self, direction: fm::Direction) -> Result<()> {
        let p = self.pyramid_player()?;
        let actor = self.live.inner.state.actor(p.node()).map_err(fail)?;
        actor.queue.state.write().entity.direction =
            rs09_game_core::direction::Direction::from_code(direction.to_integer());
        Ok(())
    }
    fn direction(&mut self) -> Result<Option<fm::Direction>> {
        let p = self.pyramid_player()?;
        let actor = self.live.inner.state.actor(p.node()).map_err(fail)?;
        let d = actor.queue.state.read().entity.direction;
        Ok(d.and_then(|d| {
            fm::Direction::ALL
                .into_iter()
                .find(|f| f.to_integer() == d.code())
        }))
    }
    fn attribute_int(&mut self, key: &str, fail_: i32) -> Result<i32> {
        let p = self.pyramid_player()?;
        match self.live.inner.attribute(p.node(), key) {
            None => Ok(fail_),
            Some(super::super::combat::Attr::Int(v)) => Ok(v),
            Some(_) => Err(Error::Cast),
        }
    }
    fn set_attribute_int(&mut self, key: &str, value: i32) -> Result<()> {
        let p = self.pyramid_player()?;
        self.live
            .inner
            .set_attribute(p.node(), key, super::super::combat::Attr::Int(value));
        Ok(())
    }
    fn movement_locked(&mut self) -> Result<bool> {
        let p = self.pyramid_player()?;
        let state = &mut self.live.inner.state;
        let locks = state.locks(&p.0).map_err(fail)?;
        locks
            .is_kind_locked(
                action_locks::Kind::Movement,
                state,
                &mut action_locks::Clock,
            )
            .map_err(fail)
    }
    fn local_players(&mut self, [x, y, z]: fm::Location, distance: i32) -> Result<Vec<Node>> {
        let players = self
            .live
            .local(
                Location::new(x, y, z),
                distance,
                crate::world::entity_regions::Select::Players,
            )
            .map_err(fail)?;
        Ok(players.into_iter().map(|n| n.node).collect())
    }
    fn switch_player(&mut self, player: Node) -> Result<Node> {
        let before = self.player();
        self.p = if self.live.inner.players.contains_key(&player) {
            Some(self.npc_handle(player)?)
        } else {
            None
        };
        Ok(before)
    }
    fn rotated_object(&mut self, [x, y, z]: fm::Location) -> Result<Option<Object>> {
        let walk = &mut self.live.walk;
        let object = walk
            .scene
            .context(&mut walk.maps)
            .object(Location::new(x, y, z), -1, -1)
            .map_err(fail)?;
        Ok(object.map(|o| {
            let o = o.read();
            Object {
                id: o.id,
                location: o.location.coordinates(),
                rotation: o.rotation,
            }
        }))
    }
    fn submit_pyramid_pulse(&mut self, pulse: PyramidPulse) -> Result<()> {
        let owner = match &pulse {
            PyramidPulse::BlockMove { block, .. } => block.read().node,
            _ => self.pyramid_player()?.node(),
        };
        // A player pulse checks its player; the moving block's checks its
        // NPC, which is always active here (the spawned block never
        // leaves), so it is made without checks.
        let checks = pulse
            .player()
            .or(match &pulse {
                PyramidPulse::BlockMove { .. } => None,
                _ => Some(owner),
            })
            .map(|n| Shared::new(vec![Some(n)]));
        let handle = Shared::new(pulses::Pulse::new(
            pulse.delay(),
            checks,
            pulses::Class::Other,
            pulse.class().into(),
        ));
        self.live
            .driver
            .pulser()
            .submit(Some(handle.clone()))
            .map_err(fail)?;
        let kept = &mut self.live.round.agility.pulses;
        kept.push((handle, owner, Kept::Pyramid(pulse)));
        Ok(())
    }
    fn trap(&mut self, at: fm::Location) -> Result<Option<Trap>> {
        if let Some(b) = self.live.walk.pyramid.moving.get(&at) {
            return Ok(Some(Trap::Moving(b.clone())));
        }
        Ok(py::BLOCK_SETS
            .iter()
            .any(|(_, tiles)| tiles.contains(&at))
            .then_some(Trap::Rolling))
    }
    fn put_trap(&mut self, at: fm::Location, trap: Trap) -> Result<()> {
        if let Trap::Moving(b) = trap {
            self.live.walk.pyramid.moving.insert(at, b);
        }
        Ok(())
    }
    fn npc_location(&mut self, npc: Node) -> Result<Option<fm::Location>> {
        Ok(self
            .live
            .inner
            .state
            .node_location(npc)
            .map_err(fail)?
            .map(|l| l.coordinates()))
    }
    fn npc_spawn(&mut self, npc: Node) -> Result<Option<fm::Location>> {
        let row = self.live.inner.npcs.rows.get(&npc).ok_or(Error::Null)?;
        Ok(row.properties.spawn.as_ref().map(|l| l.coordinates()))
    }
    fn npc_walk_reset(&mut self, npc: Node) -> Result<()> {
        self.live
            .with_walk(|world| crate::world::movement::Context::walk_reset(world, None, npc, None))
            .map_err(fail)
    }
    fn npc_add_path(&mut self, npc: Node, x: i32, y: i32) -> Result<()> {
        self.live
            .with_walk(|world| world.queue_add(npc, x, y))
            .map_err(fail)
    }
    fn npc_tick_super(&mut self, npc: Node) -> Result<()> {
        let npc = self.npc_handle(npc)?;
        self.live.npc_tick_of(&npc).map_err(fail)
    }
    fn npc_init_super(&mut self, _: Node) -> Result<()> {
        // NPC.init() ran when the spawner made the NPC (super::npcs).
        Ok(())
    }
    fn define_plugin(&mut self, class: &str) -> Result<()> {
        match class {
            py::BLOCK_NPC_CLASS => {
                // AbstractNPC's mapping: the spawned 3124 and 3125 are
                // MovingBlockNPCs; `init`'s traps are put now.
                let nodes: Vec<(usize, i32)> = self
                    .live
                    .inner
                    .npcs
                    .rows
                    .iter()
                    .filter(|(_, row)| py::BLOCK_IDS.contains(&row.id))
                    .map(|(n, row)| (*n, row.id))
                    .collect();
                for (node, id) in nodes {
                    let block = Shared::new(MovingBlock {
                        node,
                        id,
                        next_move: 0,
                        moving: false,
                    });
                    self.live.round.agility.blocks.insert(node, block.clone());
                    py::block_init(self, &block)?;
                }
                Ok(())
            }
            py::ZONE_CLASS => {
                let zone =
                    crate::world::zones::Zone::new(Some(py::ZONE_NAME), true, &[], PyramidZone);
                self.live.round.agility.pyramid_zone = Some(zone);
                py::zone_configure(self)?;
                self.live.walk.pyramid.configured = true;
                Ok(())
            }
            other => unbound(&format!("ClassScanner.definePlugin({other})")),
        }
    }
    fn zone_uid(&mut self, uid: i32) -> Result<()> {
        let zone = self
            .zone
            .clone()
            .or_else(|| self.live.round.agility.pyramid_zone.clone())
            .ok_or(Error::Null)?;
        zone.set_uid(uid);
        Ok(())
    }
    fn zone_register(&mut self, [a, b, c, d]: [i32; 4]) -> Result<()> {
        // The zone being configured (YanilleAgilityDungeon's), else the
        // pyramid's.
        let zone = self
            .zone
            .clone()
            .or_else(|| self.live.round.agility.pyramid_zone.clone())
            .ok_or(Error::Null)?;
        zone.register(self.live, &crate::world::zones::Borders::new(a, b, c, d))
            .map_err(fail)
    }
}

impl Live {
    /// A moving block's own `Pulse(1, this)`, with no player.
    fn pyramid_npc_pulse(&mut self, handle: &pulses::Handle, kept: Kept) -> Bound<bool> {
        let Kept::Pyramid(mut task) = kept else {
            return Err(bind("not a pyramid pulse"));
        };
        let mut host = Agile::new(self, None);
        let done = py::pulse(&mut host, &mut task);
        let pulses = &mut self.round.agility.pulses;
        if let Some(at) = pulses.iter().position(|(h, ..)| h.same(handle)) {
            if matches!(done, Ok(false)) {
                pulses[at].2 = Kept::Pyramid(task);
            } else {
                pulses.remove(at);
            }
        }
        self.drain_all();
        done.map_err(bind)
    }

    /// `AgilityHandler.walk(player, courseIndex, start, end, animation,
    /// experience, message, infiniteRun)` from other content (the Mage
    /// Arena's pools, super::mage_arena).
    pub fn agility_walk(&mut self, p: &P, walk: ag::Walk) -> Result<()> {
        let mut host = Agile::new(self, Some(p.clone()));
        let result = ag::walk(&mut host, walk);
        self.inner.drain(p);
        result
    }

    /// AgilityPyramidZone.move's RollingBlock: `setDirection`, then the
    /// hook's `handle(player, loc)`.
    pub fn pyramid_trap(&mut self, p: &P, at: fm::Location, dest: fm::Location) -> Result<()> {
        let mut host = Agile::new(self, Some(p.clone()));
        let result = host
            .set_direction(py::logical_direction(at, dest))
            .and_then(|()| py::rolling_block(&mut host, at).map(|_| ()));
        self.inner.drain(p);
        result
    }

    /// `NPC.tick()` of a MovingBlockNPC: `Some` when the NPC is one.
    pub fn pyramid_block_tick(&mut self, npc: &P) -> Option<crate::world::npc::Result<()>> {
        let block = self.round.agility.blocks.get(&npc.node()).cloned()?;
        let mut host = Agile::new(self, None);
        let result = py::block_tick(&mut host, &block);
        self.drain_all();
        Some(result.map_err(|e| crate::world::npc::Error::Binding(format!("{e:?}"))))
    }
}

impl Agile<'_> {
    /// The live player as an inventory node.
    fn inventory<T>(
        &mut self,
        f: impl FnOnce(
            &mut crate::inventory::container::Container,
            &crate::definitions::item::Registry,
            &mut crate::inventory::player_binding::Context<
                '_,
                '_,
                crate::player::owned::Services<'_>,
            >,
        ) -> crate::inventory::Result<T>,
    ) -> Result<T> {
        let p = self.p()?;
        let player = super::Node::Player(p.0.clone());
        let done = super::Ctx(self.live).with_container(
            &player,
            crate::world::packet_handlers::Container::Inventory,
            f,
        );
        self.live.inner.drain(&p);
        done.map_err(fail)
    }
    /// `new Item(id, amount)`.
    fn item(&self, id: i32, amount: i32) -> Shared<crate::inventory::item::Item> {
        Shared::new(crate::inventory::item::Item::new(
            id,
            amount,
            1000,
            &self.live.inner.items,
        ))
    }
    /// The scene object at a location (`RegionManager.getObject(l)`).
    fn scene_object(&mut self, at: fm::Location) -> Result<Option<doors::Handle>> {
        let walk = &mut self.live.walk;
        walk.scene
            .context(&mut walk.maps)
            .object(loc(at), -1, -1)
            .map_err(fail)
    }
}

/// HintIconManager over the live world with a Location as the target node.
pub(in crate::world::live) struct LocationIcons<'a>(pub &'a mut Live);
impl crate::world::player_managers::hint_icons::Host for LocationIcons<'_> {
    type Player = P;
    type Entity = crate::world::player_walk::NodeHandle;
    type Node = fm::Location;
    fn hint_icons(
        &mut self,
        player: &P,
    ) -> crate::world::player_managers::Result<
        &mut crate::world::player_managers::hint_icons::HintIconManager<P>,
    > {
        crate::world::player_managers::hint_icons::Host::hint_icons(self.0, player)
    }
    fn index(
        &mut self,
        entity: &crate::world::player_walk::NodeHandle,
    ) -> crate::world::player_managers::Result<i32> {
        crate::world::player_managers::hint_icons::Host::index(self.0, entity)
    }
    fn node_location(
        &mut self,
        node: &fm::Location,
    ) -> crate::world::player_managers::Result<Option<[i32; 3]>> {
        // A Location is its own location.
        Ok(Some(*node))
    }
    fn send(
        &mut self,
        player: &P,
        frame: rs09_protocol::game::Frame,
    ) -> crate::world::player_managers::Result<()> {
        crate::world::player_managers::hint_icons::Host::send(self.0, player, frame)
    }
}

impl BrimHost for Agile<'_> {
    fn karamja_glove(&mut self) -> Result<i32> {
        let p = self.p()?;
        super::super::subclasses::with_diaries(self.live, &p, |h, owner| {
            diary::karamja_glove(h, owner)
        })
        .map_err(fail)
    }
    fn attribute_bool(&mut self, key: &str, fail_: bool) -> Result<bool> {
        let p = self.p()?;
        match self.live.inner.attribute(p.node(), key) {
            None => Ok(fail_),
            Some(super::super::combat::Attr::Bool(v)) => Ok(v),
            Some(_) => Err(Error::Cast),
        }
    }
    fn set_attribute_bool(&mut self, key: &str, value: bool) -> Result<()> {
        let p = self.p()?;
        self.live
            .inner
            .set_attribute(p.node(), key, super::super::combat::Attr::Bool(value));
        Ok(())
    }
    fn remove_attribute(&mut self, key: &str) -> Result<()> {
        let p = self.p()?;
        self.live.inner.remove_attribute(p.node(), key);
        Ok(())
    }
    fn randomize(&mut self, value: i32) -> Result<i32> {
        // RandomFunction.randomize(value): RANDOM.nextInt(value), 0 below 1.
        if value < 1 {
            return Ok(0);
        }
        self.live
            .inner
            .generators
            .shared_next_int(value)
            .ok_or_else(|| Error::Binding("RandomFunction.randomize bound".into()))
    }
    fn remove_hint_icon(&mut self, slot: i32) -> Result<()> {
        let p = self.p()?;
        crate::world::player_managers::hint_icons::remove(self.live, &p, slot).map_err(fail)
    }
    fn height_hint_icon(&mut self, target: Option<fm::Location>, height: i32) -> Result<i32> {
        use crate::world::player_managers::hint_icons::{self as hi, Target};
        let p = self.p()?;
        let target = target.map(Target::Node);
        hi::register_height(&mut LocationIcons(self.live), &p, target.as_ref(), height)
            .map_err(fail)
    }
    fn open_overlay(&mut self, id: i32) -> Result<()> {
        gr::Host::open_overlay(self, id)
    }
    fn close_overlay(&mut self) -> Result<()> {
        gr::Host::close_overlay(self)
    }
    fn climb_animated(&mut self, animation: i32, destination: fm::Location) -> Result<()> {
        // ClimbActionHandler.climb(player, animation, destination): lock(2),
        // animate, and a `Pulse(1)` that sets the teleport location.
        let p = self.p()?;
        self.lock_for(2)?;
        self.player_animate(animation)?;
        let handle = Shared::new(pulses::Pulse::new(
            1,
            None,
            pulses::Class::Other,
            "core.game.global.action.ClimbActionHandler$1".into(),
        ));
        self.live
            .driver
            .pulser()
            .submit(Some(handle.clone()))
            .map_err(fail)?;
        let kept = &mut self.live.round.agility.pulses;
        kept.push((handle, p.node(), Kept::Climb(Some(destination))));
        Ok(())
    }
    fn inventory_add_amount(&mut self, id: i32, amount: i32) -> Result<bool> {
        // `getInventory().add(item)`: Container.add(Item...).
        let item = self.item(id, amount);
        let items = Shared::new(vec![Some(item)]);
        self.inventory(|c, defs, ctx| c.add_many(&items, defs, ctx))
    }
    fn ground_item(&mut self, id: i32, amount: i32, at: fm::Location) -> Result<()> {
        // GroundItemManager.create(new GroundItem(item, location, player)).
        let p = self.p()?;
        let item = self.item(id, amount);
        self.live
            .ground_create(item, Some(loc(at)), Some(p.0.clone()))
            .map(|_| ())
            .map_err(fail)
    }
    fn inventory_contains(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.inventory(|c, _, _| Ok(c.contains(id, amount)))
    }
    fn inventory_contains_item(&mut self, id: i32, amount: i32) -> Result<bool> {
        let item = self.item(id, amount);
        self.inventory(|c, _, _| c.contains_item(Some(&item)))
    }
    fn inventory_remove(&mut self, id: i32, amount: i32) -> Result<bool> {
        // `getInventory().remove(item)`: Container.remove(Item...).
        let item = self.item(id, amount);
        let items = Shared::new(vec![Some(item)]);
        self.inventory(|c, defs, ctx| c.remove_many(&items, defs, ctx))
    }
    fn item_name(&mut self, id: i32) -> Result<String> {
        // `getName()`: the definition's name; a null name concatenates as
        // "null".
        let name = self.live.inner.items.for_id(id).read().name.clone();
        Ok(name.unwrap_or_else(|| "null".into()))
    }
    fn zone_region(&mut self, region: i32) -> Result<()> {
        let zone = self.zone.clone().ok_or(Error::Null)?;
        zone.register_region(self.live, region).map_err(fail)
    }
    fn region_active(&mut self, region: i32) -> Result<bool> {
        let region = self.live.walk.scene.region(region);
        Ok(crate::world::region_activity::is_active(&region))
    }
    fn region_players(&mut self, region: i32, plane: i32) -> Result<Vec<Node>> {
        // Region.assemblePlayerList(z): the players on that plane of the
        // region (by node here: the plane lists' order is the order the
        // players entered it, which no answer here depends on but the
        // order of their dispensers' draws).
        let mut players = Vec::new();
        let nodes: Vec<usize> = self.live.inner.players.keys().copied().collect();
        for node in nodes {
            let Some(at) = self.live.inner.state.node_location(node).map_err(fail)? else {
                continue;
            };
            let [x, y, z] = at.coordinates();
            if z == plane && ((x >> 6) << 8 | (y >> 6)) == region {
                players.push(node);
            }
        }
        Ok(players)
    }
    fn placed_object(&mut self, at: fm::Location) -> Result<Option<Placed>> {
        let Some(object) = self.scene_object(at)? else {
            return Ok(None);
        };
        let placed = {
            let o = object.read();
            Placed {
                id: o.id,
                location: o.location.coordinates(),
                kind: o.shape,
                rotation: o.rotation,
            }
        };
        self.placed.insert(at, object);
        Ok(Some(placed))
    }
    fn replace_object(
        &mut self,
        remove: Placed,
        id: i32,
        rotation: i32,
        kind: i32,
        ticks: Option<i32>,
    ) -> Result<bool> {
        // SceneryBuilder.replace(remove, remove.transform(id, rotation,
        // type)[, ticks]).
        use crate::world::scenery::{self as builder, ReplaceMode};
        let object = self
            .placed
            .get(&remove.location)
            .cloned()
            .ok_or_else(|| Error::Binding("a replaced object nobody looked up".into()))?;
        let walk = &mut self.live.walk;
        let construct = crate::world::scenery_node::construct(
            &mut walk.scene.definitions,
            id,
            loc(remove.location),
            kind,
            rotation,
            false,
        )
        .map_err(fail)?;
        let mode = match ticks {
            Some(ticks) => ReplaceMode::Temporary { clip: true, ticks },
            None => ReplaceMode::Swap {
                clip: true,
                permanent: false,
            },
        };
        let mut world = walk.scene.context(&mut walk.maps);
        builder::replace(&mut world, Some(&object), Some(&construct), mode).map_err(fail)
    }
    fn charge(&mut self, object: br::Object) -> Result<i32> {
        let handle = match self
            .object
            .clone()
            .filter(|o| o.read().location.coordinates() == object.location)
        {
            Some(h) => h,
            None => self.scene_object(object.location)?.ok_or(Error::Null)?,
        };
        let charge = handle.read().charge;
        Ok(charge)
    }
    fn set_charge(&mut self, object: Placed, charge: i32) -> Result<()> {
        let handle = self
            .placed
            .get(&object.location)
            .cloned()
            .ok_or(Error::Null)?;
        handle.write().charge = charge;
        Ok(())
    }
    fn submit_brim_pulse(&mut self, pulse: BrimPulse) -> Result<()> {
        // `new Pulse(delay[, player])` on `GameWorld.getPulser()`; the
        // arena's own pulse has neither player nor node.
        let owner = match pulse {
            BrimPulse::Arena => usize::MAX,
            _ => self.p()?.node(),
        };
        let checks = pulse.has_node().then(|| Shared::new(vec![Some(owner)]));
        let handle = Shared::new(pulses::Pulse::new(
            pulse.delay(),
            checks,
            pulses::Class::Other,
            format!("content.global.skill.agility.brimhaven.{}", pulse.class()),
        ));
        self.live
            .driver
            .pulser()
            .submit(Some(handle.clone()))
            .map_err(fail)?;
        let kept = &mut self.live.round.agility.pulses;
        kept.push((handle, owner, Kept::Brim(pulse)));
        Ok(())
    }
    fn brim_trap(&mut self, at: fm::Location) -> Result<Option<br::Trap>> {
        Ok(self.live.walk.brim.traps.get(&at).copied())
    }
    fn put_brim_trap(&mut self, at: fm::Location, trap: br::Trap) -> Result<()> {
        self.live.walk.brim.traps.insert(at, trap);
        Ok(())
    }
    fn dispenser(&mut self, index: i32) -> Result<Option<fm::Location>> {
        usize::try_from(index)
            .ok()
            .and_then(|i| self.live.round.agility.dispensers.get(i).copied())
            .ok_or(Error::Index)
    }
    fn set_dispenser(&mut self, index: usize, at: fm::Location) -> Result<()> {
        let slot = self
            .live
            .round
            .agility
            .dispensers
            .get_mut(index)
            .ok_or(Error::Index)?;
        *slot = Some(at);
        Ok(())
    }
    fn saw_blade_active(&mut self) -> Result<bool> {
        Ok(self.live.walk.brim.saw)
    }
    fn set_saw_blade_active(&mut self, active: bool) -> Result<()> {
        self.live.walk.brim.saw = active;
        Ok(())
    }
    fn pulse_clear(&mut self) -> Result<()> {
        let p = self.p()?;
        cp::Host::pulse_manager_clear(self.live, &p).map_err(fail)
    }
    fn moving_pulse(&mut self) -> Result<bool> {
        let p = self.p()?;
        cp::Host::pulse_manager_is_moving(self.live, &p).map_err(fail)
    }
    fn clear_minimap_flag(&mut self) -> Result<()> {
        let p = self.p()?;
        self.live.inner.queue_native(
            &p,
            rs09_protocol::game::Frame {
                opcode: 153,
                payload: vec![],
            },
        );
        Ok(())
    }
    fn camera(
        &mut self,
        kind: br::Camera,
        x: i32,
        y: i32,
        height: i32,
        speed: i32,
        zoom_speed: i32,
    ) -> Result<()> {
        // PacketRepository.send(CameraViewPacket, CameraContext(...)).
        use crate::world::command_packets::{self as packets, CameraType};
        let p = self.p()?;
        let kind = match kind {
            br::Camera::Position => CameraType::Position,
            br::Camera::Rotation => CameraType::Rotation,
            br::Camera::Reset => CameraType::Reset,
        };
        let counter = self
            .live
            .inner
            .canonical(&p)
            .player
            .manager()
            .packet_count(1);
        let last_scene = self
            .live
            .inner
            .state
            .actor(p.node())
            .map_err(fail)?
            .queue
            .state
            .read()
            .entity
            .last_scene
            .as_ref()
            .map(Location::coordinates);
        let frame = packets::camera(
            packets::Camera {
                kind,
                x,
                y,
                height,
                speed,
                zoom_speed,
            },
            counter,
            last_scene,
        )
        .map_err(fail)?;
        self.live.inner.queue_native(&p, frame);
        Ok(())
    }
    fn projectile(&mut self, start: fm::Location, end: fm::Location, args: [i32; 7]) -> Result<()> {
        // Projectile.create(start, end, ...).send().
        let [
            id,
            start_height,
            end_height,
            start_delay,
            speed,
            angle,
            distance,
        ] = args;
        self.live
            .projectile_send(crate::world::live::combat::projectiles::Projectile {
                source_location: Some(loc(start)),
                victim: None,
                end_location: Some(loc(end)),
                id,
                start_height,
                end_height,
                start_delay,
                speed,
                angle,
                distance,
            })
            .map_err(fail)
    }
    fn graphics_at(&mut self, id: i32, at: fm::Location) -> Result<()> {
        unbound(&format!(
            "Graphics.send({id}) at the location {at:?} (GraphicUpdateFlag at a location)"
        ))
    }
    fn animate_delayed(&mut self, id: i32, delay: i32) -> Result<()> {
        self.animate_after(&ag::animation(id), delay)
    }
    fn update_level(&mut self, skill: i32, amount: i32, maximum: i32) -> Result<()> {
        let p = self.p()?;
        cp::Host::update_level(self.live, &p, skill, amount, maximum)
            .map(|_| ())
            .map_err(fail)
    }
    fn component_plugin(&mut self, id: i32) -> Result<()> {
        self.live.inner.registry.for_id(id).write().plugin =
            Some(crate::world::component_objects::Plugin::new(TicketPlugin));
        Ok(())
    }
}

impl Live {
    /// BrimhavenArena's `Pulse(1)` of `configure`, with no player.
    fn brim_arena_pulse(&mut self) -> Bound<bool> {
        let mut host = Agile::new(self, None);
        let done = br::pulse(&mut host, &mut BrimPulse::Arena);
        self.drain_all();
        done.map_err(bind)
    }

    /// BrimhavenArena.move reached a trap: the zone's `move` with the whole
    /// world (its answer was given to the walking queue).
    pub fn brim_trap(&mut self, p: &P, at: fm::Location, dest: fm::Location) -> Result<()> {
        let mut host = Agile::new(self, Some(p.clone()));
        let result = br::arena_move(&mut host, at, dest).map(|_| ());
        self.inner.drain(p);
        result
    }

    /// BrimhavenArena.interact's body for a scenery it takes.
    pub fn brim_interact(&mut self, p: &P, object: &doors::Handle) -> Result<()> {
        let target = {
            let o = object.read();
            br::Object {
                id: o.id,
                location: o.location.coordinates(),
                rotation: o.rotation,
            }
        };
        let mut host = Agile::new(self, Some(p.clone()));
        host.object = Some(object.clone());
        let result = br::arena_interact(&mut host, Some(target)).map(|_| ());
        self.inner.drain(p);
        result
    }

    /// AgilityTicketInterface.handle(player, component, opcode, button, ...).
    pub fn agility_ticket_button(&mut self, p: &P, button: i32) -> Bound<bool> {
        let mut host = Agile::new(self, Some(p.clone()));
        let result = br::ticket_handle(&mut host, button);
        self.inner.drain(p);
        result.map_err(bind)
    }

    /// BrimhavenListeners' `defineListeners()`: its eight `on` handlers,
    /// in source order.
    fn install_brimhaven_listeners(&mut self) -> Result<()> {
        use crate::world::interaction_listeners::{Function, FunctionKind, Kind};
        let handlers: [(i32, Kind, &str, BrimListener); 8] = [
            (3618, Kind::Scenery, "climb-up", BrimListener::ExitLadder),
            (
                3617,
                Kind::Scenery,
                "climb-down",
                BrimListener::EntranceLadder,
            ),
            (437, Kind::Npc, "talk-to", BrimListener::IzzyTalk),
            (437, Kind::Npc, "pay", BrimListener::IzzyPay),
            (1055, Kind::Npc, "talk-to", BrimListener::JackieTalk),
            (1055, Kind::Npc, "trade", BrimListener::JackieTrade),
            (1591, Kind::Scenery, "open", BrimListener::RearDoor),
            (1178, Kind::Npc, "fish", BrimListener::KarambwanSpot),
        ];
        let registry = self.item_actions.listeners.clone();
        for (n, (id, kind, option, handler)) in handlers.into_iter().enumerate() {
            let lambda = format!("{BRIM_LISTENERS}$defineListeners${}", n + 1);
            let function = Function::new(FunctionKind::On, lambda, handler);
            let texts = vec![option.encode_utf16().collect::<Vec<u16>>()];
            let ctx = super::Ctx(self);
            registry
                .add_ids(&ctx, &[id], kind.ordinal(), &texts, function)
                .map_err(fail)?;
        }
        Ok(())
    }

    /// One of BrimhavenListeners' handlers at its arrival.
    pub fn brim_listener_on(
        &mut self,
        listener: BrimListener,
        player: &P,
        node: &super::Node,
    ) -> Bound<bool> {
        use crate::world::brimhaven_dialogues::Dialogue;
        // `openDialogue(player, file, node)` for the NPC options;
        // `openDialogue(player, CapnIzzyDialogue(1))` (no NPC) for the
        // ladder without the fee (super::brimhaven_dialogues).
        let file = match listener {
            BrimListener::IzzyTalk => Some(Dialogue::Izzy(0)),
            BrimListener::IzzyPay => Some(Dialogue::Izzy(2)),
            BrimListener::JackieTalk => Some(Dialogue::Jackie),
            _ => None,
        };
        if let Some(dialogue) = file {
            let super::Node::Npc(npc) = node else {
                return Err(bind(Error::Cast));
            };
            self.open_brimhaven_dialogue(player, dialogue, Some(&P(npc.clone())))
                .map_err(|e| bind(Error::Binding(format!("{e:?}"))))?;
            return Ok(true);
        }
        let mut host = Agile::new(self, Some(player.clone()));
        let result = brim_listener(&mut host, listener);
        self.inner.drain(player);
        if matches!(result, Ok(BrimEnd::IzzyLadder)) {
            self.open_brimhaven_dialogue(player, Dialogue::Izzy(1), None)
                .map_err(|e| bind(Error::Binding(format!("{e:?}"))))?;
        }
        result.map(|_| true).map_err(bind)
    }
}

/// How a BrimhavenListeners lambda's body ends: always `true`;
/// `IzzyLadder` when it opens CapnIzzyDialogue(1), which the caller does
/// once this host is gone.
enum BrimEnd {
    Done,
    IzzyLadder,
}

/// A BrimhavenListeners lambda's body (the three NPC dialogue options open
/// their file in `brim_listener_on`).
fn brim_listener(h: &mut Agile<'_>, listener: BrimListener) -> Result<BrimEnd> {
    match listener {
        BrimListener::ExitLadder => {
            // ClimbActionHandler.climb(player, CLIMB_UP, AGILITY_ARENA_HUT).
            h.climb_animated(828, [2809, 3193, 0])?;
        }
        BrimListener::EntranceLadder => {
            if !h.attribute_bool("capn_izzy", false)? {
                return Ok(BrimEnd::IzzyLadder);
            }
            h.climb_animated(827, [2805, 9589, 3])?;
            BrimHost::remove_attribute(h, "capn_izzy")?;
        }
        BrimListener::IzzyTalk | BrimListener::IzzyPay | BrimListener::JackieTalk => {
            // Opened in brim_listener_on, never here.
            return Err(Error::Binding("a dialogue file's listener".into()));
        }
        BrimListener::JackieTrade => {
            // openInterface(player, Components.AGILITYARENA_TRADE_6).
            let p = h.p()?;
            h.live
                .with_world_ui(&p, |ui, m| {
                    let c = crate::world::interfaces::Context::component(ui, br::EXCHANGE)?;
                    crate::world::interfaces::open(ui, m, Some(c)).map(|_| ())
                })
                .map_err(fail)?;
        }
        BrimListener::RearDoor => {
            h.message("You try and open the door...")?;
            h.message("The door is locked tight, I can't open it.")?;
        }
        BrimListener::KarambwanSpot => {
            return unbound("sendNPCDialogue(player, LUBUFU_1171, ..., FURIOUS)");
        }
    }
    Ok(BrimEnd::Done)
}

/// ContentAPI calls of another content port (super::puro) that the
/// grapples' host already binds, for one player.
#[derive(Clone, Copy, Debug)]
pub enum PlayerCall {
    /// `forceMove(player, start, dest, startArrive, destArrive, null, anim)`.
    ForceMove {
        start: fm::Location,
        dest: fm::Location,
        start_arrive: i32,
        dest_arrive: i32,
        anim: i32,
    },
    /// `getInterfaceManager().openOverlay(new Component(id))`.
    OpenOverlay(i32),
    /// `getInterfaceManager().closeOverlay()`.
    CloseOverlay,
    /// `getInterfaceManager().close()`.
    CloseInterface,
    /// `PacketRepository.send(MinimapState, ...)`.
    MinimapState(i32),
}

impl Live {
    /// Runs one [`PlayerCall`] through the grapples' host.
    pub fn content_player_call(
        &mut self,
        p: &P,
        call: PlayerCall,
    ) -> std::result::Result<(), String> {
        let mut host = Agile::new(self, Some(p.clone()));
        let done = match call {
            PlayerCall::ForceMove {
                start,
                dest,
                start_arrive,
                dest_arrive,
                anim,
            } => gr::Host::force_move(
                &mut host,
                start,
                dest,
                start_arrive,
                dest_arrive,
                None,
                anim,
            ),
            PlayerCall::OpenOverlay(id) => gr::Host::open_overlay(&mut host, id),
            PlayerCall::CloseOverlay => gr::Host::close_overlay(&mut host),
            PlayerCall::CloseInterface => gr::Host::close_interface(&mut host),
            PlayerCall::MinimapState(state) => gr::Host::minimap_state(&mut host, state),
        };
        self.inner.drain(p);
        done.map_err(|e| format!("{e:?}"))
    }
}

impl Live {
    /// ContentAPI `forceMove(player, start, dest, startArrive, destArrive,
    /// anim = anim)` with no direction or callback, for other bindings
    /// (super::brewing).
    pub(in crate::world::live) fn content_force_move_plain(
        &mut self,
        p: &P,
        start: fm::Location,
        dest: fm::Location,
        start_arrive: i32,
        dest_arrive: i32,
        anim: i32,
    ) -> Result<()> {
        let mut host = Agile::new(self, Some(p.clone()));
        gr::Host::force_move(
            &mut host,
            start,
            dest,
            start_arrive,
            dest_arrive,
            None,
            anim,
        )
    }
    /// `entity.animate(Animation.create(id), delay)`: a world pulse of
    /// that delay that animates.
    pub(in crate::world::live) fn animate_after_delay(
        &mut self,
        p: &P,
        id: i32,
        delay: i32,
    ) -> Result<()> {
        let mut host = Agile::new(self, Some(p.clone()));
        host.animate_after(&ag::animation(id), delay)
    }
    /// ContentAPI `forceWalk(player, dest, "smart" or "dumb")`.
    pub(in crate::world::live) fn content_force_walk(
        &mut self,
        p: &P,
        dest: fm::Location,
        kind: &str,
    ) -> Result<()> {
        let mut host = Agile::new(self, Some(p.clone()));
        gr::Host::api_force_walk(&mut host, dest, kind)
    }
    /// ContentAPI `face(player, location)`: `faceLocation`.
    pub(in crate::world::live) fn content_face_location(
        &mut self,
        p: &P,
        at: fm::Location,
    ) -> Result<()> {
        let mut host = Agile::new(self, Some(p.clone()));
        host.face_location(at)
    }
}

impl Live {
    /// `AgilityHandler.walk(player, -1, start, end, Animation(anim), 0.0,
    /// null)` for content outside the courses (MageTrainingArenaPlugin's
    /// maze guardian passage, super::mta).
    pub fn content_agility_walk(
        &mut self,
        p: &P,
        start: fm::Location,
        end: fm::Location,
        animation: i32,
    ) -> std::result::Result<(), String> {
        let mut h = Agile::new(self, Some(p.clone()));
        ag::walk(
            &mut h,
            ag::Walk {
                course_index: -1,
                start,
                end,
                animation: Some(animation),
                experience: 0.0,
                message: None,
                infinite_run: false,
            },
        )
        .map_err(|e| format!("AgilityHandler.walk: {e:?}"))
    }
}
