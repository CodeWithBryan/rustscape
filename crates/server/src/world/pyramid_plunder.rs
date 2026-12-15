//! Pyramid Plunder (`content.minigame.pyramidplunder`): PyramidPlunderMinigame
//! (its InteractionListener handlers and their pulses, its TickListener and
//! LogoutListener members, `join`), PlunderUtils, PlunderData (the shared
//! state and its initialiser), GuardianMummyDialogue and TarikDialogue
//! (`content.region.desert.sophanem.dialogue`: the "tarik-spoken-to"
//! attribute the pyramid's entrances check).
//!
//! Differential corpus: `fixtures/pyramid-plunder` (oracle/pyramid-plunder),
//! replayed by `tests/pyramid_plunder.rs` over these functions with the
//! oracle's declared state. Every outside call is a [`Host`] method;
//! PlunderData is the host's [`Data`].
//!
//! Not here: PyramidPlunderMummyNPC and PyramidPlunderSwarmNPC (the
//! sarcophagus's and the chest's attackers) are a host call
//! ([`Host::spawn_attacker`]); PharaohSceptre, SimonScepterInteraction and
//! RechargeSceptre are not ported.

/// The scanned classes.
pub const CLASS: &str = "content.minigame.pyramidplunder.PyramidPlunderMinigame";
pub const DIALOGUE_CLASS: &str = "content.minigame.pyramidplunder.GuardianMummyDialogue";
pub const TARIK_DIALOGUE_CLASS: &str = "content.region.desert.sophanem.dialogue.TarikDialogue";
/// The leave-tomb DialogueFile (an anonymous object of the 10th lambda).
pub const LEAVE_FILE_CLASS: &str =
    "content.minigame.pyramidplunder.PyramidPlunderMinigame$defineListeners$10$1";
/// `runTask`'s pulse.
pub const TASK_CLASS: &str = "core.api.ContentAPIKt$runTask$1";

/// The skills the minigame reads.
pub const THIEVING: i32 = 17;
pub const STRENGTH: i32 = 2;

/// `defineListeners`' animations.
pub const CHECK_ANIM: i32 = 3572;
pub const URN_CHECK: i32 = 4340;
pub const URN_BIT: i32 = 4341;
pub const URN_SUCCESS: i32 = 4342;
pub const PUSH_LID_START: i32 = 4343;
pub const PUSH_LID_LOOP: i32 = 4344;
pub const PUSH_LID_FINISH: i32 = 4345;
pub const CHARM_ANIM: i32 = 1877;
pub const OPEN_CHEST_ANIM: i32 = 536;
pub const SPEAR_OBJ_ANIM: i32 = 459;
pub const SNAKE_URN_ANIM: i32 = 4335;

/// The scenery and NPC ids the listeners are registered on.
pub const SPEARTRAP: i32 = 16517;
pub const SEALED_URNS: [i32; 3] = [16501, 16502, 16503];
pub const OPEN_URNS: [i32; 3] = [16505, 16506, 16507];
pub const SNAKE_URNS: [i32; 3] = [16509, 16510, 16511];
pub const CHARMED_SNAKES: [i32; 3] = [16513, 16514, 16515];
pub const ENTRANCES: [i32; 4] = [16484, 16487, 16490, 16493];
pub const SARCOPHAGUS: i32 = 16495;
pub const GRAND_GOLD_CHEST: i32 = 16473;
pub const TOMB_DOOR: i32 = 16475;
pub const LEAVE_DOOR: i32 = 16458;
pub const EXIT_DOOR: i32 = 16459;
pub const GUARDIAN_MUMMY: i32 = 4476;
/// `NPCs.TARIK_4478` (TarikDialogue's id).
pub const TARIK: i32 = 4478;

/// Items.
pub const SNAKE_CHARM: i32 = 4605;
pub const LOCKPICK: i32 = 1523;
pub const SCEPTRE: i32 = 9050;
/// `Components.NTK_OVERLAY_428`.
pub const OVERLAY: i32 = 428;

pub type Loc = [i32; 3];
/// Where the minigame throws a player out (and logout puts them).
pub const OUTSIDE: Loc = [3288, 2802, 0];
/// `GUARDIAN_ROOM`, `EMPTY_ROOM`.
pub const GUARDIAN_ROOM: Loc = [1968, 4420, 2];
pub const EMPTY_ROOM: Loc = [1934, 4450, 2];
/// `PlunderData.mummy`'s location.
pub const MUMMY_SPAWN: Loc = [1968, 4428, 2];

/// `PlunderData.doorVarbits`, `pyramidEntranceVarbits`.
pub const DOOR_VARBITS: [i32; 4] = [2366, 2367, 2368, 2369];
pub const ENTRANCE_VARBITS: [i32; 4] = [2371, 2372, 2373, 2374];
/// `PlunderData.artifacts`: pottery and ivory, stone, gold.
pub const ARTIFACTS: [[i32; 3]; 3] = [[9026, 9032, 9036], [9030, 9038, 9042], [9028, 9034, 9040]];
/// `checkEntranceSwitch`'s period, `60000 * 15`.
pub const SWITCH_PERIOD: i64 = 60_000 * 15;

/// A spear trap's direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dir {
    North,
    South,
    East,
    West,
}

/// `PlunderRoom(room, entrance, mummyLoc, spearDirection)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Room {
    pub room: i32,
    pub entrance: Loc,
    pub mummy: Loc,
    pub spear: Dir,
}
const fn room(room: i32, entrance: Loc, mummy: Loc, spear: Dir) -> Room {
    Room {
        room,
        entrance,
        mummy,
        spear,
    }
}
/// `PlunderData.rooms`.
pub const ROOMS: [Room; 8] = [
    room(1, [1927, 4477, 0], [1929, 4469, 0], Dir::South),
    room(2, [1954, 4477, 0], [1955, 4467, 0], Dir::South),
    room(3, [1977, 4471, 0], [1975, 4458, 0], Dir::South),
    room(4, [1927, 4453, 0], [1937, 4454, 0], Dir::East),
    room(5, [1965, 4444, 0], [1955, 4449, 0], Dir::West),
    room(6, [1927, 4424, 0], [1925, 4433, 0], Dir::North),
    room(7, [1943, 4421, 0], [1950, 4427, 0], Dir::North),
    room(8, [1974, 4420, 0], [1971, 4431, 0], Dir::North),
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// A NullPointerException (`!!` on a missing room, a missing definition).
    Null,
    /// An ArrayIndexOutOfBoundsException.
    Index,
    /// A failure of the binding (a refusal in the live world).
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

/// A JDK `HashMap` keyed by objects with the given identity hashes, as far
/// as its iteration order goes: insertion order (a re-put keeps the
/// entry's place), sorted by bucket in a table that never shrinks. Tree
/// bins are not modelled (eight or more players colliding in one bucket).
#[derive(Clone, Debug)]
pub struct JavaMap<K> {
    entries: Vec<(K, i32, i32)>,
    capacity: usize,
}
impl<K> Default for JavaMap<K> {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
            capacity: 16,
        }
    }
}
impl<K: PartialEq + Clone> JavaMap<K> {
    pub fn get(&self, key: &K) -> Option<i32> {
        self.entries
            .iter()
            .find(|(k, _, _)| k == key)
            .map(|(_, _, v)| *v)
    }
    pub fn put(&mut self, key: K, hash: i32, value: i32) {
        if let Some(entry) = self.entries.iter_mut().find(|(k, _, _)| *k == key) {
            entry.2 = value;
            return;
        }
        self.entries.push((key, hash, value));
        while self.entries.len() as f64 > self.capacity as f64 * 0.75 {
            self.capacity *= 2;
        }
    }
    pub fn remove(&mut self, key: &K) {
        self.entries.retain(|(k, _, _)| k != key);
    }
    pub fn clear(&mut self) {
        self.entries.clear();
    }
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
    /// The entries in the map's iteration order.
    pub fn iter(&self) -> Vec<(K, i32)> {
        let capacity = self.capacity;
        let bucket = |h: i32| ((h ^ ((h as u32) >> 16) as i32) as u32 as usize) & (capacity - 1);
        let mut order: Vec<&(K, i32, i32)> = self.entries.iter().collect();
        order.sort_by_key(|(_, h, _)| bucket(*h));
        order.into_iter().map(|(k, _, v)| (k.clone(), *v)).collect()
    }
}

/// `PlunderData`: the shared state of every game.
#[derive(Clone, Debug)]
pub struct Data<P> {
    /// `players`, in order.
    pub players: Vec<P>,
    /// `playerLocations`: the room number of each player.
    pub locations: JavaMap<P>,
    /// `timeLeft`.
    pub time_left: JavaMap<P>,
    /// `doors`: each room's exit door varbit.
    pub doors: [i32; 8],
    pub current_entrance: i32,
    pub next_entrance_switch: i64,
}
impl<P> Data<P> {
    /// The initialiser's values, `currentEntrance` given.
    pub fn new(current_entrance: i32) -> Self {
        Self {
            players: Vec::new(),
            locations: JavaMap::default(),
            time_left: JavaMap::default(),
            doors: [DOOR_VARBITS[0]; 8],
            current_entrance,
            next_entrance_switch: 0,
        }
    }
}

/// The FacialExpressions GuardianMummyDialogue and TarikDialogue name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Expr {
    OldNotInterested,
    HalfAsking,
    Neutral,
    Friendly,
    Annoyed,
    Worried,
    HalfWorried,
    HalfThinking,
    Thinking,
    Happy,
    Laugh,
    Suspicious,
}
impl Expr {
    pub const fn name(self) -> &'static str {
        match self {
            Self::OldNotInterested => "OLD_NOT_INTERESTED",
            Self::HalfAsking => "HALF_ASKING",
            Self::Neutral => "NEUTRAL",
            Self::Friendly => "FRIENDLY",
            Self::Annoyed => "ANNOYED",
            Self::Worried => "WORRIED",
            Self::HalfWorried => "HALF_WORRIED",
            Self::HalfThinking => "HALF_THINKING",
            Self::Thinking => "THINKING",
            Self::Happy => "HAPPY",
            Self::Laugh => "LAUGH",
            Self::Suspicious => "SUSPICIOUS",
        }
    }
}

/// Which of the two attackers a container wakes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Attacker {
    /// PyramidPlunderMummyNPC (the sarcophagus).
    Mummy,
    /// PyramidPlunderSwarmNPC (the grand gold chest).
    Swarm,
}

/// What `openDialogue` opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Open {
    /// `openDialogue(player, NPCs.GUARDIAN_MUMMY_4476)`.
    Key(i32),
    /// The leave-tomb DialogueFile.
    LeaveFile,
}

/// The scenery a handler or a pulse was given: its id, location and the
/// host's node.
#[derive(Clone, Debug, PartialEq)]
pub struct Scenery<N> {
    pub id: i32,
    pub location: Loc,
    pub node: N,
}

/// `runTask`'s lambdas.
#[derive(Clone, Debug, PartialEq)]
pub enum Task<N> {
    /// A sealed or snake urn's "search".
    UrnSearch(Scenery<N>),
    /// "check for snakes".
    CheckSnakes(Scenery<N>),
    /// "charm snake".
    Charm(Scenery<N>),
    /// A charmed snake urn's "search".
    CharmedSearch(Scenery<N>),
    /// The sarcophagus's reward, after the lid.
    Sarcophagus(Scenery<N>),
    /// The grand gold chest's "search".
    Chest(Scenery<N>),
    /// The tomb door's "pick-lock" with its rate.
    Door(Scenery<N>, i32),
    /// `rollSceptre`'s sceptre.
    Sceptre,
}

/// The pulses the minigame runs on the player's pulse manager.
#[derive(Clone, Debug, PartialEq)]
pub enum Pulse<N> {
    /// The spear trap's `Pulse(duration)`.
    Spear { trap: Scenery<N>, duration: i32 },
    /// The sarcophagus lid's `Pulse(2)`, with the strength read before it.
    Lid { lid: Scenery<N>, strength: i32 },
    /// An entrance's `Pulse(duration)`.
    Entrance { door: Scenery<N>, duration: i32 },
    /// `runTask(player, delay) { ... }` (repeatTimes 1).
    Task {
        task: Task<N>,
        delay: i32,
        cycles: i32,
    },
}
impl<N> Pulse<N> {
    pub fn delay(&self) -> i32 {
        match self {
            Self::Spear { duration, .. } | Self::Entrance { duration, .. } => *duration,
            Self::Lid { .. } => 2,
            Self::Task { delay, .. } => *delay,
        }
    }
    pub const fn class(&self) -> &'static str {
        match self {
            Self::Spear { .. } => {
                "content.minigame.pyramidplunder.PyramidPlunderMinigame$defineListeners$1$1"
            }
            Self::Lid { .. } => {
                "content.minigame.pyramidplunder.PyramidPlunderMinigame$defineListeners$7$1"
            }
            Self::Entrance { .. } => {
                "content.minigame.pyramidplunder.PyramidPlunderMinigame$defineListeners$11$1"
            }
            Self::Task { .. } => TASK_CLASS,
        }
    }
}

/// The listener handlers, by `defineListeners` lambda.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Handler {
    Spear,
    UrnSearch,
    CheckSnakes,
    Charm,
    CharmedSearch,
    Looted,
    Sarcophagus,
    Chest,
    PickLock,
    Leave,
    Entrance,
    Exit,
    StartMinigame,
}
impl Handler {
    /// The Kotlin lambda's class.
    pub fn lambda(self) -> String {
        let n = match self {
            Self::Spear => 1,
            Self::UrnSearch => 2,
            Self::CheckSnakes => 3,
            Self::Charm => 4,
            Self::CharmedSearch => 5,
            Self::Looted => 6,
            Self::Sarcophagus => 7,
            Self::Chest => 8,
            Self::PickLock => 9,
            Self::Leave => 10,
            Self::Entrance => 11,
            Self::Exit => 12,
            Self::StartMinigame => 13,
        };
        format!("{CLASS}$defineListeners${n}")
    }
}

/// The registration's interaction type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Scenery,
    Npc,
}

/// `defineListeners`' `on` calls, in order: (ids, type, option, handler).
pub fn registrations() -> Vec<(Vec<i32>, Kind, &'static str, Handler)> {
    let cat = |a: &[i32], b: &[i32]| [a, b].concat();
    vec![
        (vec![SPEARTRAP], Kind::Scenery, "pass", Handler::Spear),
        (
            cat(&SEALED_URNS, &SNAKE_URNS),
            Kind::Scenery,
            "search",
            Handler::UrnSearch,
        ),
        (
            SEALED_URNS.to_vec(),
            Kind::Scenery,
            "check for snakes",
            Handler::CheckSnakes,
        ),
        (
            SNAKE_URNS.to_vec(),
            Kind::Scenery,
            "charm snake",
            Handler::Charm,
        ),
        (
            CHARMED_SNAKES.to_vec(),
            Kind::Scenery,
            "search",
            Handler::CharmedSearch,
        ),
        (OPEN_URNS.to_vec(), Kind::Scenery, "search", Handler::Looted),
        (
            vec![SARCOPHAGUS],
            Kind::Scenery,
            "open",
            Handler::Sarcophagus,
        ),
        (
            vec![GRAND_GOLD_CHEST],
            Kind::Scenery,
            "search",
            Handler::Chest,
        ),
        (
            vec![TOMB_DOOR],
            Kind::Scenery,
            "pick-lock",
            Handler::PickLock,
        ),
        (
            vec![LEAVE_DOOR],
            Kind::Scenery,
            "leave tomb",
            Handler::Leave,
        ),
        (
            ENTRANCES.to_vec(),
            Kind::Scenery,
            "search",
            Handler::Entrance,
        ),
        (vec![EXIT_DOOR], Kind::Scenery, "leave tomb", Handler::Exit),
        (
            vec![GUARDIAN_MUMMY],
            Kind::Npc,
            "start-minigame",
            Handler::StartMinigame,
        ),
    ]
}

/// Every call the minigame makes outside itself, for a player `P` and a
/// scenery node `N`. PlunderData is [`Host::data`].
pub trait Host {
    type P: Clone + PartialEq;
    type N: Clone;
    /// PlunderData.
    fn data(&mut self) -> &mut Data<Self::P>;
    /// The player's identity hash code (PlunderData's HashMap keys).
    fn hash(&mut self, p: &Self::P) -> i32;

    /// `player.location`.
    fn location(&mut self, p: &Self::P) -> Result<Loc>;
    /// `player.location = location` (logout).
    fn set_location(&mut self, p: &Self::P, location: Loc) -> Result<()>;
    /// `player.skills.getStaticLevel(skill)`.
    fn static_level(&mut self, p: &Self::P, skill: i32) -> Result<i32>;
    /// ContentAPI `getDynLevel`.
    fn dyn_level(&mut self, p: &Self::P, skill: i32) -> Result<i32>;
    /// `player.walkingQueue.reset()`.
    fn walk_reset(&mut self, p: &Self::P) -> Result<()>;
    /// `player.walkingQueue.addPath(x, y)`.
    fn add_path(&mut self, p: &Self::P, x: i32, y: i32) -> Result<()>;
    /// `player.faceLocation(location)`.
    fn face_location(&mut self, p: &Self::P, location: Loc) -> Result<()>;
    /// `player.username`.
    fn username(&mut self, p: &Self::P) -> Result<String>;
    /// `player.interfaceManager.openOverlay(Component(id))`.
    fn open_overlay(&mut self, p: &Self::P, id: i32) -> Result<()>;
    /// `player.interfaceManager.closeOverlay()`.
    fn close_overlay(&mut self, p: &Self::P) -> Result<()>;
    /// `player.packetDispatch.resetInterface(id)`.
    fn reset_interface(&mut self, p: &Self::P, id: i32) -> Result<()>;
    /// `pulseManager.run(pulse)` (the STANDARD type).
    fn run_pulse(&mut self, p: &Self::P, pulse: Pulse<Self::N>) -> Result<()>;
    /// The scenery definition's `varbitID`.
    fn varbit_id(&mut self, scenery: &Scenery<Self::N>) -> Result<i32>;

    /// ContentAPI `sendDialogue(player, message)`.
    fn send_dialogue(&mut self, p: &Self::P, message: &str) -> Result<()>;
    /// ContentAPI `sendMessage`.
    fn send_message(&mut self, p: &Self::P, message: &str) -> Result<()>;
    /// ContentAPI `sendNews`.
    fn send_news(&mut self, message: &str) -> Result<()>;
    /// ContentAPI `animationDuration(Animation(id))`.
    fn animation_duration(&mut self, id: i32) -> Result<i32>;
    /// ContentAPI `animate(player, id)`.
    fn animate(&mut self, p: &Self::P, id: i32) -> Result<()>;
    /// ContentAPI `rewardXP`.
    fn reward_xp(&mut self, p: &Self::P, skill: i32, amount: f64) -> Result<()>;
    /// ContentAPI `impact(player, amount)`.
    fn impact(&mut self, p: &Self::P, amount: i32) -> Result<()>;
    /// ContentAPI `sendChat(player, message)`.
    fn send_chat(&mut self, p: &Self::P, message: &str) -> Result<()>;
    /// ContentAPI `animateScenery(obj, id)`.
    fn animate_scenery(&mut self, scenery: &Scenery<Self::N>, id: i32) -> Result<()>;
    /// ContentAPI `lock(player, ticks)`.
    fn lock(&mut self, p: &Self::P, ticks: i32) -> Result<()>;
    /// ContentAPI `applyPoison(player, player, severity)`.
    fn apply_poison(&mut self, p: &Self::P, severity: i32) -> Result<()>;
    /// ContentAPI `addItemOrDrop(player, id)`.
    fn add_item_or_drop(&mut self, p: &Self::P, id: i32) -> Result<()>;
    /// ContentAPI `setVarbit(player, id, value)`.
    fn set_varbit(&mut self, p: &Self::P, id: i32, value: i32) -> Result<()>;
    /// ContentAPI `setVarp(player, index, value)`.
    fn set_varp(&mut self, p: &Self::P, index: i32, value: i32) -> Result<()>;
    /// ContentAPI `inInventory(player, id)`.
    fn in_inventory(&mut self, p: &Self::P, id: i32) -> Result<bool>;
    /// ContentAPI `teleport(player, location)`.
    fn teleport(&mut self, p: &Self::P, location: Loc) -> Result<()>;
    /// ContentAPI `getAttribute(player, key, false)`.
    fn attribute(&mut self, p: &Self::P, key: &str) -> Result<bool>;
    /// ContentAPI `setAttribute(player, key, true)`.
    fn set_attribute(&mut self, p: &Self::P, key: &str) -> Result<()>;
    /// ContentAPI `getAttribute(player, key, default)` of a Location.
    fn location_attribute(&mut self, p: &Self::P, key: &str, default: Loc) -> Result<Loc>;
    /// ContentAPI `setAttribute(player, key, location)`.
    fn set_location_attribute(&mut self, p: &Self::P, key: &str, value: Loc) -> Result<()>;
    /// ContentAPI `openDialogue(player, dialogue)`: the interpreter's close,
    /// then the key's plugin or the file opened.
    fn open_dialogue(&mut self, p: &Self::P, dialogue: Open) -> Result<()>;
    /// `new PyramidPlunder{Mummy,Swarm}NPC(location, player)`, then
    /// `isRespawn = false`, `init()` and `attack(player)`.
    fn spawn_attacker(&mut self, kind: Attacker, p: &Self::P, location: Loc) -> Result<()>;

    /// `RandomFunction.RANDOM.nextInt(bound)`.
    fn next_int(&mut self, bound: i32) -> Result<i32>;
    /// `RandomFunction.RANDOM.nextDouble()`.
    fn next_double(&mut self) -> Result<f64>;
    /// Kotlin's `Random.Default.nextInt(bound)` (`Array.random()`).
    fn kotlin_random(&mut self, bound: i32) -> Result<i32>;
    /// `System.currentTimeMillis()`.
    fn now_millis(&mut self) -> Result<i64>;
}

/// A dialogue's calls on its interpreter.
pub trait Talk: Host {
    /// `npcl(expr, msg)`.
    fn npcl(&mut self, p: &Self::P, expr: Expr, msg: &str) -> Result<()>;
    /// `playerl(expr, msg)`.
    fn playerl(&mut self, p: &Self::P, expr: Expr, msg: &str) -> Result<()>;
    /// `interpreter.sendOptions(title, options)`.
    fn send_options(&mut self, p: &Self::P, title: &str, options: &[&str]) -> Result<()>;
    /// The plugin's or the file's `end()`: the interpreter's close.
    fn end(&mut self, p: &Self::P) -> Result<()>;
}

// ---- RandomFunction ----

/// `RandomFunction.random(maxValue)`.
pub fn random<H: Host + ?Sized>(h: &mut H, max_value: i32) -> Result<i32> {
    if max_value <= 0 {
        return Ok(0);
    }
    h.next_int(max_value)
}
/// `RandomFunction.random(a, b)`.
pub fn random_range<H: Host + ?Sized>(h: &mut H, a: i32, b: i32) -> Result<i32> {
    let n = b.wrapping_sub(a).wrapping_abs();
    Ok(a.min(b) + if n == 0 { 0 } else { random(h, n)? })
}
/// `RandomFunction.roll(chance)`.
pub fn roll<H: Host + ?Sized>(h: &mut H, chance: i32) -> Result<bool> {
    if chance <= 1 {
        return Ok(true);
    }
    Ok(random(h, chance)? == 1)
}
/// Kotlin's `array.random()`.
fn pick<H: Host + ?Sized>(h: &mut H, values: &[i32]) -> Result<i32> {
    let i = h.kotlin_random(values.len() as i32)?;
    values.get(i as usize).copied().ok_or(Error::Index)
}

const fn transform(l: Loc, dx: i32, dy: i32) -> Loc {
    [l[0] + dx, l[1] + dy, l[2]]
}

// ---- PlunderData's initialiser ----

/// PlunderData's initialiser: the guardian mummy (`NPC(4476, ...)`,
/// `isNeverWalks = true`, `init()`) through `mummy`, and the first
/// entrance (`pyramidEntranceVarbits.random()`).
pub fn initial_entrance<H: Host + ?Sized>(h: &mut H) -> Result<i32> {
    pick(h, &ENTRANCE_VARBITS)
}

// ---- PlunderUtils ----

pub fn has_player<H: Host + ?Sized>(h: &mut H, p: &H::P) -> bool {
    h.data().locations.get(p).is_some()
}

pub fn register_player<H: Host + ?Sized>(h: &mut H, p: &H::P) {
    let hash = h.hash(p);
    let data = h.data();
    data.players.push(p.clone());
    data.time_left.put(p.clone(), hash, 500);
}

pub fn unregister_player<H: Host + ?Sized>(h: &mut H, p: &H::P) {
    let data = h.data();
    if let Some(at) = data.players.iter().position(|q| q == p) {
        data.players.remove(at);
    }
    data.locations.remove(p);
    data.time_left.remove(p);
}

/// `expel(player, summonMummy)`.
pub fn expel<H: Host + ?Sized>(h: &mut H, p: &H::P, summon_mummy: bool) -> Result<()> {
    h.teleport(p, OUTSIDE)?;
    unregister_player(h, p);
    reset_overlay(h, p)?;
    reset_object_varbits(h, p)?;
    if !summon_mummy {
        h.send_dialogue(
            p,
            "You've run out of time and the guardian mummy has thrown you out.",
        )
    } else {
        h.send_dialogue(p, "You've been expelled by the guardian mummy.")
    }
}

/// `decrementTimeRemaining()`: the players whose time was up.
pub fn decrement_time_remaining<H: Host + ?Sized>(h: &mut H) -> Result<Vec<H::P>> {
    let mut times_up = Vec::new();
    for (p, left) in h.data().time_left.iter() {
        if left <= 0 {
            times_up.push(p.clone());
        }
        let hash = h.hash(&p);
        h.data().time_left.put(p.clone(), hash, left - 1);
        update_overlay(h, &p)?;
    }
    Ok(times_up)
}

/// `getRoom(player)`.
pub fn get_room<H: Host + ?Sized>(h: &mut H, p: &H::P) -> Option<Room> {
    let number = h.data().locations.get(p)?;
    Some(ROOMS[(number - 1) as usize])
}
fn room_of<H: Host + ?Sized>(h: &mut H, p: &H::P) -> Result<Room> {
    get_room(h, p).ok_or(Error::Null)
}

/// `loadNextRoom(player)`.
pub fn load_next_room<H: Host + ?Sized>(h: &mut H, p: &H::P) -> Result<()> {
    let current = get_room(h, p);
    let next = match current {
        None => ROOMS[0],
        Some(room) => *ROOMS.get(room.room as usize).ok_or(Error::Index)?,
    };
    let occupied = h
        .data()
        .locations
        .iter()
        .iter()
        .any(|(_, number)| *number == next.room);
    if !occupied {
        let door = pick(h, &DOOR_VARBITS)?;
        h.data().doors[(next.room - 1) as usize] = door;
    }
    h.teleport(p, next.entrance)?;
    let hash = h.hash(p);
    h.data().locations.put(p.clone(), hash, next.room);
    Ok(())
}

/// `getRoomLevel(player)`.
pub fn room_level<H: Host + ?Sized>(h: &mut H, p: &H::P) -> Result<i32> {
    Ok(11 + 10 * room_of(h, p)?.room)
}

/// `getSpearDestination(player)`.
pub fn spear_destination<H: Host + ?Sized>(h: &mut H, p: &H::P) -> Result<Loc> {
    let room = room_of(h, p)?;
    let location = h.location(p)?;
    Ok(match room.spear {
        Dir::North => transform(location, 0, 3),
        Dir::South => transform(location, 0, -3),
        Dir::West => transform(location, -3, 0),
        Dir::East => transform(location, 3, 0),
    })
}

const CHECK_XP: [f64; 8] = [20.0, 30.0, 50.0, 70.0, 100.0, 150.0, 225.0, 275.0];
const LOOT_XP: [f64; 8] = [60.0, 90.0, 150.0, 215.0, 300.0, 450.0, 675.0, 825.0];
fn table(values: &[f64; 8], room: i32) -> f64 {
    values.get((room - 1) as usize).copied().unwrap_or(0.0)
}

/// `getUrnXp(player, check)`.
pub fn urn_xp<H: Host + ?Sized>(h: &mut H, p: &H::P, check: bool) -> Result<f64> {
    let room = room_of(h, p)?.room;
    Ok(table(if check { &CHECK_XP } else { &LOOT_XP }, room))
}

/// `resetObjectVarbits(player)`.
pub fn reset_object_varbits<H: Host + ?Sized>(h: &mut H, p: &H::P) -> Result<()> {
    h.set_varp(p, 821, 0)?;
    h.set_varp(p, 820, 0)?;
    for varbit in DOOR_VARBITS {
        h.set_varbit(p, varbit, 0)?;
    }
    Ok(())
}

/// `openOverlay(player)`.
pub fn open_overlay<H: Host + ?Sized>(h: &mut H, p: &H::P) -> Result<()> {
    h.open_overlay(p, OVERLAY)?;
    update_overlay(h, p)
}

/// `updateOverlay(player)`.
pub fn update_overlay<H: Host + ?Sized>(h: &mut H, p: &H::P) -> Result<()> {
    let left = h.data().time_left.get(p).unwrap_or(0);
    h.set_varbit(p, 2375, 500 - left)?;
    let room = room_of(h, p)?.room;
    h.set_varbit(p, 2376, 11 + room * 10)?;
    let room = room_of(h, p)?.room;
    h.set_varbit(p, 2377, room)
}

/// `resetOverlay(player)`.
pub fn reset_overlay<H: Host + ?Sized>(h: &mut H, p: &H::P) -> Result<()> {
    h.set_varbit(p, 2375, 0)?;
    h.reset_interface(p, OVERLAY)?;
    h.close_overlay(p)
}

/// `getDoor(player)`.
pub fn get_door<H: Host + ?Sized>(h: &mut H, p: &H::P) -> i32 {
    match get_room(h, p) {
        None => -1,
        Some(room) => h.data().doors[(room.room - 1) as usize],
    }
}

/// `rollSceptre(player)`.
pub fn roll_sceptre<H: Host + ?Sized>(h: &mut H, p: &H::P) -> Result<bool> {
    let room = room_of(h, p)?.room;
    let chance = match room {
        1 => 1500,
        2 => 1350,
        3 => 1250,
        4 => 1150,
        _ => 1000,
    };
    if roll(h, chance)? {
        expel(h, p, true)?;
        run_task(h, p, Task::Sceptre, 2)?;
        return Ok(true);
    }
    Ok(false)
}

/// `getSarcophagusXp(player)`.
pub fn sarcophagus_xp<H: Host + ?Sized>(h: &mut H, p: &H::P) -> Result<f64> {
    let room = room_of(h, p)?.room;
    Ok(table(&CHECK_XP, room))
}

/// `getChestXp(player)`.
pub fn chest_xp<H: Host + ?Sized>(h: &mut H, p: &H::P) -> Result<f64> {
    if get_room(h, p).is_none() {
        expel(h, p, false)?;
        return Ok(0.0);
    }
    let room = room_of(h, p)?.room;
    Ok(table(&LOOT_XP, room) * 0.66)
}

/// `getDoorXp(player, lockpick)`.
pub fn door_xp<H: Host + ?Sized>(h: &mut H, p: &H::P, lockpick: bool) -> f64 {
    let Some(room) = get_room(h, p) else {
        return 0.0;
    };
    let mut reward = table(&LOOT_XP, room.room) * 0.66;
    if lockpick {
        reward /= 2.0;
    }
    reward
}

/// `rollArtifact(player, tier)`.
pub fn roll_artifact<H: Host + ?Sized>(h: &mut H, p: &H::P, tier: i32) -> Result<i32> {
    let room = room_of(h, p)?.room;
    let divisor = (room * 2) * (tier * 35);
    let gold_rate = f64::from(divisor) / 650.0;
    let stone_rate = f64::from(divisor) / 250.0;
    let roll = h.next_double()?;
    if gold_rate > roll {
        return pick(h, &ARTIFACTS[2]);
    }
    if stone_rate > roll {
        return pick(h, &ARTIFACTS[1]);
    }
    pick(h, &ARTIFACTS[0])
}

/// `checkEntranceSwitch()`.
pub fn check_entrance_switch<H: Host + ?Sized>(h: &mut H) -> Result<()> {
    let now = h.now_millis()?;
    if now > h.data().next_entrance_switch {
        let entrance = pick(h, &ENTRANCE_VARBITS)?;
        h.data().current_entrance = entrance;
        let now = h.now_millis()?;
        h.data().next_entrance_switch = now + SWITCH_PERIOD;
    }
    Ok(())
}

/// `checkEntrance(door)`.
pub fn check_entrance<H: Host + ?Sized>(h: &mut H, door: &Scenery<H::N>) -> Result<bool> {
    Ok(h.varbit_id(door)? == h.data().current_entrance)
}

/// `rollUrnSuccess(player, charmed)`.
pub fn roll_urn_success<H: Host + ?Sized>(h: &mut H, p: &H::P, charmed: bool) -> Result<bool> {
    let level = h.dyn_level(p, THIEVING)?;
    let Some(room) = get_room(h, p) else {
        return Ok(false);
    };
    Ok(random(h, level)? > room.room * if charmed { 2 } else { 4 })
}

// ---- PyramidPlunderMinigame ----

/// `runTask(player, delay) { task }`.
fn run_task<H: Host + ?Sized>(h: &mut H, p: &H::P, task: Task<H::N>, delay: i32) -> Result<()> {
    h.run_pulse(
        p,
        Pulse::Task {
            task,
            delay,
            cycles: 1,
        },
    )
}

/// `tick()`.
pub fn tick<H: Host + ?Sized>(h: &mut H) -> Result<()> {
    let expelled = decrement_time_remaining(h)?;
    for p in expelled {
        expel(h, &p, false)?;
    }
    check_entrance_switch(h)
}

/// `logout(player)`.
pub fn logout<H: Host + ?Sized>(h: &mut H, p: &H::P) -> Result<()> {
    if has_player(h, p) {
        h.set_location(p, OUTSIDE)?;
        unregister_player(h, p);
    }
    Ok(())
}

/// `PyramidPlunderMinigame.join(player)`.
pub fn join<H: Host + ?Sized>(h: &mut H, p: &H::P) -> Result<()> {
    if has_player(h, p) {
        return h.send_message(
            p,
            "[PLUNDER] You should never see this message. Please report this.",
        );
    }
    register_player(h, p);
    load_next_room(h, p)?;
    open_overlay(h, p)
}

/// A handler of `defineListeners` on its node: always true.
///
/// `node` is the scenery of a scenery handler; the NPC handler
/// ("start-minigame") reads none.
pub fn handle<H: Host + ?Sized>(
    h: &mut H,
    handler: Handler,
    p: &H::P,
    node: Option<&Scenery<H::N>>,
) -> Result<bool> {
    if handler == Handler::StartMinigame {
        if !h.attribute(p, "pp:mummy-spoken-to")? {
            h.open_dialogue(p, Open::Key(GUARDIAN_MUMMY))?;
            return Ok(true);
        }
        join(h, p)?;
        return Ok(true);
    }
    let node = node.ok_or(Error::Null)?;
    match handler {
        Handler::Spear => spear(h, p, node),
        Handler::UrnSearch => {
            urn_open(h, p, node)?;
            run_task(h, p, Task::UrnSearch(node.clone()), 1)?;
            Ok(true)
        }
        Handler::CheckSnakes => {
            urn_open(h, p, node)?;
            run_task(h, p, Task::CheckSnakes(node.clone()), 1)?;
            Ok(true)
        }
        Handler::Charm => {
            if !h.in_inventory(p, SNAKE_CHARM)? {
                h.send_message(p, "You need a snake charm to charm a snake.")?;
                return Ok(true);
            }
            h.lock(p, 2)?;
            h.animate(p, CHARM_ANIM)?;
            run_task(h, p, Task::Charm(node.clone()), 1)?;
            Ok(true)
        }
        Handler::CharmedSearch => {
            urn_open(h, p, node)?;
            run_task(h, p, Task::CharmedSearch(node.clone()), 1)?;
            Ok(true)
        }
        Handler::Looted => {
            h.send_message(p, "You've already looted this urn.")?;
            Ok(true)
        }
        Handler::Sarcophagus => {
            if get_room(h, p).is_none() {
                expel(h, p, false)?;
                return Ok(true);
            }
            h.send_message(p, "You attempt to push open the massive lid.")?;
            let strength = h.dyn_level(p, STRENGTH)?;
            h.animate(p, PUSH_LID_START)?;
            h.run_pulse(
                p,
                Pulse::Lid {
                    lid: node.clone(),
                    strength,
                },
            )?;
            Ok(true)
        }
        Handler::Chest => {
            if get_room(h, p).is_none() {
                expel(h, p, false)?;
                return Ok(true);
            }
            h.animate(p, OPEN_CHEST_ANIM)?;
            run_task(h, p, Task::Chest(node.clone()), 0)?;
            Ok(true)
        }
        Handler::PickLock => pick_lock(h, p, node),
        Handler::Leave => {
            h.open_dialogue(p, Open::LeaveFile)?;
            Ok(true)
        }
        Handler::Entrance => entrance(h, p, node),
        Handler::Exit => {
            let entrance = h.location_attribute(p, "pyramid-entrance", OUTSIDE)?;
            h.teleport(p, entrance)?;
            Ok(true)
        }
        Handler::StartMinigame => unreachable!("handled above"),
    }
}

/// An urn's search or check: the animation, facing it and the lock.
fn urn_open<H: Host + ?Sized>(h: &mut H, p: &H::P, node: &Scenery<H::N>) -> Result<()> {
    h.animate(p, URN_CHECK)?;
    h.face_location(p, node.location)?;
    h.lock(p, 1)
}

fn spear<H: Host + ?Sized>(h: &mut H, p: &H::P, node: &Scenery<H::N>) -> Result<bool> {
    let duration = h.animation_duration(CHECK_ANIM)?;
    if h.static_level(p, THIEVING)? < room_level(h, p)? {
        let level = room_level(h, p)?;
        h.send_dialogue(
            p,
            &format!("You need a Thieving level of {level} to do that."),
        )?;
        return Ok(true);
    }
    let direction = room_of(h, p)?.spear;
    let at = node.location;
    let past = match direction {
        Dir::North => h.location(p)?[1] > at[1],
        Dir::South => h.location(p)?[1] < at[1],
        Dir::East => h.location(p)?[0] > at[0],
        Dir::West => h.location(p)?[0] < at[0],
    };
    if past {
        h.send_dialogue(p, "I have no reason to do that.")?;
        return Ok(true);
    }
    h.animate(p, CHECK_ANIM)?;
    h.send_message(p, "You carefully try to temporarily disable the trap.")?;
    h.run_pulse(
        p,
        Pulse::Spear {
            trap: node.clone(),
            duration,
        },
    )?;
    Ok(true)
}

fn pick_lock<H: Host + ?Sized>(h: &mut H, p: &H::P, node: &Scenery<H::N>) -> Result<bool> {
    let duration = h.animation_duration(CHECK_ANIM)?;
    if room_of(h, p)?.room == 8 {
        h.send_message(
            p,
            "This is the final room. I should probably just leave instead.",
        )?;
        return Ok(true);
    }
    h.animate(p, CHECK_ANIM)?;
    h.lock(p, duration)?;
    let rate = if h.in_inventory(p, LOCKPICK)? {
        h.send_message(p, "You attempt to open the door.")?;
        2
    } else {
        h.send_message(
            p,
            "You attempt to open the door. Lockpicks would make it easier...",
        )?;
        3
    };
    run_task(h, p, Task::Door(node.clone(), rate), duration)?;
    Ok(true)
}

fn entrance<H: Host + ?Sized>(h: &mut H, p: &H::P, door: &Scenery<H::N>) -> Result<bool> {
    if !h.attribute(p, "tarik-spoken-to")? {
        h.send_dialogue(
            p,
            "I should probably try to find out more about this place before I try to break in.",
        )?;
        return Ok(true);
    }
    let duration = h.animation_duration(CHECK_ANIM)?;
    h.animate(p, CHECK_ANIM)?;
    h.send_message(p, "You use your thieving skills to search the stone panel.")?;
    h.run_pulse(
        p,
        Pulse::Entrance {
            door: door.clone(),
            duration,
        },
    )?;
    Ok(true)
}

impl<N: Clone> Pulse<N> {
    /// The pulse's `pulse()`: whether it is done. A task's cycles count
    /// down here (`--cycles <= 0`).
    pub fn pulse<H: Host<N = N> + ?Sized>(&mut self, h: &mut H, p: &H::P) -> Result<bool> {
        match self {
            Self::Spear { trap, .. } => {
                if roll(h, 5)? {
                    let dest = spear_destination(h, p)?;
                    h.walk_reset(p)?;
                    h.add_path(p, dest[0], dest[1])?;
                    h.reward_xp(p, THIEVING, 10.0)?;
                    return Ok(true);
                }
                if roll(h, 20)? {
                    h.animate_scenery(trap, SPEAR_OBJ_ANIM)?;
                    let hit = random_range(h, 1, 5)?;
                    h.impact(p, hit)?;
                    h.send_chat(p, "Ouch!")?;
                    h.send_message(p, "You fail to disable the trap.")?;
                    return Ok(true);
                }
                h.animate(p, CHECK_ANIM)?;
                Ok(false)
            }
            Self::Lid { lid, strength } => {
                h.animate(p, PUSH_LID_LOOP)?;
                if random(h, 125)? > *strength {
                    return Ok(false);
                }
                h.animate(p, PUSH_LID_FINISH)?;
                if get_room(h, p).is_none() {
                    expel(h, p, false)?;
                    return Ok(true);
                }
                run_task(h, p, Task::Sarcophagus(lid.clone()), 3)?;
                Ok(true)
            }
            Self::Entrance { door, .. } => {
                if roll(h, 3)? {
                    let at = h.location(p)?;
                    h.set_location_attribute(p, "pyramid-entrance", at)?;
                    h.send_message(p, "You find a door! You open it.")?;
                    if check_entrance(h, door)? {
                        h.teleport(p, GUARDIAN_ROOM)?;
                        h.reward_xp(p, THIEVING, 20.0)?;
                    } else {
                        h.teleport(p, EMPTY_ROOM)?;
                    }
                    return Ok(true);
                }
                h.animate(p, CHECK_ANIM)?;
                Ok(false)
            }
            Self::Task { task, cycles, .. } => {
                task.run(h, p)?;
                *cycles -= 1;
                Ok(*cycles <= 0)
            }
        }
    }
}

impl<N: Clone> Task<N> {
    /// The lambda's body.
    pub fn run<H: Host<N = N> + ?Sized>(&self, h: &mut H, p: &H::P) -> Result<()> {
        match self {
            Self::UrnSearch(urn) | Self::CharmedSearch(urn) => {
                let charmed = matches!(self, Self::CharmedSearch(_));
                if !roll_urn_success(h, p, charmed)? {
                    h.animate(p, URN_BIT)?;
                    h.send_message(
                        p,
                        "You've been bitten by something moving around in the urn.",
                    )?;
                    let hit = random_range(h, 1, 5)?;
                    h.impact(p, hit)?;
                    h.apply_poison(p, 2)?;
                    return Ok(());
                }
                h.animate(p, URN_SUCCESS)?;
                h.send_message(p, "You successfully loot the urn.")?;
                if charmed {
                    let artifact = roll_artifact(h, p, 1)?;
                    h.add_item_or_drop(p, artifact)?;
                    let xp = urn_xp(h, p, false)? * 0.66;
                    h.reward_xp(p, THIEVING, xp)?;
                } else {
                    let xp = urn_xp(h, p, false)?;
                    h.reward_xp(p, THIEVING, xp)?;
                    let artifact = roll_artifact(h, p, 1)?;
                    h.add_item_or_drop(p, artifact)?;
                }
                let varbit = h.varbit_id(urn)?;
                h.set_varbit(p, varbit, 1)
            }
            Self::CheckSnakes(urn) => {
                h.animate(p, URN_BIT)?;
                let varbit = h.varbit_id(urn)?;
                h.set_varbit(p, varbit, 2)?;
                h.animate_scenery(urn, SNAKE_URN_ANIM)
            }
            Self::Charm(urn) => {
                let varbit = h.varbit_id(urn)?;
                h.set_varbit(p, varbit, 3)?;
                h.send_message(p, "You charm the snake with your music.")
            }
            Self::Sarcophagus(lid) => {
                let varbit = h.varbit_id(lid)?;
                h.set_varbit(p, varbit, 1)?;
                let xp = sarcophagus_xp(h, p)?;
                h.reward_xp(p, STRENGTH, xp)?;
                if roll(h, 25)? {
                    let at = h.location(p)?;
                    h.spawn_attacker(Attacker::Mummy, p, at)
                } else if !roll_sceptre(h, p)? {
                    let artifact = roll_artifact(h, p, 2)?;
                    h.add_item_or_drop(p, artifact)
                } else {
                    Ok(())
                }
            }
            Self::Chest(chest) => {
                if roll(h, 25)? {
                    let at = h.location(p)?;
                    h.spawn_attacker(Attacker::Swarm, p, at)?;
                    let hit = random_range(h, 1, 5)?;
                    h.impact(p, hit)?;
                } else {
                    let xp = chest_xp(h, p)?;
                    h.reward_xp(p, THIEVING, xp)?;
                    if !roll_sceptre(h, p)? {
                        let artifact = roll_artifact(h, p, 3)?;
                        h.add_item_or_drop(p, artifact)?;
                    }
                }
                let varbit = h.varbit_id(chest)?;
                h.set_varbit(p, varbit, 1)
            }
            Self::Door(door, rate) => {
                if roll(h, *rate)? {
                    let varbit = h.varbit_id(door)?;
                    let exit = get_door(h, p);
                    if exit == -1 {
                        expel(h, p, false)?;
                    } else {
                        let xp = door_xp(h, p, *rate == 3);
                        h.reward_xp(p, THIEVING, xp)?;
                    }
                    if exit == varbit {
                        load_next_room(h, p)?;
                        reset_object_varbits(h, p)
                    } else {
                        h.send_message(p, "The door leads to a dead end.")?;
                        h.set_varbit(p, varbit, 1)
                    }
                } else {
                    h.send_message(p, "Your attempt fails.")
                }
            }
            Self::Sceptre => {
                h.add_item_or_drop(p, SCEPTRE)?;
                let name = h.username(p)?;
                h.send_news(&format!(
                    "{name} has received a Pharaoh's Sceptre while doing Pyramid Plunder!"
                ))
            }
        }
    }
}

// ---- The leave-tomb DialogueFile ----

/// The leave-tomb file's `handle(componentID, buttonID)`; `stage` is the
/// file's.
pub fn leave_file<H: Talk + ?Sized>(
    h: &mut H,
    p: &H::P,
    stage: &mut i32,
    button: i32,
) -> Result<()> {
    match *stage {
        0 => {
            h.send_options(
                p,
                "Select an Option",
                &["Yes, I'm sure I want to leave.", "No, never mind."],
            )?;
            *stage += 1;
        }
        1 => match button {
            1 => {
                h.end(p)?;
                h.teleport(p, OUTSIDE)?;
                unregister_player(h, p);
                reset_overlay(h, p)?;
                reset_object_varbits(h, p)?;
            }
            2 => h.end(p)?,
            _ => {}
        },
        _ => {}
    }
    Ok(())
}

// ---- GuardianMummyDialogue ----

/// `END_DIALOGUE`.
pub const END_DIALOGUE: i32 = 1_000_000;

/// GuardianMummyDialogue's `open(args)`.
pub fn mummy_open<H: Talk + ?Sized>(h: &mut H, p: &H::P) -> Result<bool> {
    h.npcl(p, Expr::OldNotInterested, "*sigh* Not another one.")?;
    Ok(true)
}

/// GuardianMummyDialogue's `handle(interfaceId, buttonId)`; `stage` is the
/// plugin's.
pub fn mummy_handle<H: Talk + ?Sized>(
    h: &mut H,
    p: &H::P,
    stage: &mut i32,
    button: i32,
) -> Result<bool> {
    use Expr::*;
    let mummy = |h: &mut H, msg: &str| h.npcl(p, OldNotInterested, msg);
    match *stage {
        0 => {
            h.playerl(p, HalfAsking, "Another what?")?;
            *stage += 1;
        }
        1 => {
            mummy(
                h,
                "Another 'archaeologist'. I'm not going to let you plunder my master's tomb you know.",
            )?;
            *stage += 1;
        }
        2 => {
            h.playerl(
                p,
                Neutral,
                "That's a shame. Have you got anything else I could do while I'm here?",
            )?;
            *stage += 1;
        }
        3 => {
            mummy(
                h,
                "If it will keep you out of mischief I suppose I could set something up for you... I have a few rooms full of some things you humans might consider valuable, do you want to give it a go?",
            )?;
            *stage += 1;
        }
        4 => {
            h.send_options(
                p,
                "Play Pyramid Plunder?",
                &[
                    "That sounds like fun; what do I do?",
                    "Not right now.",
                    "I know what I'm doing, so let's get on with it.",
                ],
            )?;
            *stage += 1;
        }
        5 => match button {
            1 => {
                h.playerl(p, Friendly, "That sounds like fun; what do I do?")?;
                *stage = 10;
            }
            2 => {
                h.playerl(p, Neutral, "Not right now.")?;
                *stage = END_DIALOGUE;
            }
            3 => {
                h.playerl(
                    p,
                    Annoyed,
                    "I know what I'm doing, so let's get on with it.",
                )?;
                *stage = 100;
            }
            _ => {}
        },
        10 => {
            mummy(
                h,
                "You have five minutes to explore the treasure rooms and collect as many artefacts as you can. The artefacts are in the urns, chests and sarcophagi found in each room.",
            )?;
            *stage += 1;
        }
        11 => {
            mummy(
                h,
                "There are eight treasure rooms, each subsequent room requires higher thieving skills to both enter the room and thieve from the urns and other containers.",
            )?;
            *stage += 1;
        }
        12 => {
            mummy(
                h,
                "The rewards also become more lucrative the further into the tomb you go. You will also have to deactivate a trap in order to enter the main part of each room.",
            )?;
            *stage += 1;
        }
        13 => {
            mummy(
                h,
                "When you want to move onto the next room you need to find the correct door first.",
            )?;
            *stage += 1;
        }
        14 => {
            mummy(
                h,
                "There are four possible exits... you must open the door before finding out whether it is the exit or not. Opening the doors require picking their locks. Having a lockpick will make this easier.",
            )?;
            *stage += 1;
        }
        15 => {
            h.send_options(
                p,
                "Do you have any more questions?",
                &[
                    "How do I leave the game?",
                    "How do I get the artefacts?",
                    "What do I do with the artefacts I collect?",
                    "I'm ready to give it a go now.",
                ],
            )?;
            *stage += 1;
        }
        16 => match button {
            1 => {
                h.playerl(p, Friendly, "How do I leave the game?")?;
                *stage = 20;
            }
            2 => {
                h.playerl(p, Friendly, "How do I get the artefacts?")?;
                *stage = 30;
            }
            3 => {
                h.playerl(p, Friendly, "What do I do with the artefacts?")?;
                *stage = 40;
            }
            4 => {
                h.playerl(p, Friendly, "I'm ready to give it a go now.")?;
                *stage = 100;
            }
            _ => {}
        },
        20 => {
            mummy(
                h,
                "If at any point you decide you need to leave just use a glowing door. The game will end and you will be taken out of the pyramid",
            )?;
            *stage = 15;
        }
        30 => {
            mummy(
                h,
                "The artefacts are in the urns, chests and sarcophagi. Urns contain snakes that guard them. The sarcophagi take some strength to open. They take a while to open.",
            )?;
            *stage += 1;
        }
        31 => {
            mummy(
                h,
                "Of course, Mummies have been known to take a nap in the sarcophagi, so beware. The golden chests generally contain better artefacts, but are also trapped with scarabs!",
            )?;
            *stage = 15;
        }
        40 => {
            mummy(
                h,
                "There are a number of different artefacts, of three main types. The least valuable are the pottery statuettes and scarabs, and the ivory combs.",
            )?;
            *stage += 1;
        }
        41 => {
            mummy(
                h,
                "Next are the stone scarabs, statuettes and seals, and finally the gold versions of those artefacts. They are not old, but are well made.",
            )?;
            *stage += 1;
        }
        42 => {
            h.playerl(
                p,
                HalfAsking,
                "What do I do with artefacts once I've collected them?",
            )?;
            *stage += 1;
        }
        43 => {
            mummy(
                h,
                "That Simon Simpleton, I mean Templeton, will probably give you some money for them. He couldn't spot a real artefact if it came up to him and bit him in the face.",
            )?;
            *stage += 1;
        }
        44 => {
            mummy(
                h,
                "He usually slinks about near the pyramid north-east of Sophanem. I expect he's trying to get some poor fools to steal things from that pyramid as well.",
            )?;
            *stage = 15;
        }
        100 => {
            mummy(h, "Alright, fine.")?;
            *stage += 1;
        }
        101 => {
            h.end(p)?;
            join(h, p)?;
            h.set_attribute(p, "/save:pp:mummy-spoken-to")?;
        }
        _ => {}
    }
    Ok(true)
}

// ---- TarikDialogue ----

/// TarikDialogue's `open(args)`.
pub fn tarik_open<H: Talk + ?Sized>(h: &mut H, p: &H::P) -> Result<bool> {
    h.npcl(p, Expr::Worried, "Ouch!")?;
    Ok(true)
}

/// TarikDialogue's `handle(interfaceId, buttonId)`; `stage` is the plugin's.
/// Each line is `npcl`/`playerl` (or ContentAPI `sendDialogue`) followed by
/// its `also` block, as in the source.
pub fn tarik_handle<H: Talk + ?Sized>(
    h: &mut H,
    p: &H::P,
    stage: &mut i32,
    button: i32,
) -> Result<bool> {
    use Expr::*;
    // (stage, npc?, expression, text, next stage or None for stage + 1)
    const LINES: &[(i32, bool, Expr, &str, Option<i32>)] = &[
        (0, false, HalfWorried, "Are you alright?", None),
        (
            1,
            true,
            Friendly,
            "I'm fine, I'm fine. Just a scratch.",
            None,
        ),
        (10, true, Friendly, "Me? I'm Tarik.", None),
        (
            11,
            false,
            HalfAsking,
            "That hat you're wearing doesn't look like it comes from around here?",
            None,
        ),
        (
            12,
            true,
            Friendly,
            "It was a present, my employer thought it would suit me. I'm not sure what it does, though it does keep the sun off very well.",
            None,
        ),
        (13, false, Friendly, "Who is your employer then?", None),
        (
            14,
            true,
            Friendly,
            "Simon Templeton, though I haven't seen him since the town gates were closed off.",
            None,
        ),
        (
            15,
            false,
            HalfThinking,
            "Simon Templeton ... that name seems familiar?",
            None,
        ),
        (
            16,
            true,
            Friendly,
            "He's an archaeologist, I worked as an assistant for him. Though I work for myself now.",
            None,
        ),
        (17, false, Friendly, "So what have you been up to?", None),
        (
            18,
            true,
            Friendly,
            "Simon suggested that there might be riches to be found in that pyramid over there.",
            Some(30),
        ),
        (
            20,
            true,
            Neutral,
            "I've been investigating that pyramid over there.",
            Some(30),
        ),
        (
            30,
            true,
            HalfThinking,
            "Well, I'm not sure. First of all there's something odd about the doors on the place. There's four of them - but three of them lead to an empty tomb. The other one is guarded by something.",
            None,
        ),
        (
            31,
            true,
            Thinking,
            "If I make it through the door there's a Mummy waiting. But which door the right one is seems to change, it's all quite confusing.",
            None,
        ),
        (32, false, HalfAsking, "What about this Mummy?", None),
        (
            33,
            true,
            Friendly,
            "I don't think he likes people. However he does allow you to enter some of the rooms in the tomb. They are dangerous though.",
            None,
        ),
        (
            34,
            false,
            Happy,
            "Bah, I laugh in the face of danger!",
            None,
        ),
        (
            35,
            true,
            Friendly,
            "Well, if you go into that pyramid then you'll be laughing a lot then. It's full of poisonous snakes and scarabs, and rather nasty Mummies as well. You could die in there.",
            None,
        ),
        (
            36,
            true,
            Friendly,
            "I managed to get into one room, but the next room was harder. My lockpicking skills weren't good enough, maybe I should have brought a lockpick.",
            None,
        ),
        (
            38,
            true,
            Neutral,
            "There are also lots of poisonous snakes in the urns. They'll bite you if they can. You might be able to charm them if you know how. I'd bring some antipoison anyway if I were you.",
            None,
        ),
        (
            39,
            false,
            Friendly,
            "It all sounds like fun to me. So is there anything valuable in there?",
            None,
        ),
        (
            40,
            true,
            Neutral,
            "There are lots of artefacts, you should be able to sell them on the black market, I mean, to a legitimate trader, for some money.",
            None,
        ),
        (41, false, Neutral, "You mean Simon Templeton?", None),
        (
            42,
            true,
            Neutral,
            "Well, he's a 'legitimate' as you can get, if you can get out of this city and get to him.",
            None,
        ),
        (
            43,
            false,
            Friendly,
            "I'll find a way. Is there anything else of value in there?",
            None,
        ),
        (
            44,
            true,
            Suspicious,
            "I have heard a rumour that there is a valuable magic sceptre in there as well.",
            None,
        ),
        (
            45,
            false,
            HalfThinking,
            "Ah, now you have piqued my interest. What do you know about this sceptre?",
            None,
        ),
        (
            46,
            true,
            Suspicious,
            "Not a lot. It is apparently made of gold and covered in jewels, and used to be owned by one of Tumeken's sons.",
            None,
        ),
        (
            48,
            true,
            Neutral,
            "Tumeken, the sun god and head of the gods. His sons were the rulers, chosen by him to rule in his name.",
            None,
        ),
        (
            49,
            false,
            HalfThinking,
            "So these sons were rich and powerful then? This sceptre should be pretty good then.",
            None,
        ),
        (
            50,
            true,
            Neutral,
            "Hmmm. Well it is supposed to have some magical powers.",
            None,
        ),
        (
            51,
            false,
            HalfAsking,
            "Magical powers? This sounds good. What are they?",
            None,
        ),
        (52, true, Laugh, "I'll let you know when I find it!", None),
        (53, false, Annoyed, "Not if I find it first!", None),
        (
            54,
            true,
            Friendly,
            "Hey! If you find it I deserve a share of the profits! You wouldn't have known it existed without my help.",
            None,
        ),
        (
            55,
            false,
            Neutral,
            "I'll think about it... Right, I think I'd better investigate this place.",
            Some(END_DIALOGUE),
        ),
    ];
    match *stage {
        2 => {
            h.send_options(
                p,
                "Select an Option",
                &[
                    "Who are you then?",
                    "How did you injure yourself?",
                    "Do you know anything about this pyramid?",
                ],
            )?;
            *stage += 1;
        }
        3 => match button {
            1 => {
                h.playerl(p, Friendly, "Who are you then?")?;
                *stage = 10;
            }
            2 => {
                h.playerl(p, HalfWorried, "How did you injure yourself?")?;
                *stage = 20;
            }
            3 => {
                h.playerl(p, HalfAsking, "So what's in the pyramid?")?;
                *stage = 30;
            }
            _ => {}
        },
        37 => {
            h.send_dialogue(
                p,
                "The first room in the pyramid requires a thieving level of 21. Each subsequent room requires an extra 10 levels to enter.",
            )?;
            *stage += 1;
        }
        47 => {
            h.playerl(p, HalfAsking, "Tumeken?")?;
            h.set_attribute(p, "/save:tarik-spoken-to")?;
            *stage += 1;
        }
        s => {
            if let Some(&(_, npc, expr, text, next)) = LINES.iter().find(|l| l.0 == s) {
                if npc {
                    h.npcl(p, expr, text)?;
                } else {
                    h.playerl(p, expr, text)?;
                }
                *stage = next.unwrap_or(s + 1);
            }
        }
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lambdas_follow_source_order() {
        assert_eq!(
            Handler::Sarcophagus.lambda(),
            "content.minigame.pyramidplunder.PyramidPlunderMinigame$defineListeners$7"
        );
        assert_eq!(registrations().len(), 13);
    }

    #[test]
    fn java_map_orders_by_bucket_then_insertion() {
        let mut map = JavaMap::default();
        map.put('a', 17, 1);
        map.put('b', 1, 2);
        map.put('c', 33, 3);
        map.put('d', 2, 4);
        let keys: Vec<char> = map.iter().into_iter().map(|(k, _)| k).collect();
        assert_eq!(keys, vec!['a', 'b', 'c', 'd']);
        map.remove(&'b');
        map.put('b', 1, 5);
        let keys: Vec<char> = map.iter().into_iter().map(|(k, _)| k).collect();
        assert_eq!(keys, vec!['a', 'c', 'b', 'd']);
    }
}
