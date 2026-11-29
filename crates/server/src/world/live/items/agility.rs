//! Agility in the live world (`world::agility`, whose library has the JVM
//! corpus `fixtures/agility`; this binding has none): GnomeStrongholdCourse
//! as the option handler of its ten obstacles' scenery definitions, its
//! `getDestination`, the five gnome trainers of `configure`, the
//! AgilityHandler pulses and ForceMovement subclasses on the world pulser,
//! the player's course extension and the "forcewalk" and "agility" logout
//! listeners.
//!
//! Joined: the location, the walking queue (`reset`, `addPath(x, y,
//! runDisabled)` and its size), the impact handler's disabled ticks, the
//! ForceMove mask (`prepared_masks`), `updateRegion`, the teleport location,
//! the locks, the animator, the render animation and appearance sync, the
//! run energy, messages, the dynamic level, experience, the face mask, NPC
//! creation and force chat, and the world ticks.
//!
//! Not bound, and refused by name: AgilityHandler.walk's MovementPulse to
//! the start tile (a player who is not on it), and the members only the
//! failing obstacles of other courses reach (`fail`, `failWalk`,
//! `hasFailed`, impacts, `Math.random`, the instant teleport). The Gnome
//! course never fails.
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
        animation::{Animation, Priority as AnimPriority},
        combat_pulse::{self as cp, impact},
        combat_swing,
        doors::{self, Location},
        force_movement::{self as fm, AnimationHandle, ForceMoveCtx, Node, Priority, Statics},
    },
};
use std::collections::BTreeMap;

/// The anonymous classes' names (`getClass().getName()`), for the pulse
/// runner's metrics.
const HANDLER: &str = "content.global.skill.agility.AgilityHandler";

/// The GnomeStrongholdCourse object on its scenery definitions.
#[derive(Clone, Copy, Debug)]
pub struct GnomePlugin;
impl option_handler::NativeOptionHandler for GnomePlugin {}

/// What a submitted world pulse of this binding is.
#[derive(Clone)]
enum Kept {
    Pulse(AgilityPulse),
    Movement(AgilityMovement),
}

/// The state of agility in this world.
#[derive(Default)]
pub struct AgilityWorld {
    /// The plugin (`this` of `newInstance`).
    pub plugin: Option<option_handler::Handle>,
    /// `TRAINERS`: the gnome trainers' NPC nodes.
    trainers: [Option<usize>; 5],
    /// `USED_PIPES`.
    used_pipes: [i32; 2],
    /// ForceMovement's `WALK_ANIMATION`.
    statics: Option<Statics>,
    /// `player.getExtension(AgilityCourse.class)`, by player.
    courses: BTreeMap<usize, CourseHandle>,
    /// `player.logoutListeners` of this content, by player and key.
    logout: BTreeMap<usize, BTreeMap<String, Logout>>,
    /// The world pulses with their player.
    pulses: Vec<(pulses::Handle, usize, Kept)>,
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
}
impl Agile<'_> {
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
    fn submit(&mut self, _: &fm::Handle) -> pulses::Result<()> {
        // ForceMovement.run(): the handler submits its own movements.
        Err(pulses::Error::Binding(
            "ForceMovement.run (not called by AgilityHandler)".into(),
        ))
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
        unbound("AgilityCourse.getHitAmount (no Gnome obstacle fails)")
    }
    fn random(&mut self) -> Result<f64> {
        unbound("AgilityHandler.hasFailed (no Gnome obstacle fails)")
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
    fn impact(&mut self, _: i32) -> Result<()> {
        unbound("ContentAPI.impact of a failed obstacle (no Gnome obstacle fails)")
    }
    fn force_animate(&mut self, _: i32, _: Priority) -> Result<()> {
        unbound("AgilityHandler.fail's forced animation (no Gnome obstacle fails)")
    }
    fn animation_duration(&mut self, _: i32) -> Result<i32> {
        unbound("AgilityHandler.fail's animation duration (no Gnome obstacle fails)")
    }
    fn teleport(&mut self, _: fm::Location) -> Result<bool> {
        unbound("AgilityHandler.fail's instant teleport (no Gnome obstacle fails)")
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
            AgilityPulse::Approach { .. } => {
                return unbound("AgilityHandler.walk's MovementPulse as a world pulse");
            }
        };
        let handle = Shared::new(pulses::Pulse::new(
            delay,
            checks.then(|| Shared::new(vec![Some(p.node())])),
            pulses::Class::Other,
            format!("{HANDLER}{class}"),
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
    fn run_approach(&mut self, _: AgilityPulse) -> Result<()> {
        unbound(
            "AgilityHandler.walk's MovementPulse to the obstacle's start tile (the player is not on it)",
        )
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
            .live
            .round
            .agility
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
}

impl Live {
    /// `GnomeStrongholdCourse.newInstance(null)`: `configure()`, if the
    /// class scan names it.
    pub fn install_agility(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.initializable");
        if !scanned.contains(&ag::GNOME_CLASS) {
            return Ok(());
        }
        let world = &mut self.round.agility;
        world.plugin = Some(option_handler::Handler::new(ag::GNOME_CLASS, GnomePlugin));
        world.statics = Some(Statics::default());
        ag::gnome_configure(&mut Agile {
            live: self,
            p: None,
        })
        .map_err(|e| format!("GnomeStrongholdCourse.configure: {e:?}"))
    }

    /// `GnomeStrongholdCourse.handle(player, node, option)`.
    pub fn agility_handle(&mut self, player: &P, object: &doors::Handle) -> Bound<bool> {
        let scenery = {
            let o = object.read();
            Scenery {
                id: o.id,
                location: o.location.coordinates(),
            }
        };
        let mut host = Agile {
            live: self,
            p: Some(player.clone()),
        };
        let result = ag::gnome_handle(&mut host, scenery);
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
        let Some(p) = self.agility_owner(owner) else {
            // The player left: its logout listeners already placed it.
            self.round.agility.pulses.remove(at);
            return Some(Ok(true));
        };
        let mut host = Agile {
            live: self,
            p: Some(p.clone()),
        };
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
        };
        self.inner.drain(&p);
        Some(result.map_err(bind))
    }

    /// An agility movement the runner stops: the subclass's `stop()`.
    pub fn agility_pulse_stop(&mut self, pulse: &pulses::Handle) -> Option<Bound<()>> {
        let pulses = &mut self.round.agility.pulses;
        let at = pulses.iter().position(|(h, ..)| h.same(pulse))?;
        let Kept::Movement(m) = pulses[at].2.clone() else {
            // An agility Pulse keeps the base stop.
            pulses.remove(at);
            pulses::stop_base(pulse);
            return Some(Ok(()));
        };
        let owner = pulses.remove(at).1;
        let Some(p) = self.agility_owner(owner) else {
            pulses::stop_base(pulse);
            return Some(Ok(()));
        };
        let mut host = Agile {
            live: self,
            p: Some(p.clone()),
        };
        let stopped = ag::movement_stop(&mut host, &m);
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
        let mut host = Agile {
            live: self,
            p: Some(p.clone()),
        };
        for action in listeners.values() {
            ag::logout(&mut host, action).map_err(|e| format!("{e:?}"))?;
        }
        Ok(())
    }
}
