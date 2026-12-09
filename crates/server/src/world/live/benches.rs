//! The workshop's other benches in the live world
//! (`world::construction::benches`): ToolsPlugin's "search" and
//! ClockmakersBenchPlugin's "craft" on the definitions with their
//! DialoguePlugins ("con:tools", "con:clockbench"), ArmourStand
//! (UseWithHandler 35 on the armour stand, no getDestination override, and
//! its RepairDialogue 58824213) and EaselListener ("use" and "make-helmet"
//! on the easels, its DialogueAction native, and the bolt of cloth's
//! `onUseWith`), each installed when the class scan names it.
use super::{
    P,
    host::Live,
    house::{Visitor, fail},
};
use crate::{
    definitions::{item::Shared, option_handler, property::Property},
    world::{
        construction::{
            Error, Result,
            benches::{self, Benches, Clockbench, Opened, Repair, Tools},
        },
        dialogue::{self as d, Arg, Plugin, PluginBody},
        doors::Handle as Scenery,
        interaction_listeners::{self as listeners, Function, FunctionKind},
        packet_handlers::use_with::{Event, HandlerData, OBJECT_TYPE},
    },
};
use std::{
    any::Any,
    sync::{Arc, Mutex},
};

/// ToolsPlugin's and ClockmakersBenchPlugin's handler object on the
/// definitions.
#[derive(Clone, Copy, Debug)]
pub struct BenchesPlugin;
impl option_handler::NativeOptionHandler for BenchesPlugin {}

/// ArmourStand among the world's use-with handlers
/// (super::items::milking's `use_handler_handle`).
pub const ARMOUR_STAND_HANDLER: usize = 35;

/// EaselListener's lambdas: the two options' `on` and the bolt of cloth.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EaselListener {
    Make,
    Banner,
}
impl crate::world::component_objects::NativeObject for EaselListener {}

const EASEL_LAMBDA: &str =
    "content.global.skill.construction.decoration.workshop.EaselListener$defineListeners$1";
const BANNER_LAMBDA: &str =
    "content.global.skill.construction.decoration.workshop.EaselListener$defineListeners$2";

impl Benches for Visitor<'_> {
    fn open_bench_dialogue(&mut self, player: &P, dialogue: Opened) -> Result<()> {
        let interpreter = self.live.interpreter_of(player);
        let opened = match dialogue {
            Opened::Tools(id) => {
                // ContentAPI openDialogue: the open dialogue closed first.
                let closed = interpreter.close(self.live);
                self.live.inner.drain(player);
                closed.map_err(fail)?;
                let key = d::Registry::<Live>::dialogue_key(&d::text(benches::TOOLS_DIALOGUE));
                interpreter.open(self.live, key, &[Arg::Int(id)])
            }
            Opened::Clockbench(object) => {
                let id = object.read().id;
                let key = d::Registry::<Live>::dialogue_key(&d::text(benches::CLOCKBENCH_DIALOGUE));
                interpreter.open(self.live, key, &[Arg::Object("Scenery", Arc::new(id))])
            }
            Opened::Repair(repair) => interpreter.open(
                self.live,
                benches::REPAIR_DIALOGUE,
                &[Arg::Object("Item", Arc::new(repair))],
            ),
        };
        self.live.inner.drain(player);
        opened.map(|_| ()).map_err(fail)
    }
    fn end_plugin(&mut self, player: &P) -> Result<()> {
        // DialoguePlugin.end(): the interpreter's close of the open dialogue.
        let interpreter = self.live.interpreter_of(player);
        let closed = interpreter.close(self.live);
        self.live.inner.drain(player);
        closed.map(|_| ()).map_err(fail)
    }
    fn add_easel_action(&mut self, player: &P) -> Result<()> {
        let action: d::Action<Live> = Arc::new(EaselAction);
        self.live.interpreter_of(player).add_action(Some(action));
        Ok(())
    }
}

fn binding(e: impl std::fmt::Debug) -> d::Error {
    d::Error::Binding(format!("{e:?}"))
}

/// EaselListener's `addDialogueAction`.
struct EaselAction;
impl d::DialogueAction<Live> for EaselAction {
    fn handle(
        &self,
        live: &mut Live,
        player: &crate::world::player_walk::NodeHandle,
        button: i32,
    ) -> d::Result<()> {
        let p = P(player.clone());
        let handled = benches::easel_action(&mut Visitor { live }, &p, button);
        live.inner.drain(&p);
        handled.map_err(binding)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// ToolsPlugin.ToolDialogue: the store and its stage.
#[derive(Default)]
pub struct ToolDialogue(Mutex<Tools>);
impl PluginBody<Live> for ToolDialogue {
    fn class_name(&self) -> &str {
        "ToolDialogue"
    }
    fn ids(&self, _: &mut Live, _: &Plugin<Live>) -> d::Result<Vec<i32>> {
        Ok(vec![d::Registry::<Live>::dialogue_key(&d::text(
            benches::TOOLS_DIALOGUE,
        ))])
    }
    fn new_instance(
        &self,
        host: &mut Live,
        _: &Plugin<Live>,
        player: Option<d::NodeHandle>,
    ) -> d::Result<Option<Plugin<Live>>> {
        Plugin::new(host, player, ToolDialogue::default()).map(Some)
    }
    fn open(&self, host: &mut Live, this: &Plugin<Live>, args: &[Arg<Live>]) -> d::Result<bool> {
        // `id = args[0] as Int`.
        let id = match args.first() {
            Some(Arg::Int(id)) => *id,
            None => return Err(d::Error::Index),
            Some(_) => return Err(d::Error::Cast),
        };
        let p = P(this.player().ok_or(d::Error::Null)?);
        let mut state = *self.0.lock().map_err(|_| d::Error::Null)?;
        let opened = benches::tools_open(&mut Visitor { live: host }, &p, &mut state, id);
        host.inner.drain(&p);
        *self.0.lock().map_err(|_| d::Error::Null)? = state;
        opened.map_err(binding)
    }
    fn handle(&self, host: &mut Live, this: &Plugin<Live>, _: i32, button: i32) -> d::Result<bool> {
        let p = P(this.player().ok_or(d::Error::Null)?);
        let mut state = *self.0.lock().map_err(|_| d::Error::Null)?;
        let handled =
            benches::tools_handle_button(&mut Visitor { live: host }, &p, &mut state, button);
        host.inner.drain(&p);
        *self.0.lock().map_err(|_| d::Error::Null)? = state;
        handled.map_err(binding)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// ClockmakersBenchPlugin.ClockmakerBenchDialogue: the table and the stage.
#[derive(Default)]
pub struct ClockbenchDialogue(Mutex<Clockbench>);
impl PluginBody<Live> for ClockbenchDialogue {
    fn class_name(&self) -> &str {
        "ClockmakerBenchDialogue"
    }
    fn ids(&self, _: &mut Live, _: &Plugin<Live>) -> d::Result<Vec<i32>> {
        Ok(vec![d::Registry::<Live>::dialogue_key(&d::text(
            benches::CLOCKBENCH_DIALOGUE,
        ))])
    }
    fn new_instance(
        &self,
        host: &mut Live,
        _: &Plugin<Live>,
        player: Option<d::NodeHandle>,
    ) -> d::Result<Option<Plugin<Live>>> {
        Plugin::new(host, player, ClockbenchDialogue::default()).map(Some)
    }
    fn open(&self, host: &mut Live, this: &Plugin<Live>, args: &[Arg<Live>]) -> d::Result<bool> {
        // `(Scenery) args[0]`: its id.
        let id = match args.first() {
            Some(Arg::Object(_, o)) => *o.downcast_ref::<i32>().ok_or(d::Error::Cast)?,
            None => return Err(d::Error::Index),
            Some(_) => return Err(d::Error::Cast),
        };
        let p = P(this.player().ok_or(d::Error::Null)?);
        let mut state = *self.0.lock().map_err(|_| d::Error::Null)?;
        let opened = benches::clockbench_open(&mut Visitor { live: host }, &p, &mut state, id);
        host.inner.drain(&p);
        *self.0.lock().map_err(|_| d::Error::Null)? = state;
        opened.map_err(binding)
    }
    fn handle(&self, host: &mut Live, this: &Plugin<Live>, _: i32, button: i32) -> d::Result<bool> {
        let p = P(this.player().ok_or(d::Error::Null)?);
        let mut state = *self.0.lock().map_err(|_| d::Error::Null)?;
        let handled =
            benches::clockbench_handle_button(&mut Visitor { live: host }, &p, &mut state, button);
        host.inner.drain(&p);
        *self.0.lock().map_err(|_| d::Error::Null)? = state;
        handled.map_err(binding)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// ArmourStand.RepairDialogue: its arguments and stage.
#[derive(Default)]
pub struct RepairDialogue(Mutex<Option<(Repair, i32)>>);
impl PluginBody<Live> for RepairDialogue {
    fn class_name(&self) -> &str {
        "RepairDialogue"
    }
    fn ids(&self, _: &mut Live, _: &Plugin<Live>) -> d::Result<Vec<i32>> {
        Ok(vec![benches::REPAIR_DIALOGUE])
    }
    fn new_instance(
        &self,
        host: &mut Live,
        _: &Plugin<Live>,
        player: Option<d::NodeHandle>,
    ) -> d::Result<Option<Plugin<Live>>> {
        Plugin::new(host, player, RepairDialogue::default()).map(Some)
    }
    fn open(&self, host: &mut Live, this: &Plugin<Live>, args: &[Arg<Live>]) -> d::Result<bool> {
        // `item = args[0] as Item`, `cost = args[1]`, `product = args[2]`:
        // passed here as one object.
        let repair = match args.first() {
            Some(Arg::Object(_, o)) => *o.downcast_ref::<Repair>().ok_or(d::Error::Cast)?,
            None => return Err(d::Error::Index),
            Some(_) => return Err(d::Error::Cast),
        };
        let p = P(this.player().ok_or(d::Error::Null)?);
        let opened = benches::repair_open(&mut Visitor { live: host }, &p, &repair);
        host.inner.drain(&p);
        let stage = opened.map_err(binding)?;
        *self.0.lock().map_err(|_| d::Error::Null)? = Some((repair, stage));
        Ok(true)
    }
    fn handle(&self, host: &mut Live, this: &Plugin<Live>, _: i32, button: i32) -> d::Result<bool> {
        let p = P(this.player().ok_or(d::Error::Null)?);
        // `item ?: return false`.
        let Some((repair, stage)) = *self.0.lock().map_err(|_| d::Error::Null)? else {
            return Ok(false);
        };
        let handled =
            benches::repair_handle(&mut Visitor { live: host }, &p, &repair, stage, button);
        host.inner.drain(&p);
        let stage = handled.map_err(binding)?;
        *self.0.lock().map_err(|_| d::Error::Null)? = Some((repair, stage));
        Ok(true)
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl Live {
    /// ToolsPlugin's and ClockmakersBenchPlugin's `newInstance` (the
    /// handlers and the dialogues they define), ArmourStand's (with its
    /// RepairDialogue) and EaselListener's `defineListeners`, each if the
    /// class scan names it.
    pub fn install_benches(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.initializable");
        let registry = self.round.talk.registry.clone();
        for class in [benches::TOOLS_CLASS, benches::CLOCKMAKER_CLASS] {
            if !scanned.contains(&class) {
                continue;
            }
            let plugin = option_handler::Handler::new(class, BenchesPlugin);
            for (id, option, owner) in benches::option_registrations() {
                if owner != class {
                    continue;
                }
                let definition = self.walk.scene.definitions.for_id(id);
                let handlers = definition.read().handlers.clone();
                handlers.write().insert(
                    format!("option:{option}"),
                    Property::OptionHandler(plugin.clone()),
                );
            }
            let defined = if class == benches::TOOLS_CLASS {
                Plugin::prototype(ToolDialogue::default()).init(self, &registry)
            } else {
                Plugin::prototype(ClockbenchDialogue::default()).init(self, &registry)
            };
            defined.map_err(|e| format!("{class}: {e:?}"))?;
        }
        if scanned.contains(&benches::ARMOUR_STAND_CLASS) {
            let handler = Shared::new(HandlerData {
                name: "ArmourStand".into(),
                allowed_nodes: Some(benches::repairable_items()),
                dynamic: false,
                handler: ARMOUR_STAND_HANDLER,
            });
            self.item_actions.use_handlers.add_handler(
                benches::ARMOUR_STAND,
                OBJECT_TYPE,
                &handler,
            );
        }
        if scanned.contains(&benches::REPAIR_DIALOGUE_CLASS) {
            Plugin::prototype(RepairDialogue::default())
                .init(self, &registry)
                .map_err(|e| format!("{}: {e:?}", benches::REPAIR_DIALOGUE_CLASS))?;
        }
        let interfaces = crate::startup::scan::section("scan.contentInterfaces");
        if interfaces.contains(&benches::EASEL_CLASS) {
            let casing = super::global::RootCasing;
            let scenery = listeners::Kind::Scenery.ordinal();
            let listeners = self.item_actions.listeners.clone();
            let err = |e: listeners::Error| format!("{}: {e:?}", benches::EASEL_CLASS);
            let options: Vec<Vec<u16>> = ["use", "make-helmet"]
                .iter()
                .map(|o| o.encode_utf16().collect())
                .collect();
            let f = Function::new(FunctionKind::On, EASEL_LAMBDA, EaselListener::Make);
            listeners
                .add_ids(&casing, &benches::EASELS, scenery, &options, f)
                .map_err(err)?;
            let f = Function::new(FunctionKind::UseWith, BANNER_LAMBDA, EaselListener::Banner);
            listeners
                .add_use_ids(scenery, benches::BOLT_OF_CLOTH, &[benches::BANNER_EASEL], f)
                .map_err(err)?;
        }
        Ok(())
    }

    /// ToolsPlugin.handle or ClockmakersBenchPlugin.handle.
    pub fn benches_handle(&mut self, p: &P, object: &Scenery, _option: &str) -> Result<bool> {
        let id = object.read().id;
        let mut visitor = Visitor { live: self };
        let handled = if benches::TOOL_STORES.contains(&id) {
            benches::tools_handle(&mut visitor, p, id)
        } else {
            benches::clockbench_handle(&mut visitor, p, object)
        };
        self.inner.drain(p);
        handled
    }

    /// ArmourStand.handle.
    pub fn armour_stand_use(
        &mut self,
        player: &P,
        event: &Event<super::items::Node>,
    ) -> Result<bool> {
        let (id, charge) = match &event.used {
            super::items::Node::Item(item) => {
                let item = item.read();
                (item.id(), item.charge())
            }
            _ => return Err(Error::Cast),
        };
        let handled = benches::armour_stand(&mut Visitor { live: self }, player, id, charge);
        self.inner.drain(player);
        handled
    }

    /// The easels' "use" and "make-helmet".
    pub fn easel_on(
        &mut self,
        player: &super::items::Node,
        node: &super::items::Node,
    ) -> std::result::Result<bool, String> {
        let (super::items::Node::Player(handle), super::items::Node::Scenery(object)) =
            (player, node)
        else {
            return Err("ClassCastException: the easel's nodes".into());
        };
        let p = P(handle.clone());
        let id = object.read().id;
        let out = benches::easel(&mut Visitor { live: self }, &p, id);
        self.inner.drain(&p);
        out.map_err(|e| format!("EaselListener: {e:?}"))
    }

    /// The bolt of cloth on the banner easel.
    pub fn easel_banner(&mut self, player: &super::items::Node) -> Result<bool> {
        let super::items::Node::Player(handle) = player else {
            return Err(Error::Cast);
        };
        let p = P(handle.clone());
        let out = benches::banner(&mut Visitor { live: self }, &p);
        self.inner.drain(&p);
        out
    }
}
