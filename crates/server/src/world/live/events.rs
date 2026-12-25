//! The entities' event hooks in the live world: one `Entity.hooks` map per
//! entity (world/entity_events), holding every hook the engine registers
//! here, and `Entity.dispatch` at the original's dispatch sites.
//!
//! The hooks the live world can register are the engine's own:
//! DialogueLabeller.afterClose's close hook (world/dialogue_dsl), the
//! SkillRestore and SpellbookSwap timers' hooks (timers::content) and
//! DarkZone's UsedWith hook (world/dark_zone). Content registers its hooks
//! from login listeners (the diaries, hunter; slayer's is bound in
//! super::slayer, the jobs' in super::items::jobs), quests,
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
use super::{P, host::Live, inner::Inner, timers::ClosedDialogue};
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
use rs09_protocol::game::Frame;
use std::collections::{BTreeMap, HashMap};

/// A hook the live world holds.
#[derive(Clone)]
pub enum LiveHook {
    /// DialogueLabeller.afterClose's `EventHook<DialogueCloseEvent>`.
    DialogueClose(CloseHook<Live>),
    /// A hook of the SkillRestore or SpellbookSwap timer.
    Timer(TimerHook),
    /// DarkZone itself (`entity.hook(Event.getUsedWith(), this)`).
    DarkZone(Zone<Live>),
    /// SlayerManager's `EventHook<NPCKillEvent>` (super::slayer).
    Slayer,
    /// JobManager's `EventHook<BoneBuryEvent>` and `EventHook<NPCKillEvent>`
    /// (super::items::jobs).
    JobsBoneBuried,
    JobsNpcKilled,
    /// The Kotlin Cutscene's `CUTSCENE_DEATH_HOOK` (super::activities).
    CutsceneDeath,
    /// LostCity's `DramenTreeHook` on `Event.Interacted` (one object for
    /// every player: the quest class's property).
    DramenTree,
    /// A test probe (`boot::Options::event_probe`, never set by
    /// `rs09-server`): one per class, telling the player each dispatch it
    /// reaches as a game message, so a test sees where a site dispatches.
    Probe(EventClass),
}

impl ev::Hook for LiveHook {
    fn same(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::DialogueClose(a), Self::DialogueClose(b)) => a.same(b),
            (Self::Timer(a), Self::Timer(b)) => a.same(b),
            (Self::DarkZone(a), Self::DarkZone(b)) => a.same(b),
            (Self::Probe(a), Self::Probe(b)) => a == b,
            (Self::Slayer, Self::Slayer) => true,
            (Self::CutsceneDeath, Self::CutsceneDeath) => true,
            (Self::DramenTree, Self::DramenTree) => true,
            (Self::JobsBoneBuried, Self::JobsBoneBuried) => false,
            (Self::JobsNpcKilled, Self::JobsNpcKilled) => false,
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
            Self::Probe(_) => "the test probe",
            Self::Slayer => "SlayerManager's NPCKilled hook",
            Self::JobsBoneBuried => "JobManager's BoneBuried hook",
            Self::JobsNpcKilled => "JobManager's NPCKilled hook",
            Self::CutsceneDeath => "Cutscene's death hook",
            Self::DramenTree => "LostCity's DramenTreeHook",
        }
    }
}

/// `Entity.hooks` of every entity, by node.
pub type EntityHooks = HashMap<Node, Hooks<EventClass, LiveHook>>;

/// An event the live world dispatches, with the fields its sites have. The
/// fields of content objects (the dialogue plugin, the component, a target
/// node) are reduced to what identifies them: no hook here reads them.
#[derive(Clone)]
pub enum LiveEvent {
    ResourceProduced {
        item: i32,
        amount: i32,
    },
    NpcKill {
        npc: Node,
    },
    BoneBury {
        bone: i32,
    },
    Teleport,
    /// `JobAssignmentEvent(jobType, employerNpc)`: the type's ordinal.
    JobAssignment {
        job_type: i32,
        npc: Node,
    },
    LitFire {
        log: i32,
    },
    LitLightSource {
        light: i32,
    },
    /// `InteractionEvent(target, option)`: the target's id where the site
    /// has it (`None` where it does not).
    Interaction {
        target: Option<i32>,
        option: String,
    },
    ButtonClick {
        iface: i32,
        button: i32,
    },
    DialogueOpen,
    DialogueOptionSelection {
        stage: i32,
        option: i32,
    },
    /// The closed dialogue plugin (`DialogueCloseEvent.dialogue`).
    DialogueClose(crate::world::dialogue::Plugin<Live>),
    UseWith {
        used: i32,
        with: i32,
    },
    SelfDeath,
    Tick {
        ticks: i32,
    },
    PickUp {
        item: i32,
    },
    InterfaceOpen {
        component: i32,
    },
    InterfaceClose {
        component: Option<i32>,
    },
    AttributeSet {
        key: String,
    },
    AttributeRemove {
        key: String,
    },
    SpellCast {
        book: SpellBook,
        spell: i32,
    },
    /// `SpellbookChangeEvent(old, new, source)` (MagicAltarListener).
    SpellbookChange {
        old: SpellBook,
        new: SpellBook,
        source: crate::world::spells::book::SpellbookChangeSource,
    },
    /// `ItemAlchemizationEvent(itemId, isHigh)` (ModernListeners.alchemize).
    ItemAlchemization {
        item: i32,
        high: bool,
    },
    ItemEquip {
        item: i32,
        slot: i32,
    },
    ItemUnequip {
        item: i32,
        slot: i32,
    },
    ItemShopPurchase,
    ItemShopSell,
    DynamicSkillLevelChange {
        skill: i32,
        old: i32,
        new: i32,
    },
    PrayerPointsRecharge,
    /// `SummoningPointsRechargeEvent(obelisk)`: the obelisk's id.
    SummoningPointsRecharge {
        obelisk: i32,
    },
    XpGain {
        skill: i32,
        amount: f64,
    },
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
            Self::JobAssignment { .. } => EventClass::JobAssignment,
            Self::LitFire { .. } => EventClass::LitFire,
            Self::LitLightSource { .. } => EventClass::LitLightSource,
            Self::Interaction { .. } => EventClass::Interaction,
            Self::ButtonClick { .. } => EventClass::ButtonClick,
            Self::DialogueOpen => EventClass::DialogueOpen,
            Self::DialogueOptionSelection { .. } => EventClass::DialogueOptionSelection,
            Self::DialogueClose(_) => EventClass::DialogueClose,
            Self::UseWith { .. } => EventClass::UseWith,
            Self::SelfDeath => EventClass::SelfDeath,
            Self::Tick { .. } => EventClass::Tick,
            Self::PickUp { .. } => EventClass::PickUp,
            Self::InterfaceOpen { .. } => EventClass::InterfaceOpen,
            Self::InterfaceClose { .. } => EventClass::InterfaceClose,
            Self::AttributeSet { .. } => EventClass::AttributeSet,
            Self::AttributeRemove { .. } => EventClass::AttributeRemove,
            Self::SpellCast { .. } => EventClass::SpellCast,
            Self::SpellbookChange { .. } => EventClass::SpellbookChange,
            Self::ItemAlchemization { .. } => EventClass::ItemAlchemization,
            Self::ItemEquip { .. } => EventClass::ItemEquip,
            Self::ItemUnequip { .. } => EventClass::ItemUnequip,
            Self::ItemShopPurchase => EventClass::ItemShopPurchase,
            Self::ItemShopSell => EventClass::ItemShopSell,
            Self::DynamicSkillLevelChange { .. } => EventClass::DynamicSkillLevelChange,
            Self::PrayerPointsRecharge => EventClass::PrayerPointsRecharge,
            Self::SummoningPointsRecharge { .. } => EventClass::SummoningPointsRecharge,
            Self::XpGain { .. } => EventClass::XpGain,
            Self::PrayerActivated(_) => EventClass::PrayerActivated,
            Self::PrayerDeactivated(_) => EventClass::PrayerDeactivated,
        }
    }

    /// The probe's text: the class and the fields the site gave.
    pub fn describe(&self) -> String {
        let fields = match self {
            Self::ResourceProduced { item, amount } => format!(" {item} {amount}"),
            Self::NpcKill { npc } => format!(" {npc}"),
            Self::BoneBury { bone } => format!(" {bone}"),
            Self::JobAssignment { job_type, npc } => format!(" {job_type} {npc}"),
            Self::LitFire { log } => format!(" {log}"),
            Self::LitLightSource { light } => format!(" {light}"),
            Self::Interaction { option, .. } => format!(" {option}"),
            Self::ButtonClick { iface, button } => format!(" {iface} {button}"),
            Self::DialogueOptionSelection { stage, option } => format!(" {stage} {option}"),
            Self::UseWith { used, with } => format!(" {used} {with}"),
            Self::Tick { ticks } => format!(" {ticks}"),
            Self::PickUp { item } => format!(" {item}"),
            Self::InterfaceOpen { component } => format!(" {component}"),
            Self::InterfaceClose { component } => match component {
                Some(c) => format!(" {c}"),
                None => " null".into(),
            },
            Self::AttributeSet { key } | Self::AttributeRemove { key } => format!(" {key}"),
            Self::SpellCast { book, spell } => format!(" {book:?} {spell}"),
            Self::SpellbookChange { old, new, source } => format!(" {old:?} {new:?} {source:?}"),
            Self::ItemAlchemization { item, high } => format!(" {item} {high}"),
            Self::ItemEquip { item, slot } | Self::ItemUnequip { item, slot } => {
                format!(" {item} {slot}")
            }
            Self::DynamicSkillLevelChange { skill, old, new } => format!(" {skill} {old} {new}"),
            Self::XpGain { skill, amount } => format!(" {skill} {amount}"),
            Self::SummoningPointsRecharge { obelisk } => format!(" {obelisk}"),
            Self::PrayerActivated(t) | Self::PrayerDeactivated(t) => format!(" {t:?}"),
            Self::Teleport
            | Self::DialogueOpen
            | Self::DialogueClose(_)
            | Self::SelfDeath
            | Self::ItemShopPurchase
            | Self::ItemShopSell
            | Self::PrayerPointsRecharge => String::new(),
        };
        format!("[event] {}{fields}", self.class().simple_name())
    }

    /// The timers' form of an event their hooks listen for. The dialogue's
    /// ids are read here, when the hook runs (`event.dialogue.ids`).
    fn timer_event(
        &self,
        live: &mut Live,
    ) -> Result<Option<content::Event<ClosedDialogue>>, EventError> {
        Ok(match self {
            Self::DialogueClose(plugin) => Some(content::Event::DialogueClose(ClosedDialogue {
                ids: plugin.ids(live).map_err(EventError::Dialogue)?,
            })),
            Self::PrayerActivated(t) => Some(content::Event::PrayerActivated(*t)),
            Self::PrayerDeactivated(t) => Some(content::Event::PrayerDeactivated(*t)),
            Self::SpellCast { book, spell } => Some(content::Event::SpellCast {
                book: *book,
                spell: *spell,
            }),
            Self::SpellbookChange { old, new, source } => Some(content::Event::SpellbookChange {
                old: *old,
                new: *new,
                source: *source,
            }),
            _ => None,
        })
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
    /// Hooks the test probe on every class but Tick for a player named in
    /// `boot::Options::event_probe` (at Entity.init, beside SkillRestore).
    pub fn hook_probe(&mut self, node: Node, name: &str) {
        if !self
            .event_probe
            .iter()
            .any(|n| n.eq_ignore_ascii_case(name))
        {
            return;
        }
        for class in EventClass::ALL {
            if class != EventClass::Tick {
                self.hook_entity(node, class, LiveHook::Probe(class));
            }
        }
    }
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
        let class = event.class();
        let Inner {
            entity_hooks,
            frames,
            ..
        } = self;
        dispatch_hooks(entity_hooks, frames, node, class, || event)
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
        if !has_list(&self.inner.entity_hooks, entity.node, event.class()) {
            return Ok(());
        }
        ev::dispatch(&mut LiveEvents(self, Hooks::default()), entity, &event)
    }
}

/// Whether the entity has a list for the class: without one a dispatch
/// does nothing, so hot sites (the tick, interactions) build no event.
pub fn has_list(hooks: &EntityHooks, node: Node, class: EventClass) -> bool {
    hooks.get(&node).is_some_and(|h| h.list(&class).is_some())
}

/// `Entity.dispatch(event)` at a site that holds only the hook maps (inside
/// a library host over `Inner`'s parts). The event is built only when the
/// entity has a list for its class.
pub fn dispatch_hooks(
    hooks: &mut EntityHooks,
    frames: &mut BTreeMap<Node, Vec<Frame>>,
    node: Node,
    class: EventClass,
    event: impl FnOnce() -> LiveEvent,
) -> Result<(), String> {
    if !has_list(hooks, node, class) {
        return Ok(());
    }
    let event = event();
    debug_assert_eq!(event.class(), class);
    ev::dispatch(
        &mut MapEvents(hooks, frames, Hooks::default()),
        &node,
        &event,
    )
}

/// The probe's game message (`MESSAGE_GAME`, opcode 70), as Inner::message
/// writes it.
fn probe_frame(text: &str) -> Result<Frame, String> {
    let mut w = rs09_protocol::buffer::Writer::new();
    w.pjstr(text.as_bytes()).map_err(|e| format!("{e:?}"))?;
    Ok(Frame {
        opcode: 70,
        payload: w.into_vec(),
    })
}

/// The host over the hook maps alone; the empty map stands for an entity
/// that never hooked anything, so a dispatch adds no entry.
struct MapEvents<'a>(
    &'a mut EntityHooks,
    &'a mut BTreeMap<Node, Vec<Frame>>,
    Hooks<EventClass, LiveHook>,
);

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
            None => &mut self.2,
        })
    }
    fn process(&mut self, hook: &LiveHook, node: &Node, event: &LiveEvent) -> Result<(), String> {
        if let LiveHook::Probe(_) = hook {
            let frame = probe_frame(&event.describe())?;
            self.1.entry(*node).or_default().push(frame);
            return Ok(());
        }
        // DramenTreeHook's first test reads only the event: any other
        // interaction does nothing, wherever it is dispatched.
        if let (LiveHook::DramenTree, LiveEvent::Interaction { target, option }) = (hook, event)
            && !dramen_tree_event(*target, option)
        {
            return Ok(());
        }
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
            (LiveHook::DialogueClose(h), LiveEvent::DialogueClose(_)) => {
                h.process(live, entity).map_err(EventError::Dialogue)
            }
            (LiveHook::Probe(_), _) => {
                let p = P(entity.clone());
                live.inner
                    .message(&p, &event.describe())
                    .map_err(|e| EventError::Message(format!("{e:?}")))
            }
            (LiveHook::Slayer, LiveEvent::NpcKill { npc }) => live
                .slayer_kill(&P(entity.clone()), *npc)
                .map_err(|e| EventError::Message(format!("SlayerManager.process: {e:?}"))),
            (LiveHook::CutsceneDeath, LiveEvent::SelfDeath) => live
                .cutscene_death_hook(entity)
                .map_err(EventError::Message),
            (LiveHook::JobsBoneBuried, LiveEvent::BoneBury { bone }) => live
                .jobs_bone_buried(&P(entity.clone()), *bone)
                .map_err(EventError::Message),
            (LiveHook::JobsNpcKilled, LiveEvent::NpcKill { npc }) => live
                .jobs_npc_killed(&P(entity.clone()), *npc)
                .map_err(EventError::Message),
            (LiveHook::DramenTree, LiveEvent::Interaction { target, option }) => {
                if !dramen_tree_event(*target, option) {
                    return Ok(());
                }
                live.dramen_tree_hook(&P(entity.clone()), *target, option)
                    .map_err(|e| EventError::Message(format!("DramenTreeHook.process: {e}")))
            }
            (LiveHook::DarkZone(_), LiveEvent::UseWith { used, with }) => {
                dark_zone::process_use_with(live, entity, *used, *with)
                    .map_err(|e| EventError::Message(format!("{e:?}")))
            }
            (LiveHook::Timer(h), _) => {
                let Some(timer_event) = event.timer_event(live)? else {
                    // A timer's hook stored under a class whose events it
                    // cannot take: its cast fails.
                    return Err(EventError::Message(format!(
                        "ClassCastException: {} given {}",
                        hook.name(),
                        event.class().simple_name()
                    )));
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

/// Whether `DramenTreeHook`'s test (`event.target.id == DRAMEN_TREE_1292 &&
/// event.option == "chop down"`) can pass: an unknown target with that
/// option counts as passing, so its body is refused rather than skipped.
fn dramen_tree_event(target: Option<i32>, option: &str) -> bool {
    use crate::world::content::lumbridge::lost_city::DRAMEN_TREE;
    option == "chop down" && target.is_none_or(|t| t == DRAMEN_TREE)
}
