//! The activity and cutscene framework (`world::activities`) installed in
//! the live world, with its first content: `FluffyCutscene` and its
//! `FluffyDialogue` (`world::summoning::fluffy`), the Wolf Whistle cutscene.
//!
//! [`Live`] is `activities::Host` (it is already the zones and dynamic
//! region host): `DynamicRegion.create` is `dynamic_region::create` on the
//! scene (the template's NPCs copied after the build, see
//! [`ActivityBuild`]), the minimap packet `dynamic_scene::minimap_state`,
//! the tabs, overlay and close `world::interfaces`, attributes the player's
//! canonical store (an NPC's in [`ActivityWorld::npc_attributes`]). The
//! activity pulses go to the world pulser and dispatch by identity
//! ([`Live::activity_pulse_body`], [`Live::activity_pulse_stop`]).
//!
//! The Kotlin `Cutscene` utility's own services (PlayerCamera, the
//! ContentAPI dialogue functions, dialogue actions, logout listeners, the
//! SelfDeath hook, AntiMacro, `new NPC`, the movement pulse, scenery
//! lookups) are refused by name: no Kotlin cutscene content is ported, so
//! none is reached. Only `CutscenePlugin` content runs.
use super::{P, host::Live};
use crate::player::attributes::AttributeValue;
use crate::pulses;
use crate::world::{
    activities::{
        self as act, Error, Level, Result, cutscene,
        plugin::{self, Content, Core},
    },
    dialogue::{self as d, Arg as DArg, Plugin, PluginBody},
    doors::{Handle as Scenery, Location},
    dynamic_region,
    player_walk::{Node, NodeHandle},
    region,
    summoning::fluffy::{self, Camera, Loc},
    zones::{self, Zone},
};
use std::{any::Any, collections::HashMap, sync::Arc};

/// The framework's world state.
#[derive(Default)]
pub struct ActivityWorld {
    pub manager: act::manager::Manager<Live>,
    pub pulses: act::Pulses<Live>,
    /// FluffyDialogue's running pulses.
    pub fluffy: Vec<(pulses::Handle, fluffy::Pulse<Live>)>,
    /// `SpiritWolfNPC.cutscene` of each spirit wolf summoned during the
    /// cutscene, by the familiar's NPC.
    pub wolves: HashMap<Node, CutRef>,
    /// Attributes the framework sets on NPCs (the "activity" attribute of
    /// a familiar entering the zone).
    pub npc_attributes: HashMap<(Node, String), AttributeValue>,
}

/// A CutscenePlugin object: the zone (what `configure` and the zone
/// calls need) or only its core (what the framework hands content).
#[derive(Clone)]
pub enum CutRef {
    Zone(Zone<Live>),
    Core(Arc<Core<Live>>),
}
impl CutRef {
    pub fn core(&self) -> Result<Arc<Core<Live>>> {
        match self {
            Self::Zone(z) => plugin::core(z),
            Self::Core(c) => Ok(c.clone()),
        }
    }
}
impl std::fmt::Display for CutRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", fluffy::NAME)
    }
}
/// The "wolf-dial" attribute's value: the FluffyDialogue object.
#[derive(Clone)]
pub struct DialogueRef(pub Plugin<Live>);
impl std::fmt::Display for DialogueRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "FluffyDialogue")
    }
}

fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}
fn refuse<T>(what: &str) -> Result<T> {
    Err(Error::Binding(format!(
        "{}{what} (the Kotlin Cutscene utility: no Kotlin cutscene content is ported)",
        crate::world::content::REFUSED
    )))
}
fn coords(l: &Location) -> Loc {
    l.coordinates()
}
fn location(l: Loc) -> Location {
    Location::new(l[0], l[1], l[2])
}

/// `DynamicRegion.create`'s services over the live scene. A template NPC's
/// location is read from the world before the build; its copy
/// (`NPC.create(id, location, direction)` with the flags, then `init()`)
/// is made by [`Live::finish_copies`] right after the build returns, since
/// the build holds the scene.
#[derive(Default)]
pub struct ActivityBuild {
    log: Vec<String>,
    locations: HashMap<Node, Location>,
    copies: Vec<(NodeHandle, Location)>,
}
impl<A: crate::world::scene::Assets> dynamic_region::Build<A> for ActivityBuild {
    fn update_scene_graph(
        &mut self,
        _: &mut crate::world::scene::Scene<A>,
        _: &NodeHandle,
    ) -> zones::Result<()> {
        Err(zones::Error::Binding(
            "a new activity region holds no player".into(),
        ))
    }
    fn npc_location(
        &mut self,
        _: &mut crate::world::scene::Scene<A>,
        npc: &NodeHandle,
    ) -> zones::Result<Location> {
        self.locations
            .get(&npc.node)
            .cloned()
            .ok_or(zones::Error::Null)
    }
    fn copy_npc(
        &mut self,
        _: &mut crate::world::scene::Scene<A>,
        npc: &NodeHandle,
        location: Location,
    ) -> zones::Result<()> {
        self.copies.push((npc.clone(), location));
        Ok(())
    }
    fn log_error(
        &mut self,
        _: &mut crate::world::scene::Scene<A>,
        message: &str,
    ) -> zones::Result<()> {
        self.log.push(format!("DynamicRegion ERR {message}"));
        Ok(())
    }
}

impl Live {
    fn act_ui<T>(
        &mut self,
        p: &NodeHandle,
        f: impl FnOnce(
            &mut super::inner::Inner,
            &crate::world::interfaces::Manager,
        ) -> crate::world::interfaces::Result<T>,
    ) -> Result<T> {
        if !self.inner.players.contains_key(&p.node) {
            return Err(Error::Null);
        }
        let p = P(p.clone());
        let manager = self.inner.canonical(&p).player.manager();
        let previous = self.inner.current.replace(p.clone());
        let result = f(&mut self.inner, &manager);
        self.inner.current = previous;
        self.inner.drain(&p);
        result.map_err(bind)
    }
    /// The NPCs of a template region and their locations, for the build.
    fn template_npcs(&mut self, region_id: i32) -> HashMap<Node, Location> {
        let handle = self.region(region_id);
        let mut nodes = Vec::new();
        for z in 0..4 {
            if let Ok(list) = dynamic_region::assemble_npc_list(&handle, z) {
                nodes.extend(list.into_iter().flatten().map(|n| n.node));
            }
        }
        nodes
            .into_iter()
            .filter_map(|n| {
                self.inner
                    .state
                    .node_location(n)
                    .ok()
                    .flatten()
                    .map(|l| (n, l))
            })
            .collect()
    }
    /// The template NPCs' copies: `NPC.create(npc.getId(), location,
    /// npc.getDirection())`, aggressive, respawn and walks copied, `init()`.
    fn finish_copies(&mut self, copies: Vec<(NodeHandle, Location)>) -> Result<()> {
        for (npc, at) in copies {
            let row = self.inner.npcs.rows.get(&npc.node).ok_or(Error::Null)?;
            let id = row.id;
            let (aggressive, walks) = {
                let f = row.brain.fields.read();
                (f.aggressive, f.walks)
            };
            let respawn = !matches!(
                self.inner.attribute(npc.node, "npc:no-respawn"),
                Some(super::combat::Attr::Bool(true))
            );
            let direction = self
                .inner
                .state
                .actor(npc.node)
                .map_err(bind)?
                .queue
                .entity()
                .direction;
            let copy = self.npc_construct(id, Some(at), direction).map_err(bind)?;
            {
                let row = self.inner.npcs.rows.get(&copy.node).ok_or(Error::Null)?;
                let mut f = row.brain.fields.write();
                f.aggressive = aggressive;
                f.walks = walks;
            }
            if !respawn {
                self.inner.set_attribute(
                    copy.node,
                    "npc:no-respawn",
                    super::combat::Attr::Bool(true),
                );
            }
            self.npc_init(copy.node).map_err(bind)?;
        }
        Ok(())
    }

    /// An activity pulse's or a FluffyDialogue pulse's body, by identity.
    pub fn activity_pulse_body(
        &mut self,
        pulse: &pulses::Handle,
    ) -> Option<std::result::Result<bool, String>> {
        if let Some(result) = act::run_pulse(self, pulse) {
            self.round.activities.pulses.sweep();
            return Some(result.map_err(|e| format!("activity pulse: {e:?}")));
        }
        let at = self
            .round
            .activities
            .fluffy
            .iter()
            .position(|(h, _)| h.same(pulse))?;
        let mut body = self.round.activities.fluffy[at].1.clone();
        let result = fluffy::pulse(self, &mut body);
        if let Some(entry) = self
            .round
            .activities
            .fluffy
            .iter_mut()
            .find(|(h, _)| h.same(pulse))
        {
            entry.1.counter = body.counter;
        }
        let done = match result {
            Ok(done) => done,
            Err(e) => {
                // Pulse.update: the exception printed, the pulse stopped.
                self.inner
                    .log_line(format!("{} failed: {e:?}", body.kind.class_name()));
                true
            }
        };
        if done {
            self.round.activities.fluffy.retain(|(h, _)| !h.same(pulse));
        }
        Some(Ok(done))
    }
    /// An activity pulse's `stop()` (the Cutscene end pulses' override).
    pub fn activity_pulse_stop(
        &mut self,
        pulse: &pulses::Handle,
    ) -> Option<std::result::Result<(), String>> {
        if let Some(result) = act::stop_pulse(self, pulse) {
            return Some(result.map_err(|e| format!("activity pulse stop: {e:?}")));
        }
        let at = self
            .round
            .activities
            .fluffy
            .iter()
            .position(|(h, _)| h.same(pulse))?;
        self.round.activities.fluffy.remove(at);
        pulses::stop_base(pulse);
        Some(Ok(()))
    }
    /// Whether the pulser submission is the framework's own pulse.
    pub fn is_activity_pulse(&self, pulse: &pulses::Handle) -> bool {
        self.round.activities.pulses.body(pulse).is_some()
    }

    /// The player's "in-cutscene" attribute: the cutscene, when it holds one.
    pub fn in_cutscene_of(&mut self, p: &P) -> Option<CutRef> {
        if !self.inner.players.contains_key(&p.node()) {
            return None;
        }
        match self
            .inner
            .canonical(p)
            .player
            .attributes()
            .get("in-cutscene")
        {
            Some(AttributeValue::Object(o)) => o.as_any().downcast_ref::<CutRef>().cloned(),
            _ => None,
        }
    }
    /// Whether the player holds an "in-cutscene" attribute of any value.
    pub fn has_in_cutscene(&mut self, p: &P) -> bool {
        self.inner.players.contains_key(&p.node())
            && self
                .inner
                .canonical(p)
                .player
                .attributes()
                .get("in-cutscene")
                .is_some()
    }
    /// The player's "wolf-dial" attribute: the FluffyDialogue object.
    pub fn wolf_dialogue_of(&mut self, p: &P) -> Option<Plugin<Live>> {
        if !self.inner.players.contains_key(&p.node()) {
            return None;
        }
        match self.inner.canonical(p).player.attributes().get("wolf-dial") {
            Some(AttributeValue::Object(o)) => o
                .as_any()
                .downcast_ref::<DialogueRef>()
                .map(|d| d.0.clone()),
            _ => None,
        }
    }
    /// `cutscene.stop(fade)` of a CutscenePlugin object.
    pub fn cutscene_stop_of(&mut self, c: &CutRef, fade: bool) -> Result<()> {
        let core = c.core()?;
        plugin::stop(self, &core, fade)
    }
    /// `SpiritWolfNPC.cutscene.getBase()` of a familiar NPC, when it was
    /// summoned during the cutscene.
    pub fn wolf_cutscene_base(&self, npc: Node) -> Option<Option<Loc>> {
        let c = self.round.activities.wolves.get(&npc)?;
        Some(c.core().ok().and_then(|c| c.base()).map(|b| coords(&b)))
    }

    /// `ActivityManager.register(new FluffyCutscene())` (the training
    /// room's `newInstance`).
    pub fn register_fluffy(&mut self) -> std::result::Result<(), String> {
        let zone = plugin::new_cutscene(self, Some(fluffy::NAME), true, Box::new(FluffyContent))
            .map_err(|e| format!("FluffyCutscene: {e:?}"))?;
        act::manager::register(self, &zone).map_err(|e| format!("ActivityManager.register: {e:?}"))
    }
    /// `ActivityManager.start(player, name, login)` of a framework
    /// activity (the falconry binding's `activity_start` hands it on).
    pub fn manager_start(&mut self, p: &P, name: &str, login: bool) -> Result<bool> {
        act::manager::start(self, &p.0, Some(name), login, &[])
    }
}

/// FluffyCutscene's overrides (`world::summoning::fluffy`).
pub struct FluffyContent;
impl Content<Live> for FluffyContent {
    fn new_instance(
        &self,
        host: &mut Live,
        _: &Zone<Live>,
        player: Option<&NodeHandle>,
    ) -> Result<Option<Zone<Live>>> {
        // new FluffyCutscene(p): this(), then the player field.
        let zone = plugin::new_cutscene(host, Some(fluffy::NAME), true, Box::new(FluffyContent))?;
        plugin::core(&zone)?
            .fields
            .write()
            .unwrap_or_else(|e| e.into_inner())
            .player = player.cloned();
        Ok(Some(zone))
    }
    fn spawn_location(&self, _: &mut Live, _: &Arc<Core<Live>>) -> Result<Option<Location>> {
        Ok(fluffy::spawn_location().map(location))
    }
    fn register(&self, host: &mut Live, _: &Zone<Live>) -> Result<()> {
        fluffy::register(host).map_err(from_fluffy)
    }
    fn configure(&self, host: &mut Live, zone: &Zone<Live>) -> Result<()> {
        fluffy::configure(host, &CutRef::Zone(zone.clone())).map_err(from_fluffy)
    }
    fn open(&self, host: &mut Live, core: &Arc<Core<Live>>) -> Result<()> {
        fluffy::open(host, &CutRef::Core(core.clone())).map_err(from_fluffy)
    }
    fn end(&self, host: &mut Live, core: &Arc<Core<Live>>) -> Result<()> {
        fluffy::end(host, &CutRef::Core(core.clone())).map_err(from_fluffy)
    }
    fn start_location(&self, host: &mut Live, core: &Arc<Core<Live>>) -> Result<Option<Location>> {
        fluffy::start_location(host, &CutRef::Core(core.clone()))
            .map(|l| Some(location(l)))
            .map_err(from_fluffy)
    }
}

fn from_fluffy(e: fluffy::Error) -> Error {
    match e {
        fluffy::Error::Null => Error::Null,
        fluffy::Error::ClassCast => Error::ClassCast,
        fluffy::Error::Index => Error::Index,
        fluffy::Error::Binding(t) => Error::Binding(t),
    }
}
fn to_fluffy(e: impl std::fmt::Debug) -> fluffy::Error {
    fluffy::Error::Binding(format!("{e:?}"))
}
fn act_to_fluffy(e: Error) -> fluffy::Error {
    match e {
        Error::Null => fluffy::Error::Null,
        Error::ClassCast => fluffy::Error::ClassCast,
        Error::Index => fluffy::Error::Index,
        other => fluffy::Error::Binding(format!("{other:?}")),
    }
}

/// FluffyDialogue: its fields between screens.
#[derive(Default)]
pub struct FluffyBody {
    fields: fluffy::Shared<Live>,
}
impl PluginBody<Live> for FluffyBody {
    fn class_name(&self) -> &str {
        "FluffyDialogue"
    }
    fn ids(&self, _: &mut Live, _: &Plugin<Live>) -> d::Result<Vec<i32>> {
        Ok(vec![fluffy::DIALOGUE])
    }
    fn new_instance(
        &self,
        host: &mut Live,
        _: &Plugin<Live>,
        player: Option<NodeHandle>,
    ) -> d::Result<Option<Plugin<Live>>> {
        Plugin::new(host, player, FluffyBody::default()).map(Some)
    }
    fn open(&self, host: &mut Live, this: &Plugin<Live>, args: &[DArg<Live>]) -> d::Result<bool> {
        let args: Vec<fluffy::Arg<CutRef>> = args
            .iter()
            .take(1)
            .map(|a| match a {
                DArg::Object(_, o) => o
                    .downcast_ref::<CutRef>()
                    .map_or(fluffy::Arg::Other, |c| fluffy::Arg::Cutscene(c.clone())),
                _ => fluffy::Arg::Other,
            })
            .collect();
        let opened = fluffy::dialogue_open(host, this, &args);
        host.drain_all();
        opened.map_err(dialogue_error)
    }
    fn handle(&self, host: &mut Live, this: &Plugin<Live>, _: i32, _: i32) -> d::Result<bool> {
        let handled = fluffy::handle(host, this);
        host.drain_all();
        handled.map_err(dialogue_error)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
fn dialogue_error(e: fluffy::Error) -> d::Error {
    match e {
        fluffy::Error::Null => d::Error::Null,
        fluffy::Error::ClassCast => d::Error::Cast,
        fluffy::Error::Index => d::Error::Index,
        fluffy::Error::Binding(t) => d::Error::Binding(t),
    }
}

impl fluffy::Host for Live {
    type Node = P;
    type Cutscene = CutRef;
    type Dialogue = Plugin<Live>;

    fn cutscene_player(&mut self, c: &CutRef) -> fluffy::Result<Option<P>> {
        Ok(c.core().map_err(act_to_fluffy)?.player().map(P))
    }
    fn base(&mut self, c: &CutRef) -> fluffy::Result<Option<Loc>> {
        Ok(c.core().map_err(act_to_fluffy)?.base().map(|b| coords(&b)))
    }
    fn dialogue_player(&mut self, d: &Plugin<Live>) -> fluffy::Result<Option<P>> {
        Ok(d.player().map(P))
    }
    fn fields(&mut self, d: &Plugin<Live>) -> fluffy::Result<fluffy::Shared<Live>> {
        d.body::<FluffyBody>()
            .map(|b| b.fields.clone())
            .ok_or(fluffy::Error::ClassCast)
    }
    fn stage(&mut self, d: &Plugin<Live>) -> fluffy::Result<i32> {
        Ok(d.stage())
    }
    fn set_stage(&mut self, d: &Plugin<Live>, stage: i32) -> fluffy::Result<()> {
        d.set_stage(stage);
        Ok(())
    }
    fn location(&mut self, e: &P) -> fluffy::Result<Loc> {
        let l = self
            .inner
            .state
            .node_location(e.node())
            .map_err(to_fluffy)?
            .ok_or(fluffy::Error::Null)?;
        Ok(coords(&l))
    }
    fn dialogue_open(&mut self, player: &P, id: i32, c: &CutRef) -> fluffy::Result<bool> {
        let interpreter = self.interpreter_of(player);
        let args = [DArg::Object("FluffyCutscene", Arc::new(c.clone()))];
        let opened = interpreter.open(self, id, &args);
        self.drain_all();
        opened.map_err(to_fluffy)
    }
    fn interpreter_dialogue(&mut self, player: &P) -> fluffy::Result<Option<Plugin<Live>>> {
        Ok(self.interpreter_of(player).dialogue())
    }
    fn set_interpreter_dialogue(&mut self, player: &P, d: &Plugin<Live>) -> fluffy::Result<()> {
        self.interpreter_of(player).set_dialogue(Some(d.clone()));
        Ok(())
    }
    fn set_wolf_dialogue(&mut self, player: &P, d: Option<&Plugin<Live>>) -> fluffy::Result<()> {
        let attributes = self.inner.canonical(player).player.attributes();
        match d {
            Some(d) => attributes.set_value(
                "wolf-dial",
                Some(AttributeValue::Object(Arc::new(DialogueRef(d.clone())))),
            ),
            // setAttribute(key, null): GameAttributes stores nothing.
            None => attributes.set_value("wolf-dial", None),
        }
        Ok(())
    }
    fn set_in_cutscene(&mut self, player: &P, c: &CutRef) -> fluffy::Result<()> {
        self.inner.canonical(player).player.attributes().set_value(
            "in-cutscene",
            Some(AttributeValue::Object(Arc::new(c.clone()))),
        );
        Ok(())
    }
    fn remove_attribute(&mut self, player: &P, key: &str) -> fluffy::Result<()> {
        self.inner.canonical(player).player.attributes().remove(key);
        Ok(())
    }
    fn cutscene_end_base(&mut self, c: &CutRef) -> fluffy::Result<()> {
        let core = c.core().map_err(act_to_fluffy)?;
        plugin::end_base(self, &core).map_err(act_to_fluffy)
    }
    fn cutscene_stop(&mut self, c: &CutRef, fade: bool) -> fluffy::Result<()> {
        self.cutscene_stop_of(c, fade).map_err(act_to_fluffy)
    }
    fn create_region(&mut self, c: &CutRef, id: i32) -> fluffy::Result<i32> {
        let handle = act::Host::create_instance(self, id).map_err(act_to_fluffy)?;
        let region_id = handle.read().id();
        c.core().map_err(act_to_fluffy)?.set_region(Some(handle));
        Ok(region_id)
    }
    fn set_region_base(&mut self, c: &CutRef) -> fluffy::Result<()> {
        let CutRef::Zone(zone) = c else {
            return Err(fluffy::Error::Binding(
                "setRegionBase without the zone".into(),
            ));
        };
        plugin::set_region_base(self, zone).map_err(act_to_fluffy)
    }
    fn register_region(&mut self, c: &CutRef, id: i32) -> fluffy::Result<()> {
        let CutRef::Zone(zone) = c else {
            return Err(fluffy::Error::Binding(
                "registerRegion without the zone".into(),
            ));
        };
        zone.register_region(self, id).map_err(to_fluffy)
    }
    fn define_dialogue(&mut self) -> fluffy::Result<()> {
        // ClassScanner.definePlugin(new FluffyDialogue()): newInstance(null),
        // which defines nothing more, then init() under its id.
        let registry = self.round.talk.registry.clone();
        if registry.contains(fluffy::DIALOGUE) {
            // The registry already holds it (the prototype registers once;
            // DialogueInterpreter.add would throw on a second id).
            return Ok(());
        }
        Plugin::prototype(FluffyBody::default())
            .init(self, &registry)
            .map_err(to_fluffy)
    }
    fn lock(&mut self, e: &P) -> fluffy::Result<()> {
        act::Host::lock(self, &e.0).map_err(act_to_fluffy)
    }
    fn unlock(&mut self, e: &P) -> fluffy::Result<()> {
        act::Host::unlock(self, &e.0).map_err(act_to_fluffy)
    }
    fn lock_movement(&mut self, e: &P, ticks: i32) -> fluffy::Result<()> {
        act::Host::lock_movement(self, &e.0, ticks).map_err(act_to_fluffy)
    }
    fn familiar_manager_dismiss(&mut self, player: &P) -> fluffy::Result<()> {
        let manager = self.familiar_manager(player).map_err(to_fluffy)?;
        manager.dismiss(self).map_err(to_fluffy)
    }
    fn has_familiar(&mut self, player: &P) -> fluffy::Result<bool> {
        Ok(self.has_familiar_of(player.node()))
    }
    fn familiar(&mut self, player: &P) -> fluffy::Result<Option<P>> {
        Ok(self.familiar_of_player(player.node()).map(|f| f.npc()))
    }
    fn familiar_dismiss(&mut self, familiar: &P) -> fluffy::Result<()> {
        let f = self
            .familiar_of_npc(familiar.node())
            .ok_or(fluffy::Error::Null)?;
        f.dismiss(self).map_err(to_fluffy)
    }
    fn npc_create(&mut self, id: i32, l: Loc) -> fluffy::Result<P> {
        // NPC.create(id, location): the registered class or a base NPC,
        // facing south.
        self.npc_construct(
            id,
            Some(location(l)),
            Some(rs09_game_core::direction::Direction::South),
        )
        .map(P)
        .map_err(to_fluffy)
    }
    fn npc_init(&mut self, npc: &P) -> fluffy::Result<()> {
        Live::npc_init(self, npc.node()).map_err(to_fluffy)
    }
    fn npc_clear(&mut self, npc: &P) -> fluffy::Result<()> {
        Live::npc_clear(self, &npc.0).map_err(to_fluffy)
    }
    fn face_temporary(&mut self, e: &P, t: &P, ticks: i32) -> fluffy::Result<()> {
        crate::world::combat_pulse::Host::face_temporary(self, e, Some(t), ticks).map_err(to_fluffy)
    }
    fn face(&mut self, e: &P, t: &P) -> fluffy::Result<()> {
        self.entity_face(e, Some(t)).map_err(to_fluffy)
    }
    fn face_location(&mut self, e: &P, l: Loc) -> fluffy::Result<()> {
        act::Host::face_location(self, &e.0, &location(l)).map_err(act_to_fluffy)
    }
    fn send_chat(&mut self, e: &P, text: &str) -> fluffy::Result<()> {
        if self.inner.players.contains_key(&e.node()) {
            // `player.sendChat(text)`: the ForceChat mask.
            return self
                .inner
                .canonical(e)
                .player
                .masks()
                .force_chat(text)
                .map(|_| ())
                .map_err(to_fluffy);
        }
        self.npc_chat(e.node(), text.to_owned())
            .map(|_| ())
            .map_err(to_fluffy)
    }
    fn graphics(&mut self, e: &P, id: i32) -> fluffy::Result<()> {
        crate::world::familiars::Host::graphics(self, e, id).map_err(to_fluffy)
    }
    fn animate(&mut self, e: &P, id: i32) -> fluffy::Result<()> {
        crate::world::combat_pulse::Host::animate(
            self,
            e,
            Some(&crate::world::animation::Animation::new(id)),
        )
        .map(|_| ())
        .map_err(to_fluffy)
    }
    fn walk(&mut self, mover: &P, l: Loc) -> fluffy::Result<()> {
        // Pathfinder.find(mover, destination).walk(mover): SMART, near.
        let node = mover.node();
        self.with_walk(|world| {
            let path = world.find_path(node, location(l), crate::world::movement::SMART, true)?;
            world.walk_path(node, path)
        })
        .map_err(to_fluffy)
    }
    fn projectile_magic(&mut self, s: &P, v: &P, p: [i32; 5]) -> fluffy::Result<()> {
        // Projectile.magic: speed (int) (46 + distance * 10).
        let projectile = self
            .projectile_speed_based(s, v, p[0], p[1], p[2], p[3], p[4], 10.0)
            .map_err(to_fluffy)?;
        self.projectile_send(projectile).map_err(to_fluffy)
    }
    fn update_level(
        &mut self,
        player: &P,
        skill: i32,
        amount: i32,
        maximum: i32,
    ) -> fluffy::Result<i32> {
        crate::world::combat_pulse::Host::update_level(self, player, skill, amount, maximum)
            .map_err(to_fluffy)
    }
    fn inventory_remove(&mut self, player: &P, (id, amount): (i32, i32)) -> fluffy::Result<bool> {
        use crate::world::familiars::Host as _;
        let store = self.inventory(player).map_err(to_fluffy)?;
        let item = crate::world::familiars::Item::new(id, amount);
        self.remove(&store, &item, None).map_err(to_fluffy)
    }
    fn open_tab(&mut self, player: &P, id: i32) -> fluffy::Result<()> {
        crate::world::familiars::Host::open_tab(self, player, id).map_err(to_fluffy)
    }
    fn camera(
        &mut self,
        player: &P,
        kind: Camera,
        x: i32,
        y: i32,
        height: i32,
        speed: i32,
        zoom_speed: i32,
    ) -> fluffy::Result<()> {
        // PacketRepository.send(CameraViewPacket, CameraContext(...)).
        use crate::world::command_packets as packets;
        let kind = match kind {
            Camera::Position => packets::CameraType::Position,
            Camera::Rotation => packets::CameraType::Rotation,
            Camera::Reset => packets::CameraType::Reset,
        };
        let counter = self
            .inner
            .canonical(player)
            .player
            .manager()
            .packet_count(1);
        let last_scene = self
            .inner
            .state
            .actor(player.node())
            .map_err(to_fluffy)?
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
        .map_err(to_fluffy)?;
        self.inner.queue_native(player, frame);
        Ok(())
    }
    fn minimap_state(&mut self, player: &P, state: i32) -> fluffy::Result<()> {
        act::Host::minimap_state(self, &player.0, state).map_err(act_to_fluffy)
    }
    fn quest_stage(&mut self, player: &P) -> fluffy::Result<i32> {
        use crate::world::content::lumbridge::rune_mysteries::{Host as _, QuestCall};
        self.rune_quest(&player.0, "WOLF_WHISTLE", QuestCall::Stage)
            .map_err(to_fluffy)?
            .ok_or(fluffy::Error::Null)
    }
    fn set_quest_stage(&mut self, player: &P, stage: i32) -> fluffy::Result<()> {
        use crate::world::content::lumbridge::rune_mysteries::{Host as _, QuestCall};
        self.rune_quest(&player.0, "WOLF_WHISTLE", QuestCall::SetStage(stage))
            .map_err(to_fluffy)?
            .ok_or(fluffy::Error::Null)?;
        Ok(())
    }
    fn player_dialogue(&mut self, d: &Plugin<Live>, lines: &[&str]) -> fluffy::Result<()> {
        let sent = d.player_lines(self, &super::talk::lines(lines));
        self.drain_all();
        sent.map(|_| ()).map_err(to_fluffy)
    }
    fn send_dialogue(&mut self, d: &Plugin<Live>, lines: &[&str]) -> fluffy::Result<()> {
        let sent = d.send_dialogue(self, Some(&super::talk::lines(lines)));
        self.drain_all();
        sent.map(|_| ()).map_err(to_fluffy)
    }
    fn close(&mut self, d: &Plugin<Live>) -> fluffy::Result<()> {
        let closed = d.close(self);
        self.drain_all();
        closed.map(|_| ()).map_err(to_fluffy)
    }
    fn end_base(&mut self, d: &Plugin<Live>) -> fluffy::Result<()> {
        let ended = d.end(self);
        self.drain_all();
        ended.map_err(to_fluffy)
    }
    fn submit(
        &mut self,
        delay: i32,
        checks: Option<Vec<Option<P>>>,
        pulse: fluffy::Pulse<Live>,
    ) -> fluffy::Result<()> {
        let checks = checks.map(|c| {
            crate::definitions::item::Shared::new(
                c.iter().map(|n| n.as_ref().map(P::node)).collect(),
            )
        });
        let handle = crate::definitions::item::Shared::new(pulses::Pulse::new(
            delay,
            checks,
            pulses::Class::Other,
            pulse.kind.class_name().into(),
        ));
        self.driver
            .pulser()
            .submit(Some(handle.clone()))
            .map_err(to_fluffy)?;
        self.round.activities.fluffy.push((handle, pulse));
        Ok(())
    }
}

impl act::Host for Live {
    fn dev_mode(&mut self) -> Result<Option<bool>> {
        Ok(Some(self.inner.settings.dev_mode))
    }
    fn home_location(&mut self) -> Result<Option<Location>> {
        Ok(self.inner.constants.home_location.clone())
    }
    fn log_cutscene(&mut self) -> Result<bool> {
        refuse("ServerConstants.LOG_CUTSCENE")
    }
    fn log(&mut self, origin: &str, level: Level, message: &str) -> Result<()> {
        self.inner
            .log_line(format!("[{origin}] {} {message}", level.name()));
        Ok(())
    }
    fn print_stack_trace(&mut self, error: &Error) -> Result<()> {
        self.inner
            .log_line(format!("activity exception: {error:?}"));
        Ok(())
    }
    fn create_instance(&mut self, region_id: i32) -> Result<region::Handle> {
        let mut build = ActivityBuild {
            locations: self.template_npcs(region_id),
            ..ActivityBuild::default()
        };
        let created = {
            let walk = &mut self.walk;
            let mut world = walk.scene.context(&mut walk.maps);
            dynamic_region::create(&mut world, &mut build, region_id)
        };
        for line in std::mem::take(&mut build.log) {
            self.inner.log_line(line);
        }
        let handle = created.map_err(bind)?;
        self.finish_copies(std::mem::take(&mut build.copies))?;
        Ok(handle)
    }
    fn create_instance_area(&mut self, _: &zones::Borders) -> Result<Vec<region::Handle>> {
        refuse("DynamicRegion.create(ZoneBorders)")
    }
    fn scenery(&mut self, _: &Location) -> Result<Option<Scenery>> {
        refuse("Cutscene.getObject")
    }
    fn scenery_name(&mut self, _: &Scenery) -> Result<Option<String>> {
        refuse("Cutscene.getObject's name")
    }
    fn username(&mut self, entity: &NodeHandle) -> Result<String> {
        self.inner
            .players
            .get(&entity.node)
            .map(|slot| slot.name.clone())
            .ok_or_else(|| Error::Binding("an NPC's username".into()))
    }
    fn set_location(&mut self, entity: &NodeHandle, l: &Location) -> Result<()> {
        // Entity.setLocation: the location field itself, at once (a
        // logging-out player is put back where the cutscene started, and
        // the save that follows reads the slot's location). The walking
        // entity may already be gone (Entity.clear runs first at logout).
        let [x, y, z] = l.coordinates();
        let location = crate::world::doors::Location::new(x, y, z);
        if let Some(slot) = self.inner.players.get_mut(&entity.node) {
            if let Ok(actor) = self.inner.state.actor(entity.node) {
                actor.queue.state.write().entity.location = Some(location.clone());
            }
            slot.canonical.render.write().location = Some(location.clone());
            slot.location = location;
            return Ok(());
        }
        self.set_teleport_location_of(entity.node, [x, y, z])
            .map_err(Error::Binding)
    }
    fn get_attribute(&mut self, entity: &NodeHandle, key: &str) -> Result<Option<AttributeValue>> {
        if self.inner.players.contains_key(&entity.node) {
            return Ok(self
                .inner
                .canonical(&P(entity.clone()))
                .player
                .attributes()
                .get(key));
        }
        Ok(self
            .round
            .activities
            .npc_attributes
            .get(&(entity.node, key.to_owned()))
            .cloned())
    }
    fn set_attribute(
        &mut self,
        entity: &NodeHandle,
        key: &str,
        value: AttributeValue,
    ) -> Result<()> {
        if self.inner.players.contains_key(&entity.node) {
            self.inner
                .canonical(&P(entity.clone()))
                .player
                .attributes()
                .set_value(key, Some(value));
            return Ok(());
        }
        self.round
            .activities
            .npc_attributes
            .insert((entity.node, key.to_owned()), value);
        Ok(())
    }
    fn remove_attribute(&mut self, entity: &NodeHandle, key: &str) -> Result<()> {
        if self.inner.players.contains_key(&entity.node) {
            self.inner
                .canonical(&P(entity.clone()))
                .player
                .attributes()
                .remove(key);
            return Ok(());
        }
        self.round
            .activities
            .npc_attributes
            .remove(&(entity.node, key.to_owned()));
        Ok(())
    }
    fn lock(&mut self, entity: &NodeHandle) -> Result<()> {
        // Entity.lock(): locks.lock() (Integer.MAX_VALUE - ticks).
        let state = &mut self.inner.state;
        let locks = state.locks(entity).map_err(bind)?;
        locks
            .lock_forever(state, &mut crate::world::action_locks::Clock)
            .map_err(bind)
    }
    fn unlock(&mut self, entity: &NodeHandle) -> Result<()> {
        let state = &mut self.inner.state;
        state.locks(entity).map_err(bind)?.unlock();
        Ok(())
    }
    fn walking_reset(&mut self, entity: &NodeHandle) -> Result<()> {
        self.walk_reset(&P(entity.clone())).map_err(bind)
    }
    fn lock_movement(&mut self, entity: &NodeHandle, ticks: i32) -> Result<()> {
        let state = &mut self.inner.state;
        state
            .locks(entity)
            .map_err(bind)?
            .lock_kind(
                crate::world::action_locks::Kind::Movement,
                ticks,
                state,
                &mut crate::world::action_locks::Clock,
            )
            .map_err(bind)
    }
    fn unlock_movement(&mut self, entity: &NodeHandle) -> Result<()> {
        let state = &mut self.inner.state;
        state
            .locks(entity)
            .map_err(bind)?
            .unlock_kind(crate::world::action_locks::Kind::Movement)
            .map_err(bind)
    }
    fn set_teleport_location(&mut self, entity: &NodeHandle, l: Option<&Location>) -> Result<()> {
        self.inner
            .state
            .actor(entity.node)
            .map_err(bind)?
            .queue
            .state
            .write()
            .entity
            .teleport_location = l.cloned();
        Ok(())
    }
    fn set_spawn_location(&mut self, entity: &NodeHandle, l: Option<&Location>) -> Result<()> {
        if !self.inner.players.contains_key(&entity.node) {
            return refuse("an NPC's Properties.setSpawnLocation");
        }
        self.inner
            .with_profile(&P(entity.clone()), |profile| {
                profile.properties.spawn_location = l.cloned()
            })
            .map_err(bind)
    }
    fn set_safe_zone(&mut self, entity: &NodeHandle, safe: bool) -> Result<()> {
        if !self.inner.players.contains_key(&entity.node) {
            // An NPC's Properties.safeZone is read only by a player's
            // death: nothing in this world reads an NPC's.
            self.inner
                .not_ported
                .skip("an NPC's Properties.safeZone (only a player's death reads it)");
            return Ok(());
        }
        self.inner
            .with_profile(&P(entity.clone()), |profile| {
                profile.properties.safe_zone = safe
            })
            .map_err(bind)
    }
    fn set_safe_respawn(&mut self, entity: &NodeHandle, l: Option<&Location>) -> Result<()> {
        if !self.inner.players.contains_key(&entity.node) {
            self.inner
                .not_ported
                .skip("an NPC's Properties.safeRespawn (only a player's death reads it)");
            return Ok(());
        }
        self.inner
            .with_profile(&P(entity.clone()), |profile| {
                profile.properties.safe_respawn = l.cloned()
            })
            .map_err(bind)
    }
    fn face_location(&mut self, entity: &NodeHandle, l: &Location) -> Result<()> {
        if self.inner.is_npc_node(entity.node) {
            self.npc_face_location(entity.node, Some(l.clone()))
                .map_err(bind)?;
            return Ok(());
        }
        self.inner
            .canonical(&P(entity.clone()))
            .player
            .masks()
            .face_location(Some(l.clone()))
            .map_err(bind)?;
        Ok(())
    }
    fn run_movement(&mut self, _: &NodeHandle, _: &Location) -> Result<()> {
        refuse("Cutscene.move")
    }
    fn hook_self_death(&mut self, _: &NodeHandle) -> Result<()> {
        refuse("the SelfDeath hook")
    }
    fn unhook_self_death(&mut self, _: &NodeHandle) -> Result<()> {
        refuse("the SelfDeath hook")
    }
    fn remove_tabs(&mut self, player: &NodeHandle, tabs: &[i32]) -> Result<()> {
        self.act_ui(player, |inner, m| {
            crate::world::interfaces::remove_tabs(inner, m, tabs)
        })
    }
    fn restore_tabs(&mut self, player: &NodeHandle) -> Result<()> {
        self.act_ui(player, crate::world::interfaces::restore_tabs)
    }
    fn open_default_tabs(&mut self, player: &NodeHandle) -> Result<()> {
        self.act_ui(player, crate::world::interfaces::open_default_tabs)
    }
    fn close_interfaces(&mut self, player: &NodeHandle) -> Result<bool> {
        let p = P(player.clone());
        self.with_world_ui(&p, |ui, m| crate::world::interfaces::close(ui, m))
            .map_err(bind)
    }
    fn open_overlay(&mut self, player: &NodeHandle, component: i32) -> Result<()> {
        self.act_ui(player, |inner, m| {
            let c = inner.registry.component(component);
            crate::world::interfaces::open_overlay(inner, m, Some(c))
        })
    }
    fn close_overlay(&mut self, player: &NodeHandle) -> Result<()> {
        self.act_ui(player, crate::world::interfaces::close_overlay)
    }
    fn minimap_state(&mut self, player: &NodeHandle, state: i32) -> Result<()> {
        let frame = crate::world::dynamic_scene::minimap_state(state);
        self.inner.queue_native(&P(player.clone()), frame);
        Ok(())
    }
    fn session_active(&mut self, player: &NodeHandle) -> Result<bool> {
        Ok(self.inner.players.contains_key(&player.node))
    }
    fn put_logout_listener(
        &mut self,
        _: &NodeHandle,
        _: &str,
        _: cutscene::Cutscene<Self>,
    ) -> Result<()> {
        refuse("the cutscene logout listener")
    }
    fn remove_logout_listener(&mut self, _: &NodeHandle, _: &str) -> Result<()> {
        refuse("the cutscene logout listener")
    }
    fn add_dialogue_action(&mut self, _: &NodeHandle, _: cutscene::Continue<Self>) -> Result<()> {
        refuse("DialogueInterpreter.addAction")
    }
    fn send_npc_dialogue(
        &mut self,
        _: &NodeHandle,
        _: i32,
        _: &str,
        _: act::Expression,
        _: bool,
    ) -> Result<()> {
        refuse("ContentAPI.sendNPCDialogue")
    }
    fn send_npc_dialogue_lines(
        &mut self,
        _: &NodeHandle,
        _: i32,
        _: act::Expression,
        _: bool,
        _: &[String],
    ) -> Result<()> {
        refuse("ContentAPI.sendNPCDialogueLines")
    }
    fn close_dialogue(&mut self, _: &NodeHandle) -> Result<()> {
        refuse("ContentAPI.closeDialogue")
    }
    fn send_dialogue(&mut self, _: &NodeHandle, _: &str) -> Result<()> {
        refuse("ContentAPI.sendDialogue")
    }
    fn send_dialogue_lines(&mut self, _: &NodeHandle, _: &[String]) -> Result<()> {
        refuse("ContentAPI.sendDialogueLines")
    }
    fn send_player_dialogue(
        &mut self,
        _: &NodeHandle,
        _: &str,
        _: act::Expression,
        _: bool,
    ) -> Result<()> {
        refuse("ContentAPI.sendPlayerDialogue")
    }
    fn anti_macro_pause(&mut self, _: &NodeHandle) -> Result<()> {
        refuse("AntiMacro.pause")
    }
    fn anti_macro_unpause(&mut self, _: &NodeHandle) -> Result<()> {
        refuse("AntiMacro.unpause")
    }
    fn camera_new(&mut self, _: &NodeHandle) -> Result<()> {
        refuse("PlayerCamera")
    }
    fn camera_rotate_to(&mut self, _: &NodeHandle, _: i32, _: i32, _: i32, _: i32) -> Result<()> {
        refuse("PlayerCamera.rotateTo")
    }
    fn camera_rotate_by(&mut self, _: &NodeHandle, _: i32, _: i32, _: i32, _: i32) -> Result<()> {
        refuse("PlayerCamera.rotateBy")
    }
    fn camera_pan_to(&mut self, _: &NodeHandle, _: i32, _: i32, _: i32, _: i32) -> Result<()> {
        refuse("PlayerCamera.panTo")
    }
    fn camera_shake(
        &mut self,
        _: &NodeHandle,
        _: i32,
        _: i32,
        _: i32,
        _: i32,
        _: i32,
    ) -> Result<()> {
        refuse("PlayerCamera.shake")
    }
    fn camera_reset(&mut self, _: &NodeHandle) -> Result<()> {
        refuse("PlayerCamera.reset")
    }
    fn npc_new(&mut self, _: i32) -> Result<NodeHandle> {
        refuse("Cutscene.addNPC")
    }
    fn npc_set_respawn(&mut self, _: &NodeHandle, _: bool) -> Result<()> {
        refuse("Cutscene.addNPC")
    }
    fn npc_set_aggressive(&mut self, _: &NodeHandle, _: bool) -> Result<()> {
        refuse("Cutscene.addNPC")
    }
    fn npc_set_walks(&mut self, _: &NodeHandle, _: bool) -> Result<()> {
        refuse("Cutscene.addNPC")
    }
    fn npc_init(&mut self, _: &NodeHandle) -> Result<()> {
        refuse("Cutscene.addNPC")
    }
    fn activities(&mut self) -> &mut act::manager::Manager<Self> {
        &mut self.round.activities.manager
    }
    fn activity_pulses(&mut self) -> &mut act::Pulses<Self> {
        &mut self.round.activities.pulses
    }
}
