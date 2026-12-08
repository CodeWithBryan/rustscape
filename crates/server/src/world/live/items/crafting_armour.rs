//! Studded armour, snakeskin armour and the needle on leather in the live
//! world (`world::crafting_armour`, whose library has the JVM corpus
//! `fixtures/crafting-armour`; this binding has none): StuddedArmourPlugin
//! in `UseWithHandler.HANDLERS` under leather chaps and the leather body,
//! SnakeSkinPlugin under the snakeskin, StitchCraftPlugin under the needle
//! (after LeatherCraftPlugin, which takes every leather used with the needle
//! first), their ONE_OPTION and FIVE_OPTION skill dialogues
//! (`dialogue_dsl::skill`), and StudArmourPulse and SnakeSkinPulse on the
//! player's pulse manager.
//!
//! Joined: the canonical inventory, the dynamic level, the item
//! definitions' names, messages, plain dialogues, the interface manager,
//! the experience, the thread charges and the leather id in the player's
//! attributes, and the animator. Not joined: a pulse does not watch its
//! item (a loose `Item` node is always active).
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
        crafting_armour::{self as armour, ArmourPulse, Error, Host, Result, SKINS, Studded},
        dialogue::{self as d, NodeHandle},
        dialogue_dsl::skill::{Handler, HandlerBody, SkillDialogue},
        packet_handlers::use_with::{Event, HandlerData, ITEM_TYPE},
    },
};

/// The plugins' handler ids in this world (`UseWithHandler.handle`,
/// super::milking's `use_handler_handle`).
pub const STUDS_HANDLER: usize = 14;
pub const SKIN_HANDLER: usize = 15;
pub const STITCH_HANDLER: usize = 16;
/// YakArmourPlugin's handler id.
pub const YAK_HANDLER: usize = 30;

/// The running pulses in this world.
#[derive(Default)]
pub struct CraftingArmourWorld {
    /// The pulses with their player.
    pulses: Vec<(pulses::Handle, usize, ArmourPulse)>,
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
        Error::Cast => d::Error::Cast,
        Error::Index => d::Error::Index,
        Error::Binding(text) => d::Error::Binding(text),
    }
}

/// `crafting_armour::Host` over the live world, for one player.
struct Crafter<'a> {
    live: &'a mut Live,
    p: P,
}
impl Crafter<'_> {
    fn node(&self) -> Node {
        Node::Player(self.p.0.clone())
    }
    fn take(&mut self, id: i32, amount: i32) -> Result<bool> {
        let node = self.node();
        let mut everyday = Everyday(Ctx(self.live));
        let item = everyday.native(id, amount);
        let removed = everyday.remove_from_inventory(&node, &item);
        self.live.inner.drain(&self.p);
        removed.map_err(fail)
    }
    fn open(&mut self, kind: SkillDialogue, ids: &[i32], body: Body) -> Result<()> {
        let items = ids
            .iter()
            .map(|id| Everyday(Ctx(self.live)).native(*id, 1))
            .collect();
        let handler = Handler::new(self.p.0.clone(), Some(kind), items, body);
        let opened = handler.open(self.live);
        self.live.inner.drain(&self.p);
        opened.map_err(fail)
    }
}
impl Host for Crafter<'_> {
    fn open_studded_dialogue(&mut self, armour: &'static Studded, base: i32) -> Result<()> {
        self.open(
            SkillDialogue::OneOption,
            &[armour.studded],
            Body::Studs(armour, base),
        )
    }
    fn open_skin_dialogue(&mut self, used: Option<i32>) -> Result<()> {
        let products = SKINS.map(|s| s.product);
        self.open(SkillDialogue::FiveOption, &products, Body::Skin(used))
    }
    fn open_yak_dialogue(&mut self, used: Option<i32>) -> Result<()> {
        // `SkillDialogue.TWO_OPTION, LEGS, BODY`.
        self.open(
            SkillDialogue::TwoOption,
            &[armour::YAK_LEGS, armour::YAK_BODY],
            Body::Yak(used),
        )
    }
    fn amount_of(&mut self, id: Option<i32>) -> Result<i32> {
        // `Container.getAmount(null)` is 0.
        match id {
            Some(id) => self.amount(id),
            None => Ok(0),
        }
    }
    fn player_message(&mut self, message: &str) -> Result<()> {
        self.live.inner.message(&self.p, message).map_err(fail)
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
    fn remove_both(&mut self, first: i32, second: i32) -> Result<bool> {
        // `Container.remove(Item...)`: each is removed whether or not the
        // other was.
        let first = self.take(first, 1)?;
        let second = self.take(second, 1)?;
        Ok(first && second)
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
    fn level(&mut self) -> Result<i32> {
        combat_swing::Host::level(self.live, &self.p, armour::CRAFTING).map_err(fail)
    }
    fn item_name(&mut self, id: i32) -> Result<Option<String>> {
        // An Item's name is its definition's from when it was constructed;
        // the definitions do not change after boot.
        Ok(self.live.inner.items.for_id(id).read().name.clone())
    }
    fn send_message(&mut self, message: &str) -> Result<()> {
        self.live.inner.message(&self.p, message).map_err(fail)
    }
    fn api_send_message(&mut self, message: &str) -> Result<()> {
        self.live.inner.message(&self.p, message).map_err(fail)
    }
    fn send_dialogue(&mut self, message: &str) -> Result<()> {
        // `sendDialogue(message)`: the one message is one line.
        let interpreter = self.live.interpreter_of(&self.p);
        let sent = interpreter.send_dialogue(self.live, Some(&d::line(&utf16(message))));
        self.live.inner.drain(&self.p);
        sent.map(|_| ()).map_err(fail)
    }
    fn open_interface(&mut self, id: i32) -> Result<()> {
        crate::world::player_death::Host::open_interface(self.live, &self.p.0, id).map_err(fail)
    }
    fn close_interface(&mut self) -> Result<()> {
        crate::world::player_death::Host::close_interface(self.live, &self.p.0).map_err(fail)
    }
    fn put_leather_id(&mut self, id: i32) -> Result<()> {
        let attributes = self.live.inner.canonical(&self.p).player.attributes();
        attributes.set_value(armour::LEATHER_ID, Some(AttributeValue::Int(id)));
        Ok(())
    }
    fn thread_charges(&mut self) -> Result<i32> {
        let attributes = self.live.inner.canonical(&self.p).player.attributes();
        attributes
            .integer(armour::THREAD_CHARGES, 5)
            .map_err(|_| Error::Cast)
    }
    fn set_thread_charges(&mut self, charges: i32) -> Result<()> {
        let attributes = self.live.inner.canonical(&self.p).player.attributes();
        attributes.set_value(
            armour::THREAD_CHARGES_SAVED,
            Some(AttributeValue::Int(charges)),
        );
        Ok(())
    }
    fn add_experience(&mut self, xp: f64) -> Result<()> {
        let added =
            combat_pulse::Host::add_experience(self.live, &self.p, armour::CRAFTING, xp, true);
        self.live.inner.drain(&self.p);
        added.map_err(fail)
    }
    fn run_pulse(&mut self, pulse: ArmourPulse) -> Result<()> {
        let p = self.p.clone();
        self.live.run_armour_pulse(&p, pulse)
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

/// The two anonymous SkillDialogueHandlers: the studded one with its armour
/// and the event's base item, the snakeskin one with the event's used item.
#[derive(Clone, Copy)]
enum Body {
    Studs(&'static Studded, i32),
    Skin(Option<i32>),
    Yak(Option<i32>),
}
fn crafter<'a>(live: &'a mut Live, player: &NodeHandle) -> d::Result<Crafter<'a>> {
    if !live.inner.players.contains_key(&player.node) {
        return Err(d::Error::Cast);
    }
    Ok(Crafter {
        live,
        p: P(player.clone()),
    })
}
impl HandlerBody<Live> for Body {
    fn create(
        &self,
        host: &mut Live,
        handler: &Handler<Live>,
        amount: i32,
        index: i32,
    ) -> d::Result<()> {
        let mut host = crafter(host, handler.player())?;
        match *self {
            Self::Studs(row, base) => armour::studded_create(&mut host, row, base, amount),
            Self::Skin(used) => armour::skin_create(&mut host, used, amount, index),
            Self::Yak(_) => armour::yak_create(&mut host, amount, index),
        }
        .map_err(dialogue_error)
    }
    fn get_all(&self, host: &mut Live, handler: &Handler<Live>, _index: i32) -> d::Result<i32> {
        let mut host = crafter(host, handler.player())?;
        match self {
            Self::Studs(..) => armour::studded_get_all(&mut host),
            Self::Skin(_) => armour::skin_get_all(&mut host),
            Self::Yak(used) => armour::yak_get_all(&mut host, *used),
        }
        .map_err(dialogue_error)
    }
    fn get_name(
        &self,
        host: &mut Live,
        handler: &Handler<Live>,
        item: &<Live as d::Host>::Item,
    ) -> d::Result<d::Text> {
        match self {
            Self::Studs(..) | Self::Yak(_) => handler.base_get_name(host, item),
            Self::Skin(_) => Ok(d::text(armour::skin_label(item.read().id()))),
        }
    }
}

/// The id of a node that is an item, as `getUsedItem` and `getBaseItem`
/// answer it.
fn item_id(node: &Node) -> Option<i32> {
    match node {
        Node::Item(item) => Some(item.read().id()),
        _ => None,
    }
}

impl Live {
    /// `StuddedArmourPlugin.newInstance(null)`, `SnakeSkinPlugin.newInstance
    /// (null)` and `StitchCraftPlugin.newInstance(null)`, each if the class
    /// scan names it.
    pub fn install_crafting_armour(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.initializable");
        let plugins: [(&str, &str, i32, usize, Vec<i32>); 3] = [
            (
                armour::STUDDED_CLASS,
                "StuddedArmourPlugin",
                armour::STUDS,
                STUDS_HANDLER,
                armour::STUDDED.iter().map(|s| s.item).collect(),
            ),
            (
                armour::SNAKESKIN_CLASS,
                "SnakeSkinPlugin",
                armour::NEEDLE,
                SKIN_HANDLER,
                vec![armour::SNAKESKIN],
            ),
            (
                armour::STITCH_CLASS,
                "StitchCraftPlugin",
                armour::LEATHER,
                STITCH_HANDLER,
                vec![armour::NEEDLE],
            ),
        ];
        for (class, name, allowed, id, keys) in plugins {
            if !scanned.contains(&class) {
                continue;
            }
            let handler = Shared::new(HandlerData {
                name: name.into(),
                allowed_nodes: Some(vec![allowed]),
                dynamic: false,
                handler: id,
            });
            for key in keys {
                self.item_actions
                    .use_handlers
                    .add_handler(key, ITEM_TYPE, &handler);
            }
        }
        // NeitiznotZone.newInstance: `ClassScanner.definePlugins(..., new
        // YakArmourPlugin(), new YakArmourPlugin())`, two instances, each
        // `addHandler(10820, ITEM_TYPE, this)` (the zone itself is not
        // ported).
        if scanned.contains(&armour::YAK_DEFINED_BY) {
            for _ in 0..2 {
                let handler = Shared::new(HandlerData {
                    name: "YakArmourPlugin".into(),
                    allowed_nodes: Some(vec![armour::NEEDLE]),
                    dynamic: false,
                    handler: YAK_HANDLER,
                });
                self.item_actions.use_handlers.add_handler(
                    armour::CURED_YAK_HIDE,
                    ITEM_TYPE,
                    &handler,
                );
            }
        }
        Ok(())
    }

    /// The three plugins' `handle(event)`.
    pub fn crafting_armour_handle(
        &mut self,
        handler: usize,
        player: &P,
        event: &Event<Node>,
    ) -> Bound<bool> {
        let (used, base) = (item_id(&event.used), item_id(&event.with));
        let mut host = Crafter {
            live: self,
            p: player.clone(),
        };
        let result = match handler {
            STUDS_HANDLER => armour::studded_handle(&mut host, base),
            SKIN_HANDLER => armour::skin_handle(&mut host, used),
            YAK_HANDLER => armour::yak_handle(&mut host, used),
            _ => armour::stitch_handle(&mut host, used),
        };
        self.inner.drain(player);
        result.map_err(bind)
    }

    /// `PulseManager.run(pulse)`: the constructor leaves the pulse stopped;
    /// `start()` runs it when its requirements hold.
    fn run_armour_pulse(&mut self, p: &P, mut pulse: ArmourPulse) -> Result<()> {
        self.round
            .crafting_armour
            .pulses
            .retain(|(handle, ..)| handle.read().running);
        // `Pulse(1, player, node)`: the node is the event's item, which is
        // not watched (the module comment); the player leaving stops the
        // pulse.
        let handle = Shared::new(pulses::Pulse::new(
            1,
            Some(Shared::new(Vec::new())),
            pulses::Class::Other,
            pulse.class().into(),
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
            let pulses = &mut self.round.crafting_armour.pulses;
            pulses.push((handle, p.node(), pulse));
        }
        Ok(())
    }

    /// An armour pulse by identity: `Some` with whether the runner drops it.
    pub fn crafting_armour_pulse_body(&mut self, pulse: &pulses::Handle) -> Option<Bound<bool>> {
        let pulses = &mut self.round.crafting_armour.pulses;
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
                let pulses = &mut self.round.crafting_armour.pulses;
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

    /// An armour pulse a pulse manager stopped: `SkillPulse.stop()`.
    pub fn crafting_armour_pulse_stopped(&mut self, pulse: &pulses::Handle) -> Option<Bound<()>> {
        let pulses = &mut self.round.crafting_armour.pulses;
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
