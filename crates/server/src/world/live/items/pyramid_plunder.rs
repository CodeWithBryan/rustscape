//! Pyramid Plunder in the live world (`world::pyramid_plunder`, corpus
//! `fixtures/pyramid-plunder`): PyramidPlunderMinigame's `on` handlers in
//! the InteractionListeners registry, their pulses and `runTask`s on the
//! player's pulse manager, its TickListener and LogoutListener members,
//! PlunderData (the guardian mummy spawned at install, as the initialiser
//! the first tick runs does), GuardianMummyDialogue as a native
//! DialoguePlugin and the leave-tomb DialogueFile.
//!
//! [`Plunder`] answers the library's Host over this world: the player's
//! location, levels, walking queue, face mask, interface manager
//! (the overlay), varps and varbits, the teleport location
//! (ContentAPI `teleport`, INSTANT), the scenery definitions' varbit,
//! ContentAPI over [`LiveApi`] (messages, attributes, the inventory,
//! `addItemOrDrop`, the animator, the lock, experience), the interpreter's
//! `sendDialogue`, the impact handler's manual hit with the hurt audio,
//! poison (the content timers), the scenery animation flag,
//! `Repository.sendNews` and the world's shared generators.
//!
//! Named deviations: the "pyramid-entrance" attribute (a Location, which
//! the attribute binding does not hold) is kept in this binding's state, as
//! the original's is not saved either; PlunderData's HashMaps iterate as a
//! JDK HashMap keyed by the player's node index (the original's are keyed
//! by identity hash codes, which no run repeats). Refused by name:
//! PyramidPlunderMummyNPC and PyramidPlunderSwarmNPC (the 1-in-25 attackers
//! of the sarcophagus and the chest; the task stops there).
use super::{super::host::Live, Node, P};
use crate::{
    definitions::item::Shared,
    pulses,
    world::{
        action_locks,
        combat_pulse::{self as cp, impact},
        combat_swing, content_api as api,
        dialogue::{self as d, Arg, FacialExpression, File, FileBody, Plugin, PluginBody, text},
        doors,
        interaction_listeners::{Function, FunctionKind, Kind as LKind},
        live::ported::content_api::{LiveApi, Node as ApiNode},
        pyramid_plunder::{
            self as pp, Attacker, Data, Error, Expr, Handler, Kind, Loc, Open, Pulse, Result,
            Scenery,
        },
    },
};
use std::{collections::HashMap, sync::Mutex};

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

/// A `defineListeners` handler in the InteractionListeners registry.
#[derive(Clone, Copy, Debug)]
pub struct PlunderFn(pub Handler);
impl crate::world::component_objects::NativeObject for PlunderFn {}

/// PlunderData and this binding's state.
#[derive(Default)]
pub struct PlunderWorld {
    pub installed: bool,
    pub data: Option<Data<usize>>,
    /// The running pulses: the pulse object, its player and the pulse.
    pulses: Vec<(pulses::Handle, usize, Pulse<doors::Handle>)>,
    /// "pyramid-entrance" by player.
    entrances: HashMap<usize, Loc>,
    /// The attacking NPCs (super::plunder_npc).
    pub attackers: super::plunder_npc::AttackerWorld,
}

/// `world::pyramid_plunder`'s Host over the live world, with the dialogue
/// being handled (for the Talk calls).
pub struct Plunder<'a> {
    live: &'a mut Live,
    plugin: Option<Plugin<Live>>,
    file: Option<File<Live>>,
}

impl Plunder<'_> {
    fn p(&mut self, node: usize) -> Result<P> {
        self.live.inner.state.retain_node(node).map(P).map_err(fail)
    }
    fn api<T>(
        &mut self,
        node: usize,
        f: impl FnOnce(&mut LiveApi<'_>, &ApiNode) -> api::Result<T>,
    ) -> Result<T> {
        let p = self.p(node)?;
        let who = self.live.content_api_player(&p.0).map_err(fail)?;
        let result = self.live.with_content_api(|h| f(h, &who)).map_err(fail);
        self.live.inner.drain(&p);
        result
    }
    fn variables<T>(
        &mut self,
        node: usize,
        f: impl FnOnce(
            &mut crate::player::owned::VariableServices<
                '_,
                std::sync::Arc<rs09_cache::archive::Archive>,
            >,
            &crate::world::player_walk::NodeHandle,
        ) -> crate::player::variables::Result<T>,
    ) -> Result<T> {
        let p = self.p(node)?;
        let result = self.live.inner.variables(&p, f).map_err(fail);
        self.live.inner.drain(&p);
        result
    }
    fn ui(
        &mut self,
        node: usize,
        f: impl FnOnce(
            &mut super::super::inner::Inner,
            &crate::world::interfaces::Manager,
        ) -> crate::world::interfaces::Result<()>,
    ) -> Result<()> {
        let p = self.p(node)?;
        let manager = self.live.inner.canonical(&p).player.manager();
        self.live.inner.current = Some(p.clone());
        let done = f(&mut self.live.inner, &manager);
        self.live.inner.drain(&p);
        done.map_err(fail)
    }
    fn interpreter(&mut self) -> Result<d::Interpreter<Live>> {
        match (&self.plugin, &self.file) {
            (Some(plugin), _) => plugin.interpreter(),
            (_, Some(file)) => file.interpreter(),
            _ => None,
        }
        .ok_or(Error::Null)
    }
}

fn expression(e: Expr) -> FacialExpression {
    match e {
        Expr::OldNotInterested => FacialExpression::OldNotInterested,
        Expr::HalfAsking => FacialExpression::HalfAsking,
        Expr::Neutral => FacialExpression::Neutral,
        Expr::Friendly => FacialExpression::Friendly,
        Expr::Annoyed => FacialExpression::Annoyed,
        Expr::Worried => FacialExpression::Worried,
        Expr::HalfWorried => FacialExpression::HalfWorried,
        Expr::HalfThinking => FacialExpression::HalfThinking,
        Expr::Thinking => FacialExpression::Thinking,
        Expr::Happy => FacialExpression::Happy,
        Expr::Laugh => FacialExpression::Laugh,
        Expr::Suspicious => FacialExpression::Suspicious,
    }
}

fn utf16(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

impl pp::Host for Plunder<'_> {
    type P = usize;
    type N = doors::Handle;
    fn data(&mut self) -> &mut Data<usize> {
        self.live
            .round
            .plunder
            .data
            .get_or_insert_with(|| Data::new(pp::ENTRANCE_VARBITS[0]))
    }
    fn hash(&mut self, p: &usize) -> i32 {
        *p as i32
    }
    fn location(&mut self, p: &usize) -> Result<Loc> {
        self.live
            .inner
            .state
            .node_location(*p)
            .map_err(fail)?
            .map(|l| l.coordinates())
            .ok_or(Error::Null)
    }
    fn set_location(&mut self, p: &usize, location: Loc) -> Result<()> {
        // `player.location = location`: the player is placed there.
        let [x, y, z] = location;
        let slot = self.live.inner.players.get_mut(p).ok_or(Error::Null)?;
        super::super::walk::place(
            &self.live.inner.state,
            *p,
            slot,
            &doors::Location::new(x, y, z),
        )
        .map_err(fail)
    }
    fn static_level(&mut self, p: &usize, skill: i32) -> Result<i32> {
        let p = self.p(*p)?;
        combat_swing::Host::static_level(self.live, &p, skill).map_err(fail)
    }
    fn dyn_level(&mut self, p: &usize, skill: i32) -> Result<i32> {
        self.api(*p, |h, p| api::services::get_dyn_level(h, p, skill))
    }
    fn walk_reset(&mut self, p: &usize) -> Result<()> {
        let node = *p;
        self.live
            .with_walk(|world| crate::world::movement::Context::walk_reset(world, None, node, None))
            .map_err(fail)
    }
    fn add_path(&mut self, p: &usize, x: i32, y: i32) -> Result<()> {
        // `addPath(x, y)`: `addPath(x, y, false)`.
        let node = *p;
        self.live
            .with_walk(|world| world.queue_add_run(node, x, y, false))
            .map_err(fail)
    }
    fn face_location(&mut self, p: &usize, [x, y, z]: Loc) -> Result<()> {
        let p = self.p(*p)?;
        self.live
            .inner
            .canonical(&p)
            .player
            .masks()
            .face_location(Some(doors::Location::new(x, y, z)))
            .map_err(fail)?;
        Ok(())
    }
    fn username(&mut self, p: &usize) -> Result<String> {
        let p = self.p(*p)?;
        Ok(self.live.inner.slot(&p).name.clone())
    }
    fn open_overlay(&mut self, p: &usize, id: i32) -> Result<()> {
        self.ui(*p, |inner, m| {
            let c = inner.registry.component(id);
            crate::world::interfaces::open_overlay(inner, m, Some(c))
        })
    }
    fn close_overlay(&mut self, p: &usize) -> Result<()> {
        self.ui(*p, crate::world::interfaces::close_overlay)
    }
    fn reset_interface(&mut self, p: &usize, id: i32) -> Result<()> {
        // PacketDispatch.resetInterface(id): the ResetInterface packet
        // (opcode 149, the interface id), as the original's
        // `PacketRepository.send(ResetInterface.class, ...)`.
        // The same frame as CloseInterface: the manager's packet count, then
        // the int.
        let p = self.p(*p)?;
        let count = self
            .live
            .inner
            .canonical(&p)
            .player
            .manager()
            .packet_count(1);
        let frame = rs09_protocol::game::updates::close_interface(count, id);
        self.live.inner.queue_native(&p, frame);
        Ok(())
    }
    fn run_pulse(&mut self, p: &usize, pulse: Pulse<doors::Handle>) -> Result<()> {
        let player = self.p(*p)?;
        self.live
            .round
            .plunder
            .pulses
            .retain(|(handle, ..)| handle.read().running);
        let handle = Shared::new(pulses::Pulse::new(
            pulse.delay(),
            Some(Shared::new(Vec::new())),
            pulses::Class::Other,
            pulse.class().into(),
        ));
        let submitted = self
            .live
            .run_content_pulse(&player, handle.clone(), |_| true)
            .map_err(Error::Binding)?;
        if submitted {
            self.live.walk.stopping_pulses.push(handle.clone());
            self.live.round.plunder.pulses.push((handle, *p, pulse));
        }
        Ok(())
    }
    fn varbit_id(&mut self, scenery: &Scenery<doors::Handle>) -> Result<i32> {
        // `asScenery().definition.varbitID`.
        let definition = self.live.walk.scene.definitions.for_id(scenery.id);
        Ok(definition.read().config_file_id)
    }
    fn send_dialogue(&mut self, p: &usize, message: &str) -> Result<()> {
        // dialogueInterpreter.sendDialogue(*splitLines(message)).
        let lines = api::ui::split_lines(message, 54).map_err(fail)?;
        let p = self.p(*p)?;
        let interpreter = self.live.interpreter_of(&p);
        let lines = crate::world::plain_dialogue::Lines::new(
            lines.iter().map(|l| Some(utf16(l))).collect(),
        );
        let sent = interpreter.send_dialogue(self.live, Some(&lines));
        self.live.inner.drain(&p);
        sent.map(|_| ()).map_err(fail)
    }
    fn send_message(&mut self, p: &usize, message: &str) -> Result<()> {
        let message = message.to_owned();
        self.api(*p, move |h, p| api::ui::send_message(h, p, &message))
    }
    fn send_news(&mut self, message: &str) -> Result<()> {
        // Repository.sendNews(message, 12, "CC6600").
        let repository = self.live.repository.clone();
        repository
            .send_news(self.live, message, 12, "CC6600", false)
            .map_err(fail)
    }
    fn animation_duration(&mut self, id: i32) -> Result<i32> {
        Ok(crate::world::animation::Animation::new(id).duration(&mut self.live.walk.animations))
    }
    fn animate(&mut self, p: &usize, id: i32) -> Result<()> {
        self.api(*p, |h, p| {
            api::visuals::animate(h, p, &api::Value::Int(id), false)
        })
    }
    fn reward_xp(&mut self, p: &usize, skill: i32, amount: f64) -> Result<()> {
        self.api(*p, |h, p| api::services::reward_xp(h, p, skill, amount))
    }
    fn impact(&mut self, p: &usize, amount: i32) -> Result<()> {
        // ContentAPI.impact: `manualHit(entity, amount, NORMAL)`, then
        // `playHurtAudio(entity)`.
        let p = self.p(*p)?;
        let kind = Some(cp::HitsplatType::Normal);
        impact::manual_hit(self.live, &p, Some(&p), amount, kind).map_err(fail)?;
        self.live.content_hurt_audio(&p, 0);
        self.live.inner.drain(&p);
        Ok(())
    }
    fn send_chat(&mut self, p: &usize, message: &str) -> Result<()> {
        let message = message.to_owned();
        self.api(*p, move |h, p| api::ui::send_chat(h, p, &message, -1))
    }
    fn animate_scenery(&mut self, scenery: &Scenery<doors::Handle>, id: i32) -> Result<()> {
        // animateScenery(obj, id): the animation with the object set,
        // flagged on the object's chunk.
        let animated = {
            let o = scenery.node.read();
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
    fn lock(&mut self, p: &usize, ticks: i32) -> Result<()> {
        let p = self.p(*p)?;
        let state = &mut self.live.inner.state;
        let locks = state.locks(&p.0).map_err(fail)?;
        locks
            .lock(ticks, state, &mut action_locks::Clock)
            .map_err(fail)
    }
    fn apply_poison(&mut self, p: &usize, severity: i32) -> Result<()> {
        let p = self.p(*p)?;
        let applied = super::super::combat::death::apply_poison(self.live, &p, &p, severity);
        self.live.inner.drain(&p);
        applied.map_err(fail)
    }
    fn add_item_or_drop(&mut self, p: &usize, id: i32) -> Result<()> {
        self.api(*p, |h, p| api::items::add_item_or_drop(h, p, id, 1))
    }
    fn set_varbit(&mut self, p: &usize, id: i32, value: i32) -> Result<()> {
        // ContentAPI setVarbit: a varbit without a definition is logged and
        // skipped.
        self.variables(*p, |ctx, owner| {
            if crate::player::variables::Context::definition(ctx, id)?.is_none() {
                return Ok(());
            }
            crate::player::variables::set_varbit(ctx, Some(owner), id, value, false)
        })
    }
    fn set_varp(&mut self, p: &usize, index: i32, value: i32) -> Result<()> {
        self.variables(*p, |ctx, owner| {
            crate::player::variables::set_varp(ctx, Some(owner), index, value, false)
        })
    }
    fn in_inventory(&mut self, p: &usize, id: i32) -> Result<bool> {
        self.api(*p, |h, p| api::items::in_inventory(h, p, id, 1))
    }
    fn teleport(&mut self, p: &usize, location: Loc) -> Result<()> {
        // teleport(entity, loc): `properties.teleportLocation = loc`.
        self.live
            .set_teleport_location_of(*p, location)
            .map_err(Error::Binding)
    }
    fn attribute(&mut self, p: &usize, key: &str) -> Result<bool> {
        let key = key.to_owned();
        match self.api(*p, move |h, p| {
            api::state::get_attribute(h, p, &key, api::Value::Bool(false))
        })? {
            api::Value::Bool(v) => Ok(v),
            other => Err(Error::Binding(format!(
                "getAttribute: a Boolean expected, got {other:?}"
            ))),
        }
    }
    fn set_attribute(&mut self, p: &usize, key: &str) -> Result<()> {
        let key = key.to_owned();
        self.api(*p, move |h, p| {
            api::state::set_attribute(h, p, &key, &api::Value::Bool(true))
        })
    }
    fn location_attribute(&mut self, p: &usize, _: &str, default: Loc) -> Result<Loc> {
        Ok(*self.live.round.plunder.entrances.get(p).unwrap_or(&default))
    }
    fn set_location_attribute(&mut self, p: &usize, _: &str, value: Loc) -> Result<()> {
        self.live.round.plunder.entrances.insert(*p, value);
        Ok(())
    }
    fn open_dialogue(&mut self, p: &usize, dialogue: Open) -> Result<()> {
        let p = self.p(*p)?;
        let interpreter = self.live.interpreter_of(&p);
        // openDialogue: `dialogueInterpreter.close()` first.
        interpreter.close(self.live).map_err(fail)?;
        let opened = match dialogue {
            Open::Key(key) => interpreter.open(self.live, key, &[]).map(|_| ()),
            Open::LeaveFile => {
                let file = File::new(LeaveFile);
                interpreter.open_file(self.live, Some(&file), &[])
            }
        };
        self.live.inner.drain(&p);
        opened.map_err(fail)
    }
    fn spawn_attacker(&mut self, kind: Attacker, p: &usize, _: Loc) -> Result<()> {
        // `new X(player.location, player)` and the rest (super::plunder_npc).
        let kind = match kind {
            Attacker::Mummy => crate::world::plunder_npc::Kind::Mummy,
            Attacker::Swarm => crate::world::plunder_npc::Kind::Swarm,
        };
        let p = self.p(*p)?;
        self.live.plunder_npc_spawn(kind, &p).map_err(fail)
    }
    fn next_int(&mut self, bound: i32) -> Result<i32> {
        Ok(crate::world::drop_tables::random::Source::next_int(
            &mut self.live.inner.generators,
            bound,
        ))
    }
    fn next_double(&mut self) -> Result<f64> {
        // RandomFunction.RANDOM.nextDouble().
        Ok(self.live.inner.generators.shared_next_double())
    }
    fn kotlin_random(&mut self, bound: i32) -> Result<i32> {
        self.live
            .inner
            .generators
            .thread_local
            .next_int(bound)
            .ok_or(Error::Index)
    }
    fn now_millis(&mut self) -> Result<i64> {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(fail)?;
        Ok(now.as_millis() as i64)
    }
}

impl pp::Talk for Plunder<'_> {
    fn npcl(&mut self, _: &usize, expr: Expr, msg: &str) -> Result<()> {
        let plugin = self.plugin.clone().ok_or(Error::Null)?;
        plugin
            .npcl(self.live, Some(expression(expr)), Some(&utf16(msg)))
            .map(|_| ())
            .map_err(fail)
    }
    fn playerl(&mut self, _: &usize, expr: Expr, msg: &str) -> Result<()> {
        let plugin = self.plugin.clone().ok_or(Error::Null)?;
        plugin
            .playerl(self.live, Some(expression(expr)), Some(&utf16(msg)))
            .map(|_| ())
            .map_err(fail)
    }
    fn send_options(&mut self, _: &usize, title: &str, options: &[&str]) -> Result<()> {
        let interpreter = self.interpreter()?;
        let lines = crate::world::content::java_plugin::lines(options);
        interpreter
            .send_options(self.live, Some(text(title)), &lines)
            .map(|_| ())
            .map_err(fail)
    }
    fn end(&mut self, _: &usize) -> Result<()> {
        if let Some(plugin) = self.plugin.clone() {
            return plugin.end(self.live).map_err(fail);
        }
        let file = self.file.clone().ok_or(Error::Null)?;
        file.end(self.live).map_err(fail)
    }
}

fn dialogue_error(class: &str, e: Error) -> d::Error {
    match e {
        Error::Null => d::Error::Null,
        Error::Index => d::Error::Binding(format!("{class}: index out of bounds")),
        Error::Binding(text) => d::Error::Binding(format!("{class}: {text}")),
    }
}

/// The leave-tomb DialogueFile.
pub struct LeaveFile;
impl FileBody<Live> for LeaveFile {
    fn class_name(&self) -> &str {
        pp::LEAVE_FILE_CLASS
    }
    fn handle(&self, host: &mut Live, this: &File<Live>, _: i32, button: i32) -> d::Result<()> {
        let player = this.player().ok_or(d::Error::Null)?;
        let mut stage = this.base_stage();
        let mut h = Plunder {
            live: host,
            plugin: None,
            file: Some(this.clone()),
        };
        let result = pp::leave_file(&mut h, &player.node, &mut stage, button);
        this.set_base_stage(stage);
        host.inner.drain(&P(player));
        result.map_err(|e| dialogue_error(pp::LEAVE_FILE_CLASS, e))
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// Which ported DialoguePlugin a [`MummyDialogue`] runs.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Talker {
    /// GuardianMummyDialogue.
    Mummy,
    /// TarikDialogue.
    Tarik,
}
impl Talker {
    fn class(self) -> &'static str {
        match self {
            Talker::Mummy => pp::DIALOGUE_CLASS,
            Talker::Tarik => pp::TARIK_DIALOGUE_CLASS,
        }
    }
}

/// GuardianMummyDialogue or TarikDialogue as a native DialoguePlugin: its
/// `stage`.
pub struct MummyDialogue {
    talker: Talker,
    stage: Mutex<i32>,
}
impl MummyDialogue {
    fn new(talker: Talker) -> Self {
        MummyDialogue {
            talker,
            stage: Mutex::new(0),
        }
    }
    fn run<T>(
        &self,
        host: &mut Live,
        this: &Plugin<Live>,
        f: impl FnOnce(&mut Plunder<'_>, usize, &mut i32) -> Result<T>,
    ) -> d::Result<T> {
        let player = this.player().ok_or(d::Error::Null)?;
        let mut stage = *self.stage.lock().map_err(|_| d::Error::Null)?;
        let mut h = Plunder {
            live: host,
            plugin: Some(this.clone()),
            file: None,
        };
        let result = f(&mut h, player.node, &mut stage);
        host.inner.drain(&P(player));
        *self.stage.lock().map_err(|_| d::Error::Null)? = stage;
        this.set_stage(stage);
        result.map_err(|e| dialogue_error(self.talker.class(), e))
    }
}
impl PluginBody<Live> for MummyDialogue {
    fn class_name(&self) -> &str {
        self.talker.class()
    }
    fn ids(&self, _: &mut Live, _: &Plugin<Live>) -> d::Result<Vec<i32>> {
        Ok(vec![match self.talker {
            Talker::Mummy => pp::GUARDIAN_MUMMY,
            Talker::Tarik => pp::TARIK,
        }])
    }
    fn new_instance(
        &self,
        host: &mut Live,
        _: &Plugin<Live>,
        player: Option<d::NodeHandle>,
    ) -> d::Result<Option<Plugin<Live>>> {
        Plugin::new(host, player, MummyDialogue::new(self.talker)).map(Some)
    }
    fn open(&self, host: &mut Live, this: &Plugin<Live>, _: &[Arg<Live>]) -> d::Result<bool> {
        let talker = self.talker;
        self.run(host, this, |h, p, _| match talker {
            Talker::Mummy => pp::mummy_open(h, &p),
            Talker::Tarik => pp::tarik_open(h, &p),
        })
    }
    fn handle(&self, host: &mut Live, this: &Plugin<Live>, _: i32, button: i32) -> d::Result<bool> {
        let talker = self.talker;
        self.run(host, this, |h, p, stage| match talker {
            Talker::Mummy => pp::mummy_handle(h, &p, stage, button),
            Talker::Tarik => pp::tarik_handle(h, &p, stage, button),
        })
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

impl Live {
    /// PyramidPlunderMinigame's `defineListeners` and PlunderData's
    /// initialiser (the guardian mummy, the first entrance), and
    /// GuardianMummyDialogue's and TarikDialogue's `init()`, if the class scan
    /// names them.
    pub fn install_pyramid_plunder(&mut self) -> std::result::Result<(), String> {
        let err = |e: &dyn std::fmt::Debug| format!("{}: {e:?}", pp::CLASS);
        if crate::startup::scan::section("scan.contentInterfaces").contains(&pp::CLASS) {
            let registry = self.item_actions.listeners.clone();
            for (ids, kind, option, handler) in pp::registrations() {
                let kind = match kind {
                    Kind::Scenery => LKind::Scenery,
                    Kind::Npc => LKind::Npc,
                };
                let function =
                    Function::new(FunctionKind::On, handler.lambda(), PlunderFn(handler));
                registry
                    .add_ids(
                        &super::Ctx(self),
                        &ids,
                        kind.ordinal(),
                        &[utf16(option)],
                        function,
                    )
                    .map_err(|e| err(&e))?;
            }
            // PlunderData's initialiser: `NPC(4476, ...)` with
            // `isNeverWalks = true`, `init()`; `currentEntrance`.
            let [x, y, z] = pp::MUMMY_SPAWN;
            let mummy = self
                .npc_construct(
                    pp::GUARDIAN_MUMMY,
                    Some(doors::Location::new(x, y, z)),
                    None,
                )
                .map_err(|e| err(&e))?;
            {
                let row = self
                    .inner
                    .npcs
                    .rows
                    .get(&mummy.node)
                    .ok_or("the guardian mummy")?;
                row.brain.fields.write().never_walks = true;
            }
            self.npc_init(mummy.node).map_err(|e| err(&e))?;
            let entrance = {
                let mut h = Plunder {
                    live: self,
                    plugin: None,
                    file: None,
                };
                pp::initial_entrance(&mut h).map_err(|e| err(&e))?
            };
            self.round.plunder.data = Some(Data::new(entrance));
            self.round.plunder.installed = true;
        }
        // The class scan's DialoguePlugin init() of GuardianMummyDialogue and
        // TarikDialogue, in scan.initializable order.
        let scanned = crate::startup::scan::section("scan.initializable");
        for class in scanned {
            let talker = match class {
                c if c == pp::DIALOGUE_CLASS => Talker::Mummy,
                c if c == pp::TARIK_DIALOGUE_CLASS => Talker::Tarik,
                _ => continue,
            };
            let registry = self.round.talk.registry.clone();
            Plugin::prototype(MummyDialogue::new(talker))
                .init(self, &registry)
                .map_err(|e| format!("{}: {e:?}", talker.class()))?;
        }
        Ok(())
    }

    /// A handler of `defineListeners` on its node.
    pub fn plunder_on(&mut self, handler: Handler, player: &Node, node: &Node) -> Result<bool> {
        let Node::Player(player) = player else {
            return Err(Error::Binding(
                "a Pyramid Plunder handler without a player".into(),
            ));
        };
        let scenery = match node {
            Node::Scenery(object) => {
                let (id, location) = {
                    let o = object.read();
                    (o.id, o.location.coordinates())
                };
                Some(Scenery {
                    id,
                    location,
                    node: object.clone(),
                })
            }
            _ => None,
        };
        let p = P(player.clone());
        let mut h = Plunder {
            live: self,
            plugin: None,
            file: None,
        };
        let result = pp::handle(&mut h, handler, &p.node(), scenery.as_ref());
        self.inner.drain(&p);
        result
    }

    /// PyramidPlunderMinigame's `tick()` (a TickListener).
    pub fn plunder_tick(&mut self) -> std::result::Result<(), String> {
        if !self.round.plunder.installed {
            return Ok(());
        }
        let mut h = Plunder {
            live: self,
            plugin: None,
            file: None,
        };
        pp::tick(&mut h).map_err(|e| format!("PyramidPlunderMinigame.tick: {e:?}"))
    }

    /// PyramidPlunderMinigame's `logout(player)` (a LogoutListener).
    pub fn plunder_logout(&mut self, p: &P) -> std::result::Result<(), String> {
        if !self.round.plunder.installed {
            return Ok(());
        }
        let mut h = Plunder {
            live: self,
            plugin: None,
            file: None,
        };
        pp::logout(&mut h, &p.node()).map_err(|e| format!("PyramidPlunderMinigame.logout: {e:?}"))
    }

    /// A pulse of this binding by identity: `Some` with whether the runner
    /// drops it.
    pub fn plunder_pulse_body(&mut self, pulse: &pulses::Handle) -> Option<Result<bool>> {
        let pulses = &mut self.round.plunder.pulses;
        let at = pulses.iter().position(|(h, ..)| h.same(pulse))?;
        let (handle, owner, mut task) = pulses.remove(at);
        if !self.inner.players.contains_key(&owner) {
            return Some(Ok(true));
        }
        let p = match self.inner.state.retain_node(owner) {
            Ok(h) => P(h),
            Err(e) => return Some(Err(fail(e))),
        };
        let mut h = Plunder {
            live: self,
            plugin: None,
            file: None,
        };
        let result = task.pulse(&mut h, &owner);
        self.inner.drain(&p);
        match result {
            // A body that ran another pulse on the manager stopped itself.
            Ok(false) if handle.read().running => {
                self.round.plunder.pulses.push((handle, owner, task));
                Some(Ok(false))
            }
            Ok(_) => {
                pulses::stop_base(&handle);
                Some(Ok(true))
            }
            Err(e) => {
                // Pulse.update catches the body's exception and stops.
                pulses::stop_base(&handle);
                Some(Err(e))
            }
        }
    }

    /// A pulse of this binding stopped by its pulse manager: no `stop()`
    /// override.
    pub fn plunder_pulse_stopped(&mut self, pulse: &pulses::Handle) -> bool {
        let pulses = &mut self.round.plunder.pulses;
        match pulses.iter().position(|(h, ..)| h.same(pulse)) {
            Some(at) => {
                pulses.remove(at);
                true
            }
            None => false,
        }
    }
}

impl Live {
    /// A player removed from the world: its pulses stop and its
    /// "pyramid-entrance" (an unsaved attribute) goes with it.
    pub fn plunder_forget(&mut self, node: usize) {
        let plunder = &mut self.round.plunder;
        plunder.pulses.retain(|(handle, owner, _)| {
            if *owner == node {
                pulses::stop_base(handle);
            }
            *owner != node
        });
        plunder.entrances.remove(&node);
    }
}
