//! `DragonSlayerCutscene` and its `DSNedDialogue`
//! (`world::dragon_slayer::cutscene`, corpus `fixtures/dragon-slayer-cutscene`)
//! in the live world: the cutscene registered with the activity framework
//! (`world::activities`, installed by [`super::activities`]) at start-up,
//! which defines Ned's dialogue (918) on the Lady Lumbridge; its pulses run
//! on the world pulser and dispatch by identity
//! ([`Live::ds_cutscene_pulse_body`]).
//!
//! [`Live`] answers the library's Host: the framework calls are
//! `world::activities::plugin`'s, the quest stage the quest framework's, the
//! saved flags, planks and varps those of the Dragon Slayer binding
//! (`items::dragon_slayer::Ds`), the sail `world::ships`' over its live
//! host, the camera, minimap and positioned graphics the command packets.
use super::activities::CutRef;
use super::{P, host::Live};
use crate::player::attributes::AttributeValue;
use crate::pulses;
use crate::world::{
    activities::{
        self as act, Error as ActError, Result as ActResult,
        plugin::{self, Content, Core},
    },
    dialogue::{self as d, Arg as DArg, Plugin, PluginBody, text},
    doors::Location,
    dragon_slayer::cutscene::{
        self as ds, Arg, Bob, Camera, Error, Loc, Pulse, Result, Shared, SharedBob, View,
    },
    player_walk::NodeHandle,
    zones::Zone,
};
use std::{
    any::Any,
    sync::{Arc, Mutex},
};

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}
fn from_act(e: ActError) -> Error {
    match e {
        ActError::Null => Error::Null,
        ActError::ClassCast => Error::ClassCast,
        ActError::Index => Error::Index,
        other => Error::Binding(format!("{other:?}")),
    }
}
fn to_act(e: Error) -> ActError {
    match e {
        Error::Null => ActError::Null,
        Error::ClassCast => ActError::ClassCast,
        Error::Index => ActError::Index,
        Error::Binding(t) => ActError::Binding(t),
    }
}
fn to_dialogue(e: Error) -> d::Error {
    match e {
        Error::Null => d::Error::Null,
        Error::ClassCast => d::Error::Cast,
        Error::Index => d::Error::Index,
        Error::Binding(t) => d::Error::Binding(t),
    }
}
fn location(l: Loc) -> Location {
    Location::new(l[0], l[1], l[2])
}

/// The cutscene's world state: the running pulses and each cutscene
/// object's BobingPulse.
#[derive(Default)]
pub struct DsCutsceneWorld {
    pub pulses: Vec<(pulses::Handle, Pulse<Live>)>,
    pub bobs: Vec<(Arc<Core<Live>>, SharedBob<P>)>,
}

impl Live {
    /// `ActivityManager.register(new DragonSlayerCutscene())`.
    pub fn register_dragon_slayer_cutscene(&mut self) -> std::result::Result<(), String> {
        let zone = plugin::new_cutscene(self, Some(ds::NAME), ds::FADE, Box::new(DsContent))
            .map_err(|e| format!("DragonSlayerCutscene: {e:?}"))?;
        act::manager::register(self, &zone).map_err(|e| format!("ActivityManager.register: {e:?}"))
    }
    /// Whether the pulse is one of the cutscene's (the framework submits
    /// its start pulse through the region host).
    pub fn is_ds_cutscene_pulse(&self, pulse: &pulses::Handle) -> bool {
        self.round
            .ds_cutscene
            .pulses
            .iter()
            .any(|(h, _)| h.same(pulse))
    }
    /// A cutscene pulse's body, by identity.
    pub fn ds_cutscene_pulse_body(
        &mut self,
        pulse: &pulses::Handle,
    ) -> Option<std::result::Result<bool, String>> {
        let at = self
            .round
            .ds_cutscene
            .pulses
            .iter()
            .position(|(h, _)| h.same(pulse))?;
        let mut body = self.round.ds_cutscene.pulses[at].1.clone();
        // Pulse.update: a stopped BobingPulse ends without running.
        let stopped = body.kind == ds::Kind::Bob
            && body
                .cutscene
                .clone()
                .and_then(|c| ds::Host::bob(self, &c).ok())
                .is_some_and(|b| !b.lock().map(|b| b.running).unwrap_or(false));
        let result = if stopped {
            Ok(true)
        } else {
            ds::pulse(self, &mut body)
        };
        self.drain_all();
        if let Some(entry) = self
            .round
            .ds_cutscene
            .pulses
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
            self.round
                .ds_cutscene
                .pulses
                .retain(|(h, _)| !h.same(pulse));
            self.release_finished_bobs();
        }
        Some(Ok(done))
    }
    /// Drops the bob state of every cutscene whose BobingPulse has
    /// finished: the Kotlin field dies with its cutscene object, and a kept
    /// core would hold the cutscene's region, player and NPC handles (and
    /// its own pulses) for the life of the server.
    fn release_finished_bobs(&mut self) {
        let world = &mut self.round.ds_cutscene;
        let running: Vec<Arc<Core<Live>>> = world
            .pulses
            .iter()
            .filter(|(_, p)| p.kind == ds::Kind::Bob)
            .filter_map(|(_, p)| p.cutscene.as_ref().and_then(|c| c.core().ok()))
            .collect();
        world
            .bobs
            .retain(|(core, _)| running.iter().any(|r| Arc::ptr_eq(r, core)));
    }
    fn ds_cutscene_handle(
        &mut self,
        delay: i32,
        checks: Option<Vec<Option<P>>>,
        kind: ds::Kind,
    ) -> pulses::Handle {
        let checks = checks.map(|c| {
            crate::definitions::item::Shared::new(
                c.iter().map(|n| n.as_ref().map(P::node)).collect(),
            )
        });
        crate::definitions::item::Shared::new(pulses::Pulse::new(
            delay,
            checks,
            pulses::Class::Other,
            kind.class_name().into(),
        ))
    }
}

/// DragonSlayerCutscene's overrides.
pub struct DsContent;
impl Content<Live> for DsContent {
    fn new_instance(
        &self,
        host: &mut Live,
        _: &Zone<Live>,
        player: Option<&NodeHandle>,
    ) -> ActResult<Option<Zone<Live>>> {
        // new DragonSlayerCutscene(p): this(null), then the player field.
        let zone = plugin::new_cutscene(host, Some(ds::NAME), ds::FADE, Box::new(DsContent))?;
        plugin::core(&zone)?
            .fields
            .write()
            .unwrap_or_else(|e| e.into_inner())
            .player = player.cloned();
        Ok(Some(zone))
    }
    fn spawn_location(&self, _: &mut Live, _: &Arc<Core<Live>>) -> ActResult<Option<Location>> {
        Ok(Some(location(ds::spawn_location())))
    }
    fn register(&self, host: &mut Live, _: &Zone<Live>) -> ActResult<()> {
        ds::register(host).map_err(to_act)
    }
    fn configure(&self, host: &mut Live, zone: &Zone<Live>) -> ActResult<()> {
        ds::configure(host, &CutRef::Zone(zone.clone())).map_err(to_act)
    }
    fn start(
        &self,
        host: &mut Live,
        plugin: &Zone<Live>,
        player: &NodeHandle,
        login: bool,
        _: &[AttributeValue],
    ) -> ActResult<bool> {
        ds::start(
            host,
            &CutRef::Zone(plugin.clone()),
            &P(player.clone()),
            login,
        )
        .map_err(to_act)
    }
    fn start_pulse(
        &self,
        host: &mut Live,
        core: &Arc<Core<Live>>,
    ) -> ActResult<Option<pulses::Handle>> {
        let body = ds::start_pulse(host, &CutRef::Core(core.clone())).map_err(to_act)?;
        // `new Pulse(1)`: no node checks; the framework submits it.
        let handle = host.ds_cutscene_handle(1, None, ds::Kind::Start);
        host.round.ds_cutscene.pulses.push((handle.clone(), body));
        Ok(Some(handle))
    }
    fn open(&self, host: &mut Live, core: &Arc<Core<Live>>) -> ActResult<()> {
        ds::open(host, &CutRef::Core(core.clone())).map_err(to_act)
    }
    fn end(&self, host: &mut Live, core: &Arc<Core<Live>>) -> ActResult<()> {
        ds::end(host, &CutRef::Core(core.clone())).map_err(to_act)
    }
    fn start_location(
        &self,
        host: &mut Live,
        core: &Arc<Core<Live>>,
    ) -> ActResult<Option<Location>> {
        ds::start_location(host, &CutRef::Core(core.clone()))
            .map(|l| Some(location(l)))
            .map_err(to_act)
    }
}

/// DSNedDialogue: its fields between screens.
#[derive(Default)]
pub struct DsNedBody {
    fields: Shared<Live>,
}
impl PluginBody<Live> for DsNedBody {
    fn class_name(&self) -> &str {
        "DSNedDialogue"
    }
    fn ids(&self, _: &mut Live, _: &Plugin<Live>) -> d::Result<Vec<i32>> {
        Ok(vec![ds::DIALOGUE])
    }
    fn new_instance(
        &self,
        host: &mut Live,
        _: &Plugin<Live>,
        player: Option<NodeHandle>,
    ) -> d::Result<Option<Plugin<Live>>> {
        Plugin::new(host, player, DsNedBody::default()).map(Some)
    }
    fn open(&self, host: &mut Live, this: &Plugin<Live>, args: &[DArg<Live>]) -> d::Result<bool> {
        let args: Vec<Arg<P, CutRef>> = args
            .iter()
            .map(|a| match a {
                DArg::Npc(n) => Arg::Npc(n.clone()),
                DArg::Null => Arg::Null,
                DArg::Object(_, o) => o
                    .downcast_ref::<CutRef>()
                    .map_or(Arg::Other, |c| Arg::Cutscene(c.clone())),
                _ => Arg::Other,
            })
            .collect();
        let opened = ds::dialogue_open(host, this, &args);
        host.drain_all();
        opened.map_err(to_dialogue)
    }
    fn handle(&self, host: &mut Live, this: &Plugin<Live>, _: i32, button: i32) -> d::Result<bool> {
        let handled = ds::handle(host, this, button);
        host.drain_all();
        handled.map_err(to_dialogue)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl Live {
    fn ds_lines(lines: &[&str]) -> d::Lines {
        super::talk::lines(lines)
    }
    fn ds_who(p: &P) -> crate::world::dragon_slayer::Who<P, P> {
        crate::world::dragon_slayer::Who::Player(p.clone())
    }
}

impl ds::Host for Live {
    type Node = P;
    type Cutscene = CutRef;
    type Dialogue = Plugin<Live>;

    fn cutscene_player(&mut self, c: &CutRef) -> Result<Option<P>> {
        Ok(c.core().map_err(from_act)?.player().map(P))
    }
    fn base(&mut self, c: &CutRef) -> Result<Option<Loc>> {
        Ok(c.core().map_err(from_act)?.base().map(|b| b.coordinates()))
    }
    fn npcs(&mut self, c: &CutRef) -> Result<Vec<P>> {
        let core = c.core().map_err(from_act)?;
        Ok(core
            .npcs()
            .map_err(from_act)?
            .values()
            .into_iter()
            .map(P)
            .collect())
    }
    fn npcs_add(&mut self, c: &CutRef, npc: &P) -> Result<()> {
        let core = c.core().map_err(from_act)?;
        core.npcs().map_err(from_act)?.add(npc.0.clone());
        Ok(())
    }
    fn bob(&mut self, c: &CutRef) -> Result<SharedBob<P>> {
        let core = c.core().map_err(from_act)?;
        if let Some((_, b)) = self
            .round
            .ds_cutscene
            .bobs
            .iter()
            .find(|(k, _)| Arc::ptr_eq(k, &core))
        {
            return Ok(b.clone());
        }
        // The field initialiser: `new BobingPulse()` with the object.
        let b: SharedBob<P> = Arc::new(Mutex::new(Bob::default()));
        self.round.ds_cutscene.bobs.push((core, b.clone()));
        Ok(b)
    }
    fn dialogue_player(&mut self, d: &Plugin<Live>) -> Result<Option<P>> {
        Ok(d.player().map(P))
    }
    fn fields(&mut self, d: &Plugin<Live>) -> Result<Shared<Live>> {
        d.body::<DsNedBody>()
            .map(|b| b.fields.clone())
            .ok_or(Error::ClassCast)
    }
    fn stage(&mut self, d: &Plugin<Live>) -> Result<i32> {
        Ok(d.stage())
    }
    fn set_stage(&mut self, d: &Plugin<Live>, stage: i32) -> Result<()> {
        d.set_stage(stage);
        Ok(())
    }
    fn dialogue_npc(&mut self, d: &Plugin<Live>) -> Result<Option<P>> {
        Ok(d.npc())
    }
    fn set_dialogue_npc(&mut self, d: &Plugin<Live>, npc: Option<&P>) -> Result<()> {
        d.set_npc(npc.cloned());
        Ok(())
    }
    fn npc_id(&mut self, npc: &P) -> Result<i32> {
        self.inner
            .npcs
            .rows
            .get(&npc.node())
            .map(|r| r.id)
            .ok_or(Error::Null)
    }
    fn location(&mut self, e: &P) -> Result<Loc> {
        let l = self
            .inner
            .state
            .node_location(e.node())
            .map_err(fail)?
            .ok_or(Error::Null)?;
        Ok(l.coordinates())
    }
    fn start_base(&mut self, c: &CutRef, player: &P, login: bool) -> Result<bool> {
        let CutRef::Zone(zone) = c else {
            return Err(Error::Binding(
                "CutscenePlugin.start without the zone".into(),
            ));
        };
        plugin::start_base(self, zone, &player.0, login, &[]).map_err(from_act)
    }
    fn end_base(&mut self, c: &CutRef) -> Result<()> {
        let core = c.core().map_err(from_act)?;
        plugin::end_base(self, &core).map_err(from_act)
    }
    fn cutscene_stop(&mut self, c: &CutRef, fade: bool) -> Result<()> {
        self.cutscene_stop_of(c, fade).map_err(from_act)
    }
    fn create_region(&mut self, c: &CutRef, id: i32) -> Result<i32> {
        let handle = act::Host::create_instance(self, id).map_err(from_act)?;
        let region_id = handle.read().id();
        c.core().map_err(from_act)?.set_region(Some(handle));
        Ok(region_id)
    }
    fn set_region_base(&mut self, c: &CutRef) -> Result<()> {
        let CutRef::Zone(zone) = c else {
            return Err(Error::Binding("setRegionBase without the zone".into()));
        };
        plugin::set_region_base(self, zone).map_err(from_act)
    }
    fn register_region(&mut self, c: &CutRef, id: i32) -> Result<()> {
        let CutRef::Zone(zone) = c else {
            return Err(Error::Binding("registerRegion without the zone".into()));
        };
        zone.register_region(self, id).map_err(fail)
    }
    fn map_state(&mut self, c: &CutRef) -> Result<i32> {
        let core = c.core().map_err(from_act)?;
        core.content.map_state(self, &core).map_err(from_act)
    }
    fn removed_tabs(&mut self, c: &CutRef) -> Result<Vec<i32>> {
        let core = c.core().map_err(from_act)?;
        core.content.removed_tabs(self, &core).map_err(from_act)
    }
    fn dialogue_add(&mut self, _: i32) -> Result<()> {
        // new DSNedDialogue().init(): DialogueInterpreter.add under its id.
        let registry = self.round.talk.registry.clone();
        if registry.contains(ds::DIALOGUE) {
            return Ok(());
        }
        Plugin::prototype(DsNedBody::default())
            .init(self, &registry)
            .map_err(fail)
    }
    fn activity_start(&mut self, player: &P, name: &str, login: bool) -> Result<bool> {
        self.manager_start(player, name, login).map_err(from_act)
    }
    fn sail(&mut self, player: &P) -> Result<()> {
        let mut sail = super::items::ships::Sail::new(self, player.clone());
        crate::world::ships::sail(&mut sail, crate::world::ships::Ship::PortSarimToCrandor)
            .map_err(fail)
    }
    fn lock(&mut self, e: &P) -> Result<()> {
        act::Host::lock(self, &e.0).map_err(from_act)
    }
    fn lock_ticks(&mut self, e: &P, ticks: i32) -> Result<()> {
        let who = Live::ds_who(e);
        crate::world::dragon_slayer::Host::lock(
            &mut super::items::dragon_slayer::Ds::new(self),
            &who,
            Some(ticks),
        )
        .map_err(fail)
    }
    fn unlock(&mut self, e: &P) -> Result<()> {
        act::Host::unlock(self, &e.0).map_err(from_act)
    }
    fn lock_movement(&mut self, e: &P, ticks: i32) -> Result<()> {
        act::Host::lock_movement(self, &e.0, ticks).map_err(from_act)
    }
    fn unlock_movement(&mut self, e: &P) -> Result<()> {
        act::Host::unlock_movement(self, &e.0).map_err(from_act)
    }
    fn walking_reset(&mut self, e: &P) -> Result<()> {
        act::Host::walking_reset(self, &e.0).map_err(from_act)
    }
    fn teleport(&mut self, e: &P, l: Option<Loc>) -> Result<()> {
        let l = l.map(location);
        act::Host::set_teleport_location(self, &e.0, l.as_ref()).map_err(from_act)
    }
    fn face(&mut self, e: &P, t: Option<&P>) -> Result<()> {
        self.entity_face(e, t).map_err(fail)
    }
    fn face_location(&mut self, e: &P, l: Loc) -> Result<()> {
        act::Host::face_location(self, &e.0, &location(l)).map_err(from_act)
    }
    fn animate(&mut self, e: &P, id: i32) -> Result<()> {
        crate::world::combat_pulse::Host::animate(
            self,
            e,
            Some(&crate::world::animation::Animation::new(id)),
        )
        .map(|_| ())
        .map_err(fail)
    }
    fn npc_create(&mut self, id: i32, l: Loc) -> Result<P> {
        // NPC.create(id, location): the registered class or a base NPC,
        // facing south.
        self.npc_construct(
            id,
            Some(location(l)),
            Some(rs09_game_core::direction::Direction::South),
        )
        .map(P)
        .map_err(fail)
    }
    fn npc_init(&mut self, npc: &P) -> Result<()> {
        Live::npc_init(self, npc.node()).map_err(fail)
    }
    fn set_walks(&mut self, npc: &P, walks: bool) -> Result<()> {
        let row = self.inner.npcs.rows.get(&npc.node()).ok_or(Error::Null)?;
        row.brain.fields.write().walks = walks;
        Ok(())
    }
    fn manual_hit(&mut self, npc: &P, source: Option<&P>, hit: i32) -> Result<()> {
        use crate::world::combat_pulse::{self as cp, impact};
        impact::manual_hit(self, npc, source, hit, Some(cp::HitsplatType::Normal))
            .map(|_| ())
            .map_err(fail)
    }
    fn interface_open(&mut self, player: &P, id: i32) -> Result<()> {
        crate::world::dragon_slayer::Host::open_interface(
            &mut super::items::dragon_slayer::Ds::new(self),
            player,
            id,
        )
        .map_err(fail)
    }
    fn interface_close(&mut self, player: &P) -> Result<()> {
        act::Host::close_interfaces(self, &player.0)
            .map(|_| ())
            .map_err(from_act)
    }
    fn close_overlay(&mut self, player: &P) -> Result<()> {
        act::Host::close_overlay(self, &player.0).map_err(from_act)
    }
    fn remove_tabs(&mut self, player: &P, tabs: &[i32]) -> Result<()> {
        act::Host::remove_tabs(self, &player.0, tabs).map_err(from_act)
    }
    fn camera(&mut self, player: Option<&P>, v: View) -> Result<()> {
        use crate::world::command_packets as packets;
        let player = player.ok_or(Error::Null)?;
        let kind = match v.kind {
            Camera::Position => packets::CameraType::Position,
            Camera::Rotation => packets::CameraType::Rotation,
            Camera::Reset => packets::CameraType::Reset,
            Camera::Shake => packets::CameraType::Shake,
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
                x: v.x,
                y: v.y,
                height: v.height,
                speed: v.speed,
                zoom_speed: v.zoom,
            },
            counter,
            last_scene,
        )
        .map_err(fail)?;
        self.inner.queue_native(player, frame);
        Ok(())
    }
    fn minimap_state(&mut self, player: Option<&P>, state: i32) -> Result<()> {
        let player = player.ok_or(Error::Null)?;
        act::Host::minimap_state(self, &player.0, state).map_err(from_act)
    }
    fn positioned_graphic(
        &mut self,
        player: &P,
        id: i32,
        height: i32,
        delay: i32,
        l: Loc,
    ) -> Result<()> {
        if !self.send_positioned_graphic(player, [id, height, delay], l) {
            return Err(Error::Null);
        }
        Ok(())
    }
    fn set_attribute_location(&mut self, player: &P, key: &str, l: Loc) -> Result<()> {
        act::Host::set_attribute(self, &player.0, key, AttributeValue::Location(location(l)))
            .map_err(from_act)
    }
    fn quest_stage(&mut self, player: &P) -> Result<i32> {
        use crate::world::content::lumbridge::rune_mysteries::{Host as _, QuestCall};
        self.rune_quest(&player.0, "DRAGON_SLAYER", QuestCall::Stage)
            .map_err(fail)?
            .ok_or(Error::Null)
    }
    fn set_quest_stage(&mut self, player: &P, stage: i32) -> Result<()> {
        use crate::world::content::lumbridge::rune_mysteries::{Host as _, QuestCall};
        self.rune_quest(&player.0, "DRAGON_SLAYER", QuestCall::SetStage(stage))
            .map_err(fail)?;
        Ok(())
    }
    fn ds_attribute(&mut self, player: &P, key: &str) -> Result<bool> {
        crate::world::dragon_slayer::Host::ds_attribute(
            &mut super::items::dragon_slayer::Ds::new(self),
            player,
            key,
        )
        .map_err(fail)
    }
    fn set_ds_attribute(&mut self, player: &P, key: &str, value: bool) -> Result<()> {
        crate::world::dragon_slayer::Host::set_ds_attribute(
            &mut super::items::dragon_slayer::Ds::new(self),
            player,
            key,
            value,
        )
        .map_err(fail)
    }
    fn set_ds_planks(&mut self, player: &P, planks: i32) -> Result<()> {
        crate::world::dragon_slayer::Host::set_ds_planks(
            &mut super::items::dragon_slayer::Ds::new(self),
            player,
            planks,
        )
        .map_err(fail)
    }
    fn set_varp(&mut self, player: &P, varp: i32, value: i32) -> Result<()> {
        crate::world::dragon_slayer::Host::set_varp(
            &mut super::items::dragon_slayer::Ds::new(self),
            player,
            varp,
            value,
        )
        .map_err(fail)
    }
    fn dialogue_open(&mut self, player: &P, id: i32, npc: &P, c: &CutRef) -> Result<bool> {
        let interpreter = self.interpreter_of(player);
        let args = [
            DArg::Npc(npc.clone()),
            DArg::Object("DragonSlayerCutscene", Arc::new(c.clone())),
        ];
        let opened = interpreter.open(self, id, &args);
        self.drain_all();
        opened.map_err(fail)
    }
    fn interpreter_close(&mut self, player: &P) -> Result<()> {
        let interpreter = self.interpreter_of(player);
        let closed = interpreter.close(self);
        self.drain_all();
        closed.map(|_| ()).map_err(fail)
    }
    fn interpreter_send_dialogue(&mut self, player: &P, lines: &[&str]) -> Result<()> {
        let interpreter = self.interpreter_of(player);
        let sent = interpreter.send_dialogue(self, Some(&Live::ds_lines(lines)));
        self.drain_all();
        sent.map(|_| ()).map_err(fail)
    }
    fn send_dialogues(
        &mut self,
        d: &Plugin<Live>,
        entity: Option<&P>,
        _: Option<&'static str>,
        lines: &[&str],
    ) -> Result<()> {
        // The library sends only the dialogue's own player (player(...)) and
        // its npc field (npc(...), whose expression rule the plugin's own).
        let lines = Live::ds_lines(lines);
        let player = d.player().map(P);
        let sent = if entity.is_some() && entity == player.as_ref() {
            d.player_lines(self, &lines)
        } else {
            d.npc_lines(self, &lines)
        };
        self.drain_all();
        sent.map(|_| ()).map_err(fail)
    }
    fn send_dialogues_id(
        &mut self,
        d: &Plugin<Live>,
        id: i32,
        expression: Option<&'static str>,
        lines: &[&str],
    ) -> Result<()> {
        let expression = match expression {
            None => -1,
            Some(_) => d::FacialExpression::Friendly.animation_id(),
        };
        let interpreter = d.interpreter().ok_or(Error::Null)?;
        let sent = interpreter.send_dialogues(self, id, expression, false, &Live::ds_lines(lines));
        self.drain_all();
        sent.map(|_| ()).map_err(fail)
    }
    fn send_options(&mut self, d: &Plugin<Live>, title: &str, options: &[&str]) -> Result<()> {
        let interpreter = d.interpreter().ok_or(Error::Null)?;
        let sent = interpreter.send_options(self, Some(text(title)), &Live::ds_lines(options));
        self.drain_all();
        sent.map(|_| ()).map_err(fail)
    }
    fn send_plain_message(&mut self, d: &Plugin<Live>, hide: bool, lines: &[&str]) -> Result<()> {
        let interpreter = d.interpreter().ok_or(Error::Null)?;
        let sent = interpreter.send_plain_message(self, hide, &Live::ds_lines(lines));
        self.drain_all();
        sent.map(|_| ()).map_err(fail)
    }
    fn close(&mut self, d: &Plugin<Live>) -> Result<()> {
        let closed = d.close(self);
        self.drain_all();
        closed.map(|_| ()).map_err(fail)
    }
    fn submit(
        &mut self,
        delay: i32,
        checks: Option<Vec<Option<P>>>,
        pulse: Pulse<Live>,
    ) -> Result<()> {
        let handle = self.ds_cutscene_handle(delay, checks, pulse.kind);
        self.round.ds_cutscene.pulses.push((handle.clone(), pulse));
        self.driver.pulser().submit(Some(handle)).map_err(fail)
    }
}
