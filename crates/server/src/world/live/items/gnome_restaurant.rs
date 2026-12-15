//! Gnome Restaurant in the live world (`world::gnome_restaurant`, corpus
//! `fixtures/gnome-restaurant`): the gnome cooking UseWithHandlers (on the
//! ranges and on items), the item OptionHandlers (prepare, mix-cocktail,
//! add-ingreds, pour, the delivery box's and the reward token's), the four
//! ComponentPlugins (434 to 437), the dialogues (AluftGianneSnrDialogue,
//! AluftGianneJrDialogue, BlurberryDialogue, RewardTokenActivationDialogue)
//! as native DialoguePlugins, GCCompletionDialogue as a native DialogueFile
//! (NPCTalkListener's delivery branch, live/subclasses.rs) and the content's
//! world pulses.
//!
//! [`Gnome`] answers the library's Host over this world.
//!
//! Named deviations: `GlobalScope.launch` in `getJob` runs its block at once
//! on the world thread (the original runs it on a coroutine worker); the
//! GnomeTipper tables are this binding's lists, shuffled in place by each
//! roll as the original's are; a pulse whose player left the world stops
//! (the original's have no node check and would act on the gone player);
//! `setAttribute`'s AttributeSetEvent is not dispatched.
use super::{super::host::Live, Ctx, Node, P};
use crate::{
    definitions::{item::Shared, option_handler},
    player::attributes::AttributeValue,
    pulses,
    world::{
        action_locks,
        dialogue::{
            self as d, Arg, Entity, FacialExpression, File, FileBody, Plugin, PluginBody, text,
        },
        drop_tables::shared::{WeightedChanceItem, roll_weighted_chance_table},
        gnome_restaurant::{
            self as gr, Attr, Dialogue, Error, Expr, Iface, Level, OptionClass, Pulse, Result,
            Speaker, Talk, UseClass,
        },
        packet_handlers::{Container as Held, use_with::HandlerData},
    },
};
use std::sync::{Arc, Mutex};

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

/// The UseWithHandler ids of the gnome cooking classes (items::milking
/// dispatches them): `USE_HANDLER_BASE + UseClass::ALL index`.
pub const USE_HANDLER_BASE: usize = 70;
pub const USE_HANDLER_LAST: usize = USE_HANDLER_BASE + UseClass::ALL.len() - 1;
fn use_id(class: UseClass) -> usize {
    USE_HANDLER_BASE + UseClass::ALL.iter().position(|c| *c == class).unwrap_or(0)
}
/// The UseWithHandler class of a handler id.
pub fn use_class(id: usize) -> Option<UseClass> {
    id.checked_sub(USE_HANDLER_BASE)
        .and_then(|i| UseClass::ALL.get(i))
        .copied()
}

/// An item OptionHandler of this content.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GnomeOption(pub OptionClass);
impl option_handler::NativeOptionHandler for GnomeOption {}

/// A ComponentPlugin of this content (`ComponentDefinition.put`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GnomeIface(pub Iface);
impl crate::world::component_objects::NativeObject for GnomeIface {}

/// The job's needed `Item` held as an attribute object.
#[derive(Clone, Copy, Debug)]
pub struct NeededItem(pub i32, pub i32);
impl std::fmt::Display for NeededItem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Item [id={}, amount={}]", self.0, self.1)
    }
}

/// This binding's state.
#[derive(Default)]
pub struct GnomeWorld {
    pub installed: bool,
    /// The submitted world pulses.
    pulses: Vec<(pulses::Handle, Pulse<P>)>,
    /// The dialogue prototypes, one object per class.
    prototypes: Vec<(Dialogue, Plugin<Live>)>,
    /// GnomeTipper's `easyTips` and `hardTips`, shuffled by each roll.
    tips: Option<[Vec<WeightedChanceItem>; 2]>,
}

/// `world::gnome_restaurant`'s Host over the live world.
pub struct Gnome<'a> {
    live: &'a mut Live,
    /// The dialogue being handled (for `end`).
    plugin: Option<Plugin<Live>>,
}

fn expression(e: Expr) -> FacialExpression {
    match e {
        Expr::Friendly => FacialExpression::Friendly,
        Expr::OldNormal => FacialExpression::OldNormal,
        Expr::OldHappy => FacialExpression::OldHappy,
        Expr::Angry => FacialExpression::Angry,
        Expr::Happy => FacialExpression::Happy,
        Expr::Thinking => FacialExpression::Thinking,
    }
}

impl Gnome<'_> {
    fn new(live: &mut Live) -> Gnome<'_> {
        Gnome { live, plugin: None }
    }
    fn node(p: &P) -> Node {
        Node::Player(p.0.clone())
    }
    fn with<T>(
        &mut self,
        p: &P,
        which: Held,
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
        let done = Ctx(self.live).with_container(&node, which, f);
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
    fn items(&self, items: &[(i32, i32)]) -> crate::inventory::container::Items {
        Shared::new(
            items
                .iter()
                .map(|&(id, amount)| Some(self.item(id, amount)))
                .collect(),
        )
    }
    fn locks<T>(
        &mut self,
        p: &P,
        f: impl FnOnce(
            &action_locks::ActionLocks,
            &mut crate::world::player_walk::State,
        ) -> action_locks::Result<T>,
    ) -> Result<T> {
        let state = &mut self.live.inner.state;
        let locks = state.locks(&p.0).map_err(fail)?;
        f(&locks, state).map_err(fail)
    }
    fn interpreter(&mut self, p: &P) -> d::Interpreter<Live> {
        self.live.interpreter_of(p)
    }
    fn api<T>(
        &mut self,
        p: &P,
        f: impl FnOnce(
            &mut super::super::ported::content_api::LiveApi<'_>,
            &super::super::ported::content_api::Node,
        ) -> crate::world::content_api::Result<T>,
    ) -> Result<T> {
        let live = &mut *self.live;
        let node = live.content_api_player(&p.0).map_err(fail)?;
        let done = live.with_content_api(|h| f(h, &node)).map_err(fail);
        self.live.inner.drain(p);
        done
    }
}

impl gr::Host for Gnome<'_> {
    type P = P;

    fn use_handler(&mut self, id: i32, kind: i32, class: UseClass) -> Result<()> {
        let handler = Shared::new(HandlerData {
            name: class.simple_name().into(),
            allowed_nodes: Some(class.allowed().to_vec()),
            dynamic: false,
            handler: use_id(class),
        });
        self.live
            .item_actions
            .use_handlers
            .add_handler(id, kind, &handler);
        Ok(())
    }
    fn item_handler(&mut self, id: i32, key: &str, class: OptionClass) -> Result<()> {
        let handler = option_handler::Handler::new(class.class_name(), GnomeOption(class));
        let definition = self.live.inner.items.for_id(id);
        definition.write().handlers.insert(
            key.to_owned(),
            crate::definitions::property::Property::OptionHandler(handler),
        );
        Ok(())
    }
    fn component(&mut self, id: i32, iface: Iface) -> Result<()> {
        self.live.inner.registry.for_id(id).write().plugin = Some(
            crate::world::component_objects::Plugin::new(GnomeIface(iface)),
        );
        Ok(())
    }
    fn add_dialogue(&mut self, id: i32, dialogue: Dialogue) -> Result<()> {
        let world = &mut self.live.round.gnome;
        let plugin = match world.prototypes.iter().find(|(d, _)| *d == dialogue) {
            Some((_, plugin)) => plugin.clone(),
            None => {
                let plugin = Plugin::prototype(GnomeTalk::new(dialogue));
                world.prototypes.push((dialogue, plugin.clone()));
                plugin
            }
        };
        let registry = self.live.round.talk.registry.clone();
        registry.add(id, Some(&plugin)).map_err(fail)
    }

    fn lock(&mut self, p: &P) -> Result<()> {
        self.locks(p, |locks, state| {
            locks.lock_forever(state, &mut action_locks::Clock)
        })
    }
    fn unlock(&mut self, p: &P) -> Result<()> {
        self.locks(p, |locks, _| {
            locks.unlock();
            Ok(())
        })
    }
    fn animate(&mut self, p: &P, id: i32) -> Result<()> {
        let animation = crate::world::animation::Animation::new(id);
        self.live
            .entity_visualize(p, Some(animation), None)
            .map_err(fail)
    }
    fn level(&mut self, p: &P, skill: i32) -> Result<i32> {
        crate::world::combat_swing::Host::level(self.live, p, skill).map_err(fail)
    }
    fn add_experience(&mut self, p: &P, skill: i32, experience: f64) -> Result<()> {
        let added = crate::world::combat_pulse::Host::add_experience(
            self.live, p, skill, experience, false,
        );
        self.live.inner.drain(p);
        added.map_err(fail)
    }
    fn add(&mut self, p: &P, id: i32, amount: i32) -> Result<bool> {
        let item = self.item(id, amount);
        self.with(p, Held::Inventory, |c, defs, ctx| {
            c.add(Some(&item), true, -1, defs, ctx)
        })
    }
    fn remove(&mut self, p: &P, id: i32, amount: i32) -> Result<bool> {
        let item = self.item(id, amount);
        self.with(p, Held::Inventory, |c, defs, ctx| {
            c.remove(Some(&item), None, true, defs, ctx)
        })
    }
    fn contains_item(&mut self, p: &P, id: i32, amount: i32) -> Result<bool> {
        let item = self.item(id, amount);
        let player = &self.live.inner.canonical(p).player;
        player.inventory().contains_item(Some(&item)).map_err(fail)
    }
    fn add_all(&mut self, p: &P, items: &[(i32, i32)]) -> Result<bool> {
        let items = self.items(items);
        self.with(p, Held::Inventory, |c, defs, ctx| {
            c.add_many(&items, defs, ctx)
        })
    }
    fn remove_all(&mut self, p: &P, items: &[(i32, i32)]) -> Result<bool> {
        let items = self.items(items);
        self.with(p, Held::Inventory, |c, defs, ctx| {
            c.remove_many(&items, defs, ctx)
        })
    }
    fn has_space_for(&mut self, p: &P, items: &[(i32, i32)]) -> Result<bool> {
        let items = self.items(items);
        self.with(p, Held::Inventory, |c, defs, ctx| {
            c.has_space_for_many(&items, defs, ctx)
        })
    }
    fn free_slots(&mut self, p: &P) -> Result<i32> {
        let player = &self.live.inner.canonical(p).player;
        Ok(player.inventory().free_slots())
    }
    fn bank_contains_item(&mut self, p: &P, id: i32, amount: i32) -> Result<bool> {
        let item = self.item(id, amount);
        self.with(p, Held::Bank, |c, _, _| c.contains_item(Some(&item)))
    }
    fn open_interface(&mut self, p: &P, id: i32) -> Result<()> {
        self.api(p, |h, n| {
            crate::world::content_api::ui::open_interface(h, n, id)
        })?;
        // Component.open runs its ComponentPlugin's open; the interfaces'
        // Context (Inner) cannot reach this binding, and these handlers are
        // the only openers of 434 to 437, so the plugin's open runs here.
        match Iface::for_id(id) {
            Some(iface) => gr::interface_open(self, iface, p),
            None => Ok(()),
        }
    }
    fn close_interfaces(&mut self, p: &P) -> Result<()> {
        let done = self
            .live
            .content_player_call(p, super::agility::PlayerCall::CloseInterface);
        self.live.inner.drain(p);
        done.map_err(Error::Binding)
    }
    fn send_item_on_interface(
        &mut self,
        p: &P,
        item: i32,
        amount: i32,
        iface: i32,
        child: i32,
    ) -> Result<()> {
        d::Host::send_item_on_interface(self.live, p.clone(), item, amount, iface, child)
            .map_err(fail)
    }
    fn send_message(&mut self, p: &P, text: &str) -> Result<()> {
        let sent = self.live.inner.message(p, text).map_err(fail);
        self.live.inner.drain(p);
        sent
    }
    fn get_attribute(&mut self, p: &P, key: &str) -> Result<Option<Attr>> {
        let attributes = self.live.inner.canonical(p).player.attributes();
        Ok(match attributes.get(key) {
            None => None,
            Some(AttributeValue::Int(v)) => Some(Attr::Int(v)),
            Some(AttributeValue::Bool(v)) => Some(Attr::Bool(v)),
            Some(AttributeValue::Object(o)) => match o.as_any().downcast_ref::<NeededItem>() {
                Some(item) => Some(Attr::Item(item.0, item.1)),
                None => return Err(Error::Cast),
            },
            Some(_) => return Err(Error::Cast),
        })
    }
    fn set_attribute(&mut self, p: &P, key: &str, value: Attr) -> Result<()> {
        let value = match value {
            Attr::Int(v) => AttributeValue::Int(v),
            Attr::Bool(v) => AttributeValue::Bool(v),
            Attr::Item(id, amount) => AttributeValue::Object(Arc::new(NeededItem(id, amount))),
        };
        let attributes = self.live.inner.canonical(p).player.attributes();
        attributes.set_value(key, Some(value));
        Ok(())
    }
    fn remove_attribute(&mut self, p: &P, key: &str) -> Result<()> {
        let attributes = self.live.inner.canonical(p).player.attributes();
        attributes.remove(key);
        Ok(())
    }
    fn item_name(&mut self, id: i32) -> Result<String> {
        Ok(self
            .live
            .inner
            .items
            .for_id(id)
            .read()
            .name
            .clone()
            .unwrap_or_else(|| "null".into()))
    }
    fn npc_name(&mut self, id: i32) -> Result<String> {
        // `NPC(id).name`; a definition without one: toLowerCase of null.
        self.live
            .npc_definition_name(id)
            .map_err(Error::Binding)?
            .ok_or(Error::Null)
    }

    fn submit(&mut self, pulse: Pulse<P>) -> Result<()> {
        // `GameWorld.Pulser.submit(pulse)`.
        let handle = Shared::new(pulses::Pulse::new(
            pulse.delay,
            Some(Shared::new(Vec::new())),
            pulses::Class::Other,
            pulse.class_name().into(),
        ));
        self.live
            .driver
            .pulser()
            .submit(Some(handle.clone()))
            .map_err(fail)?;
        self.live.round.gnome.pulses.push((handle, pulse));
        Ok(())
    }
    fn now(&mut self) -> Result<i64> {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(fail)?;
        Ok(now.as_millis() as i64)
    }
    fn next_int(&mut self, bound: i32) -> Result<i32> {
        self.live
            .inner
            .generators
            .shared_next_int(bound)
            .ok_or(Error::Index)
    }
    fn kotlin_random(&mut self, size: i32) -> Result<i32> {
        // Kotlin's Random.Default is the world thread's ThreadLocalRandom.
        self.live
            .inner
            .generators
            .thread_local_next_int(size)
            .ok_or(Error::Null)
    }
    fn roll_tip(&mut self, level: Level) -> Result<(i32, i32)> {
        let world = &mut self.live.round.gnome;
        let tables = world.tips.get_or_insert_with(|| {
            let rows = |level| {
                gr::tips(level)
                    .iter()
                    .map(
                        |&(id, minimum_amount, maximum_amount, weight)| WeightedChanceItem {
                            id,
                            minimum_amount,
                            maximum_amount,
                            weight,
                        },
                    )
                    .collect()
            };
            [rows(Level::Easy), rows(Level::Hard)]
        });
        let table = match level {
            Level::Easy => &mut tables[0],
            Level::Hard => &mut tables[1],
        };
        // `inventory.add(null)` of an exhausted table: the original's NPE.
        roll_weighted_chance_table(&mut self.live.inner.generators, table)
            .map(|item| (item.id, item.amount))
            .ok_or(Error::Null)
    }
    fn launch(&mut self) -> Result<()> {
        Ok(())
    }
    fn launch_failed(&mut self, error: &Error) -> Result<()> {
        self.live
            .inner
            .log_line(format!("[{}] getJob's coroutine: {error:?}", gr::SNR_CLASS));
        Ok(())
    }

    fn open_dialogue(&mut self, p: &P, key: i32) -> Result<bool> {
        let interpreter = self.interpreter(p);
        let opened = interpreter.open(self.live, key, &[]).map_err(fail);
        self.live.inner.drain(p);
        opened
    }
    fn send_dialogues(
        &mut self,
        p: &P,
        who: Speaker,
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
pub struct GnomeTalk {
    dialogue: Dialogue,
    talk: Mutex<Talk>,
}
impl GnomeTalk {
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
        f: impl FnOnce(&mut Gnome<'_>, &P, &mut Talk) -> Result<T>,
    ) -> d::Result<T> {
        let player = P(this.player().ok_or(d::Error::Null)?);
        let mut talk = self.talk.lock().map_err(|_| d::Error::Null)?.clone();
        let mut h = Gnome {
            live: host,
            plugin: Some(this.clone()),
        };
        let result = f(&mut h, &player, &mut talk);
        host.inner.drain(&player);
        this.set_stage(talk.stage);
        *self.talk.lock().map_err(|_| d::Error::Null)? = talk;
        result.map_err(|e| dialogue_error(self.dialogue.class_name(), e))
    }
}
impl PluginBody<Live> for GnomeTalk {
    fn class_name(&self) -> &str {
        self.dialogue.class_name()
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
        Plugin::new(host, player, GnomeTalk::new(self.dialogue)).map(Some)
    }
    fn open(&self, host: &mut Live, this: &Plugin<Live>, _: &[Arg<Live>]) -> d::Result<bool> {
        // The plugins' own `open` never calls super's: the `npc` field
        // stays null.
        self.run(host, this, |h, p, talk| talk.open(h, p))
    }
    fn handle(&self, host: &mut Live, this: &Plugin<Live>, _: i32, button: i32) -> d::Result<bool> {
        self.run(host, this, |h, p, talk| talk.handle(h, p, button))
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// `GCCompletionDialogue(job)`.
pub struct CompletionFile {
    pub job: usize,
}
impl FileBody<Live> for CompletionFile {
    fn class_name(&self) -> &str {
        gr::COMPLETION_CLASS
    }
    fn handle(&self, host: &mut Live, this: &File<Live>, _: i32, _: i32) -> d::Result<()> {
        let player = P(this.player().ok_or(d::Error::Null)?);
        let stage = this.base_stage();
        let result = gr::completion(&mut Gnome::new(host), &player, self.job, stage);
        host.inner.drain(&player);
        match result {
            Ok(stage) => {
                this.set_base_stage(stage);
                Ok(())
            }
            Err(e) => Err(dialogue_error(gr::COMPLETION_CLASS, e)),
        }
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

impl Live {
    /// The gnome cooking classes' `newInstance` and the dialogue classes'
    /// `init()`, in the class scan's order.
    pub fn install_gnome_restaurant(&mut self) -> std::result::Result<(), String> {
        let initializable = crate::startup::scan::section("scan.initializable");
        let classes = gr::scan();
        for class in initializable {
            let Some((_, c)) = classes.iter().find(|(name, _)| name == class) else {
                continue;
            };
            gr::define(&mut Gnome::new(self), *c).map_err(|e| format!("{class}: {e:?}"))?;
            self.round.gnome.installed = true;
        }
        Ok(())
    }

    /// A gnome cooking UseWithHandler's `handle(event)`: the used item and
    /// the node it is used with.
    pub fn gnome_use(
        &mut self,
        class: UseClass,
        p: &P,
        used: (i32, i32),
        with: (i32, i32),
    ) -> Result<bool> {
        let result = gr::use_with(&mut Gnome::new(self), class, p, used, with);
        self.inner.drain(p);
        result
    }

    /// An item OptionHandler's `handle(player, item, option)`.
    pub fn gnome_option(
        &mut self,
        class: OptionClass,
        p: &P,
        item: (i32, i32),
        option: &str,
    ) -> Result<bool> {
        let result = gr::option(&mut Gnome::new(self), class, p, item, option);
        self.inner.drain(p);
        result
    }

    /// A ComponentPlugin's `handle(player, component, opcode, button, slot,
    /// itemId)`.
    pub fn gnome_button(&mut self, iface: Iface, p: &P, button: i32) -> Result<bool> {
        let result = gr::interface_button(&mut Gnome::new(self), iface, p, button);
        self.inner.drain(p);
        result
    }

    /// NPCTalkListener's `dialogueInterpreter.open(GCCompletionDialogue(job))`.
    pub fn gnome_completion(&mut self, p: &P, job: &str) -> std::result::Result<(), String> {
        let job = gr::job_ordinal(job).ok_or_else(|| format!("no GnomeCookingJob {job}"))?;
        let interpreter = self.interpreter_of(p);
        let file = File::new(CompletionFile { job });
        let opened = interpreter
            .open_file(self, Some(&file), &[])
            .map_err(|e| format!("{e:?}"));
        self.inner.drain(p);
        opened
    }

    /// A pulse of this binding by identity: `Some` with whether the runner
    /// drops it.
    pub fn gnome_pulse_body(&mut self, pulse: &pulses::Handle) -> Option<Result<bool>> {
        let pulses = &mut self.round.gnome.pulses;
        let at = pulses.iter().position(|(h, _)| h.same(pulse))?;
        let (handle, mut task) = pulses.remove(at);
        let owner = task.player();
        if !self.inner.players.contains_key(&owner.node()) {
            pulses::stop_base(&handle);
            return Some(Ok(true));
        }
        let result = task.pulse(&mut Gnome::new(self));
        self.drain_all();
        match result {
            Ok(false) => {
                self.round.gnome.pulses.push((handle, task));
                Some(Ok(false))
            }
            Ok(true) => {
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

    /// A player removed from the world: its pulses stop.
    pub fn gnome_forget(&mut self, node: usize) {
        self.round.gnome.pulses.retain(|(handle, task)| {
            let mine = task.player().node() == node;
            if mine {
                pulses::stop_base(handle);
            }
            !mine
        });
    }
}
