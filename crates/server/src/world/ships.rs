//! Ship travel: `Ships` and `ShipTravelPulse` (content.global.travel.ship),
//! the fares and talks that sail them (SeamanDialoguePlugin with
//! SeamanListener, CustomsOfficerDialogue with CustomsOfficerPlugin,
//! CaptainBarnabyListener with CaptainBarnabyDialogue, MonkOfEntranaDialogue
//! with EntranaListeners and its armour-check file) and PortsObjectPlugin's
//! gangplanks and ladders.
//!
//! Differential corpus: `fixtures/ships` (oracle/ships), replayed by
//! `tests/ships.rs` over this module with the oracle's declared state.
//! Every outside call is a [`Host`] method, recorded by the replay host in
//! the oracle's form.

/// `END_DIALOGUE`.
pub const END_DIALOGUE: i32 = 1_000_000;
/// `Items.COINS_995`, the Karamja rum (`Item(431)`) and
/// `Items.RING_OF_CHAROSA_6465`.
pub const COINS: i32 = 995;
pub const RUM: i32 = 431;
pub const RING_OF_CHAROS: i32 = 6465;
/// `EquipmentContainer.SLOT_RING`.
pub const SLOT_RING: i32 = 12;
/// `NPCs.CAPTAIN_BARNABY_4974`.
pub const BARNABY: i32 = 4974;
/// The varp the pulse sets to the ship's config (75).
pub const SHIP_VARP: i32 = 75;
/// The pulse's interfaces: the sailing screen, Crandor's arrival screen and
/// its overlay.
pub const SAILING_INTERFACE: i32 = 299;
pub const CRANDOR_INTERFACE: i32 = 317;
pub const CRANDOR_OVERLAY: i32 = 544;

pub const SEAMAN_CLASS: &str = "content.global.travel.ship.SeamanDialoguePlugin";
pub const SEAMAN_LISTENER_CLASS: &str = "content.region.asgarnia.portsarim.handlers.SeamanListener";
pub const CUSTOMS_CLASS: &str = "content.region.karamja.dialogue.CustomsOfficerDialogue";
pub const CUSTOMS_PLUGIN_CLASS: &str = "content.region.karamja.handlers.CustomsOfficerPlugin";
pub const BARNABY_CLASS: &str = "content.region.kandarin.ardougne.dialogue.CaptainBarnabyListener";
pub const BARNABY_FILE_CLASS: &str =
    "content.region.kandarin.ardougne.dialogue.CaptainBarnabyDialogue";
pub const MONK_CLASS: &str = "content.region.asgarnia.portsarim.dialogue.MonkOfEntranaDialogue";
pub const ENTRANA_CLASS: &str = "content.region.misc.entrana.handlers.EntranaListeners";
/// The anonymous DialogueFile of EntranaListeners' armour check.
pub const ENTRANA_FILE_CLASS: &str =
    "content.region.misc.entrana.handlers.EntranaListeners$defineListeners$2$1";
pub const PORTS_CLASS: &str = "content.region.asgarnia.portsarim.handlers.PortsObjectPlugin";
pub const PULSE_CLASS: &str = "content.global.travel.ship.ShipTravelPulse";

/// A failure of the original's evaluation, or a refusal of the host.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// A `NullPointerException`.
    Null,
    /// The host failed or refused (by name).
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

/// `Ships`, in declaration order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ship {
    PortSarimToEntrana,
    EntranaToPortSarim,
    PortSarimToCrandor,
    CrandorToPortSarim,
    PortSarimToKaramaja,
    KaramjamaToPortSarim,
    ArdougneToBrimhaven,
    BrimhavenToArdougne,
    CairnIslandToPortKhazard,
    PortKhazardToShipYard,
    ShipYardToPortKhazard,
    CairnIslandToPortSarim,
    PortSarimToPestControl,
    PestToPortSarim,
    FeldipToKaramja,
    KaramjaToFeldip,
}

/// `Ships(location, config, delay, name)` with the constant's name.
struct ShipData {
    constant: &'static str,
    location: [i32; 3],
    config: i32,
    delay: i32,
    name: &'static str,
}

const SHIP_DATA: [ShipData; 16] = [
    ShipData {
        constant: "PORT_SARIM_TO_ENTRANA",
        location: [2834, 3331, 1],
        config: 1,
        delay: 15,
        name: "Entrana",
    },
    ShipData {
        constant: "ENTRANA_TO_PORT_SARIM",
        location: [3048, 3234, 0],
        config: 2,
        delay: 15,
        name: "Port Sarim",
    },
    ShipData {
        constant: "PORT_SARIM_TO_CRANDOR",
        location: [2849, 3238, 0],
        config: 3,
        delay: 12,
        name: "Crandor",
    },
    ShipData {
        constant: "CRANDOR_TO_PORT_SARIM",
        location: [2834, 3335, 0],
        config: 4,
        delay: 13,
        name: "Port Sarim",
    },
    ShipData {
        constant: "PORT_SARIM_TO_KARAMAJA",
        location: [2956, 3143, 1],
        config: 5,
        delay: 9,
        name: "Karamja",
    },
    ShipData {
        constant: "KARAMJAMA_TO_PORT_SARIM",
        location: [3029, 3217, 0],
        config: 6,
        delay: 8,
        name: "Port Sarim",
    },
    ShipData {
        constant: "ARDOUGNE_TO_BRIMHAVEN",
        location: [2775, 3234, 1],
        config: 7,
        delay: 4,
        name: "Brimhaven",
    },
    ShipData {
        constant: "BRIMHAVEN_TO_ARDOUGNE",
        location: [2683, 3268, 1],
        config: 8,
        delay: 4,
        name: "Ardougne",
    },
    ShipData {
        constant: "CAIRN_ISLAND_TO_PORT_KHAZARD",
        location: [2676, 3170, 0],
        config: 10,
        delay: 8,
        name: "Port Khazard",
    },
    ShipData {
        constant: "PORT_KHAZARD_TO_SHIP_YARD",
        location: [2998, 3043, 0],
        config: 11,
        delay: 23,
        name: "the Ship Yard",
    },
    ShipData {
        constant: "SHIP_YARD_TO_PORT_KHAZARD",
        location: [2676, 3170, 0],
        config: 12,
        delay: 23,
        name: "Port Khazard",
    },
    ShipData {
        constant: "CAIRN_ISLAND_TO_PORT_SARIM",
        location: [3048, 3234, 0],
        config: 13,
        delay: 17,
        name: "Port Sarim",
    },
    ShipData {
        constant: "PORT_SARIM_TO_PEST_CONTROL",
        location: [2663, 2676, 1],
        config: 14,
        delay: 12,
        name: "Pest Control",
    },
    ShipData {
        constant: "PEST_TO_PORT_SARIM",
        location: [3041, 3198, 1],
        config: 15,
        delay: 12,
        name: "Port Sarim",
    },
    ShipData {
        constant: "FELDIP_TO_KARAMJA",
        location: [2763, 2956, 0],
        config: 16,
        delay: 10,
        name: "Karamja",
    },
    ShipData {
        constant: "KARAMJA_TO_FELDIP",
        location: [2763, 2956, 0],
        config: 17,
        delay: 10,
        name: "Feldip",
    },
];

impl Ship {
    pub const ALL: [Ship; 16] = [
        Ship::PortSarimToEntrana,
        Ship::EntranaToPortSarim,
        Ship::PortSarimToCrandor,
        Ship::CrandorToPortSarim,
        Ship::PortSarimToKaramaja,
        Ship::KaramjamaToPortSarim,
        Ship::ArdougneToBrimhaven,
        Ship::BrimhavenToArdougne,
        Ship::CairnIslandToPortKhazard,
        Ship::PortKhazardToShipYard,
        Ship::ShipYardToPortKhazard,
        Ship::CairnIslandToPortSarim,
        Ship::PortSarimToPestControl,
        Ship::PestToPortSarim,
        Ship::FeldipToKaramja,
        Ship::KaramjaToFeldip,
    ];
    fn data(self) -> &'static ShipData {
        &SHIP_DATA[self as usize]
    }
    /// The enum constant's name.
    pub fn constant(self) -> &'static str {
        self.data().constant
    }
    pub fn from_constant(name: &str) -> Option<Ship> {
        Ship::ALL.into_iter().find(|s| s.constant() == name)
    }
    pub fn location(self) -> [i32; 3] {
        self.data().location
    }
    pub fn config(self) -> i32 {
        self.data().config
    }
    pub fn delay(self) -> i32 {
        self.data().delay
    }
    /// `getName()`: the destination's name.
    pub fn name(self) -> &'static str {
        self.data().name
    }
}

/// The FacialExpressions the classes name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Expr {
    HalfGuilty,
    Friendly,
    OldNormal,
}
impl Expr {
    pub fn name(self) -> &'static str {
        match self {
            Expr::HalfGuilty => "HALF_GUILTY",
            Expr::Friendly => "FRIENDLY",
            Expr::OldNormal => "OLD_NORMAL",
        }
    }
}

/// Who `sendDialogues` speaks for: the player, or an NPC of the id (the
/// plugin's `npc` field, or a file's fresh `NPC(id)`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Speaker {
    Player,
    Npc(i32),
}

/// The diaries the classes name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiaryType {
    Karamja,
    Falador,
}
impl DiaryType {
    pub fn name(self) -> &'static str {
        match self {
            DiaryType::Karamja => "KARAMJA",
            DiaryType::Falador => "FALADOR",
        }
    }
}

/// The three dialogue plugins.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plugin {
    Seaman,
    Customs,
    Monk,
}
impl Plugin {
    pub fn class(self) -> &'static str {
        match self {
            Plugin::Seaman => SEAMAN_CLASS,
            Plugin::Customs => CUSTOMS_CLASS,
            Plugin::Monk => MONK_CLASS,
        }
    }
    pub fn simple_name(self) -> &'static str {
        let class = self.class();
        &class[class.rfind('.').map_or(0, |i| i + 1)..]
    }
    /// `getIds()`.
    pub fn ids(self) -> &'static [i32] {
        match self {
            Plugin::Seaman => &[377, 378, 376],
            Plugin::Customs => &[380],
            Plugin::Monk => &[2728, 657, 2729, 2730, 2731, 658],
        }
    }
}

/// The two DialogueFiles: CaptainBarnabyDialogue, and EntranaListeners'
/// anonymous file with the monk id of its loop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum File {
    Barnaby,
    EntranaRefused(i32),
}
impl File {
    pub fn class(self) -> &'static str {
        match self {
            File::Barnaby => BARNABY_FILE_CLASS,
            File::EntranaRefused(_) => ENTRANA_FILE_CLASS,
        }
    }
}

/// An InteractionListener handler of these classes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Listener {
    /// SeamanListener's `on(NPC, "pay-fare")`.
    SeamanPayFare,
    /// CaptainBarnabyListener's "talk-to" and "pay-fare".
    BarnabyTalk,
    BarnabyPay,
    /// EntranaListeners' "take-boat" off Entrana and to it (the monk id).
    TakeBoatHome,
    TakeBoatEntrana(i32),
}

/// The interaction types (IntType's names).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Npc,
    Scenery,
}
impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Npc => "NPC",
            Kind::Scenery => "SCENERY",
        }
    }
}

/// The registrations of the classes' scan entries, in source order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Registration {
    /// `init()`: the plugin under the key.
    Dialogue(i32, Plugin),
    /// `on(id, type, option)`.
    On(Kind, i32, &'static str, Listener),
    /// `on(type, option)`.
    OnOption(Kind, &'static str, Listener),
    /// `SceneryDefinition.forId(id).getHandlers().put(key, PortsObjectPlugin)`.
    SceneryHandler(i32, &'static str),
    /// `NPCDefinition.forId(id).getHandlers().put(key, CustomsOfficerPlugin)`.
    NpcHandler(i32, &'static str),
}

/// PortsObjectPlugin's registrations: (id, key).
pub const PORT_OBJECTS: [(i32, &str); 34] = [
    (2412, "option:cross"),
    (2413, "option:cross"),
    (17404, "option:cross"),
    (17405, "option:cross"),
    (2083, "option:cross"),
    (2084, "option:cross"),
    (14304, "option:cross"),
    (14305, "option:cross"),
    (2593, "option:cross"),
    (2415, "option:cross"),
    (2414, "option:cross"),
    (2081, "option:cross"),
    (2082, "option:cross"),
    (17398, "option:cross"),
    (17399, "option:cross"),
    (17394, "option:cross"),
    (17395, "option:cross"),
    (69, "option:cross"),
    (17401, "option:cross"),
    (17400, "option:cross"),
    (2087, "option:cross"),
    (2088, "option:cross"),
    (2086, "option:cross"),
    (2085, "option:cross"),
    (17402, "option:cross"),
    (17403, "option:cross"),
    (17392, "option:cross"),
    (17393, "option:cross"),
    (11209, "option:cross"),
    (14307, "option:cross"),
    (14306, "option:cross"),
    (2590, "option:climb-down"),
    (2592, "option:climb-up"),
    (2594, "option:cross"),
];

/// The registrations a scanned class makes (ClassScanner's DIALOGUE
/// `init()`, OptionHandler `newInstance(null)`, InteractionListener
/// `defineListeners()`), in order; `None` for a class of no concern here.
pub fn registrations(class: &str) -> Option<Vec<Registration>> {
    let dialogue = |p: Plugin| {
        p.ids()
            .iter()
            .map(|&id| Registration::Dialogue(id, p))
            .collect()
    };
    Some(match class {
        SEAMAN_LISTENER_CLASS => vec![Registration::OnOption(
            Kind::Npc,
            "pay-fare",
            Listener::SeamanPayFare,
        )],
        BARNABY_CLASS => vec![
            Registration::On(Kind::Npc, BARNABY, "talk-to", Listener::BarnabyTalk),
            Registration::On(Kind::Npc, BARNABY, "pay-fare", Listener::BarnabyPay),
        ],
        ENTRANA_CLASS => {
            let mut r: Vec<Registration> = [2730, 658, 2731]
                .into_iter()
                .map(|id| Registration::On(Kind::Npc, id, "take-boat", Listener::TakeBoatHome))
                .collect();
            r.extend([2728, 657, 2729].into_iter().map(|id| {
                Registration::On(Kind::Npc, id, "take-boat", Listener::TakeBoatEntrana(id))
            }));
            r
        }
        SEAMAN_CLASS => dialogue(Plugin::Seaman),
        MONK_CLASS => dialogue(Plugin::Monk),
        CUSTOMS_CLASS => dialogue(Plugin::Customs),
        PORTS_CLASS => PORT_OBJECTS
            .iter()
            .map(|&(id, key)| Registration::SceneryHandler(id, key))
            .collect(),
        CUSTOMS_PLUGIN_CLASS => vec![
            Registration::NpcHandler(380, "option:pay-fare"),
            Registration::NpcHandler(381, "option:pay-fare"),
        ],
        _ => return None,
    })
}

/// Everything the classes call outside themselves. The player (and, in a
/// plugin or file, its interpreter) is the host's.
pub trait Host {
    // The dialogue interpreter.
    fn send_dialogues(&mut self, who: Speaker, expr: Option<Expr>, lines: &[&str]) -> Result<()>;
    fn send_dialogue(&mut self, lines: &[&str]) -> Result<()>;
    fn send_options(&mut self, title: &str, options: &[&str]) -> Result<()>;
    /// `interpreter.close()` (DialoguePlugin.end, DialogueFile.end).
    fn close(&mut self) -> Result<()>;
    /// `dialogueInterpreter.open(key, npc[, true])`; `npc` is the node's id,
    /// `None` for null (`Repository.findNPC` found none).
    fn open(&mut self, key: i32, npc: Option<i32>, fare: bool) -> Result<()>;
    /// A file's `npcl(msg)` and `playerl(msg)`.
    fn npcl(&mut self, msg: &str) -> Result<()>;
    fn playerl(&mut self, msg: &str) -> Result<()>;
    /// ContentAPI `openDialogue(player, file[, npc])`.
    fn open_file(&mut self, file: File, npc: Option<i32>) -> Result<()>;
    // The player.
    fn quest_complete(&mut self, quest: &str) -> Result<bool>;
    fn quest_stage(&mut self, quest: &str) -> Result<i32>;
    /// `getSavedData().getQuestData().getDragonSlayerAttribute(name)`.
    fn dragon_slayer_attribute(&mut self, name: &str) -> Result<bool>;
    /// `getEquipment().get(slot)`: the item's id.
    fn equipment_get(&mut self, slot: i32) -> Result<Option<i32>>;
    /// `getDiary(type).isComplete(level)`, `isComplete(level, index)`,
    /// `updateTask(player, level, index, complete)`.
    fn diary_level_complete(&mut self, diary: DiaryType, level: i32) -> Result<bool>;
    fn diary_task_complete(&mut self, diary: DiaryType, level: i32, index: i32) -> Result<bool>;
    fn diary_update(
        &mut self,
        diary: DiaryType,
        level: i32,
        index: i32,
        complete: bool,
    ) -> Result<()>;
    /// `getAchievementDiaryManager().finishTask(player, type, level, index)`.
    fn diary_finish(&mut self, diary: DiaryType, level: i32, index: i32) -> Result<()>;
    fn karamja_glove(&mut self) -> Result<i32>;
    /// The inventory's `contains(id, amount)`, `containsItem(item)`,
    /// `getAmount(item)`, `remove(item)`.
    fn contains(&mut self, id: i32, amount: i32) -> Result<bool>;
    fn contains_item(&mut self, id: i32, amount: i32) -> Result<bool>;
    fn get_amount(&mut self, id: i32) -> Result<i32>;
    fn remove(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// ContentAPI `removeItem(player, Item(id, amount))`.
    fn api_remove_item(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `getPacketDispatch().sendMessage(text)`.
    fn dispatch_message(&mut self, text: &str) -> Result<()>;
    /// ContentAPI `sendMessage(player, text)`.
    fn api_send_message(&mut self, text: &str) -> Result<()>;
    fn location(&mut self) -> Result<[i32; 3]>;
    fn play_jingle(&mut self, id: i32) -> Result<()>;
    /// `getPulseManager().run(new ShipTravelPulse(player, ship))`.
    fn run_pulse(&mut self, ship: Ship) -> Result<()>;
    fn can_enter_entrana(&mut self) -> Result<bool>;
    /// `getProperties().setTeleportLocation(location)`.
    fn teleport(&mut self, at: [i32; 3]) -> Result<()>;
    /// `ClimbActionHandler.climb(player, new Animation(anim), destination)`.
    fn climb(&mut self, anim: i32, at: [i32; 3]) -> Result<()>;
    /// `Repository.findNPC(id)`: whether one was found (the host keeps it
    /// for the `open` that follows).
    fn find_npc(&mut self, id: i32) -> Result<bool>;
    // ShipTravelPulse's calls.
    fn lock(&mut self, ticks: i32) -> Result<()>;
    fn unlock(&mut self) -> Result<()>;
    fn open_interface(&mut self, id: i32) -> Result<()>;
    fn open_overlay(&mut self, id: i32) -> Result<()>;
    fn close_interface(&mut self) -> Result<()>;
    /// `PacketRepository.send(MinimapState, new MinimapStateContext(player, state))`.
    fn minimap_state(&mut self, state: i32) -> Result<()>;
    fn set_varp(&mut self, index: i32, value: i32, save: bool) -> Result<()>;
}

/// `Location.getDistance`: the Euclidean distance on x and y.
pub fn distance(a: [i32; 3], b: [i32; 3]) -> f64 {
    let dx = a[0].wrapping_sub(b[0]);
    let dy = a[1].wrapping_sub(b[1]);
    f64::from(dx.wrapping_mul(dx).wrapping_add(dy.wrapping_mul(dy))).sqrt()
}

/// `ship.sail(player)`.
pub fn sail<H: Host + ?Sized>(h: &mut H, ship: Ship) -> Result<()> {
    h.run_pulse(ship)
}

/// ShipTravelPulse's state: the ship and the counter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TravelPulse {
    pub ship: Ship,
    pub counter: i32,
}
impl TravelPulse {
    pub fn new(ship: Ship) -> Self {
        Self { ship, counter: 0 }
    }

    /// `pulse()`: whether the pulse ends.
    pub fn pulse<H: Host + ?Sized>(&mut self, h: &mut H) -> Result<bool> {
        let counter = self.counter;
        self.counter = self.counter.wrapping_add(1);
        match counter {
            0 => self.prepare(h)?,
            1 => {
                if self.ship != Ship::PortSarimToCrandor {
                    h.teleport(self.ship.location())?;
                }
            }
            _ => {
                if self.counter == self.ship.delay() {
                    self.arrive(h)?;
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    fn arrive<H: Host + ?Sized>(&self, h: &mut H) -> Result<()> {
        h.unlock()?;
        h.set_varp(SHIP_VARP, 0, false)?;
        h.close_interface()?;
        h.minimap_state(0)?;
        if self.ship.name() != "Crandor" {
            h.send_dialogue(&[&format!("The ship arrives at {}.", self.ship.name())])?;
            h.close_interface()?;
        } else {
            h.open_interface(CRANDOR_INTERFACE)?;
            h.minimap_state(2)?;
            h.open_overlay(CRANDOR_OVERLAY)?;
            h.open_interface(CRANDOR_INTERFACE)?;
        }
        if self.ship == Ship::KaramjamaToPortSarim {
            h.diary_finish(DiaryType::Karamja, 0, 3)?;
        }
        if self.ship == Ship::BrimhavenToArdougne {
            h.diary_finish(DiaryType::Karamja, 0, 4)?;
        }
        if self.ship == Ship::CairnIslandToPortKhazard {
            h.diary_finish(DiaryType::Karamja, 1, 6)?;
        }
        Ok(())
    }

    fn prepare<H: Host + ?Sized>(&self, h: &mut H) -> Result<()> {
        h.lock(self.ship.delay().wrapping_add(1))?;
        h.open_interface(SAILING_INTERFACE)?;
        h.minimap_state(2)?;
        h.set_varp(SHIP_VARP, self.ship.config(), false)
    }
}

/// One open dialogue plugin: its class, `stage` and `npc` field (the id).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Talk {
    pub plugin: Plugin,
    pub stage: i32,
    pub npc: Option<i32>,
}

const PIRATES_TREASURE: &str = "PIRATES_TREASURE";
const DRAGON_SLAYER: &str = "DRAGON_SLAYER";
const FARE_REFUSED: &str =
    "You may only use the Pay-fare option after completing Pirate's Treasure.";
/// CustomsOfficerDialogue's LOCATIONS: Brimhaven's and Karamja's docks.
const CUSTOMS_LOCATIONS: [[i32; 3]; 2] = [[2771, 3227, 0], [2954, 3147, 0]];

impl Talk {
    pub fn new(plugin: Plugin) -> Self {
        Self {
            plugin,
            stage: 0,
            npc: None,
        }
    }

    fn npc_says<H: Host + ?Sized>(
        &self,
        h: &mut H,
        expr: Option<Expr>,
        lines: &[&str],
    ) -> Result<()> {
        // `sendDialogues(npc, ...)` with the field (null speaks for no one).
        match self.npc {
            Some(id) => h.send_dialogues(Speaker::Npc(id), expr, lines),
            None => Err(Error::Binding("sendDialogues of a null NPC".into())),
        }
    }

    fn player_says<H: Host + ?Sized>(h: &mut H, expr: Option<Expr>, lines: &[&str]) -> Result<()> {
        h.send_dialogues(Speaker::Player, expr, lines)
    }

    /// `open(args)`: `npc` is `args[0]`'s id; `fare` is a second argument.
    pub fn open<H: Host + ?Sized>(&mut self, h: &mut H, npc: i32, fare: bool) -> Result<bool> {
        self.npc = Some(npc);
        match self.plugin {
            Plugin::Seaman => self.seaman_open(h, fare),
            Plugin::Customs => self.customs_open(h, fare),
            Plugin::Monk => self.monk_open(h, npc),
        }
    }

    /// `handle(interfaceId, buttonId)`.
    pub fn handle<H: Host + ?Sized>(&mut self, h: &mut H, button: i32) -> Result<bool> {
        match self.plugin {
            Plugin::Seaman => self.seaman_handle(h, button),
            Plugin::Customs => self.customs_handle(h, button),
            Plugin::Monk => self.monk_handle(h, button),
        }
    }

    // SeamanDialoguePlugin.

    fn seaman_open<H: Host + ?Sized>(&mut self, h: &mut H, fare: bool) -> Result<bool> {
        if fare && h.quest_complete(PIRATES_TREASURE)? {
            if h.equipment_get(SLOT_RING)?.is_some()
                && h.equipment_get(SLOT_RING)?.ok_or(Error::Null)? == RING_OF_CHAROS
            {
                self.seaman_travel(h)?;
            } else if h.diary_level_complete(DiaryType::Karamja, 0)? {
                self.seaman_pay(h, 15)?;
            } else {
                self.seaman_pay(h, 30)?;
            }
            return Ok(true);
        } else {
            h.dispatch_message(FARE_REFUSED)?;
        }
        self.npc_says(
            h,
            Some(Expr::HalfGuilty),
            &["Do you want to go on a trip to Karamja?"],
        )?;
        self.stage = 0;
        Ok(true)
    }

    fn seaman_handle<H: Host + ?Sized>(&mut self, h: &mut H, button: i32) -> Result<bool> {
        let hg = Some(Expr::HalfGuilty);
        match self.stage {
            0 => {
                self.npc_says(h, hg, &["The trip will cost you 30 coins."])?;
                self.stage = 1;
            }
            1 => {
                let mut charos = false;
                if h.equipment_get(SLOT_RING)?.is_some() {
                    charos = h.equipment_get(SLOT_RING)?.ok_or(Error::Null)? == RING_OF_CHAROS;
                }
                if charos {
                    h.send_options(
                        "Select an Option",
                        &[
                            "Yes, please.",
                            "No, thank you.",
                            "(Charm) Or I could pay you nothing at all...",
                        ],
                    )?;
                } else {
                    h.send_options("Select an Option", &["Yes, please.", "No, thank you."])?;
                }
                self.stage = 2;
            }
            2 => match button {
                1 => {
                    Self::player_says(h, hg, &["Yes, please."])?;
                    self.stage = if h.diary_level_complete(DiaryType::Karamja, 0)? {
                        9
                    } else {
                        11
                    };
                }
                2 => {
                    Self::player_says(h, hg, &["No, thank you."])?;
                    self.stage = 20;
                }
                3 => {
                    Self::player_says(h, hg, &["Or I could pay you nothing at all..."])?;
                    self.stage = 5;
                }
                _ => {}
            },
            5 => {
                self.npc_says(h, hg, &["Mmmm ... Nothing at all you say ..."])?;
                self.stage = 6;
            }
            6 => {
                self.npc_says(h, hg, &["Yes, why not - jump aboard then."])?;
                if !h.diary_task_complete(DiaryType::Falador, 1, 10)? {
                    h.diary_update(DiaryType::Falador, 1, 10, true)?;
                }
                self.stage = 30;
            }
            9 => {
                self.npc_says(
                    h,
                    hg,
                    &[
                        "Wait a minute... Aren't those Karamja gloves?",
                        "Thought I'd seen you helping around the island.",
                        "You can go on half price - 15 coins.",
                    ],
                )?;
                self.stage = 10;
            }
            10 => self.seaman_pay(h, 15)?,
            11 => self.seaman_pay(h, 30)?,
            20 => h.close()?,
            30 => self.seaman_travel(h)?,
            _ => {}
        }
        Ok(true)
    }

    fn seaman_pay<H: Host + ?Sized>(&mut self, h: &mut H, price: i32) -> Result<()> {
        if !h.contains(COINS, price)? {
            Self::player_says(
                h,
                Some(Expr::HalfGuilty),
                &["Sorry, I don't have enough coins for that."],
            )?;
            self.stage = 20;
        } else {
            h.remove(COINS, price)?;
            h.dispatch_message(&format!("You pay {price} coins and board the ship."))?;
            self.seaman_travel(h)?;
        }
        Ok(())
    }

    fn seaman_travel<H: Host + ?Sized>(&mut self, h: &mut H) -> Result<()> {
        h.close()?;
        sail(h, Ship::PortSarimToKaramaja)?;
        h.play_jingle(172)
    }

    // CustomsOfficerDialogue.

    fn customs_price<H: Host + ?Sized>(h: &mut H) -> Result<i32> {
        Ok(if h.karamja_glove()? != -1 { 15 } else { 30 })
    }

    fn customs_legal<H: Host + ?Sized>(&mut self, h: &mut H) -> Result<()> {
        let price = Self::customs_price(h)?;
        let charge = format!("you need to pay a boarding charge of {price} coins.");
        self.npc_says(
            h,
            Some(Expr::HalfGuilty),
            &[
                "Well you've got some odd stuff, but it's all legal. Now",
                &charge,
            ],
        )?;
        self.stage = 121;
        Ok(())
    }

    fn customs_open<H: Host + ?Sized>(&mut self, h: &mut H, fare: bool) -> Result<bool> {
        if fare && h.quest_complete(PIRATES_TREASURE)? {
            if h.contains_item(RUM, 1)? {
                self.npc_says(h, None, &["Aha, trying to smuggle rum are we?"])?;
                self.stage = 900;
                return Ok(true);
            }
            self.customs_legal(h)?;
            return Ok(true);
        }
        self.npc_says(h, Some(Expr::HalfGuilty), &["Can I help you?"])?;
        self.stage = 0;
        Ok(true)
    }

    fn customs_handle<H: Host + ?Sized>(&mut self, h: &mut H, button: i32) -> Result<bool> {
        let hg = Some(Expr::HalfGuilty);
        match self.stage {
            0 => {
                h.send_options(
                    "Select an Option",
                    &[
                        "Can I journey on this ship?",
                        "Does Karamja have unusual customs then?",
                    ],
                )?;
                self.stage = 1;
            }
            1 => match button {
                1 => {
                    Self::player_says(h, hg, &["Can I journey on this ship?"])?;
                    self.stage = 10;
                }
                2 => {
                    Self::player_says(h, hg, &["Does Karamja have unusual customs then?"])?;
                    self.stage = 20;
                }
                _ => {}
            },
            10 => {
                self.npc_says(h, hg, &["You need to be searched before you can board?"])?;
                self.stage = 11;
            }
            11 => {
                h.send_options(
                    "Select an Option",
                    &[
                        "Why?",
                        "Search away, I have nothing to hide.",
                        "You're not putting your hands on my things!",
                    ],
                )?;
                self.stage = 12;
            }
            12 => match button {
                1 => {
                    Self::player_says(h, hg, &["Why?"])?;
                    self.stage = 110;
                }
                2 => {
                    Self::player_says(h, hg, &["Search away, I have nothing to hide."])?;
                    self.stage = 120;
                }
                3 => {
                    Self::player_says(h, hg, &["You're not putting your hands on my things!"])?;
                    self.stage = 130;
                }
                _ => {}
            },
            20 => {
                self.npc_says(h, hg, &["I'm not that sort of customs officer."])?;
                self.stage = 21;
            }
            21 | 111 | 131 | 220 => h.close()?,
            110 => {
                self.npc_says(
                    h,
                    hg,
                    &[
                        "Because Asgarnia has banned the import of intoxicating",
                        "spirits.",
                    ],
                )?;
                self.stage = 111;
            }
            120 => {
                if h.contains_item(RUM, 1)? {
                    self.npc_says(h, None, &["Aha, trying to smuggle rum are we?"])?;
                    self.stage = 900;
                    return Ok(true);
                }
                self.customs_legal(h)?;
            }
            121 => {
                h.send_options("Select an Option", &["Ok.", "Oh, I'll not bother then."])?;
                self.stage = 122;
            }
            900 => {
                Self::player_says(h, hg, &["Umm... it's for personal use?"])?;
                self.stage = 901;
            }
            901 => {
                // `for (i = 0; i < getAmount(RUM); i++) remove(RUM)`: the
                // amount is read again after each removal.
                let mut i = 0;
                while i < h.get_amount(RUM)? {
                    h.remove(RUM, 1)?;
                    i += 1;
                }
                h.dispatch_message("The customs officer confiscates your rum.")?;
                h.dispatch_message(
                    "You will need to find some way to smuggle it off the island...",
                )?;
                h.close()?;
            }
            122 => match button {
                1 => {
                    Self::player_says(h, hg, &["Ok."])?;
                    self.stage = 210;
                }
                2 => {
                    Self::player_says(h, hg, &["Oh, I'll not bother then."])?;
                    self.stage = 220;
                }
                _ => {}
            },
            210 => {
                let price = Self::customs_price(h)?;
                if !h.contains_item(COINS, price)? || !h.remove(COINS, price)? {
                    Self::player_says(h, None, &["Sorry, I don't seem to have enough coins."])?;
                    self.stage = 220;
                    return Ok(true);
                }
                h.close()?;
                let mut ship = None;
                if distance(h.location()?, CUSTOMS_LOCATIONS[0]) < 40.0 {
                    ship = Some(Ship::BrimhavenToArdougne);
                }
                if distance(h.location()?, CUSTOMS_LOCATIONS[1]) < 40.0 {
                    ship = Some(Ship::KaramjamaToPortSarim);
                }
                let price = Self::customs_price(h)?;
                h.dispatch_message(&format!("You pay {price} coins and board the ship."))?;
                let ship = ship.ok_or(Error::Null)?;
                sail(h, ship)?;
                h.play_jingle(if ship == Ship::BrimhavenToArdougne {
                    171
                } else {
                    172
                })?;
            }
            130 => {
                self.npc_says(h, hg, &["You're not getting on this ship then."])?;
                self.stage = 131;
            }
            _ => {}
        }
        Ok(true)
    }

    // MonkOfEntranaDialogue.

    fn monk_sail<H: Host + ?Sized>(h: &mut H, ship: Ship) -> Result<()> {
        sail(h, ship)?;
        h.play_jingle(172)
    }

    fn monk_open<H: Host + ?Sized>(&mut self, h: &mut H, npc: i32) -> Result<bool> {
        if npc == 2730 || npc == 658 || npc == 2731 {
            self.npc_says(h, None, &["Do you wish to leave holy Entrana?"])?;
            self.stage = 500;
            return Ok(true);
        }
        self.npc_says(
            h,
            Some(Expr::HalfGuilty),
            &[
                "Do you seek passage to holy Entrana? If so, you must",
                "leave your weaponry and armour behind. This is",
                "Saradomin's will.",
            ],
        )?;
        self.stage = 0;
        Ok(true)
    }

    fn monk_handle<H: Host + ?Sized>(&mut self, h: &mut H, button: i32) -> Result<bool> {
        match self.stage {
            0 => {
                h.send_options(
                    "Select an Option",
                    &["No, not right now.", "Yes, okay, I'm ready to go."],
                )?;
                self.stage = 1;
            }
            1 => match button {
                1 => {
                    Self::player_says(h, None, &["No, not right now."])?;
                    self.stage = 10;
                }
                2 => {
                    Self::player_says(h, None, &["Yes, okay, I'm ready to go."])?;
                    self.stage = 20;
                }
                _ => {}
            },
            10 => {
                self.npc_says(h, None, &["Very well."])?;
                self.stage = 11;
            }
            11 | 24 | 520 => h.close()?,
            20 => {
                self.npc_says(h, None, &["Very well. One moment please."])?;
                self.stage = 21;
            }
            21 => {
                h.send_dialogue(&["The monk quickly searches you."])?;
                self.stage = 22;
            }
            22 => {
                if !h.can_enter_entrana()? {
                    self.npc_says(h, None, &REFUSED)?;
                    self.stage = 23;
                    return Ok(true);
                }
                self.npc_says(
                    h,
                    None,
                    &["All is satisfactory. You may board the boat now."],
                )?;
                self.stage = 25;
            }
            23 => {
                self.npc_says(h, None, &DECEIVE)?;
                self.stage = 24;
            }
            25 => {
                h.close()?;
                Self::monk_sail(h, Ship::PortSarimToEntrana)?;
                if !h.diary_task_complete(DiaryType::Falador, 0, 14)? {
                    h.diary_update(DiaryType::Falador, 0, 14, true)?;
                }
            }
            500 => {
                h.send_options(
                    "Select an Option",
                    &["Yes, I'm ready to go.", "Not just yet."],
                )?;
                self.stage = 501;
            }
            501 => match button {
                1 => {
                    Self::player_says(h, None, &["Yes, I'm ready to go."])?;
                    self.stage = 510;
                }
                2 => {
                    Self::player_says(h, None, &["Not just yet."])?;
                    self.stage = 520;
                }
                _ => {}
            },
            510 => {
                self.npc_says(h, None, &["Okay, let's board..."])?;
                self.stage = 511;
            }
            511 => Self::monk_sail(h, Ship::EntranaToPortSarim)?,
            _ => {}
        }
        Ok(true)
    }
}

/// The monks' refusal, in both classes.
const REFUSED: [&str; 3] = [
    "NO WEAPONS OR ARMOUR are permitted on holy",
    "Entrana AT ALL. We will not allow you to travel there",
    "in breach of mighty Saradomin's edict.",
];
const DECEIVE: [&str; 2] = [
    "Do not try to deceive us again. Come back when you",
    "have laid down your Zamorakian instruments of death.",
];

/// A file's `handle(componentID, buttonID)` with its stage.
pub fn file_handle<H: Host + ?Sized>(
    h: &mut H,
    file: File,
    stage: &mut i32,
    button: i32,
) -> Result<()> {
    match file {
        File::Barnaby => match *stage {
            0 => {
                h.npcl("Do you want to go on a trip to Brimhaven?")?;
                *stage += 1;
            }
            1 => {
                h.npcl("The trip will cost you 30 coins.")?;
                *stage += 1;
            }
            2 => {
                h.send_options("Select an Option", &["Yes please.", "No, thank you."])?;
                *stage += 1;
            }
            3 => match button {
                1 => {
                    h.playerl("Yes please.")?;
                    *stage = 10;
                }
                2 => {
                    h.playerl("No, thank you.")?;
                    *stage = END_DIALOGUE;
                }
                _ => {}
            },
            10 => {
                if h.api_remove_item(COINS, 30)? {
                    barnaby_board(h)?;
                    *stage = END_DIALOGUE;
                } else {
                    h.playerl("Sorry, I don't seem to have enough coins.")?;
                    *stage = END_DIALOGUE;
                }
            }
            _ => {}
        },
        File::EntranaRefused(npc) => {
            // `this.npc = NPC(npc)`, then `npc(...)` of that NPC.
            let expr = if npc > 8591 {
                Expr::OldNormal
            } else {
                Expr::Friendly
            };
            match *stage {
                0 => {
                    h.send_dialogues(Speaker::Npc(npc), Some(expr), &REFUSED)?;
                    *stage += 1;
                }
                1 => {
                    h.send_dialogues(Speaker::Npc(npc), Some(expr), &DECEIVE)?;
                    *stage = END_DIALOGUE;
                }
                _ => {}
            }
        }
    }
    Ok(())
}

fn barnaby_board<H: Host + ?Sized>(h: &mut H) -> Result<()> {
    h.api_send_message("You pay 30 coins and board the ship.")?;
    h.play_jingle(171)?;
    sail(h, Ship::ArdougneToBrimhaven)
}

/// A listener's handler with the node's id: always `true`.
pub fn listener<H: Host + ?Sized>(h: &mut H, listener: Listener, npc: i32) -> Result<bool> {
    match listener {
        Listener::SeamanPayFare => h.open(npc, Some(npc), true)?,
        Listener::BarnabyTalk => h.open_file(File::Barnaby, Some(npc))?,
        Listener::BarnabyPay => {
            if h.api_remove_item(COINS, 30)? {
                barnaby_board(h)?;
            } else {
                h.api_send_message("You don't have enough coins.")?;
            }
        }
        Listener::TakeBoatHome => {
            sail(h, Ship::EntranaToPortSarim)?;
            h.play_jingle(172)?;
        }
        Listener::TakeBoatEntrana(id) => {
            if !h.can_enter_entrana()? {
                h.open_file(File::EntranaRefused(id), None)?;
                return Ok(true);
            }
            sail(h, Ship::PortSarimToEntrana)?;
            h.play_jingle(172)?;
            if !h.diary_task_complete(DiaryType::Falador, 0, 14)? {
                h.diary_update(DiaryType::Falador, 0, 14, true)?;
            }
        }
    }
    Ok(true)
}

/// CustomsOfficerPlugin's `handle(player, npc, option)`: always `true`.
pub fn customs_option<H: Host + ?Sized>(h: &mut H, npc: i32) -> Result<bool> {
    if !h.quest_complete(PIRATES_TREASURE)? {
        h.open(npc, Some(npc), false)?;
        h.dispatch_message(FARE_REFUSED)?;
        return Ok(true);
    }
    h.open(npc, Some(npc), true)?;
    Ok(true)
}

/// PortsObjectPlugin's destinations.
const PORT_SARIM: [[i32; 3]; 8] = [
    [3048, 3231, 1],
    [3048, 3234, 0],
    [3038, 3192, 0],
    [3038, 3189, 1],
    [3032, 3217, 1],
    [3029, 3217, 0],
    [3041, 3199, 1],
    [3041, 3202, 0],
];
const ENTRANA: [[i32; 3]; 2] = [[2834, 3331, 1], [2834, 3335, 0]];
const KARAMJA: [[i32; 3]; 4] = [
    [2956, 3143, 1],
    [2956, 3146, 0],
    [2957, 3158, 1],
    [2954, 3158, 0],
];
const CATHERBY: [[i32; 3]; 2] = [[2792, 3417, 1], [2792, 3414, 0]];
const BRIMHAVEN: [[i32; 3]; 4] = [
    [2763, 3238, 1],
    [2760, 3238, 0],
    [2775, 3234, 1],
    [2772, 3234, 0],
];
const ARDOUGNE: [[i32; 3]; 2] = [[2683, 3268, 1], [2683, 3271, 0]];
const PORT_KHAZARD: [[i32; 3]; 2] = [[2674, 3141, 1], [2674, 3144, 0]];
const PORT_PHASMATYS: [[i32; 3]; 2] = [[3705, 3503, 1], [3702, 3503, 0]];
const PEST_CONTROL: [[i32; 3]; 2] = [[2662, 2676, 1], [2659, 2676, 0]];
const BOARD: &str = "You board the ship.";
const DISEMBARK: &str = "You disembark the ship.";
const CUSTOMS_FIRST: &str = "You must speak to the Customs Officer before it will set sail.";

/// PortsObjectPlugin's `handle(player, scenery, option)`: always `true`.
pub fn ports_handle<H: Host + ?Sized>(h: &mut H, id: i32, option: &str) -> Result<bool> {
    let cross = |h: &mut H, at: [i32; 3]| h.teleport(at);
    match option {
        "climb-up" => h.climb(828, [3048, 3208, 1])?,
        "climb-down" => h.climb(828, [3048, 9640, 1])?,
        "cross" => match id {
            2594 => cross(h, [3047, 3204, 0])?,
            14306 => {
                cross(h, PEST_CONTROL[0])?;
                h.dispatch_message(BOARD)?;
            }
            14307 => {
                cross(h, PEST_CONTROL[1])?;
                h.dispatch_message(DISEMBARK)?;
            }
            2593 => {
                if h.quest_stage(DRAGON_SLAYER)? == 100 {
                    let found = h.find_npc(744)?;
                    h.open(744, found.then_some(744), true)?;
                    return Ok(true);
                }
                if !h.dragon_slayer_attribute("ship")? {
                    let found = h.find_npc(744)?;
                    h.open(744, found.then_some(744), true)?;
                } else {
                    h.dispatch_message(BOARD)?;
                    cross(h, [3047, 3207, 1])?;
                }
            }
            14304 => {
                cross(h, PORT_SARIM[6])?;
                h.dispatch_message(BOARD)?;
            }
            14305 => {
                cross(h, PORT_SARIM[7])?;
                h.dispatch_message(DISEMBARK)?;
            }
            2083 => cross(h, PORT_SARIM[4])?,
            2084 => cross(h, PORT_SARIM[5])?,
            17404 => cross(h, PORT_SARIM[3])?,
            17405 => cross(h, PORT_SARIM[2])?,
            11209 => h.send_dialogues(
                Speaker::Player,
                None,
                &[
                    "I don't think that whoever owns this ship will be happy",
                    "with me wandering all over it.",
                ],
            )?,
            17392 => cross(h, PORT_PHASMATYS[0])?,
            17393 => cross(h, PORT_PHASMATYS[1])?,
            17402 => cross(h, PORT_KHAZARD[0])?,
            17403 => cross(h, PORT_KHAZARD[1])?,
            2086 => cross(h, ARDOUGNE[1])?,
            2085 => {
                cross(h, ARDOUGNE[0])?;
                h.dispatch_message("You must speak to Captain Barnaby before it will set sail.")?;
            }
            2087 => {
                cross(h, BRIMHAVEN[2])?;
                h.dispatch_message(CUSTOMS_FIRST)?;
            }
            2088 => cross(h, BRIMHAVEN[3])?,
            17401 => cross(h, BRIMHAVEN[1])?,
            17400 => cross(h, BRIMHAVEN[0])?,
            69 => {
                let found = h.find_npc(563)?;
                h.open(563, found.then_some(563), true)?;
            }
            17394 => cross(h, CATHERBY[0])?,
            17395 => cross(h, CATHERBY[1])?,
            2412 => cross(h, PORT_SARIM[0])?,
            2413 => cross(h, PORT_SARIM[1])?,
            2414 => cross(h, ENTRANA[0])?,
            2415 => cross(h, ENTRANA[1])?,
            2081 => cross(h, KARAMJA[0])?,
            2082 => cross(h, KARAMJA[1])?,
            17398 => {
                cross(h, KARAMJA[2])?;
                h.dispatch_message(CUSTOMS_FIRST)?;
            }
            17399 => {
                cross(h, KARAMJA[3])?;
                h.dispatch_message(CUSTOMS_FIRST)?;
            }
            _ => {}
        },
        _ => {}
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_ship_reads_its_constant_back() {
        for ship in Ship::ALL {
            assert_eq!(Ship::from_constant(ship.constant()), Some(ship));
        }
        assert_eq!(Ship::PortSarimToKaramaja.delay(), 9);
        assert_eq!(distance([0, 0, 0], [3, 4, 9]), 5.0);
    }
}
