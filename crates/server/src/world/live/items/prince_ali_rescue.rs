//! Prince Ali Rescue's content in the live world (`world::prince_ali_rescue`,
//! corpus `fixtures/prince-ali-rescue`): TollGateOptionPlugin and
//! PrinceAliRescuePlugin on their scenery definitions' keys,
//! PrinceAliRescuePlugin's "talk-to" on the border guard's NPC definition
//! (with its `getDestination`, run in the walk host), WigDyePlugin as a
//! UseWithHandler, RopeOnLadyKeli's `onUseWith` in the InteractionListeners
//! registry, the dialogues (BorderGuardDialogue, PrinceAliDialogue,
//! AggieDialogue, LadyKeliDialogue) as native DialoguePlugins,
//! PrinceAliDialogue's pulses on the world pulser and LadyKeliNPC's
//! `isHidden` and `getWalkRadius` on the spawned Lady Keli.
//!
//! [`Rescue`] answers the library's Host over this world. The quest stage
//! is the quest framework's (world::live::quests): `Quest.setStage` is the
//! repository's monotonic setStage, ContentAPI `setQuestStage` adds the
//! tab's synchronisation.
//!
//! Named deviations: Lady Keli is the start-up world's spawned NPC 919 (the
//! start-up world constructs it as a base NPC); `install_prince_ali_rescue`
//! gives each its walk radius 2, and the NPC renderer asks
//! [`Live::keli_hidden`] (LadyKeliNPC's `isHidden`) for it.
use super::{super::host::Live, Ctx, Node, P, doors::Opener};
use crate::player::attributes::AttributeValue;
use crate::{
    definitions::{item::Shared, option_handler},
    pulses,
    world::{
        dialogue::{self as d, Arg as DArg, Entity, FacialExpression, Plugin, PluginBody, text},
        doors,
        interaction_listeners::{Function, FunctionKind, Kind as LKind},
        packet_handlers::{Container as Held, use_with::HandlerData},
        prince_ali_rescue::{
            self as par, Arg, Attr, Class, Dialogue, Error, Expr, Loc, Pulse, PulseKind, Result,
            Speaker, Talk,
        },
    },
};
use std::sync::{Arc, Mutex};

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

/// The UseWithHandler id of WigDyePlugin (items::milking dispatches it).
pub const WIG_HANDLER: usize = 89;

/// TollGateOptionPlugin's and PrinceAliRescuePlugin's handler objects on
/// the scenery definitions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParPlugin(pub Class);
impl option_handler::NativeOptionHandler for ParPlugin {}

/// RopeOnLadyKeli's `onUseWith` lambda.
pub struct RopeListener;
impl crate::world::component_objects::NativeObject for RopeListener {}
pub const ROPE_LAMBDA: &str =
    "content.global.handlers.item.withnpc.RopeOnLadyKeli$defineListeners$1";

/// This binding's state.
#[derive(Default)]
pub struct RescueWorld {
    /// The submitted world pulses.
    pulses: Vec<(pulses::Handle, Pulse<P>)>,
    /// The dialogue prototypes, one object per class.
    prototypes: Vec<(Dialogue, Plugin<Live>)>,
    /// LadyKeliNPC is registered (the class scan named PrinceAliRescue).
    pub keli: bool,
}

/// `world::prince_ali_rescue`'s Host over the live world.
pub struct Rescue<'a> {
    live: &'a mut Live,
    /// The dialogue being handled (for `end`).
    plugin: Option<Plugin<Live>>,
}

fn expression(e: Expr) -> FacialExpression {
    match e {
        Expr::Friendly => FacialExpression::Friendly,
        Expr::OldNormal => FacialExpression::OldNormal,
        Expr::Furious => FacialExpression::Furious,
        Expr::Asking => FacialExpression::Asking,
        Expr::HalfGuilty => FacialExpression::HalfGuilty,
        Expr::Neutral => FacialExpression::Neutral,
    }
}

impl Rescue<'_> {
    fn new(live: &mut Live) -> Rescue<'_> {
        Rescue { live, plugin: None }
    }
    fn node(p: &P) -> Node {
        Node::Player(p.0.clone())
    }
    fn with_inventory<T>(
        &mut self,
        p: &P,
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
        let node = Self::node(p);
        let done = Ctx(self.live).with_container(&node, Held::Inventory, f);
        self.live.inner.drain(p);
        done.map_err(fail)
    }
    fn item(&self, id: i32, amount: i32) -> crate::inventory::item::Handle {
        Shared::new(crate::inventory::item::Item::new(
            id,
            amount,
            1000,
            &self.live.inner.items,
        ))
    }
    fn interpreter(&mut self, p: &P) -> d::Interpreter<Live> {
        self.live.interpreter_of(p)
    }
    fn quest<T>(
        &mut self,
        p: &P,
        f: impl FnOnce(
            &mut dyn crate::world::quests::Host,
            crate::world::quests::Player,
            i32,
        ) -> crate::world::quests::Result<T>,
    ) -> Result<T> {
        let ordinal = super::super::quests::ordinal(par::PRINCE_ALI_RESCUE).map_err(fail)?;
        let done = self
            .live
            .inner
            .quest_call(p, |h, me| f(h, me, ordinal))
            .map_err(fail);
        self.live.inner.drain(p);
        done
    }
    fn messages(&mut self, p: &P, lines: &[String]) -> Result<()> {
        for line in lines {
            self.live.inner.message(p, line).map_err(fail)?;
        }
        self.live.inner.drain(p);
        Ok(())
    }
    fn npc_row_id(&self, n: &P) -> Result<i32> {
        self.live
            .inner
            .npcs
            .rows
            .get(&n.node())
            .map(|row| row.id)
            .ok_or(Error::Null)
    }
}

impl par::Host for Rescue<'_> {
    type P = P;
    type N = P;
    type O = doors::Handle;

    fn scenery_handler(&mut self, id: i32, key: &str, class: Class) -> Result<()> {
        let handler = option_handler::Handler::new(class.class(), ParPlugin(class));
        let definition = self.live.walk.scene.definitions.for_id(id);
        let handlers = definition.read().handlers.clone();
        handlers.write().insert(
            key.to_owned(),
            crate::definitions::property::Property::OptionHandler(handler),
        );
        Ok(())
    }
    fn npc_handler(&mut self, id: i32, key: &str, _: Class) -> Result<()> {
        self.live
            .put_content_npc_handler(id, key, par::PLUGIN_CLASS);
        Ok(())
    }
    fn add_dialogue(&mut self, id: i32, dialogue: Dialogue) -> Result<()> {
        let world = &mut self.live.round.prince_ali;
        let plugin = match world.prototypes.iter().find(|(d, _)| *d == dialogue) {
            Some((_, plugin)) => plugin.clone(),
            None => {
                let plugin = Plugin::prototype(ParTalk::new(dialogue));
                world.prototypes.push((dialogue, plugin.clone()));
                plugin
            }
        };
        let registry = self.live.round.talk.registry.clone();
        registry.add(id, Some(&plugin)).map_err(fail)
    }
    fn abstract_npc(&mut self, _: Class, _: &[i32]) -> Result<()> {
        // LadyKeliNPC: the spawned NPCs of its id answer its overrides
        // (install_prince_ali_rescue, Live::keli_hidden).
        self.live.round.prince_ali.keli = true;
        Ok(())
    }
    fn use_handler(&mut self, id: i32, kind: i32, class: Class, allowed: &[i32]) -> Result<()> {
        let handler = Shared::new(HandlerData {
            name: class.simple_name().into(),
            allowed_nodes: Some(allowed.to_vec()),
            dynamic: false,
            handler: WIG_HANDLER,
        });
        self.live
            .item_actions
            .use_handlers
            .add_handler(id, kind, &handler);
        Ok(())
    }
    fn on_use_with_npc(&mut self, used: i32, with: i32) -> Result<()> {
        let registry = self.live.item_actions.listeners.clone();
        let function = Function::new(FunctionKind::UseWith, ROPE_LAMBDA, RopeListener);
        registry
            .add_use_ids(LKind::Npc.ordinal(), used, &[with], function)
            .map_err(fail)
    }

    fn location(&mut self, p: &P) -> Result<Option<Loc>> {
        Ok(self
            .live
            .inner
            .state
            .node_location(p.node())
            .map_err(fail)?
            .map(|l| l.coordinates()))
    }
    fn quest_stage(&mut self, p: &P) -> Result<i32> {
        self.quest(p, |h, me, quest| {
            crate::world::quests::api::get_quest_stage(h, me, quest)
        })
    }
    fn set_quest_stage(&mut self, p: &P, stage: i32) -> Result<()> {
        // Quest.setStage: the repository's monotonic setStage (no tab sync).
        self.quest(p, |h, me, quest| {
            let object = crate::world::quests::repository::get_quest(h, quest)
                .ok_or(crate::world::quests::Error::Null)?;
            crate::world::quests::repository::set_stage(h, me, object.definition(), stage)
        })
    }
    fn api_quest_stage(&mut self, p: &P) -> Result<i32> {
        self.quest_stage(p)
    }
    fn api_set_quest_stage(&mut self, p: &P, stage: i32) -> Result<()> {
        self.quest(p, |h, me, quest| {
            crate::world::quests::api::set_quest_stage(h, me, quest, stage)
        })
    }
    fn contains(&mut self, p: &P, id: i32, amount: i32) -> Result<bool> {
        let player = &self.live.inner.canonical(p).player;
        Ok(player.inventory().contains(id, amount))
    }
    fn contains_item(&mut self, p: &P, id: i32, amount: i32) -> Result<bool> {
        let item = self.item(id, amount);
        let player = &self.live.inner.canonical(p).player;
        player.inventory().contains_item(Some(&item)).map_err(fail)
    }
    fn remove(&mut self, p: &P, id: i32, amount: i32, fire: bool) -> Result<bool> {
        let item = self.item(id, amount);
        self.with_inventory(p, |c, defs, ctx| {
            c.remove(Some(&item), None, fire, defs, ctx)
        })
    }
    fn update(&mut self, p: &P) -> Result<()> {
        self.with_inventory(p, |c, defs, ctx| c.update(None, defs, ctx))
    }
    fn add(&mut self, p: &P, id: i32, amount: i32) -> Result<bool> {
        let item = self.item(id, amount);
        self.with_inventory(p, |c, defs, ctx| c.add(Some(&item), true, -1, defs, ctx))
    }
    fn ground_create(&mut self, p: &P, id: i32, amount: i32) -> Result<()> {
        let item = self.item(id, amount);
        self.live.content_drop(&item, &p.0).map_err(fail)
    }
    fn dispatch_message(&mut self, p: &P, text: &str) -> Result<()> {
        let sent = self.live.inner.message(p, text).map_err(fail);
        self.live.inner.drain(p);
        sent
    }
    fn api_send_message(&mut self, p: &P, text: &str) -> Result<()> {
        // ContentAPI sendMessage: `player.sendMessages(*splitLines(message, 86))`.
        let lines = crate::world::content_api::ui::split_lines(text, 86).map_err(fail)?;
        self.messages(p, &lines)
    }
    fn api_send_dialogue(&mut self, p: &P, message: &str) -> Result<()> {
        // ContentAPI sendDialogue: `interpreter.sendDialogue(*splitLines(message))`.
        let lines = crate::world::content_api::ui::split_lines(message, 54).map_err(fail)?;
        let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
        par::Host::send_dialogue(self, p, &lines)
    }
    fn attribute(&mut self, p: &P, key: &str) -> Result<Option<Attr>> {
        let attributes = self.live.inner.canonical(p).player.attributes();
        Ok(attributes.get(key).map(|v| match v {
            AttributeValue::Int(v) => Attr::Int(v),
            AttributeValue::Bool(v) => Attr::Bool(v),
            _ => Attr::Other,
        }))
    }
    fn set_attribute(&mut self, p: &P, key: &str, value: Attr) -> Result<()> {
        let value = match value {
            Attr::Int(v) => AttributeValue::Int(v),
            Attr::Bool(v) => AttributeValue::Bool(v),
            Attr::Other => return Err(Error::Binding("an object attribute value".into())),
        };
        self.live
            .inner
            .canonical(p)
            .player
            .attributes()
            .set_value(key, Some(value));
        Ok(())
    }
    fn remove_attribute(&mut self, p: &P, key: &str) -> Result<()> {
        self.live.inner.canonical(p).player.attributes().remove(key);
        Ok(())
    }
    fn game_attributes_remove(&mut self, p: &P, key: &str) -> Result<()> {
        // Entity.removeAttribute is GameAttributes.removeAttribute.
        par::Host::remove_attribute(self, p, key)
    }
    fn increment_attribute(&mut self, p: &P, key: &str, amount: i32) -> Result<()> {
        let now = match par::Host::attribute(self, p, key)? {
            None => 0,
            Some(Attr::Int(v)) => v,
            Some(_) => return Err(Error::Cast),
        };
        par::Host::set_attribute(self, p, key, Attr::Int(now.wrapping_add(amount)))
    }
    fn autowalk_door(&mut self, p: &P, door: &doors::Handle) -> Result<()> {
        // ContentAPI handleAutowalkDoor: DoorActionHandler.getEndLocation,
        // then handleAutowalkDoorWithLocation; the answer is not read.
        let player = p.node();
        let mut opener = Opener { live: self.live };
        let end = doors::end_location(&mut opener, player, door).map_err(fail)?;
        let done = doors::autowalk(&mut opener, player, door, end)
            .map(|_| ())
            .map_err(fail);
        self.live.inner.drain(p);
        done
    }

    fn ticks(&mut self) -> Result<i32> {
        Ok(self.live.inner.ticks)
    }
    fn settings_name(&mut self) -> Result<String> {
        Ok(self.live.inner.settings.world_name.clone())
    }
    fn find_npc(&mut self, id: i32) -> Result<Option<P>> {
        // Repository.findNPC(id): the first NPC of the repository's list
        // with the id.
        let node = self
            .live
            .inner
            .npcs
            .rows
            .iter()
            .filter(|(_, row)| row.id == id)
            .map(|(node, _)| *node)
            .find(|node| self.live.inner.node_active(*node));
        Ok(node.and_then(|n| self.live.inner.state.retain_node(n).ok().map(P)))
    }
    fn get_object(&mut self, [x, y, z]: Loc) -> Result<Option<doors::Handle>> {
        let walk = &mut self.live.walk;
        walk.scene
            .context(&mut walk.maps)
            .object(doors::Location::new(x, y, z), -1, -1)
            .map_err(fail)
    }
    fn local_npcs(&mut self, [x, y, z]: Loc) -> Result<Vec<P>> {
        // RegionManager.getLocalNPCs(location): the rendering distance.
        let nodes = self
            .live
            .local(
                doors::Location::new(x, y, z),
                15,
                crate::world::entity_regions::Select::Npcs,
            )
            .map_err(fail)?;
        Ok(nodes.into_iter().map(P).collect())
    }
    fn submit(&mut self, pulse: Pulse<P>) -> Result<()> {
        // `GameWorld.getPulser().submit(pulse)`.
        let class = match pulse.kind {
            PulseKind::Restore(_) => {
                "content.region.misthalin.draynor.dialogue.PrinceAliDialogue$1"
            }
            PulseKind::Reappear(_) => {
                "content.region.misthalin.draynor.dialogue.PrinceAliDialogue$2"
            }
        };
        let handle = Shared::new(pulses::Pulse::new(
            pulse.delay,
            Some(Shared::new(Vec::new())),
            pulses::Class::Other,
            class.into(),
        ));
        self.live
            .driver
            .pulser()
            .submit(Some(handle.clone()))
            .map_err(fail)?;
        self.live.round.prince_ali.pulses.push((handle, pulse));
        Ok(())
    }
    fn object_id(&mut self, o: &doors::Handle) -> Result<i32> {
        Ok(o.read().id)
    }

    fn npc_id(&mut self, n: &P) -> Result<i32> {
        self.npc_row_id(n)
    }
    fn npc_location(&mut self, n: &P) -> Result<Option<Loc>> {
        Ok(self
            .live
            .inner
            .state
            .node_location(n.node())
            .map_err(fail)?
            .map(|l| l.coordinates()))
    }
    fn transform(&mut self, n: &P, id: i32) -> Result<()> {
        self.live.npc_transform(n.node(), id).map_err(fail)
    }
    fn set_invisible(&mut self, n: &P, invisible: bool) -> Result<()> {
        let inner = &mut self.live.inner;
        let ai = inner.npcs.ai.get_mut(&n.node()).ok_or(Error::Null)?;
        ai.invisible = invisible;
        if let Some(ai) = inner.combat.ai.get_mut(&n.node()) {
            ai.invisible = invisible;
        }
        Ok(())
    }
    fn send_chat(&mut self, n: &P, text: &str) -> Result<()> {
        self.live
            .npc_chat(n.node(), text.to_owned())
            .map(|_| ())
            .map_err(fail)
    }
    fn attack(&mut self, n: &P, p: &P) -> Result<()> {
        self.live.combat_attack(n, p).map_err(fail)
    }
    fn animate(&mut self, n: &P, id: i32) -> Result<()> {
        let animation = crate::world::animation::Animation::new(id);
        self.live
            .entity_visualize(n, Some(animation), None)
            .map_err(fail)
    }
    fn face_location(&mut self, n: &P, [x, y, z]: Loc) -> Result<()> {
        self.live
            .npc_face_location(n.node(), Some(doors::Location::new(x, y, z)))
            .map(|_| ())
            .map_err(fail)
    }

    fn open_dialogue(&mut self, p: &P, key: i32, args: &[Arg<P, doors::Handle>]) -> Result<bool> {
        let interpreter = self.interpreter(p);
        let args: Vec<DArg<Live>> = args
            .iter()
            .map(|a| match a {
                Arg::Null => DArg::Null,
                Arg::Npc(n) => DArg::Npc(n.clone()),
                Arg::Scenery(o) => DArg::Object("Scenery", Arc::new(o.clone())),
                Arg::Int(v) => DArg::Int(*v),
                Arg::Other => DArg::Other("Object"),
            })
            .collect();
        let opened = interpreter.open(self.live, key, &args).map_err(fail);
        self.live.inner.drain(p);
        opened
    }
    fn send_dialogues(
        &mut self,
        p: &P,
        who: Speaker<P>,
        expr: Option<Expr>,
        lines: &[&str],
    ) -> Result<()> {
        let interpreter = self.interpreter(p);
        let lines = crate::world::content::java_plugin::lines(lines);
        let expr = FacialExpression::or_unset(expr.map(expression));
        let sent = match who {
            Speaker::Player => interpreter
                .send_dialogues_for(self.live, Some(&Entity::Player(p.0.clone())), expr, &lines)
                .map(|_| ()),
            // `sendDialogues(npc, ...)`: the NPC's (shown) id.
            Speaker::Npc(n) => {
                let id = self.npc_row_id(&n)?;
                interpreter
                    .send_dialogues(self.live, id, expr, false, &lines)
                    .map(|_| ())
            }
            Speaker::Id(id) => interpreter
                .send_dialogues(self.live, id, expr, false, &lines)
                .map(|_| ()),
        };
        self.live.inner.drain(p);
        sent.map_err(fail)
    }
    fn send_dialogue(&mut self, p: &P, lines: &[&str]) -> Result<()> {
        let interpreter = self.interpreter(p);
        let lines = crate::world::content::java_plugin::lines(lines);
        let sent = interpreter
            .send_dialogue(self.live, Some(&lines))
            .map(|_| ());
        self.live.inner.drain(p);
        sent.map_err(fail)
    }
    fn send_options(&mut self, p: &P, title: &str, options: &[&str]) -> Result<()> {
        let interpreter = self.interpreter(p);
        let lines = crate::world::content::java_plugin::lines(options);
        let sent = interpreter
            .send_options(self.live, Some(text(title)), &lines)
            .map(|_| ());
        self.live.inner.drain(p);
        sent.map_err(fail)
    }
    fn send_item_message(&mut self, p: &P, id: i32, amount: i32, lines: &[&str]) -> Result<()> {
        let interpreter = self.interpreter(p);
        let lines = crate::world::content::java_plugin::lines(lines);
        let item = self.item(id, amount);
        let sent = interpreter
            .send_item_message(self.live, &item, &lines)
            .map(|_| ());
        self.live.inner.drain(p);
        sent.map_err(fail)
    }
    fn close(&mut self, p: &P) -> Result<()> {
        // DialoguePlugin.end: `interpreter.close()`.
        let ended = match self.plugin.clone() {
            Some(plugin) => plugin.end(self.live).map_err(fail),
            None => {
                let interpreter = self.interpreter(p);
                interpreter.close(self.live).map(|_| ()).map_err(fail)
            }
        };
        self.live.inner.drain(p);
        ended
    }
}

fn dialogue_error(class: &str, e: Error) -> d::Error {
    match e {
        Error::Null => d::Error::Null,
        other => d::Error::Binding(format!("{class}: {other:?}")),
    }
}

/// One of the content's dialogue classes as a native DialoguePlugin.
pub struct ParTalk {
    dialogue: Dialogue,
    talk: Mutex<Talk<P, doors::Handle>>,
}
impl ParTalk {
    fn new(dialogue: Dialogue) -> Self {
        Self {
            dialogue,
            talk: Mutex::new(Talk::new(dialogue)),
        }
    }
    fn run<T>(
        &self,
        host: &mut Live,
        this: &Plugin<Live>,
        f: impl FnOnce(&mut Rescue<'_>, &P, &mut Talk<P, doors::Handle>) -> Result<T>,
    ) -> d::Result<T> {
        let player = P(this.player().ok_or(d::Error::Null)?);
        let mut talk = self.talk.lock().map_err(|_| d::Error::Null)?.clone();
        let mut h = Rescue {
            live: host,
            plugin: Some(this.clone()),
        };
        let result = f(&mut h, &player, &mut talk);
        host.inner.drain(&player);
        this.set_stage(talk.stage);
        *self.talk.lock().map_err(|_| d::Error::Null)? = talk;
        result.map_err(|e| dialogue_error(self.dialogue.class().class(), e))
    }
}
impl PluginBody<Live> for ParTalk {
    fn class_name(&self) -> &str {
        self.dialogue.class().class()
    }
    fn ids(&self, _: &mut Live, _: &Plugin<Live>) -> d::Result<Vec<i32>> {
        Ok(vec![self.dialogue.id()])
    }
    fn new_instance(
        &self,
        host: &mut Live,
        _: &Plugin<Live>,
        player: Option<d::NodeHandle>,
    ) -> d::Result<Option<Plugin<Live>>> {
        Plugin::new(host, player, ParTalk::new(self.dialogue)).map(Some)
    }
    fn open(&self, host: &mut Live, this: &Plugin<Live>, args: &[DArg<Live>]) -> d::Result<bool> {
        let args: Vec<Arg<P, doors::Handle>> = args
            .iter()
            .map(|a| match a {
                DArg::Null => Arg::Null,
                DArg::Npc(n) => Arg::Npc(n.clone()),
                DArg::Int(v) => Arg::Int(*v),
                DArg::Object("Scenery", o) => o
                    .downcast_ref::<doors::Handle>()
                    .map_or(Arg::Other, |o| Arg::Scenery(o.clone())),
                _ => Arg::Other,
            })
            .collect();
        if let Some(Arg::Npc(n)) = args.first() {
            this.set_npc(Some(n.clone()));
        }
        self.run(host, this, |h, p, talk| talk.open(h, p, &args))
    }
    fn handle(&self, host: &mut Live, this: &Plugin<Live>, _: i32, button: i32) -> d::Result<bool> {
        self.run(host, this, |h, p, talk| talk.handle(h, p, button))
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

impl Live {
    /// The classes' registrations as the class scan names them: the scanned
    /// TollGateOptionPlugin, BorderGuardDialogue, PrinceAliRescuePlugin,
    /// PrinceAliDialogue and AggieDialogue; the quest's `newInstance`
    /// definitions (LadyKeliDialogue, LadyKeliNPC, PrinceAliRescuePlugin,
    /// WigDyePlugin) when it names PrinceAliRescue; RopeOnLadyKeli when
    /// scan.contentInterfaces names it.
    pub fn install_prince_ali_rescue(&mut self) -> std::result::Result<(), String> {
        let interfaces = crate::startup::scan::section("scan.contentInterfaces");
        let initializable = crate::startup::scan::section("scan.initializable");
        let err = |class: Class, e: Error| format!("{}: {e:?}", class.class());
        for name in initializable {
            if name == par::QUEST_CLASS {
                for class in [
                    Class::KeliDialogue,
                    Class::KeliNpc,
                    Class::Plugin,
                    Class::WigDye,
                ] {
                    par::define(&mut Rescue::new(self), class).map_err(|e| err(class, e))?;
                }
                continue;
            }
            let Some(class) = Class::of_class(name) else {
                continue;
            };
            par::define(&mut Rescue::new(self), class).map_err(|e| err(class, e))?;
        }
        if interfaces.contains(&par::ROPE_CLASS) {
            par::define(&mut Rescue::new(self), Class::Rope).map_err(|e| err(Class::Rope, e))?;
        }
        if self.round.prince_ali.keli {
            // LadyKeliNPC.getWalkRadius(): 2.
            for row in self.inner.npcs.rows.values() {
                if par::KELI_IDS.contains(&row.id) {
                    row.brain.fields.write().radius = par::KELI_WALK_RADIUS;
                }
            }
        }
        Ok(())
    }

    /// TollGateOptionPlugin's or PrinceAliRescuePlugin's scenery
    /// `handle(player, node, option)`.
    pub fn par_scenery(
        &mut self,
        class: Class,
        p: &P,
        object: &doors::Handle,
        option: &str,
    ) -> Result<bool> {
        let mut h = Rescue::new(self);
        let result = match class {
            Class::TollGate => par::toll_gate(&mut h, p, object, option),
            _ => par::plugin(&mut h, p, &par::Node::Scenery(object.clone())),
        };
        self.inner.drain(p);
        result
    }

    /// PrinceAliRescuePlugin's NPC `handle(player, node, option)`.
    pub fn par_npc_option(&mut self, p: &P, npc: &P) -> Result<bool> {
        let result = par::plugin(&mut Rescue::new(self), p, &par::Node::Npc(npc.clone()));
        self.inner.drain(p);
        result
    }

    /// WigDyePlugin's `handle(event)`.
    pub fn par_wig_dye(&mut self, p: &P) -> Result<bool> {
        let result = par::wig_dye(&mut Rescue::new(self), p);
        self.inner.drain(p);
        result
    }

    /// RopeOnLadyKeli's handler.
    pub fn par_rope(&mut self, p: &P) -> Result<bool> {
        let result = par::rope(&mut Rescue::new(self), p);
        self.inner.drain(p);
        result
    }

    /// LadyKeliNPC's `isHidden(player)` of an NPC: `None` when the NPC is
    /// not one (or the class is not registered).
    pub fn keli_hidden(&mut self, viewer: &P, npc: usize) -> Option<Result<bool>> {
        if !self.round.prince_ali.keli {
            return None;
        }
        let id = self.inner.npcs.rows.get(&npc)?.id;
        if !par::KELI_IDS.contains(&id) {
            return None;
        }
        Some(par::keli_hidden(&mut Rescue::new(self), viewer))
    }

    /// A pulse of this binding by identity: `Some` with whether the runner
    /// drops it.
    pub fn par_pulse_body(&mut self, pulse: &pulses::Handle) -> Option<Result<bool>> {
        let pulses = &mut self.round.prince_ali.pulses;
        let at = pulses.iter().position(|(h, _)| h.same(pulse))?;
        let (handle, mut task) = pulses.remove(at);
        let result = task.pulse(&mut Rescue::new(self));
        self.drain_all();
        // Each pulse finishes on its first run (or stops on its exception,
        // which Pulse.update catches).
        pulses::stop_base(&handle);
        Some(result.map(|_| true))
    }
}
