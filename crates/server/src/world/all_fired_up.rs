//! All Fired Up's beacon network (`content/minigame/allfiredup`): AFUBeacon
//! (with BeaconState), AFUBeaconListeners (the beacons' "add-logs" and
//! "light"), AFUTimer (the burning beacons' persistent timer),
//! AFURepairClimbHandler (the windbreaks' "repair" and the rocks' "climb"),
//! BeaconTenderDialogue (the beacon keepers), KingRoaldAFUMiniDialogue (the
//! rewards for six, ten and fourteen beacons lit at once) and the King's own
//! KingRoaldDialogue (`content/region/misthalin/varrock/dialogue`), which
//! routes to it.
//!
//! The listeners' queued scripts are [`Script`]s the host keeps
//! ([`Host::queue_script`]) and runs through [`script`]. A player's AFUTimer
//! is its fourteen burn counters ([`Host::timer`]); [`timer_run`],
//! [`add_time`], [`lit_beacons`] and [`bonus_experience`] are its members.
//! The dialogues are [`Tender`] and [`Roald`] (the plugin's fields), whose
//! DialogueFile is [`File`]: the King's mini-game file or one of the three
//! quest files he offers (All Fired Up's, Shield of Arrav's, Priest in
//! Peril's; the last two are ported here: `pip_handle`, `arrav_handle`),
//! of which [`Host::quest_file_handle`] answers All Fired Up's.
//!
//! Corpus: `fixtures/all-fired-up` (`cargo xtask all-fired-up-oracle`).
use crate::world::{dialogue::text, plain_dialogue as plain};

/// A tile: x, y, plane.
pub type Loc = [i32; 3];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// A NullPointerException.
    Null,
    /// An ArrayIndexOutOfBoundsException.
    Index,
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

pub const LISTENER_CLASS: &str = "content.minigame.allfiredup.AFUBeaconListeners";
pub const REPAIR_CLASS: &str = "content.minigame.allfiredup.AFURepairClimbHandler";
pub const TENDER_CLASS: &str = "content.minigame.allfiredup.BeaconTenderDialogue";
pub const TIMER_CLASS: &str = "content.minigame.allfiredup.AFUTimer";
pub const ROALD_CLASS: &str = "content.region.misthalin.varrock.dialogue.KingRoaldDialogue";
/// The quest whose `newInstance` defines KingRoaldDialogue
/// (`ClassScanner.definePlugins`).
pub const ROALD_DEFINED_BY: &str =
    "content.region.misthalin.varrock.quest.shieldofarrav.ShieldofArrav";
/// AFUTimer's identifier.
pub const TIMER_ID: &str = "AFU timer";
/// The three listener lambdas' classes.
pub const BEACON_LAMBDA: &str = "content.minigame.allfiredup.AFUBeaconListeners$defineListeners$1";
pub const REPAIR_LAMBDA: &str =
    "content.minigame.allfiredup.AFURepairClimbHandler$defineListeners$1";
pub const CLIMB_LAMBDA: &str =
    "content.minigame.allfiredup.AFURepairClimbHandler$defineListeners$2";
/// The listener script lambdas (fill, light, restore).
pub const FILL_SCRIPT: &str = "content.minigame.allfiredup.AFUBeaconListeners$fillBeacon$1";
pub const LIGHT_SCRIPT: &str = "content.minigame.allfiredup.AFUBeaconListeners$lightBeacon$1";
pub const RESTORE_SCRIPT: &str = "content.minigame.allfiredup.AFUBeaconListeners$restoreBeacon$1";

/// AFURepairClimbHandler's `repairIDs` and `climbIDs`.
pub const REPAIR_IDS: [i32; 3] = [38480, 38470, 38494];
pub const CLIMB_IDS: [i32; 4] = [38469, 38471, 38486, 38481];
/// BeaconTenderDialogue's ids.
pub const TENDER_IDS: [i32; 10] = [8067, 8068, 8069, 8070, 8071, 8072, 8073, 8074, 8075, 8076];
/// KingRoaldDialogue's ids.
pub const ROALD_IDS: [i32; 3] = [648, 2590, 5838];

const LOGS: i32 = 1511;
const OAK_LOGS: i32 = 1521;
const WILLOW_LOGS: i32 = 1519;
const MAPLE_LOGS: i32 = 1517;
const YEW_LOGS: i32 = 1515;
const MAGIC_LOGS: i32 = 1513;
/// `VALID_LOGS`, in order.
pub const VALID_LOGS: [i32; 6] = [
    LOGS,
    OAK_LOGS,
    WILLOW_LOGS,
    MAPLE_LOGS,
    YEW_LOGS,
    MAGIC_LOGS,
];
const TINDERBOX: i32 = 590;
const HAMMER: i32 = 2347;
const NEEDLE: i32 = 1733;
const PLANK: i32 = 960;
const IRON_BAR: i32 = 2351;
const JUTE_FIBRE: i32 = 5931;
pub const RING_OF_FIRE: i32 = 13659;
pub const FLAME_GLOVES: i32 = 13660;
pub const INFERNO_ADZE: i32 = 13661;
/// NailType's item ids, in the enum's order.
const NAILS: [i32; 6] = [4819, 4820, 1539, 4822, 4823, 4824];
pub const FILL_ANIM: i32 = 9136;
pub const LIGHT_ANIM: i32 = 7307;

pub const FIREMAKING: i32 = 11;
pub const PRAYER: i32 = 5;
pub const CRAFTING: i32 = 12;
pub const SMITHING: i32 = 13;
pub const CONSTRUCTION: i32 = 22;
pub const SUMMONING: i32 = 23;
/// `Skills.SKILL_NAME`.
const SKILL_NAME: [&str; 24] = [
    "Attack",
    "Defence",
    "Strength",
    "Hitpoints",
    "Ranged",
    "Prayer",
    "Magic",
    "Cooking",
    "Woodcutting",
    "Fletching",
    "Fishing",
    "Firemaking",
    "Crafting",
    "Smithing",
    "Mining",
    "Herblore",
    "Agility",
    "Thieving",
    "Slayer",
    "Farming",
    "Runecrafting",
    "Hunter",
    "Construction",
    "Summoning",
];

/// `core.tools.START_DIALOGUE`, `END_DIALOGUE` and
/// `DIALOGUE_INITIAL_OPTIONS_HANDLE`.
pub const START_DIALOGUE: i32 = 0;
pub const END_DIALOGUE: i32 = 1_000_000;
pub const DIALOGUE_INITIAL_OPTIONS_HANDLE: i32 = 1001;

/// The `Quests` constants these classes name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quest {
    AllFiredUp,
    TheLostTribe,
    PriestInPeril,
    ShieldOfArrav,
}
impl Quest {
    /// The constant's name.
    pub fn name(self) -> &'static str {
        match self {
            Self::AllFiredUp => "ALL_FIRED_UP",
            Self::TheLostTribe => "THE_LOST_TRIBE",
            Self::PriestInPeril => "PRIEST_IN_PERIL",
            Self::ShieldOfArrav => "SHIELD_OF_ARRAV",
        }
    }
}

/// A player's container.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Held {
    Inventory,
    Bank,
    Equipment,
}

/// A dialogue's speaker (`sendDialogues(entity, ...)`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Speaker {
    Player,
    /// An NPC by id.
    Npc(i32),
}

/// The FacialExpressions these classes pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Expr {
    Thinking,
    Angry,
    Amazed,
    HalfGuilty,
    Friendly,
    OldNormal,
}
impl Expr {
    pub fn name(self) -> &'static str {
        match self {
            Self::Thinking => "THINKING",
            Self::Angry => "ANGRY",
            Self::Amazed => "AMAZED",
            Self::HalfGuilty => "HALF_GUILTY",
            Self::Friendly => "FRIENDLY",
            Self::OldNormal => "OLD_NORMAL",
        }
    }
    /// DialoguePlugin/DialogueFile `npc(messages)`: by the NPC's id.
    fn of_npc(id: i32) -> Self {
        if id > 8591 {
            Self::OldNormal
        } else {
            Self::Friendly
        }
    }
}

/// The log levels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Warn,
    Err,
}

/// `AFUBeacon`, in its order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Beacon(pub usize);

/// (name, title, fmLevel, varbit, location, experience, keeper).
type BeaconRow = (&'static str, &'static str, i32, i32, Loc, f64, i32);
const BEACONS: [BeaconRow; 14] = [
    (
        "RIVER_SALVE",
        "near the River Salve",
        43,
        5146,
        [3396, 3464, 0],
        216.2,
        8065,
    ),
    (
        "RAG_AND_BONE",
        "near the Rag and Bone Man",
        43,
        5147,
        [3343, 3510, 0],
        235.8,
        8066,
    ),
    (
        "JOLLY_BOAR",
        "north of the Jolly Boar",
        48,
        5148,
        [3278, 3525, 0],
        193.8,
        8067,
    ),
    (
        "NORTH_VARROCK_CASTLE",
        "north of Varrock Palace",
        53,
        5149,
        [3236, 3527, 0],
        178.5,
        8068,
    ),
    (
        "GRAND_EXCHANGE",
        "north of the Grand Exchange",
        59,
        5150,
        [3170, 3536, 0],
        194.3,
        8069,
    ),
    (
        "EDGEVILLE",
        "near Edgeville",
        62,
        5151,
        [3087, 3516, 0],
        86.7,
        8070,
    ),
    (
        "MONASTERY",
        "near the Black Knights' Fortress",
        68,
        5152,
        [3034, 3518, 0],
        224.4,
        8071,
    ),
    (
        "GOBLIN_VILLAGE",
        "near Goblin Village",
        72,
        5153,
        [2968, 3516, 0],
        194.8,
        8072,
    ),
    (
        "BURTHORPE",
        "near Burthorpe",
        76,
        5154,
        [2940, 3565, 0],
        195.3,
        8073,
    ),
    (
        "DEATH_PLATEAU",
        "east of Death Plateau",
        79,
        5155,
        [2944, 3622, 0],
        249.9,
        8074,
    ),
    (
        "TROLLHEIM",
        "east of Trollheim",
        83,
        5156,
        [2939, 3680, 0],
        201.0,
        8075,
    ),
    (
        "GWD",
        "east of the God Wars dungeon temple",
        87,
        5157,
        [2937, 3773, 0],
        255.0,
        8076,
    ),
    (
        "TEMPLE",
        "north of the small temple in the Wilderness",
        89,
        5158,
        [2946, 3836, 0],
        198.9,
        0,
    ),
    (
        "PLATEAU",
        "on the Frozen Waste Plateau",
        92,
        5159,
        [2964, 3931, 0],
        147.9,
        0,
    ),
];
pub const RIVER_SALVE: Beacon = Beacon(0);
pub const RAG_AND_BONE: Beacon = Beacon(1);
pub const MONASTERY: Beacon = Beacon(6);
pub const GOBLIN_VILLAGE: Beacon = Beacon(7);
pub const BURTHORPE: Beacon = Beacon(8);
pub const DEATH_PLATEAU: Beacon = Beacon(9);
pub const GWD: Beacon = Beacon(11);
pub const TEMPLE: Beacon = Beacon(12);

impl Beacon {
    pub const COUNT: usize = 14;
    fn row(self) -> &'static BeaconRow {
        &BEACONS[self.0]
    }
    pub fn name(self) -> &'static str {
        self.row().0
    }
    pub fn title(self) -> &'static str {
        self.row().1
    }
    pub fn fm_level(self) -> i32 {
        self.row().2
    }
    pub fn varbit(self) -> i32 {
        self.row().3
    }
    pub fn location(self) -> Loc {
        self.row().4
    }
    pub fn experience(self) -> f64 {
        self.row().5
    }
    pub fn keeper(self) -> i32 {
        self.row().6
    }
    pub fn ordinal(self) -> usize {
        self.0
    }
    pub fn all() -> impl Iterator<Item = Beacon> {
        (0..Self::COUNT).map(Beacon)
    }
    pub fn for_name(name: &str) -> Option<Beacon> {
        Self::all().find(|b| b.name() == name)
    }
}

/// `BeaconState`, by ordinal.
pub const STATES: [&str; 5] = ["EMPTY", "FILLED", "LIT", "DYING", "WARNING"];
pub const EMPTY: i32 = 0;
pub const FILLED: i32 = 1;
pub const LIT: i32 = 2;
pub const DYING: i32 = 3;

/// A queued script of the beacon listeners with what its lambda captured.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Script {
    /// fillBeacon's: the beacon and the logs' id.
    Fill(Beacon, i32),
    /// lightBeacon's: the beacon and `questComplete`.
    Light(Beacon, bool),
    /// restoreBeacon's: the beacon and `questComplete`.
    Restore(Beacon, bool),
}
impl Script {
    pub fn class(&self) -> &'static str {
        match self {
            Self::Fill(..) => FILL_SCRIPT,
            Self::Light(..) => LIGHT_SCRIPT,
            Self::Restore(..) => RESTORE_SCRIPT,
        }
    }
}

/// AFURepairClimbHandler's RepairClimbObject.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rco {
    DeathPlateau,
    Burthorpe,
    Gwd,
    Temple,
}
impl Rco {
    const ALL: [Rco; 4] = [Self::DeathPlateau, Self::Burthorpe, Self::Gwd, Self::Temple];
    pub fn varbit(self) -> i32 {
        match self {
            Self::DeathPlateau => 5161,
            Self::Burthorpe => 5160,
            Self::Gwd => 5163,
            Self::Temple => 5164,
        }
    }
    /// (destinationUp, destinationDown).
    pub fn destinations(self) -> (Option<Loc>, Option<Loc>) {
        match self {
            Self::DeathPlateau => (Some([2949, 3623, 0]), Some([2954, 3623, 0])),
            Self::Burthorpe => (Some([2941, 3563, 0]), Some([2934, 3563, 0])),
            Self::Gwd => (None, None),
            Self::Temple => (Some([2949, 3835, 0]), Some([2956, 3835, 0])),
        }
    }
    fn level_requirement(self) -> (i32, i32) {
        match self {
            Self::DeathPlateau => (CONSTRUCTION, 42),
            Self::Burthorpe => (SMITHING, 56),
            Self::Gwd => (CRAFTING, 60),
            Self::Temple => (0, 0),
        }
    }
}

/// The host the beacon classes run against: every member is a service of
/// the player, the dialogue interpreter, the script processor, the timer
/// or the world, answered in the original's order.
pub trait Host {
    type P: Clone;
    fn level(&mut self, p: &Self::P, skill: i32) -> Result<i32>;
    fn static_level(&mut self, p: &Self::P, skill: i32) -> Result<i32>;
    fn location(&mut self, p: &Self::P) -> Result<Loc>;
    fn amount(&mut self, p: &Self::P, held: Held, id: i32) -> Result<i32>;
    /// `inventory.remove(Item(id, amount))`.
    fn remove(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<bool>;
    /// `inventory.add(Item(id, amount))`.
    fn add(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<bool>;
    /// `GroundItemManager.create(Item(id, amount), player)`.
    fn ground_create(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<()>;
    /// `dialogueInterpreter.sendItemMessage(id, lines)`.
    fn item_message(&mut self, p: &Self::P, id: i32, lines: &[&str]) -> Result<()>;
    /// `questRepository.getQuest(quest).finish(player)`.
    fn quest_finish(&mut self, p: &Self::P, quest: Quest) -> Result<()>;
    /// An attribute's Int value (a saved key keeps its "/save:" prefix).
    fn attribute_int(&mut self, p: &Self::P, key: &str) -> Result<Option<i32>>;
    fn attribute_bool(&mut self, p: &Self::P, key: &str) -> Result<Option<bool>>;
    fn set_attribute_int(&mut self, p: &Self::P, key: &str, value: i32) -> Result<()>;
    fn set_attribute_bool(&mut self, p: &Self::P, key: &str, value: bool) -> Result<()>;
    fn remove_attribute(&mut self, p: &Self::P, key: &str) -> Result<()>;
    fn varbit(&mut self, p: &Self::P, id: i32) -> Result<i32>;
    fn set_varbit(&mut self, p: &Self::P, id: i32, value: i32, save: bool) -> Result<()>;
    /// `questRepository.getStage(quest)`.
    fn quest_stage(&mut self, p: &Self::P, quest: Quest) -> Result<i32>;
    /// `questRepository.setStage(getQuest(quest), stage)` (monotonic).
    fn set_quest_stage(&mut self, p: &Self::P, quest: Quest, stage: i32) -> Result<()>;
    fn sync_quest_tab(&mut self, p: &Self::P) -> Result<()>;
    /// `hasRequirement(player, quest)`.
    fn has_requirement(&mut self, p: &Self::P, quest: Quest) -> Result<bool>;
    /// `player.debug(text)`.
    fn debug(&mut self, p: &Self::P, text: &str) -> Result<()>;
    /// One line of `sendMessages`.
    fn message(&mut self, p: &Self::P, text: &str) -> Result<()>;
    /// `dialogueInterpreter.sendDialogue(lines)`.
    fn dialogue(&mut self, p: &Self::P, lines: &[String]) -> Result<()>;
    /// `dialogueInterpreter.sendDialogues(entity, expression, lines)`.
    fn entity_dialogue(
        &mut self,
        p: &Self::P,
        who: Speaker,
        expression: Option<Expr>,
        lines: &[&str],
    ) -> Result<()>;
    /// `dialogueInterpreter.sendOptions(title, options)`.
    fn options(&mut self, p: &Self::P, title: &str, options: &[&str]) -> Result<()>;
    /// `dialogueInterpreter.close()`.
    fn close(&mut self, p: &Self::P) -> Result<()>;
    /// `new NPC(id).getShownNPC(player)` (the shown NPC is the speaker).
    fn shown_npc(&mut self, p: &Self::P, id: i32) -> Result<()>;
    /// DialoguePlugin.loadFile's file (its simple class name).
    fn load_file(&mut self, p: &Self::P, class: &str) -> Result<()>;
    /// One of the three quest files' `handle(component, button)`.
    fn quest_file_handle(
        &mut self,
        p: &Self::P,
        file: QuestFile,
        stage: i32,
        button: i32,
    ) -> Result<()>;
    fn lock(&mut self, p: &Self::P, ticks: i32) -> Result<()>;
    fn animate(&mut self, p: &Self::P, anim: i32) -> Result<()>;
    /// `Animation(id).duration`.
    fn animation_duration(&mut self, anim: i32) -> Result<i32>;
    /// `queueScript(player, delay, strength, persist, script)` (SOFT here).
    fn queue_script(&mut self, p: &Self::P, delay: i32, script: Script) -> Result<()>;
    fn delay_script(&mut self, p: &Self::P, ticks: i32) -> Result<bool>;
    fn stop_executing(&mut self, p: &Self::P) -> Result<bool>;
    fn add_experience(&mut self, p: &Self::P, skill: i32, xp: f64) -> Result<()>;
    /// The player's AFUTimer's burn counters, if one is registered.
    fn timer(&mut self, p: &Self::P) -> Result<Option<[i32; 14]>>;
    /// `getOrStartTimer<AFUTimer>`'s start: a new timer registered.
    fn start_timer(&mut self, p: &Self::P) -> Result<()>;
    fn set_timer(&mut self, p: &Self::P, ticks: [i32; 14]) -> Result<()>;
    /// `ForceMovement.run(player, start, destination, startAnim, animation,
    /// direction, pathSpeed)`.
    #[allow(clippy::too_many_arguments)]
    fn force_movement(
        &mut self,
        p: &Self::P,
        start: Loc,
        destination: Loc,
        start_anim: i32,
        anim: i32,
        direction: &str,
        speed: i32,
    ) -> Result<()>;
    /// The movement's `endAnimation`.
    fn force_end_animation(&mut self, p: &Self::P, anim: i32) -> Result<()>;
    fn log(&mut self, origin: &str, level: Level, text: &str) -> Result<()>;
    /// The item's definition name.
    fn item_name(&mut self, id: i32) -> Result<String>;
}

/// The quest files King Roald offers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuestFile {
    /// `KingRoaldAFUDialogue(questStage)`.
    AllFiredUp(i32),
    /// `KingRoaldArravDialogue()`.
    Arrav,
    /// `KingRoaldPIPDialogue(questStage)`.
    PriestInPeril(i32),
}
impl QuestFile {
    pub fn class(self) -> &'static str {
        match self {
            Self::AllFiredUp(_) => "KingRoaldAFUDialogue",
            Self::Arrav => "KingRoaldArravDialogue",
            Self::PriestInPeril(_) => "KingRoaldPIPDialogue",
        }
    }
}

fn say<H: Host + ?Sized>(h: &mut H, p: &H::P, text: &str) -> Result<()> {
    // sendMessage: `player.sendMessages(*splitLines(message, 86))`.
    for line in split(text, 86)? {
        h.message(p, &line)?;
    }
    Ok(())
}

fn split(text: &str, limit: i32) -> Result<Vec<String>> {
    let lines = plain::split_lines(&crate::world::dialogue::text(text), limit)
        .map_err(|e| Error::Binding(format!("splitLines: {e}")))?;
    Ok(lines.iter().map(|l| String::from_utf16_lossy(l)).collect())
}

/// `sendDialogue(player, message)`: split at 54.
fn send_dialogue<H: Host + ?Sized>(h: &mut H, p: &H::P, text: &str) -> Result<()> {
    let lines = split(text, 54)?;
    h.dialogue(p, &lines)
}

fn colorize_red(text: &str) -> String {
    // `colorize("%R...")`: RED is "<col=ff0000>", then "</col>" and a space.
    format!("<col=ff0000>{text}</col> ")
}

fn quest_complete<H: Host + ?Sized>(h: &mut H, p: &H::P, quest: Quest) -> Result<bool> {
    Ok(h.quest_stage(p, quest)? >= 100)
}

/// `AFUBeacon.forLocation(location)`: RIVER_SALVE, with a warning, for any
/// other tile.
pub fn for_location<H: Host + ?Sized>(h: &mut H, at: Loc) -> Result<Beacon> {
    if let Some(b) = Beacon::all().find(|b| b.location() == at) {
        return Ok(b);
    }
    h.log(
        "Companion",
        Level::Warn,
        &format!(
            "Unhandled Beacon Location [{}, {}, {}]",
            at[0], at[1], at[2]
        ),
    )?;
    Ok(RIVER_SALVE)
}

/// `beacon.getState(player)`: the varbit's BeaconState ordinal.
pub fn state<H: Host + ?Sized>(h: &mut H, p: &H::P, beacon: Beacon) -> Result<i32> {
    let v = h.varbit(p, beacon.varbit())?;
    if !(0..STATES.len() as i32).contains(&v) {
        return Err(Error::Index);
    }
    Ok(v)
}

/// `getLogs(player, amount)`: the first valid log held `amount` times, or 0.
fn get_logs<H: Host + ?Sized>(h: &mut H, p: &H::P, amount: i32) -> Result<i32> {
    for log in VALID_LOGS {
        if h.amount(p, Held::Inventory, log)? >= amount {
            return Ok(log);
        }
    }
    Ok(0)
}

fn logs_key(beacon: Beacon) -> String {
    format!("/save:beacon:{}:logsId", beacon.ordinal())
}
fn backup_key(beacon: Beacon) -> String {
    format!("/save:beacon:{}:backupLogsId", beacon.ordinal())
}

/// AFUBeaconListeners' `on(SCENERY, "add-logs", "light")` handler.
pub fn beacon_option<H: Host + ?Sized>(h: &mut H, p: &H::P, at: Loc) -> Result<bool> {
    let beacon = for_location(h, at)?;
    let complete = quest_complete(h, p, Quest::AllFiredUp)?;
    let stage = h.quest_stage(p, Quest::AllFiredUp)?;
    if (beacon != RIVER_SALVE && beacon != RAG_AND_BONE && !complete)
        || (beacon == RIVER_SALVE && stage < 20 && !complete)
        || (beacon == RAG_AND_BONE && stage < 50 && !complete)
    {
        h.entity_dialogue(
            p,
            Speaker::Player,
            Some(Expr::Thinking),
            &["I probably shouldn't mess with this."],
        )?;
        return Ok(true);
    }
    let name = STATES[state(h, p, beacon)? as usize];
    h.debug(p, name)?;
    match state(h, p, beacon)? {
        EMPTY => fill(h, p, beacon)?,
        DYING => restore(h, p, beacon, complete)?,
        FILLED => light(h, p, beacon, complete)?,
        _ => h.debug(p, "INVALID BEACON STATE")?,
    }
    Ok(true)
}

fn fill<H: Host + ?Sized>(h: &mut H, p: &H::P, beacon: Beacon) -> Result<()> {
    if beacon == MONASTERY {
        if h.level(p, PRAYER)? < 31 {
            h.shown_npc(p, beacon.keeper())?;
            h.entity_dialogue(
                p,
                Speaker::Npc(beacon.keeper()),
                Some(Expr::Angry),
                &["You must join the monastery to light this beacon!"],
            )?;
            return Ok(());
        }
    } else if beacon == GWD {
        if !is_repaired(h, p, beacon)? {
            h.dialogue(
                p,
                &[
                    "You must repair the windbreak before you".into(),
                    "can light this beacon.".into(),
                ],
            )?;
            return Ok(());
        }
    } else if beacon == GOBLIN_VILLAGE && !quest_complete(h, p, Quest::TheLostTribe)? {
        h.shown_npc(p, beacon.keeper())?;
        h.entity_dialogue(
            p,
            Speaker::Npc(beacon.keeper()),
            Some(Expr::Thinking),
            &[
                "We no trust you outsider. You no light our beacon.",
                "(Complete Lost Tribe to use this beacon.)",
            ],
        )?;
        return Ok(());
    }
    if h.level(p, FIREMAKING)? < beacon.fm_level() {
        h.dialogue(
            p,
            &[format!(
                "You need {} Firemaking to light this beacon.",
                beacon.fm_level()
            )],
        )?;
        return Ok(());
    }
    let logs = get_logs(h, p, 20)?;
    if logs != 0 && h.remove(p, logs, 20)? {
        let duration = h.animation_duration(FILL_ANIM)?;
        h.lock(p, duration)?;
        h.queue_script(p, 0, Script::Fill(beacon, logs))
    } else {
        h.dialogue(p, &["You need some logs to do this.".into()])
    }
}

fn light<H: Host + ?Sized>(h: &mut H, p: &H::P, beacon: Beacon, complete: bool) -> Result<()> {
    if h.amount(p, Held::Inventory, TINDERBOX)? >= 1 {
        let duration = h.animation_duration(LIGHT_ANIM)?;
        h.lock(p, duration)?;
        h.queue_script(p, 0, Script::Light(beacon, complete))
    } else {
        h.dialogue(p, &["You need a tinderbox to light this.".into()])
    }
}

fn restore<H: Host + ?Sized>(h: &mut H, p: &H::P, beacon: Beacon, complete: bool) -> Result<()> {
    let logs = get_logs(h, p, 5)?;
    if logs != 0 && h.remove(p, logs, 5)? {
        let duration = h.animation_duration(FILL_ANIM)?;
        h.lock(p, duration)?;
        h.queue_script(p, 0, Script::Restore(beacon, complete))
    } else {
        h.dialogue(p, &["You need some logs to do this.".into()])
    }
}

fn holds_anywhere<H: Host + ?Sized>(h: &mut H, p: &H::P, id: i32) -> Result<bool> {
    for held in [Held::Inventory, Held::Bank, Held::Equipment] {
        if h.amount(p, held, id)? >= 1 {
            return Ok(true);
        }
    }
    Ok(false)
}

fn get_or_start_timer<H: Host + ?Sized>(h: &mut H, p: &H::P) -> Result<[i32; 14]> {
    if let Some(t) = h.timer(p)? {
        return Ok(t);
    }
    h.start_timer(p)?;
    Ok([0; 14])
}

/// A queued script's body at `stage`.
pub fn script<H: Host + ?Sized>(h: &mut H, p: &H::P, script: Script, stage: i32) -> Result<bool> {
    match script {
        Script::Fill(beacon, logs) => {
            if stage == 1 {
                h.animate(p, FILL_ANIM)?;
                let d = h.animation_duration(FILL_ANIM)?;
                return h.delay_script(p, d);
            }
            h.set_attribute_int(p, &logs_key(beacon), logs)?;
            h.set_varbit(p, beacon.varbit(), FILLED, true)?;
            h.stop_executing(p)
        }
        Script::Light(beacon, complete) => {
            if stage == 1 {
                h.animate(p, LIGHT_ANIM)?;
                let d = h.animation_duration(LIGHT_ANIM)?;
                return h.delay_script(p, d);
            }
            let logs = h.attribute_int(p, &logs_key(beacon))?.unwrap_or(LOGS);
            h.remove_attribute(p, &logs_key(beacon))?;
            h.set_varbit(p, beacon.varbit(), LIT, true)?;
            if !complete {
                let stage = h.quest_stage(p, Quest::AllFiredUp)?;
                h.set_quest_stage(p, Quest::AllFiredUp, stage.wrapping_add(10))?;
                h.sync_quest_tab(p)?;
                return h.stop_executing(p);
            }
            let mut timer = get_or_start_timer(h, p)?;
            add_time(&mut timer, beacon.ordinal() as i32, logs, 20)?;
            h.set_timer(p, timer)?;
            let lit = lit_beacons(&timer);
            if lit == 6 && !holds_anywhere(h, p, RING_OF_FIRE)? {
                say(
                    h,
                    p,
                    "Congratulations on lighting 6 beacons at once! King Roald has something for you.",
                )?;
                h.set_attribute_bool(p, "/save:afu-mini:ring", true)?;
            }
            if lit == 10 && !holds_anywhere(h, p, FLAME_GLOVES)? {
                say(
                    h,
                    p,
                    "Congratulations on lighting 10 beacons at once! King Roald has something for you.",
                )?;
                h.set_attribute_bool(p, "/save:afu-mini:gloves", true)?;
            }
            if lit == 14 && !holds_anywhere(h, p, INFERNO_ADZE)? {
                say(
                    h,
                    p,
                    "Congratulations on lighting all 14 beacons! King Roald has something special for you.",
                )?;
                h.set_attribute_bool(p, "/save:afu-mini:adze", true)?;
            }
            let xp = beacon.experience() + bonus_experience(&timer);
            h.add_experience(p, FIREMAKING, xp)?;
            h.stop_executing(p)
        }
        Script::Restore(beacon, complete) => {
            if stage == 1 {
                h.animate(p, LIGHT_ANIM)?;
                let d = h.animation_duration(LIGHT_ANIM)?;
                return h.delay_script(p, d);
            }
            let backup = h.attribute_int(p, &backup_key(beacon))?.unwrap_or(LOGS);
            h.remove_attribute(p, &backup_key(beacon))?;
            h.set_varbit(p, beacon.varbit(), LIT, true)?;
            if !complete {
                h.set_quest_stage(p, Quest::AllFiredUp, 80)?;
                h.sync_quest_tab(p)?;
                return h.stop_executing(p);
            }
            let mut timer = get_or_start_timer(h, p)?;
            add_time(&mut timer, beacon.ordinal() as i32, backup, 5)?;
            h.set_timer(p, timer)?;
            h.stop_executing(p)
        }
    }
}

// ---------------------------------------------------------------- AFUTimer

/// `AFUTimer.addTime(index, logsId, numLogs)`.
pub fn add_time(ticks: &mut [i32; 14], index: i32, logs: i32, num: i32) -> Result<()> {
    let per_log = match logs {
        LOGS => 65,
        OAK_LOGS => 68,
        WILLOW_LOGS => 73,
        MAPLE_LOGS => 79,
        YEW_LOGS => 83,
        MAGIC_LOGS => 90,
        _ => 0,
    };
    let slot = usize::try_from(index)
        .ok()
        .and_then(|i| ticks.get_mut(i))
        .ok_or(Error::Index)?;
    *slot = slot.wrapping_add(num.wrapping_mul(per_log));
    Ok(())
}

/// `AFUTimer.getLitBeacons()`.
pub fn lit_beacons(ticks: &[i32; 14]) -> i32 {
    ticks.iter().filter(|t| **t > 0).count() as i32
}

/// `AFUTimer.getBonusExperience()`.
pub fn bonus_experience(ticks: &[i32; 14]) -> f64 {
    match lit_beacons(ticks) {
        1 => 608.4,
        2 => 1622.4,
        3 => 1987.4,
        4 | 5 => 2149.6,
        6 => 2514.6,
        7 => 2555.2,
        8 => 2758.0,
        9 => 2839.1,
        10 => 3041.9,
        11 => 3123.0,
        12 => 3244.7,
        13 => 3366.4,
        14 => 4867.4,
        _ => 0.0,
    }
}

/// `AFUTimer.run(player)` (a player's: the original logs an error and stops
/// for any other entity): each burning beacon one tick down; at 300 the
/// keeper's backup logs or the dying warning, at 0 the beacon out.
pub fn timer_run<H: Host + ?Sized>(h: &mut H, p: &H::P, ticks: &mut [i32; 14]) -> Result<bool> {
    let mut keep_running = false;
    for i in 0..14 {
        let beacon = Beacon(i);
        if ticks[i] > 0 {
            ticks[i] -= 1;
            if ticks[i] > 0 {
                keep_running = true;
            }
            if ticks[i] == 300 {
                let key = format!("/save:beacon:{i}:backupLogsId");
                let backup = h.attribute_int(p, &key)?.unwrap_or(0);
                if backup != 0 {
                    add_time(ticks, i as i32, backup, 5)?;
                    h.remove_attribute(p, &key)?;
                    say(
                        h,
                        p,
                        &colorize_red(&format!(
                            "The beacon watcher {} has used your backup logs.",
                            beacon.title()
                        )),
                    )?;
                } else {
                    h.set_varbit(p, beacon.varbit(), DYING, true)?;
                    say(
                        h,
                        p,
                        &colorize_red(&format!("The beacon {} is dying!", beacon.title())),
                    )?;
                }
            } else if ticks[i] == 0 {
                h.set_varbit(p, beacon.varbit(), EMPTY, true)?;
                h.remove_attribute(p, &format!("/save:beacon:{i}:logsId"))?;
                say(
                    h,
                    p,
                    &colorize_red(&format!("The beacon {} has gone out!", beacon.title())),
                )?;
            }
        }
    }
    Ok(keep_running)
}

// ----------------------------------------------------- AFURepairClimbHandler

fn within(a: Loc, b: Loc, dist: i32) -> bool {
    if a[2] != b[2] {
        return false;
    }
    let (dx, dy) = (f64::from(a[0] - b[0]), f64::from(a[1] - b[1]));
    (dx.powi(2) + dy.powi(2)).sqrt() <= f64::from(dist)
}

/// `getClimbingObject(player)`: the first whose either destination is
/// within 2 of the player, else GWD.
pub fn climbing_object(at: Loc) -> Rco {
    for rco in Rco::ALL {
        let (up, down) = rco.destinations();
        if down.is_some_and(|d| within(d, at, 2)) || up.is_some_and(|u| within(u, at, 2)) {
            return rco;
        }
    }
    Rco::Gwd
}

/// `NailType.get(player, amount)`: the last type (from RUNE down) held
/// `amount` times.
fn nail_type<H: Host + ?Sized>(h: &mut H, p: &H::P, amount: i32) -> Result<Option<i32>> {
    for id in NAILS.iter().rev() {
        if h.amount(p, Held::Inventory, *id)? >= amount {
            return Ok(Some(*id));
        }
    }
    Ok(None)
}

/// The "repair" handler: false without All Fired Up's requirements.
pub fn repair_option<H: Host + ?Sized>(h: &mut H, p: &H::P) -> Result<bool> {
    if h.has_requirement(p, Quest::AllFiredUp)? {
        let at = h.location(p)?;
        repair(h, p, climbing_object(at))?;
        return Ok(true);
    }
    Ok(false)
}

fn repair<H: Host + ?Sized>(h: &mut H, p: &H::P, rco: Rco) -> Result<()> {
    if rco == Rco::Temple {
        let smithing = h.static_level(p, SMITHING)? >= 70;
        let construction = h.static_level(p, CONSTRUCTION)? >= 59;
        if !construction && !smithing {
            return send_dialogue(
                h,
                p,
                "You need level 70 smithing or 59 construction for this.",
            );
        }
        let hammer = h.amount(p, Held::Inventory, HAMMER)? >= 1;
        let smithing_items = hammer && h.amount(p, Held::Inventory, IRON_BAR)? >= 2;
        let construction_items = hammer && h.amount(p, Held::Inventory, PLANK)? >= 2;
        if smithing && smithing_items && h.remove(p, IRON_BAR, 2)? {
            return h.set_varbit(p, rco.varbit(), 1, true);
        }
        if construction
            && construction_items
            && let Some(nails) = nail_type(h, p, 4)?
            && h.remove(p, PLANK, 2)?
            && h.remove(p, nails, 4)?
        {
            return h.set_varbit(p, rco.varbit(), 1, true);
        }
        let mut msg = String::from("You need ");
        if smithing {
            msg += "a hammer and 2 iron bars";
        }
        if smithing && construction {
            msg += " or ";
        }
        msg += if construction {
            "a hammer, 2 planks and 4 nails for this."
        } else {
            " for this."
        };
        return send_dialogue(h, p, &msg);
    }
    let (skill, level) = rco.level_requirement();
    if h.static_level(p, skill)? < level {
        return send_dialogue(
            h,
            p,
            &format!(
                "You need level {level} {} for this.",
                SKILL_NAME[skill as usize]
            ),
        );
    }
    let (id, amount, needle) = match rco {
        Rco::DeathPlateau => (PLANK, 2, false),
        Rco::Burthorpe => (IRON_BAR, 2, false),
        Rco::Gwd => (JUTE_FIBRE, 3, true),
        Rco::Temple => return Ok(()),
    };
    if needle {
        if h.amount(p, Held::Inventory, NEEDLE)? < 1 || !h.remove(p, id, amount)? {
            let name = h.item_name(id)?.to_lowercase();
            return send_dialogue(
                h,
                p,
                &format!("You need a needle and {amount} {name}s for this."),
            );
        }
    } else if h.amount(p, Held::Inventory, HAMMER)? >= 1
        && h.amount(p, Held::Inventory, id)? >= amount
    {
        let nails = nail_type(h, p, 4)?;
        if rco == Rco::DeathPlateau {
            match nails {
                None => return send_dialogue(h, p, "You need 4 nails for this."),
                Some(nails) => {
                    h.remove(p, nails, 4)?;
                }
            }
        }
        h.remove(p, id, amount)?;
    } else {
        let name = h.item_name(id)?.to_lowercase();
        return send_dialogue(
            h,
            p,
            &format!("You need a hammer and {amount} {name}s for this."),
        );
    }
    h.set_varbit(p, rco.varbit(), 1, true)
}

/// The "climb" handler on the rock at `at`.
pub fn climb_option<H: Host + ?Sized>(h: &mut H, p: &H::P, at: Loc) -> Result<bool> {
    let me = h.location(p)?;
    let rco = climbing_object(me);
    let (up, down) = rco.destinations();
    // getOtherLocation: up from the down tile, else down.
    let other = if Some(me) == down { up } else { down };
    // getAnimation: 1148 towards the down tile, else 740.
    let anim = if other == down { 1148 } else { 740 };
    let direction = if rco == Rco::Burthorpe {
        "EAST"
    } else {
        "WEST"
    };
    let destination = other.ok_or(Error::Null)?;
    h.force_movement(p, at, destination, anim, anim, direction, 20)?;
    h.force_end_animation(p, -1)?;
    Ok(true)
}

/// `AFURepairClimbHandler.isRepaired(player, beacon)`.
pub fn is_repaired<H: Host + ?Sized>(h: &mut H, p: &H::P, beacon: Beacon) -> Result<bool> {
    let rco = match beacon {
        DEATH_PLATEAU => Rco::DeathPlateau,
        BURTHORPE => Rco::Burthorpe,
        GWD => Rco::Gwd,
        TEMPLE => Rco::Temple,
        _ => return Ok(true),
    };
    Ok(h.varbit(p, rco.varbit())? == 1)
}

// ------------------------------------------------------ BeaconTenderDialogue

/// A BeaconTenderDialogue instance's fields.
#[derive(Clone, Debug, Default)]
pub struct Tender {
    pub stage: i32,
    pub index: i32,
    /// The NPC the plugin talks as (`npc`).
    pub npc: i32,
}

/// `getIndexOf(id)`.
fn index_of(id: i32) -> i32 {
    if id == 8065 {
        return 0;
    }
    if id == 8066 {
        return 1;
    }
    TENDER_IDS
        .iter()
        .position(|t| *t == id)
        .map_or(-1, |i| i as i32 + 2)
}

/// `BeaconTenderDialogue.open(npc)`.
pub fn tender_open<H: Host + ?Sized>(
    h: &mut H,
    p: &H::P,
    d: &mut Tender,
    npc: i32,
) -> Result<bool> {
    h.shown_npc(p, npc)?;
    d.npc = npc;
    d.index = index_of(npc);
    let talk = |h: &mut H, lines: &[&str]| {
        h.entity_dialogue(p, Speaker::Npc(npc), Some(Expr::of_npc(npc)), lines)
    };
    if d.index == GWD.ordinal() as i32 && h.level(p, SUMMONING)? < 81 {
        talk(
            h,
            &[
                "Awwf uurrrhur",
                "(You need 81 Summoning to communicate with Nanuq.)",
            ],
        )?;
        d.stage = 1000;
        return Ok(true);
    }
    if d.index == MONASTERY.ordinal() as i32 && h.level(p, PRAYER)? < 53 {
        talk(
            h,
            &[
                "I will aid you when your devotion is",
                "strong enough.",
                "(You need 53 Prayer for him to assist you.)",
            ],
        )?;
        d.stage = 1000;
        return Ok(true);
    }
    talk(h, &["Hello, adventurer."])?;
    Ok(true)
}

/// `BeaconTenderDialogue.handle(interfaceId, buttonId)`.
pub fn tender_handle<H: Host + ?Sized>(
    h: &mut H,
    p: &H::P,
    d: &mut Tender,
    button: i32,
) -> Result<bool> {
    let beacon = usize::try_from(d.index)
        .ok()
        .filter(|i| *i < Beacon::COUNT)
        .map(Beacon)
        .ok_or(Error::Index)?;
    let logs = get_logs(h, p, 5)?;
    let npc = d.npc;
    let npc_says = |h: &mut H, lines: &[&str]| {
        h.entity_dialogue(p, Speaker::Npc(npc), Some(Expr::of_npc(npc)), lines)
    };
    let player_says =
        |h: &mut H, lines: &[&str]| h.entity_dialogue(p, Speaker::Player, None, lines);
    match d.stage {
        0 => {
            player_says(h, &["Hello!"])?;
            d.stage += 1;
        }
        1 => {
            let backup = h.attribute_int(p, &backup_key(beacon))?.unwrap_or(0);
            if state(h, p, beacon)? == LIT && backup == 0 {
                h.options(
                    p,
                    "Select an Option",
                    &["Can you watch this beacon for me?", "Nevermind."],
                )?;
                d.stage = 10;
            } else {
                npc_says(h, &["Carry on, adventurer."])?;
                d.stage = 1000;
            }
        }
        10 => match button {
            1 => {
                player_says(h, &["Can you watch this beacon for me?"])?;
                d.stage += 1;
            }
            2 => {
                player_says(h, &["Nevermind."])?;
                d.stage = 1000;
            }
            _ => {}
        },
        11 => {
            npc_says(h, &["Certainly, adventurer. Do you have logs for me?"])?;
            d.stage += 1;
        }
        12 => {
            if logs != 0 {
                player_says(h, &["Yes, I do!"])?;
                d.stage += 1;
            } else {
                player_says(h, &["No, I don't."])?;
                d.stage = 1000;
            }
        }
        13 => {
            npc_says(h, &["Great, hand them over."])?;
            d.stage += 1;
        }
        14 => {
            player_says(h, &["Here you go!"])?;
            h.remove(p, logs, 5)?;
            h.set_attribute_int(p, &backup_key(beacon), logs)?;
            d.stage = 1000;
        }
        1000 => h.close(p)?,
        _ => {}
    }
    Ok(true)
}

// ---------------------------------------- KingRoaldDialogue and its files

/// A DialogueFile King Roald loads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum File {
    /// KingRoaldAFUMiniDialogue with its stage.
    Mini(i32),
    /// One of the quest files with its stage.
    Quest(QuestFile, i32),
}
impl File {
    pub fn class(self) -> &'static str {
        match self {
            Self::Mini(_) => "KingRoaldAFUMiniDialogue",
            Self::Quest(q, _) => q.class(),
        }
    }
    /// `getCurrentStage()`.
    pub fn stage(self) -> i32 {
        match self {
            Self::Mini(s) | Self::Quest(_, s) => s,
        }
    }
}

/// A KingRoaldDialogue instance's fields.
#[derive(Clone, Debug, Default)]
pub struct Roald {
    pub stage: i32,
    pub npc: i32,
    pub file: Option<File>,
    pub option_names: Vec<String>,
    pub option_files: Vec<QuestFile>,
}
impl Roald {
    /// What the interpreter's END_DIALOGUE check reads: the loaded file's
    /// stage when it is at END_DIALOGUE, else the plugin's.
    pub fn closing(&self) -> bool {
        self.file.is_some_and(|f| f.stage() == END_DIALOGUE) || self.stage == END_DIALOGUE
    }
}

fn load_file<H: Host + ?Sized>(h: &mut H, p: &H::P, d: &mut Roald, file: File) -> Result<()> {
    h.load_file(p, file.class())?;
    d.file = Some(file);
    d.stage = START_DIALOGUE;
    Ok(())
}

/// `KingRoaldDialogue.open(npc)`.
pub fn roald_open<H: Host + ?Sized>(h: &mut H, p: &H::P, d: &mut Roald, npc: i32) -> Result<bool> {
    d.npc = npc;
    let flag =
        |h: &mut H, key: &str| -> Result<bool> { Ok(h.attribute_bool(p, key)?.unwrap_or(false)) };
    if flag(h, "afu-mini:ring")? || flag(h, "afu-mini:gloves")? || flag(h, "afu-mini:adze")? {
        h.entity_dialogue(p, Speaker::Player, None, &["Your Majesty! I did it!"])?;
        load_file(h, p, d, File::Mini(START_DIALOGUE))?;
        return Ok(true);
    }
    if quest_complete(h, p, Quest::PriestInPeril)? {
        let started = h.quest_stage(p, Quest::AllFiredUp)? > 0;
        if !started || h.quest_stage(p, Quest::AllFiredUp)? == 90 {
            let stage = h.quest_stage(p, Quest::AllFiredUp)?;
            d.option_names.push("Talk about All Fired Up".into());
            d.option_files.push(QuestFile::AllFiredUp(stage));
        }
    } else {
        let stage = h.quest_stage(p, Quest::PriestInPeril)?;
        d.option_names.push("Talk about Priest in Peril".into());
        d.option_files.push(QuestFile::PriestInPeril(stage));
    }
    let arrav = h.quest_stage(p, Quest::ShieldOfArrav)?;
    if arrav > 0 && arrav < 100 {
        d.option_names.push("Talk about Shield of Arrav".into());
        d.option_files.push(QuestFile::Arrav);
    }
    // sendChoices().
    let sent = match d.option_names.len() {
        1 => {
            let file = d.option_files[0];
            load_file(h, p, d, File::Quest(file, START_DIALOGUE))?;
            false
        }
        0 => {
            d.stage = START_DIALOGUE;
            false
        }
        _ => {
            let names: Vec<&str> = d.option_names.iter().map(String::as_str).collect();
            h.options(p, "Select an Option", &names)?;
            d.stage = DIALOGUE_INITIAL_OPTIONS_HANDLE;
            true
        }
    };
    if !sent {
        h.entity_dialogue(p, Speaker::Player, None, &["Greetings, your Majesty."])?;
    }
    Ok(true)
}

/// `DialogueInterpreter.handle` for King Roald past its END_DIALOGUE check
/// ([`Roald::closing`]): the loaded file's handle, else the plugin's, with
/// `button` already one less than the interface's.
pub fn roald_handle<H: Host + ?Sized>(
    h: &mut H,
    p: &H::P,
    d: &mut Roald,
    button: i32,
) -> Result<Option<bool>> {
    if let Some(file) = d.file {
        match file {
            File::Mini(stage) => mini_handle(h, p, d, stage)?,
            File::Quest(QuestFile::PriestInPeril(q), stage) => {
                pip_handle(h, p, d, q, stage, button)?
            }
            File::Quest(QuestFile::Arrav, stage) => arrav_handle(h, p, d, stage)?,
            File::Quest(q, stage) => h.quest_file_handle(p, q, stage, button)?,
        }
        return Ok(None);
    }
    match d.stage {
        DIALOGUE_INITIAL_OPTIONS_HANDLE => {
            h.entity_dialogue(p, Speaker::Player, None, &["Greetings, your Majesty."])?;
            let index = usize::try_from(button - 1).map_err(|_| Error::Index)?;
            let file = *d.option_files.get(index).ok_or(Error::Index)?;
            load_file(h, p, d, File::Quest(file, START_DIALOGUE))?;
        }
        START_DIALOGUE => {
            h.entity_dialogue(
                p,
                Speaker::Npc(d.npc),
                Some(Expr::HalfGuilty),
                &["Do you have anything of importance to say?"],
            )?;
            d.stage = 1;
        }
        1 => {
            h.entity_dialogue(
                p,
                Speaker::Player,
                Some(Expr::HalfGuilty),
                &["...Not really."],
            )?;
            d.stage = 2;
        }
        2 => {
            h.entity_dialogue(
                p,
                Speaker::Npc(d.npc),
                Some(Expr::HalfGuilty),
                &[
                    "You will have to excuse me, then. I am very busy as I",
                    "have a kingdom to run!",
                ],
            )?;
            d.stage = END_DIALOGUE;
        }
        END_DIALOGUE => h.close(p)?,
        _ => {}
    }
    Ok(Some(true))
}

/// `KingRoaldAFUMiniDialogue.handle`.
fn mini_handle<H: Host + ?Sized>(h: &mut H, p: &H::P, d: &mut Roald, stage: i32) -> Result<()> {
    let npc = d.npc;
    let flag =
        |h: &mut H, key: &str| -> Result<bool> { Ok(h.attribute_bool(p, key)?.unwrap_or(false)) };
    let mut next = stage;
    match stage {
        START_DIALOGUE => {
            h.entity_dialogue(
                p,
                Speaker::Npc(npc),
                Some(Expr::of_npc(npc)),
                &["Did what?"],
            )?;
            next += 1;
        }
        1 => {
            if flag(h, "afu-mini:adze")? {
                h.entity_dialogue(p, Speaker::Player, None, &["I lit all 14 beacons at once!"])?;
            } else if flag(h, "afu-mini:gloves")? {
                h.entity_dialogue(p, Speaker::Player, None, &["I lit 10 beacons at once!"])?;
            } else if flag(h, "afu-mini:ring")? {
                h.entity_dialogue(p, Speaker::Player, None, &["I lit 6 beacons at once!"])?;
            }
            next += 1;
        }
        2 => {
            h.entity_dialogue(
                p,
                Speaker::Npc(npc),
                Some(Expr::of_npc(npc)),
                &["Oh, wonderful! Here is your reward then."],
            )?;
            for (key, item) in [
                ("afu-mini:adze", INFERNO_ADZE),
                ("afu-mini:gloves", FLAME_GLOVES),
                ("afu-mini:ring", RING_OF_FIRE),
            ] {
                if flag(h, key)? && h.add(p, item, 1)? {
                    h.remove_attribute(p, key)?;
                }
            }
            next = END_DIALOGUE;
        }
        END_DIALOGUE => h.close(p)?,
        _ => {}
    }
    if let Some(File::Mini(s)) = &mut d.file {
        *s = next;
    }
    Ok(())
}

/// `KingRoaldPIPDialogue(questStage).handle(componentID, buttonID)`
/// (content/region/misthalin/quest/priestinperil/KingRoaldPIPDialogue.kt):
/// Priest in Peril's talk with the king, by the stage read when the file
/// was offered: the quest offered and started (0), no news (up to 11), the
/// dog's death reported (12, stage 13), the king shouting (13), and the
/// short lines of 14 to 17; past 17 the file is abandoned. The file's
/// `npc(...)` is the king speaking with FRIENDLY (OLD_NORMAL past id 8591),
/// `player(...)` the player with no expression; each `.also { stage++ }`
/// moves the file's stage.
fn pip_handle<H: Host + ?Sized>(
    h: &mut H,
    p: &H::P,
    d: &mut Roald,
    quest_stage: i32,
    stage: i32,
    button: i32,
) -> Result<()> {
    let npc = d.npc;
    let mut next = stage;
    let king = |h: &mut H, lines: &[&str]| {
        h.entity_dialogue(p, Speaker::Npc(npc), Some(Expr::of_npc(npc)), lines)
    };
    let me = |h: &mut H, lines: &[&str]| h.entity_dialogue(p, Speaker::Player, None, lines);
    if stage == START_DIALOGUE {
        king(h, &["Well, hello there. What do you want?"])?;
        next += 1;
    } else if quest_stage == 0 {
        match stage {
            1 => {
                me(h, &["I am looking for a quest!"])?;
                next += 1;
            }
            2 => {
                king(
                    h,
                    &[
                        "A quest you say? Hmm, what an odd request to make",
                        "of the king. It's funny you should mention it though, as",
                        "there is something you can do for me.",
                    ],
                )?;
                next += 1;
            }
            3 => {
                king(
                    h,
                    &[
                        "Are you aware of the temple east of here? It stands on",
                        "the river Salve and guards the entrance to the lands of",
                        "Morytania?",
                    ],
                )?;
                next += 1;
            }
            4 => {
                me(h, &["No, I don't think I know it..."])?;
                next += 1;
            }
            5 => {
                king(
                    h,
                    &[
                        "Hmm, how strange that you don't. Well anyway, it has",
                        "been some days since last I heard from Drezel, the",
                        "priest who lives there.",
                    ],
                )?;
                next += 1;
            }
            6 => {
                king(
                    h,
                    &[
                        "Be a sport and go make sure that nothing untoward",
                        "has happened to the silly old codger for me, would you?",
                    ],
                )?;
                next += 1;
            }
            7 => {
                h.options(p, "Select an Option", &["Sure.", "No, that sounds boring."])?;
                next += 1;
            }
            8 => match button {
                1 => {
                    me(h, &["Sure. I don't have anything better to do right now."])?;
                    // Quest.start: setStage(10), then the tab.
                    h.set_quest_stage(p, Quest::PriestInPeril, 10)?;
                    h.sync_quest_tab(p)?;
                    next += 1;
                }
                2 => {
                    king(
                        h,
                        &[
                            "Yes, I dare say it does. I wouldn't even have",
                            "mentioned it had you not seemed to be looking for",
                            "something to do anyway.",
                        ],
                    )?;
                    next = END_DIALOGUE;
                }
                _ => {}
            },
            9 => {
                king(
                    h,
                    &[
                        "Many thanks adventurer! I would have sent one of my",
                        "squires but they wanted payment for it!",
                    ],
                )?;
                next = END_DIALOGUE;
            }
            _ => {}
        }
    } else if quest_stage <= 11 {
        match stage {
            1 => {
                king(h, &["You have news of Drezel for me?"])?;
                next += 1;
            }
            2 => {
                me(h, &["No, not yet."])?;
                next += 1;
            }
            3 => {
                king(h, &["I would wish you would go check on my dear friend."])?;
                next = END_DIALOGUE;
            }
            _ => {}
        }
    } else if quest_stage == 12 {
        match stage {
            1 => {
                king(h, &["You have news of Drezel for me?"])?;
                next += 1;
            }
            2 => {
                me(
                    h,
                    &[
                        "Yeah, I spoke to the guys at the temple and they said",
                        "they were being bothered by that dog in the crypt, so I",
                        "went and killed it for them. No problem.",
                    ],
                )?;
                next += 1;
            }
            3 => {
                king(h, &["YOU DID WHAT???"])?;
                next += 1;
            }
            4 => {
                king(
                    h,
                    &[
                        "Are you mentally deficient??? That guard dog was",
                        "protecting the route to Morytania! Without it we could",
                        "be in severe peril of attack!",
                    ],
                )?;
                next += 1;
            }
            5 => {
                me(h, &["Did I make a mistake?"])?;
                next += 1;
            }
            6 => {
                king(
                    h,
                    &[
                        "YES YOU DID!!!!! You need to get there right now",
                        "and find out what is happening! Before it is too late for",
                        "us all!",
                    ],
                )?;
                next += 1;
            }
            7 => {
                me(h, &["B-but Drezel TOLD me to...!"])?;
                next += 1;
            }
            8 => {
                king(
                    h,
                    &[
                        "No, you absolute cretin! Obviously some fiend has done",
                        "something to Drezel and tricked your feeble intellect",
                        "into helping them kill that guard dog!",
                    ],
                )?;
                next += 1;
            }
            9 => {
                king(
                    h,
                    &[
                        "You get back there and do whatever is necessary to",
                        "safeguard my kingdom from attack, or I will see you",
                        "beheaded for high treason!",
                    ],
                )?;
                next += 1;
            }
            10 => {
                me(h, &["Y-yes your Highness."])?;
                h.set_quest_stage(p, Quest::PriestInPeril, 13)?;
                next = END_DIALOGUE;
            }
            _ => {}
        }
    } else if quest_stage == 13 {
        match stage {
            1 => {
                king(
                    h,
                    &[
                        "AND MORE IMPORTANTLY, WHY HAVEN'T",
                        "YOU ENSURED THE BORDER TO",
                        "MORYTANIA IS SECURE YET?",
                    ],
                )?;
                next += 1;
            }
            2 => {
                me(
                    h,
                    &[
                        "Okay, okay, I'm going, I'm going.... There's no need to",
                        "shout...",
                    ],
                )?;
                next += 1;
            }
            3 => {
                king(h, &["NO NEED TO SHOUT?!"])?;
                next += 1;
            }
            4 => {
                king(
                    h,
                    &[
                        "Listen, and listen well, and see if your puny mind can",
                        "comprehend this; if the border is not protected, then we",
                        "are at the mercy of the evil beings",
                    ],
                )?;
                next += 1;
            }
            5 => {
                king(
                    h,
                    &[
                        "that live in Morytania. Given the most of the",
                        "inhabitants consider humans to be nothing more than",
                        "over talkative snack foods, I would",
                    ],
                )?;
                next += 1;
            }
            6 => {
                king(
                    h,
                    &[
                        "say that me shouting at you for your incompetence is",
                        "the LEAST of your worries right now, NOW GO!",
                    ],
                )?;
                next = END_DIALOGUE;
            }
            _ => {}
        }
    } else if quest_stage == 14 {
        if stage == 1 {
            me(h, &["I'm looking for a key to unlock Drezel!"])?;
            next = END_DIALOGUE;
        }
    } else if matches!(quest_stage, 15..=17) {
        if stage == 1 {
            me(h, &["I'm helping Drezel!"])?;
            next = END_DIALOGUE;
        }
    } else {
        // abandonFile(): the plugin's file cleared, then player("Huh. Nevermind.").
        d.file = None;
        me(h, &["Huh. Nevermind."])?;
        return Ok(());
    }
    if let Some(File::Quest(QuestFile::PriestInPeril(_), s)) = &mut d.file {
        *s = next;
    }
    Ok(())
}

/// Shield of Arrav's items King Roald's file reads (ShieldofArrav's
/// statics: the shield halves, the half certificates of two, and the file's
/// own `CERTIFICATE`), and the reward.
pub const PHOENIX_SHIELD: i32 = 763;
pub const BLACKARM_SHIELD: i32 = 765;
pub const PHOENIX_CERTIFICATE: i32 = 11173;
pub const BLACKARM_CERTIFICATE: i32 = 11174;
pub const HALF_CERTIFICATES: i32 = 2;
pub const CERTIFICATE: i32 = 769;
pub const COINS: i32 = 995;
pub const REWARD: i32 = 600;

/// `KingRoaldArravDialogue().handle(componentID, buttonID)`
/// (content/region/misthalin/varrock/quest/shieldofarrav/KingRoaldArravDialogue.kt):
/// a shield half held (sent to the curator), a half certificate pair held
/// (only half the reward), or the whole certificate (handed over for 600
/// coins, dropped when the inventory is full, and the quest finished);
/// with none, the file is abandoned. `npc(...)` is the king with FRIENDLY
/// (OLD_NORMAL past id 8591), `player(...)` the player with no expression.
fn arrav_handle<H: Host + ?Sized>(h: &mut H, p: &H::P, d: &mut Roald, stage: i32) -> Result<()> {
    let npc = d.npc;
    let mut next = stage;
    let king = |h: &mut H, lines: &[&str]| {
        h.entity_dialogue(p, Speaker::Npc(npc), Some(Expr::of_npc(npc)), lines)
    };
    let me = |h: &mut H, lines: &[&str]| h.entity_dialogue(p, Speaker::Player, None, lines);
    let holds = |h: &mut H, id: i32, n: i32| -> Result<bool> {
        Ok(h.amount(p, Held::Inventory, id)? >= n)
    };
    if holds(h, PHOENIX_SHIELD, 1)? || holds(h, BLACKARM_SHIELD, 1)? {
        match stage {
            START_DIALOGUE => {
                me(
                    h,
                    &[
                        "Your majesty, I have recovered the Shield of Arrav; I",
                        "would like to claim the reward.",
                    ],
                )?;
                next += 1;
            }
            1 => {
                king(
                    h,
                    &[
                        "The Shield of Arrav, eh? Yes, I do recall my father,",
                        "King Roald, put a reward out for that.",
                    ],
                )?;
                next += 1;
            }
            2 => {
                king(h, &["Very well."])?;
                next += 1;
            }
            3 => {
                king(
                    h,
                    &[
                        "If you get the authenticity of the shield verified by the",
                        "curator at the museum and then return here with",
                        "authentication, I will grant your reward.",
                    ],
                )?;
                next = END_DIALOGUE;
            }
            END_DIALOGUE => h.close(p)?,
            _ => {}
        }
    } else if holds(h, BLACKARM_CERTIFICATE, HALF_CERTIFICATES)?
        || holds(h, PHOENIX_CERTIFICATE, HALF_CERTIFICATES)?
    {
        match stage {
            START_DIALOGUE => {
                me(
                    h,
                    &[
                        "Your majesty, I have come to claim the reward for the",
                        "return of the Shield of Arrav.",
                    ],
                )?;
                next += 1;
            }
            1 => {
                let id = if holds(h, BLACKARM_CERTIFICATE, HALF_CERTIFICATES)? {
                    BLACKARM_CERTIFICATE
                } else {
                    PHOENIX_CERTIFICATE
                };
                h.item_message(p, id, &["You show the certificate to the king."])?;
                next += 1;
            }
            2 => {
                king(
                    h,
                    &[
                        "I'm  afraid that's only half the reward certificate. You'll",
                        "have to get the other half and join them together if you",
                        "want to cliam the reward.",
                    ],
                )?;
                next = END_DIALOGUE;
            }
            END_DIALOGUE => h.close(p)?,
            _ => {}
        }
    } else if holds(h, CERTIFICATE, 1)? {
        match stage {
            START_DIALOGUE => {
                me(
                    h,
                    &[
                        "Your majesty, I have come to claim the reward for the",
                        "return of the Shield of Arrav.",
                    ],
                )?;
                next += 1;
            }
            1 => {
                h.item_message(p, CERTIFICATE, &["You show the certificate to the king."])?;
                next += 1;
            }
            2 => {
                king(
                    h,
                    &[
                        "My goodness! This claim is for the reward offered by",
                        "my father many years ago!",
                    ],
                )?;
                next += 1;
            }
            3 => {
                king(
                    h,
                    &[
                        "I never thought I would live to see the day when",
                        "someone came forward to claim this reward!",
                    ],
                )?;
                next += 1;
            }
            4 => {
                king(
                    h,
                    &[
                        "I heard that you found half the shield, so I will give",
                        "you half of the bounty. That comes to exactly 600 gp!",
                    ],
                )?;
                next += 1;
            }
            5 => {
                h.item_message(
                    p,
                    CERTIFICATE,
                    &["You hand over a certificate. The king gives you 600 gp."],
                )?;
                if h.remove(p, CERTIFICATE, 1)? {
                    if !h.add(p, COINS, REWARD)? {
                        h.ground_create(p, COINS, REWARD)?;
                    }
                    h.quest_finish(p, Quest::ShieldOfArrav)?;
                    next = END_DIALOGUE;
                }
            }
            _ => {}
        }
    } else {
        // abandonFile(): the plugin's file cleared, then player("Huh. Nevermind.").
        d.file = None;
        me(h, &["Huh. Nevermind."])?;
        return Ok(());
    }
    if let Some(File::Quest(QuestFile::Arrav, s)) = &mut d.file {
        *s = next;
    }
    Ok(())
}

/// Text helper for hosts: the dialogue kit's text of a line.
pub fn line(text_: &str) -> crate::world::dialogue::Text {
    text(text_)
}
