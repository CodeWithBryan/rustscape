//! Leather crafting in the live world (`world::crafting_leather`, whose
//! library has the JVM corpus `fixtures/crafting-leather`; this binding has
//! none): LeatherCraftPlugin in `UseWithHandler.HANDLERS` under the needle
//! for the six leathers, LeatherCraftInterface as the component plugin of
//! 154 with its amount prompt, LeatherCraftDialogue in
//! `DialogueInterpreter.PLUGINS` under 48923 with its two amount prompts,
//! and the three pulses on the player's pulse manager with
//! `SkillPulse.stop()` (the animation reset) when one ends or the manager
//! stops it.
//!
//! Joined: the canonical inventory, the dynamic level, the item
//! definitions' names, messages, plain dialogues, the interface manager
//! and its chatbox, the item model and text frames, the experience, the
//! thread charges in the player's attributes, the Lumbridge diary and the
//! animator.
use super::{
    super::host::Live,
    Ctx, Node, P,
    everyday::Everyday,
    woodcutting::{Bound, bind},
};
use crate::{
    definitions::item::Shared,
    player::attributes::AttributeValue,
    pulses,
    world::{
        animation::{Animation, Priority},
        combat_pulse, combat_swing,
        component_objects::{NativeObject, Plugin as ComponentPlugin},
        crafting_leather::{
            self as leather, CraftPulse, Error, Host, Input, Kind, LeatherDialogue, Prompt, Result,
        },
        dialogue::{self as d, Arg, NodeHandle, Plugin, PluginBody},
        interface_listeners::Button,
        packet_handlers::use_with::{Event, HandlerData, ITEM_TYPE},
        player_managers::diary,
    },
};
use rs09_protocol::game::updates;
use std::sync::{Mutex, PoisonError};

/// LeatherCraftPlugin's handler id in this world (`UseWithHandler.handle`,
/// super::milking's `use_handler_handle`).
pub const LEATHER_HANDLER: usize = 11;
/// `DiaryType.LUMBRIDGE`'s ordinal.
const LUMBRIDGE: usize = leather::LUMBRIDGE as usize;
/// The pulses' classes.
const SOFT_PULSE: &str = "content.global.skill.crafting.armour.SoftCraftPulse";
const HARD_PULSE: &str = "content.global.skill.crafting.armour.HardCraftPulse";
const DRAGON_PULSE: &str = "content.global.skill.crafting.armour.DragonCraftPulse";

/// LeatherCraftInterface, the component plugin of 154.
pub struct LeatherInterface;
impl NativeObject for LeatherInterface {}

/// An amount prompt's script: the player and the prompt.
#[derive(Clone)]
pub struct LeatherScript(pub P, pub Prompt);

/// The running pulses in this world.
#[derive(Default)]
pub struct CraftingLeatherWorld {
    /// The pulses with their player.
    pulses: Vec<(pulses::Handle, usize, CraftPulse)>,
}

fn fail(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}
fn utf16(text: &str) -> Vec<u16> {
    text.encode_utf16().collect()
}
/// The library's failure as the dialogue plugin's.
fn dialogue_error(e: Error) -> d::Error {
    match e {
        Error::Null => d::Error::Null,
        Error::Cast => d::Error::Cast,
        Error::Index => d::Error::Index,
        Error::Binding(text) => d::Error::Binding(text),
    }
}

/// `crafting_leather::Host` over the live world, for one player.
struct Crafter<'a> {
    live: &'a mut Live,
    p: P,
}
impl Crafter<'_> {
    fn node(&self) -> Node {
        Node::Player(self.p.0.clone())
    }
    fn name(&self, id: i32) -> Option<String> {
        self.live.inner.items.for_id(id).read().name.clone()
    }
    fn take(&mut self, id: i32, amount: i32) -> Result<bool> {
        let node = self.node();
        let mut everyday = Everyday(Ctx(self.live));
        let item = everyday.native(id, amount);
        let removed = everyday.remove_from_inventory(&node, &item);
        self.live.inner.drain(&self.p);
        removed.map_err(fail)
    }
}
impl Host for Crafter<'_> {
    fn open_interface(&mut self, id: i32) -> Result<()> {
        crate::world::player_death::Host::open_interface(self.live, &self.p.0, id).map_err(fail)
    }
    fn close_interface(&mut self) -> Result<()> {
        crate::world::player_death::Host::close_interface(self.live, &self.p.0).map_err(fail)
    }
    fn open_chatbox(&mut self, id: i32) -> Result<()> {
        let manager = self.live.inner.canonical(&self.p).player.manager();
        d::Host::open_chatbox(self.live, manager, id).map_err(fail)
    }
    fn close_chatbox(&mut self) -> Result<()> {
        let manager = self.live.inner.canonical(&self.p).player.manager();
        d::Host::close_chatbox(self.live, manager).map_err(fail)
    }
    fn open_dialogue(&mut self, dragon: Option<i32>) -> Result<()> {
        let args: Vec<Arg<Live>> = match dragon {
            None => vec![Arg::Text(utf16("hard"))],
            Some(used) => vec![Arg::Text(utf16("dragon")), Arg::Int(used)],
        };
        let interpreter = self.live.interpreter_of(&self.p);
        let opened = interpreter.open(self.live, leather::DIALOGUE, &args);
        self.live.inner.drain(&self.p);
        opened.map(|_| ()).map_err(fail)
    }
    fn send_dialogue(&mut self, message: &str) -> Result<()> {
        // `sendDialogue(message)`: the one message is one line.
        let interpreter = self.live.interpreter_of(&self.p);
        let sent = interpreter.send_dialogue(self.live, Some(&d::line(&utf16(message))));
        self.live.inner.drain(&self.p);
        sent.map(|_| ()).map_err(fail)
    }
    fn contains(&mut self, id: i32, amount: i32) -> Result<bool> {
        let player = &self.live.inner.canonical(&self.p).player;
        Ok(player.inventory().contains(id, amount))
    }
    fn amount(&mut self, id: i32) -> Result<i32> {
        let item = Everyday(Ctx(self.live)).native(id, 1);
        let player = &self.live.inner.canonical(&self.p).player;
        Ok(player.inventory().amount(Some(&item)))
    }
    fn remove(&mut self, id: i32, amount: i32) -> Result<bool> {
        self.take(id, amount)
    }
    fn add(&mut self, id: i32) -> Result<()> {
        let node = self.node();
        let added = Everyday(Ctx(self.live)).add_to_inventory(&node, id, 1);
        self.live.inner.drain(&self.p);
        added.map(|_| ()).map_err(fail)
    }
    fn remove_item(&mut self, id: i32) -> Result<bool> {
        // ContentAPI removeItem: `player.inventory.remove(Item(id))`.
        self.take(id, 1)
    }
    fn send_item_zoom(&mut self, item: i32, zoom: i32, interface: i32, child: i32) -> Result<()> {
        let inner = &mut self.live.inner;
        let counter = inner.canonical(&self.p).player.manager().packet_count(1);
        let frame =
            updates::interface_object(interface.wrapping_shl(16) | child, item, zoom, counter);
        inner.queue_native(&self.p, frame);
        Ok(())
    }
    fn send_string(&mut self, text: &str, interface: i32, child: i32) -> Result<()> {
        self.live
            .inner
            .text(&self.p, text, interface, child)
            .map_err(fail)
    }
    fn level(&mut self) -> Result<i32> {
        combat_swing::Host::level(self.live, &self.p, leather::CRAFTING).map_err(fail)
    }
    fn item_name(&mut self, id: i32) -> Result<Option<String>> {
        Ok(self.name(id))
    }
    fn product_name(&mut self, id: i32) -> Result<Option<String>> {
        // The Item's name is its definition's from when the enum was
        // initialised; the definitions do not change after boot.
        Ok(self.name(id))
    }
    fn send_message(&mut self, message: &str) -> Result<()> {
        self.live.inner.message(&self.p, message).map_err(fail)
    }
    fn api_send_message(&mut self, message: &str) -> Result<()> {
        self.live.inner.message(&self.p, message).map_err(fail)
    }
    fn send_input(&mut self, prompt: Prompt) -> Result<()> {
        let p = self.p.clone();
        // The interface's and the hard dialogue's prompts are `true`
        // (NUMERIC); the dragon dialogue's is `InputType.AMOUNT`.
        let numeric = !matches!(prompt, Prompt::Dragon(_));
        self.live
            .leather_prompt(
                &p,
                numeric,
                "Enter the amount:",
                LeatherScript(p.clone(), prompt),
            )
            .map_err(fail)
    }
    fn run_pulse(&mut self, pulse: CraftPulse) -> Result<()> {
        let p = self.p.clone();
        self.live.run_leather_pulse(&p, pulse)
    }
    fn submit_individual_pulse(&mut self, pulse: CraftPulse) -> Result<()> {
        // `entity.pulseManager.run(pulse)`.
        let p = self.p.clone();
        self.live.run_leather_pulse(&p, pulse)
    }
    fn add_experience(&mut self, xp: f64) -> Result<()> {
        let added =
            combat_pulse::Host::add_experience(self.live, &self.p, leather::CRAFTING, xp, true);
        self.live.inner.drain(&self.p);
        added.map_err(fail)
    }
    fn thread_charges(&mut self) -> Result<i32> {
        let attributes = self.live.inner.canonical(&self.p).player.attributes();
        attributes
            .integer(leather::THREAD_CHARGES, 5)
            .map_err(|_| Error::Cast)
    }
    fn set_thread_charges(&mut self, charges: i32) -> Result<()> {
        let attributes = self.live.inner.canonical(&self.p).player.attributes();
        attributes.set_value(
            leather::THREAD_CHARGES_SAVED,
            Some(AttributeValue::Int(charges)),
        );
        Ok(())
    }
    fn finish_task(&mut self, kind: i32, level: i32, index: i32) -> Result<()> {
        debug_assert_eq!(kind as usize, LUMBRIDGE);
        let p = self.p.clone();
        let finished = super::super::subclasses::with_diaries(self.live, &p, |h, owner| {
            diary::finish_task(h, owner, owner, Some(LUMBRIDGE), level, index)
        });
        self.live.inner.drain(&self.p);
        finished.map_err(fail)
    }
    fn animate(&mut self, id: i32) -> Result<()> {
        // `Animation.create(id)`.
        self.live
            .entity_visualize(&self.p, Some(Animation::new(id)), None)
            .map_err(fail)
    }
    fn reset_animation(&mut self) -> Result<()> {
        self.live
            .entity_visualize(
                &self.p,
                Some(Animation::with(-1, 0, Some(Priority::High))),
                None,
            )
            .map_err(fail)
    }
}

/// LeatherCraftDialogue: its `type` and its `leather`.
pub struct LeatherPlugin {
    state: Mutex<LeatherDialogue>,
}
impl LeatherPlugin {
    fn new() -> Self {
        Self {
            state: Mutex::new(LeatherDialogue::default()),
        }
    }
    /// The body over the plugin's player, with the instance's state.
    fn with<T>(
        &self,
        host: &mut Live,
        this: &Plugin<Live>,
        body: impl FnOnce(&mut LeatherDialogue, &mut Crafter<'_>) -> Result<T>,
    ) -> d::Result<T> {
        let player: NodeHandle = this.player().ok_or(d::Error::Null)?;
        let p = P(player);
        let mut state = self
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        let mut crafter = Crafter {
            live: host,
            p: p.clone(),
        };
        let result = body(&mut state, &mut crafter);
        host.inner.drain(&p);
        *self.state.lock().unwrap_or_else(PoisonError::into_inner) = state;
        result.map_err(dialogue_error)
    }
}
impl PluginBody<Live> for LeatherPlugin {
    fn class_name(&self) -> &str {
        "LeatherCraftDialogue"
    }
    fn ids(&self, _host: &mut Live, _this: &Plugin<Live>) -> d::Result<Vec<i32>> {
        Ok(vec![leather::DIALOGUE])
    }
    fn new_instance(
        &self,
        host: &mut Live,
        _this: &Plugin<Live>,
        player: Option<NodeHandle>,
    ) -> d::Result<Option<Plugin<Live>>> {
        Plugin::new(host, player, Self::new()).map(Some)
    }
    /// `open(args)`: `(String) args[0]` and, for a type that is not
    /// "hard", `(int) args[1]`.
    fn open(&self, host: &mut Live, this: &Plugin<Live>, args: &[Arg<Live>]) -> d::Result<bool> {
        let kind = match args.first().ok_or(d::Error::Index)? {
            Arg::Text(text) => String::from_utf16_lossy(text),
            _ => return Err(d::Error::Cast),
        };
        let leather = match args.get(1) {
            Some(Arg::Int(leather)) => Some(*leather),
            None => None,
            Some(_) if kind == "hard" => None,
            Some(_) => return Err(d::Error::Cast),
        };
        self.with(host, this, |state, crafter| {
            state.open(crafter, &kind, leather)
        })
    }
    fn handle(
        &self,
        host: &mut Live,
        this: &Plugin<Live>,
        _interface: i32,
        button: i32,
    ) -> d::Result<bool> {
        self.with(host, this, |state, crafter| state.handle(crafter, button))
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

impl Live {
    /// `LeatherCraftInterface.newInstance(null)` (`ComponentDefinition.put(154,
    /// plugin)`), `LeatherCraftPlugin.newInstance(null)` and
    /// `LeatherCraftDialogue.init()`, each if the class scan names it.
    pub fn install_crafting_leather(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.initializable");
        if scanned.contains(&leather::INTERFACE_CLASS) {
            self.inner
                .registry
                .for_id(leather::INTERFACE)
                .write()
                .plugin = Some(ComponentPlugin::new(LeatherInterface));
        }
        if scanned.contains(&leather::PLUGIN_CLASS) {
            let handler = Shared::new(HandlerData {
                name: "LeatherCraftPlugin".into(),
                allowed_nodes: Some(leather::LEATHERS.to_vec()),
                dynamic: false,
                handler: LEATHER_HANDLER,
            });
            self.item_actions
                .use_handlers
                .add_handler(leather::NEEDLE, ITEM_TYPE, &handler);
        }
        if scanned.contains(&leather::DIALOGUE_CLASS) {
            let registry = self.round.talk.registry.clone();
            Plugin::prototype(LeatherPlugin::new())
                .init(self, &registry)
                .map_err(|e| format!("{}: {e:?}", leather::DIALOGUE_CLASS))?;
        }
        Ok(())
    }

    /// `LeatherCraftPlugin.handle(event)`.
    pub fn leather_handle(&mut self, player: &P, event: &Event<Node>) -> Bound<bool> {
        // `event.getBaseItem()` and `event.getUsedItem()`: both are items,
        // the handler is keyed by ITEM_TYPE.
        let (Node::Item(used), Node::Item(base)) = (&event.used, &event.with) else {
            return Err(bind(Error::Null));
        };
        let (used, base) = (used.read().id(), base.read().id());
        let mut host = Crafter {
            live: self,
            p: player.clone(),
        };
        let result = leather::handle(&mut host, base, used);
        self.inner.drain(player);
        result.map_err(bind)
    }

    /// `LeatherCraftInterface.handle`: a button of 154.
    pub fn leather_button(&mut self, player: &P, button: Button) -> Bound<bool> {
        let mut host = Crafter {
            live: self,
            p: player.clone(),
        };
        let result = leather::button(&mut host, button.opcode, button.button);
        self.inner.drain(player);
        result.map_err(bind)
    }

    /// An amount prompt answered.
    pub fn leather_amount(&mut self, script: &LeatherScript, value: &Input) -> Result<()> {
        let p = script.0.clone();
        let mut host = Crafter {
            live: self,
            p: p.clone(),
        };
        let result = leather::input(&mut host, script.1, value);
        self.inner.drain(&p);
        result
    }

    /// `PulseManager.run(pulse)`: the constructor leaves the pulse stopped;
    /// `start()` runs it when its requirements hold.
    fn run_leather_pulse(&mut self, p: &P, mut pulse: CraftPulse) -> Result<()> {
        self.round
            .crafting_leather
            .pulses
            .retain(|(handle, ..)| handle.read().running);
        let class = match pulse.kind {
            Kind::Soft(_) => SOFT_PULSE,
            Kind::Hard => HARD_PULSE,
            Kind::Dragon(_) => DRAGON_PULSE,
        };
        // `Pulse(1, player, node)`: the node is null or the Make-X soft
        // pulse's leather, a loose Item that is always active; the player
        // leaving stops the pulse.
        let handle = Shared::new(pulses::Pulse::new(
            1,
            Some(Shared::new(Vec::new())),
            pulses::Class::Other,
            class.into(),
        ));
        let mut started = Ok(());
        let submitted = self
            .run_content_pulse(p, handle.clone(), |live| {
                let mut host = Crafter { live, p: p.clone() };
                started = pulse.start(&mut host);
                started.is_ok() && pulse.running
            })
            .map_err(fail)?;
        if let Err(error) = started {
            // `start()` threw inside PulseManager.run: nothing is submitted.
            pulses::stop_base(&handle);
            return Err(error);
        }
        if submitted {
            self.walk.stopping_pulses.push(handle.clone());
            let pulses = &mut self.round.crafting_leather.pulses;
            pulses.push((handle, p.node(), pulse));
        }
        Ok(())
    }

    /// A leather pulse by identity: `Some` with whether the runner drops it.
    pub fn crafting_leather_pulse_body(&mut self, pulse: &pulses::Handle) -> Option<Bound<bool>> {
        let pulses = &mut self.round.crafting_leather.pulses;
        let at = pulses.iter().position(|(h, ..)| h.same(pulse))?;
        let (handle, owner, mut task) = pulses.remove(at);
        if !self.inner.players.contains_key(&owner) {
            // The player left: the pulse ends.
            return Some(Ok(true));
        }
        let p = match self.inner.state.retain_node(owner) {
            Ok(h) => P(h),
            Err(e) => return Some(Err(bind(e))),
        };
        let mut host = Crafter { live: self, p };
        match task.pulse(&mut host) {
            Ok(false) => {
                let pulses = &mut self.round.crafting_leather.pulses;
                pulses.push((handle, owner, task));
                Some(Ok(false))
            }
            finished => {
                // `Pulse.update()` stops a finished pulse: `SkillPulse.stop()`
                // resets the animation.
                let stopped = task.stop(&mut host);
                pulses::stop_base(&handle);
                Some(finished.and(stopped).map(|()| true).map_err(bind))
            }
        }
    }

    /// A leather pulse a pulse manager stopped: `SkillPulse.stop()`.
    pub fn crafting_leather_pulse_stopped(&mut self, pulse: &pulses::Handle) -> Option<Bound<()>> {
        let pulses = &mut self.round.crafting_leather.pulses;
        let at = pulses.iter().position(|(h, ..)| h.same(pulse))?;
        let (_, owner, mut task) = pulses.remove(at);
        if !self.inner.players.contains_key(&owner) {
            return Some(Ok(()));
        }
        let p = match self.inner.state.retain_node(owner) {
            Ok(h) => P(h),
            Err(e) => return Some(Err(bind(e))),
        };
        let mut host = Crafter { live: self, p };
        Some(task.stop(&mut host).map_err(bind))
    }
}
