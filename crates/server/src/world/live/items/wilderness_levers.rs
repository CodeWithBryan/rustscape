//! The Wilderness levers in the live world (`world::wilderness_levers`,
//! corpus `fixtures/wilderness-levers`): WildernessLeverPlugin's and
//! KBDPlugin's scenery handlers put on their definitions' keys at boot when
//! the class scan names WildernessLeverPlugin and WildernessPlugin (whose
//! `newInstance` makes KBDPlugin's), LeverDialogue as a native dialogue
//! plugin under `getDialogueKey("wilderness-lever")`, WildernessGateHandler's
//! "open" in the InteractionListeners registry when `scan.contentInterfaces`
//! names it, and GateDialogue as a native DialogueFile opened by ContentAPI
//! openDialogue.
//!
//! `Lever` is the library's `Host` over the live world: the player's
//! location, locks and animator, the sound packet, the world pulser (each
//! pulse a [`Task`] whose body is [`Live::wilderness_pulse_body`]; the
//! ticked message of `sendMessage(message, ticks)` is one too), the player's
//! timers, the teleporter (super::super::magic's), `SceneryBuilder.replace`
//! for a restore time over the cache scene, the saved Kolodion stage, the
//! dialogue interpreter, the attributes, the door binding's
//! `handleAutowalkDoor`, the skull manager's deep wilderness flag, the combat
//! pulse's `isInCombat` and ClimbActionHandler (world::global_handlers).
//! WildernessPlugin's own handler (37749, 37928, 37929, 38811, 39191,
//! 39188) is not ported: those pairs keep the door claims' refusal. The
//! binding has no JVM corpus of its own.
use super::super::{P, host::Live};
use super::doors::Opener;
use crate::{
    definitions::{item::Shared, option_handler},
    pulses,
    world::{
        content::java_plugin::lines,
        content_api as api,
        dialogue::{
            self as d, Arg, FacialExpression, File, FileBody, Plugin, PluginBody, Target, Topic,
            TopicData,
        },
        doors,
        interaction_listeners::{Function, FunctionKind},
        player_managers::skull,
        scenery as builder,
        teleport::{self as tp, TeleportType},
        wilderness_levers::{
            self as wl, Callback, Class, Error, Host, LeverSet, Node, Pulse, Result,
        },
    },
};
use std::sync::{Arc, Mutex};

/// A class's handler object on the scenery definitions.
#[derive(Clone, Copy, Debug)]
pub struct WildernessLeverPlugin(pub Class);
impl option_handler::NativeOptionHandler for WildernessLeverPlugin {}

/// WildernessGateHandler's lambda in the live InteractionListeners registry.
#[derive(Clone, Copy, Debug)]
pub struct GateListen;
impl crate::world::component_objects::NativeObject for GateListen {}

/// What a submitted pulse of these classes does when it is due.
pub enum Task {
    /// `pullLever`'s pulse.
    Lever(Pulse),
    /// `PacketDispatch.sendMessage(message, ticks)`.
    Message(String),
}

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

/// The scenery of the option as the library sees it.
pub fn node_of(object: &doors::Handle) -> Node {
    let o = object.read();
    Node {
        id: o.id,
        location: o.location.coordinates(),
        rotation: o.rotation,
    }
}

/// `world::wilderness_levers`'s host over the live world, for one player,
/// with the scenery of the option and the dialogue or file it runs in.
struct Lever<'a> {
    live: &'a mut Live,
    p: P,
    object: Option<doors::Handle>,
    plugin: Option<Plugin<Live>>,
    file: Option<File<Live>>,
}

impl Lever<'_> {
    fn object(&mut self, node: &Node) -> Result<doors::Handle> {
        if let Some(object) = &self.object
            && node_of(object) == *node
        {
            return Ok(object.clone());
        }
        let [x, y, z] = node.location;
        let walk = &mut self.live.walk;
        walk.scene
            .context(&mut walk.maps)
            .object(doors::Location::new(x, y, z), -1, -1)
            .map_err(fail)?
            .ok_or(Error::Null)
    }
    fn api<T>(
        &mut self,
        f: impl FnOnce(
            &mut crate::world::live::ported::content_api::LiveApi<'_>,
            &crate::world::live::ported::content_api::Node,
        ) -> api::Result<T>,
    ) -> Result<T> {
        let node = self.live.content_api_player(&self.p.0).map_err(fail)?;
        let result = self.live.with_content_api(|h| f(h, &node)).map_err(fail);
        self.live.inner.drain(&self.p);
        result
    }
    /// `GameWorld.getPulser().submit(new Pulse(delay, player) {...})`.
    fn submit_task(&mut self, delay: i32, class: &str, task: Task) -> Result<()> {
        let handle = Shared::new(pulses::Pulse::new(
            delay,
            Some(Shared::new(Vec::new())),
            pulses::Class::Other,
            class.into(),
        ));
        self.live
            .driver
            .pulser()
            .submit(Some(handle.clone()))
            .map_err(fail)?;
        let owner = self.p.node();
        self.live
            .round
            .wilderness_pulses
            .push((handle, owner, task));
        Ok(())
    }
    fn plugin(&self) -> Result<Plugin<Live>> {
        self.plugin
            .clone()
            .ok_or_else(|| Error::Binding("LeverDialogue: no dialogue plugin".into()))
    }
    fn file(&self) -> Result<File<Live>> {
        self.file
            .clone()
            .ok_or_else(|| Error::Binding("GateDialogue: no dialogue file".into()))
    }
    fn send_lines(&mut self, text: &[&str]) -> Result<()> {
        let interpreter = self.live.interpreter_of(&self.p);
        let sent = interpreter.send_dialogue(self.live, Some(&lines(text)));
        self.live.inner.drain(&self.p);
        sent.map(drop).map_err(fail)
    }
}

impl Host for Lever<'_> {
    fn player_location(&mut self) -> Result<[i32; 3]> {
        self.live
            .inner
            .state
            .node_location(self.p.node())
            .map_err(fail)?
            .map(|l| l.coordinates())
            .ok_or(Error::Null)
    }
    fn lock(&mut self, ticks: i32) -> Result<()> {
        // Entity.lock(ticks).
        self.api(|h, p| api::state::lock(h, p, ticks))
    }
    fn animate(&mut self, id: i32) -> Result<()> {
        self.live
            .entity_visualize(
                &self.p,
                Some(crate::world::animation::Animation::new(id)),
                None,
            )
            .map_err(fail)
    }
    fn animate_api(&mut self, id: i32, forced: bool) -> Result<()> {
        self.api(|h, p| api::visuals::animate(h, p, &api::Value::Int(id), forced))
    }
    fn play_audio(&mut self, id: i32, delay: i32, loops: i32, _: i32) -> Result<()> {
        // ContentAPI playAudio(player, id) with no location: the player's
        // own sound packet.
        self.live.inner.queue_native(
            &self.p,
            rs09_protocol::game::updates::synth_sound(id, loops, delay),
        );
        Ok(())
    }
    fn submit(&mut self, delay: i32, pulse: Pulse) -> Result<()> {
        let class = "content.region.kandarin.ardougne.handlers.WildernessLeverPlugin$1";
        self.submit_task(delay, class, Task::Lever(pulse))
    }
    fn has_timer(&mut self, name: &str) -> Result<bool> {
        self.live.has_timer_of(self.p.node(), name).map_err(fail)
    }
    fn message(&mut self, text: &str) -> Result<()> {
        self.live.inner.message(&self.p, text).map_err(fail)
    }
    fn message_later(&mut self, text: &str, ticks: i32) -> Result<()> {
        // PacketDispatch.sendMessage(message, ticks): a Pulse(ticks, player)
        // that sends it.
        let class = "core.net.packet.PacketDispatch$1";
        self.submit_task(ticks, class, Task::Message(text.to_owned()))
    }
    fn api_message(&mut self, text: &str) -> Result<()> {
        self.live.inner.message(&self.p, text).map_err(fail)
    }
    fn teleport(&mut self, to: [i32; 3], kind: &'static str, teleport_type: i32) -> Result<()> {
        let kind = TeleportType::from_name(kind)
            .ok_or_else(|| Error::Binding(format!("TeleportType.{kind}")))?;
        let [x, y, z] = to;
        let location = doors::Location::new(x, y, z);
        let p = self.p.clone();
        let sent = self.live.with_teleports(|h| {
            let manager = tp::Host::teleporter(h, &p)?;
            manager.send(h, Some(&location), Some(kind), teleport_type)
        });
        self.live.inner.drain(&p);
        sent.map(drop).map_err(fail)
    }
    fn replace_for(&mut self, node: &Node, to: i32, ticks: i32) -> Result<()> {
        // SceneryBuilder.replace(remove, construct, ticks): clipped.
        let remove = self.object(node)?;
        let (location, shape, rotation) = {
            let o = remove.read();
            (o.location.clone(), o.shape, o.rotation)
        };
        let walk = &mut self.live.walk;
        let construct = crate::world::scenery_node::construct(
            &mut walk.scene.definitions,
            to,
            location,
            shape,
            rotation,
            false,
        )
        .map_err(fail)?;
        let mut world = walk.scene.context(&mut walk.maps);
        builder::replace(
            &mut world,
            Some(&remove),
            Some(&construct),
            builder::ReplaceMode::Temporary { clip: true, ticks },
        )
        .map(|_| ())
        .map_err(fail)
    }
    fn killed_kolodion(&mut self) -> Result<bool> {
        self.live
            .inner
            .with_profile(&self.p, |profile| {
                profile.saved.activity.has_killed_kolodion()
            })
            .map_err(fail)
    }
    fn send_dialogues(&mut self, npc: i32, text: &[&str]) -> Result<()> {
        // DialogueInterpreter.sendDialogues(npcId, null, messages): the
        // expression's -1 animation.
        let interpreter = self.live.interpreter_of(&self.p);
        let sent = interpreter.send_dialogues(self.live, npc, -1, false, &lines(text));
        self.live.inner.drain(&self.p);
        sent.map(drop).map_err(fail)
    }
    fn open_lever_dialogue(&mut self, set: LeverSet, id: i32) -> Result<()> {
        // player.getDialogueInterpreter().open("wilderness-lever", set, id):
        // its answer is not read.
        let interpreter = self.live.interpreter_of(&self.p);
        let name: Vec<u16> = wl::LEVER_DIALOGUE_NAME.encode_utf16().collect();
        let args = [Arg::Object("LeverSets", Arc::new(set)), Arg::Int(id)];
        let opened = interpreter.open_named(self.live, Some(&name), &args);
        self.live.inner.drain(&self.p);
        opened.map(drop).map_err(fail)
    }
    fn enhanced_deep_wilderness(&mut self) -> Result<bool> {
        Ok(self.live.zones.enhanced_deep_wilderness)
    }
    fn send_dialogue(&mut self, text: &[&str]) -> Result<()> {
        // LeverDialogue's interpreter.sendDialogue(messages).
        self.send_lines(text)
    }
    fn options(&mut self, options: &[&str]) -> Result<()> {
        let plugin = self.plugin()?;
        let sent = plugin.options(self.live, &lines(options));
        self.live.inner.drain(&self.p);
        sent.map(drop).map_err(fail)
    }
    fn end(&mut self) -> Result<()> {
        let plugin = self.plugin()?;
        let ended = plugin.end(self.live);
        self.live.inner.drain(&self.p);
        ended.map_err(fail)
    }
    fn attribute_flag(&mut self, key: &str) -> Result<bool> {
        let value =
            self.api(|h, p| api::state::get_attribute(h, p, key, api::Value::Bool(false)))?;
        match value {
            api::Value::Bool(b) => Ok(b),
            other => Err(Error::Binding(format!(
                "ClassCastException: {key} holds {other:?}"
            ))),
        }
    }
    fn set_attribute_flag(&mut self, key: &str) -> Result<()> {
        self.api(|h, p| api::state::set_attribute(h, p, key, &api::Value::Bool(true)))
    }
    fn open_gate_dialogue(&mut self, callback: Callback, first_line: &str) -> Result<()> {
        let file = File::new(GateBody {
            callback,
            first_line: first_line.to_owned(),
        });
        let dialogue = crate::world::dialogue_dsl::Dialogue::File(file);
        let opened =
            crate::world::dialogue_dsl::api::open_dialogue(self.live, &self.p.0, &dialogue, &[]);
        self.live.inner.drain(&self.p);
        opened.map_err(fail)
    }
    fn send_dialogue_lines(&mut self, text: &[&str]) -> Result<()> {
        // ContentAPI sendDialogueLines: the interpreter's sendDialogue.
        self.send_lines(text)
    }
    fn show_topics(&mut self, topics: &[(&str, i32)]) -> Result<()> {
        // Topic(NEUTRAL, text, stage, skipPlayer = true).
        let topics: Vec<Topic<Live>> = topics
            .iter()
            .map(|(text, stage)| {
                Topic::new(TopicData {
                    expr: FacialExpression::Neutral,
                    text: d::text(text),
                    to_stage: Target::Stage(*stage),
                    skip_player: true,
                    show_condition: None,
                })
            })
            .collect();
        let file = self.file()?;
        let shown = file.show_topics(self.live, &topics, Some(&d::text("Select an Option")));
        self.live.inner.drain(&self.p);
        shown.map(drop).map_err(fail)
    }
    fn set_file_stage(&mut self, stage: i32) -> Result<()> {
        let file = self.file()?;
        file.set_stage(self.live, stage).map_err(fail)
    }
    fn file_end(&mut self) -> Result<()> {
        let file = self.file()?;
        let ended = file.end(self.live);
        self.live.inner.drain(&self.p);
        ended.map_err(fail)
    }
    fn autowalk(&mut self, node: &Node) -> Result<()> {
        // ContentAPI handleAutowalkDoor: DoorActionHandler.getEndLocation,
        // then handleAutowalkDoorWithLocation; the answer is not read.
        let door = self.object(node)?;
        let player = self.p.node();
        let mut opener = Opener { live: self.live };
        let end = doors::end_location(&mut opener, player, &door).map_err(fail)?;
        doors::autowalk(&mut opener, player, &door, end)
            .map(|_| ())
            .map_err(fail)
    }
    fn deep_wilderness(&mut self) -> Result<bool> {
        skull::answers::is_deep_wilderness(self.live, &self.p.0).map_err(fail)
    }
    fn set_deep_wilderness(&mut self, deep: bool) -> Result<()> {
        let set = skull::set_deep_wilderness(self.live, &self.p.0, deep);
        self.live.inner.drain(&self.p);
        set.map_err(fail)
    }
    fn in_combat(&mut self) -> Result<bool> {
        // CombatPulse.isInCombat: the combat-attacker attribute's pulse is
        // attacking (super::super::combat).
        Ok(
            match self.live.inner.attribute(self.p.node(), "combat-attacker") {
                Some(super::super::combat::Attr::Entity(attacker)) => {
                    self.live.inner.combat_is_attacking(attacker.node())
                }
                _ => false,
            },
        )
    }
    fn climb(&mut self, animation: i32, to: [i32; 3]) -> Result<()> {
        let p = self.p.clone();
        let climbed = crate::world::global_handlers::climb::climb(
            &mut super::super::global::GHost { live: self.live },
            &super::super::global::GNode::Entity(p.clone()),
            Some(animation),
            to,
            &[],
        );
        self.live.inner.drain(&p);
        climbed.map(|_| ()).map_err(fail)
    }
    fn climb_ladder(&mut self, ladder: &Node, option: &str) -> Result<()> {
        let ladder = self.object(ladder)?;
        let p = self.p.clone();
        let climbed = crate::world::global_handlers::climb::climb_ladder(
            &mut super::super::global::GHost { live: self.live },
            &super::super::global::GNode::Entity(p.clone()),
            Some(&super::super::global::GNode::Scenery(ladder)),
            Some(option),
        );
        self.live.inner.drain(&p);
        climbed.map(|_| ()).map_err(fail)
    }
}

fn dialogue_error(class: &str, e: Error) -> d::Error {
    match e {
        Error::Null => d::Error::Null,
        Error::Binding(t) => d::Error::Binding(format!("{class}: {t}")),
    }
}

/// LeverDialogue as a native DialoguePlugin: its `lever` and `id`.
#[derive(Default)]
pub struct LeverTalk {
    args: Mutex<Option<(LeverSet, i32)>>,
}
impl LeverTalk {
    fn host<'a>(live: &'a mut Live, this: &Plugin<Live>) -> d::Result<Lever<'a>> {
        let player = P(this.player().ok_or(d::Error::Null)?);
        Ok(Lever {
            live,
            p: player,
            object: None,
            plugin: Some(this.clone()),
            file: None,
        })
    }
}
impl PluginBody<Live> for LeverTalk {
    fn class_name(&self) -> &str {
        wl::LEVER_DIALOGUE_CLASS
    }
    fn ids(&self, _: &mut Live, _: &Plugin<Live>) -> d::Result<Vec<i32>> {
        let name: Vec<u16> = wl::LEVER_DIALOGUE_NAME.encode_utf16().collect();
        Ok(vec![d::Registry::<Live>::dialogue_key(&name)])
    }
    fn new_instance(
        &self,
        host: &mut Live,
        _: &Plugin<Live>,
        player: Option<d::NodeHandle>,
    ) -> d::Result<Option<Plugin<Live>>> {
        Plugin::new(host, player, LeverTalk::default()).map(Some)
    }
    fn open(&self, host: &mut Live, this: &Plugin<Live>, args: &[Arg<Live>]) -> d::Result<bool> {
        // `lever = (LeverSets) args[0]; id = (int) args[1]`.
        let set = match args.first() {
            Some(Arg::Object(_, v)) => *v
                .downcast_ref::<LeverSet>()
                .ok_or_else(|| d::Error::Binding("ClassCastException: LeverSets".into()))?,
            Some(_) => return Err(d::Error::Binding("ClassCastException: LeverSets".into())),
            None => return Err(d::Error::Index),
        };
        let id = match args.get(1) {
            Some(Arg::Int(id)) => *id,
            Some(_) => return Err(d::Error::Binding("ClassCastException: Integer".into())),
            None => return Err(d::Error::Index),
        };
        *self.args.lock().map_err(|_| d::Error::Null)? = Some((set, id));
        let p = P(this.player().ok_or(d::Error::Null)?);
        let mut h = Self::host(host, this)?;
        let opened = wl::lever_open(&mut h, set, id);
        host.inner.drain(&p);
        opened.map_err(|e| dialogue_error(wl::LEVER_DIALOGUE_CLASS, e))
    }
    fn handle(&self, host: &mut Live, this: &Plugin<Live>, _: i32, button: i32) -> d::Result<bool> {
        let (set, id) = (*self.args.lock().map_err(|_| d::Error::Null)?).ok_or(d::Error::Null)?;
        let p = P(this.player().ok_or(d::Error::Null)?);
        let stage = this.stage();
        let mut h = Self::host(host, this)?;
        let next = wl::lever_handle(&mut h, set, id, stage, button);
        host.inner.drain(&p);
        let next = next.map_err(|e| dialogue_error(wl::LEVER_DIALOGUE_CLASS, e))?;
        if next != stage {
            this.set_stage(next);
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// WildernessGateHandler's `GateDialogue(callback, firstLine)`.
pub struct GateBody {
    callback: Callback,
    first_line: String,
}
impl FileBody<Live> for GateBody {
    fn class_name(&self) -> &str {
        wl::GATE_DIALOGUE_CLASS
    }
    fn handle(&self, host: &mut Live, this: &File<Live>, _: i32, _: i32) -> d::Result<()> {
        let p = P(this.player().ok_or(d::Error::Null)?);
        let stage = this.stage(host)?;
        let mut h = Lever {
            live: host,
            p: p.clone(),
            object: None,
            plugin: None,
            file: Some(this.clone()),
        };
        let done = wl::gate_dialogue(&mut h, self.callback, &self.first_line, stage);
        host.inner.drain(&p);
        done.map_err(|e| dialogue_error(wl::GATE_DIALOGUE_CLASS, e))
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

impl Live {
    /// WildernessLeverPlugin's and WildernessPlugin's `newInstance(null)`
    /// (KBDPlugin's lines only), if the class scan names them, with
    /// LeverDialogue's `ClassScanner.definePlugin` (init() under its key).
    pub fn install_wilderness_levers(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.initializable");
        for class in Class::ALL {
            if !scanned.contains(&class.scanned()) {
                continue;
            }
            let plugin = option_handler::Handler::new(class.class(), WildernessLeverPlugin(class));
            for (id, key) in class.keys() {
                let definition = self.walk.scene.definitions.for_id(*id);
                let handlers = definition.read().handlers.clone();
                handlers.write().insert(
                    (*key).to_owned(),
                    crate::definitions::property::Property::OptionHandler(plugin.clone()),
                );
            }
            if class == Class::Lever {
                let registry = self.round.talk.registry.clone();
                Plugin::prototype(LeverTalk::default())
                    .init(self, &registry)
                    .map_err(|e| format!("{}: {e:?}", wl::LEVER_DIALOGUE_CLASS))?;
            }
        }
        Ok(())
    }

    /// WildernessGateHandler's `defineListeners()` when
    /// `scan.contentInterfaces` names it.
    pub fn define_wilderness_gates(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.contentInterfaces");
        if !scanned.contains(&wl::GATE_CLASS) {
            return Ok(());
        }
        let registry = self.item_actions.listeners.clone();
        let open: Vec<Vec<u16>> = vec!["open".encode_utf16().collect()];
        registry
            .add_ids(
                &super::super::global::RootCasing,
                &wl::GATES,
                wl::SCENERY,
                &open,
                Function::new(FunctionKind::On, wl::GATE_LAMBDA, GateListen),
            )
            .map_err(|e| format!("{}: {e:?}", wl::GATE_CLASS))
    }

    /// The class's `handle(player, node, option)`.
    pub fn wilderness_lever_handle(
        &mut self,
        player: &P,
        class: Class,
        object: &doors::Handle,
        option: &str,
    ) -> Result<bool> {
        let node = node_of(object);
        let mut host = Lever {
            live: self,
            p: player.clone(),
            object: Some(object.clone()),
            plugin: None,
            file: None,
        };
        let handled = wl::handle(&mut host, class, &node, option);
        self.inner.drain(player);
        handled
    }

    /// WildernessGateHandler's `handleGate`, at the listener's arrival.
    pub fn wilderness_gate(&mut self, player: &P, object: &doors::Handle) -> Result<bool> {
        let node = node_of(object);
        let mut host = Lever {
            live: self,
            p: player.clone(),
            object: Some(object.clone()),
            plugin: None,
            file: None,
        };
        let handled = wl::gate_handle(&mut host, &node);
        self.inner.drain(player);
        handled
    }

    /// The body of a pulse these classes submitted, by the pulse's identity.
    pub fn wilderness_pulse_body(&mut self, pulse: &pulses::Handle) -> Option<Result<bool>> {
        let pulses = &mut self.round.wilderness_pulses;
        let at = pulses.iter().position(|(h, _, _)| h.same(pulse))?;
        let (handle, owner, task) = pulses.remove(at);
        // `Pulse.hasInactiveNode()`: the player left or is not active.
        if !self.inner.players.contains_key(&owner) || !self.inner.node_active(owner) {
            pulses::stop_base(&handle);
            return Some(Ok(true));
        }
        let p = match self.inner.state.retain_node(owner) {
            Ok(h) => P(h),
            Err(e) => return Some(Err(fail(e))),
        };
        Some(match task {
            Task::Message(text) => self.inner.message(&p, &text).map(|_| true).map_err(fail),
            Task::Lever(pulse) => {
                let mut host = Lever {
                    live: self,
                    p: p.clone(),
                    object: None,
                    plugin: None,
                    file: None,
                };
                let done = wl::pulse(&mut host, &pulse);
                self.inner.drain(&p);
                done
            }
        })
    }
}
