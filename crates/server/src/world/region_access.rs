//! The region access handlers: the scenery option handlers (and the NPC
//! classes they spawn) that let a player walk into a training area.
//!
//! | Original | Here |
//! | --- | --- |
//! | `content.region.asgarnia.taverley.handlers.TaverlyDungeonPlugin` (the suits-of-armour gate 2143/2144 in front of the Cauldron of Thunder) | [`Class::TaverlyDungeon`], [`taverly_gate`] |
//! | `content.region.asgarnia.taverley.handlers.ArmourSuitNPC` (453: `init`, its 50-tick pulse, `clear`) | [`suit_init`], [`suit_pulse`], [`suit_clear`] |
//! | `content.region.kandarin.gnomestronghold.handlers.GnomeStrongholdPlugin` (the main gate 190, the tree doors 1967/1968, the rocks 9316/9317, `getDestination`) | [`Class::GnomeStronghold`], [`gnome_handle`], [`charge_pulse`], [`destination`] |
//! | `content.region.wilderness.handlers.WildernessDitchPlugin` (23271 "cross", `handleDitch`, its MovementPulse) | [`Class::WildernessDitch`], [`ditch_handle`], [`ditch_jump`] |
//! | `content.region.wilderness.handlers.WildernessInterfacePlugin` (component 382: `handle`, `handleDitch`, `handleGate`) | [`warning_button`], [`warning_ditch`] |
//! | `content.region.misc.keldagrim.handlers.KeldagrimOptionHandlers` (the tunnel entrance 5973, 5998, the exit 5014, the GE trapdoor 28094, the registered-only 9084/9138) | [`Class::Keldagrim`], [`keldagrim_handle`] |
//! | `content.region.desert.handlers.ShantayPassPlugin` (the gates 35542-35544 and 35400, the jail door 35401, the bank chest 2693, the guard 838's "bribe", `getDestination`) and its `ShantayComponentPlugin` (565) | [`Class::ShantayPass`], [`shantay_handle`], [`shantay_button`] |
//! | `content.region.desert.handlers.ShantayOptionPlugin` (Shantay 836's "buy-pass") | [`Class::ShantayOption`], [`shantay_buy_pass`] |
//! | `content.region.kandarin.gnomestronghold.handlers.GnomeStrongholdLadderListener` (PluginInteraction for 1747/1746: `handle`, its MovementPulse's `pulse`) | [`ladder_handle`], [`ladder_pulse`] |
//!
//! Differential corpus: `fixtures/region-access` (oracle/region-access),
//! replayed by `tests/region_access.rs` over these functions with the
//! oracle's declared state. Every outside call is a [`Host`] method.

/// The option handler classes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Class {
    TaverlyDungeon,
    GnomeStronghold,
    WildernessDitch,
    Keldagrim,
    ShantayPass,
    ShantayOption,
}
impl Class {
    pub const ALL: [Class; 6] = [
        Class::TaverlyDungeon,
        Class::GnomeStronghold,
        Class::WildernessDitch,
        Class::Keldagrim,
        Class::ShantayPass,
        Class::ShantayOption,
    ];
    /// The handler's class name.
    pub fn class(self) -> &'static str {
        match self {
            Class::TaverlyDungeon => TAVERLY_CLASS,
            Class::GnomeStronghold => GNOME_CLASS,
            Class::WildernessDitch => DITCH_CLASS,
            Class::Keldagrim => KELDAGRIM_CLASS,
            Class::ShantayPass => SHANTAY_CLASS,
            Class::ShantayOption => SHANTAY_OPTION_CLASS,
        }
    }
    /// `newInstance`'s `SceneryDefinition.forId(id).getHandlers().put(key,
    /// this)` lines, in its order.
    pub fn keys(self) -> &'static [(i32, &'static str)] {
        match self {
            Class::TaverlyDungeon => &[(2143, "option:open"), (2144, "option:open")],
            Class::GnomeStronghold => &[
                (190, "option:open"),
                (1967, "option:open"),
                (1968, "option:open"),
                (9316, "option:climb"),
                (9317, "option:climb"),
            ],
            Class::WildernessDitch => &[(DITCH, "option:cross")],
            Class::Keldagrim => &[
                (5973, "option:go-through"),
                (5998, "option:go-through"),
                (9084, "option:climb-down"),
                (9138, "option:climb-up"),
                (28094, "option:open"),
                (5014, "option:enter"),
            ],
            Class::ShantayPass => &[
                (35542, "option:look-at"),
                (35542, "option:go-through"),
                (35542, "option:quick-pass"),
                (35543, "option:look-at"),
                (35543, "option:go-through"),
                (35543, "option:quick-pass"),
                (35544, "option:look-at"),
                (35544, "option:go-through"),
                (35544, "option:quick-pass"),
                (35400, "option:look-at"),
                (35400, "option:go-through"),
                (35400, "option:quick-pass"),
                (35401, "option:open"),
                (2693, "option:open"),
            ],
            Class::ShantayOption => &[],
        }
    }
    /// `newInstance`'s `NPCDefinition.forId(id).getHandlers().put(key,
    /// this)`.
    pub fn npc_keys(self) -> &'static [(i32, &'static str)] {
        match self {
            Class::ShantayPass => &[(SHANTAY_GUARD, "option:bribe")],
            Class::ShantayOption => &[(SHANTAY, "option:buy-pass")],
            _ => &[],
        }
    }
    /// The class by its scanned name.
    pub fn of_class(class: &str) -> Option<Class> {
        Class::ALL.into_iter().find(|c| c.class() == class)
    }
    /// The component plugin `newInstance` defines (`ClassScanner.definePlugin`
    /// of WildernessInterfacePlugin: `ComponentDefinition.put(382, this)`).
    pub fn component(self) -> Option<i32> {
        match self {
            Class::WildernessDitch => Some(WARNING_COMPONENT),
            // `new ShantayComponentPlugin().newInstance(arg)`:
            // `ComponentDefinition.forId(565).setPlugin(this)`.
            Class::ShantayPass => Some(SHANTAY_COMPONENT),
            _ => None,
        }
    }
}

pub const SHANTAY_CLASS: &str = "content.region.desert.handlers.ShantayPassPlugin";
pub const SHANTAY_OPTION_CLASS: &str = "content.region.desert.handlers.ShantayOptionPlugin";
/// Shantay and the guard who checks the pass.
pub const SHANTAY: i32 = 836;
pub const SHANTAY_GUARD: i32 = 838;
/// The desert warning interface the gate opens from the north.
pub const SHANTAY_COMPONENT: i32 = 565;
/// `Items.SHANTAY_PASS_1854`; the coins it costs.
pub const SHANTAY_PASS: i32 = 1854;
pub const COINS: i32 = 995;
pub const SHANTAY_JAIL: &str = "shantay-jail";
/// The bank chest beside the pass.
pub const SHANTAY_CHEST: i32 = 2693;
/// `FacialExpression.NEUTRAL`'s animation (sendNPCDialogue's).
pub const NEUTRAL: i32 = 9808;
/// `ticksToCycles(2)` (tick 600 ms / cycle 20 ms: 30 cycles a tick).
pub const QUICK_PASS_CYCLES: i32 = 60;
/// forceMove's default `anim`.
pub const QUICK_PASS_ANIMATION: i32 = 819;
pub const LOOK_AT_LINES: [&str; 4] = [
    "<col=8A0808>The Desert is a VERY Dangerous place. Do not enter if you are",
    "<col=8A0808>afraid of dying. Beware of high temperatures, and storms, robbers,",
    "<col=8A0808>and slavers. No responsibility is taken by Shantay if anything bad",
    "<col=8A0808>should happen to you in any circumstances whatsoever.",
];
pub const GO_THROUGH_MESSAGE: &str = "You go through the gate.";
pub const NEED_PASS: &str = "You need a Shantay pass to get through this gate. See Shantay, he will sell you one for a very reasonable price.";
pub const NEED_PASS_LINES: [&str; 3] = [
    "You need a Shantay pass to get through this gate. See",
    "Shantay, he will sell you one for a very reasonable",
    "price.",
];
pub const QUICK_PASS_MESSAGE: &str =
    "You hand your Shantay pass to the guard and pass through the gate.";
pub const STAY_OUT_LINES: [&str; 2] = [
    "You decide that your visit to the desert can be postponed.",
    "Perhaps indefinitely.",
];
pub const PURCHASE_MESSAGE: &str = "You purchase a Shantay Pass.";
pub const NO_MONEY: &str = "Sorry, I don't seem to have enough money.";
pub const KELDAGRIM_CLASS: &str = "content.region.misc.keldagrim.handlers.KeldagrimOptionHandlers";
/// `GETrapdoorDialogueID`.
pub const GE_TRAPDOOR_DIALOGUE: i32 = 22381232;
pub const DITCH_CLASS: &str = "content.region.wilderness.handlers.WildernessDitchPlugin";
pub const WARNING_CLASS: &str = "content.region.wilderness.handlers.WildernessInterfacePlugin";
/// The wilderness ditch scenery.
pub const DITCH: i32 = 23271;
/// The wilderness warning interface.
pub const WARNING_COMPONENT: i32 = 382;
/// WildernessInterfacePlugin's `ANIMATION`.
pub const DITCH_ANIMATION: i32 = 6132;
/// `Sounds.JUMP2_2462`, played with delay 30.
pub const JUMP_SOUND: i32 = 2462;
pub const JUMP_SOUND_DELAY: i32 = 30;
pub const WILDY_DITCH: &str = "wildy_ditch";
pub const WILDY_GATE: &str = "wildy_gate";
pub const TAVERLY_CLASS: &str = "content.region.asgarnia.taverley.handlers.TaverlyDungeonPlugin";
pub const GNOME_CLASS: &str =
    "content.region.kandarin.gnomestronghold.handlers.GnomeStrongholdPlugin";
/// The anonymous pulses that give a gate or tree door its charge back.
pub const GNOME_GATE_PULSE_CLASS: &str =
    "content.region.kandarin.gnomestronghold.handlers.GnomeStrongholdPlugin$2";
pub const GNOME_TREE_PULSE_CLASS: &str =
    "content.region.kandarin.gnomestronghold.handlers.GnomeStrongholdPlugin$1";
/// `Skills.AGILITY`.
pub const AGILITY: i32 = 16;
pub const ROCKS_MESSAGE: &str = "You must be level 37 agility or higher to climb down the rocks.";
pub const SUIT_CLASS: &str = "content.region.asgarnia.taverley.handlers.ArmourSuitNPC";
/// `ArmourSuitNPC.getIds()`.
pub const SUIT: i32 = 453;
/// The scenery `ArmourSuitNPC.clear` puts back at its spawn (rotation 1).
pub const SUIT_SCENERY: i32 = 818;
pub const SUIT_SCENERY_ROTATION: i32 = 1;
/// `Location.create(2887, 9829 + (i * 3), 0)`.
pub const SUIT_SPOTS: [[i32; 3]; 2] = [[2887, 9829, 0], [2887, 9832, 0]];
pub const SPAWNED_SUITS: &str = "spawned_suits";
pub const SUITS_MESSAGE: &str = "Suddenly the suit of armour comes to life!";
/// ArmourSuitNPC's pulse: `new Pulse(50, this)`.
pub const SUIT_PULSE_DELAY: i32 = 50;
/// The anonymous pulse's class name.
pub const SUIT_PULSE_CLASS: &str = "content.region.asgarnia.taverley.handlers.ArmourSuitNPC$1";

pub mod boatman;
pub mod dialogues;
pub mod keldagrim;
pub mod rug;

#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    /// A NullPointerException.
    Null,
    /// An ArrayIndexOutOfBoundsException (a dialogue opened with no
    /// arguments).
    Index,
    /// A failure of the binding, not of the original.
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

/// The scenery of the option.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Node {
    pub id: i32,
    pub location: [i32; 3],
    pub rotation: i32,
}

/// TaverlyDungeonPlugin's static `ARMOUR_SUITS` (shared by every player).
#[derive(Debug, Clone)]
pub struct Suits<N> {
    pub npcs: [Option<N>; 2],
}
impl<N> Default for Suits<N> {
    fn default() -> Self {
        Self { npcs: [None, None] }
    }
}

pub trait Host {
    type Npc: Clone;
    /// `player.getLocation()`.
    fn player_location(&mut self) -> Result<[i32; 3]>;
    /// `player.getAttribute(key, false)`.
    fn attribute_bool(&mut self, key: &str) -> Result<bool>;
    /// `player.setAttribute(key, value)`.
    fn set_attribute_bool(&mut self, key: &str, value: bool) -> Result<()>;
    /// `player.removeAttribute(key)`.
    fn remove_attribute(&mut self, key: &str) -> Result<()>;
    /// `player.getPacketDispatch().sendMessage(text)`.
    fn message(&mut self, text: &str) -> Result<()>;
    /// ContentAPI `handleAutowalkDoor(player, door)` (its answer unread).
    fn autowalk(&mut self, door: &Node) -> Result<()>;
    /// `npc.isActive()`.
    fn npc_active(&mut self, npc: &Self::Npc) -> Result<bool>;
    /// `NPC.create(id, location)`: the registered AbstractNPC's `construct`
    /// (ArmourSuitNPC's `AbstractNPC(id, location)`, walks on) or a plain
    /// NPC; not initialised.
    fn npc_create(&mut self, id: i32, at: [i32; 3]) -> Result<Self::Npc>;
    /// `npc.init()`: the NPC's class's override ([`suit_init`] for an
    /// ArmourSuitNPC), else NPC.init.
    fn npc_init(&mut self, npc: &Self::Npc) -> Result<()>;
    /// `super.init()`: NPC.init itself.
    fn npc_init_base(&mut self, npc: &Self::Npc) -> Result<()>;
    /// `setRespawn(value)`.
    fn npc_set_respawn(&mut self, npc: &Self::Npc, value: bool) -> Result<()>;
    /// `GameWorld.getPulser().submit(new Pulse(50, npc) { ... })`: the
    /// world pulser runs [`suit_pulse`] every 50 ticks while the NPC is
    /// active.
    fn submit_suit_pulse(&mut self, npc: &Self::Npc) -> Result<()>;
    /// `npc.getProperties().getCombatPulse().attack(player)`.
    fn npc_attack_player(&mut self, npc: &Self::Npc) -> Result<()>;
    /// `getProperties().getCombatPulse().isAttacking()`.
    fn npc_attacking(&mut self, npc: &Self::Npc) -> Result<bool>;
    /// `inCombat()`.
    fn npc_in_combat(&mut self, npc: &Self::Npc) -> Result<bool>;
    /// `super.clear()`: NPC.clear itself.
    fn npc_clear_base(&mut self, npc: &Self::Npc) -> Result<()>;
    /// `getProperties().getSpawnLocation()`.
    fn npc_spawn_location(&mut self, npc: &Self::Npc) -> Result<[i32; 3]>;
    /// `RegionManager.getObject(location)`: the id of the object there.
    fn object_at(&mut self, at: [i32; 3]) -> Result<Option<i32>>;
    /// `SceneryBuilder.remove(object)` of the object at the tile.
    fn remove_object(&mut self, at: [i32; 3]) -> Result<()>;
    /// `SceneryBuilder.add(new Scenery(id, location, rotation))` (type 10).
    fn add_object(&mut self, id: i32, at: [i32; 3], rotation: i32) -> Result<()>;
    /// `object.getCharge()` of the option's scenery.
    fn charge(&mut self, node: &Node) -> Result<i32>;
    /// `object.setCharge(charge)`.
    fn set_charge(&mut self, node: &Node, charge: i32) -> Result<()>;
    /// `GameWorld.getPulser().submit(new Pulse(4) { object.setCharge(1000) })`:
    /// the world pulser runs [`charge_pulse`] for the scenery after 4 ticks.
    fn submit_charge_pulse(&mut self, node: &Node, class: &'static str) -> Result<()>;
    /// `SceneryBuilder.replace(object, object.transform(id), ticks)`.
    fn replace_for(&mut self, node: &Node, id: i32, ticks: i32) -> Result<()>;
    /// `SceneryBuilder.add(new Scenery(id, location), ticks)` (type 10,
    /// rotation 0).
    fn add_for(&mut self, id: i32, at: [i32; 3], ticks: i32) -> Result<()>;
    /// `Pathfinder.find(player, end).walk(player)`.
    fn find_walk(&mut self, end: [i32; 3]) -> Result<()>;
    /// `AgilityHandler.walk(player, courseIndex, start, end, new
    /// Animation(animation), experience, null)`.
    fn agility_walk(
        &mut self,
        course_index: i32,
        start: [i32; 3],
        end: [i32; 3],
        animation: Option<i32>,
        experience: f64,
    ) -> Result<()>;
    /// `player.getSkills().hasLevel(skill, level)`.
    fn has_level(&mut self, skill: i32, level: i32) -> Result<bool>;
    /// `ForceMovement.run(player, start, end, Animation.create(startAnim),
    /// Animation.create(anim), Direction.SOUTH, pathSpeed)
    /// .setEndAnimation(Animation.RESET)`.
    fn force_move_south(
        &mut self,
        start: [i32; 3],
        end: [i32; 3],
        animation: i32,
        path_speed: i32,
    ) -> Result<()>;
}

/// The class's `handle(player, node, option)`.
pub fn handle<H: Host + DitchHost + ShantayHost + ?Sized>(
    h: &mut H,
    class: Class,
    suits: &mut Suits<H::Npc>,
    node: &Node,
    option: &str,
) -> Result<bool> {
    match class {
        Class::TaverlyDungeon => taverly_gate(h, suits, node),
        Class::GnomeStronghold => gnome_handle(h, node),
        Class::WildernessDitch => ditch_handle(h, node),
        Class::Keldagrim => keldagrim_handle(h, node, option),
        Class::ShantayPass => shantay_handle(h, node, option),
        Class::ShantayOption => shantay_buy_pass(h),
    }
}

/// The arguments of a `DialogueInterpreter.open(id, args...)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DialogueArgs {
    /// `open(id, null, true)` (two arguments: the dialogue's "from the gate"
    /// or "in the jail" branch).
    NullTrue,
    /// `open(id, npc)`.
    Npc(i32),
    /// `open(id, npc, true, true)` (RugMerchantPlugin's "travel").
    NpcTrueTrue(i32),
}

/// What Shantay's handlers ask of the world beyond [`Host`] and
/// [`DitchHost`].
pub trait ShantayHost {
    /// `player.getBank().open()`.
    fn open_bank(&mut self) -> Result<()>;
    /// ContentAPI `handleDoor(player, door)` (DoorActionHandler.handleDoor).
    fn handle_door(&mut self, door: &Node) -> Result<()>;
    /// `player.getDialogueInterpreter().open(id, args...)`.
    fn open_dialogue_with(&mut self, id: i32, args: DialogueArgs) -> Result<()>;
    /// `interpreter.sendDialogue(lines...)`.
    fn send_plain_dialogue(&mut self, lines: &[&str]) -> Result<()>;
    /// `interpreter.sendDialogues(npcId, expression, hide, lines...)` (the
    /// overload every other one reaches: the player is npc -1, a null
    /// expression -1).
    fn send_dialogues(
        &mut self,
        npc: i32,
        expression: i32,
        hide: bool,
        lines: &[&str],
    ) -> Result<()>;
    /// `interpreter.sendItemMessage(id, lines...)`.
    fn send_item_message(&mut self, item: i32, lines: &[&str]) -> Result<()>;
    /// ContentAPI `sendNPCDialogue(player, npc, msg, expression, hide)`
    /// (its lines split by `splitLines`).
    fn send_npc_dialogue(
        &mut self,
        npc: i32,
        text: &str,
        expression: i32,
        hide: bool,
    ) -> Result<()>;
    /// ContentAPI `sendMessage(player, text)`.
    fn send_message(&mut self, text: &str) -> Result<()>;
    /// `player.getInterfaceManager().open(new Component(id))`.
    fn open_interface(&mut self, id: i32) -> Result<()>;
    /// `player.getInventory().contains(id, amount)` (inInventory).
    fn inventory_contains(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `player.getInventory().containsItem(new Item(id, amount))`.
    fn inventory_contains_item(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `player.getInventory().remove(new Item(id, amount))`.
    fn inventory_remove(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `player.getInventory().add(new Item(id, amount))` (its answer unread).
    fn inventory_add(&mut self, id: i32, amount: i32) -> Result<()>;
    /// ContentAPI `forceMove(player, start, dest, startArrive, destArrive,
    /// null, anim, null)`.
    fn force_move_api(
        &mut self,
        start: [i32; 3],
        dest: [i32; 3],
        start_arrive: i32,
        dest_arrive: i32,
        animation: i32,
    ) -> Result<()>;
}

/// ShantayPassPlugin.handle (a scenery, or the guard 838 for "bribe"):
/// always true.
pub fn shantay_handle<H: Host + DitchHost + ShantayHost + ?Sized>(
    h: &mut H,
    node: &Node,
    option: &str,
) -> Result<bool> {
    let id = node.id;
    match option {
        "open" => {
            if id == SHANTAY_CHEST {
                h.open_bank()?;
                return Ok(true);
            }
            if h.attribute_bool(SHANTAY_JAIL)? && h.player_location()?[0] > 3299 {
                h.remove_attribute(SHANTAY_JAIL)?;
            }
            if !h.attribute_bool(SHANTAY_JAIL)? {
                h.handle_door(node)?;
                return Ok(true);
            }
            h.open_dialogue_with(SHANTAY, DialogueArgs::NullTrue)?;
        }
        "bribe" => h.open_dialogue_with(SHANTAY_GUARD, DialogueArgs::Npc(id))?,
        "look-at" => h.send_plain_dialogue(&LOOK_AT_LINES)?,
        "go-through" => {
            let here = h.player_location()?;
            if here[1] < 3117 {
                h.message(GO_THROUGH_MESSAGE)?;
                let dy = if here[1] > 3116 { -2 } else { 2 };
                h.agility_walk(0, here, [here[0], here[1] + dy, here[2]], None, 0.0)?;
                return Ok(true);
            }
            h.open_interface(SHANTAY_COMPONENT)?;
        }
        "quick-pass" => {
            if h.player_location()?[1] > 3116 {
                if !h.inventory_contains(SHANTAY_PASS, 1)? {
                    h.send_npc_dialogue(SHANTAY_GUARD, NEED_PASS, NEUTRAL, false)?;
                    return Ok(true);
                }
                if !h.inventory_remove(SHANTAY_PASS, 1)? {
                    return Ok(true);
                }
                h.send_message(QUICK_PASS_MESSAGE)?;
            }
            let here = h.player_location()?;
            let dy = if here[1] > 3116 { -2 } else { 2 };
            h.force_move_api(
                here,
                [here[0], here[1] + dy, here[2]],
                0,
                QUICK_PASS_CYCLES,
                QUICK_PASS_ANIMATION,
            )?;
        }
        _ => {}
    }
    Ok(true)
}

/// ShantayComponentPlugin.handle(player, 565, opcode, button, ..): 17
/// (proceed) closes, then the pass check (the guard's "Can I see your Desert
/// Pass please?" with one), 18 (stay out) closes and postpones. Always true.
pub fn shantay_button<H: Host + DitchHost + ShantayHost + ?Sized>(
    h: &mut H,
    button: i32,
) -> Result<bool> {
    match button {
        17 => {
            h.close_interface()?;
            if !h.inventory_contains_item(SHANTAY_PASS, 1)? {
                h.send_dialogues(SHANTAY_GUARD, -1, false, &NEED_PASS_LINES)?;
                return Ok(true);
            }
            h.open_dialogue_with(SHANTAY_GUARD, DialogueArgs::NullTrue)?;
        }
        18 => {
            h.close_interface()?;
            h.send_plain_dialogue(&STAY_OUT_LINES)?;
        }
        _ => {}
    }
    Ok(true)
}

/// ShantayOptionPlugin.handle (Shantay's "buy-pass"): five coins for a pass.
/// Always true.
pub fn shantay_buy_pass<H: ShantayHost + ?Sized>(h: &mut H) -> Result<bool> {
    if h.inventory_remove(COINS, 5)? {
        h.inventory_add(SHANTAY_PASS, 1)?;
        h.send_item_message(SHANTAY_PASS, &[PURCHASE_MESSAGE])?;
    } else {
        h.send_dialogues(-1, -1, false, &[NO_MONEY])?;
    }
    Ok(true)
}

/// KeldagrimOptionHandlers.handle: by option, then id; everything else (the
/// climb options it registers on 9084 and 9138 included) does nothing.
/// Always true.
pub fn keldagrim_handle<H: Host + DitchHost + ?Sized>(
    h: &mut H,
    node: &Node,
    option: &str,
) -> Result<bool> {
    match (option, node.id) {
        ("go-through", 5973) => h.teleport([2838, 10125, 0])?,
        ("go-through", 5998) => h.teleport([2780, 10161, 0])?,
        ("open", 28094) => h.open_dialogue(GE_TRAPDOOR_DIALOGUE)?,
        ("enter", 5014) => h.teleport([2730, 3713, 0])?,
        _ => {}
    }
    Ok(true)
}

/// What the wilderness ditch, its warning interface and Keldagrim's
/// handlers ask of the world beyond [`Host`].
pub trait DitchHost {
    /// `player.getPulseManager().run(new MovementPulse(player, node) {..},
    /// PulseType.STANDARD)`; its `pulse()` is [`ditch_jump`].
    fn run_ditch_pulse(&mut self, node: &Node) -> Result<()>;
    /// `player.faceLocation(location)`.
    fn face(&mut self, at: [i32; 3]) -> Result<()>;
    /// `player.getAttribute(key)` of a scenery attribute (null: `None`).
    fn scenery_attribute(&mut self, key: &str) -> Result<Option<Node>>;
    /// `player.setAttribute(key, scenery)`.
    fn set_scenery_attribute(&mut self, key: &str, node: &Node) -> Result<()>;
    /// `ForceMovement.run(player, start, end, ANIMATION, speed)
    /// .setEndAnimation(null)`.
    fn jump(&mut self, start: [i32; 3], end: [i32; 3], animation: i32, speed: i32) -> Result<()>;
    /// `playAudio(player, id, delay)`.
    fn play_audio(&mut self, id: i32, delay: i32) -> Result<()>;
    /// `player.getInterfaceManager().close()`.
    fn close_interface(&mut self) -> Result<()>;
    /// `player.getProperties().setTeleportLocation(location)`.
    fn teleport(&mut self, to: [i32; 3]) -> Result<()>;
    /// `player.getDialogueInterpreter().open(id)`.
    fn open_dialogue(&mut self, id: i32) -> Result<()>;
}

/// WildernessDitchPlugin.handle: closer than 3 (Location.getDistance, the
/// plane ignored) jumps at once, else a MovementPulse to the ditch whose
/// `pulse()` jumps. Always true.
pub fn ditch_handle<H: Host + DitchHost + ?Sized>(h: &mut H, node: &Node) -> Result<bool> {
    let here = h.player_location()?;
    let (dx, dy) = (here[0] - node.location[0], here[1] - node.location[1]);
    let distance = f64::from(dx.wrapping_mul(dx).wrapping_add(dy.wrapping_mul(dy))).sqrt();
    if distance < 3.0 {
        ditch_jump(h, node)?;
    } else {
        h.run_ditch_pulse(node)?;
    }
    Ok(true)
}

/// WildernessDitchPlugin.handleDitch (also the MovementPulse's `pulse()`,
/// which then answers true): face the ditch, keep it as `wildy_ditch`, then
/// WildernessInterfacePlugin.handleDitch (the warning is commented out in
/// the original).
pub fn ditch_jump<H: Host + DitchHost + ?Sized>(h: &mut H, node: &Node) -> Result<()> {
    h.face(node.location)?;
    h.set_scenery_attribute(WILDY_DITCH, node)?;
    warning_ditch(h)
}

/// WildernessInterfacePlugin.handleDitch: the jump across the ditch kept as
/// `wildy_ditch` (none: a NullPointerException).
pub fn warning_ditch<H: Host + DitchHost + ?Sized>(h: &mut H) -> Result<()> {
    let ditch = h.scenery_attribute(WILDY_DITCH)?;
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
    h.jump(start, end, DITCH_ANIMATION, 20)?;
    h.play_audio(JUMP_SOUND, JUMP_SOUND_DELAY)
}

/// WildernessInterfacePlugin.handle(player, 382, opcode, button, ..): the
/// interface closed; button 18 jumps the kept ditch or walks through the
/// kept gate (`handleGate`: handleAutowalkDoor). Always true.
pub fn warning_button<H: Host + DitchHost + ?Sized>(h: &mut H, button: i32) -> Result<bool> {
    h.close_interface()?;
    if button != 18 {
        return Ok(true);
    }
    if h.scenery_attribute(WILDY_DITCH)?.is_some() {
        warning_ditch(h)?;
    } else if h.scenery_attribute(WILDY_GATE)?.is_some() {
        let gate = h.scenery_attribute(WILDY_GATE)?;
        h.remove_attribute(WILDY_GATE)?;
        h.autowalk(&gate.ok_or(Error::Null)?)?;
    }
    Ok(true)
}

/// GnomeStrongholdPlugin's `handle`: always true.
pub fn gnome_handle<H: Host + ?Sized>(h: &mut H, node: &Node) -> Result<bool> {
    match node.id {
        9316 | 9317 => {
            let here = h.player_location()?;
            let scale = here[1] <= node.location[1];
            let [x, y, z] = node.location;
            let end = if scale {
                [x + 3, y + 6, z]
            } else {
                [x - 3, y - 6, z]
            };
            if !h.has_level(AGILITY, 37)? {
                h.message(ROCKS_MESSAGE)?;
                return Ok(true);
            }
            let here = h.player_location()?;
            let animation = if scale { 1148 } else { 740 };
            h.force_move_south(here, end, animation, 13)?;
        }
        1967 | 1968 => {
            // openTreeDoor.
            if h.charge(node)? == 88 {
                return Ok(true);
            }
            h.set_charge(node, 88)?;
            let open = if node.id == 1967 { 1969 } else { 1970 };
            h.replace_for(node, open, 4)?;
            let here = h.player_location()?;
            let dy = if h.player_location()?[1] <= 3491 {
                2
            } else {
                -2
            };
            h.agility_walk(-1, here, [here[0], here[1] + dy, here[2]], Some(1426), 0.0)?;
            h.submit_charge_pulse(node, GNOME_TREE_PULSE_CLASS)?;
        }
        190 => {
            // openGates.
            if h.charge(node)? == 0 {
                return Ok(true);
            }
            h.set_charge(node, 0)?;
            h.replace_for(node, 191, 4)?;
            h.add_for(192, [2462, 3383, 0], 4)?;
            let (start, end) = ([2461, 3382, 0], [2461, 3385, 0]);
            let end = if h.player_location()?[1] > node.location[1] {
                start
            } else {
                end
            };
            h.find_walk(end)?;
            h.submit_charge_pulse(node, GNOME_GATE_PULSE_CLASS)?;
        }
        _ => {}
    }
    Ok(true)
}

/// The body of GnomeStrongholdPlugin's anonymous pulses: the scenery's
/// charge back to 1000; done.
pub fn charge_pulse<H: Host + ?Sized>(h: &mut H, node: &Node) -> Result<bool> {
    h.set_charge(node, 1000)?;
    Ok(true)
}

/// The class's `getDestination(player, node)` (the player's location, when
/// there is a player): OptionHandler's null for TaverlyDungeonPlugin;
/// GnomeStrongholdPlugin's gate side (a destination asked without a player
/// is answered as from the north, where the original would throw).
pub fn destination(class: Class, node: &Node, player: Option<[i32; 3]>) -> Option<[i32; 3]> {
    match class {
        Class::TaverlyDungeon
        | Class::WildernessDitch
        | Class::Keldagrim
        | Class::ShantayOption => None,
        // ShantayPassPlugin: beside the gate, on the player's side (strictly
        // north of it: the north tile).
        Class::ShantayPass => {
            let p = player?;
            let dy = if p[1] > node.location[1] { 1 } else { -1 };
            let [x, y, z] = node.location;
            match node.id {
                35543 | 35544 => Some([x - 1, y + dy, z]),
                35542 => Some([x + 1, y + dy, z]),
                _ => None,
            }
        }
        // GnomeStrongholdPlugin: the main gate's side.
        Class::GnomeStronghold => match (node.id, player) {
            (190, Some(p)) if p[1] < node.location[1] => Some([2461, 3382, 0]),
            (190, _) => Some([2461, 3385, 0]),
            _ => None,
        },
    }
}

/// TaverlyDungeonPlugin's `handle`: from the west, the first open brings
/// the suits that are gone to life (they attack the player) and stops; the
/// next walks through the gate.
pub fn taverly_gate<H: Host + ?Sized>(
    h: &mut H,
    suits: &mut Suits<H::Npc>,
    node: &Node,
) -> Result<bool> {
    if !matches!(node.id, 2143 | 2144) {
        return Ok(false);
    }
    if h.player_location()?[0] < node.location[0] && !h.attribute_bool(SPAWNED_SUITS)? {
        let mut alive = true;
        for (i, spot) in SUIT_SPOTS.into_iter().enumerate() {
            let gone = match &suits.npcs[i] {
                None => true,
                Some(npc) => !h.npc_active(npc)?,
            };
            if gone {
                let npc = h.npc_create(SUIT, spot)?;
                suits.npcs[i] = Some(npc.clone());
                h.npc_init(&npc)?;
                h.npc_attack_player(&npc)?;
                if h.object_at(spot)?.is_some() {
                    h.remove_object(spot)?;
                }
                alive = false;
            }
        }
        if !alive {
            h.set_attribute_bool(SPAWNED_SUITS, true)?;
            h.message(SUITS_MESSAGE)?;
            return Ok(true);
        }
    }
    h.remove_attribute(SPAWNED_SUITS)?;
    h.autowalk(node)?;
    Ok(true)
}

/// ArmourSuitNPC's `init()`: `super.init()`, no respawn, and its pulse.
pub fn suit_init<H: Host + ?Sized>(h: &mut H, npc: &H::Npc) -> Result<()> {
    h.npc_init_base(npc)?;
    h.npc_set_respawn(npc, false)?;
    h.submit_suit_pulse(npc)
}

/// The body of ArmourSuitNPC's pulse (`pulse()`): a suit that is neither
/// attacking nor in combat is cleared, which ends the pulse.
pub fn suit_pulse<H: Host + ?Sized>(h: &mut H, npc: &H::Npc) -> Result<bool> {
    if !h.npc_attacking(npc)? && !h.npc_in_combat(npc)? {
        suit_clear(h, npc)?;
        return Ok(true);
    }
    Ok(false)
}

/// ArmourSuitNPC's `clear()`: `super.clear()`, then the suit's scenery back
/// at its spawn location.
pub fn suit_clear<H: Host + ?Sized>(h: &mut H, npc: &H::Npc) -> Result<()> {
    h.npc_clear_base(npc)?;
    let at = h.npc_spawn_location(npc)?;
    h.add_object(SUIT_SCENERY, at, SUIT_SCENERY_ROTATION)
}

pub const LADDER_CLASS: &str =
    "content.region.kandarin.gnomestronghold.handlers.GnomeStrongholdLadderListener";
/// `PluginInteraction(Scenery.LADDER_1747, Scenery.LADDER_1746)`.
pub const LADDERS: [i32; 2] = [1747, 1746];
/// `ClimbActionHandler.CLIMB_UP` and `CLIMB_DOWN`.
pub const CLIMB_UP: i32 = 828;
pub const CLIMB_DOWN: i32 = 827;

/// The listener's MovementPulse: the ladder it faces, the climb's
/// animation and destination.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LadderClimb {
    pub ladder: [i32; 3],
    pub animation: i32,
    pub destination: [i32; 3],
}

/// What GnomeStrongholdLadderListener asks of the world.
pub trait LadderHost {
    fn interaction_locked(&mut self) -> Result<bool>;
    fn movement_locked(&mut self) -> Result<bool>;
    /// `player.pulseManager.run(MovementPulse(player, node, null, { approach }))`.
    fn run_movement_pulse(
        &mut self,
        node: &Node,
        approach: [i32; 3],
        climb: LadderClimb,
    ) -> Result<()>;
    /// `player.faceLocation(location)`.
    fn face_location(&mut self, at: [i32; 3]) -> Result<()>;
    /// `ClimbActionHandler.climb(player, animation, destination)`.
    fn climb(&mut self, animation: i32, destination: [i32; 3]) -> Result<()>;
}

/// Whether the listener's `handle` answers for this node (`climbingUp ||
/// climbingDown`): the lower 1747 or the upper 1746 at 2408,3435.
pub fn ladder_is_this(node: &Node) -> bool {
    (node.id == 1747 && node.location == [2408, 3435, 0])
        || (node.id == 1746 && node.location == [2408, 3435, 1])
}

/// GnomeStrongholdLadderListener.handle(player, node): only the lower 1747
/// and the upper 1746 at 2408,3435 answer (false elsewhere, so the option
/// handler runs); a locked player is refused (true).
pub fn ladder_handle<H: LadderHost + ?Sized>(h: &mut H, node: &Node) -> Result<bool> {
    if !ladder_is_this(node) {
        return Ok(false);
    }
    let up = node.id == 1747;
    if h.interaction_locked()? || h.movement_locked()? {
        return Ok(true);
    }
    let (lower_landing, upper_landing) = ([2408, 3434, 0], [2408, 3436, 1]);
    let (approach, destination, animation) = if up {
        (lower_landing, upper_landing, CLIMB_UP)
    } else {
        (upper_landing, lower_landing, CLIMB_DOWN)
    };
    h.run_movement_pulse(
        node,
        approach,
        LadderClimb {
            ladder: node.location,
            animation,
            destination,
        },
    )?;
    Ok(true)
}

/// The MovementPulse's `pulse()`: face the ladder, climb; finished.
pub fn ladder_pulse<H: LadderHost + ?Sized>(h: &mut H, climb: &LadderClimb) -> Result<bool> {
    h.face_location(climb.ladder)?;
    h.climb(climb.animation, climb.destination)?;
    Ok(true)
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
