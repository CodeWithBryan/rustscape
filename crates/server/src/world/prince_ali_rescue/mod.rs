//! Prince Ali Rescue's content outside its quest class: the pinned
//! TollGateOptionPlugin (the Al Kharid toll gates), BorderGuardDialogue,
//! PrinceAliRescuePlugin (the prison door, the jail door and the border
//! guard's "talk-to" with its `getDestination`), WigDyePlugin, LadyKeliNPC,
//! LadyKeliDialogue, PrinceAliDialogue (with its two pulses), AggieDialogue
//! and RopeOnLadyKeli. The quest class itself is
//! `world::content::alkharid::prince_ali_rescue` (the quests corpus).
//!
//! Differential corpus: `fixtures/prince-ali-rescue`
//! (oracle/prince-ali-rescue), replayed by `tests/prince_ali_rescue.rs`
//! over this module with the oracle's declared state. Every outside call is
//! a [`Host`] method.

mod dialogues;
pub use dialogues::Talk;

pub const TOLL_CLASS: &str = "content.region.desert.handlers.TollGateOptionPlugin";
pub const BORDER_GUARD_CLASS: &str = "content.region.desert.alkharid.dialogue.BorderGuardDialogue";
pub const PLUGIN_CLASS: &str =
    "content.region.desert.alkharid.quest.princealirescue.PrinceAliRescuePlugin";
pub const WIG_DYE_CLASS: &str = "content.region.desert.alkharid.quest.princealirescue.WigDyePlugin";
pub const KELI_NPC_CLASS: &str = "content.region.desert.alkharid.quest.princealirescue.LadyKeliNPC";
pub const KELI_DIALOGUE_CLASS: &str =
    "content.region.desert.alkharid.quest.princealirescue.LadyKeliDialogue";
pub const PRINCE_ALI_CLASS: &str = "content.region.misthalin.draynor.dialogue.PrinceAliDialogue";
pub const AGGIE_CLASS: &str = "content.region.misthalin.draynor.dialogue.AggieDialogue";
pub const ROPE_CLASS: &str = "content.global.handlers.item.withnpc.RopeOnLadyKeli";
/// The quest class whose `newInstance` defines LadyKeliDialogue,
/// LadyKeliNPC, PrinceAliRescuePlugin and WigDyePlugin.
pub const QUEST_CLASS: &str =
    "content.region.desert.alkharid.quest.princealirescue.PrinceAliRescue";

pub const BORDER_GUARD: i32 = 925;
pub const LADY_KELI: i32 = 919;
pub const KELI_GUARD: i32 = 917;
pub const PRINCE_ALI: i32 = 920;
pub const PRINCE_ALI_DISGUISED: i32 = 921;
pub const AGGIE: i32 = 922;
pub const TOLL_GATES: [i32; 2] = [35551, 35549];
pub const TOLL_GATE_SOUTH: i32 = 2882;
pub const PRISON_DOOR: i32 = 2881;
pub const JAIL_DOOR: i32 = 4639;
pub const COINS: i32 = 995;
pub const ROPE: i32 = 954;
pub const BRONZE_KEY: i32 = 2418;
pub const WIG: i32 = 2421;
pub const YELLOW_WIG: i32 = 2419;
pub const YELLOW_DYE: i32 = 1765;
/// `UseWithHandler.ITEM_TYPE`.
pub const ITEM_TYPE: i32 = 0;
pub const PAY_TOLL: &str = "pay-toll(10gp)";
/// `"/save:" + STATS_BASE + ":" + STATS_ALKHARID_GATE`.
pub const GATE_STAT: &str = "/save:stats_manager:alkharid_gate";
pub const KELI_GONE: &str = "keli-gone";
pub const GUARD_DRUNK: &str = "guard-drunk";
/// LadyKeliNPC's `getWalkRadius()` and `ID`.
pub const KELI_WALK_RADIUS: i32 = 2;
pub const KELI_IDS: [i32; 1] = [LADY_KELI];
/// `Quests.PRINCE_ALI_RESCUE`.
pub const PRINCE_ALI_RESCUE: &str = "PRINCE_ALI_RESCUE";

pub type Loc = [i32; 3];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// A NullPointerException.
    Null,
    /// An IndexOutOfBoundsException.
    Index,
    /// A ClassCastException.
    Cast,
    /// A failure of the binding (a refusal in the live world).
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

/// The classes of this content, in the class scan's order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    TollGate,
    BorderGuard,
    Plugin,
    PrinceAli,
    Aggie,
    KeliDialogue,
    KeliNpc,
    WigDye,
    Rope,
}
impl Class {
    pub const ALL: [Class; 9] = [
        Class::TollGate,
        Class::BorderGuard,
        Class::Plugin,
        Class::PrinceAli,
        Class::Aggie,
        Class::KeliDialogue,
        Class::KeliNpc,
        Class::WigDye,
        Class::Rope,
    ];
    pub fn class(self) -> &'static str {
        match self {
            Class::TollGate => TOLL_CLASS,
            Class::BorderGuard => BORDER_GUARD_CLASS,
            Class::Plugin => PLUGIN_CLASS,
            Class::PrinceAli => PRINCE_ALI_CLASS,
            Class::Aggie => AGGIE_CLASS,
            Class::KeliDialogue => KELI_DIALOGUE_CLASS,
            Class::KeliNpc => KELI_NPC_CLASS,
            Class::WigDye => WIG_DYE_CLASS,
            Class::Rope => ROPE_CLASS,
        }
    }
    pub fn simple_name(self) -> &'static str {
        let class = self.class();
        &class[class.rfind('.').map_or(0, |i| i + 1)..]
    }
    pub fn of_simple_name(name: &str) -> Option<Class> {
        Class::ALL.into_iter().find(|c| c.simple_name() == name)
    }
    pub fn of_class(name: &str) -> Option<Class> {
        Class::ALL.into_iter().find(|c| c.class() == name)
    }
}

/// The dialogue classes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dialogue {
    BorderGuard,
    PrinceAli,
    Aggie,
    LadyKeli,
}
impl Dialogue {
    pub fn id(self) -> i32 {
        match self {
            Dialogue::BorderGuard => BORDER_GUARD,
            Dialogue::PrinceAli => PRINCE_ALI,
            Dialogue::Aggie => AGGIE,
            Dialogue::LadyKeli => LADY_KELI,
        }
    }
    pub fn class(self) -> Class {
        match self {
            Dialogue::BorderGuard => Class::BorderGuard,
            Dialogue::PrinceAli => Class::PrinceAli,
            Dialogue::Aggie => Class::Aggie,
            Dialogue::LadyKeli => Class::KeliDialogue,
        }
    }
    pub fn of_id(id: i32) -> Option<Dialogue> {
        [
            Dialogue::BorderGuard,
            Dialogue::PrinceAli,
            Dialogue::Aggie,
            Dialogue::LadyKeli,
        ]
        .into_iter()
        .find(|d| d.id() == id)
    }
}

/// The FacialExpressions this content names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Expr {
    Friendly,
    OldNormal,
    Furious,
    Asking,
    HalfGuilty,
    Neutral,
}
impl Expr {
    pub fn name(self) -> &'static str {
        match self {
            Expr::Friendly => "FRIENDLY",
            Expr::OldNormal => "OLD_NORMAL",
            Expr::Furious => "FURIOUS",
            Expr::Asking => "ASKING",
            Expr::HalfGuilty => "HALF_GUILTY",
            Expr::Neutral => "NEUTRAL",
        }
    }
}

/// Who speaks in `interpreter.sendDialogues`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Speaker<N> {
    Player,
    /// The dialogue's NPC.
    Npc(N),
    /// `sendDialogues(int id, ...)`.
    Id(i32),
}

/// An argument of `DialogueInterpreter.open(key, args...)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Arg<N, O> {
    Null,
    Npc(N),
    Scenery(O),
    Int(i32),
    /// Anything else: the casts fail.
    Other,
}

/// The node an option handler is invoked on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Node<N, O> {
    Npc(N),
    Scenery(O),
}

/// An attribute value as GameAttributes stores it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Attr {
    Int(i32),
    Bool(bool),
    /// Any other stored object (a cast to Integer or Boolean fails).
    Other,
}

/// What a pulse of this content does when it runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PulseKind<N> {
    /// PrinceAliDialogue stage 4's `Pulse(50)`: `npc.transform(920)`.
    Restore(N),
    /// PrinceAliDialogue stage 6's `Pulse(20)`: `npc.transform(920)`,
    /// `npc.setInvisible(false)`.
    Reappear(N),
}

/// A pulse submitted to the world pulser (no node checks).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pulse<N> {
    pub kind: PulseKind<N>,
    pub delay: i32,
    pub ticks: i32,
    pub running: bool,
}
impl<N: Clone> Pulse<N> {
    fn new(delay: i32, kind: PulseKind<N>) -> Self {
        Self {
            kind,
            delay,
            ticks: 0,
            running: true,
        }
    }
    /// `Pulse.update()`: `true` when the pulse is finished. The body's
    /// exception is caught (printed by the original), the pulse stopped,
    /// and returned here for the caller's log.
    pub fn update<H: Host<N = N> + ?Sized>(&mut self, h: &mut H) -> (bool, Option<Error>) {
        if !self.running {
            return (true, None);
        }
        self.ticks += 1;
        if self.ticks >= self.delay {
            self.ticks = 0;
            match self.pulse(h) {
                Ok(true) => {
                    self.running = false;
                    return (true, None);
                }
                Ok(false) => {}
                Err(e) => {
                    self.running = false;
                    return (true, Some(e));
                }
            }
            return (!self.running, None);
        }
        (false, None)
    }
    /// The body (`pulse()`).
    pub fn pulse<H: Host<N = N> + ?Sized>(&mut self, h: &mut H) -> Result<bool> {
        match &self.kind {
            PulseKind::Restore(npc) => {
                h.transform(npc, PRINCE_ALI)?;
                Ok(true)
            }
            PulseKind::Reappear(npc) => {
                h.transform(npc, PRINCE_ALI)?;
                h.set_invisible(npc, false)?;
                Ok(true)
            }
        }
    }
}

/// Everything the classes call outside themselves.
pub trait Host {
    /// A player.
    type P: Clone;
    /// An NPC.
    type N: Clone;
    /// A scenery object.
    type O: Clone;

    // Registrations (the class scan's).
    /// `SceneryDefinition.forId(id).getHandlers().put(key, handler)`.
    fn scenery_handler(&mut self, id: i32, key: &str, class: Class) -> Result<()>;
    /// `NPCDefinition.forId(id).getHandlers().put(key, handler)`.
    fn npc_handler(&mut self, id: i32, key: &str, class: Class) -> Result<()>;
    /// `DialoguePlugin.init()`: the plugin under its id.
    fn add_dialogue(&mut self, id: i32, dialogue: Dialogue) -> Result<()>;
    /// AbstractNPC's `newInstance`: the class for its ids.
    fn abstract_npc(&mut self, class: Class, ids: &[i32]) -> Result<()>;
    /// `UseWithHandler.addHandler(id, type, handler)` with its allowed nodes.
    fn use_handler(&mut self, id: i32, kind: i32, class: Class, allowed: &[i32]) -> Result<()>;
    /// `onUseWith(IntType.NPC, used, with)`.
    fn on_use_with_npc(&mut self, used: i32, with: i32) -> Result<()>;

    // The player.
    /// `player.getLocation()`.
    fn location(&mut self, p: &Self::P) -> Result<Option<Loc>>;
    /// `quest.getStage(player)`.
    fn quest_stage(&mut self, p: &Self::P) -> Result<i32>;
    /// `quest.setStage(player, stage)` (the repository's monotonic setStage).
    fn set_quest_stage(&mut self, p: &Self::P, stage: i32) -> Result<()>;
    /// ContentAPI `getQuestStage(player, PRINCE_ALI_RESCUE)`.
    fn api_quest_stage(&mut self, p: &Self::P) -> Result<i32>;
    /// ContentAPI `setQuestStage(player, PRINCE_ALI_RESCUE, stage)`.
    fn api_set_quest_stage(&mut self, p: &Self::P, stage: i32) -> Result<()>;
    /// `inventory.contains(id, amount)`.
    fn contains(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<bool>;
    /// `inventory.containsItem(new Item(id, amount))`.
    fn contains_item(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<bool>;
    /// `inventory.remove(item, fireListener)`.
    fn remove(&mut self, p: &Self::P, id: i32, amount: i32, fire: bool) -> Result<bool>;
    /// `inventory.update()`.
    fn update(&mut self, p: &Self::P) -> Result<()>;
    /// `inventory.add(item)`.
    fn add(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<bool>;
    /// `GroundItemManager.create(item, player)`.
    fn ground_create(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<()>;
    /// `player.getPacketDispatch().sendMessage(text)`.
    fn dispatch_message(&mut self, p: &Self::P, text: &str) -> Result<()>;
    /// ContentAPI `sendMessage(player, text)`.
    fn api_send_message(&mut self, p: &Self::P, text: &str) -> Result<()>;
    /// ContentAPI `sendDialogue(player, text)`.
    fn api_send_dialogue(&mut self, p: &Self::P, text: &str) -> Result<()>;
    /// `getAttribute(key, fail)`'s stored value (`None`: absent).
    fn attribute(&mut self, p: &Self::P, key: &str) -> Result<Option<Attr>>;
    /// `setAttribute(key, value)`.
    fn set_attribute(&mut self, p: &Self::P, key: &str, value: Attr) -> Result<()>;
    /// `player.removeAttribute(key)`.
    fn remove_attribute(&mut self, p: &Self::P, key: &str) -> Result<()>;
    /// `player.getGameAttributes().removeAttribute(key)`.
    fn game_attributes_remove(&mut self, p: &Self::P, key: &str) -> Result<()>;
    /// `incrementAttribute(key, amount)`.
    fn increment_attribute(&mut self, p: &Self::P, key: &str, amount: i32) -> Result<()>;
    /// ContentAPI `handleAutowalkDoor(player, door)` (its answer is not read).
    fn autowalk_door(&mut self, p: &Self::P, door: &Self::O) -> Result<()>;

    // The world.
    /// `GameWorld.getTicks()`.
    fn ticks(&mut self) -> Result<i32>;
    /// `GameWorld.getSettings().getName()`.
    fn settings_name(&mut self) -> Result<String>;
    /// `Repository.findNPC(id)`.
    fn find_npc(&mut self, id: i32) -> Result<Option<Self::N>>;
    /// `RegionManager.getObject(location)`.
    fn get_object(&mut self, at: Loc) -> Result<Option<Self::O>>;
    /// `RegionManager.getLocalNPCs(location)`.
    fn local_npcs(&mut self, at: Loc) -> Result<Vec<Self::N>>;
    /// `GameWorld.getPulser().submit(pulse)`.
    fn submit(&mut self, pulse: Pulse<Self::N>) -> Result<()>;
    /// A scenery's id.
    fn object_id(&mut self, o: &Self::O) -> Result<i32>;

    // NPCs.
    /// `npc.getId()`.
    fn npc_id(&mut self, n: &Self::N) -> Result<i32>;
    /// `npc.getLocation()`.
    fn npc_location(&mut self, n: &Self::N) -> Result<Option<Loc>>;
    fn transform(&mut self, n: &Self::N, id: i32) -> Result<()>;
    fn set_invisible(&mut self, n: &Self::N, invisible: bool) -> Result<()>;
    fn send_chat(&mut self, n: &Self::N, text: &str) -> Result<()>;
    /// `npc.getProperties().getCombatPulse().attack(player)`.
    fn attack(&mut self, n: &Self::N, p: &Self::P) -> Result<()>;
    fn animate(&mut self, n: &Self::N, id: i32) -> Result<()>;
    fn face_location(&mut self, n: &Self::N, at: Loc) -> Result<()>;

    // The dialogue interpreter.
    /// `interpreter.open(key, args...)`.
    fn open_dialogue(
        &mut self,
        p: &Self::P,
        key: i32,
        args: &[Arg<Self::N, Self::O>],
    ) -> Result<bool>;
    fn send_dialogues(
        &mut self,
        p: &Self::P,
        who: Speaker<Self::N>,
        expr: Option<Expr>,
        lines: &[&str],
    ) -> Result<()>;
    fn send_dialogue(&mut self, p: &Self::P, lines: &[&str]) -> Result<()>;
    fn send_options(&mut self, p: &Self::P, title: &str, options: &[&str]) -> Result<()>;
    /// `sendItemMessage(new Item(id, amount), lines)`.
    fn send_item_message(
        &mut self,
        p: &Self::P,
        id: i32,
        amount: i32,
        lines: &[&str],
    ) -> Result<()>;
    /// `interpreter.close()` (DialoguePlugin.end).
    fn close(&mut self, p: &Self::P) -> Result<()>;
}

/// `getAttribute(key, 0)` read as an Integer.
pub fn attr_int<H: Host + ?Sized>(h: &mut H, p: &H::P, key: &str, fail: i32) -> Result<i32> {
    match h.attribute(p, key)? {
        None => Ok(fail),
        Some(Attr::Int(v)) => Ok(v),
        Some(_) => Err(Error::Cast),
    }
}

/// `getAttribute(key, false)` read as a Boolean.
pub fn attr_bool<H: Host + ?Sized>(h: &mut H, p: &H::P, key: &str, fail: bool) -> Result<bool> {
    match h.attribute(p, key)? {
        None => Ok(fail),
        Some(Attr::Bool(v)) => Ok(v),
        Some(_) => Err(Error::Cast),
    }
}

/// `inventory.remove(Item... items)`: each item's `remove(item, false)`
/// (false for any missing one, the others still removed), then `update()`.
pub fn remove_all<H: Host + ?Sized>(h: &mut H, p: &H::P, items: &[(i32, i32)]) -> Result<bool> {
    let mut all = true;
    for &(id, amount) in items {
        if !h.remove(p, id, amount, false)? {
            all = false;
        }
    }
    h.update(p)?;
    Ok(all)
}

/// The class scan's registration of one class: an OptionHandler's or
/// UseWithHandler's `newInstance`, AbstractNPC's `newInstance`, a
/// DialoguePlugin's `init()`, the listener's `defineListeners`.
pub fn define<H: Host + ?Sized>(h: &mut H, class: Class) -> Result<()> {
    match class {
        Class::TollGate => {
            for gate in TOLL_GATES {
                h.scenery_handler(gate, "option:open", class)?;
                h.scenery_handler(gate, &format!("option:{PAY_TOLL}"), class)?;
            }
            h.scenery_handler(TOLL_GATE_SOUTH, &format!("option:{PAY_TOLL}"), class)
        }
        Class::Plugin => {
            h.scenery_handler(PRISON_DOOR, "option:open", class)?;
            h.scenery_handler(JAIL_DOOR, "option:open", class)?;
            h.npc_handler(BORDER_GUARD, "option:talk-to", class)
        }
        Class::WigDye => h.use_handler(WIG, ITEM_TYPE, class, &[YELLOW_DYE]),
        Class::KeliNpc => h.abstract_npc(class, &KELI_IDS),
        Class::BorderGuard => h.add_dialogue(BORDER_GUARD, Dialogue::BorderGuard),
        Class::PrinceAli => h.add_dialogue(PRINCE_ALI, Dialogue::PrinceAli),
        Class::Aggie => h.add_dialogue(AGGIE, Dialogue::Aggie),
        Class::KeliDialogue => h.add_dialogue(LADY_KELI, Dialogue::LadyKeli),
        Class::Rope => h.on_use_with_npc(ROPE, LADY_KELI),
    }
}

/// TollGateOptionPlugin's `handle(player, node, option)` on a gate.
pub fn toll_gate<H: Host + ?Sized>(h: &mut H, p: &H::P, gate: &H::O, option: &str) -> Result<bool> {
    if option == PAY_TOLL {
        if h.quest_stage(p)? > 50 {
            h.dispatch_message(p, "The guards let you through for free.")?;
            h.autowalk_door(p, gate)?;
        } else if h.contains(p, COINS, 10)? {
            // The removal's answer is not read.
            h.remove(p, COINS, 10, true)?;
            h.dispatch_message(
                p,
                "You quickly pay the 10 gold toll and go through the gates.",
            )?;
            h.autowalk_door(p, gate)?;
            h.increment_attribute(p, GATE_STAT, 10)?;
            return Ok(true);
        } else {
            h.dispatch_message(p, "You need 10 gold to pass through the gates.")?;
        }
    } else {
        // `open(925, Repository.findNPC(925), (Scenery) node)`.
        let guard = h.find_npc(BORDER_GUARD)?;
        let first = guard.map_or(Arg::Null, Arg::Npc);
        h.open_dialogue(p, BORDER_GUARD, &[first, Arg::Scenery(gate.clone())])?;
        return Ok(true);
    }
    Ok(true)
}

/// PrinceAliRescuePlugin's `handle(player, node, option)`.
pub fn plugin<H: Host + ?Sized>(h: &mut H, p: &H::P, node: &Node<H::N, H::O>) -> Result<bool> {
    let id = match node {
        Node::Scenery(o) => h.object_id(o)?,
        Node::Npc(n) => h.npc_id(n)?,
    };
    match (id, node) {
        (BORDER_GUARD, Node::Npc(n)) => {
            h.open_dialogue(p, BORDER_GUARD, &[Arg::Npc(n.clone())])?;
        }
        (BORDER_GUARD, Node::Scenery(o)) => {
            h.open_dialogue(p, BORDER_GUARD, &[Arg::Scenery(o.clone())])?;
        }
        (PRISON_DOOR, _) => {
            let door = match node {
                Node::Scenery(o) => o,
                Node::Npc(_) => return Err(Error::Cast),
            };
            let away = "You'd better get rid of Lady Keli before trying to go through there.";
            match h.quest_stage(p)? {
                60 => h.autowalk_door(p, door)?,
                50 => {
                    let gone = attr_int(h, p, KELI_GONE, 0)?;
                    if gone > h.ticks()? {
                        if h.contains(p, BRONZE_KEY, 1)? {
                            h.dispatch_message(p, "You unlock the door.")?;
                            h.autowalk_door(p, door)?;
                        } else {
                            h.dispatch_message(p, "The door is locked.")?;
                        }
                    } else {
                        h.dispatch_message(p, away)?;
                    }
                }
                _ => h.dispatch_message(p, away)?,
            }
        }
        _ => {}
    }
    Ok(true)
}

/// PrinceAliRescuePlugin's `locs`, by the guard's tile.
pub const GUARD_DESTINATIONS: [(Loc, Loc); 4] = [
    ([3268, 3226, 0], [3268, 3227, 0]),
    ([3268, 3229, 0], [3268, 3228, 0]),
    ([3267, 3229, 0], [3267, 3228, 0]),
    ([3267, 3226, 0], [3267, 3227, 0]),
];

/// PrinceAliRescuePlugin's `getDestination(node, n)`: for an NPC target,
/// the tile next to the gate of the guard's tile; null otherwise.
pub fn destination<H: Host + ?Sized>(h: &mut H, target: &Node<H::N, H::O>) -> Result<Option<Loc>> {
    let Node::Npc(n) = target else {
        return Ok(None);
    };
    let at = h.npc_location(n)?.ok_or(Error::Null)?;
    Ok(GUARD_DESTINATIONS
        .iter()
        .find(|(guard, _)| *guard == at)
        .map(|(_, to)| *to))
}

/// WigDyePlugin's `handle(event)`.
pub fn wig_dye<H: Host + ?Sized>(h: &mut H, p: &H::P) -> Result<bool> {
    if remove_all(h, p, &[(WIG, 1), (YELLOW_DYE, 1)])? {
        h.add(p, YELLOW_WIG, 1)?;
        h.dispatch_message(p, "You dye the wig blonde.")?;
    }
    Ok(true)
}

/// LadyKeliNPC's `isHidden(player)`.
pub fn keli_hidden<H: Host + ?Sized>(h: &mut H, p: &H::P) -> Result<bool> {
    let gone = attr_int(h, p, KELI_GONE, 0)?;
    Ok(gone > h.ticks()?)
}

/// RopeOnLadyKeli's `onUseWith(NPC, ROPE_954, LADY_KELI_919)` handler: the
/// used item is the rope (amount 1).
pub fn rope<H: Host + ?Sized>(h: &mut H, p: &H::P) -> Result<bool> {
    let stage = h.api_quest_stage(p)?;
    if (40..=50).contains(&stage) && attr_bool(h, p, GUARD_DRUNK, false)? {
        if h.remove(p, ROPE, 1, true)? {
            h.api_send_dialogue(
                p,
                "You overpower Keli, tie her up, and put her in a cupboard.",
            )?;
            h.api_set_quest_stage(p, 50)?;
            let ticks = h.ticks()?;
            h.set_attribute(p, KELI_GONE, Attr::Int(ticks.wrapping_add(350)))?;
        }
    } else if h.api_quest_stage(p)? == 40 {
        h.api_send_message(p, "You need to do something about the guard first.")?;
    }
    Ok(true)
}
