//! The original's entity event hooks: `Entity.hook`, `Entity.unhook` and
//! `Entity.dispatch` (core/game/node/entity/Entity.java) over the event
//! classes of core/game/event/Events.kt.
//!
//! An entity keeps `HashMap<Class<?>, ArrayList<EventHook>> hooks`:
//!
//! * `hook(class, hook)` appends the hook to that class's list unless the list
//!   already `contains` it (reference identity: no hook class overrides
//!   `equals`), and stores the list under the class even when nothing was
//!   added. `hook(event, hook)` is `hook(event.getClass(), hook)`.
//! * `unhook(hook)` removes the hook's first occurrence from every list. A
//!   list it empties stays in the map.
//! * `dispatch(event)` looks up the event's exact class (a key is never a
//!   supertype of another), copies that list and runs every hook of the copy
//!   in order: a hook unhooked by an earlier one still runs, a hook added
//!   during the dispatch does not, and a failing hook ends the dispatch with
//!   its failure (`ArrayList.forEach` does not catch).
//!
//! The map's iteration order is visible only to `unhook`, which removes by
//! identity without calling into content, so it is not observable; the lists
//! keep their insertion order. Hooks are host values compared by
//! [`Hook::same`]; the host runs their bodies.
//!
//! Verified against the original members by `cargo xtask
//! entity-events-oracle` (docs/entity-events.md).
use std::collections::HashMap;
use std::hash::Hash;

/// The event classes of core/game/event/Events.kt, in declaration order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum EventClass {
    ResourceProduced,
    NpcKill,
    BoneBury,
    Teleport,
    LitFire,
    LitLightSource,
    Interaction,
    ButtonClick,
    DialogueOpen,
    DialogueOptionSelection,
    DialogueClose,
    UseWith,
    SelfDeath,
    Tick,
    PickUp,
    InterfaceOpen,
    InterfaceClose,
    AttributeSet,
    AttributeRemove,
    SpellCast,
    SpellbookChange,
    ItemAlchemization,
    ItemEquip,
    ItemUnequip,
    ItemShopPurchase,
    ItemShopSell,
    JobAssignment,
    FairyRingDial,
    VarbitUpdate,
    DynamicSkillLevelChange,
    SummoningPointsRecharge,
    PrayerPointsRecharge,
    XpGain,
    PrayerActivated,
    PrayerDeactivated,
}

impl EventClass {
    /// Every class, in declaration order.
    pub const ALL: [EventClass; 35] = [
        Self::ResourceProduced,
        Self::NpcKill,
        Self::BoneBury,
        Self::Teleport,
        Self::LitFire,
        Self::LitLightSource,
        Self::Interaction,
        Self::ButtonClick,
        Self::DialogueOpen,
        Self::DialogueOptionSelection,
        Self::DialogueClose,
        Self::UseWith,
        Self::SelfDeath,
        Self::Tick,
        Self::PickUp,
        Self::InterfaceOpen,
        Self::InterfaceClose,
        Self::AttributeSet,
        Self::AttributeRemove,
        Self::SpellCast,
        Self::SpellbookChange,
        Self::ItemAlchemization,
        Self::ItemEquip,
        Self::ItemUnequip,
        Self::ItemShopPurchase,
        Self::ItemShopSell,
        Self::JobAssignment,
        Self::FairyRingDial,
        Self::VarbitUpdate,
        Self::DynamicSkillLevelChange,
        Self::SummoningPointsRecharge,
        Self::PrayerPointsRecharge,
        Self::XpGain,
        Self::PrayerActivated,
        Self::PrayerDeactivated,
    ];

    /// The class's simple name (`Class.getSimpleName`).
    pub fn simple_name(self) -> &'static str {
        match self {
            Self::ResourceProduced => "ResourceProducedEvent",
            Self::NpcKill => "NPCKillEvent",
            Self::BoneBury => "BoneBuryEvent",
            Self::Teleport => "TeleportEvent",
            Self::LitFire => "LitFireEvent",
            Self::LitLightSource => "LitLightSourceEvent",
            Self::Interaction => "InteractionEvent",
            Self::ButtonClick => "ButtonClickEvent",
            Self::DialogueOpen => "DialogueOpenEvent",
            Self::DialogueOptionSelection => "DialogueOptionSelectionEvent",
            Self::DialogueClose => "DialogueCloseEvent",
            Self::UseWith => "UseWithEvent",
            Self::SelfDeath => "SelfDeathEvent",
            Self::Tick => "TickEvent",
            Self::PickUp => "PickUpEvent",
            Self::InterfaceOpen => "InterfaceOpenEvent",
            Self::InterfaceClose => "InterfaceCloseEvent",
            Self::AttributeSet => "AttributeSetEvent",
            Self::AttributeRemove => "AttributeRemoveEvent",
            Self::SpellCast => "SpellCastEvent",
            Self::SpellbookChange => "SpellbookChangeEvent",
            Self::ItemAlchemization => "ItemAlchemizationEvent",
            Self::ItemEquip => "ItemEquipEvent",
            Self::ItemUnequip => "ItemUnequipEvent",
            Self::ItemShopPurchase => "ItemShopPurchaseEvent",
            Self::ItemShopSell => "ItemShopSellEvent",
            Self::JobAssignment => "JobAssignmentEvent",
            Self::FairyRingDial => "FairyRingDialEvent",
            Self::VarbitUpdate => "VarbitUpdateEvent",
            Self::DynamicSkillLevelChange => "DynamicSkillLevelChangeEvent",
            Self::SummoningPointsRecharge => "SummoningPointsRechargeEvent",
            Self::PrayerPointsRecharge => "PrayerPointsRechargeEvent",
            Self::XpGain => "XPGainEvent",
            Self::PrayerActivated => "PrayerActivatedEvent",
            Self::PrayerDeactivated => "PrayerDeactivatedEvent",
        }
    }

    /// The class of a simple name.
    pub fn from_simple_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.simple_name() == name)
    }
}

/// A registered `EventHook`: compared by reference identity, as
/// `ArrayList.contains` and `remove` compare hooks.
pub trait Hook: Clone {
    fn same(&self, other: &Self) -> bool;
}

/// `Entity.hooks`: one list per class key. `K` is the key (`Class<?>`; the
/// live world uses [`EventClass`]).
#[derive(Clone, Debug)]
pub struct Hooks<K, H> {
    lists: HashMap<K, Vec<H>>,
}

impl<K, H> Default for Hooks<K, H> {
    fn default() -> Self {
        Self {
            lists: HashMap::new(),
        }
    }
}

impl<K: Eq + Hash + Clone, H: Hook> Hooks<K, H> {
    /// `hook(Class<?> event, EventHook hook)`.
    pub fn hook(&mut self, class: K, hook: H) {
        let list = self.lists.entry(class).or_default();
        if !list.iter().any(|h| h.same(&hook)) {
            list.push(hook);
        }
    }

    /// `unhook(EventHook hook)`: the first occurrence leaves every list.
    pub fn unhook(&mut self, hook: &H) {
        for list in self.lists.values_mut() {
            if let Some(at) = list.iter().position(|h| h.same(hook)) {
                list.remove(at);
            }
        }
    }

    /// The copy `dispatch` runs: `None` when the class has no key.
    pub fn copy(&self, class: &K) -> Option<Vec<H>> {
        self.lists.get(class).cloned()
    }

    /// The class's list as stored (`None` without a key).
    pub fn list(&self, class: &K) -> Option<&[H]> {
        self.lists.get(class).map(Vec::as_slice)
    }

    /// Every key with its list, in no particular order (the original's is a
    /// HashMap over class identity).
    pub fn lists(&self) -> impl Iterator<Item = (&K, &[H])> {
        self.lists.iter().map(|(k, v)| (k, v.as_slice()))
    }

    pub fn is_empty(&self) -> bool {
        self.lists.is_empty()
    }
}

/// What `dispatch` needs from the world: the entity's hook map and the hook
/// bodies.
pub trait Host {
    type Entity;
    type Key: Eq + Hash + Clone;
    type Hook: Hook;
    type Event;
    type Error;

    /// `event.getClass()`.
    fn key(&self, event: &Self::Event) -> Self::Key;
    /// The entity's `hooks` field.
    fn hooks(
        &mut self,
        entity: &Self::Entity,
    ) -> Result<&mut Hooks<Self::Key, Self::Hook>, Self::Error>;
    /// `hook.process(entity, event)`.
    fn process(
        &mut self,
        hook: &Self::Hook,
        entity: &Self::Entity,
        event: &Self::Event,
    ) -> Result<(), Self::Error>;
}

/// `Entity.dispatch(Event)`.
pub fn dispatch<H: Host>(
    host: &mut H,
    entity: &H::Entity,
    event: &H::Event,
) -> Result<(), H::Error> {
    let key = host.key(event);
    let Some(copy) = host.hooks(entity)?.copy(&key) else {
        return Ok(());
    };
    for hook in &copy {
        host.process(hook, entity, event)?;
    }
    Ok(())
}

/// `Entity.hook(Class<?>, EventHook)`.
pub fn hook<H: Host>(
    host: &mut H,
    entity: &H::Entity,
    class: H::Key,
    hook: H::Hook,
) -> Result<(), H::Error> {
    host.hooks(entity)?.hook(class, hook);
    Ok(())
}

/// `Entity.hook(Event, EventHook)`: the event's class.
pub fn hook_event<H: Host>(
    host: &mut H,
    entity: &H::Entity,
    event: &H::Event,
    hook: H::Hook,
) -> Result<(), H::Error> {
    let class = host.key(event);
    host.hooks(entity)?.hook(class, hook);
    Ok(())
}

/// `Entity.unhook(EventHook)`.
pub fn unhook<H: Host>(host: &mut H, entity: &H::Entity, hook: &H::Hook) -> Result<(), H::Error> {
    host.hooks(entity)?.unhook(hook);
    Ok(())
}
