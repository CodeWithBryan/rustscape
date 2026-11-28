//! The entities' event hooks in the live world: one `Entity.hooks` map per
//! entity (world/entity_events), holding every hook the engine registers
//! here, and `Entity.dispatch` at the original's dispatch sites.
//!
//! The hooks the live world can register are the engine's own:
//! DialogueLabeller.afterClose's close hook (world/dialogue_dsl), the
//! SkillRestore and SpellbookSwap timers' hooks (timers::content) and
//! DarkZone's UsedWith hook (world/dark_zone). Content registers its hooks
//! from login listeners (the diaries, slayer, hunter, jobs), quests,
//! cutscenes and random events, none of which is ported: those
//! registrations are refused or skipped by name where they would happen
//! (`GameWorld.loginListeners` in host.rs), so a dispatch reaches exactly
//! the hooks this world holds, as the original's would with that content
//! absent.
//!
//! Dispatch runs from [`Live::entity_event`] where the whole world is at
//! hand, and from [`Inner::entity_event`] or [`dispatch_hooks`] at sites inside a
//! library host that holds only `Inner` or some of its parts. A hook whose body needs the whole world met at
//! such a site is refused by name; none of the hooks above is registered for
//! the classes those sites dispatch (interface open/close, experience, level
//! changes).
use super::{P, host::Live, inner::Inner, timers::NoDialogue};
use crate::{
    timers::content::{self, Hook as TimerHook},
    world::{
        dark_zone,
        dialogue_dsl::CloseHook,
        entity_events::{self as ev, EventClass, Hooks},
        player_walk::{Node, NodeHandle},
        prayer::PrayerType,
        spells::book::SpellBook,
        zones::Zone,
    },
};
use std::collections::HashMap;

/// A hook the live world holds.
#[derive(Clone)]
pub enum LiveHook {
    /// DialogueLabeller.afterClose's `EventHook<DialogueCloseEvent>`.
    DialogueClose(CloseHook<Live>),
    /// A hook of the SkillRestore or SpellbookSwap timer.
    Timer(TimerHook),
    /// DarkZone itself (`entity.hook(Event.getUsedWith(), this)`).
    DarkZone(Zone<Live>),
}

impl ev::Hook for LiveHook {
    fn same(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::DialogueClose(a), Self::DialogueClose(b)) => a.same(b),
            (Self::Timer(a), Self::Timer(b)) => a.same(b),
            (Self::DarkZone(a), Self::DarkZone(b)) => a.same(b),
            _ => false,
        }
    }
}

impl LiveHook {
    fn name(&self) -> &'static str {
        match self {
            Self::DialogueClose(_) => "DialogueLabeller's close hook",
            Self::Timer(TimerHook::PrayerActivated | TimerHook::PrayerDeactivated) => {
                "SkillRestore's prayer hook"
            }
            Self::Timer(_) => "SpellbookSwap's hook",
            Self::DarkZone(_) => "DarkZone's UsedWith hook",
        }
    }
}

/// `Entity.hooks` of every entity, by node.
pub type EntityHooks = HashMap<Node, Hooks<EventClass, LiveHook>>;

/// An event the live world dispatches, with the fields its sites have. The
/// fields of content objects (the dialogue plugin, the component, a target
/// node) are reduced to what identifies them: no hook here reads them.
#[derive(Clone, Debug)]
pub enum LiveEvent {
    ResourceProduced { item: i32, amount: i32 },
    NpcKill { npc: Node },
    BoneBury { bone: i32 },
    Teleport,
    LitFire { log: i32 },
    Interaction { option: String },
    ButtonClick { iface: i32, button: i32 },
    DialogueOpen,
    DialogueOptionSelection { stage: i32, option: i32 },
    DialogueClose,
    UseWith { used: i32, with: i32 },
    SelfDeath,
    Tick { ticks: i32 },
    PickUp { item: i32 },
    InterfaceOpen { component: i32 },
    InterfaceClose { component: Option<i32> },
    AttributeSet { key: String },
    AttributeRemove { key: String },
    SpellCast { book: SpellBook, spell: i32 },
    ItemEquip { item: i32, slot: i32 },
    ItemUnequip { item: i32, slot: i32 },
    ItemShopPurchase,
    ItemShopSell,
    DynamicSkillLevelChange { skill: i32, old: i32, new: i32 },
    PrayerPointsRecharge,
    XpGain { skill: i32, amount: f64 },
    PrayerActivated(PrayerType),
    PrayerDeactivated(PrayerType),
}

impl LiveEvent {
    /// `event.getClass()`.
    pub fn class(&self) -> EventClass {
        match self {
            Self::ResourceProduced { .. } => EventClass::ResourceProduced,
            Self::NpcKill { .. } => EventClass::NpcKill,
            Self::BoneBury { .. } => EventClass::BoneBury,
            Self::Teleport => EventClass::Teleport,
            Self::LitFire { .. } => EventClass::LitFire,
            Self::Interaction { .. } => EventClass::Interaction,
            Self::ButtonClick { .. } => EventClass::ButtonClick,
            Self::DialogueOpen => EventClass::DialogueOpen,
            Self::DialogueOptionSelection { .. } => EventClass::DialogueOptionSelection,
            Self::DialogueClose => EventClass::DialogueClose,
            Self::UseWith { .. } => EventClass::UseWith,
            Self::SelfDeath => EventClass::SelfDeath,
            Self::Tick { .. } => EventClass::Tick,
            Self::PickUp { .. } => EventClass::PickUp,
            Self::InterfaceOpen { .. } => EventClass::InterfaceOpen,
            Self::InterfaceClose { .. } => EventClass::InterfaceClose,
            Self::AttributeSet { .. } => EventClass::AttributeSet,
            Self::AttributeRemove { .. } => EventClass::AttributeRemove,
            Self::SpellCast { .. } => EventClass::SpellCast,
            Self::ItemEquip { .. } => EventClass::ItemEquip,
            Self::ItemUnequip { .. } => EventClass::ItemUnequip,
            Self::ItemShopPurchase => EventClass::ItemShopPurchase,
            Self::ItemShopSell => EventClass::ItemShopSell,
            Self::DynamicSkillLevelChange { .. } => EventClass::DynamicSkillLevelChange,
            Self::PrayerPointsRecharge => EventClass::PrayerPointsRecharge,
            Self::XpGain { .. } => EventClass::XpGain,
            Self::PrayerActivated(_) => EventClass::PrayerActivated,
            Self::PrayerDeactivated(_) => EventClass::PrayerDeactivated,
        }
    }

    /// The timers' form of an event their hooks listen for.
    fn timer_event(&self) -> Option<content::Event<NoDialogue>> {
        match self {
            Self::PrayerActivated(t) => Some(content::Event::PrayerActivated(*t)),
            Self::PrayerDeactivated(t) => Some(content::Event::PrayerDeactivated(*t)),
            Self::SpellCast { book, spell } => Some(content::Event::SpellCast {
                book: *book,
                spell: *spell,
            }),
            _ => None,
        }
    }
}

/// The timers' event classes.
pub fn timer_class(class: content::EventClass) -> EventClass {
    match class {
        content::EventClass::PrayerActivated => EventClass::PrayerActivated,
        content::EventClass::PrayerDeactivated => EventClass::PrayerDeactivated,
        content::EventClass::SpellCast => EventClass::SpellCast,
        content::EventClass::SpellbookChanged => EventClass::SpellbookChange,
        content::EventClass::DialogueClosed => EventClass::DialogueClose,
    }
}

fn refusal(hook: &LiveHook, event: &LiveEvent, site: &str) -> String {
    format!(
        "not ported in the live world: {} on {} {site}",
        hook.name(),
        event.class().simple_name()
    )
}

impl Inner {
    /// `Entity.hook(class, hook)`.
    pub fn hook_entity(&mut self, node: Node, class: EventClass, hook: LiveHook) {
        self.entity_hooks.entry(node).or_default().hook(class, hook);
    }
    /// `Entity.unhook(hook)`.
    pub fn unhook_entity(&mut self, node: Node, hook: &LiveHook) {
        if let Some(hooks) = self.entity_hooks.get_mut(&node) {
            hooks.unhook(hook);
        }
    }
    /// `Entity.dispatch(event)` at a site that holds only `Inner`.
    pub fn entity_event(&mut self, node: Node, event: LiveEvent) -> Result<(), String> {
        dispatch_hooks(&mut self.entity_hooks, node, event)
    }
}

/// A hook's failure, ending the dispatch: the dialogue library's errors stay
/// typed for the dialogue's caller.
pub enum EventError {
    Dialogue(crate::world::dialogue::Error),
    Message(String),
}

impl From<String> for EventError {
    fn from(s: String) -> Self {
        Self::Message(s)
    }
}

impl std::fmt::Debug for EventError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self, f)
    }
}

impl std::fmt::Display for EventError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Dialogue(e) => write!(f, "{e:?}"),
            Self::Message(s) => f.write_str(s),
        }
    }
}

impl Live {
    /// `Entity.dispatch(event)`.
    pub fn entity_event(
        &mut self,
        entity: &NodeHandle,
        event: LiveEvent,
    ) -> Result<(), EventError> {
        ev::dispatch(&mut LiveEvents(self, Hooks::default()), entity, &event)
    }
}

/// `Entity.dispatch(event)` at a site that holds only the hook maps (inside
/// a library host over `Inner`'s parts).
pub fn dispatch_hooks(hooks: &mut EntityHooks, node: Node, event: LiveEvent) -> Result<(), String> {
    ev::dispatch(&mut MapEvents(hooks, Hooks::default()), &node, &event)
}

/// The host over the hook maps alone; the empty map stands for an entity
/// that never hooked anything, so a dispatch adds no entry.
struct MapEvents<'a>(&'a mut EntityHooks, Hooks<EventClass, LiveHook>);

impl ev::Host for MapEvents<'_> {
    type Entity = Node;
    type Key = EventClass;
    type Hook = LiveHook;
    type Event = LiveEvent;
    type Error = String;

    fn key(&self, event: &LiveEvent) -> EventClass {
        event.class()
    }
    fn hooks(&mut self, node: &Node) -> Result<&mut Hooks<EventClass, LiveHook>, String> {
        Ok(match self.0.get_mut(node) {
            Some(hooks) => hooks,
            None => &mut self.1,
        })
    }
    fn process(&mut self, hook: &LiveHook, _: &Node, event: &LiveEvent) -> Result<(), String> {
        Err(refusal(hook, event, "from a site without the whole world"))
    }
}

struct LiveEvents<'a>(&'a mut Live, Hooks<EventClass, LiveHook>);

impl ev::Host for LiveEvents<'_> {
    type Entity = NodeHandle;
    type Key = EventClass;
    type Hook = LiveHook;
    type Event = LiveEvent;
    type Error = EventError;

    fn key(&self, event: &LiveEvent) -> EventClass {
        event.class()
    }
    fn hooks(
        &mut self,
        entity: &NodeHandle,
    ) -> Result<&mut Hooks<EventClass, LiveHook>, EventError> {
        Ok(match self.0.inner.entity_hooks.get_mut(&entity.node) {
            Some(hooks) => hooks,
            None => &mut self.1,
        })
    }
    fn process(
        &mut self,
        hook: &LiveHook,
        entity: &NodeHandle,
        event: &LiveEvent,
    ) -> Result<(), EventError> {
        let live = &mut *self.0;
        match (hook, event) {
            (LiveHook::DialogueClose(h), LiveEvent::DialogueClose) => {
                h.process(live, entity).map_err(EventError::Dialogue)
            }
            (LiveHook::DarkZone(_), LiveEvent::UseWith { used, with }) => {
                dark_zone::process_use_with(live, entity, *used, *with)
                    .map_err(|e| EventError::Message(format!("{e:?}")))
            }
            (LiveHook::Timer(h), _) => {
                let Some(timer_event) = event.timer_event() else {
                    return Err(refusal(
                        hook,
                        event,
                        "(SpellbookSwap: Lunar spells are not ported)",
                    )
                    .into());
                };
                live.with_timers(&P(entity.clone()), |natives, manager| {
                    content::process_hook(natives, manager, h, &timer_event)
                })
                .map_err(|e| EventError::Message(format!("{e:?}")))
            }
            // The original's hook bodies cast the event to their own class:
            // a hook stored under another class fails the cast.
            _ => Err(EventError::Message(format!(
                "ClassCastException: {} given {}",
                hook.name(),
                event.class().simple_name()
            ))),
        }
    }
}
