//! The cooking recipes beside CookingRewrite in the live world
//! (`world::cooking_recipes`, whose library has the JVM corpus
//! `fixtures/cooking-recipes`; this binding has none, docs/cooking-recipes.md):
//! the item-on-item listeners of CakeListener, CoconutListener,
//! DoughMakingListener (with DoughMakeDialogue as a DialogueFile and its
//! `runTask` pulse), NettleTeaListener, SaucyKebabListener,
//! SkeweredFoodListener, TeaInteraction, WatermelonSliceListener,
//! WineFermentListener (with WineFermentingPulse on `GameWorld.Pulser`) and
//! the `recipe` package (`standardMix`, its ONE_OPTION skill dialogue and
//! MixScript's WEAK script on the player's ScriptProcessor);
//! ChocolateBarCutter's and MakeStewPlugin's `UseWithHandler`s;
//! DairyChurnOptionPlugin on the churns' "churn" option, DairyChurnDialogue
//! and DairyChurnPulse.
//!
//! Joined: the canonical inventory and bank, the dynamic level, both kinds
//! of message, the dialogues, item names, the experience, attributes, the
//! animator, ground items, `RandomFunction.RANDOM`, the
//! ResourceProducedEvent and the dialogue interpreter.
//!
//! Not ported: TutorialStage. DoughMakingListener's path for a player who
//! has not completed the tutorial ends in `TutorialStage.load(player, 20)`;
//! it is refused by name before anything changes. WineFermentingPulse of a
//! player who left ends (the original keeps changing the logged-out
//! player's containers, which are not saved again).
use super::{
    super::{
        host::Live,
        scripts::{Queued, ScriptCall},
    },
    Ctx, Node, P,
    everyday::Everyday,
    woodcutting::{Bound, bind},
};
use crate::{
    definitions::{item::Shared, option_handler},
    pulses,
    scripts::{self, Strength},
    world::{
        animation::{Animation, Priority},
        combat_pulse, combat_swing,
        cooking_recipes::{
            self as recipes, Arg, DoughDialogue, Error, Holder, Host, Item, Mix, Pulse, Result,
            WinePulse,
        },
        dialogue::{self as d, File, FileBody, NodeHandle, Plugin, PluginBody},
        dialogue_dsl::skill::{Handler, HandlerBody, SkillDialogue},
        global_items2 as gi,
        interaction_listeners::{self as listeners, Function, FunctionKind},
        packet_handlers::{
            Container,
            use_with::{Event, HandlerData, ITEM_TYPE, OBJECT_TYPE},
        },
    },
};
use std::sync::{Mutex, PoisonError};

/// The item-on-item lambdas' marker.
pub use recipes::Listener as Recipe;
impl crate::world::component_objects::NativeObject for Recipe {}

/// ChocolateBarCutter's and MakeStewPlugin's handler ids in this world
/// (`UseWithHandler.handle`, super::milking's `use_handler_handle`).
pub const CHOCOLATE_HANDLER: usize = 21;
pub const STEW_HANDLER: usize = 22;

/// The DairyChurnOptionPlugin object on the churns' definitions.
#[derive(Clone, Copy, Debug)]
pub struct ChurnPlugin;
impl option_handler::NativeOptionHandler for ChurnPlugin {}

/// The cooking recipes' state in this world.
#[derive(Default)]
pub struct RecipesWorld {
    /// The player pulses (ChocolateBarCutter's, `runTask`'s,
    /// DairyChurnPulse) with their player.
    /// `runTask`'s pulse keeps the DialogueFile its lambda captured.
    pulses: Vec<(pulses::Handle, usize, Pulse, Option<File<Live>>)>,
    /// The WineFermentingPulses on `GameWorld.Pulser` with their player.
    wines: Vec<(pulses::Handle, usize, WinePulse)>,
}

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}
fn utf16(text: &str) -> Vec<u16> {
    text.encode_utf16().collect()
}
fn dialogue_error(e: Error) -> d::Error {
    match e {
        Error::Null => d::Error::Null,
        Error::Index => d::Error::Index,
        Error::Cast => d::Error::Cast,
        Error::Arithmetic => d::Error::Binding("ArithmeticException".into()),
        Error::Binding(text) => d::Error::Binding(text),
    }
}

/// `cooking_recipes::Host` over the live world, for one player (and the
/// DialogueFile being handled, when there is one).
struct Chef<'a> {
    live: &'a mut Live,
    p: P,
    file: Option<File<Live>>,
}
impl Chef<'_> {
    fn node(&self) -> Node {
        Node::Player(self.p.0.clone())
    }
    fn script(&mut self, call: ScriptCall) -> Result<bool> {
        self.live.script_call(&self.p, call).map_err(fail)
    }
    fn holder(holder: Holder) -> Container {
        match holder {
            Holder::Inventory => Container::Inventory,
            Holder::Bank => Container::Bank,
        }
    }
    fn file(&self) -> Result<File<Live>> {
        self.file
            .clone()
            .ok_or_else(|| Error::Binding("a DialogueFile call outside its handle".into()))
    }
}
impl Host for Chef<'_> {
    fn level(&mut self, skill: i32) -> Result<i32> {
        combat_swing::Host::level(self.live, &self.p, skill).map_err(fail)
    }
    fn item_name(&mut self, id: i32) -> Result<Option<String>> {
        let item = Everyday(Ctx(self.live)).native(id, 1);
        let name = item.read().name.clone();
        Ok(name)
    }
    fn send_message(&mut self, text: &str) -> Result<()> {
        let node = self.node();
        Everyday(Ctx(self.live)).message(&node, text).map_err(fail)
    }
    fn packet_message(&mut self, text: &str) -> Result<()> {
        self.live.inner.message(&self.p, text).map_err(fail)
    }
    fn send_dialogue(&mut self, text: &str) -> Result<()> {
        let p = self.p.clone();
        self.live.content_send_dialogue(&p, text).map_err(fail)
    }
    fn send_item_dialogue(&mut self, item: i32, text: &str) -> Result<()> {
        let p = self.p.clone();
        let item = Everyday(Ctx(self.live)).native(item, 1);
        self.live
            .content_send_item_dialogue(&p, &item, text)
            .map_err(fail)
    }
    fn contains(&mut self, holder: Holder, id: i32, amount: i32) -> Result<bool> {
        let player = &self.live.inner.canonical(&self.p).player;
        Ok(match holder {
            Holder::Inventory => player.inventory().contains(id, amount),
            Holder::Bank => player.bank().container().contains(id, amount),
        })
    }
    fn amount(&mut self, id: i32) -> Result<i32> {
        let item = Everyday(Ctx(self.live)).native(id, 1);
        let player = &self.live.inner.canonical(&self.p).player;
        Ok(player.inventory().amount(Some(&item)))
    }
    fn remove_item(&mut self, id: i32, amount: i32) -> Result<bool> {
        let node = self.node();
        let mut everyday = Everyday(Ctx(self.live));
        let item = everyday.native(id, amount);
        let removed = everyday.remove_from_inventory(&node, &item);
        self.live.inner.drain(&self.p);
        removed.map_err(fail)
    }
    fn add_item(&mut self, id: i32, amount: i32) -> Result<bool> {
        let node = self.node();
        let added = Everyday(Ctx(self.live)).add_to_inventory(&node, id, amount);
        self.live.inner.drain(&self.p);
        added.map_err(fail)
    }
    fn add_item_or_drop(&mut self, id: i32, amount: i32) -> Result<()> {
        let node = self.node();
        let added = gi::Host::add_item_or_drop(&mut Everyday(Ctx(self.live)), &node, id, amount);
        self.live.inner.drain(&self.p);
        added.map_err(fail)
    }
    fn free_slots(&mut self) -> Result<i32> {
        let player = &self.live.inner.canonical(&self.p).player;
        Ok(player.inventory().free_slots())
    }
    fn reward_xp(&mut self, skill: i32, xp: f64) -> Result<()> {
        let added = combat_pulse::Host::add_experience(self.live, &self.p, skill, xp, false);
        self.live.inner.drain(&self.p);
        added.map_err(fail)
    }
    fn add_experience(&mut self, skill: i32, xp: f64, player_mod: bool) -> Result<()> {
        let added = combat_pulse::Host::add_experience(self.live, &self.p, skill, xp, player_mod);
        self.live.inner.drain(&self.p);
        added.map_err(fail)
    }
    fn replace_slot(&mut self, slot: i32, id: i32, current: Item) -> Result<()> {
        // `cont.remove(currentItem, slot, true)`, then `cont.replace(item,
        // slot)`.
        let node = self.node();
        let everyday = Everyday(Ctx(self.live));
        let current = everyday.native(current.id, current.amount);
        let product = everyday.native(id, 1);
        let replaced =
            Ctx(self.live).with_container(&node, Container::Inventory, |c, defs, ctx| {
                if !c.remove(Some(&current), Some(slot), true, defs, ctx)? {
                    return Ok(false);
                }
                c.replace(Some(&product), slot, true, defs, ctx)?;
                Ok(true)
            });
        self.live.inner.drain(&self.p);
        if !replaced.map_err(fail)? {
            return Err(Error::Binding(
                "not ported in the live world: replaceSlot of an item that left its slot".into(),
            ));
        }
        Ok(())
    }
    fn attribute(&mut self, key: &str, default: bool) -> Result<bool> {
        let attributes = self.live.inner.canonical(&self.p).player.attributes();
        // A value that is not a Boolean is the Kotlin read's exception.
        attributes.boolean(key, default).or(Err(Error::Cast))
    }
    fn set_attribute(&mut self, key: &str, value: i32) -> Result<()> {
        let attributes = self.live.inner.canonical(&self.p).player.attributes();
        attributes.set_integer(key, value);
        Ok(())
    }
    fn tutorial_stage(&mut self, _stage: i32) -> Result<()> {
        // Refused before anything changes (Live::cooking_recipe_use).
        Err(Error::Binding(
            "not ported in the live world: TutorialStage.load".into(),
        ))
    }
    fn inventory_remove(&mut self, id: i32) -> Result<bool> {
        self.remove_item(id, 1)
    }
    fn inventory_add(&mut self, id: i32) -> Result<bool> {
        self.add_item(id, 1)
    }
    fn slot(&mut self, holder: Holder, id: i32) -> Result<i32> {
        let node = self.node();
        let item = Everyday(Ctx(self.live)).native(id, 1);
        let slot = Ctx(self.live).with_container(&node, Self::holder(holder), |c, _, _| {
            Ok(c.slot(Some(&item), false))
        });
        slot.map_err(fail)
    }
    fn replace(&mut self, holder: Holder, id: i32, slot: i32) -> Result<()> {
        let node = self.node();
        let item = Everyday(Ctx(self.live)).native(id, 1);
        let replaced =
            Ctx(self.live).with_container(&node, Self::holder(holder), |c, defs, ctx| {
                c.replace(Some(&item), slot, true, defs, ctx)
            });
        self.live.inner.drain(&self.p);
        replaced.map(|_| ()).map_err(fail)
    }
    fn ground_create(&mut self, id: i32) -> Result<()> {
        // GroundItemManager.create(item, player): at the player, for them.
        let item = Everyday(Ctx(self.live)).native(id, 1);
        let at = self
            .live
            .inner
            .state
            .node_location(self.p.node())
            .map_err(fail)?;
        let created = self
            .live
            .ground_create(item, at, Some(self.p.0.clone()))
            .map(|_| ());
        self.live.inner.drain(&self.p);
        created.map_err(fail)
    }
    fn animate(&mut self, id: i32, high: bool) -> Result<()> {
        let animation = if high {
            Animation::with(id, 0, Some(Priority::High))
        } else {
            Animation::new(id)
        };
        self.live
            .entity_visualize(&self.p, Some(animation), None)
            .map_err(fail)
    }
    fn next_int(&mut self, bound: i32) -> Result<i32> {
        self.live
            .inner
            .generators
            .shared_next_int(bound)
            .ok_or(Error::Null)
    }
    fn resource_produced(
        &mut self,
        item: i32,
        amount: i32,
        _source: Option<i32>,
        _original: i32,
    ) -> Result<()> {
        let p = self.p.0.clone();
        self.live
            .entity_event(
                &p,
                super::super::events::LiveEvent::ResourceProduced { item, amount },
            )
            .map_err(fail)
    }
    fn close_dialogue(&mut self) -> Result<()> {
        let interpreter = self.live.interpreter_of(&self.p);
        let closed = interpreter.close(self.live).map(|_| ());
        self.live.inner.drain(&self.p);
        closed.map_err(fail)
    }
    fn open_dough(&mut self, dialogue: DoughDialogue) -> Result<()> {
        // The interpreter's EmptyPlugin hands the file handle(0, -1).
        let file = File::new(DoughFile(Mutex::new(dialogue)));
        let interpreter = self.live.interpreter_of(&self.p);
        let opened = interpreter.open_file(self.live, Some(&file), &[]);
        self.live.inner.drain(&self.p);
        opened.map_err(fail)
    }
    fn options(&mut self, title: &str, options: &[String]) -> Result<()> {
        let lines: Vec<Vec<u16>> = options.iter().map(|line| utf16(line)).collect();
        let interpreter = self.live.interpreter_of(&self.p);
        let sent = interpreter.send_options(
            self.live,
            Some(utf16(title)),
            &crate::world::dialogue_dsl::lines(&lines),
        );
        self.live.inner.drain(&self.p);
        sent.map(|_| ()).map_err(fail)
    }
    fn end(&mut self) -> Result<()> {
        let ended = self.file()?.end(self.live);
        self.live.inner.drain(&self.p);
        ended.map_err(fail)
    }
    fn run_pulse(&mut self, pulse: Pulse) -> Result<()> {
        let p = self.p.clone();
        let file = self.file.clone();
        self.live.run_recipe_pulse(&p, pulse, file).map_err(fail)
    }
    fn submit(&mut self, pulse: WinePulse) -> Result<()> {
        // `GameWorld.Pulser.submit(pulse)`: `Pulse(delay)`, no checked nodes.
        let handle = Shared::new(pulses::Pulse::new(
            pulse.delay,
            Some(Shared::new(Vec::new())),
            pulses::Class::Other,
            recipes::WINE_PULSE_CLASS.into(),
        ));
        self.live
            .driver
            .pulser()
            .submit(Some(handle.clone()))
            .map_err(fail)?;
        let node = self.p.node();
        self.live
            .round
            .cooking_recipes
            .wines
            .push((handle, node, pulse));
        Ok(())
    }
    fn open_mix(&mut self, mix: Mix) -> Result<()> {
        let items = vec![Everyday(Ctx(self.live)).native(mix.product, 1)];
        let handler = Handler::new(
            self.p.0.clone(),
            Some(SkillDialogue::OneOption),
            items,
            MixHandler { mix },
        );
        let opened = handler.open(self.live);
        self.live.inner.drain(&self.p);
        opened.map_err(fail)
    }
    fn queue_mix(&mut self, delay: i32, mix: Mix, sets: i32) -> Result<()> {
        let function = Function::new(
            FunctionKind::Void,
            recipes::MIX_SCRIPT_LAMBDA,
            Queued::CookingMix(mix, sets),
        );
        self.script(ScriptCall::Queue(function, delay, Strength::Weak, false))
            .map(|_| ())
    }
    fn delay_script(&mut self, ticks: i32) -> Result<bool> {
        self.script(ScriptCall::Delay(ticks))
    }
    fn stop_executing(&mut self) -> Result<bool> {
        self.script(ScriptCall::Stop)
    }
    fn open_key(&mut self, key: i32, args: &[Arg]) -> Result<bool> {
        let args: Vec<d::Arg<Live>> = args
            .iter()
            .map(|arg| match arg {
                Arg::Int(n) => d::Arg::Int(*n),
                Arg::Text(text) => d::Arg::Text(utf16(text)),
            })
            .collect();
        let interpreter = self.live.interpreter_of(&self.p);
        let opened = interpreter.open(self.live, key, &args);
        self.live.inner.drain(&self.p);
        opened.map_err(fail)
    }
    fn open_chatbox(&mut self, interface: i32) -> Result<()> {
        let manager = self.live.inner.canonical(&self.p).player.manager();
        d::Host::open_chatbox(self.live, manager, interface).map_err(fail)
    }
    fn close_chatbox(&mut self) -> Result<()> {
        let manager = self.live.inner.canonical(&self.p).player.manager();
        d::Host::close_chatbox(self.live, manager).map_err(fail)
    }
}

/// DoughMakeDialogue as a DialogueFile of the native interpreter.
struct DoughFile(Mutex<DoughDialogue>);
impl FileBody<Live> for DoughFile {
    fn class_name(&self) -> &str {
        recipes::DOUGH_DIALOGUE_CLASS
    }
    fn handle(
        &self,
        host: &mut Live,
        this: &File<Live>,
        _component: i32,
        button: i32,
    ) -> d::Result<()> {
        let player = this.player().ok_or(d::Error::Null)?;
        let p = P(player);
        let mut state = *self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let result = state.handle(
            &mut Chef {
                live: host,
                p: p.clone(),
                file: Some(this.clone()),
            },
            button,
        );
        host.inner.drain(&p);
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = state;
        result.map_err(dialogue_error)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// `mixHandler`'s anonymous SkillDialogueHandler: its mix.
struct MixHandler {
    mix: Mix,
}
impl MixHandler {
    fn host<'a>(live: &'a mut Live, player: &NodeHandle) -> d::Result<Chef<'a>> {
        if !live.inner.players.contains_key(&player.node) {
            return Err(d::Error::Cast);
        }
        Ok(Chef {
            live,
            p: P(player.clone()),
            file: None,
        })
    }
}
impl HandlerBody<Live> for MixHandler {
    fn create(
        &self,
        host: &mut Live,
        handler: &Handler<Live>,
        amount: i32,
        index: i32,
    ) -> d::Result<()> {
        let mut chef = Self::host(host, handler.player())?;
        recipes::mix_create(&mut chef, &self.mix, amount, index).map_err(dialogue_error)
    }
    fn get_all(&self, host: &mut Live, handler: &Handler<Live>, index: i32) -> d::Result<i32> {
        let mut chef = Self::host(host, handler.player())?;
        recipes::mix_get_all(&mut chef, &self.mix, index).map_err(dialogue_error)
    }
}

/// DairyChurnDialogue (key 984374).
struct ChurnDialogue;
impl ChurnDialogue {
    fn host<'a>(live: &'a mut Live, this: &Plugin<Live>) -> d::Result<Chef<'a>> {
        let player = this.player().ok_or(d::Error::Null)?;
        Ok(Chef {
            live,
            p: P(player),
            file: None,
        })
    }
}
impl PluginBody<Live> for ChurnDialogue {
    fn class_name(&self) -> &str {
        "DairyChurnDialogue"
    }
    fn ids(&self, _host: &mut Live, _this: &Plugin<Live>) -> d::Result<Vec<i32>> {
        Ok(vec![recipes::CHURN_DIALOGUE])
    }
    fn new_instance(
        &self,
        host: &mut Live,
        _this: &Plugin<Live>,
        player: Option<NodeHandle>,
    ) -> d::Result<Option<Plugin<Live>>> {
        Plugin::new(host, player, ChurnDialogue).map(Some)
    }
    fn open(
        &self,
        host: &mut Live,
        this: &Plugin<Live>,
        _args: &[d::Arg<Live>],
    ) -> d::Result<bool> {
        let mut chef = Self::host(host, this)?;
        let p = chef.p.clone();
        let result = recipes::churn_dialogue_open(&mut chef);
        host.inner.drain(&p);
        result.map_err(dialogue_error)
    }
    fn handle(
        &self,
        host: &mut Live,
        this: &Plugin<Live>,
        _interface: i32,
        button: i32,
    ) -> d::Result<bool> {
        let mut chef = Self::host(host, this)?;
        let p = chef.p.clone();
        let result = recipes::churn_dialogue_handle(&mut chef, button);
        host.inner.drain(&p);
        result.map_err(dialogue_error)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

impl Live {
    /// The classes' `defineListeners`, in the class scan's order: the
    /// IntArray registrations overwrite a key, the Int ones refuse a taken
    /// key or its flip (InteractionListeners' validation).
    pub fn define_cooking_recipe_listeners(
        &mut self,
        scanned: &[&str],
    ) -> std::result::Result<(), String> {
        let registry = self.item_actions.listeners.clone();
        let kind = listeners::Kind::Item.ordinal();
        for which in Recipe::ALL {
            if !scanned.contains(&which.class()) {
                continue;
            }
            let function = Function::new(FunctionKind::UseWith, which.lambda(), which);
            let used = which.used();
            let added = if which.validated() {
                registry.add_use_ids(kind, used[0], &which.with(), function)
            } else {
                registry.add_use_arrays(kind, &used, &which.with(), function)
            };
            added.map_err(|e| format!("{}: {e:?}", which.class()))?;
        }
        Ok(())
    }

    /// `ChocolateBarCutter.newInstance`, `MakeStewPlugin.newInstance`,
    /// `DairyChurnDialogue.init()` and `DairyChurnOptionPlugin.newInstance`,
    /// each if the class scan names it.
    pub fn install_cooking_recipes(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.initializable");
        if scanned.contains(&recipes::CHOCOLATE_CUTTER_CLASS) {
            let handler = Shared::new(HandlerData {
                name: "ChocolateBarCutter".into(),
                allowed_nodes: Some(vec![recipes::items::KNIFE]),
                dynamic: false,
                handler: CHOCOLATE_HANDLER,
            });
            self.item_actions.use_handlers.add_handler(
                recipes::items::CHOCOLATE_BAR,
                ITEM_TYPE,
                &handler,
            );
        }
        if scanned.contains(&recipes::STEW_CLASS) {
            let handler = Shared::new(HandlerData {
                name: "MakeStewPlugin".into(),
                allowed_nodes: Some(vec![recipes::items::UNCOOKED_STEW]),
                dynamic: false,
                handler: STEW_HANDLER,
            });
            for id in recipes::STEW_OBJECTS {
                self.item_actions
                    .use_handlers
                    .add_handler(id, OBJECT_TYPE, &handler);
            }
        }
        if scanned.contains(&recipes::CHURN_DIALOGUE_CLASS) {
            let registry = self.round.talk.registry.clone();
            Plugin::prototype(ChurnDialogue)
                .init(self, &registry)
                .map_err(|e| format!("{}: {e:?}", recipes::CHURN_DIALOGUE_CLASS))?;
        }
        if scanned.contains(&recipes::CHURN_OPTION_CLASS) {
            let plugin = option_handler::Handler::new(recipes::CHURN_OPTION_CLASS, ChurnPlugin);
            for id in recipes::CHURNS {
                let definition = self.walk.scene.definitions.for_id(id);
                let handlers = definition.read().handlers.clone();
                handlers.write().insert(
                    "option:churn".to_owned(),
                    crate::definitions::property::Property::OptionHandler(plugin.clone()),
                );
            }
        }
        Ok(())
    }

    /// One of the item-on-item lambdas.
    pub fn cooking_recipe_use(
        &mut self,
        which: Recipe,
        player: &Node,
        used: &Node,
        with: &Node,
    ) -> Bound<bool> {
        let Node::Player(player) = player else {
            return Err(bind("a recipe used by a node that is not a player"));
        };
        let (Node::Item(used), Node::Item(with)) = (used, with) else {
            return Err(bind(Error::Cast));
        };
        let item = |node: &crate::inventory::item::Handle| {
            let item = node.read();
            Item {
                id: item.id(),
                amount: item.amount(),
                slot: item.index,
            }
        };
        let (used, with) = (item(used), item(with));
        let p = P(player.clone());
        let mut host = Chef {
            live: self,
            p: p.clone(),
            file: None,
        };
        if which == Recipe::Dough
            && !host
                .attribute("/save:tutorial:complete", false)
                .map_err(bind)?
        {
            // The tutorial's own step ends in TutorialStage.load, which is not
            // ported: refused before the containers change.
            return Err(bind(
                "not ported in the live world: TutorialStage.load (DoughMakingListener before the tutorial is complete)",
            ));
        }
        let result = recipes::use_with(&mut host, which, used, with);
        self.inner.drain(&p);
        result.map_err(bind)
    }

    /// `ChocolateBarCutter.handle(event)` and `MakeStewPlugin.handle(event)`.
    pub fn cooking_recipe_handle(
        &mut self,
        handler: usize,
        player: &P,
        event: &Event<Node>,
    ) -> Bound<bool> {
        let mut host = Chef {
            live: self,
            p: player.clone(),
            file: None,
        };
        let result = if handler == CHOCOLATE_HANDLER {
            recipes::chocolate_cutter(&mut host)
        } else {
            // `event.getUsedItem().getId()`.
            let Node::Item(used) = &event.used else {
                return Err(bind(Error::Null));
            };
            let used = used.read().id();
            recipes::make_stew(&mut host, used)
        };
        self.inner.drain(player);
        result.map_err(bind)
    }

    /// `DairyChurnOptionPlugin.handle(player, node, option)`.
    pub fn churn_handle(&mut self, player: &P) -> Bound<bool> {
        let mut host = Chef {
            live: self,
            p: player.clone(),
            file: None,
        };
        let result = recipes::churn(&mut host);
        self.inner.drain(player);
        result.map_err(bind)
    }

    /// The script MixScript queued.
    pub fn cooking_mix_queued(
        &mut self,
        p: &P,
        mix: &Mix,
        sets: i32,
        stage: i32,
    ) -> scripts::Result<bool> {
        let mut host = Chef {
            live: self,
            p: p.clone(),
            file: None,
        };
        let result = recipes::mix_script(&mut host, mix, sets, stage);
        self.inner.drain(p);
        result
            .map_err(|e| scripts::Error::Binding(format!("{}: {e:?}", recipes::MIX_SCRIPT_LAMBDA)))
    }

    /// `player.pulseManager.run(pulse)`: a SkillPulse is constructed
    /// stopped and its `start()` checks the requirements; the anonymous
    /// pulses' `start()` only sets `running`.
    fn run_recipe_pulse(&mut self, p: &P, mut pulse: Pulse, file: Option<File<Live>>) -> Bound<()> {
        self.round
            .cooking_recipes
            .pulses
            .retain(|(handle, ..)| handle.read().running);
        // `Pulse(delay)` or `Pulse(1, player, node)` (DairyChurnPulse: the
        // node is a loose Item, always active): the player leaving stops
        // the pulse.
        let handle = Shared::new(pulses::Pulse::new(
            pulse.delay,
            Some(Shared::new(Vec::new())),
            pulses::Class::Other,
            pulse.class().into(),
        ));
        let mut started = Ok(());
        let submitted = self
            .run_content_pulse(p, handle.clone(), |live| {
                let mut host = Chef {
                    live,
                    p: p.clone(),
                    file: file.clone(),
                };
                started = pulse.start(&mut host);
                started.is_ok() && pulse.running
            })
            .map_err(bind)?;
        if let Err(error) = started {
            pulses::stop_base(&handle);
            return Err(bind(error));
        }
        if submitted {
            self.walk.stopping_pulses.push(handle.clone());
            self.round
                .cooking_recipes
                .pulses
                .push((handle, p.node(), pulse, file));
        }
        Ok(())
    }

    /// A cooking recipe pulse by identity (a player pulse or a
    /// WineFermentingPulse): `Some` with whether the runner drops it.
    pub fn cooking_recipe_pulse_body(&mut self, pulse: &pulses::Handle) -> Option<Bound<bool>> {
        let wines = &mut self.round.cooking_recipes.wines;
        if let Some(at) = wines.iter().position(|(h, ..)| h.same(pulse)) {
            let (handle, owner, mut wine) = wines.remove(at);
            if !self.inner.players.contains_key(&owner) {
                return Some(Ok(true));
            }
            let p = match self.inner.state.retain_node(owner) {
                Ok(h) => P(h),
                Err(e) => return Some(Err(bind(e))),
            };
            let mut host = Chef {
                live: self,
                p: p.clone(),
                file: None,
            };
            let result = wine.pulse(&mut host);
            self.inner.drain(&p);
            if matches!(result, Ok(false)) {
                self.round.cooking_recipes.wines.push((handle, owner, wine));
            }
            return Some(result.map_err(bind));
        }
        let pulses = &mut self.round.cooking_recipes.pulses;
        let at = pulses.iter().position(|(h, ..)| h.same(pulse))?;
        let (handle, owner, mut task, file) = pulses.remove(at);
        if !self.inner.players.contains_key(&owner) {
            return Some(Ok(true));
        }
        let p = match self.inner.state.retain_node(owner) {
            Ok(h) => P(h),
            Err(e) => return Some(Err(bind(e))),
        };
        let mut host = Chef {
            live: self,
            p: p.clone(),
            file: file.clone(),
        };
        let result = task.pulse(&mut host);
        // `setDelay`: ChocolateBarCutter's pulse changes its own delay.
        handle.write().delay = task.delay;
        match result {
            Ok(false) => {
                self.round
                    .cooking_recipes
                    .pulses
                    .push((handle, owner, task, file));
                Some(Ok(false))
            }
            finished => {
                // `stop()`: SkillPulse's animation reset, then the base flag.
                let stopped = task.stop(&mut host);
                pulses::stop_base(&handle);
                Some(finished.and_then(|_| stopped.map(|()| true)).map_err(bind))
            }
        }
    }

    /// A cooking recipe pulse a pulse manager stopped: its `stop()`.
    pub fn cooking_recipe_pulse_stopped(&mut self, pulse: &pulses::Handle) -> Option<Bound<()>> {
        let pulses = &mut self.round.cooking_recipes.pulses;
        let at = pulses.iter().position(|(h, ..)| h.same(pulse))?;
        let (_, owner, mut task, file) = pulses.remove(at);
        if !self.inner.players.contains_key(&owner) {
            return Some(Ok(()));
        }
        let p = match self.inner.state.retain_node(owner) {
            Ok(h) => P(h),
            Err(e) => return Some(Err(bind(e))),
        };
        let mut host = Chef {
            live: self,
            p,
            file,
        };
        Some(task.stop(&mut host).map_err(bind))
    }
}
