//! The Fremennik Trials' listeners, NPCs and pulses
//! (content/region/fremennik/rellekka/quest/thefremenniktrials/):
//! `TFTInteractionListeners` (the council workman's beer, the Fossegrimen
//! offering and its `SpiritPulse`, the kegs, the cherry bomb and the pipe,
//! the branch's `BranchFletchingPulse`, the stew, the golden fleece and
//! wool, the longhall's back door, the lyre: its concert's queued script
//! and its `TelePulse`, Swensen's ladder and the maze's portals, Thorvald's
//! ladders and `KoscheiPulse`, the shop NPCs' Trade option),
//! `CouncilWorkerFTDialogue`, `ManniDialogue.DrinkingPulse`,
//! `HunterTalismanListener` with its `DraugenPulse`, `Draugen`,
//! `KoscheiNPC` (its forms, `KoscheiSpawnPulse` and `FightEndPulse`),
//! `KoscheiSession` and `LonghallStageZone`. The Seer's house is
//! [`super::seers_house`].
//!
//! Every body is over [`World`], whose answers are the world's: the live
//! world's (world/live/fremennik_trials.rs) or the corpus's recording world
//! (oracle/fremennik-trials/native.rs). Checked against
//! fixtures/fremennik-trials (docs/fremennik-trials.md).

/// A location `[x, y, z]`.
pub type Loc = [i32; 3];
/// A scenery node `[id, x, y, z]`.
pub type Scen = [i32; 4];

/// What a body can fail with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// A NullPointerException (`!!` on a null).
    Null,
    /// A ClassCastException (an attribute of another type).
    ClassCast,
    /// An IndexOutOfBoundsException (an array or list read past its end).
    Index,
    /// A NumberFormatException (`Integer.parseInt`).
    NumberFormat,
    /// IllegalStateException("Invalid value passed for item").
    InvalidItem,
    /// NoSuchElementException("Collection is empty.").
    NoSuchElement,
    /// An IllegalStateException with its message (InteractionListeners'
    /// duplicate checks, in the recording world).
    IllegalState(String),
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

/// The scanned class names.
pub const TFT_CLASS: &str =
    "content.region.fremennik.rellekka.quest.thefremenniktrials.TFTInteractionListeners";
pub const SEERS_CLASS: &str =
    "content.region.fremennik.rellekka.quest.thefremenniktrials.SeersHouseListeners";
pub const SEER_LOCK_CLASS: &str =
    "content.region.fremennik.rellekka.quest.thefremenniktrials.SeerLockInterfaceListener";
pub const HUNTER_CLASS: &str =
    "content.region.fremennik.rellekka.quest.thefremenniktrials.HunterTalismanListener";
pub const STAGE_ZONE_CLASS: &str =
    "content.region.fremennik.rellekka.quest.thefremenniktrials.LonghallStageZone";
pub const KOSCHEI_CLASS: &str =
    "content.region.fremennik.rellekka.quest.thefremenniktrials.KoscheiNPC";

// org.rs09.consts and the class's fields.
pub const BEERS: [i32; 2] = [3803, 1917];
pub const WORKER: i32 = 1287;
pub const FISH_ALTAR: i32 = 4141;
pub const FISH: [i32; 3] = [383, 395, 389];
pub const LOW_ALC_KEG: i32 = 3712;
pub const KEG: i32 = 3711;
pub const TINDERBOX: i32 = 590;
pub const CHERRY_BOMB: i32 = 3713;
pub const LIT_BOMB: i32 = 3714;
pub const PIPE: i32 = 4162;
pub const PORTALS: [i32; 8] = [2273, 2274, 2506, 2507, 2505, 2503, 2504, 5138];
pub const SWENSEN_LADDER: i32 = 4158;
pub const KNIFE: i32 = 946;
pub const BRANCH: i32 = 3692;
pub const LYRES: [i32; 7] = [14591, 14590, 6127, 6126, 6125, 3691, 3690];
pub const THORVALD_LADDER: i32 = 34286;
pub const THORVALD_LADDER_LOWER: i32 = 4188;
pub const LALLIS_STEW: i32 = 4149;
pub const UNSTRUNG_LYRE: i32 = 3688;
pub const GOLDEN_FLEECE: i32 = 3693;
pub const GOLDEN_WOOL: i32 = 3694;
pub const LONGHALL_BACKDOOR: i32 = 4148;
pub const SHOP_NPCS: [i32; 5] = [1301, 1303, 1300, 1282, 1315];
pub const SPINNING_WHEELS: [i32; 10] = [
    2644, 4309, 8748, 20365, 21304, 25824, 26143, 34497, 36970, 37476,
];
pub const STEW_INGREDIENTS: [i32; 4] = [1942, 1957, 1965, 3695];
pub const LYRE: i32 = 3689;
pub const ENCHANTED_LYRE: i32 = 3690;
pub const SEA_BOOTS: [i32; 3] = [14571, 14572, 14573];
pub const FOSSEGRIMEN: i32 = 1273;
pub const PORTAL_5138: i32 = 5138;
pub const THORVALD: i32 = 1289;
pub const KOSCHEI_IDS: [i32; 4] = [1290, 1291, 1292, 1293];
pub const FREMENNIK_BLADE: i32 = 3757;
pub const TALISMAN: i32 = 3696;
pub const CHARGED_TALISMAN: i32 = 3697;
pub const DRAUGEN: i32 = 1279;
pub const QUEST: &str = "THE_FREMENNIK_TRIALS";
/// The arena's region (KoscheiNPC.init).
pub const ARENA_REGION: i32 = 10653;
/// Skills.CRAFTING and FLETCHING.
pub const CRAFTING: i32 = 12;
pub const FLETCHING: i32 = 9;
/// `START_DIALOGUE` and `END_DIALOGUE`.
pub const END_DIALOGUE: i32 = 1_000_000;

/// The interaction types the classes register.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Type {
    Npc,
    Scenery,
    Item,
}
impl Type {
    pub fn name(self) -> &'static str {
        match self {
            Self::Npc => "NPC",
            Self::Scenery => "SCENERY",
            Self::Item => "ITEM",
        }
    }
}

/// Every lambda the listener classes register, in source order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Lambda {
    // TFTInteractionListeners.
    BeerOnWorker,
    FishOnAltar,
    KegOnKeg,
    TinderboxOnBomb,
    KnifeOnBranch,
    Stew,
    FleeceOnWheel,
    WoolOnLyre,
    Backdoor,
    PlayLyre,
    Pipe,
    Portal,
    SwensenLadder,
    ThorvaldLadder,
    ThorvaldLadderLower,
    Trade,
    // HunterTalismanListener.
    Locate,
    // SeersHouseListeners (super::seers_house), in source order.
    Seers(u8),
}
impl Lambda {
    /// The Kotlin lambda's class (the registry's label).
    pub fn label(self) -> String {
        use Lambda::*;
        let n = match self {
            BeerOnWorker => 1,
            FishOnAltar => 2,
            KegOnKeg => 3,
            TinderboxOnBomb => 4,
            KnifeOnBranch => 5,
            Stew => 6,
            FleeceOnWheel => 7,
            WoolOnLyre => 8,
            Backdoor => 9,
            PlayLyre => 10,
            Pipe => 11,
            Portal => 12,
            SwensenLadder => 13,
            ThorvaldLadder => 14,
            ThorvaldLadderLower => 15,
            Trade => 16,
            Locate => return "HunterTalismanListener$defineListeners$1".into(),
            Seers(k) => return format!("SeersHouseListeners$defineListeners${k}"),
        };
        format!("TFTInteractionListeners$defineListeners${n}")
    }
}

/// One registration (`on`, `onUseWith`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Registration {
    On {
        ids: Vec<i32>,
        ty: Type,
        options: &'static [&'static str],
        lambda: Lambda,
    },
    UseWith {
        ty: Type,
        used: Vec<i32>,
        with: Vec<i32>,
        lambda: Lambda,
    },
}

/// The node a handler receives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Node<E> {
    Npc(E),
    Scenery(Scen),
    Item(i32, i32),
    Player,
}
impl<E: Clone> Node<E> {
    /// `node.id`.
    pub fn id<W: World<E = E> + ?Sized>(&self, w: &mut W) -> Result<i32> {
        match self {
            Self::Npc(e) => w.npc_id(e),
            Self::Scenery(s) => Ok(s[0]),
            Self::Item(id, _) => Ok(*id),
            Self::Player => Ok(0),
        }
    }
    /// `node.asScenery()`.
    pub fn scenery(&self) -> Result<Scen> {
        match self {
            Self::Scenery(s) => Ok(*s),
            _ => Err(Error::ClassCast),
        }
    }
    /// `node.asItem()`.
    pub fn item(&self) -> Result<(i32, i32)> {
        match self {
            Self::Item(id, amount) => Ok((*id, *amount)),
            _ => Err(Error::ClassCast),
        }
    }
    /// `node.location`.
    pub fn location<W: World<E = E> + ?Sized>(&self, w: &mut W) -> Result<Option<Loc>> {
        match self {
            Self::Npc(e) => w.location(e).map(Some),
            Self::Scenery([_, x, y, z]) => Ok(Some([*x, *y, *z])),
            Self::Item(..) => Ok(None),
            Self::Player => {
                let p = w.player();
                w.location(&p).map(Some)
            }
        }
    }
}

/// An attribute value as the classes read and write them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Attr {
    Bool(bool),
    Int(i32),
    Text(String),
}

/// The containers the classes change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cont {
    Inventory,
    Equipment,
}
impl Cont {
    pub fn name(self) -> &'static str {
        match self {
            Self::Inventory => "inventory",
            Self::Equipment => "equipment",
        }
    }
}

/// An argument of the interpreter's `open` (its trace name).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Arg<E> {
    Entity(E),
    Scenery(Scen),
    /// Another object, by its class's simple name.
    Object(&'static str),
    Null,
}

/// The dialogue files the classes open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileKind {
    /// `CouncilWorkerFTDialogue(questStage, isBeerInteraction, beerId)`.
    CouncilWorker {
        quest_stage: i32,
        beer: bool,
        beer_id: Option<i32>,
    },
    BullHead,
    UnicornHead,
    /// `DoorRiddleDialogue(player)`: its riddle (read at construction)
    /// and `init`.
    DoorRiddle {
        riddle: usize,
        init: bool,
    },
}
impl FileKind {
    /// The class's simple name.
    pub fn class(&self) -> &'static str {
        match self {
            Self::CouncilWorker { .. } => "CouncilWorkerFTDialogue",
            Self::BullHead => "BullHeadDialogue",
            Self::UnicornHead => "UnicornHeadDialogue",
            Self::DoorRiddle { .. } => "DoorRiddleDialogue",
        }
    }
}

/// An open file: its kind and stage.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct File {
    pub kind: FileKind,
    pub stage: i32,
}
impl File {
    pub fn new(kind: FileKind) -> Self {
        Self { kind, stage: 0 }
    }
}

/// The dialogue actions the classes add (`addAction`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Thorvald's ladder: the seer's banking spell.
    ThorvaldBank,
}

/// A submitted pulse and its counter.
#[derive(Clone, Debug, PartialEq)]
pub enum Pulse<E> {
    /// `SpiritPulse(player, fish)`: the Fossegrimen made at construction, and
    /// whether sea boots were worn then.
    Spirit {
        fish: i32,
        npc: E,
        boots: bool,
        counter: i32,
    },
    BranchFletching {
        counter: i32,
    },
    Tele {
        counter: i32,
    },
    Koschei {
        counter: i32,
    },
    KoscheiSpawn {
        koschei: E,
        counter: i32,
    },
    FightEnd {
        koschei: E,
        counter: i32,
    },
    Draugen {
        count: i32,
    },
    /// `ManniDialogue.DrinkingPulse(player, npc, lowAlcohol)`.
    Drinking {
        npc: Option<E>,
        low: Option<bool>,
        counter: i32,
    },
}
impl<E> Pulse<E> {
    pub fn class(&self) -> &'static str {
        match self {
            Self::Spirit { .. } => "SpiritPulse",
            Self::BranchFletching { .. } => "BranchFletchingPulse",
            Self::Tele { .. } => "TelePulse",
            Self::Koschei { .. } => "KoscheiPulse",
            Self::KoscheiSpawn { .. } => "KoscheiSpawnPulse",
            Self::FightEnd { .. } => "FightEndPulse",
            Self::Draugen { .. } => "DraugenPulse",
            Self::Drinking { .. } => "DrinkingPulse",
        }
    }
}

/// The lyre concert's queued script: the lyre played and the four lines.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Concert {
    pub lyre: i32,
    pub lyrics: [String; 4],
}

/// KoscheiNPC.KoscheiType.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KoscheiType {
    First,
    Second,
    Third,
    Fourth,
}
impl KoscheiType {
    pub const ALL: [Self; 4] = [Self::First, Self::Second, Self::Third, Self::Fourth];
    pub fn name(self) -> &'static str {
        match self {
            Self::First => "FIRST_FORM",
            Self::Second => "SECOND_FORM",
            Self::Third => "THIRD_FORM",
            Self::Fourth => "FOURTH_FORM",
        }
    }
    pub fn npc_id(self) -> i32 {
        KOSCHEI_IDS[self as usize]
    }
    pub fn appear_message(self) -> &'static str {
        match self {
            Self::First => "You must prove yourself... now!",
            Self::Second => "This is only the beginning; you can't beat me!",
            Self::Third => "Foolish mortal; I am unstoppable.",
            Self::Fourth => "Aaaaaaaarrgghhhh! The power!",
        }
    }
    pub fn appear_dialogues(self) -> &'static [&'static str] {
        match self {
            Self::First => &[],
            Self::Second => &[
                "It seems you have some idea of combat after all,",
                "outerlander! I will not hold back so much this time!",
            ],
            Self::Third => &["Impressive start... But now we fight for real!"],
            Self::Fourth => &[
                "You show some skill at combat... I will hold back no",
                "longer! This time you lose your prayer however, and",
                "fight like a warrior!",
            ],
        }
    }
    /// `forId(id)`.
    pub fn for_id(id: i32) -> Option<Self> {
        Self::ALL.into_iter().find(|t| t.npc_id() == id)
    }
    /// `next()`: `values()[ordinal + 1]` (past the fourth: an index error).
    pub fn next(self) -> Result<Self> {
        Self::ALL
            .get(self as usize + 1)
            .copied()
            .ok_or(Error::Index)
    }
}

/// A KoscheiNPC's own fields.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Koschei {
    /// Whether it belongs to a session (the session's player is the world's player).
    pub session: bool,
    pub ty: Option<KoscheiType>,
    /// `isCommenced` (never set true by any code).
    pub commenced: bool,
}

/// The facial expressions the classes name.
pub mod expr {
    pub const ANGRY: &str = "ANGRY";
    pub const HAPPY: &str = "HAPPY";
    pub const NEUTRAL: &str = "NEUTRAL";
    pub const DRUNK: &str = "DRUNK";
    pub const FRIENDLY: &str = "FRIENDLY";
}

/// The registries a class's `defineListeners` writes to.
pub trait Listen {
    fn listen(&mut self, class: &'static str, r: Registration) -> Result<()>;
}

/// The world the bodies run over, for one player. `E` is an entity (the
/// player or an NPC).
pub trait World: Listen {
    type E: Clone + PartialEq;
    /// The acting player.
    fn player(&self) -> Self::E;
    fn is_player(&self, e: &Self::E) -> bool;
    /// `entity.location` (not recorded).
    fn location(&mut self, e: &Self::E) -> Result<Loc>;
    /// `npc.id` (not recorded).
    fn npc_id(&mut self, e: &Self::E) -> Result<i32>;
    /// `node.isActive`.
    fn is_active(&mut self, e: &Self::E) -> Result<bool>;

    // Messages and dialogues.
    fn message(&mut self, text: &str) -> Result<()>;
    /// ContentAPI `sendDialogue(player, message)`.
    fn send_dialogue(&mut self, text: &str) -> Result<()>;
    /// ContentAPI `sendNPCDialogue(player, npc, msg, expr, hide)`.
    fn send_npc_dialogue(&mut self, npc: i32, text: &str, expr: &str, hide: bool) -> Result<()>;
    /// The interpreter's `sendDialogue(lines...)`.
    fn dialogue_lines(&mut self, lines: &[&str]) -> Result<()>;
    /// The interpreter's `sendDialogues(npcId, expr, hide, lines...)`.
    fn npc_dialogue(
        &mut self,
        npc: i32,
        expr: Option<&str>,
        hide: bool,
        lines: &[&str],
    ) -> Result<()>;
    /// The interpreter's `sendDialogues(entity, expr, lines...)`.
    fn entity_dialogue(
        &mut self,
        e: Option<&Self::E>,
        expr: Option<&str>,
        lines: &[&str],
    ) -> Result<()>;
    /// The interpreter's `sendOptions(title, options...)`.
    fn options(&mut self, title: &str, options: &[&str]) -> Result<()>;
    fn add_action(&mut self, action: Action) -> Result<()>;
    /// The interpreter's `close()`.
    fn close_dialogue(&mut self) -> Result<()>;
    /// The interpreter's `open(key, args...)`.
    fn open_id(&mut self, key: i32, args: &[Arg<Self::E>]) -> Result<()>;
    /// The interpreter's `open(file, args...)`.
    fn open_file(&mut self, file: FileKind, args: &[Arg<Self::E>]) -> Result<()>;
    fn open_interface(&mut self, id: i32) -> Result<()>;
    /// `interfaceManager.close()`.
    fn close_interface(&mut self) -> Result<()>;
    fn varc(&mut self, index: i32, value: i32) -> Result<()>;
    fn iface_settings(
        &mut self,
        hash: i32,
        child: i32,
        iface: i32,
        offset: i32,
        len: i32,
    ) -> Result<()>;

    // Attributes (an entity's; the "/save:" key as written).
    fn get_attribute(&mut self, e: &Self::E, key: &str) -> Result<Option<Attr>>;
    fn set_attribute(&mut self, e: &Self::E, key: &str, value: Attr) -> Result<()>;
    fn remove_attribute(&mut self, e: &Self::E, key: &str) -> Result<()>;
    /// `incrementAttribute(key, amount)`: recorded, then the Int read and stored.
    fn increment_attribute(&mut self, e: &Self::E, key: &str, amount: i32) -> Result<()>;

    // The player's containers.
    fn amount(&mut self, c: Cont, id: i32) -> Result<i32>;
    /// The container's stacks, in slot order (`toArray`).
    fn stacks(&mut self, c: Cont) -> Result<Vec<(i32, i32)>>;
    fn remove(&mut self, c: Cont, id: i32, amount: i32) -> Result<bool>;
    fn add(&mut self, c: Cont, id: i32, amount: i32) -> Result<bool>;
    fn clear_container(&mut self, c: Cont) -> Result<()>;
    fn add_item_or_drop(&mut self, id: i32, amount: i32) -> Result<()>;
    /// An item's name, equipment slot and weapon interface (-1 when none).
    fn item_def(&mut self, id: i32) -> Result<(String, i32, i32)>;

    // Entities.
    fn lock(&mut self, e: &Self::E) -> Result<()>;
    fn unlock(&mut self, e: &Self::E) -> Result<()>;
    fn face(&mut self, e: &Self::E, target: Option<&Self::E>) -> Result<()>;
    /// `entity.animate(Animation)` and `animator.animate(Animation)`.
    fn animate(&mut self, e: &Self::E, anim: i32, priority: &str) -> Result<()>;
    fn animate_graphics(&mut self, e: &Self::E, anim: i32, priority: &str, gfx: i32) -> Result<()>;
    /// ContentAPI `animate(entity, anim, forced)`.
    fn api_animate(&mut self, e: &Self::E, anim: i32, forced: bool) -> Result<()>;
    fn chat(&mut self, e: &Self::E, text: &str) -> Result<()>;
    fn teleport(&mut self, e: &Self::E, to: Loc) -> Result<()>;
    /// `properties.teleportLocation = to`.
    fn teleport_location(&mut self, e: &Self::E, to: Loc) -> Result<()>;
    /// `entity.attack(node)`.
    fn attack(&mut self, e: &Self::E, target: &Self::E) -> Result<()>;
    fn move_step(&mut self, e: &Self::E) -> Result<()>;
    /// NPC `init()` (the base's).
    fn npc_init(&mut self, e: &Self::E) -> Result<()>;
    fn clear(&mut self, e: &Self::E) -> Result<()>;
    fn set_walks(&mut self, e: &Self::E, walks: bool) -> Result<()>;
    fn set_respawn(&mut self, e: &Self::E, respawn: bool) -> Result<()>;
    fn set_never_walks(&mut self, e: &Self::E, never: bool) -> Result<()>;
    /// NPC `handleTickActions()` (the base's).
    fn npc_tick(&mut self, e: &Self::E) -> Result<()>;
    fn transform(&mut self, e: &Self::E, id: i32) -> Result<()>;
    fn open_shop(&mut self, e: &Self::E) -> Result<()>;
    fn combat_attack(&mut self, e: &Self::E, victim: &Self::E) -> Result<()>;
    fn combat_stop(&mut self, e: &Self::E) -> Result<()>;
    fn is_attacking(&mut self, e: &Self::E) -> Result<bool>;
    /// `walkingQueue.queue.clear()`.
    fn walk_clear(&mut self, e: &Self::E) -> Result<()>;
    fn full_restore(&mut self) -> Result<()>;
    fn lifepoints(&mut self) -> Result<i32>;
    fn prayer_points(&mut self) -> Result<f64>;
    fn decrement_prayer(&mut self, amount: f64) -> Result<()>;
    /// `NPC(id)` / `NPC(id, location)`.
    fn npc_new(&mut self, id: i32, at: Option<Loc>) -> Result<Self::E>;
    /// A KoscheiNPC's fields.
    fn koschei(&mut self, e: &Self::E) -> Result<&mut Koschei>;
    /// Makes `e` a KoscheiNPC with these fields.
    fn set_koschei(&mut self, e: &Self::E, k: Koschei) -> Result<()>;
    /// The base members a KoscheiNPC or Draugen calls with `super`.
    fn base_start_death(&mut self, e: &Self::E, killer: &Self::E) -> Result<()>;
    fn base_finalize_death(&mut self, e: &Self::E, killer: &Self::E) -> Result<()>;
    fn base_send_impact(&mut self, e: &Self::E) -> Result<()>;

    // KoscheiSession (the player's extension).
    fn session(&mut self) -> Result<Option<Self::E>>;
    fn add_session(&mut self, koschei: &Self::E) -> Result<()>;
    fn remove_session(&mut self) -> Result<()>;

    // Pulses and scripts.
    fn submit_pulse(&mut self, pulse: Pulse<Self::E>) -> Result<()>;
    fn queue_script(
        &mut self,
        delay: i32,
        strength: &str,
        persist: bool,
        script: Concert,
    ) -> Result<()>;
    fn delay_script(&mut self, ticks: i32) -> Result<bool>;
    fn stop_executing(&mut self) -> Result<bool>;

    // Scenery and the map.
    fn climb(&mut self, anim: i32, to: Loc) -> Result<()>;
    fn autowalk_door(&mut self, door: Scen) -> Result<bool>;
    fn replace_scenery(&mut self, s: Scen, with: i32) -> Result<()>;
    fn get_scenery(&mut self, at: Loc) -> Result<Option<Scen>>;
    /// `location.region.assembleObjectList(z)`, then `shuffle()` (the
    /// order is the world's).
    fn region_objects_shuffled(&mut self, z: i32) -> Result<Vec<Scen>>;
    fn local_npcs(&mut self, at: Loc) -> Result<Vec<Self::E>>;
    fn find_npc(&mut self, id: i32) -> Result<Option<Self::E>>;

    // The player's state.
    fn quest_complete(&mut self) -> Result<bool>;
    fn quest_stage(&mut self) -> Result<i32>;
    fn quest_points(&mut self) -> Result<i32>;
    fn mastered_skills(&mut self) -> Result<i32>;
    fn mastered_skill_names(&mut self) -> Result<Vec<String>>;
    fn diary_task(&mut self, diary: &str, level: i32, task: i32) -> Result<bool>;
    /// `skills.getLevel(skill)` / `getStaticLevel` (the corpus answers both from one level).
    fn level(&mut self, skill: i32) -> Result<i32>;
    fn static_level(&mut self, skill: i32) -> Result<i32>;
    fn tele_blocked(&mut self) -> Result<bool>;
    fn username(&mut self) -> Result<Option<String>>;
    fn is_male(&mut self) -> Result<bool>;
    fn music(&mut self, id: i32) -> Result<()>;
    fn audio(&mut self, id: i32, delay: i32, loops: i32) -> Result<()>;
    /// Kotlin `Random.Default.nextInt(from, until)`.
    fn kotlin_random(&mut self, from: i32, until: i32) -> Result<i32>;
    fn zone_register(&mut self, name: &str, overlappable: bool, borders: [i32; 5]) -> Result<()>;
    fn zone_configure(&mut self, class: &str) -> Result<()>;
}

/// `getAttribute(entity, key, false)` in a Boolean context.
pub fn attr_bool<W: World + ?Sized>(w: &mut W, e: &W::E, key: &str) -> Result<bool> {
    match w.get_attribute(e, key)? {
        None => Ok(false),
        Some(Attr::Bool(b)) => Ok(b),
        Some(_) => Err(Error::ClassCast),
    }
}
/// `getAttribute(entity, key, default)` as an Int.
pub fn attr_int<W: World + ?Sized>(w: &mut W, e: &W::E, key: &str, default: i32) -> Result<i32> {
    match w.get_attribute(e, key)? {
        None => Ok(default),
        Some(Attr::Int(n)) => Ok(n),
        Some(_) => Err(Error::ClassCast),
    }
}
/// `getAttribute(entity, key, default)` as a String.
pub fn attr_text<W: World + ?Sized>(
    w: &mut W,
    e: &W::E,
    key: &str,
    default: &str,
) -> Result<String> {
    match w.get_attribute(e, key)? {
        None => Ok(default.to_string()),
        Some(Attr::Text(t)) => Ok(t),
        Some(_) => Err(Error::ClassCast),
    }
}
/// `setAttribute("/save:fremtrials:votes", getAttribute("fremtrials:votes", 0) + 1)`.
pub fn count_vote<W: World + ?Sized>(w: &mut W, p: &W::E, read: &str, write: &str) -> Result<()> {
    let votes = attr_int(w, p, read, 0)?;
    w.set_attribute(p, write, Attr::Int(votes.wrapping_add(1)))
}
/// ContentAPI `removeItem(player, id)` from the inventory.
pub fn remove_item<W: World + ?Sized>(w: &mut W, id: i32) -> Result<bool> {
    w.remove(Cont::Inventory, id, 1)
}
/// ContentAPI `addItem(player, id)` to the inventory.
pub fn add_item<W: World + ?Sized>(w: &mut W, id: i32) -> Result<bool> {
    w.add(Cont::Inventory, id, 1)
}
/// ContentAPI `removeItem(player, node)`: an Item node removes itself.
pub fn remove_node<W: World + ?Sized>(w: &mut W, node: &Node<W::E>) -> Result<bool> {
    match node {
        Node::Item(id, amount) => w.remove(Cont::Inventory, *id, *amount),
        _ => Err(Error::InvalidItem),
    }
}
/// `inInventory(player, id)`.
pub fn in_inventory<W: World + ?Sized>(w: &mut W, id: i32) -> Result<bool> {
    Ok(w.amount(Cont::Inventory, id)? >= 1)
}

/// `IntArray.isLast(element)`: `indexOf(element) == size - 1`.
pub fn is_last(a: &[i32], e: i32) -> bool {
    let idx = a.iter().position(|&x| x == e).map_or(-1, |k| k as i64);
    idx == a.len() as i64 - 1
}
/// `IntArray.getNext(element)`.
pub fn get_next(a: &[i32], e: i32) -> i32 {
    let idx = a.iter().position(|&x| x == e).map_or(-1, |k| k as i64);
    if idx < a.len() as i64 - 1 {
        // elementAt(-1 + 1) for an element not held: the first.
        a[(idx + 1) as usize]
    } else {
        e
    }
}

/// TFTInteractionListeners' `defineListeners`.
pub fn define_tft<W: Listen + ?Sized>(w: &mut W) -> Result<()> {
    use Lambda::*;
    use Type::*;
    let c = TFT_CLASS;
    let use_with = |ty, used: &[i32], with: &[i32], lambda| Registration::UseWith {
        ty,
        used: used.to_vec(),
        with: with.to_vec(),
        lambda,
    };
    let on = |ids: &[i32], ty, options, lambda| Registration::On {
        ids: ids.to_vec(),
        ty,
        options,
        lambda,
    };
    let regs = [
        use_with(Npc, &BEERS, &[WORKER], BeerOnWorker),
        use_with(Scenery, &FISH, &[FISH_ALTAR], FishOnAltar),
        use_with(Item, &[LOW_ALC_KEG], &[KEG], KegOnKeg),
        use_with(Item, &[TINDERBOX], &[CHERRY_BOMB], TinderboxOnBomb),
        use_with(Item, &[KNIFE], &[BRANCH], KnifeOnBranch),
        use_with(Scenery, &STEW_INGREDIENTS, &[LALLIS_STEW], Stew),
        use_with(Scenery, &[GOLDEN_FLEECE], &SPINNING_WHEELS, FleeceOnWheel),
        use_with(Item, &[UNSTRUNG_LYRE], &[GOLDEN_WOOL], WoolOnLyre),
        on(&[LONGHALL_BACKDOOR], Scenery, &["open"][..], Backdoor),
        on(&LYRES, Item, &["play"], PlayLyre),
        on(&[PIPE], Scenery, &["put-inside"], Pipe),
        on(&PORTALS, Scenery, &["use"], Portal),
        on(&[SWENSEN_LADDER], Scenery, &["climb-down"], SwensenLadder),
        on(&[THORVALD_LADDER], Scenery, &["climb-down"], ThorvaldLadder),
        on(
            &[THORVALD_LADDER_LOWER],
            Scenery,
            &["climb-up"],
            ThorvaldLadderLower,
        ),
        on(&SHOP_NPCS, Npc, &["Trade"], Trade),
    ];
    for r in regs {
        w.listen(c, r)?;
    }
    Ok(())
}

/// HunterTalismanListener's `defineListeners`.
pub fn define_hunter<W: Listen + ?Sized>(w: &mut W) -> Result<()> {
    w.listen(
        HUNTER_CLASS,
        Registration::On {
            ids: vec![TALISMAN],
            ty: Type::Item,
            options: &["locate"],
            lambda: Lambda::Locate,
        },
    )
}

/// An `on(...)` handler `(player, node)`.
pub fn on<W: World + ?Sized>(w: &mut W, lambda: Lambda, node: &Node<W::E>) -> Result<bool> {
    use Lambda::*;
    let p = w.player();
    match lambda {
        Backdoor => {
            let door = node.scenery();
            if attr_bool(w, &p, "LyreEnchanted")? {
                w.send_npc_dialogue(
                    1278,
                    "Yeah you're good to go through. Olaf tells me you're some kind of outerlander bard here on tour. I doubt you're worse than Olaf is.",
                    expr::NEUTRAL,
                    false,
                )?;
                w.autowalk_door(door?)?;
            } else if attr_bool(w, &p, "lyreConcertPlayed")? || w.quest_complete()? {
                w.autowalk_door(door?)?;
            } else {
                w.send_npc_dialogue(
                    1278,
                    "I didn't give you permission to go backstage!",
                    expr::NEUTRAL,
                    false,
                )?;
            }
        }
        PlayLyre => {
            let lyre = node.id(w)?;
            if attr_bool(w, &p, "onStage")? && !attr_bool(w, &p, "lyreConcertPlayed")? {
                play_lyre_concert(w, lyre)?;
            } else if w.quest_stage()? < 20 || !w.quest_complete()? {
                w.message("You lack the knowledge to play this.")?;
            } else if is_last(&LYRES, lyre) {
                w.message("Your lyre is out of charges!")?;
            } else if w.tele_blocked()? {
                w.message("A magical force has stopped you from teleporting.")?;
            } else {
                let (id, amount) = node.item()?;
                if w.remove(Cont::Inventory, id, amount)? {
                    add_item(w, get_next(&LYRES, lyre))?;
                    w.submit_pulse(Pulse::Tele { counter: 0 })?;
                }
            }
        }
        Pipe => {
            if in_inventory(w, LIT_BOMB)? {
                w.message("You stuff the lit object into the pipe.")?;
                w.set_attribute(&p, "/save:fremtrials:cherrybomb", Attr::Bool(true))?;
                remove_item(w, LIT_BOMB)?;
            } else {
                w.message("What am I supposed to put in there? A shoe?")?;
            }
        }
        Portal => {
            let to = match node.id(w)? {
                2273 => center(2639, 10012, 2645, 10018),
                2274 => center(2650, 10034, 2656, 10040),
                2506 => center(2662, 10023, 2669, 10029),
                2507 => center(2626, 10023, 2633, 10029),
                2505 => center(2650, 10001, 2656, 10007),
                2503 => center(2662, 10012, 2668, 10018),
                2504 => {
                    w.set_attribute(&p, "/save:fremtrials:maze-complete", Attr::Bool(true))?;
                    center(2662, 10034, 2668, 10039)
                }
                _ => random_location(w, node)?,
            };
            w.teleport_location(&p, to)?;
        }
        SwensenLadder => {
            if !attr_bool(w, &p, "fremtrials:swensen-accepted")? {
                w.send_npc_dialogue(1283, "Where do you think you're going?", expr::ANGRY, false)?;
                return Ok(true);
            }
            w.climb(828, [2631, 10006, 0])?;
        }
        ThorvaldLadder => {
            if w.quest_complete()? || attr_bool(w, &p, "fremtrials:thorvald-vote")? {
                w.message("You have no reason to go back down there.")?;
                return Ok(true);
            } else if !attr_bool(w, &p, "fremtrials:warrior-accepted")? {
                w.npc_dialogue(
                    THORVALD,
                    Some(expr::ANGRY),
                    false,
                    &[
                        "Outerlander... do not test my patience. I do not take",
                        "kindly to people wandering in here and acting as though",
                        "they own the place.",
                    ],
                )?;
                return Ok(true);
            } else if has_equippable_items(w)? {
                w.npc_dialogue(
                    THORVALD,
                    Some(expr::ANGRY),
                    false,
                    &[
                        "You may not enter the battleground with any armour",
                        "or weaponry of any kind.",
                    ],
                )?;
                w.add_action(Action::ThorvaldBank)?;
                return Ok(true);
            }
            if w.session()?.is_some() {
                session_close(w)?;
            }
            w.climb(828, [2671, 10099, 2])?;
            w.submit_pulse(Pulse::Koschei { counter: 0 })?;
        }
        ThorvaldLadderLower => {
            if w.session()?.is_some() {
                session_close(w)?;
            }
            w.climb(828, [2666, 3694, 0])?;
        }
        Trade => {
            if w.quest_complete()? {
                let Node::Npc(n) = node else {
                    return Err(Error::ClassCast);
                };
                w.open_shop(n)?;
            } else {
                let text = match node.id(w)? {
                    1300 => "Only Fremenniks may buy drinks here.",
                    1303 => "Only Fremenniks may purchase weapons and armour here.",
                    1282 => "Only Fremenniks may trade with this merchant.",
                    1301 => "Only Fremenniks may buy clothes here.",
                    1315 => "Only Fremenniks may purchase fish here.",
                    _ => return Ok(true),
                };
                w.send_dialogue(text)?;
            }
        }
        Locate => locate(w)?,
        Seers(_) => return super::seers_house::on(w, lambda, node),
        _ => return Err(Error::Binding(format!("{lambda:?} is a use-with lambda"))),
    }
    Ok(true)
}

/// `DestRoom(swx, swy, nex, ney).getCenter()`.
fn center(swx: i32, swy: i32, nex: i32, ney: i32) -> Loc {
    [(swx + nex) / 2 + 1, (swy + ney) / 2, 0]
}

/// `getRandomLocation(player, portal)`.
fn random_location<W: World + ?Sized>(w: &mut W, portal: &Node<W::E>) -> Result<Loc> {
    let p = w.player();
    let z = w.location(&p)?[2];
    for o in w.region_objects_shuffled(z)? {
        if o[0] == PORTAL_5138 {
            return Ok([o[1], o[2], o[3]]);
        }
    }
    portal.location(w)?.ok_or(Error::Null)
}

/// `hasEquippableItems(player)`.
fn has_equippable_items<W: World + ?Sized>(w: &mut W) -> Result<bool> {
    for c in [Cont::Inventory, Cont::Equipment] {
        for (id, _) in w.stacks(c)? {
            let (name, slot, weapon) = w.item_def(id)?;
            if name.to_lowercase().contains(" rune") {
                return Ok(true);
            }
            let mut slot = slot;
            if slot == -1 && weapon != -1 {
                slot = 3;
            }
            if slot >= 0 {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

/// The kept dialogue action, with a button.
pub fn action<W: World + ?Sized>(w: &mut W, a: Action) -> Result<()> {
    match a {
        Action::ThorvaldBank => w.npc_dialogue(
            THORVALD,
            Some(expr::ANGRY),
            false,
            &[
                "If you need to place your equipment into your bank",
                "account, I recommend that you speak to the seer. He",
                "knows a spell that will do that for you.",
            ],
        ),
    }
}

/// An `onUseWith(...)` handler `(player, used, with)`.
pub fn use_with<W: World + ?Sized>(
    w: &mut W,
    lambda: Lambda,
    used: &Node<W::E>,
    with: &Node<W::E>,
) -> Result<bool> {
    use Lambda::*;
    let p = w.player();
    match lambda {
        BeerOnWorker => {
            let beer = used.id(w)?;
            let npc = w.npc_new(WORKER, None)?;
            w.open_file(
                FileKind::CouncilWorker {
                    quest_stage: 0,
                    beer: true,
                    beer_id: Some(beer),
                },
                &[Arg::Entity(npc)],
            )?;
        }
        FishOnAltar => {
            if in_inventory(w, LYRE)? || in_inventory(w, ENCHANTED_LYRE)? {
                let fish = used.id(w)?;
                let at = w.location(&p)?;
                let npc = w.npc_new(FOSSEGRIMEN, Some(at))?;
                let mut boots = false;
                for id in SEA_BOOTS {
                    if w.amount(Cont::Equipment, id)? > 0 {
                        boots = true;
                        break;
                    }
                }
                w.submit_pulse(Pulse::Spirit {
                    fish,
                    npc,
                    boots,
                    counter: 0,
                })?;
            } else {
                w.message("I should probably have my lyre with me.")?;
            }
        }
        KegOnKeg => {
            if !attr_bool(w, &p, "fremtrials:keg-mixed")? {
                if attr_bool(w, &p, "fremtrials:cherrybomb")? {
                    remove_item(w, LOW_ALC_KEG)?;
                    w.set_attribute(&p, "/save:fremtrials:keg-mixed", Attr::Bool(true))?;
                    w.message("The cherry bomb in the pipe goes off.")?;
                    let at = w.location(&p)?;
                    for n in w.local_npcs(at)? {
                        w.chat(&n, "What was THAT??")?;
                    }
                    w.message("You mix the kegs together.")?;
                } else {
                    w.dialogue_lines(&[
                        "I can't do this right now. I should create",
                        "a distraction.",
                    ])?;
                }
            } else {
                return Ok(false);
            }
        }
        TinderboxOnBomb => {
            if remove_item(w, CHERRY_BOMB)? && add_item(w, LIT_BOMB)? {
                w.message("You light the strange object.")?;
            }
        }
        KnifeOnBranch => {
            if w.static_level(CRAFTING)? < 40 {
                w.send_dialogue("You need 40 crafting to do this!")?;
                return Ok(true);
            }
            if in_inventory(w, KNIFE)? {
                w.submit_pulse(Pulse::BranchFletching { counter: 0 })?;
            } else {
                w.message("You need a knife to do this.")?;
            }
        }
        Stew => {
            let (text, key) = match used.id(w)? {
                1957 => (
                    "You added an onion to the stew",
                    "/save:lalliStewOnionAdded",
                ),
                1942 => (
                    "You added a potato to the stew",
                    "/save:lalliStewPotatoAdded",
                ),
                1965 => (
                    "You added a cabbage to the stew",
                    "/save:lalliStewCabbageAdded",
                ),
                3695 => (
                    "You added your dear pet rock to the stew",
                    "/save:lalliStewRockAdded",
                ),
                _ => return Ok(true),
            };
            w.send_dialogue(text)?;
            w.set_attribute(&p, key, Attr::Bool(true))?;
            remove_node(w, used)?;
        }
        FleeceOnWheel => {
            if remove_item(w, GOLDEN_FLEECE)? {
                add_item(w, GOLDEN_WOOL)?;
                w.api_animate(&p, 896, false)?;
                w.send_dialogue("You spin the Golden Fleece into a ball of Golden Wool")?;
            }
        }
        WoolOnLyre => {
            if w.level(FLETCHING)? >= 25 {
                if remove_item(w, GOLDEN_WOOL)? && remove_item(w, UNSTRUNG_LYRE)? {
                    w.api_animate(&p, 1248, false)?;
                    add_item(w, LYRE)?;
                    w.send_dialogue("You string the Lyre with the Golden Wool.")?;
                }
            } else {
                w.send_dialogue("You need 25 fletching to do this!")?;
            }
        }
        Seers(_) => return super::seers_house::use_with(w, lambda, used, with),
        _ => return Err(Error::Binding(format!("{lambda:?} is an on lambda"))),
    }
    let _ = with;
    Ok(true)
}

/// `playLyreConcert(player, lyre)`: the lyrics chosen, then the queued script.
fn play_lyre_concert<W: World + ?Sized>(w: &mut W, lyre: i32) -> Result<()> {
    let name = match w.username()? {
        Some(n) => capitalize(&n),
        None => "null".to_string(),
    };
    let points = w.quest_points()?;
    let champ = w.diary_task("VARROCK", 1, 1)?;
    let legends = points >= 111;
    let heroes = points >= 5;
    let mastered = w.mastered_skills()? > 0;
    let skills = w.mastered_skill_names()?;
    let s = |a: [&str; 4]| a.map(str::to_string);
    let lyrics = if mastered {
        // SKILLNAME.random(): Random.Default.nextInt(size).
        if skills.is_empty() {
            return Err(Error::NoSuchElement);
        }
        let k = w.kotlin_random(0, skills.len() as i32)?;
        let skill = skills.get(k as usize).ok_or(Error::Index)?;
        [
            "When people speak of training,".to_string(),
            "Some people think they're fine.".to_string(),
            "But they just all seem jealous that".to_string(),
            format!("My {skill}'s ninety-nine!"),
        ]
    } else if legends {
        s([
            "I cannot even start to list",
            "The amount of foes I've killed.",
            "I will simply tell you this:",
            "I've joined the Legends' Guild!",
        ])
    } else if heroes {
        s([
            "When it comes to fighting",
            "I hit my share of zeroes",
            "But I'm well respected at",
            "the Guild reserved for Heroes,",
        ])
    } else if champ {
        s([
            "The thought of lots of questing,",
            "Leaves some people unfulfilled,",
            "But I have done my simple best, in",
            "Entering the Champions Guild.",
        ])
    } else {
        [
            format!("{name} is my name,"),
            "I haven't much to say".to_string(),
            "But since I have to sing this song.".to_string(),
            "I'll just go ahead and play.".to_string(),
        ]
    };
    w.queue_script(0, "SOFT", false, Concert { lyre, lyrics })
}

/// Kotlin's `String.capitalize()`: the first character upper-cased.
fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) if f.is_lowercase() => f.to_uppercase().chain(c).collect(),
        _ => s.to_string(),
    }
}

/// The concert's queued script at `stage`.
pub fn concert<W: World + ?Sized>(w: &mut W, c: &Concert, stage: i32) -> Result<bool> {
    let p = w.player();
    let line = |w: &mut W, k: usize| -> Result<()> {
        w.api_animate(&p, 1320, true)?;
        w.music(164)?;
        w.chat(&p, &c.lyrics[k])
    };
    match stage {
        0 => {
            w.lock(&p)?;
            w.api_animate(&p, 1318, true)?;
            return w.delay_script(1);
        }
        2 => {
            w.api_animate(&p, 1320, true)?;
            w.music(165)?;
            return w.delay_script(1);
        }
        4 => line(w, 0)?,
        6 => line(w, 1)?,
        8 => line(w, 2)?,
        10 => line(w, 3)?,
        14 => {
            w.set_attribute(&p, "/save:lyreConcertPlayed", Attr::Bool(true))?;
            w.remove_attribute(&p, "/save:LyreEnchanted")?;
            if remove_item(w, c.lyre)? {
                add_item(w, ENCHANTED_LYRE)?;
            }
            w.unlock(&p)?;
            return w.stop_executing();
        }
        _ => {}
    }
    w.delay_script(1)
}

/// A pulse's `pulse()` once its player has left the world (live): only its
/// world side runs. The JVM goes on running the pulse over the closed
/// session's Player, whose own effects (locks, items, dialogues, attributes)
/// are never sent or saved; the NPCs' are the world's. SpiritPulse's
/// Fossegrimen is made (0), steps (1) and is cleared (10); DrinkingPulse's NPC
/// is locked and never walks (0), animates (3) and is unlocked, faces itself
/// and walks again at its end (16, or 22 with low alcohol). The NPCs' faces
/// toward the departed player are skipped. The other pulses have no world
/// side and are dropped. Returns whether the pulse is done.
pub fn pulse_departed<W: World + ?Sized>(w: &mut W, pulse: &mut Pulse<W::E>) -> Result<bool> {
    match pulse {
        Pulse::Spirit { npc, counter, .. } => {
            let k = *counter;
            *counter += 1;
            match k {
                0 => w.npc_init(npc)?,
                1 => w.move_step(npc)?,
                10 => {
                    w.clear(npc)?;
                    return Ok(true);
                }
                _ => {}
            }
            Ok(false)
        }
        Pulse::Drinking { npc, low, counter } => {
            let low = low.ok_or(Error::Null)?;
            let k = *counter;
            *counter += 1;
            let Some(n) = npc.clone() else {
                return Ok(true);
            };
            match k {
                0 => {
                    w.lock(&n)?;
                    w.set_never_walks(&n, true)?;
                }
                3 => w.animate(&n, 1330, "HIGH")?,
                16 if !low => {
                    drinking_npc_release(w, &n)?;
                    return Ok(true);
                }
                22 if low => {
                    drinking_npc_release(w, &n)?;
                    return Ok(true);
                }
                _ => {}
            }
            Ok(false)
        }
        _ => Ok(true),
    }
}

/// DrinkingPulse's end, the NPC's part.
fn drinking_npc_release<W: World + ?Sized>(w: &mut W, n: &W::E) -> Result<()> {
    w.unlock(n)?;
    w.face(n, Some(n))?;
    w.set_never_walks(n, false)
}

/// A pulse's `pulse()`.
pub fn pulse<W: World + ?Sized>(w: &mut W, pulse: &mut Pulse<W::E>) -> Result<bool> {
    let p = w.player();
    match pulse {
        Pulse::Spirit {
            fish,
            npc,
            boots,
            counter,
        } => {
            let k = *counter;
            *counter += 1;
            match k {
                0 => {
                    w.npc_init(npc)?;
                    w.lock(&p)?;
                    remove_item(w, *fish)?;
                }
                1 => w.move_step(npc)?,
                2 => {
                    w.face(npc, Some(&p))?;
                    w.face(&p, Some(npc))?;
                }
                3 => w.entity_dialogue(
                    Some(npc),
                    Some(expr::HAPPY),
                    &[
                        "I will kindly accept this offering, and",
                        "bestow upon you a gift in return.",
                    ],
                )?,
                4 => {
                    if !remove_item(w, LYRE)? {
                        remove_item(w, ENCHANTED_LYRE)?;
                    }
                }
                5 => {
                    let gift = if *boots {
                        match *fish {
                            383 => Some(6126),
                            389 => Some(14590),
                            395 => Some(14591),
                            _ => None,
                        }
                    } else {
                        match *fish {
                            383 => Some(6125),
                            389 => Some(6126),
                            395 => Some(6127),
                            _ => None,
                        }
                    };
                    if let Some(g) = gift {
                        add_item(w, g)?;
                    }
                }
                6 => w.unlock(&p)?,
                10 => {
                    w.clear(npc)?;
                    w.set_attribute(&p, "/save:LyreEnchanted", Attr::Bool(true))?;
                    return Ok(true);
                }
                _ => {}
            }
        }
        Pulse::BranchFletching { counter } => {
            let k = *counter;
            *counter += 1;
            match k {
                0 => {
                    w.animate(&p, 1248, "MID")?;
                    w.lock(&p)?;
                }
                3 => {
                    if remove_item(w, BRANCH)? {
                        add_item(w, UNSTRUNG_LYRE)?;
                    }
                    w.unlock(&p)?;
                    return Ok(true);
                }
                _ => {}
            }
        }
        Pulse::Tele { counter } => {
            let k = *counter;
            *counter += 1;
            match k {
                0 => {
                    w.lock(&p)?;
                    w.animate_graphics(&p, 9600, "VERY_HIGH", 1682)?;
                }
                6 => w.teleport_location(&p, [2661, 3646, 0])?,
                7 => {
                    w.unlock(&p)?;
                    return Ok(true);
                }
                _ => {}
            }
        }
        Pulse::Koschei { counter } => {
            let k = *counter;
            *counter += 1;
            match k {
                0 => w.message("Explore this battleground and find your foe...")?,
                20 => {
                    if w.session()?.is_some() {
                        return Ok(true);
                    }
                    session_create(w)?;
                    session_start(w)?;
                    return Ok(true);
                }
                _ => {}
            }
        }
        Pulse::KoscheiSpawn { koschei, counter } => {
            let k = *counter;
            *counter += 1;
            match k {
                0 => {
                    w.face(koschei, Some(&p))?;
                    w.unlock(koschei)?;
                    w.face(&p, Some(koschei))?;
                }
                1 => {
                    let ty = w.koschei(koschei)?.ty.ok_or(Error::Null)?;
                    if !ty.appear_dialogues().is_empty() {
                        w.npc_dialogue(1291, Some(expr::NEUTRAL), false, ty.appear_dialogues())?;
                    } else {
                        *counter = 4;
                    }
                }
                4 => {
                    w.attack(koschei, &p)?;
                    if let Some(ty) = w.koschei(koschei)?.ty
                        && !ty.appear_message().is_empty()
                    {
                        w.chat(koschei, ty.appear_message())?;
                    }
                }
                _ => {}
            }
        }
        Pulse::FightEnd { koschei, counter } => {
            let k = *counter;
            *counter += 1;
            match k {
                0 => {
                    w.lock(&p)?;
                    w.animate(&p, 1332, "MID")?;
                    w.message("Oh dear you are...")?;
                }
                1 => {
                    w.set_attribute(&p, "/save:fremtrials:thorvald-vote", Attr::Bool(true))?;
                    count_vote(
                        w,
                        &p,
                        "fremtrials:votesplayer",
                        "/save:fremtrials:votesplayer",
                    )?;
                    w.remove_attribute(&p, "fremtrials:warrior-accepted")?;
                }
                3 => {
                    w.teleport(&p, [2666, 3694, 1])?;
                    if w.koschei(koschei)?.session {
                        session_close(w)?;
                    }
                }
                4 => w.message("...still alive somehow?")?,
                6 => {
                    let thorvald = w.find_npc(THORVALD)?;
                    w.open_id(
                        THORVALD,
                        &[
                            thorvald.map_or(Arg::Null, Arg::Entity),
                            Arg::Object("FightEndPulse"),
                        ],
                    )?;
                }
                7 => {
                    w.unlock(&p)?;
                    w.message("Congratulations! You have passed the warrior's trial!")?;
                }
                _ => {}
            }
        }
        Pulse::Draugen { count } => {
            let k = *count;
            *count += 1;
            if k == 3 {
                if attr_bool(w, &p, "fremtrials:draugen-spawned")? {
                    return Ok(true);
                }
                let n = draugen_new(w)?;
                draugen_init(w, &n)?;
                w.set_attribute(&p, "fremtrials:draugen-spawned", Attr::Bool(true))?;
                return Ok(true);
            }
        }
        Pulse::Drinking { npc, low, counter } => {
            let low = low.ok_or(Error::Null)?;
            let k = *counter;
            *counter += 1;
            let npc = npc.clone();
            let each = |w: &mut W, f: &mut dyn FnMut(&mut W, &W::E) -> Result<()>| -> Result<()> {
                match &npc {
                    Some(n) => f(w, n),
                    None => Ok(()),
                }
            };
            match k {
                0 => {
                    w.lock(&p)?;
                    each(w, &mut |w, n| {
                        w.lock(n)?;
                        w.set_never_walks(n, true)
                    })?;
                }
                1 => {
                    w.face(&p, npc.as_ref())?;
                    each(w, &mut |w, n| w.face(n, Some(&p)))?;
                }
                3 => each(w, &mut |w, n| w.animate(n, 1330, "HIGH"))?,
                5 => {
                    w.animate(&p, 1330, "HIGH")?;
                    w.remove(Cont::Inventory, KEG, 1)?;
                }
                7 => {
                    if low {
                        w.entity_dialogue(
                            Some(&p),
                            Some(expr::HAPPY),
                            &[
                                "Aaaah, lovely stuff. So you want to get the next round",
                                "in, or shall I? You don't look so good there!",
                            ],
                        )?;
                    } else {
                        w.entity_dialogue(
                            Some(&p),
                            Some(expr::DRUNK),
                            &[
                                "Ish no fair!! I canna drink another drop! I alsho",
                                "feel veddy, veddy ill...",
                            ],
                        )?;
                    }
                }
                15 => {
                    let lines: &[&str] = if low {
                        &[
                            "Wassha? Guh? You drank that whole keg! But it dinnna",
                            "affect you at all! I conshede! You can probably",
                            "outdrink me!",
                        ]
                    } else {
                        &[
                            "I guessh I win then ouddaladder! (hic) Niche try,",
                            "anyway!",
                        ]
                    };
                    drinking_npc_dialogue(w, npc.as_ref(), lines)?;
                }
                16 if !low => {
                    drinking_end(w, npc.as_ref())?;
                    return Ok(true);
                }
                21 if low => drinking_npc_dialogue(
                    w,
                    npc.as_ref(),
                    &[
                        "I jusht can't (hic) believe it! Thatsh shome might fine",
                        "drinking legs you got! Anyone who can drink like",
                        "THAT getsh my vote atta somsh.... coumah... gets my",
                        "vote!",
                    ],
                )?,
                22 if low => {
                    drinking_end(w, npc.as_ref())?;
                    w.remove_attribute(&p, "fremtrials:cherrybomb")?;
                    w.remove_attribute(&p, "fremtrials:manni-accepted")?;
                    w.remove_attribute(&p, "fremtrials:keg-mixed")?;
                    w.set_attribute(&p, "/save:fremtrials:manni-vote", Attr::Bool(true))?;
                    count_vote(w, &p, "fremtrials:votes", "/save:fremtrials:votes")?;
                    return Ok(true);
                }
                _ => {}
            }
        }
    }
    Ok(false)
}

/// `sendDialogues(npc, DRUNK, lines...)` with a null NPC: the entity
/// overload with null.
fn drinking_npc_dialogue<W: World + ?Sized>(
    w: &mut W,
    npc: Option<&W::E>,
    lines: &[&str],
) -> Result<()> {
    w.entity_dialogue(npc, Some(expr::DRUNK), lines)
}

/// `player.unlock(); npc.unlock(); player.face(player); npc.face(npc); npc.isNeverWalks = false`.
fn drinking_end<W: World + ?Sized>(w: &mut W, npc: Option<&W::E>) -> Result<()> {
    let p = w.player();
    w.unlock(&p)?;
    if let Some(n) = npc {
        w.unlock(n)?;
    }
    w.face(&p, Some(&p))?;
    if let Some(n) = npc {
        w.face(n, Some(n))?;
        w.set_never_walks(n, false)?;
    }
    Ok(())
}

/// A dialogue file's `handle(componentID, buttonID)`.
pub fn file<W: World + ?Sized>(w: &mut W, f: &mut File, button: i32) -> Result<()> {
    match &mut f.kind {
        FileKind::CouncilWorker {
            quest_stage,
            beer,
            beer_id,
        } => council_worker(w, &mut f.stage, *quest_stage, beer, *beer_id),
        _ => super::seers_house::file(w, f, button),
    }
}

/// CouncilWorkerFTDialogue's `handle`.
fn council_worker<W: World + ?Sized>(
    w: &mut W,
    stage: &mut i32,
    quest_stage: i32,
    beer: &mut bool,
    beer_id: Option<i32>,
) -> Result<()> {
    let p = w.player();
    let sir = |w: &mut W| -> Result<&'static str> { Ok(if w.is_male()? { "sir" } else { "miss" }) };
    if *beer {
        match *stage {
            0 => {
                let s = sir(w)?;
                w.npc_dialogue(
                    WORKER,
                    Some(expr::FRIENDLY),
                    false,
                    &[&format!("Oh, thank you much {s}")],
                )?;
                *stage += 1;
            }
            1 => {
                w.npc_dialogue(
                    WORKER,
                    Some(expr::FRIENDLY),
                    false,
                    &[
                        "Ta very much like. That'll hit the spot nicely.. Here,",
                        "You can have this. I picked it up as a souvenir on me",
                        "last holz.",
                    ],
                )?;
                if let Some(id) = beer_id {
                    if remove_item(w, id)? {
                        add_item(w, CHERRY_BOMB)?;
                    }
                } else if remove_item(w, 3803)? || remove_item(w, 1917)? {
                    add_item(w, CHERRY_BOMB)?;
                }
                *stage = END_DIALOGUE;
            }
            _ => {}
        }
    } else if (1..=99).contains(&quest_stage) {
        match *stage {
            0 => {
                if w.quest_stage()? > 0 {
                    w.entity_dialogue(
                        Some(&p),
                        None,
                        &[
                            "I know this is an odd question, but are you",
                            "a member of the elder council?",
                        ],
                    )?;
                    *stage = 1;
                } else {
                    w.close_dialogue()?;
                }
            }
            1 => {
                let s = sir(w)?;
                w.npc_dialogue(
                    WORKER,
                    Some(expr::FRIENDLY),
                    false,
                    &[&format!("'fraid not, {s}.")],
                )?;
                *stage += 1;
            }
            2 => {
                w.npc_dialogue(
                    WORKER,
                    Some(expr::FRIENDLY),
                    false,
                    &[
                        "Say, would you do me a favor? I'm quite parched.",
                        "If you bring me a beer, I'll make it worthwhile.",
                    ],
                )?;
                *stage += 1;
            }
            3 => {
                if in_inventory(w, 3803)? || in_inventory(w, 1917)? {
                    w.entity_dialogue(Some(&p), None, &["Oh, I have one here! Take it."])?;
                    *stage = 0;
                    *beer = true;
                } else {
                    w.close_dialogue()?;
                }
            }
            _ => {}
        }
    }
    Ok(())
}

// KoscheiSession.

/// `KoscheiSession.create(player)`: the KoscheiNPC made (its constructor),
/// then an existing extension removed and this one added.
pub fn session_create<W: World + ?Sized>(w: &mut W) -> Result<()> {
    let p = w.player();
    let at = w.location(&p)?;
    let koschei = koschei_new(w, KOSCHEI_IDS[0], [at[0] + 1, at[1], at[2]], true)?;
    if w.session()?.is_some() {
        w.remove_session()?;
    }
    w.add_session(&koschei)
}
/// `KoscheiSession.getSession(player).start()`.
pub fn session_start<W: World + ?Sized>(w: &mut W) -> Result<()> {
    let koschei = w.session()?.ok_or(Error::Null)?;
    koschei_init(w, &koschei)?;
    let p = w.player();
    w.unlock(&p)
}
/// `KoscheiSession.getSession(player).close()`.
pub fn session_close<W: World + ?Sized>(w: &mut W) -> Result<()> {
    let koschei = w.session()?.ok_or(Error::Null)?;
    w.clear(&koschei)?;
    w.remove_session()
}

// KoscheiNPC.

/// `KoscheiNPC(id, location, session)`: AbstractNPC's constructor, then the init block.
pub fn koschei_new<W: World + ?Sized>(w: &mut W, id: i32, at: Loc, session: bool) -> Result<W::E> {
    let n = w.npc_new(id, Some(at))?;
    w.set_koschei(
        &n,
        Koschei {
            session,
            ty: None,
            commenced: false,
        },
    )?;
    w.set_walks(&n, true)?;
    w.set_respawn(&n, false)?;
    w.koschei(&n)?.ty = KoscheiType::for_id(id);
    Ok(n)
}
/// `init()`.
pub fn koschei_init<W: World + ?Sized>(w: &mut W, n: &W::E) -> Result<()> {
    w.npc_init(n)?;
    if !w.koschei(n)?.session {
        return Ok(());
    }
    let p = w.player();
    if w.location(&p)?.pipe(region_id) == ARENA_REGION {
        w.submit_pulse(Pulse::KoscheiSpawn {
            koschei: n.clone(),
            counter: 0,
        })
    } else {
        session_close(w)
    }
}
/// `Location.regionId`.
pub fn region_id([x, y, _]: Loc) -> i32 {
    (x >> 6) << 8 | (y >> 6)
}
trait Pipe: Sized {
    fn pipe<T>(self, f: impl FnOnce(Self) -> T) -> T {
        f(self)
    }
}
impl Pipe for Loc {}

/// `handleTickActions()`.
pub fn koschei_tick<W: World + ?Sized>(w: &mut W, n: &W::E) -> Result<()> {
    w.npc_tick(n)?;
    if !w.koschei(n)?.session {
        return Ok(());
    }
    let p = w.player();
    if !w.is_active(&p)? {
        return w.clear(n);
    }
    if w.koschei(n)?.commenced && !w.is_attacking(n)? {
        w.combat_attack(n, &p)?;
    }
    Ok(())
}
/// `startDeath(killer)`.
pub fn koschei_start_death<W: World + ?Sized>(w: &mut W, n: &W::E, killer: &W::E) -> Result<()> {
    if !w.koschei(n)?.session {
        return Err(Error::Null);
    }
    let p = w.player();
    if *killer == p {
        let ty = w.koschei(n)?.ty;
        if ty != Some(KoscheiType::Fourth) {
            let ty = ty.ok_or(Error::Null)?;
            // KoscheiType.transform(koschei, player).
            let next = ty.next()?;
            w.lock(n)?;
            w.combat_stop(&p)?;
            w.combat_stop(n)?;
            w.walk_clear(n)?;
            w.animate(n, 1057, "MID")?;
            w.koschei(n)?.ty = Some(next);
            w.transform(n, next.npc_id())?;
            w.submit_pulse(Pulse::KoscheiSpawn {
                koschei: n.clone(),
                counter: 0,
            })?;
        } else {
            w.message("Congratulations! You have completed the warriors trial!")?;
            w.set_attribute(&p, "/save:fremtrials:thorvald-vote", Attr::Bool(true))?;
            count_vote(w, &p, "fremtrials:votes", "/save:fremtrials:votes")?;
            w.remove_attribute(&p, "fremtrials:warrior-accepted")?;
            w.add_item_or_drop(FREMENNIK_BLADE, 1)?;
            session_close(w)?;
        }
        return Ok(());
    }
    w.base_start_death(n, killer)
}
/// `sendImpact(state)`.
pub fn koschei_send_impact<W: World + ?Sized>(w: &mut W, n: &W::E) -> Result<()> {
    if w.koschei(n)?.ty == Some(KoscheiType::Fourth) {
        if !w.koschei(n)?.session {
            return Err(Error::Null);
        }
        if w.lifepoints()? < 2 {
            w.full_restore()?;
            w.combat_stop(n)?;
            w.submit_pulse(Pulse::FightEnd {
                koschei: n.clone(),
                counter: 0,
            })?;
            return Ok(());
        }
        let points = w.prayer_points()?;
        w.decrement_prayer(points)?;
    }
    w.base_send_impact(n)
}
/// `isAttackable(entity, style, message)`: only the session's player.
pub fn koschei_attackable<W: World + ?Sized>(w: &mut W, n: &W::E, e: &W::E) -> Result<bool> {
    if !w.koschei(n)?.session {
        return Ok(false);
    }
    Ok(*e == w.player())
}
/// `canSelectTarget(target)`.
pub fn koschei_select<W: World + ?Sized>(w: &mut W, n: &W::E, target: &W::E) -> Result<bool> {
    if w.is_player(target) {
        if !w.koschei(n)?.session {
            return Err(Error::Null);
        }
        if *target != w.player() {
            return Ok(false);
        }
    }
    Ok(true)
}

// Draugen and the hunter's talisman.

/// `Draugen(player)`: `NPC(1279, player.location.transform(1, 0, 0))`.
pub fn draugen_new<W: World + ?Sized>(w: &mut W) -> Result<W::E> {
    let p = w.player();
    let at = w.location(&p)?;
    w.npc_new(DRAUGEN, Some([at[0] + 1, at[1], at[2]]))
}
/// Draugen `init()`.
pub fn draugen_init<W: World + ?Sized>(w: &mut W, n: &W::E) -> Result<()> {
    w.npc_init(n)?;
    w.set_respawn(n, false)
}
/// Draugen `handleTickActions()`.
pub fn draugen_tick<W: World + ?Sized>(w: &mut W, n: &W::E) -> Result<()> {
    w.npc_tick(n)?;
    let p = w.player();
    if !w.is_attacking(n)? {
        w.combat_attack(n, &p)?;
    }
    if !w.is_active(&p)? {
        w.remove_attribute(&p, "fremtrials:draugen-spawned")?;
        w.clear(n)?;
    }
    Ok(())
}
/// Draugen `finalizeDeath(killer)`.
pub fn draugen_death<W: World + ?Sized>(w: &mut W, n: &W::E, killer: &W::E) -> Result<()> {
    w.base_finalize_death(n, killer)?;
    let p = w.player();
    w.set_attribute(&p, "/save:fremtrials:draugen-killed", Attr::Bool(true))?;
    w.remove_attribute(&p, "fremtrials:draugen-loc")?;
    w.remove(Cont::Inventory, TALISMAN, 1)?;
    w.add(Cont::Inventory, CHARGED_TALISMAN, 1)?;
    Ok(())
}

/// HunterTalismanListener's `possibleLocations`.
pub const DRAUGEN_SPOTS: [[i32; 2]; 5] = [
    [2625, 3608],
    [2602, 3628],
    [2668, 3714],
    [2711, 3602],
    [2664, 3592],
];

/// The talisman's "locate".
fn locate<W: World + ?Sized>(w: &mut W) -> Result<()> {
    let p = w.player();
    let mut spot = attr_text(w, &p, "fremtrials:draugen-loc", "none")?;
    if spot == "none" {
        let k = w.kotlin_random(0, DRAUGEN_SPOTS.len() as i32)?;
        let [x, y] = *DRAUGEN_SPOTS.get(k as usize).ok_or(Error::Index)?;
        spot = format!("{x},{y}");
        w.set_attribute(&p, "/save:fremtrials:draugen-loc", Attr::Text(spot.clone()))?;
    }
    let parts: Vec<&str> = spot.split(',').collect();
    let x = parse_int(parts.first().ok_or(Error::Index)?)?;
    let y = parse_int(parts.get(1).ok_or(Error::Index)?)?;
    let at = w.location(&p)?;
    let near = at[2] == 0 && {
        let (dx, dy) = (f64::from(at[0] - x), f64::from(at[1] - y));
        (dx * dx + dy * dy).sqrt() <= 5.0
    };
    if near {
        w.send_dialogue("The Draugen is nearby, be careful!")?;
        w.submit_pulse(Pulse::Draugen { count: 0 })?;
    } else {
        let direction = direction([x, y], at);
        w.message(&format!("The talisman pulls you to the {direction}"))?;
    }
    Ok(())
}

/// `Integer.parseInt`.
fn parse_int(s: &str) -> Result<i32> {
    let ok = !s.is_empty()
        && s.strip_prefix(['-', '+'])
            .unwrap_or(s)
            .chars()
            .all(|c| c.is_ascii_digit())
        && s != "-"
        && s != "+";
    if !ok {
        return Err(Error::NumberFormat);
    }
    s.parse().map_err(|_| Error::NumberFormat)
}

/// `Location.getDirection(entity)`: the original's angle bands (east and
/// west named the other way round, as it names them).
pub fn direction([x, y]: [i32; 2], from: Loc) -> String {
    let dx = f64::from(x - from[0]);
    let dy = f64::from(y - from[1]);
    let angle = dx.atan2(dy).to_degrees();
    let diff = |a: f64, b: f64| (a - b).abs();
    let named = if diff(angle, 0.0) < 3.0 {
        "north"
    } else if diff(angle, 180.0) < 3.0 {
        "south"
    } else if diff(angle, -90.0) < 3.0 {
        "west"
    } else if diff(angle, 90.0) < 3.0 {
        "east"
    } else if diff(angle, -45.0) < 45.0 {
        "north-west"
    } else if diff(angle, 45.0) < 45.0 {
        "north-east"
    } else if diff(angle, -135.0) < 45.0 {
        "south-west"
    } else if diff(angle, 135.0) < 45.0 {
        "south-east"
    } else {
        // Unreachable for whole-tile offsets (atan2 of +0.0 is never -180).
        return format!("Dunno. {angle:?}");
    };
    named.to_string()
}

// LonghallStageZone.

/// The zone's name and `ZoneBorders(2655, 3682, 2662, 3685)` (plane 0).
pub const STAGE_ZONE_NAME: &str = "LonghallStageZone";
pub const STAGE_ZONE_BORDERS: [i32; 5] = [2655, 3682, 2662, 3685, 0];

/// `newInstance(null)`: ZoneBuilder.configure, then `configure()`.
pub fn zone_new<W: World + ?Sized>(w: &mut W) -> Result<()> {
    w.zone_configure(STAGE_ZONE_NAME)?;
    w.zone_register(STAGE_ZONE_NAME, true, STAGE_ZONE_BORDERS)
}
/// `enter(entity)`.
pub fn zone_enter<W: World + ?Sized>(w: &mut W, e: Option<&W::E>) -> Result<bool> {
    if let Some(e) = e
        && w.is_player(e)
    {
        w.set_attribute(e, "onStage", Attr::Bool(true))?;
    }
    Ok(true)
}
/// `leave(entity, logout)`.
pub fn zone_leave<W: World + ?Sized>(w: &mut W, e: Option<&W::E>) -> Result<bool> {
    if let Some(e) = e
        && w.is_player(e)
    {
        w.remove_attribute(e, "onStage")?;
    }
    Ok(true)
}
