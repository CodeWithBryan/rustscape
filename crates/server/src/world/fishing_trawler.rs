//! Fishing Trawler (`content/minigame/fishingtrawler`): the waiting room
//! (`FishingTrawlerActivity`), the game (`FishingTrawlerSession` with its
//! `TrawlerPulse` and `SwapBoatPulse`), the listeners and the two dialogue
//! plugins of `FishingTrawlerInteractionHandler.kt`, the overlay
//! (`FishingTrawlerOverlay`) and the reward rolls (`TrawlerLoot`).
//!
//! The state the original keeps in file-level fields of
//! FishingTrawlerActivity.kt (`waitingPlayers`, `sessions`, `nextStart`) and
//! every session object live in [`Trawler`], reached through
//! [`Host::state`]. A session is an index into [`Trawler::all`] and is never
//! dropped: a player's `ft-session` attribute keeps the original's object
//! alive after the waiting pulse removes it from `sessions`, and so does this
//! arena.
//!
//! `FishingTrawlerRewardInterface` is never registered by the original (no
//! `@Initializable`, not a content interface) and is not ported.
//!
//! Corpus: `fixtures/fishing-trawler` (`cargo xtask fishing-trawler-oracle`).

/// A tile: x, y, plane.
pub type Loc = [i32; 3];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// A NullPointerException (`!!` on a null).
    Null,
    /// An IndexOutOfBoundsException.
    Index,
    /// Kotlin's NoSuchElementException (`random()` of an empty collection).
    NoSuchElement,
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

/// `WAIT_TIME` outside dev mode.
pub const WAIT_TIME: i32 = 203;
/// `WAIT_TIME` in dev mode.
pub const WAIT_TIME_DEV: i32 = 30;
/// The game's region (`DynamicRegion.create(8011)`) and the sunk boat's.
pub const BOAT_REGION: i32 = 8011;
pub const SUNK_REGION: i32 = 7755;
pub const OVERLAY: i32 = 366;
pub const TUTORIAL: i32 = 368;
pub const WATER_VARP: i32 = 391;
pub const LEAKING: i32 = 2167;
pub const PATCHED: i32 = 2168;
/// The other scenery a hole is replaced from (`2177`).
pub const HULL: i32 = 2177;
pub const ENTRANCE_PLANK: i32 = 2178;
pub const EXIT_PLANK: i32 = 2179;
pub const NETS: [i32; 2] = [2164, 2165];
pub const REWARD_NET: i32 = 2166;
pub const BARRELS: [i32; 2] = [2159, 2160];
pub const BAILING_BUCKET: i32 = 583;
pub const FULL_BAIL_BUCKET: i32 = 585;
pub const SWAMP_PASTE: i32 = 1941;
pub const ROPE: i32 = 954;
pub const MURPHY: i32 = 463;
pub const GULL: i32 = 1179;
/// NetLootDialogue's and NetRepairDialogue's keys.
pub const LOOT_DIALOGUE: i32 = 18237582;
pub const REPAIR_DIALOGUE: i32 = 18237583;
pub const ACTIVITY_NAME: &str = "fishing trawler";
pub const SESSION_ZONE: &str = "FishingTrawlerSessionMapArea";
pub const ACTIVITY_ZONE: &str = "FishingTrawlerActivityMapArea";
/// The waiting room's MapArea borders (`ftWaitingArea`).
pub const WAITING_AREA: [i32; 4] = [2668, 3165, 2675, 3184];
pub const SESSION_ATTRIBUTE: &str = "ft-session";
pub const ROLLS_ATTRIBUTE: &str = "/save:ft-rolls";
pub const LOGOUT_KEY: &str = "ft-logout";
pub const GAMES_WON: &str = "/save:stats_manager:fishing-trawler-games";
pub const LEAKS_PATCHED: &str = "/save:stats_manager:fishing-trawler-leaks-patched";
pub const SHIPS_SANK: &str = "/save:stats_manager:fishing-trawler-sank";
const FISHING: i32 = 10;

const HOLE_X_COORDS: [i32; 8] = [29, 30, 31, 32, 33, 34, 35, 36];
const HOLE_NORTH_Y: i32 = 26;
const HOLE_SOUTH_Y: i32 = 23;

/// Class names, as the pulser and the pulse manager record them.
pub const WAITING_PULSE: &str =
    "content.minigame.fishingtrawler.FishingTrawlerActivity$configure$1";
pub const TRAWLER_PULSE: &str =
    "content.minigame.fishingtrawler.FishingTrawlerSession$TrawlerPulse";
pub const SWAP_PULSE: &str = "content.minigame.fishingtrawler.FishingTrawlerSession$SwapBoatPulse";
pub const FILL_PULSE: &str =
    "content.minigame.fishingtrawler.FishingTrawlerInteractionHandler$defineListeners$3$1";
pub const EMPTY_PULSE: &str =
    "content.minigame.fishingtrawler.FishingTrawlerInteractionHandler$defineListeners$7$1";
pub const BAIL_PULSE: &str =
    "content.minigame.fishingtrawler.FishingTrawlerInteractionHandler$defineListeners$8$1";
pub const ACTIVITY_CLASS: &str = "content.minigame.fishingtrawler.FishingTrawlerActivity";
pub const LISTENER_CLASS: &str = "content.minigame.fishingtrawler.FishingTrawlerInteractionHandler";
pub const SESSION_CLASS: &str = "content.minigame.fishingtrawler.FishingTrawlerSession";
pub const LOOT_CLASS: &str = "content.minigame.fishingtrawler.NetLootDialogue";
pub const REPAIR_CLASS: &str = "content.minigame.fishingtrawler.NetRepairDialogue";

/// A copied region: its id and base tile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Region {
    pub id: i32,
    pub base: Loc,
}

/// A scenery: id, location, rotation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Obj {
    pub id: i32,
    pub at: Loc,
    pub rot: i32,
}

/// A FishingTrawlerSession.
#[derive(Debug, Clone)]
pub struct Session<P, N> {
    pub players: Vec<P>,
    pub net_ripped: bool,
    pub fish_amount: i32,
    pub time_left: i32,
    pub region: Region,
    pub is_active: bool,
    pub boat_sank: bool,
    pub hole_locations: Vec<Loc>,
    /// `used_locations`: never added to.
    pub used_locations: Vec<Loc>,
    pub max_holes: i32,
    pub water_amount: i32,
    pub murphy: Option<N>,
    pub murphy_locations: Vec<Loc>,
    pub npcs: Vec<N>,
    pub inactive_ticks: i32,
}

impl<P, N> Session<P, N> {
    /// `FishingTrawlerSession(region, activity)`.
    pub fn new(region: Region) -> Self {
        Self {
            players: Vec::new(),
            net_ripped: false,
            fish_amount: 0,
            // secondsToTicks(600)
            time_left: 600i32.wrapping_mul(1000) / 600,
            region,
            is_active: false,
            boat_sank: false,
            hole_locations: Vec::new(),
            used_locations: Vec::new(),
            max_holes: 0,
            water_amount: 0,
            murphy: None,
            murphy_locations: Vec::new(),
            npcs: Vec::new(),
            inactive_ticks: 0,
        }
    }
    /// `getLeakingHoles()`.
    pub fn leaking_holes(&self) -> i32 {
        self.max_holes
            .wrapping_sub(self.hole_locations.len() as i32)
    }
}

/// The file-level state of FishingTrawlerActivity.kt and every session.
#[derive(Debug, Clone)]
pub struct Trawler<P, N> {
    pub waiting: Vec<P>,
    /// `sessions`: indices into `all`.
    pub sessions: Vec<usize>,
    pub next_start: i32,
    pub all: Vec<Session<P, N>>,
}

impl<P, N> Trawler<P, N> {
    /// The class's load: `nextStart = GameWorld.ticks + WAIT_TIME`.
    pub fn new(ticks: i32, wait_time: i32) -> Self {
        Self {
            waiting: Vec::new(),
            sessions: Vec::new(),
            next_start: ticks.wrapping_add(wait_time),
            all: Vec::new(),
        }
    }
}

/// A pulse of the world pulser.
#[derive(Debug, Clone, PartialEq)]
pub enum WorldPulse {
    /// FishingTrawlerActivity.configure's `Pulse(1)`.
    Waiting,
    /// `TrawlerPulse(session)` and its tick counter.
    Trawler { session: usize, ticks: i32 },
    /// `SwapBoatPulse(session.players, region)`: the list is the session's.
    Swap { session: usize, region: Region },
}

impl WorldPulse {
    pub fn class(&self) -> &'static str {
        match self {
            Self::Waiting => WAITING_PULSE,
            Self::Trawler { .. } => TRAWLER_PULSE,
            Self::Swap { .. } => SWAP_PULSE,
        }
    }
    pub fn delay(&self) -> i32 {
        match self {
            Self::Swap { .. } => 3,
            _ => 1,
        }
    }
}

/// A pulse run by a player's pulse manager.
#[derive(Debug, Clone, PartialEq)]
pub enum PlayerPulse {
    /// The hole's "fill".
    Fill {
        session: usize,
        hole: Obj,
        counter: i32,
    },
    /// The full bucket's "empty".
    Empty {
        item: i32,
        amount: i32,
        counter: i32,
    },
    /// The bucket's "bail-with".
    Bail {
        session: usize,
        item: i32,
        amount: i32,
        counter: i32,
    },
}

impl PlayerPulse {
    pub fn class(&self) -> &'static str {
        match self {
            Self::Fill { .. } => FILL_PULSE,
            Self::Empty { .. } => EMPTY_PULSE,
            Self::Bail { .. } => BAIL_PULSE,
        }
    }
}

/// NetLootDialogue's or NetRepairDialogue's instance.
#[derive(Debug, Clone, PartialEq)]
pub struct Dialogue {
    pub key: i32,
    pub stage: i32,
    pub session: Option<usize>,
    pub rolls: i32,
}

impl Dialogue {
    pub fn new(key: i32) -> Self {
        Self {
            key,
            stage: 0,
            session: None,
            rolls: 0,
        }
    }
}

/// The services the trawler classes call. Each call is one recorded row of
/// the corpus; the reads (`ticks`, `fishing_level`, `player_z`,
/// `ultimate`, `item_name`, the attributes) record nothing.
pub trait Host {
    type P: Clone + PartialEq;
    type N: Clone;
    fn state(&mut self) -> &mut Trawler<Self::P, Self::N>;
    fn ticks(&mut self) -> i32;
    fn dev_mode(&mut self) -> bool;
    /// `GameWorld.Pulser.submit(pulse)`.
    fn submit(&mut self, pulse: WorldPulse) -> Result<()>;
    fn message(&mut self, p: &Self::P, text: &str) -> Result<()>;
    /// `dialogueInterpreter.sendDialogue(lines)`.
    fn dialogue(&mut self, p: &Self::P, lines: &[&str]) -> Result<()>;
    fn options(&mut self, p: &Self::P, title: &str, options: &[&str]) -> Result<()>;
    /// `sendDialogues(player, FacialExpression.GUILTY, lines)`.
    fn guilty_dialogue(&mut self, p: &Self::P, lines: &[&str]) -> Result<()>;
    /// `dialogueInterpreter.open(key)`: the interpreter makes the plugin's
    /// instance and runs [`dialogue_open`].
    fn open_dialogue(&mut self, p: &Self::P, key: i32) -> Result<bool>;
    /// `DialoguePlugin.end()`.
    fn end_dialogue(&mut self, p: &Self::P) -> Result<()>;
    fn dynamic_region(&mut self, id: i32) -> Result<Region>;
    fn music(&mut self, region: &Region, music: i32) -> Result<()>;
    fn open_overlay(&mut self, p: &Self::P, id: i32) -> Result<()>;
    fn open(&mut self, p: &Self::P, id: i32) -> Result<()>;
    fn close_overlay(&mut self, p: &Self::P) -> Result<()>;
    /// `properties.teleportLocation = loc`.
    fn teleport(&mut self, p: &Self::P, at: Loc) -> Result<()>;
    /// `player.location = loc`.
    fn set_location(&mut self, p: &Self::P, at: Loc) -> Result<()>;
    /// `getAttribute("ft-session", null)`.
    fn session_of(&mut self, p: &Self::P) -> Result<Option<usize>>;
    fn set_session(&mut self, p: &Self::P, session: usize) -> Result<()>;
    fn remove_session(&mut self, p: &Self::P) -> Result<()>;
    /// `getAttribute("/save:ft-rolls", 0)`.
    fn rolls(&mut self, p: &Self::P) -> Result<i32>;
    fn set_rolls(&mut self, p: &Self::P, rolls: i32) -> Result<()>;
    /// `removeAttribute(key)` of the rolls ("ft-rolls").
    fn remove_rolls(&mut self, p: &Self::P, key: &str) -> Result<()>;
    fn increment(&mut self, p: &Self::P, key: &str) -> Result<()>;
    /// `registerLogoutListener(player, "ft-logout") { .. }`: the host runs
    /// [`logout`] when the player logs out.
    fn logout_listener(&mut self, p: &Self::P, key: &str) -> Result<()>;
    fn clear_logout_listener(&mut self, p: &Self::P, key: &str) -> Result<()>;
    fn lock_teleport(&mut self, p: &Self::P, ticks: i32) -> Result<()>;
    fn unlock_teleport(&mut self, p: &Self::P) -> Result<()>;
    fn lock_interactions(&mut self, p: &Self::P, ticks: i32) -> Result<()>;
    fn zone_register(&mut self, borders: [i32; 4]) -> Result<()>;
    fn zone_unregister(&mut self, borders: [i32; 4]) -> Result<()>;
    fn npc_new(&mut self, id: i32) -> Result<Self::N>;
    fn npc_walks(&mut self, n: &Self::N, walks: bool) -> Result<()>;
    fn npc_path_bound(&mut self, n: &Self::N, bound: bool) -> Result<()>;
    fn npc_location(&mut self, n: &Self::N, at: Loc) -> Result<()>;
    fn npc_respawn(&mut self, n: &Self::N, respawn: bool) -> Result<()>;
    fn npc_walk_radius(&mut self, n: &Self::N, radius: i32) -> Result<()>;
    fn npc_init(&mut self, n: &Self::N) -> Result<()>;
    fn npc_clear(&mut self, n: &Self::N) -> Result<()>;
    fn npc_chat(&mut self, n: &Self::N, text: &str) -> Result<()>;
    fn npc_walk_reset(&mut self, n: &Self::N) -> Result<()>;
    fn npc_add_path(&mut self, n: &Self::N, x: i32, y: i32, run: bool) -> Result<()>;
    /// `SceneryBuilder.replace(remove, construct)`.
    fn replace(&mut self, remove: Obj, construct: Obj) -> Result<bool>;
    /// `RandomFunction.random(bound)`.
    fn random(&mut self, bound: i32) -> Result<i32>;
    /// `RandomFunction.random(a, b)` of doubles.
    fn random_double(&mut self, a: f64, b: f64) -> Result<f64>;
    /// `RandomFunction.rollWeightedChanceTable(table)`: the row's item id.
    fn roll_table(&mut self, table: &[(i32, i32)]) -> Result<i32>;
    /// Kotlin's `Random.Default.nextInt(bound)` (`random()` of a collection).
    fn kotlin_int(&mut self, bound: i32) -> Result<i32>;
    /// Kotlin's `Random.nextBoolean()`.
    fn kotlin_bool(&mut self) -> Result<bool>;
    fn inventory_remove(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<bool>;
    fn inventory_add(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<bool>;
    fn lock(&mut self, p: &Self::P) -> Result<()>;
    fn unlock(&mut self, p: &Self::P) -> Result<()>;
    /// `pulseManager.run(pulse)`: the host runs [`player_pulse`] each tick.
    fn run_pulse(&mut self, p: &Self::P, pulse: PlayerPulse) -> Result<()>;
    fn animate(&mut self, p: &Self::P, id: i32) -> Result<()>;
    /// `appearance.setAnimations(Animation(id))`.
    fn set_animations(&mut self, p: &Self::P, id: i32) -> Result<()>;
    fn default_animations(&mut self, p: &Self::P) -> Result<()>;
    fn sync(&mut self, p: &Self::P) -> Result<()>;
    /// `skills.getLevel(FISHING)`.
    fn fishing_level(&mut self, p: &Self::P) -> Result<i32>;
    fn add_xp(&mut self, p: &Self::P, skill: i32, xp: f64) -> Result<()>;
    fn interface_config(&mut self, p: &Self::P, iface: i32, child: i32, hidden: bool)
    -> Result<()>;
    fn string(&mut self, p: &Self::P, text: &str, iface: i32, child: i32) -> Result<()>;
    fn varp(&mut self, p: &Self::P, index: i32, value: i32, save: bool) -> Result<()>;
    /// `addItem(player, id, amount, Container.BANK)`.
    fn add_to_bank(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<bool>;
    fn add_item_or_drop(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<()>;
    /// `ironmanManager.mode == IronmanMode.ULTIMATE`.
    fn ultimate(&mut self, p: &Self::P) -> Result<bool>;
    /// `Item(id).name`.
    fn item_name(&mut self, id: i32) -> Result<String>;
    /// `player.location.z`.
    fn player_z(&mut self, p: &Self::P) -> Result<i32>;
}

fn transform(base: Loc, x: i32, y: i32) -> Loc {
    [
        base[0].wrapping_add(x),
        base[1].wrapping_add(y),
        base[2].wrapping_rem(4),
    ]
}

/// `ZoneBorders.forRegion(regionId)`.
pub fn region_borders(id: i32) -> [i32; 4] {
    let x = ((id >> 8) & 0xFF) << 6;
    let y = (id & 0xFF) << 6;
    [x, y, x + 63, y + 63]
}

/// `ticksToSeconds(ticks)`.
fn ticks_to_seconds(ticks: i32) -> i32 {
    ticks.wrapping_mul(600) / 1000
}

/// `core.tools.colorize`.
fn colorize(line: &str) -> String {
    crate::world::content_api::api_files::colorize(line)
}

/// `list[index]` of a Kotlin `random()` draw.
fn pick<T>(list: &[T], index: i32) -> Result<&T> {
    usize::try_from(index)
        .ok()
        .and_then(|i| list.get(i))
        .ok_or(Error::Index)
}

fn session<H: Host>(h: &mut H, s: usize) -> Result<&mut Session<H::P, H::N>> {
    h.state().all.get_mut(s).ok_or(Error::Null)
}

// --- FishingTrawlerActivity ---------------------------------------------

/// `WAIT_TIME`.
pub fn wait_time<H: Host>(h: &mut H) -> i32 {
    if h.dev_mode() {
        WAIT_TIME_DEV
    } else {
        WAIT_TIME
    }
}

/// `configure()`: the waiting pulse's submission.
pub fn configure<H: Host>(h: &mut H) -> Result<()> {
    h.submit(WorldPulse::Waiting)
}

/// The waiting pulse's `pulse()`.
fn waiting_pulse<H: Host>(h: &mut H) -> Result<bool> {
    let ticks = h.ticks();
    let next = h.state().next_start;
    if next.wrapping_sub(ticks).wrapping_rem(100) == 0 {
        let minutes = ticks_to_seconds(next.wrapping_sub(ticks)) / 60;
        let text = colorize(&format!("%R{minutes} minutes until next game."));
        let waiting = h.state().waiting.clone();
        for p in &waiting {
            h.message(p, &text)?;
        }
    }
    let ticks = h.ticks();
    if ticks >= h.state().next_start && !h.state().waiting.is_empty() {
        let region = h.dynamic_region(BOAT_REGION)?;
        let index = {
            let state = h.state();
            state.all.push(Session::new(region));
            state.all.len() - 1
        };
        let waiting = h.state().waiting.clone();
        start(h, index, &waiting)?;
        let wait = wait_time(h);
        let ticks = h.ticks();
        let state = h.state();
        state.sessions.push(index);
        state.waiting.clear();
        state.next_start = ticks.wrapping_add(wait);
    }
    let sessions = h.state().sessions.clone();
    let mut kept = Vec::new();
    for s in sessions {
        let (active, inactive) = {
            let t = session(h, s)?;
            (t.is_active, t.inactive_ticks)
        };
        if !active && inactive >= 100 {
            clear_npcs(h, s)?;
        } else {
            if !active {
                let t = session(h, s)?;
                t.inactive_ticks = t.inactive_ticks.wrapping_add(1);
            }
            kept.push(s);
        }
    }
    h.state().sessions = kept;
    Ok(false)
}

/// `addPlayer(player)`.
pub fn add_player<H: Host>(h: &mut H, p: &H::P) -> Result<()> {
    if h.state().waiting.is_empty() {
        let next = h.ticks().wrapping_add(wait_time(h));
        h.state().next_start = next;
        h.dialogue(
            p,
            &[
                "Trawler will leave in 2 minutes.",
                "If you have a team get them on board now!",
            ],
        )?;
    }
    h.state().waiting.push(p.clone());
    Ok(())
}

/// `removePlayer(player)`.
pub fn remove_player<H: Host>(h: &mut H, p: &H::P) {
    remove_first(&mut h.state().waiting, p);
}

/// `start(player, login)`: no caller in the original.
pub fn activity_start<H: Host>(h: &mut H, p: &H::P) -> bool {
    h.state().waiting.push(p.clone());
    true
}

fn remove_first<P: PartialEq>(list: &mut Vec<P>, p: &P) -> bool {
    if let Some(at) = list.iter().position(|x| x == p) {
        list.remove(at);
        true
    } else {
        false
    }
}

// --- FishingTrawlerSession ----------------------------------------------

/// `start(players)`.
pub fn start<H: Host>(h: &mut H, s: usize, players: &[H::P]) -> Result<()> {
    let region = session(h, s)?.region;
    // RandomFunction.roll(2): random(2) == 1.
    let music = if h.random(2)? == 1 { 38 } else { 51 };
    h.music(&region, music)?;
    {
        let t = session(h, s)?;
        t.players.extend(players.iter().cloned());
        t.is_active = true;
    }
    init_holes(h, s)?;
    init_murphy(h, s, 29, 25)?;
    init_gulls(h, s)?;
    h.submit(WorldPulse::Trawler {
        session: s,
        ticks: 0,
    })?;
    for p in players {
        h.open_overlay(p, OVERLAY)?;
        h.open(p, TUTORIAL)?;
        update_overlay(h, s, p)?;
        let base = session(h, s)?.region.base;
        h.teleport(p, transform(base, 36, 24))?;
        h.set_session(p, s)?;
        h.logout_listener(p, LOGOUT_KEY)?;
    }
    let id = session(h, s)?.region.id;
    h.zone_register(region_borders(id))
}

/// `initHoles()`.
fn init_holes<H: Host>(h: &mut H, s: usize) -> Result<()> {
    let (count, base) = {
        let t = session(h, s)?;
        (t.players.len() as i32, t.region.base)
    };
    let max = count.clamp(5, 16);
    session(h, s)?.max_holes = max;
    let mut temp: Vec<Loc> = Vec::new();
    while (temp.len() as i32) < max {
        let x = *pick(&HOLE_X_COORDS, h.kotlin_int(HOLE_X_COORDS.len() as i32)?)?;
        let y = if h.kotlin_bool()? {
            HOLE_NORTH_Y
        } else {
            HOLE_SOUTH_Y
        };
        // The local tile is compared against the base-transformed ones.
        let local = [x, y, 0];
        if !temp.contains(&local) {
            temp.push(transform(base, x, y));
        }
    }
    session(h, s)?.hole_locations.extend(temp);
    Ok(())
}

/// `initMurphy(localX, localY)`.
fn init_murphy<H: Host>(h: &mut H, s: usize, x: i32, y: i32) -> Result<()> {
    let murphy = h.npc_new(MURPHY)?;
    session(h, s)?.murphy = Some(murphy.clone());
    h.npc_walks(&murphy, false)?;
    h.npc_path_bound(&murphy, true)?;
    let base = session(h, s)?.region.base;
    h.npc_location(&murphy, transform(base, x, y))?;
    h.npc_respawn(&murphy, false)?;
    {
        let t = session(h, s)?;
        for i in 29..=36 {
            t.murphy_locations.push(transform(base, i, 25));
        }
    }
    h.npc_init(&murphy)?;
    session(h, s)?.npcs.push(murphy);
    Ok(())
}

/// `clearNPCs()`.
fn clear_npcs<H: Host>(h: &mut H, s: usize) -> Result<()> {
    let npcs = session(h, s)?.npcs.clone();
    for n in &npcs {
        h.npc_clear(n)?;
    }
    session(h, s)?.npcs.clear();
    Ok(())
}

const SANK_PHRASES: [&str; 4] = [
    "No fishes for you today!",
    "Keep your head above water, shipmate.",
    "Arrrgh! We sunk!",
    "You'll be joining Davy Jones!",
];
const CALM_PHRASES: [&str; 2] = ["Blistering barnacles!", "Let's get a net full of fishes!"];
const ROUGH_PHRASES: [&str; 3] = [
    "We'll all end up in a watery grave!",
    "My mother could bail better than that!",
    "It's a fierce sea today traveller.",
];

/// `tickMurphy()`.
pub fn tick_murphy<H: Host>(h: &mut H, s: usize) -> Result<()> {
    let (sank, water, leaking) = {
        let t = session(h, s)?;
        (t.boat_sank, t.water_amount, t.leaking_holes())
    };
    let phrases: &[&str] = if sank {
        &SANK_PHRASES
    } else if water < 200 {
        &CALM_PHRASES
    } else {
        &ROUGH_PHRASES
    };
    let mut phrase = *pick(phrases, h.kotlin_int(phrases.len() as i32)?)?;
    if leaking > 0 && h.random(100)? <= 15 {
        phrase = "The water is coming in matey!";
    }
    if h.random(100)? <= 10
        && let Some(m) = session(h, s)?.murphy.clone()
    {
        h.npc_chat(&m, phrase)?;
    }
    if h.random(100)? <= 6 {
        let locations = session(h, s)?.murphy_locations.clone();
        if locations.is_empty() {
            return Err(Error::NoSuchElement);
        }
        let dest = *pick(&locations, h.kotlin_int(locations.len() as i32)?)?;
        if let Some(m) = session(h, s)?.murphy.clone() {
            h.npc_walk_reset(&m)?;
            h.npc_add_path(&m, dest[0], dest[1], true)?;
        }
    }
    Ok(())
}

/// `initGulls()`.
fn init_gulls<H: Host>(h: &mut H, s: usize) -> Result<()> {
    let base = session(h, s)?.region.base;
    for (x, y) in [(38, 17), (33, 18), (28, 16), (28, 30), (34, 32)] {
        let gull = h.npc_new(GULL)?;
        h.npc_location(&gull, transform(base, x, y))?;
        session(h, s)?.npcs.push(gull.clone());
        h.npc_respawn(&gull, false)?;
        h.npc_walks(&gull, true)?;
        h.npc_walk_radius(&gull, 6)?;
        h.npc_init(&gull)?;
    }
    Ok(())
}

/// `spawnHole()`.
pub fn spawn_hole<H: Host>(h: &mut H, s: usize) -> Result<()> {
    let (holes, used) = {
        let t = session(h, s)?;
        (t.hole_locations.len(), t.used_locations.len())
    };
    if holes == 0 && used == 0 {
        return Ok(());
    }
    if holes == 0 {
        return Err(Error::NoSuchElement);
    }
    let at = {
        let draw = h.kotlin_int(holes as i32)?;
        let t = session(h, s)?;
        let at = *pick(&t.hole_locations, draw)?;
        remove_first(&mut t.hole_locations, &at);
        at
    };
    let rot = if at[1] == HOLE_NORTH_Y { 1 } else { 3 };
    let leak = Obj {
        id: LEAKING,
        at,
        rot,
    };
    if !h.replace(
        Obj {
            id: PATCHED,
            at,
            rot: 0,
        },
        leak,
    )? && !h.replace(
        Obj {
            id: HULL,
            at,
            rot: 0,
        },
        leak,
    )? {
        let t = session(h, s)?;
        t.max_holes = t.max_holes.wrapping_sub(1);
    }
    Ok(())
}

/// `repairHole(player, obj)`.
pub fn repair_hole<H: Host>(h: &mut H, s: usize, p: &H::P, hole: Obj) -> Result<()> {
    if h.inventory_remove(p, SWAMP_PASTE, 1)? {
        h.replace(
            hole,
            Obj {
                id: PATCHED,
                ..hole
            },
        )?;
        session(h, s)?.hole_locations.push(hole.at);
        if h.random(100)? <= 30
            && let Some(m) = session(h, s)?.murphy.clone()
        {
            h.npc_chat(&m, "That's the stuff! Fill those holes!")?;
        }
    } else {
        h.dialogue(p, &["You need swamp paste to repair this."])?;
    }
    Ok(())
}

/// `repairNet(player)`.
pub fn repair_net<H: Host>(h: &mut H, s: usize, p: &H::P) -> Result<()> {
    if h.inventory_remove(p, ROPE, 1)? {
        session(h, s)?.net_ripped = false;
        h.dialogue(p, &["You repair the net."])
    } else {
        h.dialogue(p, &["You need rope to repair this net."])
    }
}

/// `updateOverlay(player)`.
pub fn update_overlay<H: Host>(h: &mut H, s: usize, p: &H::P) -> Result<()> {
    let (water, ripped, fish, time) = {
        let t = session(h, s)?;
        (t.water_amount, t.net_ripped, t.fish_amount, t.time_left)
    };
    let percent = ((f64::from(water) / 500.0) * 100.0) as i32;
    // TimeUnit.SECONDS.toMinutes(ticksToSeconds(timeLeft).toLong()).toInt() + 1
    let minutes = (i64::from(ticks_to_seconds(time)) / 60) as i32;
    send_overlay(h, p, percent, ripped, fish, minutes.wrapping_add(1))
}

/// `FishingTrawlerOverlay.sendUpdate`.
pub fn send_overlay<H: Host>(
    h: &mut H,
    p: &H::P,
    water: i32,
    ripped: bool,
    fish: i32,
    minutes: i32,
) -> Result<()> {
    h.varp(p, WATER_VARP, water, false)?;
    h.interface_config(p, OVERLAY, if ripped { 28 } else { 27 }, false)?;
    h.interface_config(p, OVERLAY, if ripped { 27 } else { 28 }, true)?;
    let caught = if fish > 0 {
        fish.to_string()
    } else {
        "Nothing".into()
    };
    h.string(p, &caught, OVERLAY, 29)?;
    h.string(p, &format!("{minutes} Minutes"), OVERLAY, 30)
}

/// `swapBoatType(fromRegion)`.
fn swap_boat_type<H: Host>(h: &mut H, s: usize, from: i32) -> Result<()> {
    let region = h.dynamic_region(from)?;
    h.submit(WorldPulse::Swap { session: s, region })
}

/// TrawlerPulse's `pulse()`.
fn trawler_pulse<H: Host>(h: &mut H, s: usize, ticks: &mut i32) -> Result<bool> {
    *ticks = ticks.wrapping_add(1);
    {
        let t = session(h, s)?;
        t.time_left = t.time_left.wrapping_sub(1);
        if t.boat_sank {
            tick_murphy(h, s)?;
            return Ok(true);
        }
    }
    if ticks.wrapping_rem(15) == 0 && !session(h, s)?.net_ripped {
        if h.random(100)? <= 10 {
            session(h, s)?.net_ripped = true;
            if let Some(m) = session(h, s)?.murphy.clone() {
                h.npc_chat(&m, "Arrh! Check that net!")?;
            }
        } else {
            let t = session(h, s)?;
            t.fish_amount = t.fish_amount.wrapping_add(3);
        }
    }
    let water = {
        let t = session(h, s)?;
        t.water_amount = t.water_amount.wrapping_add(t.leaking_holes());
        t.water_amount
    };
    if water >= 500 {
        {
            let t = session(h, s)?;
            t.boat_sank = true;
            t.is_active = false;
        }
        swap_boat_type(h, s, SUNK_REGION)?;
        let id = session(h, s)?.region.id;
        h.zone_unregister(region_borders(id))?;
        let players = session(h, s)?.players.clone();
        for p in &players {
            h.lock_teleport(p, 1_000_000)?;
        }
    }
    if h.random(100)? <= 9 {
        spawn_hole(h, s)?;
    }
    if session(h, s)?.time_left <= 0 {
        session(h, s)?.is_active = false;
        let players = session(h, s)?.players.clone();
        for p in &players {
            h.close_overlay(p)?;
            h.teleport(p, [2666, 3162, 0])?;
            h.increment(p, GAMES_WON)?;
            let (fish, count) = {
                let t = session(h, s)?;
                (t.fish_amount, t.players.len())
            };
            let rolls = (f64::from(fish) / count as f64).ceil() as i32;
            h.remove_session(p)?;
            h.set_rolls(p, rolls)?;
            h.clear_logout_listener(p, LOGOUT_KEY)?;
        }
        let id = session(h, s)?.region.id;
        h.zone_unregister(region_borders(id))?;
    }
    let players = session(h, s)?.players.clone();
    for p in &players {
        update_overlay(h, s, p)?;
        if session(h, s)?.time_left <= 1 {
            h.lock_interactions(p, 2)?;
        }
    }
    tick_murphy(h, s)?;
    Ok(!session(h, s)?.is_active)
}

/// SwapBoatPulse's `pulse()`.
fn swap_pulse<H: Host>(h: &mut H, s: usize, region: Region) -> Result<bool> {
    let first = session(h, s)?
        .players
        .first()
        .cloned()
        .ok_or(Error::Index)?;
    let Some(t) = h.session_of(&first)? else {
        return Ok(true);
    };
    {
        let session = session(h, t)?;
        session.region = region;
    }
    clear_npcs(h, t)?;
    init_murphy(h, t, 26, 26)?;
    init_gulls(h, t)?;
    let players = session(h, s)?.players.clone();
    for p in &players {
        h.close_overlay(p)?;
        h.set_animations(p, 188)?;
        let base = session(h, t)?.region.base;
        h.teleport(p, transform(base, 36, 24))?;
        h.increment(p, SHIPS_SANK)?;
    }
    Ok(true)
}

/// A world pulse's `pulse()`: true when it is done.
pub fn world_pulse<H: Host>(h: &mut H, pulse: &mut WorldPulse) -> Result<bool> {
    match pulse {
        WorldPulse::Waiting => waiting_pulse(h),
        WorldPulse::Trawler { session, ticks } => trawler_pulse(h, *session, ticks),
        WorldPulse::Swap { session, region } => swap_pulse(h, *session, *region),
    }
}

/// The logout listener `ft-logout`.
pub fn logout<H: Host>(h: &mut H, p: &H::P) -> Result<()> {
    let Some(s) = h.session_of(p)? else {
        return Ok(());
    };
    h.set_location(p, [2667, 3161, 0])?;
    remove_first(&mut session(h, s)?.players, p);
    h.unlock_teleport(p)
}

// --- FishingTrawlerInteractionHandler -------------------------------------

/// A registered `on` handler.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Listener {
    Entrance,
    Exit,
    Hole,
    Net,
    RewardNet,
    Barrel,
    EmptyBucket,
    Bail,
}

/// Is the listener a scenery's (else an item's)?
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Scenery,
    Item,
}

/// `defineListeners()`: each registration's ids, type and option, in order.
pub const LISTENERS: [(Listener, &[i32], Kind, &str); 8] = [
    (
        Listener::Entrance,
        &[ENTRANCE_PLANK],
        Kind::Scenery,
        "cross",
    ),
    (Listener::Exit, &[EXIT_PLANK], Kind::Scenery, "cross"),
    (Listener::Hole, &[LEAKING], Kind::Scenery, "fill"),
    (Listener::Net, &NETS, Kind::Scenery, "inspect"),
    (Listener::RewardNet, &[REWARD_NET], Kind::Scenery, "inspect"),
    (Listener::Barrel, &BARRELS, Kind::Scenery, "climb-on"),
    (
        Listener::EmptyBucket,
        &[FULL_BAIL_BUCKET],
        Kind::Item,
        "empty",
    ),
    (Listener::Bail, &[BAILING_BUCKET], Kind::Item, "bail-with"),
];

/// The clicked node: a scenery or an inventory item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Scenery(Obj),
    Item { id: i32, amount: i32 },
}

/// A listener's handler.
pub fn handle<H: Host>(h: &mut H, listener: Listener, p: &H::P, target: Target) -> Result<bool> {
    match listener {
        Listener::Entrance => {
            if h.fishing_level(p)? < 15 {
                h.dialogue(p, &["You need to be at least level 15 fishing to play."])?;
                return Ok(true);
            }
            h.teleport(p, [2672, 3170, 1])?;
            add_player(h, p)?;
            Ok(true)
        }
        Listener::Exit => {
            h.teleport(p, [2676, 3170, 0])?;
            remove_player(h, p);
            if let Some(s) = h.session_of(p)? {
                remove_first(&mut session(h, s)?.players, p);
            }
            Ok(true)
        }
        Listener::Hole => {
            let Some(s) = h.session_of(p)? else {
                return Ok(false);
            };
            let Target::Scenery(hole) = target else {
                return Err(Error::Binding("fill: not a scenery".into()));
            };
            h.lock(p)?;
            h.run_pulse(
                p,
                PlayerPulse::Fill {
                    session: s,
                    hole,
                    counter: 0,
                },
            )?;
            Ok(true)
        }
        Listener::Net => {
            h.open_dialogue(p, REPAIR_DIALOGUE)?;
            Ok(true)
        }
        Listener::RewardNet => {
            if h.rolls(p)? == 0 {
                h.guilty_dialogue(p, &["I'd better not go stealing other people's fish."])?;
                return Ok(true);
            }
            h.open_dialogue(p, LOOT_DIALOGUE)?;
            Ok(true)
        }
        Listener::Barrel => {
            h.teleport(p, [2672, 3222, 0])?;
            h.dialogue(
                p,
                &[
                    "You climb onto the floating barrel and begin to kick your way to the",
                    "shore.",
                    "You make it to the shore tired and weary.",
                ],
            )?;
            h.default_animations(p)?;
            h.sync(p)?;
            h.clear_logout_listener(p, LOGOUT_KEY)?;
            h.unlock_teleport(p)?;
            Ok(true)
        }
        Listener::EmptyBucket => {
            let Target::Item { id, amount } = target else {
                return Err(Error::Binding("empty: not an item".into()));
            };
            h.lock(p)?;
            h.run_pulse(
                p,
                PlayerPulse::Empty {
                    item: id,
                    amount,
                    counter: 0,
                },
            )?;
            Ok(true)
        }
        Listener::Bail => {
            let Target::Item { id, amount } = target else {
                return Err(Error::Binding("bail-with: not an item".into()));
            };
            let Some(s) = h.session_of(p)? else {
                return Ok(false);
            };
            if !session(h, s)?.is_active {
                return Ok(false);
            }
            if h.player_z(p)? > 0 {
                h.message(p, "You can't scoop water out up here.")?;
                return Ok(true);
            }
            h.lock(p)?;
            h.run_pulse(
                p,
                PlayerPulse::Bail {
                    session: s,
                    item: id,
                    amount,
                    counter: 0,
                },
            )?;
            Ok(true)
        }
    }
}

/// A player pulse's `pulse()`: true when it is done.
pub fn player_pulse<H: Host>(h: &mut H, p: &H::P, pulse: &mut PlayerPulse) -> Result<bool> {
    match pulse {
        PlayerPulse::Fill {
            session: s,
            hole,
            counter,
        } => {
            let at = *counter;
            *counter = counter.wrapping_add(1);
            match at {
                0 => {
                    h.animate(p, 827)?;
                    h.lock(p)?;
                }
                1 => {
                    repair_hole(h, *s, p, *hole)?;
                    h.increment(p, LEAKS_PATCHED)?;
                    h.unlock(p)?;
                }
                2 => return Ok(true),
                _ => {}
            }
            Ok(false)
        }
        PlayerPulse::Empty {
            item,
            amount,
            counter,
        } => {
            let at = *counter;
            *counter = counter.wrapping_add(1);
            match at {
                0 => {
                    h.animate(p, 2450)?;
                }
                1 => {
                    if h.inventory_remove(p, *item, *amount)? {
                        h.inventory_add(p, BAILING_BUCKET, 1)?;
                    }
                    h.unlock(p)?;
                    return Ok(true);
                }
                _ => {}
            }
            Ok(false)
        }
        PlayerPulse::Bail {
            session: s,
            item,
            amount,
            counter,
        } => {
            let at = *counter;
            *counter = counter.wrapping_add(1);
            match at {
                0 => {
                    h.animate(p, 4471)?;
                }
                1 => {
                    if h.inventory_remove(p, *item, *amount)? {
                        if session(h, *s)?.water_amount > 0 {
                            let t = session(h, *s)?;
                            t.water_amount = t.water_amount.wrapping_sub(20);
                            if t.water_amount < 0 {
                                t.water_amount = 0;
                            }
                            h.inventory_add(p, FULL_BAIL_BUCKET, 1)?;
                        } else {
                            h.message(p, "There's no water to remove.")?;
                            h.inventory_add(p, *item, *amount)?;
                        }
                    }
                }
                2 => {
                    h.unlock(p)?;
                    return Ok(true);
                }
                _ => {}
            }
            Ok(false)
        }
    }
}

// --- NetLootDialogue and NetRepairDialogue ---------------------------------

/// The plugin's `open()` (the interpreter has made `d` for the player).
pub fn dialogue_open<H: Host>(h: &mut H, p: &H::P, d: &mut Dialogue) -> Result<bool> {
    match d.key {
        LOOT_DIALOGUE => {
            d.rolls = h.rolls(p)?;
            if d.rolls == 0 {
                return Ok(false);
            }
            h.options(p, "Skip Junk Items?", &["Yes", "No"])?;
            d.stage = 0;
            Ok(true)
        }
        REPAIR_DIALOGUE => {
            d.session = h.session_of(p)?;
            let s = d.session.ok_or(Error::Null)?;
            if session(h, s)?.net_ripped {
                h.dialogue(p, &["The net is ripped and needs repair."])?;
                d.stage = 10;
            } else {
                h.dialogue(p, &["The net is in perfect condition"])?;
                d.stage = 0;
            }
            Ok(true)
        }
        other => Err(Error::Binding(format!("no trawler dialogue {other}"))),
    }
}

/// The plugin's `handle(interfaceId, buttonId)`.
pub fn dialogue_handle<H: Host>(
    h: &mut H,
    p: &H::P,
    d: &mut Dialogue,
    _interface: i32,
    button: i32,
) -> Result<bool> {
    match d.key {
        LOOT_DIALOGUE => {
            let level = h.fishing_level(p)?;
            match button {
                1 => add_loot_and_message(h, p, level, d.rolls, true)?,
                2 => add_loot_and_message(h, p, level, d.rolls, false)?,
                _ => {}
            }
            let level = h.fishing_level(p)?;
            let xp = ((0.015 * f64::from(level)) * f64::from(level)) * f64::from(d.rolls);
            h.add_xp(p, FISHING, xp)?;
            h.remove_rolls(p, "ft-rolls")?;
            h.end_dialogue(p)?;
            Ok(true)
        }
        REPAIR_DIALOGUE => {
            let Some(s) = d.session else {
                return Ok(false);
            };
            let stage = d.stage;
            d.stage = d.stage.wrapping_add(1);
            match stage {
                0 => h.end_dialogue(p)?,
                10 => h.options(p, "Repair the net?", &["Yes", "No"])?,
                11 => {
                    if button == 1 {
                        h.end_dialogue(p)?;
                        repair_net(h, s, p)?;
                    }
                }
                12 => h.end_dialogue(p)?,
                _ => {}
            }
            Ok(true)
        }
        other => Err(Error::Binding(format!("no trawler dialogue {other}"))),
    }
}

// --- TrawlerLoot ------------------------------------------------------------

const JUNK_ITEMS: [i32; 10] = [698, 687, 685, 1469, 689, 688, 697, 686, 1931, 407];
/// `trawlerFish`: id and level, in the original's order.
const TRAWLER_FISH: [(i32, i32); 9] = [
    (389, 81),
    (395, 79),
    (383, 76),
    (371, 50),
    (377, 40),
    (359, 35),
    (321, 15),
    (327, 5),
    (317, 1),
];
const TRAWLER_MISC: [i32; 5] = [987, 985, 405, 2651, 7140];
/// `lootTable`: item id (0 the fish row) and weight.
pub const LOOT_TABLE: [(i32, i32); 15] = [
    (0, 1430),
    (687, 70),
    (1469, 70),
    (689, 70),
    (688, 80),
    (697, 70),
    (685, 60),
    (407, 50),
    (1931, 50),
    (686, 50),
    (987, 7),
    (985, 7),
    (405, 60),
    (2651, 2),
    (7140, 2),
];

/// A `java.util.HashMap<Int, Int>` filled only by `merge(key, 1, Int::plus)`:
/// merge puts a new key at the head of its bin (put appends), and the
/// table walk is bin by bin. Each map here holds at most ten of the fixed
/// ids, below the first resize (twelve entries of sixteen bins).
#[derive(Default)]
struct MergeMap {
    bins: [Vec<(i32, i32)>; 16],
}

impl MergeMap {
    fn merge_one(&mut self, key: i32) {
        let hash = key ^ ((key as u32) >> 16) as i32;
        let bin = &mut self.bins[(hash & 15) as usize];
        match bin.iter_mut().find(|(k, _)| *k == key) {
            Some((_, v)) => *v = v.wrapping_add(1),
            None => bin.insert(0, (key, 1)),
        }
    }
    fn is_empty(&self) -> bool {
        self.bins.iter().all(Vec::is_empty)
    }
    fn entries(&self) -> Vec<(i32, i32)> {
        self.bins.iter().flatten().copied().collect()
    }
}

/// `rollTrawlerFish(fishLevel)`.
fn roll_trawler_fish<H: Host>(h: &mut H, level: i32) -> Result<i32> {
    if TRAWLER_FISH.iter().all(|&(_, l)| l > level) {
        return Err(Error::Binding(
            "rollTrawlerFish: no fish at this level (the original loops forever)".into(),
        ));
    }
    loop {
        for &(id, fish_level) in &TRAWLER_FISH {
            if fish_level > level {
                continue;
            }
            let lo = 0.6133;
            let hi = 0.7852;
            let chance = (f64::from(level) - 15.0) * ((hi - lo) / (99.0 - 15.0)) + lo;
            if h.random_double(0.0, 1.0)? < chance {
                return Ok(id);
            }
        }
    }
}

/// `getLoot(fishLevel, rolls, skipJunk)`: the item ids.
pub fn get_loot<H: Host>(h: &mut H, level: i32, rolls: i32, skip_junk: bool) -> Result<Vec<i32>> {
    let mut loot = Vec::new();
    for _ in 0..rolls.max(0) {
        let id = h.roll_table(&LOOT_TABLE)?;
        if id == 0 {
            loot.push(roll_trawler_fish(h, level)?);
        } else if !skip_junk || !JUNK_ITEMS.contains(&id) {
            loot.push(id);
        }
    }
    Ok(loot)
}

/// `addLootAndMessage(player, fishLevel, rolls, skipJunk)`.
pub fn add_loot_and_message<H: Host>(
    h: &mut H,
    p: &H::P,
    level: i32,
    rolls: i32,
    skip_junk: bool,
) -> Result<()> {
    if rolls < 1 {
        return Ok(());
    }
    let mut maps: [MergeMap; 3] = Default::default();
    for id in get_loot(h, level, rolls, skip_junk)? {
        let index = if TRAWLER_FISH.iter().any(|&(f, _)| f == id) {
            0
        } else if TRAWLER_MISC.contains(&id) {
            1
        } else if JUNK_ITEMS.contains(&id) {
            2
        } else {
            continue;
        };
        maps[index].merge_one(id);
    }
    let ultimate = h.ultimate(p)?;
    for (index, map) in maps.iter().enumerate() {
        if map.is_empty() {
            continue;
        }
        let entries = map.entries();
        for &(id, amount) in &entries {
            if ultimate || !h.add_to_bank(p, id, amount)? {
                let noted = if index == 0 { id.wrapping_add(1) } else { id };
                h.add_item_or_drop(p, noted, amount)?;
            }
        }
        let prefix = match index {
            0 => "Fish: ",
            1 => "Misc: ",
            _ => "Junk: ",
        };
        let mut text = String::from(prefix);
        for (n, &(id, amount)) in entries.iter().enumerate() {
            if n > 0 {
                text.push_str(", ");
            }
            text.push_str(&format!("{}: {amount}", h.item_name(id)?));
        }
        text.push('.');
        let lines = crate::world::content_api::ui::split_lines(&text, 85)
            .map_err(|e| Error::Binding(format!("splitLines: {e:?}")))?;
        for line in lines {
            h.message(p, &line)?;
        }
    }
    if !ultimate {
        h.message(p, &colorize("%RYour reward has been sent to your bank:"))?;
    }
    Ok(())
}
