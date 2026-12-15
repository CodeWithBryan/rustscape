//! Dungeon entrances written as option handlers and component plugins:
//! `EdgevilleNodePlugin` (the rosebushes, the Edgeville Dungeon trapdoor
//! 26933/26934, 12265/12266 and the dungeon's wilderness gates 29319/29320)
//! and `WildernessInterfacePlugin` (the wilderness warning 382, which
//! WildernessDitchPlugin's `newInstance` defines): the keys `newInstance`
//! puts on definitions, `handle`, `handleGate` and `handleDitch`; and the
//! InteractionListener classes `VarrockInteractionListener` (the Varrock
//! sewers manhole and the rest of the class), `LumbridgeSwampHoleListener`
//! and `TaverleyDungeonListeners`: their registrations
//! (`defineListeners`) and handlers; `KalphiteEntranceHandler` (its rope
//! UseWithHandler and climbs), `SanibochPlugin` (Saniboch's "pay") and the
//! `KaramjaListeners` (the volcano's pot hole and rope, the fruit, the palm
//! tree's queued script).
//!
//! Differential corpus: `fixtures/dungeon-entrances`
//! (oracle/dungeon-entrances), replayed by `tests/dungeon_entrances.rs` over
//! these functions with the oracle's declared state. Every outside call is
//! a [`Host`] method.

/// The option handler classes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    Edgeville,
    /// `KalphiteEntranceHandler`: the rope on the tunnel entrances and the
    /// climbs into and out of the Kalphite Lair.
    Kalphite,
    /// `SanibochPlugin`: Saniboch's "pay".
    Saniboch,
}
impl Class {
    pub const ALL: [Class; 3] = [Class::Edgeville, Class::Kalphite, Class::Saniboch];
    /// The handler's class name.
    pub fn class(self) -> &'static str {
        match self {
            Class::Edgeville => "content.region.misthalin.edgeville.handlers.EdgevilleNodePlugin",
            Class::Kalphite => "content.region.desert.handlers.KalphiteEntranceHandler",
            Class::Saniboch => "content.region.karamja.brimhaven.handlers.SanibochPlugin",
        }
    }
    /// `newInstance`'s `UseWithHandler.addHandler(id, type, handler)` lines,
    /// in its order (before its definition lines), with the handler's
    /// allowed nodes.
    pub fn use_with(self) -> &'static [(i32, i32, &'static [i32])] {
        match self {
            Class::Kalphite => &[
                (TUNNEL_ENTRANCE, OBJECT_TYPE, &[ROPE]),
                (LAIR_ENTRANCE, OBJECT_TYPE, &[ROPE]),
            ],
            _ => &[],
        }
    }
    /// `newInstance`'s `NPCDefinition.forId(id).getHandlers().put(key,
    /// this)` lines.
    pub fn npc_keys(self) -> &'static [(i32, &'static str)] {
        match self {
            Class::Saniboch => &[(SANIBOCH, "option:pay")],
            _ => &[],
        }
    }
    /// `newInstance`'s `SceneryDefinition.forId(id).getHandlers().put(key,
    /// this)` lines, in its order.
    pub fn keys(self) -> &'static [(i32, &'static str)] {
        match self {
            Class::Edgeville => &[
                (9262, "option:take-seed"),
                (9261, "option:take-seed"),
                (30806, "option:take-seed"),
                (12265, "option:climb"),
                (29319, "option:open"),
                (29320, "option:open"),
                (12266, "option:open"),
                (TRAPDOOR_SHUT, "option:open"),
                (TRAPDOOR_OPEN, "option:close"),
                (TRAPDOOR_OPEN, "option:climb-down"),
            ],
            Class::Kalphite => &[
                (3828, "option:climb-down"),
                (3829, "option:climb-up"),
                (23610, "option:climb-down"),
                (3832, "option:climb-up"),
            ],
            Class::Saniboch => &[],
        }
    }
    /// The class by its scanned name.
    pub fn of_class(class: &str) -> Option<Class> {
        Class::ALL.into_iter().find(|c| c.class() == class)
    }
}

/// WildernessInterfacePlugin's class name.
pub const WILDERNESS_CLASS: &str = "content.region.wilderness.handlers.WildernessInterfacePlugin";
/// The scanned class whose `newInstance` defines it
/// (`ClassScanner.definePlugin(new WildernessInterfacePlugin())`).
pub const WILDERNESS_DEFINED_BY: &str = "content.region.wilderness.handlers.WildernessDitchPlugin";
/// `ComponentDefinition.put(382, this)`.
pub const WARNING: i32 = 382;
/// The warning's "yes" button.
pub const WARNING_YES: i32 = 18;
/// The attributes the warning reads.
pub const WILDY_DITCH: &str = "wildy_ditch";
pub const WILDY_GATE: &str = "wildy_gate";
/// WildernessInterfacePlugin's `ANIMATION` and `Sounds.JUMP2_2462`.
pub const DITCH_ANIMATION: i32 = 6132;
pub const DITCH_SOUND: i32 = 2462;
/// `Audio.defaultAudioRadius`.
pub const AUDIO_RADIUS: i32 = 8;

/// The Edgeville Dungeon trapdoor, closed and open.
pub const TRAPDOOR_SHUT: i32 = 26933;
pub const TRAPDOOR_OPEN: i32 = 26934;
/// The open trapdoor's restore ticks.
pub const TRAPDOOR_TICKS: i32 = 500;
/// 12265's climb.
pub const CLIMB_12265: [i32; 3] = [3078, 3493, 0];
/// The wilderness gates: south of this y "open" asks first.
pub const GATE_WARNING_BELOW: i32 = 9918;

/// `UseWithHandler.OBJECT_TYPE`.
pub const OBJECT_TYPE: i32 = 2;
/// The rope (954) KalphiteEntranceHandler's UseWithHandler takes.
pub const ROPE: i32 = 954;
/// The tunnel entrance to the Kalphite Lair's upper level, and the lair's
/// own entrance below it (each `id + 1` once roped).
pub const TUNNEL_ENTRANCE: i32 = 3827;
pub const LAIR_ENTRANCE: i32 = 23609;
/// The roped entrance's restore ticks.
pub const ROPED_TICKS: i32 = 500;
/// KalphiteEntranceHandler's climb animation and lock.
pub const KALPHITE_CLIMB_ANIMATION: i32 = 828;
pub const KALPHITE_LOCK: i32 = 2;
/// Saniboch, and the stage SanibochPlugin opens his dialogue at.
pub const SANIBOCH: i32 = 1595;
pub const SANIBOCH_PAY_STAGE: i32 = 35;

#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    /// A NullPointerException.
    Null,
    /// A failure of the binding, not of the original.
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

/// A scenery: the option's, or one held as an attribute.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Node {
    pub id: i32,
    pub location: [i32; 3],
    pub rotation: i32,
}

pub trait Host {
    /// `player.getLocation()`.
    fn player_location(&mut self) -> Result<[i32; 3]>;
    /// ContentAPI `sendMessage(player, message)`.
    fn message(&mut self, text: &str) -> Result<()>;
    /// ContentAPI `setVarp(player, index, value, save)`.
    fn set_varp(&mut self, index: i32, value: i32, save: bool) -> Result<()>;
    /// `player.animate(Animation.create(id))`.
    fn animate(&mut self, id: i32) -> Result<()>;
    /// `ClimbActionHandler.climb(player, animation, destination, messages)`.
    fn climb(&mut self, animation: Option<i32>, to: [i32; 3], messages: &[&str]) -> Result<()>;
    /// `ClimbActionHandler.climbLadder(player, ladder, option)` (its answer
    /// is not read).
    fn climb_ladder(&mut self, ladder: &Node, option: &str) -> Result<()>;
    /// `SceneryBuilder.replace(node, node.transform(id))`.
    fn replace(&mut self, node: &Node, to: i32) -> Result<()>;
    /// `SceneryBuilder.replace(node, node.transform(id), ticks)`.
    fn replace_for(&mut self, node: &Node, to: i32, ticks: i32) -> Result<()>;
    /// `player.getInterfaceManager().openComponent(id)`.
    fn open_component(&mut self, id: i32) -> Result<()>;
    /// `player.getInterfaceManager().close()`.
    fn close_interface(&mut self) -> Result<()>;
    /// `player.setAttribute(key, scenery)`.
    fn set_attribute(&mut self, key: &str, node: &Node) -> Result<()>;
    /// `player.getAttribute(key)`: the scenery held there, if any.
    fn attribute(&mut self, key: &str) -> Result<Option<Node>>;
    /// `player.removeAttribute(key)`.
    fn remove_attribute(&mut self, key: &str) -> Result<()>;
    /// ContentAPI `handleAutowalkDoor(player, door)` (its answer is not
    /// read).
    fn autowalk(&mut self, door: &Node) -> Result<()>;
    /// `ForceMovement.run(player, start, destination, animation, speed)`.
    fn force_movement(
        &mut self,
        start: [i32; 3],
        end: [i32; 3],
        animation: i32,
        speed: i32,
    ) -> Result<()>;
    /// The forced movement's `setEndAnimation(null)`.
    fn clear_end_animation(&mut self) -> Result<()>;
    /// ContentAPI `playAudio(player, id, delay, loops, location, radius)`
    /// (no location).
    fn play_audio(&mut self, id: i32, delay: i32, loops: i32, radius: i32) -> Result<()>;
    /// ContentAPI `getUsedOption(player)`.
    fn used_option(&mut self) -> Result<String>;
    /// ContentAPI `replaceScenery(node, with, ticks, null)`.
    fn replace_scenery(&mut self, node: &Node, with: i32, ticks: i32) -> Result<()>;
    /// ContentAPI `openInterface(player, id)`.
    fn open_interface(&mut self, id: i32) -> Result<()>;
    /// ContentAPI `sendPlayerDialogue(player, msg, expr, hide)`.
    fn send_player_dialogue(&mut self, msg: &str, expr: &'static str, hide: bool) -> Result<()>;
    /// ContentAPI `sendDialogue(player, message)`.
    fn send_dialogue(&mut self, message: &str) -> Result<()>;
    /// ContentAPI `addDialogueAction(player, action)`.
    fn add_dialogue_action(&mut self, action: Action) -> Result<()>;
    /// ContentAPI `inInventory(player, id, amount)`.
    fn in_inventory(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// ContentAPI `openDialogue(player, dialogue, args...)`.
    fn open_dialogue(&mut self, dialogue: Dialogue, args: &[bool]) -> Result<()>;
    /// `player.getSavedData().getGlobalData().hasTiedLumbridgeRope()`.
    fn lumbridge_rope(&mut self) -> Result<bool>;
    /// `player.getProperties().setTeleportLocation(location)`.
    fn set_teleport(&mut self, to: [i32; 3]) -> Result<()>;
    /// `player.getPacketDispatch().sendString(text, interface, child)`.
    fn send_string(&mut self, text: &str, interface: i32, child: i32) -> Result<()>;
    /// ContentAPI `freeSlots(player)`.
    fn free_slots(&mut self) -> Result<i32>;
    /// `player.getInventory().add(items...)` (one of each id).
    fn inventory_add(&mut self, ids: &[i32]) -> Result<bool>;
    /// `player.getInventory().remove(item)`.
    fn inventory_remove(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `player.lock(ticks)`.
    fn lock(&mut self, ticks: i32) -> Result<()>;
    /// `GameWorld.getPulser().submit(new Pulse(delay, player) {
    /// setTeleportLocation(to); return true; })`: `to` is null for a node
    /// with no destination.
    fn teleport_pulse(&mut self, delay: i32, to: Option<[i32; 3]>) -> Result<()>;
    /// `player.getDialogueInterpreter().open(key, null, stage)`.
    fn interpreter_open(&mut self, key: i32, stage: i32) -> Result<()>;
    /// ContentAPI `hasSpaceFor(player, Item(id, amount))`.
    fn has_space_for(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// ContentAPI `addItem(player, id, amount)` (the inventory).
    fn add_item(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// ContentAPI `animate(entity, anim, forced)`.
    fn animate_api(&mut self, id: i32, forced: bool) -> Result<()>;
    /// ContentAPI `lock(entity, duration)`.
    fn lock_api(&mut self, ticks: i32) -> Result<()>;
    /// ContentAPI `face(entity, node, duration)`.
    fn face(&mut self, node: &Node, duration: i32) -> Result<()>;
    /// ContentAPI `queueScript(entity, delay, strength, persist, script)`.
    fn queue_script(
        &mut self,
        delay: i32,
        strength: &'static str,
        persist: bool,
        script: Queued,
    ) -> Result<()>;
    /// ContentAPI `delayScript(entity, ticks)`: false.
    fn delay_script(&mut self, ticks: i32) -> Result<bool>;
    /// ContentAPI `stopExecuting(entity)`.
    fn stop_executing(&mut self) -> Result<bool>;
    /// ContentAPI `getPathableRandomLocalCoordinate(target, radius, center,
    /// maxAttempts)`.
    fn pathable_random(&mut self, radius: i32, center: [i32; 3], attempts: i32)
    -> Result<[i32; 3]>;
    /// ContentAPI `produceGroundItem(owner, id, amount, location)`.
    fn produce_ground_item(&mut self, id: i32, amount: i32, at: [i32; 3]) -> Result<()>;
}

/// A script a lambda queues (`queueScript`), with what it captured.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Queued {
    /// KaramjaListeners' palm tree shake: the tree.
    PalmShake(Node),
}

/// A listener lambda: the handler a registration keeps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lambda {
    /// VarrockInteractionListener's `defineListeners$1` to `$6`.
    VarrockManhole,
    VarrockPlaque,
    VarrockCensus,
    VarrockCart,
    VarrockOpen,
    VarrockKnock,
    /// LumbridgeSwampHoleListener's `defineListeners$1` to `$4`.
    SwampHole,
    SwampRope,
    SwampSign,
    SwampTools,
    /// TaverleyDungeonListeners' `defineListeners$1` and `$2`.
    TaverleyGate,
    TaverleyJail,
    /// KaramjaListeners' `defineListeners$1` to `$5`.
    KaramjaPotHole,
    KaramjaRope,
    KaramjaPineapple,
    KaramjaBanana,
    KaramjaPalm,
}

/// An InteractionListener class.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Listener {
    Varrock,
    Swamp,
    Taverley,
    Karamja,
}

/// One `on(ids, type, options...)` registration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Registration {
    pub ids: &'static [i32],
    pub kind: i32,
    pub options: &'static [&'static str],
    pub lambda: Lambda,
}

/// `IntType.SCENERY.ordinal` and `IntType.NPC.ordinal`.
pub const SCENERY: i32 = 1;
pub const NPC: i32 = 2;

impl Listener {
    pub const ALL: [Listener; 4] = [
        Listener::Varrock,
        Listener::Swamp,
        Listener::Taverley,
        Listener::Karamja,
    ];
    /// The scanned class (`scan.contentInterfaces`).
    pub fn class(self) -> &'static str {
        match self {
            Listener::Varrock => {
                "content.region.misthalin.varrock.handlers.VarrockInteractionListener"
            }
            Listener::Swamp => {
                "content.region.misthalin.lumbridge.handlers.LumbridgeSwampHoleListener"
            }
            Listener::Taverley => {
                "content.region.asgarnia.taverley.handlers.TaverleyDungeonListeners"
            }
            Listener::Karamja => "content.region.karamja.handlers.KaramjaListeners",
        }
    }
    /// `defineListeners()`'s registrations, in its order.
    pub fn registrations(self) -> &'static [Registration] {
        match self {
            Listener::Varrock => &VARROCK_LISTENS,
            Listener::Swamp => &SWAMP_LISTENS,
            Listener::Taverley => &TAVERLEY_LISTENS,
            Listener::Karamja => &KARAMJA_LISTENS,
        }
    }
}

const fn r(
    ids: &'static [i32],
    kind: i32,
    options: &'static [&'static str],
    lambda: Lambda,
) -> Registration {
    Registration {
        ids,
        kind,
        options,
        lambda,
    }
}
/// Varrock's `defineListeners()` registrations, in its order.
const VARROCK_LISTENS: [Registration; 6] = [
    r(
        &VARROCK_MANHOLE,
        SCENERY,
        &["open", "close"],
        Lambda::VarrockManhole,
    ),
    r(&[23636], SCENERY, &["read"], Lambda::VarrockPlaque),
    r(&[37209], SCENERY, &["read"], Lambda::VarrockCensus),
    r(&[23055], SCENERY, &["search"], Lambda::VarrockCart),
    r(
        &[2032, 17466, 1804],
        SCENERY,
        &["open"],
        Lambda::VarrockOpen,
    ),
    r(&[24389], SCENERY, &["knock-at"], Lambda::VarrockKnock),
];
/// Swamp's `defineListeners()` registrations, in its order.
const SWAMP_LISTENS: [Registration; 4] = [
    r(&[SWAMP_HOLE], SCENERY, &["climb-down"], Lambda::SwampHole),
    r(&[SWAMP_ROPE], SCENERY, &["climb"], Lambda::SwampRope),
    r(&[15566], SCENERY, &["read"], Lambda::SwampSign),
    r(&[SWAMP_TOOLS_FULL], SCENERY, &["take"], Lambda::SwampTools),
];
/// Taverley's `defineListeners()` registrations, in its order.
const TAVERLEY_LISTENS: [Registration; 2] = [
    r(&[TAVERLEY_GATE], SCENERY, &["open"], Lambda::TaverleyGate),
    r(&[31838], SCENERY, &["open"], Lambda::TaverleyJail),
];

/// Karamja's `defineListeners()` registrations, in its order (the palm
/// tree's option as written, "Shake").
const KARAMJA_LISTENS: [Registration; 5] = [
    r(
        &[POT_HOLE],
        SCENERY,
        &["climb-down"],
        Lambda::KaramjaPotHole,
    ),
    r(&[VOLCANO_ROPE], SCENERY, &["climb-up"], Lambda::KaramjaRope),
    r(
        &PINEAPPLE_PLANTS,
        SCENERY,
        &["pick"],
        Lambda::KaramjaPineapple,
    ),
    r(&[2078], SCENERY, &["search"], Lambda::KaramjaBanana),
    r(&[PALM_FULL], SCENERY, &["Shake"], Lambda::KaramjaPalm),
];

/// KaramjaListeners' constants.
pub const POT_HOLE: i32 = 492;
pub const VOLCANO_ROPE: i32 = 1764;
pub const MUSA_POINT_DUNGEON: [i32; 3] = [2856, 9567, 0];
pub const VOLCANO_RIM: [i32; 3] = [2856, 3167, 0];
pub const PINEAPPLE_PLANTS: [i32; 6] = [1408, 1409, 1410, 1411, 1412, 1413];
pub const PINEAPPLE: i32 = 2114;
pub const PICK_PINEAPPLE_ANIMATION: i32 = 2282;
/// `Sounds.PICK_2581`.
pub const PICK_SOUND: i32 = 2581;
pub const PALM_FULL: i32 = 2975;
pub const PALM_EMPTY: i32 = 2976;
pub const PALM_LEAF: i32 = 2339;
pub const SHAKE_TREE_ANIMATION: i32 = 2572;
/// `ClimbActionHandler.CLIMB_DOWN` and `CLIMB_UP`.
pub const CLIMB_DOWN: i32 = 827;
pub const CLIMB_UP: i32 = 828;

impl Lambda {
    /// The Kotlin lambda's class name.
    pub fn name(self) -> &'static str {
        match self {
            Lambda::VarrockManhole => {
                "content.region.misthalin.varrock.handlers.VarrockInteractionListener$defineListeners$1"
            }
            Lambda::VarrockPlaque => {
                "content.region.misthalin.varrock.handlers.VarrockInteractionListener$defineListeners$2"
            }
            Lambda::VarrockCensus => {
                "content.region.misthalin.varrock.handlers.VarrockInteractionListener$defineListeners$3"
            }
            Lambda::VarrockCart => {
                "content.region.misthalin.varrock.handlers.VarrockInteractionListener$defineListeners$4"
            }
            Lambda::VarrockOpen => {
                "content.region.misthalin.varrock.handlers.VarrockInteractionListener$defineListeners$5"
            }
            Lambda::VarrockKnock => {
                "content.region.misthalin.varrock.handlers.VarrockInteractionListener$defineListeners$6"
            }
            Lambda::SwampHole => {
                "content.region.misthalin.lumbridge.handlers.LumbridgeSwampHoleListener$defineListeners$1"
            }
            Lambda::SwampRope => {
                "content.region.misthalin.lumbridge.handlers.LumbridgeSwampHoleListener$defineListeners$2"
            }
            Lambda::SwampSign => {
                "content.region.misthalin.lumbridge.handlers.LumbridgeSwampHoleListener$defineListeners$3"
            }
            Lambda::SwampTools => {
                "content.region.misthalin.lumbridge.handlers.LumbridgeSwampHoleListener$defineListeners$4"
            }
            Lambda::TaverleyGate => {
                "content.region.asgarnia.taverley.handlers.TaverleyDungeonListeners$defineListeners$1"
            }
            Lambda::TaverleyJail => {
                "content.region.asgarnia.taverley.handlers.TaverleyDungeonListeners$defineListeners$2"
            }
            Lambda::KaramjaPotHole => {
                "content.region.karamja.handlers.KaramjaListeners$defineListeners$1"
            }
            Lambda::KaramjaRope => {
                "content.region.karamja.handlers.KaramjaListeners$defineListeners$2"
            }
            Lambda::KaramjaPineapple => {
                "content.region.karamja.handlers.KaramjaListeners$defineListeners$3"
            }
            Lambda::KaramjaBanana => {
                "content.region.karamja.handlers.KaramjaListeners$defineListeners$4"
            }
            Lambda::KaramjaPalm => {
                "content.region.karamja.handlers.KaramjaListeners$defineListeners$5"
            }
        }
    }
}

/// A `DialogueAction` a handler adds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// The Varrock Census's: button 6 opens the census.
    Census,
}

/// What `openDialogue` is given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dialogue {
    /// A dialogue plugin key (an NPC id).
    Key(i32),
    /// `KnockAtBankDoor()`, a DialogueFile.
    KnockAtBankDoor,
}

/// The Varrock sewers manhole, closed and open.
pub const VARROCK_MANHOLE: [i32; 2] = [881, 882];
/// The Lumbridge Swamp caves: the dark hole, the rope out of the cave and
/// the tool store, full and empty.
pub const SWAMP_HOLE: i32 = 5947;
pub const SWAMP_ROPE: i32 = 5946;
pub const SWAMP_TOOLS_FULL: i32 = 10375;
pub const SWAMP_TOOLS_EMPTY: i32 = 10373;
/// Inside and outside the cave.
pub const SWAMP_INSIDE: [i32; 3] = [3168, 9572, 0];
pub const SWAMP_OUTSIDE: [i32; 3] = [3169, 3173, 0];
/// The sign's lines on 220, by child.
pub const SWAMP_SIGN: [(&str, i32); 5] = [
    ("<col=8A0808>~-~-~ WARNING ~-~-~", 5),
    ("<col=8A0808>Noxious gases vent into this cave.", 7),
    ("<col=8A0808>Naked flames may cause an explosion!", 8),
    ("<col=8A0808>Beware of vicious head-grabbing beasts!", 10),
    (
        "<col=8A0808>Contact a Slayer master for protective headgear.",
        11,
    ),
];
/// Taverley Dungeon's dusty key gate and its key; the jail door's key.
pub const TAVERLEY_GATE: i32 = 2623;
pub const DUSTY_KEY: i32 = 1590;
pub const JAIL_KEY: i32 = 1591;

/// The census and the plaque's interfaces.
pub const VARROCK_CENSUS_IFACE: i32 = 794;
pub const VTAM_IFACE: i32 = 531;

/// A listener handler `(player, node) -> Boolean`.
pub fn interact<H: Host + ?Sized>(h: &mut H, lambda: Lambda, node: &Node) -> Result<bool> {
    match lambda {
        Lambda::VarrockManhole => {
            if h.used_option()? == "open" {
                h.play_audio(75, 0, 1, AUDIO_RADIUS)?;
                h.replace_scenery(node, 882, 100)?;
            } else {
                h.play_audio(74, 0, 1, AUDIO_RADIUS)?;
                h.replace_scenery(node, 881, -1)?;
            }
        }
        Lambda::VarrockPlaque => h.open_interface(VTAM_IFACE)?,
        Lambda::VarrockCensus => {
            h.send_player_dialogue(
                "Hmm. The Varrock Census - year 160. That means it's nine years out of date.",
                "NEUTRAL",
                false,
            )?;
            h.add_dialogue_action(Action::Census)?;
        }
        Lambda::VarrockCart => h.send_dialogue(
            "You search the cart but are surprised to find very little there. It's a little odd for a travelling trader not to have anything to trade.",
        )?,
        Lambda::VarrockOpen => match node.id {
            // Guidor's bedroom door.
            2032 => h.open_dialogue(Dialogue::Key(342), &[true, true])?,
            // Guidor's drawers.
            17466 => h.message("The drawers are locked shut.")?,
            // The brass key door to Edgeville Dungeon.
            1804 => {
                if h.in_inventory(983, 1)? {
                    h.autowalk(node)?;
                } else {
                    h.message("This door is locked.")?;
                }
            }
            _ => {}
        },
        Lambda::VarrockKnock => h.open_dialogue(Dialogue::KnockAtBankDoor, &[])?,
        Lambda::SwampHole => {
            if !h.lumbridge_rope()? {
                h.send_dialogue("There is a sheer drop below the hole. You will need a rope.")?;
            } else {
                // Animation(Animations.HUMAN_BURYING_BONES_827).
                h.climb(Some(827), SWAMP_INSIDE, &[])?;
            }
        }
        Lambda::SwampRope => h.set_teleport(SWAMP_OUTSIDE)?,
        Lambda::SwampSign => {
            for (text, child) in SWAMP_SIGN {
                h.send_string(text, 220, child)?;
            }
            h.open_component(220)?;
        }
        Lambda::SwampTools => {
            if h.free_slots()? < 2 {
                h.send_dialogue("You do not have enough inventory space.")?;
            } else if h.inventory_add(&[5341, 952])? {
                h.replace_for(node, SWAMP_TOOLS_EMPTY, 300)?;
            }
        }
        Lambda::TaverleyGate => {
            if !h.in_inventory(DUSTY_KEY, 1)? {
                h.message("This gate seems to be locked.")?;
            } else {
                h.autowalk(node)?;
            }
        }
        Lambda::TaverleyJail => match h.player_location()?[1] {
            // Inside the cell going out.
            9689 => h.autowalk(node)?,
            // Outside the cell going in.
            9690 => {
                if !h.in_inventory(JAIL_KEY, 1)? {
                    h.message("This door is locked.")?;
                } else {
                    h.autowalk(node)?;
                }
            }
            _ => {}
        },
        Lambda::KaramjaPotHole => {
            h.climb(Some(CLIMB_DOWN), MUSA_POINT_DUNGEON, &[])?;
            h.message("You climb down through the pot hole.")?;
        }
        Lambda::KaramjaRope => {
            h.climb(Some(CLIMB_UP), VOLCANO_RIM, &[])?;
            h.message("You climb up the hanging rope...")?;
            h.message("You appear on the volcano rim.")?;
        }
        Lambda::KaramjaPineapple => {
            if !h.has_space_for(PINEAPPLE, 1)? {
                h.message("You don't have enough space in your inventory.")?;
                return Ok(true);
            }
            if node.id == 1413 {
                h.message("There are no pineapples left on this plant.")?;
                return Ok(true);
            }
            let last = node.id == 1412;
            if h.add_item(PINEAPPLE, 1)? {
                h.animate_api(PICK_PINEAPPLE_ANIMATION, false)?;
                h.play_audio(PICK_SOUND, 30, 1, AUDIO_RADIUS)?;
                h.replace_scenery(node, node.id + 1, if last { 270 } else { 40 })?;
                h.message("You pick a pineapple.")?;
            }
        }
        Lambda::KaramjaBanana => h.message("There are no bananas left on the tree.")?,
        Lambda::KaramjaPalm => h.queue_script(0, "WEAK", false, Queued::PalmShake(*node))?,
    }
    Ok(true)
}

/// A queued script's body at a stage: its answer (true: done).
pub fn script<H: Host + ?Sized>(h: &mut H, script: Queued, stage: i32) -> Result<bool> {
    match script {
        Queued::PalmShake(tree) => match stage {
            0 => {
                h.lock_api(2)?;
                h.face(&tree, -1)?;
                h.animate_api(SHAKE_TREE_ANIMATION, false)?;
                h.message("You give the tree a good shake.")?;
                h.replace_scenery(&tree, PALM_EMPTY, 60)?;
                h.delay_script(2)
            }
            1 => {
                let at = h.pathable_random(1, tree.location, 3)?;
                h.produce_ground_item(PALM_LEAF, 1, at)?;
                h.message("A palm leaf falls to the ground.")?;
                h.stop_executing()
            }
            _ => h.stop_executing(),
        },
    }
}

/// A `DialogueAction`'s `handle(player, buttonId)`.
pub fn dialogue_action<H: Host + ?Sized>(h: &mut H, action: Action, button: i32) -> Result<()> {
    match action {
        Action::Census => {
            if button == 6 {
                h.open_interface(VARROCK_CENSUS_IFACE)?;
            }
        }
    }
    Ok(())
}

/// The class's `handle(player, node, option)`: true, but SanibochPlugin's
/// false.
pub fn handle<H: Host + ?Sized>(
    h: &mut H,
    class: Class,
    node: &Node,
    option: &str,
) -> Result<bool> {
    match class {
        Class::Edgeville => edgeville(h, node, option)?,
        Class::Kalphite => kalphite_climb(h, node)?,
        Class::Saniboch => {
            h.interpreter_open(SANIBOCH, SANIBOCH_PAY_STAGE)?;
            return Ok(false);
        }
    }
    Ok(true)
}

/// KalphiteEntranceHandler's `handle`: the lock, the animation, then a
/// one-tick pulse that sets the teleport location.
fn kalphite_climb<H: Host + ?Sized>(h: &mut H, node: &Node) -> Result<()> {
    let destination = match node.id {
        3828 => Some([3483, 9509, 2]),
        3829 => Some([3229, 3109, 0]),
        23610 => Some([3508, 9493, 0]),
        3832 => Some([3509, 9496, 2]),
        _ => None,
    };
    h.lock(KALPHITE_LOCK)?;
    h.animate(KALPHITE_CLIMB_ANIMATION)?;
    h.teleport_pulse(1, destination)
}

/// KalphiteEntranceHandler's UseWithHandler `handle(event)`: the rope used
/// on a tunnel entrance (`event.getUsedWith()`), removed with its amount.
pub fn use_rope<H: Host + ?Sized>(h: &mut H, item: (i32, i32), with: &Node) -> Result<bool> {
    if with.id == TUNNEL_ENTRANCE || with.id == LAIR_ENTRANCE {
        if h.inventory_remove(item.0, item.1)? {
            h.replace_for(with, with.id + 1, ROPED_TICKS)?;
            return Ok(true);
        }
    }
    Ok(false)
}

/// EdgevilleNodePlugin's `handle` body.
fn edgeville<H: Host + ?Sized>(h: &mut H, node: &Node, option: &str) -> Result<()> {
    match node.id {
        9262 | 9261 | 30806 => {
            h.message("There doesn't seem to be any seeds on this rosebush.")?;
        }
        12265 => h.climb(None, CLIMB_12265, &[])?,
        12266 => {
            if option.eq_ignore_ascii_case("open") {
                h.set_varp(680, 1 << 22, false)?;
            } else if option.eq_ignore_ascii_case("close") {
                h.set_varp(680, 0, false)?;
            }
        }
        TRAPDOOR_SHUT => {
            if option.eq_ignore_ascii_case("open") {
                h.animate(536)?;
                h.message("The trapdoor opens...")?;
                h.replace_for(node, TRAPDOOR_OPEN, TRAPDOOR_TICKS)?;
            }
        }
        TRAPDOOR_OPEN => {
            if option.eq_ignore_ascii_case("close") {
                h.animate(535)?;
                h.message("You close the trapdoor.")?;
                h.replace(node, TRAPDOOR_SHUT)?;
            } else if option.eq_ignore_ascii_case("climb-down") {
                h.message("You climb down through the trapdoor...")?;
                h.climb_ladder(node, option)?;
            }
        }
        29319 | 29320 => {
            if option.eq_ignore_ascii_case("open") && h.player_location()?[1] < GATE_WARNING_BELOW {
                h.open_component(WARNING)?;
                h.set_attribute(WILDY_GATE, node)?;
            } else {
                // Leaving the wilderness.
                h.autowalk(node)?;
            }
        }
        _ => {}
    }
    Ok(())
}

/// The class's `getDestination`: OptionHandler's null for every node.
pub fn destination(class: Class, _: &Node) -> Option<[i32; 3]> {
    match class {
        Class::Edgeville | Class::Kalphite | Class::Saniboch => None,
    }
}

/// WildernessInterfacePlugin's `handle(player, component, opcode, button,
/// slot, itemId)`: always true.
pub fn warning_button<H: Host + ?Sized>(h: &mut H, button: i32) -> Result<bool> {
    h.close_interface()?;
    if button != WARNING_YES {
        return Ok(true);
    }
    if h.attribute(WILDY_DITCH)?.is_some() {
        handle_ditch(h)?;
    } else if h.attribute(WILDY_GATE)?.is_some() {
        handle_gate(h)?;
    }
    Ok(true)
}

/// `handleDitch(player)`.
pub fn handle_ditch<H: Host + ?Sized>(h: &mut H) -> Result<()> {
    let ditch = h.attribute(WILDY_DITCH)?;
    h.remove_attribute(WILDY_DITCH)?;
    let ditch = ditch.ok_or(Error::Null)?;
    let [lx, ly, _] = ditch.location;
    let [x, y, _] = h.player_location()?;
    let (start, end) = if ditch.rotation % 2 == 0 {
        if y <= ly {
            ([x, ly - 1, 0], [x, ly + 2, 0])
        } else {
            ([x, ly + 2, 0], [x, ly - 1, 0])
        }
    } else if x > lx {
        ([lx + 2, y, 0], [lx - 1, y, 0])
    } else {
        ([lx - 1, y, 0], [lx + 2, y, 0])
    };
    h.force_movement(start, end, DITCH_ANIMATION, 20)?;
    h.clear_end_animation()?;
    h.play_audio(DITCH_SOUND, 30, 1, AUDIO_RADIUS)
}

/// `handleGate(player)`.
pub fn handle_gate<H: Host + ?Sized>(h: &mut H) -> Result<()> {
    let gate = h.attribute(WILDY_GATE)?;
    // Cleanup.
    h.remove_attribute(WILDY_GATE)?;
    // Move the player through the gate.
    h.autowalk(&gate.ok_or(Error::Null)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classes_round_trip() {
        for class in Class::ALL {
            assert_eq!(Class::of_class(class.class()), Some(class));
        }
        assert_eq!(Class::of_class("x"), None);
    }
}
