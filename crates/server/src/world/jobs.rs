//! The jobs system (`content/global/activity/jobs`): JobManager (its login
//! listener with the BoneBuried and NPCKilled hooks, its PersistPlayer save
//! and parse, `generate`, `getAssignmentMessage`, `turnInItems`,
//! `rewardPlayer` and the daily limit kept in the ServerStore archive
//! "daily-jobs-tracking"), the employers' "work-for" option
//! (WorkForInteractionListener), the task list's "read"
//! (TaskListReadListener), the two dialogue files (StartJobDialogueFile,
//! CheckJobDialogueFile) and the job tables (ProductionJobs, CombatJobs,
//! BoneBuryingJobs, Employers, JobType).
//!
//! A JobManager is a [`Manager`]. `JobManager.getInstance(player)` answers
//! the manager the login listener stored as the "job-manager" attribute, or
//! a new one that nothing keeps: [`Inst`] is either, and the calls made on
//! `this` and on `getInstance` inside `generate` stay apart as in the
//! original.
//!
//! Corpus: `fixtures/jobs` (`cargo xtask jobs-oracle`).

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// A NullPointerException.
    Null,
    /// A ClassCastException.
    Cast,
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

pub const MANAGER_CLASS: &str = "content.global.activity.jobs.JobManager";
pub const WORK_FOR_CLASS: &str = "content.global.activity.jobs.WorkForInteractionListener";
pub const TASK_LIST_CLASS: &str = "content.global.activity.jobs.TaskListReadListener";
pub const START_CLASS: &str = "StartJobDialogueFile";
pub const CHECK_CLASS: &str = "CheckJobDialogueFile";
pub const WORK_FOR_LAMBDA: &str =
    "content.global.activity.jobs.WorkForInteractionListener$defineListeners$2";
pub const READ_LAMBDA: &str = "content.global.activity.jobs.TaskListReadListener$defineListeners$1";

/// `Items.TASK_LIST_13464`.
pub const TASK_LIST: i32 = 13464;
pub const COINS: i32 = 995;
/// The ServerStore archive of the jobs taken today, by lower-case name.
pub const STORE: &str = "daily-jobs-tracking";
/// The attribute the login listener stores the manager under.
pub const ATTR_MANAGER: &str = "job-manager";
pub const START_DIALOGUE: i32 = 0;
pub const END_DIALOGUE: i32 = 1_000_000;

/// `JobType` (its ordinal is saved).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JobType {
    Production,
    Combat,
    BoneBurying,
}
impl JobType {
    pub const ALL: [JobType; 3] = [Self::Production, Self::Combat, Self::BoneBurying];
    pub fn ordinal(self) -> i32 {
        self as i32
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Production => "PRODUCTION",
            Self::Combat => "COMBAT",
            Self::BoneBurying => "BONE_BURYING",
        }
    }
}

/// `Employers`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Employer {
    WoodcuttingTutor,
    MagicTutor,
    MeleeTutor,
    RangedTutor,
    CookingTutor,
    CraftingTutor,
    FishingTutor,
    MiningTutor,
    SmeltingTutor,
    PrayerTutor,
    Hans,
    GillieGroats,
    Aggie,
}
impl Employer {
    pub const ALL: [Employer; 13] = [
        Self::WoodcuttingTutor,
        Self::MagicTutor,
        Self::MeleeTutor,
        Self::RangedTutor,
        Self::CookingTutor,
        Self::CraftingTutor,
        Self::FishingTutor,
        Self::MiningTutor,
        Self::SmeltingTutor,
        Self::PrayerTutor,
        Self::Hans,
        Self::GillieGroats,
        Self::Aggie,
    ];
    pub fn npc_id(self) -> i32 {
        match self {
            Self::WoodcuttingTutor => 4906,
            Self::MagicTutor => 4707,
            Self::MeleeTutor => 705,
            Self::RangedTutor => 1861,
            Self::CookingTutor => 4899,
            Self::CraftingTutor => 4900,
            Self::FishingTutor => 4901,
            Self::MiningTutor => 4902,
            Self::SmeltingTutor => 4904,
            Self::PrayerTutor => 4903,
            Self::Hans => 0,
            Self::GillieGroats => 3807,
            Self::Aggie => 922,
        }
    }
}

/// The ids WorkForInteractionListener's "work-for" is registered on
/// (`Employers.values().map { it.npcId }`).
pub fn employer_ids() -> Vec<i32> {
    Employer::ALL.iter().map(|e| e.npc_id()).collect()
}

/// A `ProductionJobs` entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Production {
    pub name: &'static str,
    pub lower: i32,
    pub upper: i32,
    pub level: i32,
    pub item: i32,
    pub skill: i32,
    pub employer: Employer,
}

/// A `BoneBuryingJobs.BuryArea`: its borders (south-west and north-east
/// corners, plane 0) and title.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BuryArea {
    pub borders: [i32; 4],
    pub title: &'static str,
}
pub const DRAYNOR_WHEAT_FIELD: BuryArea = BuryArea {
    borders: [3107, 3265, 3132, 3293],
    title: "wheat field east of Draynor Village",
};
pub const LUMBRIDGE_GRAVEYARD: BuryArea = BuryArea {
    borders: [3238, 3191, 3252, 3204],
    title: "Lumbridge Graveyard",
};
/// `BoneBuryingJobs.Bones.BONES`.
pub const BONES: [i32; 2] = [526, 2530];
/// `BoneBuryingJobs.values()`: the name and the area (bones, employer and
/// the bounds are the same for both).
pub const BONE_BURYING: [(&str, BuryArea); 2] = [
    ("BURY_DRAYNOR", DRAYNOR_WHEAT_FIELD),
    ("BURY_LUMBRIDGE_GRAVEYARD", LUMBRIDGE_GRAVEYARD),
];
pub const BONE_LOWER: i32 = 22;
pub const BONE_UPPER: i32 = 26;
pub const COMBAT_LOWER: i32 = 22;
pub const COMBAT_UPPER: i32 = 28;

/// `CombatJobs.values()`: the name, the monsters and the employer.
pub const COMBAT: [(&str, &[i32], Employer); 5] = [
    ("CHICKENS", &CHICKENS, Employer::RangedTutor),
    ("COWS", &COWS, Employer::MagicTutor),
    ("GIANT_SPIDERS", &GIANT_SPIDERS, Employer::MagicTutor),
    ("SCORPIONS", &SCORPIONS, Employer::MeleeTutor),
    ("GOBLINS", &GOBLINS, Employer::MeleeTutor),
];

/// A job: its enum and its index in that enum's `values()`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Job {
    Production(usize),
    Combat(usize),
    BoneBurying(usize),
}
impl Job {
    pub fn job_type(self) -> JobType {
        match self {
            Self::Production(_) => JobType::Production,
            Self::Combat(_) => JobType::Combat,
            Self::BoneBurying(_) => JobType::BoneBurying,
        }
    }
    pub fn index(self) -> usize {
        match self {
            Self::Production(i) | Self::Combat(i) | Self::BoneBurying(i) => i,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Production(i) => PRODUCTION[i].name,
            Self::Combat(i) => COMBAT[i].0,
            Self::BoneBurying(i) => BONE_BURYING[i].0,
        }
    }
    pub fn employer(self) -> Employer {
        match self {
            Self::Production(i) => PRODUCTION[i].employer,
            Self::Combat(i) => COMBAT[i].2,
            Self::BoneBurying(_) => Employer::PrayerTutor,
        }
    }
    pub fn lower(self) -> i32 {
        match self {
            Self::Production(i) => PRODUCTION[i].lower,
            Self::Combat(_) => COMBAT_LOWER,
            Self::BoneBurying(_) => BONE_LOWER,
        }
    }
    pub fn upper(self) -> i32 {
        match self {
            Self::Production(i) => PRODUCTION[i].upper,
            Self::Combat(_) => COMBAT_UPPER,
            Self::BoneBurying(_) => BONE_UPPER,
        }
    }
    /// The job named as the save names it (`JobType` ordinal, index), or
    /// none (`values().getOrNull`).
    pub fn of(job_type: i32, id: i32) -> Option<Job> {
        let id = usize::try_from(id).ok()?;
        match job_type {
            0 => (id < PRODUCTION.len()).then_some(Self::Production(id)),
            1 => (id < COMBAT.len()).then_some(Self::Combat(id)),
            2 => (id < BONE_BURYING.len()).then_some(Self::BoneBurying(id)),
            _ => None,
        }
    }
}

/// The JobManager's fields (`jobAmount` and `jobOriginalAmount` start at 0).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Manager {
    pub job: Option<Job>,
    pub amount: i32,
    pub original: i32,
}

/// A facial expression the classes name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Expr {
    Asking,
    Happy,
    HalfAsking,
    HalfGuilty,
}
impl Expr {
    pub fn name(self) -> &'static str {
        match self {
            Self::Asking => "ASKING",
            Self::Happy => "HAPPY",
            Self::HalfAsking => "HALF_ASKING",
            Self::HalfGuilty => "HALF_GUILTY",
        }
    }
}

/// A `Topic` (or an `IfTopic`, with its showCondition) to an int stage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Topic {
    pub expr: Expr,
    pub text: &'static str,
    pub to_stage: i32,
    pub skip_player: bool,
    pub show: Option<bool>,
}
impl Topic {
    /// `Topic(text, toStage, skipPlayer)`: ASKING.
    fn plain(text: &'static str, to_stage: i32, skip_player: bool) -> Self {
        Self {
            expr: Expr::Asking,
            text,
            to_stage,
            skip_player,
            show: None,
        }
    }
    fn with(expr: Expr, text: &'static str, to_stage: i32) -> Self {
        Self {
            expr,
            text,
            to_stage,
            skip_player: false,
            show: None,
        }
    }
}

/// The dialogue file `openDialogue` opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileKind {
    Start,
    Check,
}
impl FileKind {
    pub fn class(self) -> &'static str {
        match self {
            Self::Start => START_CLASS,
            Self::Check => CHECK_CLASS,
        }
    }
}

/// What the classes call outside themselves, in the original's order.
pub trait Host {
    type P;
    /// An NPC node (the employer clicked, the file's NPC).
    type N;
    fn artificial(&mut self, p: &Self::P) -> Result<bool>;
    /// The "job-manager" attribute's manager, if the login listener stored
    /// one.
    fn stored_manager(&mut self, p: &Self::P) -> Result<Option<Manager>>;
    /// Writes the stored manager's fields.
    fn put_manager(&mut self, p: &Self::P, m: Manager) -> Result<()>;
    /// `setAttribute(player, "job-manager", JobManager(player))`.
    fn store_new_manager(&mut self, p: &Self::P) -> Result<()>;
    /// `player.hook(Event.BoneBuried, ...)` and `player.hook(Event.NPCKilled,
    /// ...)`.
    fn hook_bone_buried(&mut self, p: &Self::P) -> Result<()>;
    fn hook_npc_killed(&mut self, p: &Self::P) -> Result<()>;
    fn username(&mut self, p: &Self::P) -> Result<String>;
    /// `getStatLevel(player, skill)`.
    fn stat_level(&mut self, p: &Self::P, skill: i32) -> Result<i32>;
    /// `getStoreFile().getInt(key)` (0 when absent or not a number).
    fn store_int(&mut self, key: &str) -> Result<i32>;
    /// `getStoreFile()[key] = value`.
    fn store_put(&mut self, key: &str, value: i32) -> Result<()>;
    /// Kotlin's `Random.Default.nextInt(bound)` (`List.randomOrNull()`).
    fn kotlin_random(&mut self, bound: i32) -> Result<i32>;
    /// `RandomFunction.random(max)`.
    fn random(&mut self, max: i32) -> Result<i32>;
    fn npc_id(&mut self, npc: &Self::N) -> Result<i32>;
    /// `player.dispatch(JobAssignmentEvent(type, npc))`.
    fn dispatch_assignment(&mut self, p: &Self::P, job_type: JobType, npc: &Self::N) -> Result<()>;
    /// `Item(id).name`.
    fn item_name(&mut self, id: i32) -> Result<String>;
    /// `NPC(id).name`.
    fn npc_name(&mut self, id: i32) -> Result<String>;
    fn amount_in_inventory(&mut self, p: &Self::P, id: i32) -> Result<i32>;
    /// `removeItem(player, Item(id, amount))`.
    fn remove_item(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<bool>;
    /// `addItem(player, id)`.
    fn add_item(&mut self, p: &Self::P, id: i32) -> Result<bool>;
    fn add_item_or_drop(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<()>;
    /// `hasAnItem(player, id).exists()`.
    fn has_an_item(&mut self, p: &Self::P, id: i32) -> Result<bool>;
    /// `inBorders(player, ZoneBorders(...))` (plane 0).
    fn in_borders(&mut self, p: &Self::P, borders: [i32; 4]) -> Result<bool>;
    /// `setAttribute(player, key, value)` of an Int.
    fn set_attribute_int(&mut self, p: &Self::P, key: &str, value: i32) -> Result<()>;
    /// `getAttribute(player, key, default)` of an Int.
    fn attribute_int(&mut self, p: &Self::P, key: &str, default: i32) -> Result<i32>;
    /// `sendDialogue(player, message)`.
    fn send_dialogue(&mut self, p: &Self::P, message: &str) -> Result<()>;
    /// `sendItemDialogue(player, id, message)`.
    fn send_item_dialogue(&mut self, p: &Self::P, id: i32, message: &str) -> Result<()>;
    /// `sendNPCDialogue(player, npc, message)` (NEUTRAL).
    fn send_npc_dialogue(&mut self, p: &Self::P, npc: i32, message: &str) -> Result<()>;
    /// `openDialogue(player, file, npc)`.
    fn open_dialogue(&mut self, p: &Self::P, file: FileKind, npc: &Self::N) -> Result<()>;
    /// The open file's `npcl(msg)`.
    fn npcl(&mut self, p: &Self::P, message: &str) -> Result<()>;
    /// The open file's `playerl(expr, msg)` or `playerl(msg)`.
    fn playerl(&mut self, p: &Self::P, expr: Option<Expr>, message: &str) -> Result<()>;
    /// The open file's `dialogue(message)` (one line, unsplit).
    fn file_dialogue(&mut self, p: &Self::P, message: &str) -> Result<()>;
    /// The open file's `showTopics(topics)`: with exactly one shown topic
    /// the file goes to its stage (the stage answered) after its line.
    fn show_topics(&mut self, p: &Self::P, topics: &[Topic]) -> Result<Option<i32>>;
}

/// `JobManager.getInstance(player)`: the stored manager or a new one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Inst {
    Stored,
    Fresh(Manager),
}
impl Inst {
    pub fn get<H: Host + ?Sized>(&self, h: &mut H, p: &H::P) -> Result<Manager> {
        match self {
            Self::Stored => h
                .stored_manager(p)?
                .ok_or_else(|| Error::Binding("the stored job manager is gone".into())),
            Self::Fresh(m) => Ok(*m),
        }
    }
    pub fn put<H: Host + ?Sized>(&mut self, h: &mut H, p: &H::P, m: Manager) -> Result<()> {
        match self {
            Self::Stored => h.put_manager(p, m),
            Self::Fresh(own) => {
                *own = m;
                Ok(())
            }
        }
    }
}

/// `JobManager.getInstance(player)`.
pub fn get_instance<H: Host + ?Sized>(h: &mut H, p: &H::P) -> Result<Inst> {
    Ok(if h.stored_manager(p)?.is_some() {
        Inst::Stored
    } else {
        Inst::Fresh(Manager::default())
    })
}

/// `StringUtils.plusS`.
pub fn plus_s(word: &str) -> String {
    if word.ends_with('s') {
        word.to_owned()
    } else if let Some(stem) = word.strip_suffix('y') {
        format!("{stem}ies")
    } else {
        format!("{word}s")
    }
}

fn plural(name: &str, amount: i32) -> String {
    let lower = name.to_lowercase();
    if amount > 1 { plus_s(&lower) } else { lower }
}

fn has_job<H: Host + ?Sized>(h: &mut H, p: &H::P, this: &Inst) -> Result<bool> {
    Ok(this.get(h, p)?.job.is_some())
}

/// `hasReachedJobLimit()`.
pub fn has_reached_job_limit<H: Host + ?Sized>(h: &mut H, p: &H::P) -> Result<bool> {
    let key = h.username(p)?.to_lowercase();
    Ok(h.store_int(&key)? >= 3)
}

/// `generate(npc)` on `this`.
pub fn generate<H: Host + ?Sized>(h: &mut H, p: &H::P, this: &mut Inst, npc: &H::N) -> Result<()> {
    if h.artificial(p)? {
        return Ok(());
    }
    let mut instance = get_instance(h, p)?;
    let npc_id = h.npc_id(npc)?;
    let mut potential = Vec::new();
    for (i, job) in PRODUCTION.iter().enumerate() {
        // hasLevelRequirement: the player is not artificial here.
        if h.stat_level(p, job.skill)? >= job.level {
            potential.push(Job::Production(i));
        }
    }
    potential.extend((0..BONE_BURYING.len()).map(Job::BoneBurying));
    potential.extend((0..COMBAT.len()).map(Job::Combat));
    potential.retain(|job| job.employer().npc_id() == npc_id);
    if potential.is_empty() {
        return Ok(());
    }
    let draw = h.kotlin_random(potential.len() as i32)?;
    let job = *potential
        .get(usize::try_from(draw).map_err(|_| Error::Binding("a negative draw".into()))?)
        .ok_or_else(|| Error::Binding("a draw past the list".into()))?;
    let mut m = instance.get(h, p)?;
    m.job = Some(job);
    instance.put(h, p, m)?;
    // getAmount(): RandomFunction.random(lower, upper + 1).
    let (a, b) = (job.lower(), job.upper().wrapping_add(1));
    let n = b.wrapping_sub(a).wrapping_abs();
    let amount = a.min(b).wrapping_add(if n == 0 { 0 } else { h.random(n)? });
    let mut own = this.get(h, p)?;
    own.amount = amount;
    this.put(h, p, own)?;
    let mut own = this.get(h, p)?;
    own.original = instance.get(h, p)?.amount;
    this.put(h, p, own)?;
    h.dispatch_assignment(p, job.job_type(), npc)?;
    let key = h.username(p)?.to_lowercase();
    let count = h.store_int(&key)?;
    let key = h.username(p)?.to_lowercase();
    h.store_put(&key, count.wrapping_add(1))
}

/// `getAssignmentMessage()` on `this`.
pub fn assignment_message<H: Host + ?Sized>(
    h: &mut H,
    p: &H::P,
    this: &Inst,
) -> Result<Option<String>> {
    if h.artificial(p)? {
        return Ok(None);
    }
    let instance = get_instance(h, p)?;
    let Some(job) = instance.get(h, p)?.job else {
        return Ok(None);
    };
    let amount = this.get(h, p)?.amount;
    Ok(Some(match job {
        Job::Production(i) => {
            let name = h.item_name(PRODUCTION[i].item)?;
            format!(
                "Okay, your job is to bring me {amount} {}.",
                plural(&name, amount)
            )
        }
        Job::BoneBurying(i) => {
            let name = h.item_name(BONES[0])?;
            format!(
                "Okay, your job is to bury {amount} {} in the {}.",
                plural(&name, amount),
                BONE_BURYING[i].1.title
            )
        }
        Job::Combat(i) => {
            let name = h.npc_name(COMBAT[i].1[0])?;
            format!(
                "Okay, your job is to kill {amount} {}.",
                plural(&name, amount)
            )
        }
    }))
}

/// `turnInItems()`.
pub fn turn_in_items<H: Host + ?Sized>(h: &mut H, p: &H::P) -> Result<()> {
    if h.artificial(p)? {
        return Ok(());
    }
    let mut instance = get_instance(h, p)?;
    let Some(Job::Production(i)) = instance.get(h, p)?.job else {
        return Ok(());
    };
    let item = PRODUCTION[i].item;
    let held = h.amount_in_inventory(p, item)?;
    let amount = held.min(instance.get(h, p)?.amount);
    h.remove_item(p, item, amount)?;
    let mut m = instance.get(h, p)?;
    m.amount = m.amount.wrapping_sub(amount);
    instance.put(h, p, m)
}

/// `rewardPlayer()`.
pub fn reward_player<H: Host + ?Sized>(h: &mut H, p: &H::P) -> Result<()> {
    if h.artificial(p)? {
        return Ok(());
    }
    let mut instance = get_instance(h, p)?;
    let original = instance.get(h, p)?.original;
    h.add_item_or_drop(p, COINS, 250i32.wrapping_mul(original))?;
    instance.put(
        h,
        p,
        Manager {
            job: None,
            amount: -1,
            original: -1,
        },
    )
}

/// `login(player)`.
pub fn login<H: Host + ?Sized>(h: &mut H, p: &H::P) -> Result<()> {
    if h.artificial(p)? {
        return Ok(());
    }
    h.store_new_manager(p)?;
    h.hook_bone_buried(p)?;
    h.hook_npc_killed(p)
}

/// The BoneBuried hook's `process(entity, event)` for a player.
pub fn bone_buried<H: Host + ?Sized>(h: &mut H, p: &H::P, bone: i32) -> Result<()> {
    if h.artificial(p)? {
        return Ok(());
    }
    let mut instance = get_instance(h, p)?;
    let m = instance.get(h, p)?;
    let Some(job) = m.job else {
        return Ok(());
    };
    let Job::BoneBurying(i) = job else {
        return Ok(());
    };
    if m.amount == 0 {
        return Ok(());
    }
    if h.in_borders(p, BONE_BURYING[i].1.borders)? && BONES.contains(&bone) {
        let mut m = instance.get(h, p)?;
        m.amount = m.amount.wrapping_sub(1);
        instance.put(h, p, m)?;
    }
    Ok(())
}

/// The NPCKilled hook's `process(entity, event)` for a player.
pub fn npc_killed<H: Host + ?Sized>(h: &mut H, p: &H::P, npc: i32) -> Result<()> {
    if h.artificial(p)? {
        return Ok(());
    }
    let mut instance = get_instance(h, p)?;
    let m = instance.get(h, p)?;
    let Some(job) = m.job else {
        return Ok(());
    };
    let Job::Combat(i) = job else {
        return Ok(());
    };
    if m.amount == 0 {
        return Ok(());
    }
    if COMBAT[i].1.contains(&npc) {
        let mut m = instance.get(h, p)?;
        m.amount = m.amount.wrapping_sub(1);
        instance.put(h, p, m)?;
    }
    Ok(())
}

/// The four saved attributes `savePlayer` sets: the job's index in its
/// enum, its type's ordinal, the amount left and the amount asked.
pub fn save_values(m: &Manager) -> [(&'static str, i32); 4] {
    let (id, ty) = match m.job {
        Some(job) => (job.index() as i32, job.job_type().ordinal()),
        None => (-1, -1),
    };
    [
        ("/save:jobs:id", id),
        ("/save:jobs:type", ty),
        ("/save:jobs:amount", m.amount),
        ("/save:jobs:original_amount", m.original),
    ]
}

/// `savePlayer(player, save)`: sets the saved attributes (written to the
/// file by the next save: the attributes are saved before the content
/// hooks run).
pub fn save_player<H: Host + ?Sized>(h: &mut H, p: &H::P) -> Result<()> {
    let instance = get_instance(h, p)?;
    let m = instance.get(h, p)?;
    for (key, value) in save_values(&m) {
        h.set_attribute_int(p, key, value)?;
    }
    Ok(())
}

/// `parsePlayer(player, data)`.
pub fn parse_player<H: Host + ?Sized>(h: &mut H, p: &H::P) -> Result<()> {
    let mut instance = get_instance(h, p)?;
    let id = h.attribute_int(p, "jobs:id", -1)?;
    let ty = h.attribute_int(p, "jobs:type", -1)?;
    let mut m = instance.get(h, p)?;
    m.job = Job::of(ty, id);
    instance.put(h, p, m)?;
    let amount = h.attribute_int(p, "jobs:amount", -1)?;
    let mut m = instance.get(h, p)?;
    m.amount = amount;
    instance.put(h, p, m)?;
    let original = h.attribute_int(p, "jobs:original_amount", -1)?;
    let mut m = instance.get(h, p)?;
    m.original = original;
    instance.put(h, p, m)
}

/// WorkForInteractionListener's "work-for" handler.
pub fn work_for<H: Host + ?Sized>(h: &mut H, p: &H::P, npc: &H::N) -> Result<bool> {
    let instance = get_instance(h, p)?;
    let m = instance.get(h, p)?;
    let npc_id = h.npc_id(npc)?;
    if let Some(job) = m.job
        && job.employer().npc_id() == npc_id
    {
        if m.amount == 0 {
            reward_player(h, p)?;
            h.send_npc_dialogue(
                p,
                job.employer().npc_id(),
                "There you go, thanks for your help. You're quite a skilled worker!",
            )?;
        } else {
            h.open_dialogue(p, FileKind::Check, npc)?;
        }
        return Ok(true);
    }
    h.open_dialogue(p, FileKind::Start, npc)?;
    Ok(true)
}

/// TaskListReadListener's "read" handler.
pub fn read_task_list<H: Host + ?Sized>(h: &mut H, p: &H::P) -> Result<bool> {
    let instance = get_instance(h, p)?;
    let m = instance.get(h, p)?;
    let Some(job) = m.job else {
        h.send_dialogue(p, "I have not been assigned a job!")?;
        return Ok(false);
    };
    let amount = m.amount;
    if amount == 0 {
        let name = h.npc_name(job.employer().npc_id())?;
        h.send_dialogue(
            p,
            &format!("I have completed my job. I should return to {name} for my reward."),
        )?;
        return Ok(true);
    }
    match job {
        Job::Production(i) => {
            let item = PRODUCTION[i].item;
            let name = h.item_name(item)?;
            h.send_item_dialogue(
                p,
                item,
                &format!(
                    "My job is to gather {amount} more {}.",
                    plural(&name, amount)
                ),
            )?;
        }
        Job::BoneBurying(i) => {
            let name = h.item_name(BONES[0])?;
            h.send_item_dialogue(
                p,
                BONES[0],
                &format!(
                    "My job is to bury {amount} more {} in the {}.",
                    plural(&name, amount),
                    BONE_BURYING[i].1.title
                ),
            )?;
        }
        Job::Combat(i) => {
            let monster = COMBAT[i].1[0];
            let name = h.npc_name(monster)?;
            h.send_npc_dialogue(
                p,
                monster,
                &format!("My job is to kill {amount} more {}.", plural(&name, amount)),
            )?;
        }
    }
    Ok(true)
}

/// StartJobDialogueFile's stages.
pub mod start {
    pub const GET_TASK_LIST_1: i32 = 1;
    pub const GET_TASK_LIST_2: i32 = 2;
    pub const GET_TASK_LIST_YES: i32 = 3;
    pub const GET_JOB_1: i32 = 101;
    pub const GET_JOB_2: i32 = 102;
    pub const GET_JOB_3: i32 = 103;
    pub const GET_JOB_4: i32 = 104;
    pub const GET_JOB_5: i32 = 105;
    pub const GET_JOB_NONE: i32 = 201;
    pub const GET_JOB_EMPLOYED_1: i32 = 301;
    pub const GET_JOB_EMPLOYED_2: i32 = 302;
    pub const GET_JOB_LIMIT_REACHED: i32 = 401;
}

/// CheckJobDialogueFile's stages.
pub mod check {
    pub const TURN_IN_ITEMS_1: i32 = 1;
    pub const TURN_IN_ITEMS_2: i32 = 2;
    pub const TURN_IN_ITEMS_3: i32 = 3;
    pub const TURN_IN_ITEMS_4: i32 = 4;
    pub const TURN_IN_ITEMS_5: i32 = 5;
    pub const REMIND_JOB: i32 = 101;
    pub const GET_TASK_LIST: i32 = 201;
    pub const GET_NEW_JOB_1: i32 = 301;
    pub const GET_NEW_JOB_2: i32 = 302;
    pub const GET_NEW_JOB_3: i32 = 303;
    pub const GET_NEW_JOB_4: i32 = 304;
    pub const GET_NEW_JOB_5: i32 = 305;
    pub const GET_NEW_JOB_NONE: i32 = 306;
    pub const GET_NEW_JOB_REACHED_LIMIT: i32 = 307;
}

fn topics<H: Host + ?Sized>(h: &mut H, p: &H::P, stage: &mut i32, list: &[Topic]) -> Result<()> {
    if let Some(to) = h.show_topics(p, list)? {
        *stage = to;
    }
    Ok(())
}

/// "Let me see if I've got any work for you.": the limit, or a new job.
fn get_job<H: Host + ?Sized>(
    h: &mut H,
    p: &H::P,
    this: &mut Inst,
    npc: Option<&H::N>,
    stage: &mut i32,
    (job, none, limit): (i32, i32, i32),
) -> Result<()> {
    h.npcl(p, "Let me see if I've got any work for you.")?;
    if has_reached_job_limit(h, p)? {
        *stage = limit;
    } else {
        generate(h, p, this, npc.ok_or(Error::Null)?)?;
        *stage = if has_job(h, p, this)? { job } else { none };
    }
    Ok(())
}

fn assignment<H: Host + ?Sized>(h: &mut H, p: &H::P, this: &Inst) -> Result<()> {
    let message = assignment_message(h, p, this)?.ok_or(Error::Null)?;
    h.npcl(p, &message)
}

/// StartJobDialogueFile's `handle(componentID, buttonID)` at `stage`, with
/// the file's NPC.
pub fn start_handle<H: Host + ?Sized>(
    h: &mut H,
    p: &H::P,
    npc: Option<&H::N>,
    stage: &mut i32,
) -> Result<()> {
    use start::*;
    let mut this = get_instance(h, p)?;
    match *stage {
        START_DIALOGUE => {
            h.playerl(p, Some(Expr::Asking), "Do you have any jobs for me?")?;
            *stage = if h.has_an_item(p, TASK_LIST)? {
                if has_job(h, p, &this)? {
                    GET_JOB_EMPLOYED_1
                } else {
                    GET_JOB_1
                }
            } else {
                GET_TASK_LIST_1
            };
        }
        GET_TASK_LIST_1 => {
            h.npcl(
                p,
                "Well, first of all, I can see that you don't have a task list to remind you about your current job. Would you like a task list now?",
            )?;
            *stage = GET_TASK_LIST_2;
        }
        GET_TASK_LIST_2 => {
            let no = if has_job(h, p, &this)? {
                GET_JOB_EMPLOYED_1
            } else {
                GET_JOB_1
            };
            topics(
                h,
                p,
                stage,
                &[
                    Topic::plain("Yes, please.", GET_TASK_LIST_YES, false),
                    Topic::plain("No, thanks.", no, false),
                ],
            )?;
        }
        GET_TASK_LIST_YES => {
            if h.add_item(p, TASK_LIST)? {
                h.npcl(p, "Here you go then.")?;
                *stage = if has_job(h, p, &this)? {
                    GET_JOB_EMPLOYED_1
                } else {
                    GET_JOB_1
                };
            } else {
                h.file_dialogue(p, "You don't have enough space in your inventory.")?;
                *stage = END_DIALOGUE;
            }
        }
        GET_JOB_1 => get_job(
            h,
            p,
            &mut this,
            npc,
            stage,
            (GET_JOB_2, GET_JOB_NONE, GET_JOB_LIMIT_REACHED),
        )?,
        GET_JOB_2 => {
            assignment(h, p, &this)?;
            *stage = GET_JOB_3;
        }
        GET_JOB_3 => {
            h.playerl(p, None, "Okay, off I go!")?;
            *stage = GET_JOB_4;
        }
        GET_JOB_4 => {
            h.npcl(
                p,
                "There, I've updated your task list to show your new job. Best of luck!",
            )?;
            *stage = GET_JOB_5;
        }
        GET_JOB_5 => {
            h.playerl(p, None, "Thanks.")?;
            *stage = END_DIALOGUE;
        }
        GET_JOB_EMPLOYED_1 => {
            let m = this.get(h, p)?;
            let Some(job) = m.job else {
                return Ok(());
            };
            let employer = h.npc_name(job.employer().npc_id())?;
            let (amount, original) = (m.amount, m.original);
            if amount == 0 {
                h.npcl(
                    p,
                    &format!(
                        "Hang about. Aren't you working for {employer}? It looks like you've complete their job, return to them for your reward."
                    ),
                )?;
                *stage = END_DIALOGUE;
            } else {
                let message = match job {
                    Job::Production(i) => {
                        let name = h.item_name(PRODUCTION[i].item)?;
                        format!(
                            "Hang about. Aren't you working for {employer}? You were asked for {original} {} and still have {amount} more to go.",
                            plural(&name, original)
                        )
                    }
                    Job::BoneBurying(i) => {
                        let name = h.item_name(BONES[0])?;
                        format!(
                            "Hang about. Aren't you working for {employer}? You were asked to bury {original} {} in the {} and still have {amount} more to go.",
                            plural(&name, original),
                            BONE_BURYING[i].1.title
                        )
                    }
                    Job::Combat(i) => {
                        let name = h.npc_name(COMBAT[i].1[0])?;
                        format!(
                            "Hang about. Aren't you working for {employer}? You were asked to kill {original} {} and still have {amount} more to go.",
                            plural(&name, original)
                        )
                    }
                };
                h.npcl(p, &message)?;
                *stage = GET_JOB_EMPLOYED_2;
            }
        }
        GET_JOB_EMPLOYED_2 => topics(
            h,
            p,
            stage,
            &[
                Topic::plain(
                    "Oh yes. I better go and finish their job first.",
                    END_DIALOGUE,
                    false,
                ),
                Topic::plain("I'd like a new job instead, please.", GET_JOB_1, false),
            ],
        )?,
        GET_JOB_NONE => {
            h.npcl(
                p,
                "I'm sorry, I don't currently have any jobs that you're qualified for.",
            )?;
            *stage = END_DIALOGUE;
        }
        GET_JOB_LIMIT_REACHED => {
            h.npcl(p, "You've hit your limit for the day. Come back tomorrow!")?;
            *stage = END_DIALOGUE;
        }
        _ => {}
    }
    Ok(())
}

/// CheckJobDialogueFile's `handle(componentID, buttonID)` at `stage`, with
/// the file's NPC.
pub fn check_handle<H: Host + ?Sized>(
    h: &mut H,
    p: &H::P,
    npc: Option<&H::N>,
    stage: &mut i32,
) -> Result<()> {
    use check::*;
    let mut this = get_instance(h, p)?;
    let Some(job) = this.get(h, p)?.job else {
        return Ok(());
    };
    let original = this.get(h, p)?.original;
    match *stage {
        START_DIALOGUE => {
            let show = match job {
                Job::Production(i) => h.amount_in_inventory(p, PRODUCTION[i].item)? > 0,
                _ => false,
            };
            topics(
                h,
                p,
                stage,
                &[
                    Topic {
                        show: Some(show),
                        ..Topic::with(Expr::Happy, "I have the items you wanted.", TURN_IN_ITEMS_1)
                    },
                    Topic::with(
                        Expr::HalfAsking,
                        "Can you remind me what job you gave me?",
                        REMIND_JOB,
                    ),
                    Topic::with(
                        Expr::HalfAsking,
                        "Can I have a task list to remind me of my job?",
                        GET_TASK_LIST,
                    ),
                    Topic::with(
                        Expr::HalfGuilty,
                        "I'd like a new job please.",
                        GET_NEW_JOB_1,
                    ),
                ],
            )?;
        }
        TURN_IN_ITEMS_1 => {
            let Job::Production(i) = job else {
                return Err(Error::Cast);
            };
            let name = h.item_name(PRODUCTION[i].item)?;
            let amount = this.get(h, p)?.amount;
            h.npcl(
                p,
                &format!(
                    "Splendid! Now, I needed {original} {}.",
                    plural(&name, amount)
                ),
            )?;
            *stage = TURN_IN_ITEMS_2;
        }
        TURN_IN_ITEMS_2 => {
            let amount = this.get(h, p)?.amount;
            if amount == original {
                h.npcl(
                    p,
                    &format!("So far, you haven't brought me any, so I'm waiting for {amount}."),
                )?;
            } else {
                h.npcl(
                    p,
                    &format!(
                        "So far, you have brought me {}, so I'm waiting for {amount}.",
                        original.wrapping_sub(amount)
                    ),
                )?;
            }
            *stage = TURN_IN_ITEMS_3;
        }
        TURN_IN_ITEMS_3 => {
            let Job::Production(i) = job else {
                return Err(Error::Cast);
            };
            let held = h.amount_in_inventory(p, PRODUCTION[i].item)?;
            if held >= this.get(h, p)?.amount {
                h.npcl(
                    p,
                    "I can see that you have plenty, would you like to hand some over to complete your job?",
                )?;
            } else {
                h.npcl(
                    p,
                    "I can see that you have some, would you like to hand them over?",
                )?;
            }
            *stage = TURN_IN_ITEMS_4;
        }
        TURN_IN_ITEMS_4 => topics(
            h,
            p,
            stage,
            &[
                Topic::plain("Yes, I'll give you what I have.", TURN_IN_ITEMS_5, true),
                Topic::plain("No, I'll keep hold of it for now.", END_DIALOGUE, true),
            ],
        )?,
        TURN_IN_ITEMS_5 => {
            turn_in_items(h, p)?;
            if this.get(h, p)?.amount == 0 {
                reward_player(h, p)?;
                h.npcl(
                    p,
                    "There you go, thanks for your help. You're quite a skilled worker!",
                )?;
            } else {
                h.npcl(p, "Thanks for your help. Come back when you've got more!")?;
            }
            *stage = END_DIALOGUE;
        }
        REMIND_JOB => {
            let amount = this.get(h, p)?.amount;
            let message = match job {
                Job::Production(i) => {
                    let name = h.item_name(PRODUCTION[i].item)?;
                    format!(
                        "You still need to gather {amount} more {}.",
                        plural(&name, amount)
                    )
                }
                Job::BoneBurying(i) => {
                    let name = h.item_name(BONES[0])?;
                    format!(
                        "You still need to bury {amount} more {} in the {}.",
                        plural(&name, amount),
                        BONE_BURYING[i].1.title
                    )
                }
                Job::Combat(i) => {
                    let name = h.npc_name(COMBAT[i].1[0])?;
                    format!(
                        "You still need to kill {amount} more {}.",
                        plural(&name, amount)
                    )
                }
            };
            h.npcl(p, &message)?;
            *stage = END_DIALOGUE;
        }
        GET_TASK_LIST => {
            if h.has_an_item(p, TASK_LIST)? {
                h.npcl(p, "You already have one of those!")?;
            } else if h.add_item(p, TASK_LIST)? {
                h.npcl(p, "Here you go then.")?;
            } else {
                h.file_dialogue(p, "You don't have enough space in your inventory.")?;
            }
            *stage = END_DIALOGUE;
        }
        GET_NEW_JOB_1 => get_job(
            h,
            p,
            &mut this,
            npc,
            stage,
            (GET_NEW_JOB_2, GET_NEW_JOB_NONE, GET_NEW_JOB_REACHED_LIMIT),
        )?,
        GET_NEW_JOB_2 => {
            assignment(h, p, &this)?;
            *stage = GET_NEW_JOB_3;
        }
        GET_NEW_JOB_3 => {
            h.playerl(p, None, "Okay, off I go!")?;
            *stage = GET_NEW_JOB_4;
        }
        GET_NEW_JOB_4 => {
            h.npcl(
                p,
                "There, I've updated your task list to show your new job. Best of luck!",
            )?;
            *stage = GET_NEW_JOB_5;
        }
        GET_NEW_JOB_5 => {
            h.playerl(p, None, "Thanks.")?;
            *stage = END_DIALOGUE;
        }
        GET_NEW_JOB_NONE => {
            h.npcl(
                p,
                "I'm sorry, I don't currently have any jobs that you're qualified for.",
            )?;
            *stage = END_DIALOGUE;
        }
        GET_NEW_JOB_REACHED_LIMIT => {
            h.npcl(p, "You've hit your limit for the day. Come back tomorrow!")?;
            *stage = END_DIALOGUE;
        }
        _ => {}
    }
    Ok(())
}

/// The file `kind`'s `handle`.
pub fn file_handle<H: Host + ?Sized>(
    h: &mut H,
    p: &H::P,
    kind: FileKind,
    npc: Option<&H::N>,
    stage: &mut i32,
) -> Result<()> {
    match kind {
        FileKind::Start => start_handle(h, p, npc, stage),
        FileKind::Check => check_handle(h, p, npc, stage),
    }
}

/// `ProductionJobs.values()`, in order.
pub const PRODUCTION: [Production; 57] = [
    Production {
        name: "LOG",
        lower: 20,
        upper: 28,
        level: 1,
        item: 1511,
        skill: 8,
        employer: Employer::WoodcuttingTutor,
    },
    Production {
        name: "COWHIDES",
        lower: 20,
        upper: 28,
        level: 1,
        item: 1739,
        skill: 0,
        employer: Employer::Hans,
    },
    Production {
        name: "OAK",
        lower: 22,
        upper: 28,
        level: 15,
        item: 1521,
        skill: 8,
        employer: Employer::WoodcuttingTutor,
    },
    Production {
        name: "WATER_RUNE",
        lower: 20,
        upper: 28,
        level: 5,
        item: 555,
        skill: 20,
        employer: Employer::Hans,
    },
    Production {
        name: "EARTH_RUNE",
        lower: 20,
        upper: 28,
        level: 9,
        item: 557,
        skill: 20,
        employer: Employer::Aggie,
    },
    Production {
        name: "FIRE_RUNE",
        lower: 20,
        upper: 28,
        level: 14,
        item: 554,
        skill: 20,
        employer: Employer::Aggie,
    },
    Production {
        name: "AIR_RUNE",
        lower: 20,
        upper: 28,
        level: 1,
        item: 556,
        skill: 20,
        employer: Employer::Hans,
    },
    Production {
        name: "RUNE_ESS",
        lower: 20,
        upper: 28,
        level: 1,
        item: 1436,
        skill: 14,
        employer: Employer::MiningTutor,
    },
    Production {
        name: "BALL_OF_WOOL",
        lower: 20,
        upper: 28,
        level: 1,
        item: 1759,
        skill: 12,
        employer: Employer::GillieGroats,
    },
    Production {
        name: "LEATHER_GLOVE",
        lower: 20,
        upper: 28,
        level: 1,
        item: 1059,
        skill: 12,
        employer: Employer::GillieGroats,
    },
    Production {
        name: "WILLOW",
        lower: 22,
        upper: 28,
        level: 30,
        item: 1519,
        skill: 8,
        employer: Employer::WoodcuttingTutor,
    },
    Production {
        name: "LEATHER_BOOT",
        lower: 24,
        upper: 24,
        level: 1,
        item: 1061,
        skill: 12,
        employer: Employer::Hans,
    },
    Production {
        name: "BRONZE_DAGGER",
        lower: 24,
        upper: 24,
        level: 1,
        item: 1205,
        skill: 13,
        employer: Employer::SmeltingTutor,
    },
    Production {
        name: "BRONZE_HELMS",
        lower: 22,
        upper: 22,
        level: 1,
        item: 1139,
        skill: 13,
        employer: Employer::SmeltingTutor,
    },
    Production {
        name: "BRONZE_FULL_HELM",
        lower: 10,
        upper: 10,
        level: 7,
        item: 1155,
        skill: 13,
        employer: Employer::SmeltingTutor,
    },
    Production {
        name: "BRONZE_CHAINBODY",
        lower: 10,
        upper: 10,
        level: 11,
        item: 1103,
        skill: 13,
        employer: Employer::SmeltingTutor,
    },
    Production {
        name: "BRONZE_2H",
        lower: 10,
        upper: 10,
        level: 14,
        item: 1307,
        skill: 13,
        employer: Employer::SmeltingTutor,
    },
    Production {
        name: "BRONZE_SCIM",
        lower: 10,
        upper: 10,
        level: 5,
        item: 1321,
        skill: 13,
        employer: Employer::SmeltingTutor,
    },
    Production {
        name: "BRONZE_PLATEBODY",
        lower: 9,
        upper: 10,
        level: 18,
        item: 1117,
        skill: 13,
        employer: Employer::SmeltingTutor,
    },
    Production {
        name: "BRONZE_PLATELEGS",
        lower: 9,
        upper: 10,
        level: 16,
        item: 1075,
        skill: 13,
        employer: Employer::SmeltingTutor,
    },
    Production {
        name: "BRONZE_PLATESKIRTS",
        lower: 9,
        upper: 10,
        level: 16,
        item: 1087,
        skill: 13,
        employer: Employer::SmeltingTutor,
    },
    Production {
        name: "BRONZE_WARHAMMER",
        lower: 9,
        upper: 9,
        level: 9,
        item: 1337,
        skill: 13,
        employer: Employer::SmeltingTutor,
    },
    Production {
        name: "IRON_DAGGER",
        lower: 13,
        upper: 13,
        level: 15,
        item: 1203,
        skill: 13,
        employer: Employer::SmeltingTutor,
    },
    Production {
        name: "IRON_CHAINBODY",
        lower: 10,
        upper: 10,
        level: 26,
        item: 1101,
        skill: 13,
        employer: Employer::SmeltingTutor,
    },
    Production {
        name: "IRON_2H",
        lower: 9,
        upper: 9,
        level: 29,
        item: 1309,
        skill: 13,
        employer: Employer::SmeltingTutor,
    },
    Production {
        name: "STEEL_BATTLEAXE",
        lower: 9,
        upper: 9,
        level: 40,
        item: 1365,
        skill: 13,
        employer: Employer::SmeltingTutor,
    },
    Production {
        name: "STEEL_SCIMITAR",
        lower: 9,
        upper: 9,
        level: 35,
        item: 1325,
        skill: 13,
        employer: Employer::SmeltingTutor,
    },
    Production {
        name: "STEEL_PLATEBODY",
        lower: 9,
        upper: 10,
        level: 48,
        item: 1119,
        skill: 13,
        employer: Employer::SmeltingTutor,
    },
    Production {
        name: "STEEL_WARHAMMER",
        lower: 9,
        upper: 10,
        level: 39,
        item: 1339,
        skill: 13,
        employer: Employer::SmeltingTutor,
    },
    Production {
        name: "LEATHER_CHAPS",
        lower: 22,
        upper: 28,
        level: 18,
        item: 1095,
        skill: 12,
        employer: Employer::CraftingTutor,
    },
    Production {
        name: "LEATHER_BODY",
        lower: 22,
        upper: 28,
        level: 14,
        item: 1129,
        skill: 12,
        employer: Employer::CraftingTutor,
    },
    Production {
        name: "LEATHER_COWL",
        lower: 22,
        upper: 28,
        level: 9,
        item: 1167,
        skill: 12,
        employer: Employer::CraftingTutor,
    },
    Production {
        name: "LEATHER_COIF",
        lower: 22,
        upper: 28,
        level: 38,
        item: 1169,
        skill: 12,
        employer: Employer::CraftingTutor,
    },
    Production {
        name: "RAW_SHRIMP",
        lower: 22,
        upper: 28,
        level: 1,
        item: 317,
        skill: 10,
        employer: Employer::FishingTutor,
    },
    Production {
        name: "COOKED_SHRIMP",
        lower: 22,
        upper: 28,
        level: 1,
        item: 315,
        skill: 7,
        employer: Employer::CookingTutor,
    },
    Production {
        name: "RAW_CRAYFISH",
        lower: 22,
        upper: 28,
        level: 1,
        item: 13435,
        skill: 10,
        employer: Employer::FishingTutor,
    },
    Production {
        name: "COOKED_CRAYFISH",
        lower: 22,
        upper: 28,
        level: 1,
        item: 13433,
        skill: 7,
        employer: Employer::CookingTutor,
    },
    Production {
        name: "RAW_TROUT",
        lower: 22,
        upper: 28,
        level: 20,
        item: 335,
        skill: 10,
        employer: Employer::FishingTutor,
    },
    Production {
        name: "COOKED_TROUT",
        lower: 22,
        upper: 28,
        level: 15,
        item: 333,
        skill: 7,
        employer: Employer::CookingTutor,
    },
    Production {
        name: "RAW_SALMON",
        lower: 22,
        upper: 28,
        level: 30,
        item: 331,
        skill: 10,
        employer: Employer::FishingTutor,
    },
    Production {
        name: "COOKED_SALMON",
        lower: 22,
        upper: 28,
        level: 25,
        item: 329,
        skill: 7,
        employer: Employer::CookingTutor,
    },
    Production {
        name: "CAKE",
        lower: 12,
        upper: 16,
        level: 40,
        item: 1891,
        skill: 7,
        employer: Employer::GillieGroats,
    },
    Production {
        name: "MEAT_PIE",
        lower: 12,
        upper: 16,
        level: 20,
        item: 2327,
        skill: 7,
        employer: Employer::CookingTutor,
    },
    Production {
        name: "PLAIN_PIZZA",
        lower: 12,
        upper: 16,
        level: 35,
        item: 2289,
        skill: 7,
        employer: Employer::CookingTutor,
    },
    Production {
        name: "MEAT_PIZZA",
        lower: 12,
        upper: 16,
        level: 45,
        item: 2293,
        skill: 7,
        employer: Employer::CookingTutor,
    },
    Production {
        name: "ANCHOVY_PIZZA",
        lower: 12,
        upper: 16,
        level: 55,
        item: 2297,
        skill: 7,
        employer: Employer::CookingTutor,
    },
    Production {
        name: "REDBERRY_PIE",
        lower: 12,
        upper: 16,
        level: 10,
        item: 2325,
        skill: 7,
        employer: Employer::GillieGroats,
    },
    Production {
        name: "COPPER_ORE",
        lower: 22,
        upper: 28,
        level: 1,
        item: 436,
        skill: 14,
        employer: Employer::MiningTutor,
    },
    Production {
        name: "TIN_ORE",
        lower: 23,
        upper: 26,
        level: 1,
        item: 438,
        skill: 14,
        employer: Employer::MiningTutor,
    },
    Production {
        name: "IRON_ORE",
        lower: 24,
        upper: 24,
        level: 15,
        item: 440,
        skill: 14,
        employer: Employer::MiningTutor,
    },
    Production {
        name: "SILVER_ORE",
        lower: 22,
        upper: 28,
        level: 20,
        item: 442,
        skill: 14,
        employer: Employer::PrayerTutor,
    },
    Production {
        name: "COAL",
        lower: 22,
        upper: 26,
        level: 30,
        item: 453,
        skill: 14,
        employer: Employer::MiningTutor,
    },
    Production {
        name: "GOLD_ORE",
        lower: 22,
        upper: 24,
        level: 40,
        item: 444,
        skill: 14,
        employer: Employer::MiningTutor,
    },
    Production {
        name: "BRONZE_BAR",
        lower: 10,
        upper: 12,
        level: 1,
        item: 2349,
        skill: 13,
        employer: Employer::SmeltingTutor,
    },
    Production {
        name: "IRON_BAR",
        lower: 22,
        upper: 28,
        level: 15,
        item: 2351,
        skill: 13,
        employer: Employer::SmeltingTutor,
    },
    Production {
        name: "STEEL_BAR",
        lower: 22,
        upper: 28,
        level: 30,
        item: 2353,
        skill: 13,
        employer: Employer::SmeltingTutor,
    },
    Production {
        name: "ASHES",
        lower: 26,
        upper: 26,
        level: 1,
        item: 592,
        skill: 0,
        employer: Employer::Aggie,
    },
];
/// `CombatJobs.Monsters.GIANT_SPIDERS`.
pub const GIANT_SPIDERS: [i32; 2] = [59, 60];
/// `CombatJobs.Monsters.SCORPIONS`.
pub const SCORPIONS: [i32; 4] = [107, 1477, 4402, 4403];
/// `CombatJobs.Monsters.GOBLINS`.
pub const GOBLINS: [i32; 158] = [
    100, 101, 102, 1769, 1770, 1771, 1772, 1773, 1774, 1775, 1776, 2274, 2275, 2276, 2277, 2278,
    2279, 2280, 2281, 2678, 2679, 2680, 2681, 3264, 3265, 3266, 3267, 3726, 4261, 4262, 4263, 4264,
    4265, 4266, 4267, 4268, 4269, 4270, 4271, 4272, 4273, 4274, 4275, 4276, 4407, 4408, 4409, 4410,
    4411, 4412, 444, 445, 4479, 4480, 4481, 4482, 4483, 4484, 4485, 4486, 4487, 4488, 4489, 4490,
    4491, 4492, 4499, 4633, 4634, 4635, 4636, 4637, 5855, 5856, 6125, 6126, 6132, 6133, 6279, 6280,
    6281, 6282, 6283, 6284, 6402, 6403, 6404, 6405, 6406, 6407, 6408, 6409, 6410, 6411, 6412, 6413,
    6414, 6415, 6416, 6417, 6418, 6419, 6420, 6421, 6422, 6423, 6424, 6425, 6426, 6427, 6428, 6429,
    6430, 6431, 6432, 6433, 6434, 6435, 6436, 6437, 6438, 6439, 6440, 6441, 6442, 6443, 6444, 6445,
    6446, 6447, 6448, 6449, 6450, 6451, 6452, 6453, 6454, 6455, 6456, 6457, 6458, 6459, 6460, 6461,
    6462, 6463, 6464, 6465, 6466, 6467, 6490, 6491, 6492, 6493, 6494, 6495, 7964, 7965,
];
/// `CombatJobs.Monsters.COWS`.
pub const COWS: [i32; 8] = [81, 397, 955, 1767, 3309, 1766, 1768, 2310];
/// `CombatJobs.Monsters.CHICKENS`.
pub const CHICKENS: [i32; 9] = [1017, 1401, 1402, 2313, 2314, 2315, 288, 41, 951];
