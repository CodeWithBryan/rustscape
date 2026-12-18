//! Summoning familiars and pets in the live world: the familiar framework
//! (`world::familiars`, replayed against the familiars oracle) with the live
//! world as its `familiars::Host`, and the content around it that a first
//! playable slice needs. This binding has no JVM corpus of its own.
//!
//! - One `FamiliarManager` per player ([`FamiliarWorld::managers`]), made
//!   when first asked for over the profile's persisted `PetStore`, so the
//!   pet details the manager changes are what the save writes.
//! - `FamiliarManager.FAMILIARS` is one [`Registry`] for the world. At boot
//!   the eighteen familiar classes of `world::summoning::specials` (eleven
//!   combat, seven skilling) are constructed and registered with
//!   `Familiar.newInstance` in the class scan's order. Their `construct`,
//!   `getIds`, `specialMove`, a forager's `getRandom`, the ibis's
//!   `produceItem` and the `visualizeSpecialMove` overrides
//!   ([`specials`]), and the base `getText`, `configureFamiliar`,
//!   `handleFamiliarTick` and `adjustPlayerBattle` are answered natively
//!   ([`Class`]). Every other familiar class is refused by name;
//!   `SummoningScroll.forPouch` is `world::summoning::data`.
//! - The familiar combat rules (`isAttackable`, `continueAttack`, the swing
//!   handler, assisting the owner) and the hit pulse are joined to the live
//!   combat ([`specials`]).
//! - A familiar's NPC is a base NPC made at runtime (`new NPC(id, null)`,
//!   [`Live::npc_new`]); it is never an `AbstractNPC` and stays out of
//!   `npc_classes`. Its `NPC.tick()` runs `Familiar.handleTickActions()` in
//!   place of `NPC.handleTickActions()` ([`Live::familiar_npc_tick`]).
//! - `startFollowing()`'s `MovementPulse(this, owner, Pathfinder.DUMB)` is a
//!   canonical movement on the familiar's pulse manager whose `pulse()`
//!   answers false (`Walk::familiar_follows`).
//! - `SummoningPouch.get` is the generated table [`pouches`]
//!   (tools/port_summoning_pouches.py).
//! - `SummonFamiliarPlugin` ("summon" on the item definitions), the pets'
//!   "drop" through DropListener's `summon` service, `FamiliarNPCOptionPlugin`
//!   ("pick-up", "interact-with", "interact", "store", "withdraw" on the NPC
//!   definitions) and `SummoningTabListener` (`on(662)`) are installed.
//! - The beast of burden interface: `BurdenBeast.openInterface` (671 with
//!   [`BurdenClose`], the 665 tab, the keyed `generateItems`) and
//!   `BurdenInterfacePlugin` ([`BurdenPlugin`], `world::summoning::burden`,
//!   replayed by the summoning corpus) with its X prompt ([`BurdenScript`]).
//! - `FamiliarManager.parse` runs right after the save file's load (the save
//!   parser cannot reach the world: [`FamiliarWorld::pending`]), and
//!   `PlayerSaver.saveFamiliarManager`'s current familiar is read off the
//!   manager before each save.
//!
//! The familiar dialogues ("interact", "interact-with" and the tab's
//! "Dismiss") are [`dialogues`]; an id no class registers opens nothing.
//! The incubator is separate (obelisks and pouch creation are
//! `world::summoning`, super::items::summoning; pet feeding and
//! `FamiliarItemOptionPlugin` are [`pets`]).
pub mod compost;
pub mod dialogues;
pub mod handlers;
pub mod pets;
pub mod pouches;
pub mod specials;

use super::{P, combat::Attr, host::Live};
use crate::player::save::ActiveFamiliar;
use crate::world::summoning::burden as sb;
use crate::world::summoning::specials as sp;
use crate::{
    definitions::{item::Shared, option_handler},
    inventory::{
        self,
        container::{Container as NativeContainer, ContainerType, Event, SortType},
        container_listener::{Handle as ListenerHandle, NativeListener},
        item::{Handle as ItemHandle, Item as NativeItem},
    },
    world::{
        combat_swing::{BattleState, CombatStyle},
        doors::Location,
        familiars::{
            self as fm, Error, Familiar, FamiliarSpecial, Item, Loc, LogLevel, Manager, NodeKind,
            Origin, Pouch, Pulse, Registry, Result, Scroll, Shape, Spec, burden,
        },
        interaction::{Approach, ApproachKind, OptionData, OptionHandle},
        player_walk::{Node, NodeHandle},
    },
};
use rs09_game_core::{direction::Direction, java_json::Json};
use rs09_protocol::game::updates::{self, WireItem};
use std::collections::BTreeMap;

fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}
fn refuse<T>(what: &str) -> Result<T> {
    Err(Error::Binding(format!(
        "not ported in the live world: {what}"
    )))
}

/// The class scan names of the classes installed here.
pub const SUMMON_PLUGIN: &str = "content.global.skill.summoning.familiar.SummonFamiliarPlugin";
pub const NPC_PLUGIN: &str = "content.global.skill.summoning.familiar.FamiliarNPCOptionPlugin";
pub const TAB_LISTENER: &str = "SummoningTabListener";
/// WolfWhistle.java's index in the quest repository
/// (`super(Quests.WOLF_WHISTLE, 146, 145, 1)`).
pub const WOLF_WHISTLE: i32 = 146;
/// The summoning tab (`SummoningTabListener`'s `on(662)`).
pub const SUMMONING_TAB: i32 = 662;
/// The options FamiliarNPCOptionPlugin puts on `NPCDefinition`.
pub const NPC_OPTIONS: [&str; 5] = ["pick-up", "interact-with", "interact", "store", "withdraw"];

/// The content class of a familiar object.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    /// A familiar class of `world::summoning::specials` (the combat ones:
    /// `SpiritWolfNPC`, `ThornySnailNPC`, `ArcticBearNPC`,
    /// `SpiritJellyNPC`, `SpiritLarupiaNPC`, the six minotaurs; the skilling
    /// ones: `AlbinoRatNPC`, `GraniteCrabNPC`, `GraniteLobsterNPC`,
    /// `IbisNPC`, `MagpieNPC`, `EvilTurnipNPC`, `SpiritKyattNPC`).
    Content(sp::Class),
    /// `Pet` (no content class).
    Pet,
}
impl Class {
    fn name(self) -> &'static str {
        match self {
            Self::Content(class) => class.name(),
            Self::Pet => "content.global.skill.summoning.pet.Pet",
        }
    }
}

/// `MinotaurFamiliarNPC`, whose `newInstance` defines its six classes.
pub const MINOTAURS: &str = "content.global.skill.summoning.familiar.MinotaurFamiliarNPC";
/// `CockatriceFamiliarNPC`, whose `newInstance` defines its seven classes.
pub const COCKATRICES: &str = "content.global.skill.summoning.familiar.CockatriceFamiliarNPC";
/// VoidFamiliarNPC: its newInstance defines the four void familiar classes.
pub const VOIDS: &str = "content.global.skill.summoning.familiar.VoidFamiliarNPC";

/// A container the framework names: the player's inventory, or a beast of
/// burden's own `new Container(size)`.
#[derive(Clone)]
pub enum Store {
    Inventory(P),
    Burden(NativeContainer),
}
impl PartialEq for Store {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Inventory(a), Self::Inventory(b)) => a.node() == b.node(),
            (Self::Burden(a), Self::Burden(b)) => a.same(b),
            _ => false,
        }
    }
}
impl std::fmt::Debug for Store {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Inventory(p) => write!(f, "Inventory({p:?})"),
            Self::Burden(c) => write!(f, "Burden({})", c.identity()),
        }
    }
}

/// `BurdenContainerListener(owner)`.
pub struct BurdenListener {
    owner: Option<NodeHandle>,
}
impl NativeListener for BurdenListener {
    fn retained_nodes(&self) -> Vec<NodeHandle> {
        self.owner.clone().into_iter().collect()
    }
}

/// SummonFamiliarPlugin's and FamiliarNPCOptionPlugin's objects.
#[derive(Clone, Copy, Debug)]
/// BurdenInterfacePlugin, the component plugin of 665 and 671.
pub struct BurdenPlugin;
impl crate::world::component_objects::NativeObject for BurdenPlugin {}

/// The Store-X / Withdraw-X prompt's script: the player and what the
/// handler captured.
#[derive(Clone)]
pub struct BurdenScript(pub P, pub sb::Prompt<Item>);

fn scanned_burden() -> bool {
    crate::startup::scan::section("scan.initializable").contains(&sb::CLASS)
}

fn burden_error(e: Error) -> sb::Error {
    match e {
        Error::Null => sb::Error::Null,
        Error::Cast => sb::Error::Cast,
        other => sb::Error::Binding(format!("{other:?}")),
    }
}

/// `world::summoning::burden::Host` over the live world, for one player:
/// the player's familiar manager and BurdenBeast's own `transfer` and
/// `withdrawAll` (`world::familiars`).
struct Burdener<'a> {
    live: &'a mut Live,
    p: P,
}
impl Burdener<'_> {
    fn familiar(&mut self) -> Result<Familiar<Live>> {
        let manager = self.live.familiar_manager(&self.p)?;
        manager.familiar().ok_or(Error::Null)
    }
    fn store(&mut self, withdraw: bool) -> Result<Store> {
        if withdraw {
            self.familiar()?.container()
        } else {
            Ok(Store::Inventory(self.p.clone()))
        }
    }
}
impl sb::Host for Burdener<'_> {
    type Item = Item;
    fn has_familiar(&mut self) -> sb::Result<bool> {
        let manager = self.live.familiar_manager(&self.p).map_err(burden_error)?;
        Ok(manager.has_familiar())
    }
    fn is_burden_beast(&mut self) -> sb::Result<bool> {
        Ok(self.familiar().map_err(burden_error)?.is_burden_beast())
    }
    fn capacity(&mut self, withdraw: bool) -> sb::Result<i32> {
        let store = self.store(withdraw).map_err(burden_error)?;
        fm::Host::capacity(self.live, &store).map_err(burden_error)
    }
    fn get(&mut self, withdraw: bool, slot: i32) -> sb::Result<Option<Item>> {
        let store = self.store(withdraw).map_err(burden_error)?;
        fm::Host::get(self.live, &store, slot).map_err(burden_error)
    }
    fn amount(&mut self, withdraw: bool, item: Option<&Item>) -> sb::Result<i32> {
        let Some(item) = item else { return Ok(0) };
        let store = self.store(withdraw).map_err(burden_error)?;
        fm::Host::get_amount(self.live, &store, item).map_err(burden_error)
    }
    fn transfer(&mut self, item: Option<Item>, amount: i32, withdraw: bool) -> sb::Result<()> {
        let familiar = self.familiar().map_err(burden_error)?;
        familiar
            .transfer(self.live, item, amount, withdraw)
            .map_err(burden_error)
    }
    fn withdraw_all(&mut self) -> sb::Result<()> {
        let familiar = self.familiar().map_err(burden_error)?;
        familiar.withdraw_all(self.live).map_err(burden_error)
    }
    fn examine(&mut self, item: &Item) -> sb::Result<Option<String>> {
        Ok(self.live.inner.items.for_id(item.id).read().examine.clone())
    }
    fn send_message(&mut self, message: &str) -> sb::Result<()> {
        fm::Host::packet_message(self.live, &self.p, message).map_err(burden_error)
    }
    fn send_input(&mut self, prompt: sb::Prompt<Item>) -> sb::Result<()> {
        let p = self.p.clone();
        self.live
            .burden_prompt(&p, "Enter the amount:", BurdenScript(p.clone(), prompt))
            .map_err(|e| sb::Error::Binding(format!("{e:?}")))
    }
}

impl Live {
    /// `BurdenInterfacePlugin.handle`: a button of 665 or 671.
    pub fn burden_button(
        &mut self,
        p: &P,
        component: i32,
        opcode: i32,
        button: i32,
        slot: i32,
    ) -> sb::Result<bool> {
        let mut host = Burdener {
            live: self,
            p: p.clone(),
        };
        let result = sb::handle(&mut host, component, opcode, button, slot);
        self.inner.drain(p);
        result
    }
    /// The Store-X / Withdraw-X prompt answered.
    pub fn burden_amount(&mut self, script: &BurdenScript, value: &sb::Input) -> sb::Result<()> {
        let p = script.0.clone();
        let mut host = Burdener {
            live: self,
            p: p.clone(),
        };
        let result = sb::input(&mut host, script.1.clone(), value);
        self.inner.drain(&p);
        result
    }
}

/// The close event `BurdenBeast.openInterface` sets on 671:
/// `closeSingleTab()`, then true (`Inner::close_event`).
pub struct BurdenClose;
impl crate::world::component_objects::NativeObject for BurdenClose {}

pub struct SummonPlugin;
impl option_handler::NativeOptionHandler for SummonPlugin {}
#[derive(Clone, Copy, Debug)]
pub struct NpcPlugin;
impl option_handler::NativeOptionHandler for NpcPlugin {}

/// SummoningTabListener's `on(662)` lambda.
pub struct TabButtons;
impl crate::world::component_objects::NativeObject for TabButtons {}

/// The live world's familiar state.
#[derive(Default)]
pub struct FamiliarWorld {
    /// `player.getFamiliarManager()` of each player.
    pub managers: BTreeMap<Node, Manager<Live>>,
    /// `FamiliarManager.FAMILIARS`.
    pub registry: Registry<Live>,
    /// The `familiarManager` object of a save file loaded but not parsed yet.
    pub pending: BTreeMap<Node, Json>,
    /// The two plugin objects, made at boot.
    pub summon_plugin: Option<option_handler::Handle>,
    pub npc_plugin: Option<option_handler::Handle>,
    /// The classes `install_familiars` registered, in order.
    pub registered: Vec<&'static str>,
    /// Each familiar NPC's owner (filled at `NPC.init`, emptied at
    /// `NPC.clear`): `node instanceof Familiar` without a scan.
    pub npcs: BTreeMap<Node, Node>,
    /// The familiar a player's save names whose class is not installed
    /// here: written back unchanged by every save while the player has no
    /// familiar, so the save does not lose it.
    pub held: BTreeMap<Node, ActiveFamiliar>,
    /// The ground items a familiar pulse reads later (the firemake
    /// handlers' log), by token; forgotten when destroyed.
    pub kept_grounds: BTreeMap<usize, crate::world::ground_item::Handle>,
    pub next_kept_ground: usize,
    /// The familiar dialogues' world pulses (the kitten's chase, the
    /// remote viewer's view and reset): the player, the tick due and the
    /// body (`dialogues::Pending`, `Live::familiar_dialogue_pulses`).
    pub dialogue_pulses: Vec<(P, i32, dialogues::Pending)>,
}

/// A copy of a saved familiar (`ActiveFamiliar` has no `Clone`).
fn copy_active(active: &ActiveFamiliar) -> ActiveFamiliar {
    match active {
        ActiveFamiliar::None => ActiveFamiliar::None,
        ActiveFamiliar::Pet { item_id } => ActiveFamiliar::Pet { item_id: *item_id },
        ActiveFamiliar::Familiar {
            original_id,
            ticks,
            special_points,
            burden,
            lifepoints,
        } => ActiveFamiliar::Familiar {
            original_id: *original_id,
            ticks: *ticks,
            special_points: *special_points,
            burden: burden.clone(),
            lifepoints: *lifepoints,
        },
    }
}

/// A saved number: JSON-simple's text, or the one int the saver writes.
fn saved_int(value: Option<&Json>) -> Option<i32> {
    match value? {
        Json::Int(v) => i32::try_from(*v).ok(),
        Json::Text(t) => t.parse().ok(),
        _ => None,
    }
}

/// `familiar.getContainer()`'s listener context: BurdenContainerListener's
/// packets; any other listener on a beast of burden's container is refused.
pub struct BurdenCtx<'a> {
    live: &'a mut Live,
}
impl BurdenCtx<'_> {
    fn owner(listener: &ListenerHandle) -> inventory::Result<P> {
        let receiver = listener.value::<BurdenListener>().ok_or_else(|| {
            inventory::Error::Binding("a listener other than BurdenContainerListener".into())
        })?;
        receiver.owner.clone().map(P).ok_or(inventory::Error::Null)
    }
}
impl inventory::container::Context for BurdenCtx<'_> {
    fn update(
        &mut self,
        listener: ListenerHandle,
        _: &mut NativeContainer,
        event: Event,
        _: &crate::definitions::item::Registry,
    ) -> inventory::Result<()> {
        let owner = Self::owner(&listener)?;
        let items = event_items(&event);
        let slots: Vec<i32> = event.read().slots().into_iter().map(|s| s as i32).collect();
        burden::listener_update(self.live, &owner, &items, &slots)
            .map_err(|e| inventory::Error::Binding(format!("{e:?}")))
    }
    fn refresh(
        &mut self,
        listener: ListenerHandle,
        container: &mut NativeContainer,
        _: &crate::definitions::item::Registry,
    ) -> inventory::Result<()> {
        let owner = Self::owner(&listener)?;
        burden::listener_refresh(self.live, &owner, &Store::Burden(container.clone()))
            .map_err(|e| inventory::Error::Binding(format!("{e:?}")))
    }
    fn ground(
        &mut self,
        _: &mut NativeContainer,
        _: Option<ItemHandle>,
        _: &crate::definitions::item::Registry,
    ) -> inventory::Result<()> {
        Err(inventory::Error::Binding(
            "a ground drop from a beast of burden's container".into(),
        ))
    }
}

/// A native item as the framework's `Item` value, with its slot.
fn item_of(handle: &ItemHandle, slot: i32) -> Item {
    let item = handle.read();
    Item {
        id: item.id(),
        amount: item.amount(),
        slot,
    }
}
/// The event's items as the packet reads them (`NULL_ITEM`, id 0 amount 0,
/// writes as an empty slot).
fn event_items(event: &Event) -> Vec<Option<Item>> {
    let items = event.read().items.clone();
    let items = items.read();
    items
        .iter()
        .enumerate()
        .map(|(slot, item)| {
            item.as_ref()
                .map(|h| item_of(h, slot as i32))
                .filter(|i| !(i.id == 0 && i.amount == 0))
        })
        .collect()
}
fn wire(item: &Option<Item>) -> Option<WireItem> {
    item.map(|i| WireItem {
        id: i.id,
        amount: i.amount,
    })
}

/// `new <Class>(owner, id)`: the super constructor the class calls, then
/// the boosts its constructor adds; the `isPoisonImmune` and
/// `getCombatStyle` overrides are set on the object.
fn construct_class(
    host: &mut Live,
    class: Class,
    owner: Option<P>,
    id: i32,
) -> Result<Familiar<Live>> {
    let Class::Content(content) = class else {
        return Err(Error::Binding("Pet has no construct(owner, id)".into()));
    };
    let c = content.construction();
    let spec = Spec {
        attack_style: c.attack_style,
        ..Spec::new(id, c.ticks, c.pouch_id, c.special_cost)
    };
    let shape = match (&c.forager, c.burden) {
        (Some(items), _) => Shape::Forager {
            items: items
                .iter()
                .map(|&(id, amount)| Item::new(id, amount))
                .collect(),
        },
        (None, Some(container_size)) => Shape::Burden { container_size },
        (None, None) => Shape::Plain,
    };
    // SpiritWolfNPC's constructor: `cutscene = owner.getAttribute("in-cutscene",
    // null)`, which its init, startFollowing, call, getSpawnLocation and
    // specialMove read (super::activities keeps it by the familiar's NPC).
    let cutscene = match (&owner, content) {
        (Some(o), sp::Class::SpiritWolf) => host.in_cutscene_of(o),
        _ => None,
    };
    let familiar = Familiar::new(host, class, owner, spec, shape)?;
    if let Some(cutscene) = cutscene {
        host.round
            .activities
            .wolves
            .insert(familiar.npc().node(), cutscene);
    }
    for (skill_id, bonus) in c.boosts {
        familiar.add_boost(fm::SkillBonus {
            skill: skill_id,
            bonus,
        });
    }
    if c.poison_immune {
        familiar.set_poison_immune();
    }
    if c.style == sp::Style::Melee {
        familiar.set_combat_style(CombatStyle::Melee);
    }
    // The class's own field initializers (the spider's eggDelay).
    let mut special = specials::SpecialHost {
        live: host,
        familiar: Some(familiar.clone()),
        removed: None,
        handler: None,
    };
    sp::constructed(&mut special, content).map_err(specials::to_framework)?;
    // The constructor's setCombatHandler (the dreadfowl's and the titans').
    if let Some(handler) = handlers::combat_handler(host, content)? {
        familiar.set_combat_handler(Some(handler));
    }
    Ok(familiar)
}

/// The familiar's MovementPulse arrived: `pulse()` answers false.
pub fn is_familiar_follow(follows: &[(OptionHandle, Node)], option: &OptionHandle) -> bool {
    follows.iter().any(|(o, _)| o.same(option))
}

impl Live {
    pub(in crate::world::live) fn item_handle(&self, item: &Item) -> ItemHandle {
        // `new Item(id, amount)`: the default charge.
        Shared::new(NativeItem::new(
            item.id,
            item.amount,
            1000,
            &self.inner.items,
        ))
    }
    /// An operation on a player's equipment through its canonical listeners.
    fn on_equipment<T>(
        &mut self,
        p: &P,
        f: impl FnOnce(
            &mut NativeContainer,
            &crate::definitions::item::Registry,
            &mut crate::inventory::player_binding::Context<
                '_,
                '_,
                crate::player::owned::Services<'_>,
            >,
        ) -> inventory::Result<T>,
    ) -> Result<T> {
        if !self.inner.players.contains_key(&p.node()) {
            return Err(Error::Null);
        }
        let canonical = self.inner.canonical(p).player.clone();
        let mut target = canonical.equipment();
        let inner = &mut self.inner;
        let result = canonical
            .apply(
                &mut inner.state,
                &mut inner.frames,
                super::now_millis,
                |_, defs, ctx| f(&mut target, defs, ctx),
            )
            .map_err(bind);
        inner.drain(p);
        result
    }
    /// An operation on a player's bank (`player.getBank()`, the bank in
    /// use) through its canonical listeners.
    pub(in crate::world::live) fn on_bank<T>(
        &mut self,
        p: &P,
        f: impl FnOnce(
            &mut NativeContainer,
            &crate::definitions::item::Registry,
            &mut crate::inventory::player_binding::Context<
                '_,
                '_,
                crate::player::owned::Services<'_>,
            >,
        ) -> inventory::Result<T>,
    ) -> Result<T> {
        if !self.inner.players.contains_key(&p.node()) {
            return Err(Error::Null);
        }
        let canonical = self.inner.canonical(p).player.clone();
        let mut target = canonical.bank().container();
        let inner = &mut self.inner;
        let result = canonical
            .apply(
                &mut inner.state,
                &mut inner.frames,
                super::now_millis,
                |_, defs, ctx| f(&mut target, defs, ctx),
            )
            .map_err(bind);
        inner.drain(p);
        result
    }
    /// An operation on a player's inventory through its canonical listeners.
    fn on_inventory<T>(
        &mut self,
        p: &P,
        f: impl FnOnce(
            &mut NativeContainer,
            &crate::definitions::item::Registry,
            &mut crate::inventory::player_binding::Context<
                '_,
                '_,
                crate::player::owned::Services<'_>,
            >,
        ) -> inventory::Result<T>,
    ) -> Result<T> {
        if !self.inner.players.contains_key(&p.node()) {
            return Err(Error::Null);
        }
        let canonical = self.inner.canonical(p).player.clone();
        let mut target = canonical.inventory();
        let inner = &mut self.inner;
        let result = canonical
            .apply(
                &mut inner.state,
                &mut inner.frames,
                super::now_millis,
                |_, defs, ctx| f(&mut target, defs, ctx),
            )
            .map_err(bind);
        inner.drain(p);
        result
    }
    /// An operation on a beast of burden's container.
    fn on_burden<T>(
        &mut self,
        container: &NativeContainer,
        f: impl FnOnce(
            &mut NativeContainer,
            &crate::definitions::item::Registry,
            &mut BurdenCtx<'_>,
        ) -> inventory::Result<T>,
    ) -> Result<T> {
        let defs = self.inner.items.clone();
        let mut target = container.clone();
        let result = f(&mut target, &defs, &mut BurdenCtx { live: self }).map_err(bind);
        self.drain_all();
        result
    }
    fn on_store<T>(
        &mut self,
        store: &Store,
        f: impl FnOnce(&mut NativeContainer) -> T,
    ) -> Result<T> {
        match store {
            Store::Inventory(p) => {
                if !self.inner.players.contains_key(&p.node()) {
                    return Err(Error::Null);
                }
                let mut c = self.inner.canonical(p).player.inventory();
                Ok(f(&mut c))
            }
            Store::Burden(c) => Ok(f(&mut c.clone())),
        }
    }

    /// `player.getFamiliarManager()`: made when first asked for, over the
    /// profile's persisted pet details.
    pub fn familiar_manager(&mut self, p: &P) -> Result<Manager<Live>> {
        if let Some(manager) = self.inner.familiars.managers.get(&p.node()) {
            return Ok(manager.clone());
        }
        if !self.inner.players.contains_key(&p.node()) {
            return Err(Error::Null);
        }
        let pets = self
            .inner
            .with_profile(p, |profile| profile.persisted.familiars.pets.clone())
            .map_err(bind)?;
        let manager = Manager::new(p.clone(), pets);
        self.inner
            .familiars
            .managers
            .insert(p.node(), manager.clone());
        Ok(manager)
    }
    /// `player.getFamiliarManager().hasFamiliar()` without making a manager.
    pub fn has_familiar_of(&self, node: Node) -> bool {
        self.inner
            .familiars
            .managers
            .get(&node)
            .is_some_and(|m| m.has_familiar())
    }
    /// The current familiar of a player, if any.
    pub fn familiar_of_player(&self, node: Node) -> Option<Familiar<Live>> {
        self.inner
            .familiars
            .managers
            .get(&node)
            .and_then(|m| m.familiar())
    }
    /// The familiar object whose NPC this is (`node instanceof Familiar`):
    /// the current familiar of a player's manager.
    pub fn familiar_of_npc(&self, node: Node) -> Option<Familiar<Live>> {
        let owner = self.inner.familiars.npcs.get(&node)?;
        self.inner
            .familiars
            .managers
            .get(owner)
            .and_then(|m| m.familiar())
            .filter(|f| f.npc().node() == node)
    }

    /// A familiar class's `onAttack(entity)` override, after `Entity`'s
    /// empty body.
    pub fn familiar_on_attack(&mut self, familiar: &Familiar<Live>) -> Result<()> {
        let Class::Content(class) = familiar.class() else {
            return Ok(());
        };
        let mut host = specials::SpecialHost {
            live: self,
            familiar: Some(familiar.clone()),
            removed: None,
            handler: None,
        };
        sp::on_attack(&mut host, class).map_err(specials::to_framework)
    }

    /// The familiar classes, SummonFamiliarPlugin, FamiliarNPCOptionPlugin
    /// and SummoningTabListener, each when the class scan names it.
    pub fn install_familiars(&mut self) -> std::result::Result<(), String> {
        // In the class scan's order of the pinned build (the section's
        // order): the familiar classes of `world::summoning::specials`
        // (MinotaurFamiliarNPC's newInstance defines its six classes in
        // order), FamiliarNPCOptionPlugin and SummonFamiliarPlugin.
        let installed = |name: &str| -> Option<(Vec<Class>, &'static str)> {
            match name {
                SUMMON_PLUGIN => Some((Vec::new(), SUMMON_PLUGIN)),
                NPC_PLUGIN => Some((Vec::new(), NPC_PLUGIN)),
                MINOTAURS | COCKATRICES | VOIDS => {
                    // newInstance defines its classes in order (ALL keeps
                    // them in that order).
                    let defined: Vec<Class> = sp::Class::ALL
                        .into_iter()
                        .filter(|c| c.definer() == Some(name))
                        .map(Class::Content)
                        .collect();
                    let name = match name {
                        MINOTAURS => MINOTAURS,
                        COCKATRICES => COCKATRICES,
                        _ => VOIDS,
                    };
                    Some((defined, name))
                }
                _ => sp::Class::ALL
                    .into_iter()
                    .find(|c| c.definer().is_none() && c.name() == name)
                    .map(|c| (vec![Class::Content(c)], c.name())),
            }
        };
        let scanned = crate::startup::scan::section("scan.initializable");
        for (classes, name) in scanned.into_iter().filter_map(installed) {
            match name {
                _ if !classes.is_empty() => {
                    for class in classes {
                        // `new XNPC()`, then Familiar.newInstance(null).
                        let Class::Content(content) = class else {
                            continue;
                        };
                        let prototype = construct_class(self, class, None, content.prototype_id())
                            .map_err(|e| format!("{name}: {e:?}"))?;
                        let registry = self.inner.familiars.registry.clone();
                        registry
                            .new_instance(self, &prototype)
                            .map_err(|e| format!("{name}: {e:?}"))?;
                    }
                }
                SUMMON_PLUGIN => {
                    // ItemDefinition.setOptionHandler("summon", this).
                    let plugin = option_handler::Handler::new(SUMMON_PLUGIN, SummonPlugin);
                    option_handler::set_option_handler(
                        &self.walk.ground.options.defaults(),
                        Some("summon".into()),
                        Some(plugin.clone()),
                    );
                    self.inner.familiars.summon_plugin = Some(plugin);
                }
                _ => {
                    // NPCDefinition.setOptionHandler for the five options.
                    let plugin = option_handler::Handler::new(NPC_PLUGIN, NpcPlugin);
                    for option in NPC_OPTIONS {
                        self.walk
                            .npc_option_handlers
                            .insert(option.to_owned(), plugin.clone());
                    }
                    self.inner.familiars.npc_plugin = Some(plugin);
                }
            }
            self.inner.familiars.registered.push(name);
        }
        // BurdenInterfacePlugin.newInstance: ComponentDefinition.put(665)
        // and put(671).
        if scanned_burden() {
            for id in [sb::STORE_INTERFACE, sb::WITHDRAW_INTERFACE] {
                self.inner.registry.for_id(id).write().plugin =
                    Some(crate::world::component_objects::Plugin::new(BurdenPlugin));
            }
            self.inner.familiars.registered.push(sb::CLASS);
        }
        // SummoningTabListener: a Kotlin InterfaceListener.
        if crate::startup::scan::section("scan.contentInterfaces").contains(&TAB_LISTENER) {
            use crate::world::interface_listeners::Callback;
            self.listeners
                .clone()
                .add(SUMMONING_TAB, None, Callback::button(TabButtons))
                .map_err(|e| format!("{TAB_LISTENER}: {e:?}"))?;
            self.inner.familiars.registered.push(TAB_LISTENER);
        }
        Ok(())
    }

    /// SummonFamiliarPlugin.handle(player, item, "summon").
    pub fn summon_option(&mut self, p: &P, item: Item) -> Result<bool> {
        // QuestRepository.isComplete(WOLF_WHISTLE): the stage the save holds.
        let complete = self.wolf_whistle_stage(p)? >= 100;
        // `getAttribute("in-cutscene", null) == null`: FluffyCutscene sets
        // it (super::activities), so the spirit wolf can be summoned there.
        if !complete && !self.has_in_cutscene(p) {
            fm::Host::packet_message(
                self,
                p,
                "You have to complete Wolf Whistle before you can summon a familiar.",
            )?;
            return Ok(true);
        }
        let manager = self.familiar_manager(p)?;
        manager.summon(self, item, false, true)?;
        // The Falador diary task: an IbisNPC summoned on Port Sarim's jetty
        // (`ZoneBorders(..., 0)` checks no plane).
        let ibis = manager
            .familiar()
            .is_some_and(|f| f.class() == Class::Content(sp::Class::Ibis));
        let inside = self
            .familiar_node_location(p.node())
            .is_some_and(|[x, y, _]| {
                ((3011..=3017).contains(&x) && (3222..=3229).contains(&y))
                    || ((3011..=3015).contains(&x) && (3220..=3221).contains(&y))
            });
        if ibis && inside {
            let finished = super::subclasses::with_diaries(self, p, |h, owner| {
                crate::world::player_managers::diary::finish_task(h, owner, owner, Some(3), 2, 9)
            });
            self.inner.drain(p);
            finished.map_err(bind)?;
        }
        Ok(true)
    }
    fn wolf_whistle_stage(&mut self, p: &P) -> Result<i32> {
        self.inner
            .with_profile(p, |profile| {
                profile
                    .persisted
                    .quests
                    .stages
                    .get(WOLF_WHISTLE)
                    .copied()
                    .unwrap_or(0)
            })
            .map_err(bind)
    }
    /// DropListener's `player.familiarManager.summon(item, pet, deposit)`.
    pub fn summon_dropped(&mut self, p: &P, item: Item, pet: bool, delete: bool) -> Result<()> {
        let manager = self.familiar_manager(p)?;
        manager.summon(self, item, pet, delete)
    }

    /// FamiliarNPCOptionPlugin.handle(player, node, option).
    pub fn familiar_npc_option(&mut self, p: &P, npc: &P, option: &str) -> Result<bool> {
        let Some(familiar) = self.familiar_of_npc(npc.node()) else {
            // `!(node instanceof Familiar)`.
            return Ok(false);
        };
        if familiar.owner().map(|o| o.node()) != Some(p.node()) {
            fm::Host::packet_message(self, p, "This is not your familiar.")?;
            return Ok(true);
        }
        match option {
            "pick-up" => {
                // player.faceLocation(familiar.getFaceLocation(player.getLocation())).
                let face = self.face_location_of(npc, p)?;
                let masks = self.inner.canonical(p).player.masks();
                masks.face_location(Some(face)).map_err(bind)?;
                let manager = self.familiar_manager(p)?;
                manager.pickup(self)?;
            }
            "interact-with" => {
                // player.getDialogueInterpreter().open(343823):
                // KittenInteractDialogue when the scan registered it.
                let id = crate::world::summoning::dialogues::KITTEN_DIALOGUE[0];
                let interpreter = self.interpreter_of(p);
                let opened = interpreter.open(self, id, &[]).map(|_| ()).map_err(bind);
                self.inner.drain(p);
                opened?;
            }
            "interact" => {
                // player.getDialogueInterpreter().open(npc.getId(), npc):
                // the dialogues this world registers (the compost mound's,
                // super::compost; the others', super::familiars::dialogues).
                // An id no class registers opens nothing, as the original's
                // interpreter answers false.
                let id = self
                    .inner
                    .npcs
                    .rows
                    .get(&npc.node())
                    .map(|r| r.id)
                    .ok_or(Error::Null)?;
                let interpreter = self.interpreter_of(p);
                let opened = interpreter
                    .open(self, id, &[crate::world::dialogue::Arg::Npc(npc.clone())])
                    .map(|_| ())
                    .map_err(bind);
                self.inner.drain(p);
                opened?;
            }
            "store" | "withdraw" => {
                if !familiar.is_burden_beast() {
                    fm::Host::packet_message(self, p, "This is not a beast of burden.")?;
                } else {
                    // ((BurdenBeast) familiar).openInterface().
                    familiar.open_interface(self)?;
                }
            }
            _ => {}
        }
        Ok(true)
    }
    /// `Node.getFaceLocation(fromLoc)` of the familiar seen from the player:
    /// the point opposite `fromLoc` through the familiar's centre.
    fn face_location_of(&mut self, npc: &P, p: &P) -> Result<Location> {
        let size = fm::Host::size(self, npc)?;
        let [x, y, _] = fm::Host::location(self, npc)?.ok_or(Error::Null)?;
        let [fx, fy, fz] = fm::Host::location(self, p)?.ok_or(Error::Null)?;
        let top_x = x.wrapping_add(size - 1);
        let top_y = y.wrapping_add(size - 1);
        let cx = (f64::from(x) + f64::from(top_x)) / 2.0;
        let cy = (f64::from(y) + f64::from(top_y)) / 2.0;
        let ex = cx + -(f64::from(fx) - cx);
        let ey = cy + -(f64::from(fy) - cy);
        Ok(Location::new(ex as i32, ey as i32, fz))
    }

    /// SummoningTabListener's `on(662)` lambda.
    pub fn summoning_tab_button(&mut self, p: &P, opcode: i32, button: i32) -> Result<bool> {
        let manager = self.familiar_manager(p)?;
        match button {
            51 => {
                if manager.has_familiar() {
                    manager.familiar().ok_or(Error::Null)?.call(self)?;
                } else {
                    fm::Host::packet_message(self, p, "You don't have a follower.")?;
                }
            }
            67 => {
                if manager.has_familiar() {
                    let familiar = manager.familiar().ok_or(Error::Null)?;
                    let npc = familiar.npc();
                    let near = match (
                        fm::Host::location(self, &npc)?,
                        fm::Host::location(self, p)?,
                    ) {
                        // Location.withinDistance(other): 15 tiles, one plane.
                        (Some(a), Some(b)) => {
                            a[2] == b[2] && (a[0] - b[0]).abs() <= 15 && (a[1] - b[1]).abs() <= 15
                        }
                        _ => return Err(Error::Null),
                    };
                    if fm::Host::is_invisible(self, &npc)? || !near {
                        fm::Host::api_message(self, p, "Your familiar is too far away!")?;
                        return Ok(true);
                    }
                    if !familiar.is_burden_beast() {
                        fm::Host::packet_message(
                            self,
                            p,
                            "Your familiar is not a beast of burden.",
                        )?;
                        return Ok(true);
                    }
                    let container = familiar.container()?;
                    if fm::Host::is_empty(self, &container)? {
                        fm::Host::packet_message(
                            self,
                            p,
                            "Your familiar is not carrying any items.",
                        )?;
                        return Ok(true);
                    }
                    familiar.withdraw_all(self)?;
                    return Ok(true);
                }
                fm::Host::packet_message(self, p, "You don't have a follower.")?;
            }
            53 => {
                if manager.has_familiar() {
                    if opcode == 155 {
                        // player.getDialogueInterpreter().open("dismiss_dial")
                        // (DismissDialoguePlugin, super::familiars::dialogues).
                        let interpreter = self.interpreter_of(p);
                        let name: Vec<u16> = "dismiss_dial".encode_utf16().collect();
                        let opened = interpreter
                            .open_named(self, Some(&name), &[])
                            .map(|_| ())
                            .map_err(bind);
                        self.inner.drain(p);
                        opened?;
                    } else if opcode == 196 {
                        // Dismiss now.
                        let familiar = manager.familiar().ok_or(Error::Null)?;
                        if familiar.is_pet() {
                            manager.remove_details(familiar.pet_item_id()?)?;
                        }
                        manager.dismiss(self)?;
                    }
                } else {
                    fm::Host::packet_message(self, p, "You don't have a follower.")?;
                }
            }
            _ => {
                if manager.has_familiar() {
                    let familiar = manager.familiar().ok_or(Error::Null)?;
                    familiar.execute_special_move(self, &FamiliarSpecial::new(Some(p.clone())))?;
                } else {
                    fm::Host::packet_message(self, p, "You don't have a follower.")?;
                }
            }
        }
        Ok(true)
    }

    /// `NPC.tick()` of a familiar's NPC: `Familiar.handleTickActions()` in
    /// place of `NPC.handleTickActions()`. `None` when the NPC is not a
    /// familiar.
    pub fn familiar_npc_tick(&mut self, npc: &P) -> Option<crate::world::npc::Result<()>> {
        let familiar = self.familiar_of_npc(npc.node())?;
        let result = self.familiar_npc_super_tick(npc, &familiar);
        // The class's tick() override after super.tick() (the bunyip's
        // heal), whichever way the base returned.
        if let (Ok(()), Class::Content(class)) = (&result, familiar.class()) {
            let mut host = specials::SpecialHost {
                live: self,
                familiar: Some(familiar.clone()),
                removed: None,
                handler: None,
            };
            let ticked = sp::ticked(&mut host, class);
            self.drain_all();
            if let Err(e) = ticked {
                return Some(Err(crate::world::npc::Error::Binding(format!("{e:?}"))));
            }
        }
        Some(result)
    }

    /// `Familiar`'s `NPC.tick()` (`super.tick()` of a class overriding it).
    fn familiar_npc_super_tick(
        &mut self,
        npc: &P,
        familiar: &Familiar<Live>,
    ) -> crate::world::npc::Result<()> {
        let fail = |e: Error| crate::world::npc::Error::Binding(format!("{e:?}"));
        // NPC.tick: an inactive region calls onRegionInactivity (the
        // familiar's call()) and nothing else.
        let location = self.inner.state.node_location(npc.node()).ok().flatten();
        let active = location.is_some_and(|l| {
            let region = self.walk.scene.region(super::walk::region_id(&l));
            crate::world::region_activity::is_active(&region)
        });
        if !active {
            let result = familiar.on_region_inactivity(self).map_err(fail);
            self.drain_all();
            return result;
        }
        let result = familiar.handle_tick_actions(self);
        self.drain_all();
        if let Err(e) = result {
            return Err(fail(e));
        }
        // A dismissed familiar's NPC was cleared: no Entity.tick.
        let still = self
            .inner
            .npcs
            .rows
            .get(&npc.node())
            .is_some_and(|row| row.active);
        if !still {
            return Ok(());
        }
        // Entity.tick (walking, timers, masks): the NPC kernel with the
        // familiar's NPC fields made inert (no random walk, no return to its
        // spawn, no aggression, no forced chat), so its handleTickActions,
        // which the familiar's replaced, changes nothing.
        self.npc_tick_of(npc)
    }

    /// `FamiliarManager.parse(familiarData)` of the save file just loaded.
    ///
    /// A saved familiar whose class is not installed here (only
    /// SpiritWolfNPC and ThornySnailNPC are) would fail `FAMILIARS.get` and
    /// with it every login of the account: it is refused by name instead,
    /// parsed without its `familiar` entry, and the entry is held so each
    /// save writes it back unchanged ([`FamiliarWorld::held`]).
    pub fn familiar_parse(&mut self, p: &P, data: Option<Json>) -> Result<()> {
        let Some(mut data) = data else {
            return Ok(());
        };
        let has_pet = matches!(&data, Json::Object(e) if e.iter().any(|(k, _)| k == "currentPet"));
        let unknown = match data.get("familiar") {
            Some(f @ Json::Object(_)) if !has_pet => saved_int(f.get("originalId"))
                .filter(|id| self.inner.familiars.registry.get(*id).is_none())
                .map(|id| (id, f.clone())),
            _ => None,
        };
        if let Some((original_id, saved)) = unknown {
            self.inner.not_ported.skip(
                "FamiliarManager.parse of a saved familiar whose class is not installed (kept in the save, not spawned)",
            );
            self.inner.log_line(format!(
                "familiar {original_id} of the save is not installed: held, not spawned"
            ));
            let burden = match saved.get("inventory") {
                Some(inventory @ Json::Array(_)) => {
                    let defs = self.inner.items.clone();
                    let mut c = self
                        .inner
                        .factory
                        .create(30, ContainerType::Default, SortType::Id)
                        .map_err(bind)?;
                    c.parse(&json_value(inventory), &defs).map_err(bind)?;
                    Some(c)
                }
                _ => None,
            };
            let held = ActiveFamiliar::Familiar {
                original_id,
                ticks: saved_int(saved.get("ticks")).ok_or(Error::Number)?,
                special_points: saved_int(saved.get("specialPoints")).ok_or(Error::Number)?,
                burden,
                lifepoints: saved_int(saved.get("lifepoints")).ok_or(Error::Number)?,
            };
            self.inner.familiars.held.insert(p.node(), held);
            if let Json::Object(entries) = &mut data {
                entries.retain(|(k, _)| k != "familiar");
            }
        }
        let manager = self.familiar_manager(p)?;
        manager.parse(self, &data)
    }
    /// The current familiar `PlayerSaver.saveFamiliarManager` writes, into
    /// the profile's persisted state before a save.
    pub fn familiar_before_save(&mut self, p: &P) -> Result<()> {
        let Some(manager) = self.inner.familiars.managers.get(&p.node()).cloned() else {
            return Ok(());
        };
        let mut active = manager.saved_active(self)?;
        if manager.has_familiar() {
            // A familiar summoned here replaces the one the save held.
            self.inner.familiars.held.remove(&p.node());
        } else if let Some(held) = self.inner.familiars.held.get(&p.node()) {
            active = copy_active(held);
        }
        self.inner
            .with_profile(p, |profile| profile.persisted.familiars.active = active)
            .map_err(bind)
    }
    /// `familiarManager.getFamiliar().clear()` at logout.
    pub fn familiar_logout_clear(&mut self, p: &P) -> Result<()> {
        let manager = self.familiar_manager(p)?;
        let familiar = manager.familiar().ok_or(Error::Null)?;
        fm::Host::npc_clear(self, &familiar.npc())
    }
    /// The manager of a player who left goes with it (after its save).
    pub fn familiar_forget(&mut self, node: Node) {
        self.inner.familiars.managers.remove(&node);
        self.inner.familiars.pending.remove(&node);
        self.inner.familiars.held.remove(&node);
        self.inner.familiars.npcs.retain(|_, owner| *owner != node);
    }
    /// FamiliarNPCOptionPlugin's handler object.
    pub fn is_familiar_npc_plugin(handle: &option_handler::Handle) -> bool {
        handle.read().value::<NpcPlugin>().is_some()
    }
    /// SummonFamiliarPlugin's handler object.
    pub fn is_summon_plugin(handle: &option_handler::Handle) -> bool {
        handle.read().value::<SummonPlugin>().is_some()
    }

    fn familiar_node_location(&self, node: Node) -> Option<Loc> {
        self.inner
            .state
            .node_location(node)
            .ok()
            .flatten()
            .map(|l| l.coordinates())
    }
    /// `RegionManager.getSpawnLocation(owner, node)` (ported from the pinned
    /// RegionManager.kt without a corpus): the first of the eight directions
    /// (`Direction.get(0..7)`) whose tiles are all teleport-permitted.
    pub(in crate::world::live) fn familiar_spawn_location(
        &mut self,
        owner: &P,
        node: &P,
    ) -> Result<Option<Loc>> {
        let owner_size = fm::Host::size(self, owner)?;
        let node_size = fm::Host::size(self, node)?;
        let [ox, oy, oz] = self
            .familiar_node_location(owner.node())
            .ok_or(Error::Null)?;
        // Direction.get(value): N, E, S, W, NE, SE, SW, NW.
        const STEPS: [(i32, i32); 8] = [
            (0, 1),
            (1, 0),
            (0, -1),
            (-1, 0),
            (1, 1),
            (1, -1),
            (-1, -1),
            (-1, 1),
        ];
        'outer: for (dx, dy) in STEPS {
            let mut step_x = dx;
            let mut step_y = dy;
            if dx < 0 {
                step_x -= node_size - 1;
            }
            if dy < 0 {
                step_y -= node_size - 1;
            }
            if owner_size > 1 {
                if dx > 0 {
                    step_x += owner_size - 1;
                }
                if dy > 0 {
                    step_y += owner_size - 1;
                }
            }
            let (lx, ly) = (ox.wrapping_add(step_x), oy.wrapping_add(step_y));
            for x in 0..node_size {
                for y in 0..node_size {
                    let at = Location::new(lx + x, ly + y, oz);
                    let live = &mut *self;
                    let permitted = live
                        .walk
                        .scene
                        .context(&mut live.walk.maps)
                        .teleport_permitted(Some(&at))
                        .map_err(|e| bind(e.0))?;
                    if !permitted {
                        continue 'outer;
                    }
                }
            }
            return Ok(Some([lx, ly, oz]));
        }
        Ok(None)
    }
    /// `startFollowing()`'s `MovementPulse(this, owner, Pathfinder.DUMB)`
    /// on the familiar's pulse manager (STANDARD).
    pub(in crate::world::live) fn familiar_follow(
        &mut self,
        npc: &P,
        owner: Option<&P>,
    ) -> Result<()> {
        let option = Shared::new(OptionData::new(None, -1));
        let approach = Approach {
            player: npc.node(),
            target: owner.map(|o| o.node()),
            option: Some(option.clone()),
            kind: ApproachKind::Option,
        };
        let motion = self
            .with_walk(|world| world.follow_motion(approach, crate::world::movement::DUMB))
            .map_err(bind)?;
        let mover = npc.node();
        self.walk.familiar_follows.retain(|(_, n)| *n != mover);
        self.walk.familiar_follows.push((option, mover));
        self.with_walk(|world| world.run_motion(mover, motion))
            .map_err(bind)
    }
    /// An interface manager call for a player (the bank's pattern).
    fn familiar_ui<T>(
        &mut self,
        p: &P,
        f: impl FnOnce(
            &mut super::inner::Inner,
            &crate::world::interfaces::Manager,
        ) -> crate::world::interfaces::Result<T>,
    ) -> Result<T> {
        if !self.inner.players.contains_key(&p.node()) {
            return Err(Error::Null);
        }
        let manager = self.inner.canonical(p).player.manager();
        let previous = self.inner.current.replace(p.clone());
        let result = f(&mut self.inner, &manager);
        self.inner.current = previous;
        self.inner.drain(p);
        result.map_err(bind)
    }
}

#[allow(unused_variables)]
impl fm::Host for Live {
    type Node = P;
    type Container = Store;
    type Handler = usize;
    type State = BattleState<Live>;
    type Class = Class;

    // ---- plain fields and getters
    fn location(&mut self, node: &P) -> Result<Option<Loc>> {
        Ok(self.familiar_node_location(node.node()))
    }
    fn set_location(&mut self, npc: &P, loc: Option<Loc>) -> Result<()> {
        self.npc_set_location_field(npc.node(), loc.map(|[x, y, z]| Location::new(x, y, z)));
        Ok(())
    }
    fn npc_id(&mut self, npc: &P) -> Result<i32> {
        self.inner
            .npcs
            .rows
            .get(&npc.node())
            .map(|row| row.id)
            .ok_or(Error::Null)
    }
    fn original_id(&mut self, npc: &P) -> Result<i32> {
        if let Some(original) = self.content.spawning.original.get(&npc.node()) {
            return Ok(*original);
        }
        fm::Host::npc_id(self, npc)
    }
    fn name(&mut self, node: &P) -> Result<Option<String>> {
        if let Some(slot) = self.inner.players.get(&node.node()) {
            return Ok(Some(slot.name.clone()));
        }
        let row = self.inner.npcs.rows.get(&node.node()).ok_or(Error::Null)?;
        Ok(row.definition.read().name.clone())
    }
    fn is_invisible(&mut self, node: &P) -> Result<bool> {
        Ok(self
            .inner
            .npcs
            .ai
            .get(&node.node())
            .is_some_and(|ai| ai.invisible))
    }
    fn kind(&mut self, node: &P) -> Result<NodeKind> {
        Ok(if self.inner.players.contains_key(&node.node()) {
            NodeKind::Player
        } else if self.inner.npcs.rows.contains_key(&node.node()) {
            NodeKind::Npc
        } else if self.inner.state.scenery(node.node()).is_ok() {
            NodeKind::Scenery
        } else {
            NodeKind::Other
        })
    }
    fn inventory(&mut self, player: &P) -> Result<Store> {
        Ok(Store::Inventory(player.clone()))
    }
    fn version(&mut self, player: &P) -> Result<i32> {
        self.inner
            .with_profile(player, |profile| profile.version)
            .map_err(bind)
    }
    fn manager(&mut self, player: &P) -> Result<Manager<Live>> {
        self.familiar_manager(player)
    }
    fn registry(&mut self) -> Result<Registry<Live>> {
        Ok(self.inner.familiars.registry.clone())
    }
    fn pet_class(&mut self) -> Class {
        Class::Pet
    }

    // ---- NPC and entity members
    fn new_npc(&mut self, id: i32) -> Result<P> {
        // `new NPC(id, null)`: no location, facing south.
        let npc = self
            .npc_new(id, None, Some(Direction::South))
            .map_err(bind)?;
        let p = P(npc);
        self.familiar_npc_inert(&p);
        Ok(p)
    }
    fn npc_definition_name(&mut self, id: i32) -> Result<Option<String>> {
        let definition = self.npc_definition(id).map_err(Error::Binding)?;
        Ok(definition.read().name.clone())
    }
    fn set_invisible(&mut self, node: &P, invisible: bool) -> Result<()> {
        crate::world::zones::Host::set_invisible(self, &node.0, invisible).map_err(bind)
    }
    fn npc_init(&mut self, npc: &P) -> Result<()> {
        // NPC.init(): the base body (a familiar is never an AbstractNPC).
        // The NPC's owner is recorded first: init's `this instanceof
        // Familiar` (the saved hp) asks for it.
        let owner = self
            .inner
            .familiars
            .managers
            .iter()
            .find(|(_, m)| m.familiar().is_some_and(|f| f.npc().node() == npc.node()))
            .map(|(owner, _)| *owner);
        if let Some(owner) = owner {
            self.inner.familiars.npcs.insert(npc.node(), owner);
        }
        self.npc_init_base(npc.node()).map_err(bind)?;
        self.familiar_npc_inert(npc);
        Ok(())
    }
    fn npc_clear(&mut self, npc: &P) -> Result<()> {
        let mover = npc.node();
        self.walk.familiar_follows.retain(|(_, n)| *n != mover);
        self.inner.familiars.npcs.remove(&mover);
        Live::npc_clear(self, &npc.0).map_err(bind)
    }
    fn npc_transform(&mut self, npc: &P, id: i32) -> Result<()> {
        Live::npc_transform(self, npc.node(), id).map_err(bind)
    }
    fn pulse_run(
        &mut self,
        node: &P,
        pulse: Pulse<Self>,
        mover: &P,
        destination: Option<&P>,
    ) -> Result<()> {
        match pulse {
            Pulse::Follow => self.familiar_follow(mover, destination),
            Pulse::Hit(_) => refuse("a familiar's hit pulse on a pulse manager (never run)"),
        }
    }
    fn pulse_clear(&mut self, node: &P) -> Result<()> {
        let n = node.node();
        self.with_walk(|world| world.clear_pulses(n)).map_err(bind)
    }
    fn has_pulse_running(&mut self, node: &P) -> Result<bool> {
        let n = node.node();
        self.with_walk(|world| world.manager_running(n))
            .map_err(bind)
    }
    fn submit_pulse(&mut self, delay: i32, nodes: &[P], pulse: Pulse<Self>) -> Result<()> {
        // GameWorld.getPulser().submit(new Pulse(delay, nodes) {...}).
        let Pulse::Hit(hit) = pulse else {
            return refuse("a familiar follow pulse on the world pulser");
        };
        self.submit_combat(
            delay,
            nodes.iter().map(|n| Some(n.node())).collect(),
            "content.global.skill.summoning.familiar.Familiar$sendFamiliarHit$1",
            super::combat::Submitted::Familiar(specials::FamiliarPulse::Hit(hit)),
        )
        .map_err(bind)
    }
    fn face(&mut self, node: &P, target: Option<&P>) -> Result<()> {
        self.entity_face(node, target).map_err(bind)
    }
    fn send_chat(&mut self, node: &P, text: &str) -> Result<()> {
        self.npc_chat(node.node(), text.to_owned())
            .map(|_| ())
            .map_err(bind)
    }
    fn graphics(&mut self, node: &P, id: i32) -> Result<()> {
        // Graphics.create(id): height and delay 0.
        crate::world::combat_swing::Host::graphics(
            self,
            node,
            crate::world::combat_swing::Graphics {
                id,
                height: 0,
                delay: 0,
            },
        )
        .map_err(bind)
    }
    fn size(&mut self, node: &P) -> Result<i32> {
        self.inner
            .state
            .actor(node.node())
            .map(|a| a.view.size)
            .map_err(bind)
    }
    fn is_renderable(&mut self, node: &P) -> Result<bool> {
        // Entity.isRenderable(): the NPC is in Repository.renderableNpcs.
        Ok(self.npc_renderable(node))
    }
    fn walking_update(&mut self, node: &P) -> Result<()> {
        // getWalkingQueue().update(): the teleport location `call` set is
        // applied (with the NPC's region move) right away.
        let n = node.node();
        self.with_walk(|world| world.walking_update(n))
            .map_err(bind)?;
        self.project_npc(n);
        Ok(())
    }
    fn masks_prepare(&mut self, node: &P) -> Result<()> {
        self.npc_prepare_masks(node.node()).map_err(bind)
    }
    fn set_teleport_location(&mut self, node: &P, loc: Loc) -> Result<()> {
        let [x, y, z] = loc;
        self.inner
            .state
            .actor(node.node())
            .map_err(bind)?
            .queue
            .state
            .write()
            .entity
            .teleport_location = Some(Location::new(x, y, z));
        Ok(())
    }
    fn in_zone(&mut self, node: &P, name: &str) -> Result<bool> {
        self.monitor(&node.0).is_in_zone(Some(name)).map_err(bind)
    }
    fn restricted_followers(&mut self, node: &P) -> Result<bool> {
        self.monitor(&node.0)
            .is_restricted(crate::world::zones::Restriction::Followers.flag())
            .map_err(bind)
    }
    fn is_locked(&mut self, node: &P, key: &str) -> Result<bool> {
        let owner = node.0.clone();
        let locks = self.inner.state.locks(&owner).map_err(bind)?;
        locks
            .is_locked(
                &Some(key.encode_utf16().collect()),
                &mut self.inner.state,
                &mut crate::world::action_locks::Clock,
            )
            .map_err(bind)
    }
    fn interaction_locked(&mut self, node: &P) -> Result<bool> {
        crate::world::combat_pulse::Host::interaction_locked(self, node).map_err(bind)
    }
    fn attribute_int(&mut self, node: &P, key: &str, default: i32) -> Result<i32> {
        match self.inner.attribute(node.node(), key) {
            None => Ok(default),
            Some(Attr::Int(v)) => Ok(v),
            Some(_) => Err(Error::Cast),
        }
    }
    fn attribute_bool(&mut self, node: &P, key: &str, default: bool) -> Result<bool> {
        match self.inner.attribute(node.node(), key) {
            None => Ok(default),
            Some(Attr::Bool(v)) => Ok(v),
            Some(_) => Err(Error::Cast),
        }
    }
    fn attribute_node(&mut self, node: &P, key: &str) -> Result<Option<P>> {
        match self.inner.attribute(node.node(), key) {
            None => Ok(None),
            Some(Attr::Entity(p)) => Ok(Some(p)),
            Some(_) => Err(Error::Cast),
        }
    }
    fn set_attribute_int(&mut self, node: &P, key: &str, value: i32) -> Result<()> {
        self.inner.set_attribute(node.node(), key, Attr::Int(value));
        Ok(())
    }
    fn increment_attribute(&mut self, node: &P, key: &str) -> Result<()> {
        let value = fm::Host::attribute_int(self, node, key, 0)?;
        self.inner
            .set_attribute(node.node(), key, Attr::Int(value.wrapping_add(1)));
        Ok(())
    }
    fn is_attackable(
        &mut self,
        node: &P,
        attacker: &P,
        style: CombatStyle,
        message: bool,
    ) -> Result<bool> {
        // node.isAttackable(attacker, style, message) by runtime class.
        crate::world::combat_pulse::Host::entity_attackable(
            self,
            node,
            attacker,
            Some(style),
            message,
        )
        .map_err(bind)
    }
    fn npc_is_attackable(
        &mut self,
        npc: &P,
        attacker: &P,
        style: CombatStyle,
        message: bool,
    ) -> Result<bool> {
        // super.isAttackable: NPC.isAttackable.
        crate::world::npc_behaviour::combat::npc_is_attackable(
            self,
            npc,
            attacker,
            Some(style),
            message,
        )
        .map_err(bind)
    }
    fn npc_swing_handler(&mut self, npc: &P, swing: bool) -> Result<usize> {
        // super.getSwingHandler(swing): NPC.getSwingHandler.
        super::combat::behaviour::npc_swing_handler(self, npc).map_err(bind)
    }
    fn combat_attacking(&mut self, node: &P) -> Result<bool> {
        Ok(self.inner.combat_is_attacking(node.node()))
    }
    fn combat_victim(&mut self, node: &P) -> Result<Option<P>> {
        Ok(self
            .inner
            .combat
            .entities
            .get(&node.node())
            .and_then(|entry| entry.state.victim.clone()))
    }
    fn combat_attack(&mut self, node: &P, victim: &P) -> Result<()> {
        self.combat_attack(node, victim).map_err(bind)
    }
    fn combat_next_attack(&mut self, node: &P, ticks: i32) -> Result<()> {
        crate::world::combat_pulse::pulse::set_next_attack(self, node, ticks).map_err(bind)?;
        self.sync_combat();
        Ok(())
    }
    fn combat_style(&mut self, node: &P) -> Result<CombatStyle> {
        // getProperties().getCombatPulse().getStyle(): the current handler's
        // style (a player's from its weapon and spell).
        Ok(crate::world::combat_pulse::Host::combat_pulse(self, node).style)
    }
    fn in_combat(&mut self, node: &P) -> Result<bool> {
        crate::world::npc_behaviour::combat::in_combat(self, node).map_err(bind)
    }
    fn multi_zone(&mut self, node: &P) -> Result<bool> {
        crate::world::zones::Host::multi_zone(self, &node.0).map_err(bind)
    }
    fn skull_wilderness(&mut self, player: &P) -> Result<bool> {
        crate::world::player_managers::skull::answers::is_wilderness(self, &player.0).map_err(bind)
    }
    fn npc_task(&mut self, npc: &P) -> Result<Option<i32>> {
        // NPC.getTask(): Tasks.forId(id) as configure() set it.
        let id = self.inner.npcs.rows.get(&npc.node()).ok_or(Error::Null)?.id;
        Ok(super::slayer::npc_task_level(id).map(|t| t.level_req))
    }
    fn is_active(&mut self, player: &P) -> Result<bool> {
        Ok(self
            .inner
            .players
            .get(&player.node())
            .is_some_and(|slot| slot.active))
    }
    fn spawn_location(&mut self, owner: &P, node: &P) -> Result<Option<Loc>> {
        self.familiar_spawn_location(owner, node)
    }
    fn lifepoints(&mut self, node: &P) -> Result<i32> {
        Ok(self.health_of(node.node()).0)
    }

    // ---- the player's skills, messages, varps and interfaces
    fn skill_level(&mut self, player: &P, skill: i32) -> Result<i32> {
        crate::world::combat_swing::Host::level(self, player, skill).map_err(bind)
    }
    fn static_level(&mut self, player: &P, skill: i32) -> Result<i32> {
        crate::world::combat_swing::Host::static_level(self, player, skill).map_err(bind)
    }
    fn update_level(&mut self, player: &P, skill: i32, amount: i32, maximum: i32) -> Result<()> {
        crate::world::combat_pulse::Host::update_level(self, player, skill, amount, maximum)
            .map(|_| ())
            .map_err(bind)
    }
    fn add_experience(
        &mut self,
        player: &P,
        skill: i32,
        experience: f64,
        player_mod: Option<bool>,
    ) -> Result<()> {
        // Skills.addExperience(slot, experience) is (slot, experience, false).
        crate::world::combat_pulse::Host::add_experience(
            self,
            player,
            skill,
            experience,
            player_mod.unwrap_or(false),
        )
        .map_err(bind)
    }
    fn packet_message(&mut self, player: &P, text: &str) -> Result<()> {
        self.inner.message(player, text).map_err(bind)
    }
    fn player_message(&mut self, player: &P, text: &str) -> Result<()> {
        self.inner.message(player, text).map_err(bind)
    }
    fn api_message(&mut self, player: &P, text: &str) -> Result<()> {
        self.inner.message(player, text).map_err(bind)
    }
    fn send_dialogue(&mut self, player: &P, text: &str) -> Result<()> {
        // DialogueInterpreter.sendDialogue(text) (super::talk).
        let interpreter = self.interpreter_of(player);
        let sent = interpreter
            .send_dialogue(self, Some(&super::talk::lines(&[text])))
            .map(|_| ())
            .map_err(bind);
        self.inner.drain(player);
        sent
    }
    fn set_varp(&mut self, player: &P, varp: i32, value: i32) -> Result<()> {
        self.inner
            .variables(player, |ctx, owner| {
                crate::player::variables::set_varp(ctx, Some(owner), varp, value, false)
            })
            .map_err(bind)
    }
    fn set_varbit(&mut self, player: &P, varbit: i32, value: i32) -> Result<()> {
        self.inner
            .variables(player, |ctx, owner| {
                crate::player::variables::set_varbit(ctx, Some(owner), varbit, value, false)
            })
            .map_err(bind)
    }
    fn play_audio(&mut self, player: &P, sound: i32) -> Result<()> {
        self.inner
            .queue_native(player, updates::synth_sound(sound, 1, 0));
        Ok(())
    }
    fn visualize(&mut self, player: &P, anim: i32, gfx: i32) -> Result<()> {
        // owner.visualize(Animation.create(anim), Graphics.create(gfx)).
        crate::world::combat_pulse::Host::visualize_entity(
            self,
            player,
            Some(&crate::world::animation::Animation::new(anim)),
            Some(crate::world::combat_swing::Graphics {
                id: gfx,
                height: 0,
                delay: 0,
            }),
        )
        .map_err(bind)
    }
    fn animate(&mut self, player: &P, anim: i32) -> Result<()> {
        crate::world::combat_pulse::Host::animate(
            self,
            player,
            Some(&crate::world::animation::Animation::new(anim)),
        )
        .map_err(bind)
    }
    fn appearance_sync(&mut self, player: &P) -> Result<()> {
        self.inner.appearance_sync(player).map(|_| ()).map_err(bind)
    }
    fn wolf_whistle_complete(&mut self, player: &P) -> Result<bool> {
        Ok(self.wolf_whistle_stage(player)? >= 100)
    }
    fn pet_mastery(&mut self, player: &P) -> Result<bool> {
        // SkillcapePerks.isActive(PET_MASTERY) (super::skillcapes).
        self.inner
            .perk_active(player, crate::world::skillcapes::Perk::PetMastery)
            .map_err(bind)
    }
    fn open_tab(&mut self, player: &P, component: i32) -> Result<()> {
        self.familiar_ui(player, |inner, m| {
            let c = inner.registry.component(component);
            crate::world::interfaces::open_tab_auto(inner, m, &c)
        })
    }
    fn set_viewed_tab(&mut self, player: &P, tab: i32) -> Result<()> {
        self.familiar_ui(player, |inner, m| {
            crate::world::interfaces::set_viewed_tab(inner, m, tab)
        })
    }
    fn open_info_bars(&mut self, player: &P) -> Result<()> {
        self.familiar_ui(player, crate::world::interfaces::open_info_bars)
    }
    fn remove_tabs(&mut self, player: &P, tabs: &[i32]) -> Result<()> {
        self.familiar_ui(player, |inner, m| {
            crate::world::interfaces::remove_tabs(inner, m, tabs)
        })
    }
    fn has_main_component(&mut self, player: &P, id: i32) -> Result<bool> {
        let m = self.inner.canonical(player).player.manager();
        Ok(crate::world::interfaces::has_main_component(&m, id))
    }
    fn close(&mut self, player: &P) -> Result<()> {
        self.familiar_ui(player, |inner, m| {
            crate::world::interfaces::close(inner, m).map(|_| ())
        })
    }
    fn open(&mut self, player: &P, id: i32) -> Result<bool> {
        // interfaceManager.open(new Component(id)) != null.
        self.familiar_ui(player, |inner, m| {
            crate::world::interfaces::open_id(inner, m, id).map(|c| c.is_some())
        })
    }
    fn set_close_event(&mut self, player: &P, id: i32) -> Result<()> {
        // .setCloseEvent(...) on the component open just answered:
        // BurdenClose (closeSingleTab(), then true).
        let manager = self.inner.canonical(player).player.manager();
        let opened = manager.fields.read().opened.clone();
        let component = opened
            .filter(|c| c.read().id == id)
            .ok_or_else(|| bind(format!("no opened component {id} for its close event")))?;
        component.write().close_event =
            Some(crate::world::component_objects::Close::new(BurdenClose));
        Ok(())
    }
    fn open_single_tab(&mut self, player: &P, id: i32) -> Result<()> {
        self.familiar_ui(player, |inner, m| {
            let c = inner.registry.component(id);
            crate::world::interfaces::open_single_tab(inner, m, &c).map(|_| ())
        })
    }
    fn close_single_tab(&mut self, player: &P) -> Result<()> {
        self.familiar_ui(player, |inner, m| {
            crate::world::interfaces::close_single_tab(inner, m).map(|_| ())
        })
    }
    fn generate_items(
        &mut self,
        player: &P,
        items: &[Option<Item>],
        options: &[&str],
        interface: i32,
        child: i32,
        x: i32,
        y: i32,
        key: i32,
    ) -> Result<()> {
        // The keyed InterfaceContainer.generateItems (super::global_ui).
        let rows: Vec<Option<WireItem>> = items.iter().map(wire).collect();
        let generated = super::global_ui::generate_wire_items(
            self,
            player,
            items.len(),
            || Ok(rows),
            options,
            [interface, child, x, y, key],
        );
        self.inner.drain(player);
        generated.map(|_| ()).map_err(bind)
    }
    fn container_packet(
        &mut self,
        player: &P,
        items: &[Option<Item>],
        capacity: Option<i32>,
        slots: Option<&[i32]>,
    ) -> Result<()> {
        // ContainerPacket over ContainerContext(player, -1, -2, 30, ...): the
        // two shorts -1 and -2 read as one int, -2.
        let pointer = -2;
        let frame = match slots {
            Some(slots) => {
                let rows: Vec<(i32, Option<WireItem>)> = slots
                    .iter()
                    .map(|&slot| {
                        let item = items.get(slot as usize).copied().flatten();
                        (slot, wire(&item))
                    })
                    .collect();
                updates::inventory_partial(pointer, 30, &rows).map_err(bind)?
            }
            None => {
                let rows: Vec<Option<WireItem>> = items.iter().map(wire).collect();
                updates::inventory_full(pointer, 30, &rows).map_err(bind)?
            }
        };
        self.inner.queue_native(player, frame);
        Ok(())
    }

    // ---- combat services of the hit pulse and specials
    fn battle_state(&mut self, attacker: &P, victim: &P) -> Result<BattleState<Live>> {
        Ok(BattleState::new(
            Some(attacker.clone()),
            Some(victim.clone()),
        ))
    }
    fn accurate_impact(&mut self, style: CombatStyle, attacker: &P, victim: &P) -> Result<bool> {
        // CombatStyle.X.getSwingHandler().isAccurateImpact(attacker, victim).
        let handler = match style {
            CombatStyle::Melee => super::combat::MELEE,
            CombatStyle::Range => super::combat::RANGE,
            CombatStyle::Magic => super::combat::MAGIC,
        };
        let typed = crate::world::combat_pulse::Host::handler(self, &handler).style;
        crate::world::combat_pulse::handler::is_accurate_impact(
            self,
            &handler,
            Some(attacker),
            Some(victim),
            typed,
            1.0,
            1.0,
        )
        .map_err(bind)
    }
    fn set_estimated_hit(&mut self, state: &mut BattleState<Live>, hit: i32) -> Result<()> {
        state.estimated_hit = hit;
        Ok(())
    }
    fn neutralize_hits(&mut self, state: &mut BattleState<Live>) -> Result<()> {
        state.neutralize_hits();
        Ok(())
    }
    fn set_poison_damage(&mut self, state: &mut BattleState<Live>, damage: i32) -> Result<()> {
        state.poison_damage = damage;
        Ok(())
    }
    fn state_style(&mut self, state: &mut BattleState<Live>) -> Result<Option<CombatStyle>> {
        Ok(state.style)
    }
    fn handle_impact(
        &mut self,
        target: &P,
        source: &P,
        hit: i32,
        style: CombatStyle,
        state: &mut BattleState<Live>,
    ) -> Result<()> {
        // target.getImpactHandler().handleImpact(source, hit, style, state).
        let result = crate::world::combat_pulse::impact::handle_impact(
            self,
            target,
            Some(source),
            hit,
            Some(style),
            None,
            false,
        )
        .map(|_| ())
        .map_err(bind);
        self.sync_combat();
        result
    }
    fn projectile(
        &mut self,
        source: &P,
        target: &P,
        id: i32,
        start_height: i32,
        end_height: i32,
        delay: i32,
        speed: i32,
    ) -> Result<()> {
        // Projectile.magic(source, target, id, start, end, delay, speed).
        let projectile = self
            .projectile_speed_based(
                source,
                target,
                id,
                start_height,
                end_height,
                delay,
                speed,
                10.0,
            )
            .map_err(bind)?;
        self.projectile_send(projectile).map_err(bind)
    }
    fn ticks(&mut self) -> Result<i32> {
        Ok(self.inner.ticks)
    }
    fn random(&mut self, max: i32) -> Result<i32> {
        // RandomFunction.random(maxValue): 0 without a positive bound.
        if max <= 0 {
            return Ok(0);
        }
        crate::world::combat_swing::Host::next_int(self, max).map_err(bind)
    }
    fn random_range(&mut self, a: i32, b: i32) -> Result<i32> {
        // RandomFunction.random(a, b).
        let n = b.wrapping_sub(a).wrapping_abs();
        let low = a.min(b);
        Ok(low.wrapping_add(if n == 0 {
            0
        } else {
            fm::Host::random(self, n)?
        }))
    }
    fn randomize(&mut self, value: i32) -> Result<i32> {
        // RandomFunction.randomize(value): 0 below 1.
        if value < 1 {
            return Ok(0);
        }
        crate::world::combat_swing::Host::next_int(self, value).map_err(bind)
    }

    // ---- containers and items
    fn new_container(&mut self, size: i32) -> Result<Store> {
        // `new Container(size)`: DEFAULT, sorted by id.
        self.inner
            .factory
            .create(size, ContainerType::Default, SortType::Id)
            .map(Store::Burden)
            .map_err(bind)
    }
    fn register_burden_listener(&mut self, container: &Store, owner: Option<&P>) -> Result<()> {
        let Store::Burden(c) = container else {
            return Err(Error::Cast);
        };
        let mut c = c.clone();
        c.register(Some(ListenerHandle::new(BurdenListener {
            owner: owner.map(|o| o.0.clone()),
        })));
        Ok(())
    }
    fn get_amount(&mut self, c: &Store, item: &Item) -> Result<i32> {
        let handle = self.item_handle(item);
        self.on_store(c, |c| c.amount(Some(&handle)))
    }
    fn maximum_add(&mut self, c: &Store, item: &Item) -> Result<i32> {
        let handle = self.item_handle(item);
        self.on_store(c, |c| c.maximum_add(Some(&handle)))?
            .map_err(bind)
    }
    fn replace(
        &mut self,
        c: &Store,
        item: Option<Item>,
        slot: i32,
        fire: Option<bool>,
    ) -> Result<Option<Item>> {
        let handle = item.map(|i| self.item_handle(&i));
        let fire = fire.unwrap_or(true);
        let old = match c {
            Store::Inventory(p) => self.on_inventory(p, |c, defs, ctx| {
                c.replace(handle.as_ref(), slot, fire, defs, ctx)
            })?,
            Store::Burden(b) => self.on_burden(b, |c, defs, ctx| {
                c.replace(handle.as_ref(), slot, fire, defs, ctx)
            })?,
        };
        Ok(old.map(|h| item_of(&h, slot)))
    }
    fn add(&mut self, c: &Store, item: &Item, fire: Option<bool>) -> Result<bool> {
        let handle = self.item_handle(item);
        let fire = fire.unwrap_or(true);
        match c {
            Store::Inventory(p) => {
                self.on_inventory(p, |c, defs, ctx| c.add_two(Some(&handle), fire, defs, ctx))
            }
            Store::Burden(b) => {
                self.on_burden(b, |c, defs, ctx| c.add_two(Some(&handle), fire, defs, ctx))
            }
        }
    }
    fn remove(&mut self, c: &Store, item: &Item, fire: Option<bool>) -> Result<bool> {
        let handle = self.item_handle(item);
        let fire = fire.unwrap_or(true);
        // Container.remove(item[, fire]): the slot is getSlot(item).
        let slot = None;
        match c {
            Store::Inventory(p) => self.on_inventory(p, |c, defs, ctx| {
                c.remove(Some(&handle), slot, fire, defs, ctx)
            }),
            Store::Burden(b) => self.on_burden(b, |c, defs, ctx| {
                c.remove(Some(&handle), slot, fire, defs, ctx)
            }),
        }
    }
    fn to_array(&mut self, c: &Store) -> Result<Vec<Option<Item>>> {
        self.on_store(c, |c| {
            let items = c.items();
            let items = items.read();
            items
                .iter()
                .enumerate()
                .map(|(slot, item)| item.as_ref().map(|h| item_of(h, slot as i32)))
                .collect()
        })
    }
    fn get(&mut self, c: &Store, slot: i32) -> Result<Option<Item>> {
        self.on_store(c, |c| c.get(slot).map(|h| item_of(&h, slot)))
    }
    fn capacity(&mut self, c: &Store) -> Result<i32> {
        self.on_store(c, |c| c.capacity())
    }
    fn item_count(&mut self, c: &Store) -> Result<i32> {
        self.on_store(c, |c| c.count())
    }
    fn is_empty(&mut self, c: &Store) -> Result<bool> {
        self.on_store(c, |c| c.empty())
    }
    fn clear(&mut self, c: &Store) -> Result<()> {
        match c {
            Store::Inventory(p) => self.on_inventory(p, |c, defs, ctx| c.clear(true, defs, ctx)),
            Store::Burden(b) => self.on_burden(b, |c, defs, ctx| c.clear(true, defs, ctx)),
        }
    }
    fn shift(&mut self, c: &Store) -> Result<()> {
        match c {
            Store::Inventory(p) => self.on_inventory(p, |c, defs, ctx| c.shift(defs, ctx)),
            Store::Burden(b) => self.on_burden(b, |c, defs, ctx| c.shift(defs, ctx)),
        }
    }
    fn refresh(&mut self, c: &Store) -> Result<()> {
        match c {
            Store::Inventory(p) => self.on_inventory(p, |c, defs, ctx| c.refresh(None, defs, ctx)),
            Store::Burden(b) => self.on_burden(b, |c, defs, ctx| c.refresh(None, defs, ctx)),
        }
    }
    fn update(&mut self, c: &Store) -> Result<()> {
        match c {
            Store::Inventory(p) => self.on_inventory(p, |c, defs, ctx| c.update(None, defs, ctx)),
            Store::Burden(b) => self.on_burden(b, |c, defs, ctx| c.update(None, defs, ctx)),
        }
    }
    fn free_slots(&mut self, c: &Store) -> Result<i32> {
        self.on_store(c, |c| c.free_slots())
    }
    fn has_space_for(&mut self, c: &Store, item: &Item) -> Result<bool> {
        // Container.hasSpaceFor(item): the amount fits its maximumAdd.
        let handle = self.item_handle(item);
        self.on_store(c, |c| c.has_space_for(Some(&handle)))?
            .map_err(bind)
    }
    fn contains(&mut self, c: &Store, id: i32, amount: i32) -> Result<bool> {
        self.on_store(c, |c| c.contains(id, amount))
    }
    fn contains_one(&mut self, c: &Store, id: i32) -> Result<bool> {
        self.on_store(c, |c| c.contains_one_id(id))
    }
    fn parse_container(&mut self, c: &Store, data: &Json) -> Result<()> {
        let Store::Burden(b) = c else {
            return Err(Error::Cast);
        };
        let defs = self.inner.items.clone();
        let mut b = b.clone();
        b.parse(&json_value(data), &defs).map_err(bind)
    }
    fn saved_container(&mut self, c: &Store) -> Result<NativeContainer> {
        match c {
            Store::Burden(b) => Ok(b.clone()),
            Store::Inventory(_) => Err(Error::Cast),
        }
    }
    fn item_stackable(&mut self, id: i32) -> Result<bool> {
        Ok(self.inner.items.for_id(id).read().is_stackable())
    }
    fn item_tradeable(&mut self, id: i32) -> Result<bool> {
        let definition = self.inner.items.for_id(id);
        crate::inventory::item::definition_tradeable(&definition).map_err(bind)
    }
    fn item_bankable(&mut self, id: i32) -> Result<bool> {
        // getConfiguration(BANKABLE, true): absent or null is the default.
        use crate::definitions::property::Property;
        let definition = self.inner.items.for_id(id);
        let definition = definition.read();
        match definition
            .handlers
            .get(crate::definitions::item_config::constants::BANKABLE)
        {
            None | Some(Property::Null) => Ok(true),
            Some(Property::Bool(value)) => Ok(*value),
            Some(_) => Err(Error::Cast),
        }
    }
    fn item_value(&mut self, item: &Item) -> Result<i32> {
        // Item.getValue() is a long; the one caller compares it with 50000,
        // so a value past the int range answers i32::MAX.
        let value = NativeItem::new(item.id, item.amount, 0, &self.inner.items)
            .value(&self.inner.items)
            .map_err(bind)?;
        Ok(value.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32)
    }
    fn item_name(&mut self, item: &Item) -> Result<String> {
        // Item.getName(): the definition's name (null for none).
        self.inner
            .items
            .for_id(item.id)
            .read()
            .name
            .clone()
            .ok_or(Error::Null)
    }
    fn item_definition_name(&mut self, id: i32) -> Result<String> {
        // ItemDefinition.forId(id).getName(): `Definition.name` starts as
        // "null" (a fresh definition for an id outside the map too).
        Ok(self
            .inner
            .items
            .for_id(id)
            .read()
            .name
            .clone()
            .unwrap_or_else(|| "null".into()))
    }
    fn ground_item(
        &mut self,
        item: &Item,
        location: Option<Loc>,
        decay: i32,
        owner: &P,
    ) -> Result<()> {
        // GroundItemManager.create(new GroundItem(item, location, decay, owner)).
        let input = self.item_handle(item);
        let location = location.map(|[x, y, z]| Location::new(x, y, z));
        let owner = owner.0.clone();
        super::ground_items::World::with(self, |w| {
            let manager = w.ground.manager.clone();
            let ground =
                crate::world::ground_item::construct(w, &input, location, decay, Some(owner))?;
            crate::world::ground_manager::create(w, &manager, Some(ground)).map(|_| ())
        })
        .map_err(bind)?;
        self.drain_all();
        Ok(())
    }

    // ---- content: pouches, scrolls and the familiar classes
    fn pouch(&mut self, id: i32) -> Result<Option<Pouch>> {
        Ok(pouches::get(id))
    }
    fn scroll(&mut self, pouch_id: i32) -> Result<Option<Scroll>> {
        // SummoningScroll.forPouch (world::summoning::data).
        Ok(
            crate::world::summoning::data::scroll_for_pouch(pouch_id).map(|s| Scroll {
                item_id: s.item_id,
                experience: s.experience,
            }),
        )
    }
    fn construct(
        &mut self,
        prototype: &Familiar<Self>,
        owner: &P,
        id: i32,
    ) -> Result<Familiar<Self>> {
        construct_class(self, prototype.class(), Some(owner.clone()), id)
    }
    fn special_move(
        &mut self,
        familiar: &Familiar<Self>,
        special: &FamiliarSpecial<Self>,
    ) -> Result<bool> {
        let Class::Content(class) = familiar.class() else {
            return refuse("Pet.specialMove");
        };
        let mut host = specials::SpecialHost {
            live: self,
            familiar: Some(familiar.clone()),
            removed: None,
            handler: None,
        };
        // An inventory item as the node (the 662 packet on an item) comes
        // with no entity node and the item (with its slot).
        if let (None, Some(item)) = (special.node.as_ref(), special.item) {
            let node = sp::items::ItemNode {
                id: item.id,
                amount: item.amount,
                slot: item.slot,
            };
            return match sp::special_move_on_item(&mut host, class, node) {
                Some(result) => result.map_err(specials::to_framework),
                None => refuse(
                    "Familiar.executeSpecialMove with an item for a class whose special takes none",
                ),
            };
        }
        sp::special_move(&mut host, class, special.node.as_ref()).map_err(specials::to_framework)
    }
    fn start_following_override(&mut self, familiar: &Familiar<Self>) -> Result<bool> {
        // SpiritWolfNPC.startFollowing: nothing during the cutscene.
        if self.wolf_cutscene_base(familiar.npc().node()).is_some() {
            return Ok(true);
        }
        // BeaverNPC.startFollowing: nothing while it multi-chops.
        let Class::Content(class) = familiar.class() else {
            return Ok(false);
        };
        Ok(sp::scenery::start_following_override(
            class,
            familiar.class_field(sp::scenery::MULTI_CHOP),
        ))
    }
    fn spawn_location_override(
        &mut self,
        familiar: &Familiar<Self>,
    ) -> Result<Option<Option<Loc>>> {
        // SpiritWolfNPC.getSpawnLocation: cutscene.getBase().transform(44, 52, 1).
        Ok(match self.wolf_cutscene_base(familiar.npc().node()) {
            None => None,
            Some(base) => {
                let base = base.ok_or(Error::Null)?;
                Some(Some(crate::world::summoning::fluffy::transform(
                    base, 44, 52, 1,
                )))
            }
        })
    }
    fn call_override(&mut self, familiar: &Familiar<Self>) -> Result<Option<bool>> {
        // SpiritWolfNPC.call: true during the cutscene.
        Ok(self.wolf_cutscene_base(familiar.npc().node()).map(|_| true))
    }
    fn init_after(&mut self, familiar: &Familiar<Self>) -> Result<()> {
        // SpiritWolfNPC.init: during the cutscene, the teleport location
        // and the facing.
        let Some(base) = self.wolf_cutscene_base(familiar.npc().node()) else {
            return Ok(());
        };
        let base = base.ok_or(Error::Null)?;
        let npc = familiar.npc();
        let at = crate::world::summoning::fluffy::transform(base, 44, 52, 1);
        fm::Host::set_teleport_location(self, &npc, at)?;
        let [x, y, z] = crate::world::summoning::fluffy::transform(base, 42, 53, 1);
        self.npc_face_location(
            npc.node(),
            Some(crate::world::doors::Location::new(x, y, z)),
        )
        .map(|_| ())
        .map_err(bind)
    }
    fn ids(&mut self, familiar: &Familiar<Self>) -> Result<Vec<i32>> {
        match familiar.class() {
            Class::Content(class) => Ok(class.construction().ids.to_vec()),
            Class::Pet => refuse("Pet.getIds"),
        }
    }
    fn configure(&mut self, familiar: &Familiar<Self>) -> Result<()> {
        // Familiar.configureFamiliar(): the base's empty body, but for the
        // classes whose plugins are not ported (their option or use-with
        // handler is then not installed; named once at boot).
        if let Class::Content(class) = familiar.class()
            && let Some(use_handler) = sp::plugins::use_handler(class)
        {
            // UseWithHandler.addHandler(id, NPC_TYPE, new UseWithHandler(items) {..}),
            // or ClassScanner.definePlugin(handler) whose newInstance adds it
            // to each key: one more handler object on each key each time
            // (configureFamiliar runs for each of the class's ids).
            let handler = crate::definitions::item::Shared::new(
                crate::world::packet_handlers::use_with::HandlerData {
                    name: use_handler.name.to_owned(),
                    allowed_nodes: Some(use_handler.items.to_vec()),
                    dynamic: false,
                    handler: specials::USE_WITH_HANDLER,
                },
            );
            for &(id, kind) in use_handler.keys {
                self.item_actions
                    .use_handlers
                    .add_handler(id, kind, &handler);
            }
            if class == sp::Class::CompostMound {
                // Then CompostMoundDialogue unless 6872 already has one.
                self.configure_compost_dialogue().map_err(Error::Binding)?;
            }
            return Ok(());
        }
        if let Class::Content(class) = familiar.class()
            && let Some((name, option, key)) = sp::plugins::option_handler(class)
        {
            let key_name = format!("option:{option}");
            match key {
                // ClassScanner.definePlugin(handler): its newInstance puts
                // the handler into the class's NPC definitions.
                sp::plugins::OptionKey::Definitions(ids) => {
                    for &id in ids {
                        self.put_content_npc_handler(id, &key_name, name);
                    }
                }
                // NPCDefinition.setOptionHandler(option, handler): a new
                // handler object each time.
                sp::plugins::OptionKey::Global => {
                    self.set_content_npc_option_handler(option, name);
                }
            }
            return Ok(());
        }
        Ok(())
    }
    fn text(&mut self, familiar: &Familiar<Self>) -> Result<String> {
        // Familiar.getText(): the class's override, or the base's "".
        match familiar.class() {
            Class::Content(class) => {
                let mut host = specials::SpecialHost {
                    live: self,
                    familiar: Some(familiar.clone()),
                    removed: None,
                    handler: None,
                };
                sp::text(&mut host, class).map_err(specials::to_framework)
            }
            Class::Pet => Ok(String::new()),
        }
    }
    fn familiar_tick(&mut self, familiar: &Familiar<Self>) -> Result<()> {
        // handleFamiliarTick(): the class's body (the base's is empty; a
        // pet has no class).
        let Class::Content(class) = familiar.class() else {
            return Ok(());
        };
        let mut host = specials::SpecialHost {
            live: self,
            familiar: Some(familiar.clone()),
            removed: None,
            handler: None,
        };
        sp::familiar_tick(&mut host, class).map_err(specials::to_framework)
    }
    fn adjust_player_battle(
        &mut self,
        familiar: &Familiar<Self>,
        state: &mut BattleState<Live>,
    ) -> Result<()> {
        // adjustPlayerBattle(state): the class's body (the base's is empty).
        let Class::Content(class) = familiar.class() else {
            return Ok(());
        };
        let battle = sp::Battle {
            style: state.style.map(|s| match s {
                CombatStyle::Melee => sp::Style::Melee,
                CombatStyle::Range => sp::Style::Range,
                CombatStyle::Magic => sp::Style::Magic,
            }),
            weapon: state.weapon.as_ref().map(|w| (w.id, w.name.clone())),
            victim: state.victim.clone(),
        };
        let mut host = specials::SpecialHost {
            live: self,
            familiar: Some(familiar.clone()),
            removed: None,
            handler: None,
        };
        sp::adjust_player_battle(&mut host, class, &battle).map_err(specials::to_framework)
    }
    fn forager_random(&mut self, familiar: &Familiar<Self>) -> Result<i32> {
        match familiar.class() {
            Class::Content(class) if class.is_forager() => Ok(class.forager_random()),
            _ => Err(Error::Cast),
        }
    }
    fn produced(&mut self, familiar: &Familiar<Self>, item: &Item) -> Result<()> {
        let Class::Content(class) = familiar.class() else {
            return Ok(());
        };
        let mut host = specials::SpecialHost {
            live: self,
            familiar: Some(familiar.clone()),
            removed: None,
            handler: None,
        };
        sp::produced(&mut host, class, *item).map_err(specials::to_framework)
    }
    fn allowed_override(
        &mut self,
        familiar: &Familiar<Self>,
        _owner: &P,
        item: &Item,
    ) -> Result<bool> {
        let Class::Content(class) = familiar.class() else {
            return Ok(true);
        };
        let mut host = specials::SpecialHost {
            live: self,
            familiar: Some(familiar.clone()),
            removed: None,
            handler: None,
        };
        sp::allowed(&mut host, class, *item).map_err(specials::to_framework)
    }
    fn visualize_override(&mut self, familiar: &Familiar<Self>) -> Result<bool> {
        let Class::Content(class) = familiar.class() else {
            return Ok(false);
        };
        let mut host = specials::SpecialHost {
            live: self,
            familiar: Some(familiar.clone()),
            removed: None,
            handler: None,
        };
        sp::visualize_override(&mut host, class).map_err(specials::to_framework)
    }
    fn log(&mut self, origin: Origin<'_, Self>, level: LogLevel, message: &str) -> Result<()> {
        let class = match origin {
            Origin::Pets => "Pets",
            Origin::Familiar(f) => f.class().name(),
        };
        self.inner.log_line(format!("{class} {level:?} {message}"));
        Ok(())
    }
}

impl Live {
    /// The familiar's NPC fields the NPC kernel's `handleTickActions` reads,
    /// made inert: `Familiar` replaces that method.
    fn familiar_npc_inert(&mut self, npc: &P) {
        if let Some(row) = self.inner.npcs.rows.get(&npc.node()) {
            let mut f = row.brain.fields.write();
            f.walks = false;
            f.radius = 0;
            f.aggressive = false;
            f.no_spawn_return = true;
            f.force_talk = None;
        }
    }
    /// Entity.isRenderable() of an NPC.
    fn npc_renderable(&mut self, npc: &P) -> bool {
        let repository = self.repository.clone();
        repository.renderable_npcs().contains(npc)
    }
}

/// The save's JSON-simple value as the container parser reads it.
fn json_value(json: &Json) -> serde_json::Value {
    use serde_json::Value;
    match json {
        Json::Null => Value::Null,
        Json::Bool(v) => Value::Bool(*v),
        Json::Int(v) => (*v).into(),
        Json::Double(v) => serde_json::Number::from_f64(*v).map_or_else(
            || Value::String(rs09_game_core::java_double::format(*v)),
            Value::Number,
        ),
        Json::Text(v) => Value::String(v.clone()),
        Json::Array(values) => Value::Array(values.iter().map(json_value).collect()),
        Json::Object(entries) => Value::Object(
            entries
                .iter()
                .map(|(k, v)| (k.clone(), json_value(v)))
                .collect(),
        ),
    }
}

/// FamiliarNPCOptionPlugin's `handle(player, node, option)` reached by the
/// legacy arrival, run with the whole world.
#[derive(Clone)]
pub struct NpcHandlerCall {
    pub player: NodeHandle,
    pub npc: NodeHandle,
    pub option: String,
}

impl Live {
    /// Runs a deferred FamiliarNPCOptionPlugin call; `false` sends the
    /// legacy arrival's "Nothing interesting happens."
    pub fn run_familiar_npc_handler(&mut self, call: NpcHandlerCall) {
        let p = P(call.player.clone());
        if !self.inner.players.contains_key(&p.node()) {
            return;
        }
        let npc = P(call.npc.clone());
        match self.familiar_npc_option(&p, &npc, &call.option) {
            Ok(true) => {}
            Ok(false) => {
                let _ = self
                    .inner
                    .message(&p, crate::world::legacy_interaction::NOTHING);
            }
            Err(e) => self
                .inner
                .log_line(format!("FamiliarNPCOptionPlugin failed: {e:?}")),
        }
        self.inner.drain(&p);
    }
}

impl super::inner::Inner {
    /// The familiar half of `FamiliarManager.isUsingSummoning()`:
    /// `hasFamiliar() && !(familiar instanceof Pet)`.
    pub fn familiar_summoning(&self, node: Node) -> bool {
        self.familiars
            .managers
            .get(&node)
            .and_then(|m| m.familiar())
            .is_some_and(|f| !f.is_pet())
    }
}
