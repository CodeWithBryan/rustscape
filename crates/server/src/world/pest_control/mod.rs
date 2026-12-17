//! Pest Control (content/minigame/pestcontrol, without its `bots` package):
//! the three landers and their waiting queues, the game sessions on a copy
//! of region 10536, the portals and their shields, the pests, the Void
//! Knight's squire, the barricades and gates, the commendation points and
//! the reward interface, the squires' and Void Knights' dialogues.
//!
//! | original | here |
//! |---|---|
//! | `PestControlActivityPlugin` (its pulse, `start`, `end`, `leave`, `register`, `start(player)`, `openLanderInterface`, `updateTime`, `updatePlayerCount`, `death`, `getLeaveLocation`, `BoatType`) | [`Activity`], [`activity_pulse`], [`activity_start_game`], [`end`], [`activity_leave`], [`register`], [`activity_start`], [`open_lander_interface`], [`update_time`], [`update_player_count`], [`activity_death`], [`leave_location`], [`Boat`] |
//! | `PestControlSession` | [`Session`], [`session_update`], [`send_message`], [`send_string`], [`add_zeal_gained`], [`send_config`], [`remove_portal_shield`], [`start_game`], [`add_npc`] |
//! | `PCPortalNPC`, `PCSquireNPC` and the seven pests of `monsters` | [`npcs`] |
//! | `PCObjectHandler`, `PCLanderZone`, `PCIslandZone`, `PestControlSquire`, `VoidSealPlugin`, `PCIslandOptionPlugin` | [`objects`] |
//! | `PCRewardInterface` | [`reward`] |
//! | `PestControlHelper` | [`helper`] |
//!
//! Every call outside these bodies is a [`Host`] method with no default,
//! made in the original's order. The waiting queue is a
//! `java.util.PriorityQueue` whose comparator reads each player's
//! `pc_prior` attribute at every comparison ([`Queue`]); its iteration
//! order (the heap array's) is the order of every loop over it.
//! Differential corpus: `fixtures/pest-control`.

pub mod helper;
pub mod npcs;
pub mod objects;
pub mod reward;

/// A tile.
pub type Loc = [i32; 3];

/// `MIN_TEAM_SIZE` (the original's dev-mode alternative is commented out).
pub const MIN_TEAM_SIZE: usize = 5;
/// `MAX_TEAM_SIZE`.
pub const MAX_TEAM_SIZE: usize = 25;
/// The island's region.
pub const REGION: i32 = 10536;
/// The lander overlay.
pub const LANDER_INTERFACE: i32 = 407;
/// The game overlay.
pub const GAME_INTERFACE: i32 = 408;
/// The squire on the island (the dialogue key of SquireDialogue).
pub const SQUIRE_DIALOGUE: i32 = 3781;
/// `ServerConstants.HOME_LOCATION` is reached by no boat type.
/// `PestControlSession.STRANGE_PHANTOM_OBJECT_THAT_SHARES_A_TILE_WITH_A_BARRICADE`.
pub const PHANTOM_OBJECT: i32 = 25636;
/// `PestControlSession.INVALID_OBJECT_IDS`.
pub const INVALID_OBJECT_IDS: [i32; 7] = [14230, 14231, 14232, 14245, 14246, 14247, 14248];
/// `PestControlSession.OBJECT_OFFSETS`.
pub const OBJECT_OFFSETS: [(i32, i32); 38] = [
    (46, 33),
    (46, 32),
    (32, 25),
    (33, 25),
    (19, 32),
    (19, 33),
    (49, 33),
    (49, 32),
    (49, 31),
    (49, 30),
    (52, 27),
    (52, 26),
    (52, 25),
    (52, 24),
    (52, 14),
    (52, 13),
    (52, 12),
    (52, 11),
    (42, 18),
    (43, 18),
    (44, 18),
    (45, 18),
    (32, 15),
    (33, 15),
    (34, 15),
    (35, 15),
    (23, 18),
    (24, 18),
    (25, 18),
    (26, 18),
    (13, 11),
    (13, 12),
    (13, 13),
    (13, 14),
    (12, 28),
    (12, 29),
    (12, 30),
    (12, 31),
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// A null dereference.
    Null,
    /// An array index out of bounds.
    Index,
    /// A class cast that fails.
    Cast,
    /// An arithmetic exception (a division by zero).
    Arithmetic,
    /// An illegal argument (a bound of zero or less for `nextInt`).
    Argument,
    /// A binding failure.
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

/// `BoatType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Boat {
    Novice,
    Intermediate,
    Veteran,
}

impl Boat {
    pub const ALL: [Boat; 3] = [Boat::Novice, Boat::Intermediate, Boat::Veteran];
    /// `ordinal()`.
    pub fn ordinal(self) -> i32 {
        match self {
            Boat::Novice => 0,
            Boat::Intermediate => 1,
            Boat::Veteran => 2,
        }
    }
    /// `getRequirement()`.
    pub fn requirement(self) -> i32 {
        match self {
            Boat::Novice => 40,
            Boat::Intermediate => 70,
            Boat::Veteran => 100,
        }
    }
    /// `name()`.
    pub fn name(self) -> &'static str {
        match self {
            Boat::Novice => "NOVICE",
            Boat::Intermediate => "INTERMEDIATE",
            Boat::Veteran => "VETERAN",
        }
    }
    /// The activity's name: `"pest control " + type.name().toLowerCase()`.
    pub fn activity_name(self) -> &'static str {
        match self {
            Boat::Novice => "pest control novice",
            Boat::Intermediate => "pest control intermediate",
            Boat::Veteran => "pest control veteran",
        }
    }
    /// `StringUtils.formatDisplayName(type.name())`.
    pub fn display_name(self) -> &'static str {
        match self {
            Boat::Novice => "Novice",
            Boat::Intermediate => "Intermediate",
            Boat::Veteran => "Veteran",
        }
    }
}

/// `getLeaveLocation()`.
pub fn leave_location(boat: Boat) -> Loc {
    match boat {
        Boat::Novice => [2657, 2639, 0],
        Boat::Intermediate => [2644, 2644, 0],
        Boat::Veteran => [2638, 2653, 0],
    }
}

/// `safeRespawn` of every activity.
pub const SAFE_RESPAWN: Loc = [2657, 2646, 0];

/// `FacialExpression`s the content uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Face {
    Furious,
    HalfGuilty,
    /// `null` (the interpreter's default).
    Default,
}

/// The NPC classes of the package (`AbstractNPC.forId`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Class {
    Portal,
    Squire,
    Brawler,
    Defiler,
    Ravager,
    Shifter,
    Spinner,
    Splatter,
    Torcher,
}

impl Class {
    /// `getIds()` of each class.
    pub fn ids(self) -> &'static [i32] {
        match self {
            Class::Portal => &npcs::PORTAL_IDS,
            Class::Squire => &[3782, 3785],
            Class::Brawler => &[3772, 3773, 3774, 3775, 3776],
            Class::Defiler => &[3762, 3763, 3764, 3765, 3766, 3767, 3768, 3769, 3770, 3771],
            Class::Ravager => &[3742, 3743, 3744, 3745, 3746],
            Class::Shifter => &[3732, 3733, 3734, 3735, 3736, 3737, 3738, 3739, 3740, 3741],
            Class::Spinner => &[3747, 3748, 3749, 3750, 3751],
            Class::Splatter => &[3727, 3728, 3729, 3730, 3731],
            Class::Torcher => &[3752, 3753, 3754, 3755, 3756, 3757, 3758, 3759, 3760, 3761],
        }
    }
    /// The class an id was registered under, in `register()`'s
    /// `definePlugin` order (no two share an id).
    pub fn for_id(id: i32) -> Option<Class> {
        [
            Class::Portal,
            Class::Squire,
            Class::Torcher,
            Class::Defiler,
            Class::Ravager,
            Class::Shifter,
            Class::Splatter,
            Class::Spinner,
            Class::Brawler,
        ]
        .into_iter()
        .find(|c| c.ids().contains(&id))
    }
    /// One of the seven pests (`VoidSealPlugin.canTarget`).
    pub fn is_pest(self) -> bool {
        !matches!(self, Class::Portal | Class::Squire)
    }
}

/// A `java.util.PriorityQueue<Player>` with the activity's comparator
/// (`p2 - p1` of the `pc_prior` attributes, read at every comparison).
#[derive(Clone, Debug)]
pub struct Queue<P> {
    pub heap: Vec<P>,
}

impl<P> Default for Queue<P> {
    fn default() -> Self {
        Self { heap: Vec::new() }
    }
}

impl<P: Clone + PartialEq> Queue<P> {
    pub fn len(&self) -> usize {
        self.heap.len()
    }
    pub fn is_empty(&self) -> bool {
        self.heap.is_empty()
    }
    pub fn contains(&self, p: &P) -> bool {
        self.heap.contains(p)
    }
}

fn compare<H: Host>(h: &mut H, a: &H::P, b: &H::P) -> Result<i32> {
    let p1 = h.prior(a)?;
    let p2 = h.prior(b)?;
    Ok(p2.wrapping_sub(p1))
}

fn sift_up<H: Host>(h: &mut H, boat: Boat, mut k: usize, x: H::P) -> Result<()> {
    while k > 0 {
        let parent = (k - 1) >> 1;
        let e = h.activity(boat).waiting.heap[parent].clone();
        if compare(h, &x, &e)? >= 0 {
            break;
        }
        h.activity(boat).waiting.heap[k] = e;
        k = parent;
    }
    h.activity(boat).waiting.heap[k] = x;
    Ok(())
}

fn sift_down<H: Host>(h: &mut H, boat: Boat, mut k: usize, x: H::P) -> Result<()> {
    let n = h.activity(boat).waiting.heap.len();
    let half = n >> 1;
    while k < half {
        let mut child = 2 * k + 1;
        let mut c = h.activity(boat).waiting.heap[child].clone();
        let right = child + 1;
        if right < n {
            let r = h.activity(boat).waiting.heap[right].clone();
            if compare(h, &c, &r)? > 0 {
                child = right;
                c = r;
            }
        }
        if compare(h, &x, &c)? <= 0 {
            break;
        }
        h.activity(boat).waiting.heap[k] = c;
        k = child;
    }
    h.activity(boat).waiting.heap[k] = x;
    Ok(())
}

/// `PriorityQueue.add(p)` (`offer`).
pub fn queue_add<H: Host>(h: &mut H, boat: Boat, p: &H::P) -> Result<()> {
    let i = h.activity(boat).waiting.heap.len();
    h.activity(boat).waiting.heap.push(p.clone());
    sift_up(h, boat, i, p.clone())
}

/// `PriorityQueue.poll()`.
pub fn queue_poll<H: Host>(h: &mut H, boat: Boat) -> Result<Option<H::P>> {
    let q = &mut h.activity(boat).waiting.heap;
    if q.is_empty() {
        return Ok(None);
    }
    let result = q[0].clone();
    let x = q.pop().ok_or(Error::Null)?;
    if !h.activity(boat).waiting.heap.is_empty() {
        sift_down(h, boat, 0, x)?;
    }
    Ok(Some(result))
}

/// `PriorityQueue.remove(o)`: false when it is not queued.
pub fn queue_remove<H: Host>(h: &mut H, boat: Boat, p: &H::P) -> Result<bool> {
    let Some(i) = h.activity(boat).waiting.heap.iter().position(|e| e == p) else {
        return Ok(false);
    };
    let s = h.activity(boat).waiting.heap.len() - 1;
    if s == i {
        h.activity(boat).waiting.heap.pop();
    } else {
        let moved = h.activity(boat).waiting.heap.pop().ok_or(Error::Null)?;
        sift_down(h, boat, i, moved.clone())?;
        if h.activity(boat).waiting.heap[i] == moved {
            sift_up(h, boat, i, moved)?;
        }
    }
    Ok(true)
}

/// One `PestControlActivityPlugin`'s fields.
#[derive(Clone, Debug)]
pub struct Activity<P> {
    pub boat: Boat,
    /// `ticks`.
    pub ticks: i32,
    /// `waitingPlayers`.
    pub waiting: Queue<P>,
    /// `sessions`: indices into [`World::sessions`].
    pub sessions: Vec<usize>,
}

impl<P> Activity<P> {
    pub fn new(boat: Boat) -> Self {
        Self {
            boat,
            ticks: 0,
            waiting: Queue::default(),
            sessions: Vec::new(),
        }
    }
}

/// One `PestControlSession`'s fields.
#[derive(Clone, Debug)]
pub struct Session<N, O, R> {
    pub region: R,
    pub boat: Boat,
    /// `barricades`.
    pub barricades: Vec<O>,
    pub ticks: i32,
    pub squire: Option<N>,
    /// `aportals`.
    pub aportals: Vec<N>,
    pub portals: [Option<N>; 4],
    /// `ids` (four nulls until `startGame`).
    pub ids: [Option<i32>; 4],
    pub active: bool,
}

/// The package's statics and every object it made: the three activities
/// (`ActivityManager`'s), the sessions (kept by index: a player's or NPC's
/// extension keeps the original's object alive) and each NPC's class
/// fields ([`npcs::Fields`]).
#[derive(Clone, Debug)]
pub struct World<P, N, O, R> {
    pub activities: Vec<Activity<P>>,
    pub sessions: Vec<Session<N, O, R>>,
    pub npcs: Vec<(N, npcs::Fields<N, O>)>,
    /// Each NPC's position in `npcs`: the class lookup a host makes for
    /// every NPC it ticks costs the same however many games have run.
    pub npc_index: std::collections::HashMap<N, usize>,
    /// `PCObjectHandler`'s fields.
    pub objects: objects::Handler,
}

impl<P, N, O, R> Default for World<P, N, O, R> {
    fn default() -> Self {
        Self {
            activities: Vec::new(),
            sessions: Vec::new(),
            npcs: Vec::new(),
            npc_index: std::collections::HashMap::new(),
            objects: objects::Handler::default(),
        }
    }
}

/// A combat style (`CombatStyle`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    Melee,
    Range,
    Magic,
}

/// A submitted pulse of the package (`GameWorld.getPulser().submit`): the
/// host runs [`npcs::pulse`] (or [`activity_pulse`]) every `delay` ticks
/// until it answers true.
#[derive(Clone, Debug, PartialEq)]
pub enum Pulse<P, N, O> {
    /// The activity's game pulse (delay 1).
    Activity(Boat),
    /// `end`'s `p.getSkills().restore()` one tick on.
    Restore(P),
    /// PCRavagerNPC's barricade blow (the ravager, the old and new objects).
    RavagerBlow(N, O, O),
    /// PCShifterNPC.teleport's arrival effects (the entity, the destination).
    ShifterArrive(N, Loc),
    /// PCSplatterNPC.commenceDeath's explosion.
    SplatterExplode(N),
    /// PCSpinnerNPC.explode's `clear()`.
    SpinnerClear(N),
}

/// A movement pulse of the package on an NPC's pulse manager
/// (`MovementPulse(entity, destination[, Pathfinder.SMART])` whose `pulse()`
/// answers true).
#[derive(Clone, Debug, PartialEq)]
pub enum Destination<N, O> {
    Node(N),
    Object(O),
    Tile(Loc),
}

/// What the package reaches outside itself.
pub trait Host {
    /// A player.
    type P: Clone + PartialEq + std::fmt::Debug;
    /// An NPC.
    type N: Clone + Eq + std::hash::Hash + std::fmt::Debug;
    /// A scenery object.
    type O: Clone + PartialEq + std::fmt::Debug;
    /// A dynamic region.
    type R: Clone + std::fmt::Debug;

    /// The package's state.
    fn world(&mut self) -> &mut World<Self::P, Self::N, Self::O, Self::R>;
    fn activity(&mut self, boat: Boat) -> &mut Activity<Self::P> {
        let i = boat.ordinal() as usize;
        &mut self.world().activities[i]
    }

    // --- the world --------------------------------------------------------
    /// `GameWorld.getTicks()`.
    fn ticks(&mut self) -> Result<i32>;
    /// `GameWorld.getPulser().submit(pulse)` (and `pulse.start()` first for
    /// the activity's).
    fn submit(&mut self, pulse: Pulse<Self::P, Self::N, Self::O>, delay: i32) -> Result<()>;
    /// `RandomFunction.RANDOM.nextInt(bound)`.
    fn next_int(&mut self, bound: i32) -> Result<i32>;
    /// `RandomFunction.RANDOM.nextBoolean()`.
    fn next_boolean(&mut self) -> Result<bool>;
    /// `RandomFunction.random(a, b)`.
    fn random_between(&mut self, a: i32, b: i32) -> Result<i32>;
    /// `RandomFunction.randomize(value)`.
    fn randomize(&mut self, value: i32) -> Result<i32>;
    /// `ActivityManager.register(activity)` of the other two boats.
    fn register_activity(&mut self, boat: Boat) -> Result<()>;
    /// `ClassScanner.definePlugin(new X())` of the classes `register()`
    /// defines, by simple name.
    fn define_plugin(&mut self, class: &str) -> Result<()>;
    /// `ZoneBuilder.configure(zone)`: "lander" or "island".
    fn configure_zone(&mut self, zone: &str) -> Result<()>;
    /// `registerRegion(10536)` of an activity's zone.
    fn register_region(&mut self, boat: Boat, region: i32) -> Result<()>;
    /// `ActivityManager.start(player, name, false)`.
    fn start_activity(&mut self, p: &Self::P, name: &str) -> Result<bool>;
    /// `GameWorld.getPCnBotsSpawned()` / `getPCiBotsSpawned()` (`novice`).
    fn bots_spawned(&mut self, novice: bool) -> Result<bool>;
    fn set_bots_spawned(&mut self, novice: bool, value: bool) -> Result<()>;
    /// `PvMBotsBuilder.createPestControlTestBot[2](new Location(x, y))`.
    fn create_bot(&mut self, novice: bool, at: Loc) -> Result<()>;

    // --- regions ----------------------------------------------------------
    /// `DynamicRegion.create(10536)`.
    fn create_region(&mut self, id: i32) -> Result<Self::R>;
    /// `region.isActive()`.
    fn region_active(&mut self, r: &Self::R) -> Result<bool>;
    /// `region.flagActive()`.
    fn flag_active(&mut self, r: &Self::R) -> Result<()>;
    /// `region.toggleMulticombat()`.
    fn toggle_multicombat(&mut self, r: &Self::R) -> Result<()>;
    /// `region.setMusicId(id)`.
    fn set_music(&mut self, r: &Self::R, id: i32) -> Result<()>;
    /// `region.getBaseLocation()`.
    fn base(&mut self, r: &Self::R) -> Result<Loc>;
    /// `region.getId()`.
    fn region_id(&mut self, r: &Self::R) -> Result<i32>;
    /// `region.assemblePlayerList(0)`.
    fn region_players(&mut self, r: &Self::R) -> Result<Vec<Self::P>>;
    /// `region.assembleObjectList(0)`.
    fn region_objects(&mut self, r: &Self::R) -> Result<Vec<Self::O>>;
    /// The players of `region.getChunks()[x][y][z]`, x, y over 8 and z over
    /// 4, in that order.
    fn chunk_players(&mut self, r: &Self::R) -> Result<Vec<Self::P>>;
    /// `region.getRegionZones().add(new RegionZone(activity, borders))`.
    fn add_region_zone(&mut self, r: &Self::R, boat: Boat) -> Result<()>;
    /// `region.getRegionZones().clear()`.
    fn clear_region_zones(&mut self, r: &Self::R) -> Result<()>;
    /// `RegionManager.forId(regionId)` of an entity's location, then
    /// `assemblePlayerList(0).size()`.
    fn players_in_region_of(&mut self, n: &Self::N) -> Result<i32>;
    /// The same region's `assembleNpcList(0).size()`.
    fn npcs_in_region_of(&mut self, n: &Self::N) -> Result<i32>;
    /// `RegionManager.getLocalPlayers(location, distance)`.
    fn local_players(&mut self, at: Loc, distance: i32) -> Result<Vec<Self::P>>;
    /// `RegionManager.getLocalNPCs(location, distance)`.
    fn local_npcs(&mut self, at: Loc, distance: i32) -> Result<Vec<Self::N>>;
    /// `location.getRegion().getRegionId()`: a copied region answers the
    /// id it copies.
    fn region_id_at(&mut self, at: Loc) -> Result<i32>;
    /// `RegionManager.isTeleportPermitted(location)`.
    fn teleport_permitted(&mut self, at: Loc) -> Result<bool>;

    // --- players ----------------------------------------------------------
    /// `getAttribute("pc_prior", 0)`.
    fn prior(&mut self, p: &Self::P) -> Result<i32>;
    fn int_attribute(&mut self, p: &Self::P, key: &str, default: i32) -> Result<i32>;
    fn set_int_attribute(&mut self, p: &Self::P, key: &str, value: i32) -> Result<()>;
    fn remove_attribute(&mut self, p: &Self::P, key: &str) -> Result<()>;
    /// `getExtension(PestControlSession.class)` of a player.
    fn player_session(&mut self, p: &Self::P) -> Result<Option<usize>>;
    fn set_player_session(&mut self, p: &Self::P, session: usize) -> Result<()>;
    fn remove_player_session(&mut self, p: &Self::P) -> Result<()>;
    /// `p.getSession().isActive()`.
    fn connected(&mut self, p: &Self::P) -> Result<bool>;
    /// `p.isActive()`.
    fn player_active(&mut self, p: &Self::P) -> Result<bool>;
    /// `p.isArtificial()`.
    fn artificial(&mut self, p: &Self::P) -> Result<bool>;
    fn username(&mut self, p: &Self::P) -> Result<String>;
    /// `getRights() == ADMINISTRATOR`.
    fn admin(&mut self, p: &Self::P) -> Result<bool>;
    /// `getProperties().getCurrentCombatLevel()`.
    fn combat_level(&mut self, p: &Self::P) -> Result<i32>;
    /// `getSavedData().getActivityData().getPestPoints()`.
    fn pest_points(&mut self, p: &Self::P) -> Result<i32>;
    /// `increasePestPoints(amount)`.
    fn increase_pest_points(&mut self, p: &Self::P, amount: i32) -> Result<()>;
    fn message(&mut self, p: &Self::P, text: &str) -> Result<()>;
    /// `getPacketDispatch().sendString(text, iface, child)`.
    fn string(&mut self, p: &Self::P, text: &str, iface: i32, child: i32) -> Result<()>;
    /// `sendInterfaceConfig(iface, child, hidden)`.
    fn interface_config(&mut self, p: &Self::P, iface: i32, child: i32, hidden: bool)
    -> Result<()>;
    /// `setVarp(p, index, value)`.
    fn varp(&mut self, p: &Self::P, index: i32, value: i32) -> Result<()>;
    fn open_overlay(&mut self, p: &Self::P, id: i32) -> Result<()>;
    fn close_overlay(&mut self, p: &Self::P) -> Result<()>;
    /// `getInterfaceManager().getComponent(id) != null`.
    fn has_component(&mut self, p: &Self::P, id: i32) -> Result<bool>;
    /// `getProperties().setTeleportLocation(at)`.
    fn teleport(&mut self, p: &Self::P, at: Loc) -> Result<()>;
    /// `setLocation(at)`.
    fn set_location(&mut self, p: &Self::P, at: Loc) -> Result<()>;
    /// `getLocation()`.
    fn location(&mut self, p: &Self::P) -> Result<Loc>;
    /// `lock(ticks)`.
    fn lock(&mut self, p: &Self::P, ticks: i32) -> Result<()>;
    fn animate(&mut self, p: &Self::P, id: i32) -> Result<()>;
    fn graphics(&mut self, p: &Self::P, id: i32) -> Result<()>;
    fn full_restore(&mut self, p: &Self::P) -> Result<()>;
    /// `getSkills().restore()`.
    fn restore_skills(&mut self, p: &Self::P) -> Result<()>;
    /// `isPoisoned(p)`, then `curePoison(p)`.
    fn poisoned(&mut self, p: &Self::P) -> Result<bool>;
    fn cure_poison(&mut self, p: &Self::P) -> Result<()>;
    /// `PulseManager.cancelDeathTask(p)`.
    fn cancel_death_task(&mut self, p: &Self::P) -> Result<()>;
    /// `getFamiliarManager().hasFamiliar()`.
    fn has_familiar(&mut self, p: &Self::P) -> Result<bool>;
    fn inventory_contains(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<bool>;
    fn inventory_add(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<bool>;
    fn inventory_remove(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<bool>;
    /// `GroundItemManager.create(item, player)`.
    fn drop_item(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<()>;
    /// `getInventory().replace(item, slot)` / `getEquipment()`'s.
    fn replace_item(
        &mut self,
        p: &Self::P,
        equipment: bool,
        item: Option<i32>,
        slot: i32,
    ) -> Result<()>;
    /// `Ships.<ship>.sail(player)`: `to_outpost` picks PORT_SARIM_TO_PEST_CONTROL.
    fn sail(&mut self, p: &Self::P, to_outpost: bool) -> Result<()>;
    /// `playJingle(player, id)`.
    fn jingle(&mut self, p: &Self::P, id: i32) -> Result<()>;
    /// `ActivityPlugin.leave(e, logout)` (`super.leave`).
    fn super_leave(&mut self, boat: Boat, p: &Self::P, logout: bool) -> Result<bool>;
    /// `MapZone.leave(e, logout)` of the lander zone (`super.leave`).
    fn zone_leave(&mut self, p: &Self::P, logout: bool) -> Result<bool>;
    /// `MapZone.teleport(e, type, node)` (`super.teleport`).
    fn zone_teleport(&mut self, p: &Self::P, kind: i32) -> Result<bool>;
    /// `ActivityPlugin.death(e, killer)` (`super.death`).
    fn super_death(&mut self, boat: Boat, p: &Self::P) -> Result<bool>;

    // --- dialogues --------------------------------------------------------
    /// `getDialogueInterpreter().open(3781, true, type, arg)`: the
    /// interpreter makes SquireDialogue's instance and runs its `open`.
    fn open_squire_end(&mut self, p: &Self::P, kind: i32, points: Option<&str>) -> Result<()>;
    /// `getDialogueInterpreter().open(3781, npc, true)`.
    fn open_squire_game(&mut self, p: &Self::P, npc: &Self::N) -> Result<()>;
    /// `interpreter.sendDialogues(npcId, face, lines)`.
    fn npc_id_dialogue(&mut self, p: &Self::P, npc: i32, face: Face, lines: &[&str]) -> Result<()>;
    /// `NPCDefinition.getOptionHandlers().get("talk-to").handle(player, npc, option)`.
    fn default_talk(&mut self, p: &Self::P, npc: &Self::N) -> Result<()>;

    // --- NPCs -------------------------------------------------------------
    /// `NPC.create(id, location)` (the class's `construct`).
    fn npc_create(&mut self, id: i32, at: Loc) -> Result<Self::N>;
    /// `npc.init()`: the host runs `NPC.init` and the class's [`npcs::init`].
    fn npc_init(&mut self, n: &Self::N) -> Result<()>;
    /// `getExtension(PestControlSession.class)` of an NPC.
    fn npc_session(&mut self, n: &Self::N) -> Result<Option<usize>>;
    fn set_npc_session(&mut self, n: &Self::N, session: usize) -> Result<()>;
    /// `setAttribute("no-spawn-return", true)`.
    fn set_no_spawn_return(&mut self, n: &Self::N) -> Result<()>;
    fn npc_id(&mut self, n: &Self::N) -> Result<i32>;
    fn npc_active(&mut self, n: &Self::N) -> Result<bool>;
    fn npc_location(&mut self, n: &Self::N) -> Result<Loc>;
    /// `getCenterLocation()`.
    fn npc_center(&mut self, n: &Self::N) -> Result<Loc>;
    fn npc_transform(&mut self, n: &Self::N, id: i32) -> Result<()>;
    fn npc_retransform(&mut self, n: &Self::N) -> Result<()>;
    fn npc_chat(&mut self, n: &Self::N, text: &str) -> Result<()>;
    fn npc_walks(&mut self, n: &Self::N, walks: bool) -> Result<()>;
    fn npc_respawn(&mut self, n: &Self::N, respawn: bool) -> Result<()>;
    fn npc_aggressive(&mut self, n: &Self::N, aggressive: bool) -> Result<()>;
    fn npc_retaliating(&mut self, n: &Self::N, retaliating: bool) -> Result<()>;
    /// `walkRadius = radius`.
    fn npc_walk_radius(&mut self, n: &Self::N, radius: i32) -> Result<()>;
    /// `getProperties().set{Attack,Defence,Death}Animation(Animation.create(-1))`.
    fn npc_attack_animation_none(&mut self, n: &Self::N) -> Result<()>;
    fn npc_defence_animation_none(&mut self, n: &Self::N) -> Result<()>;
    fn npc_death_animation_none(&mut self, n: &Self::N) -> Result<()>;
    /// `getDefinition().setCombatDistance(distance)`.
    fn npc_combat_distance(&mut self, n: &Self::N, distance: i32) -> Result<()>;
    /// `getProperties().getCombatPulse().setStyle(style)`.
    fn npc_style(&mut self, n: &Self::N, style: Style) -> Result<()>;
    /// `getProperties().setAutocastSpell(TorcherSpell)`.
    fn npc_torcher_spell(&mut self, n: &Self::N) -> Result<()>;
    fn npc_lifepoints(&mut self, n: &Self::N) -> Result<i32>;
    fn npc_max_lifepoints(&mut self, n: &Self::N) -> Result<i32>;
    fn npc_heal(&mut self, n: &Self::N, amount: i32) -> Result<()>;
    /// `inCombat()`.
    fn npc_in_combat(&mut self, n: &Self::N) -> Result<bool>;
    /// `getProperties().getCombatPulse().isAttacking()`.
    fn npc_attacking(&mut self, n: &Self::N) -> Result<bool>;
    /// `getCombatPulse().getVictim()`: a player or an NPC.
    fn npc_victim_location(&mut self, n: &Self::N) -> Result<Option<Loc>>;
    /// `getCombatPulse().attack(npc)`.
    fn npc_attack(&mut self, n: &Self::N, target: &Self::N) -> Result<()>;
    /// `getPulseManager().clear()`.
    fn npc_pulses_clear(&mut self, n: &Self::N) -> Result<()>;
    /// `getPulseManager().hasPulseRunning()`.
    fn npc_pulse_running(&mut self, n: &Self::N) -> Result<bool>;
    /// `getPulseManager().run(new MovementPulse(...), STANDARD)`.
    fn npc_move(
        &mut self,
        n: &Self::N,
        to: Destination<Self::N, Self::O>,
        smart: bool,
    ) -> Result<()>;
    fn npc_walk_reset(&mut self, n: &Self::N) -> Result<()>;
    /// `getLocks().lockMovement(ticks)`.
    fn npc_lock_movement(&mut self, n: &Self::N, ticks: i32) -> Result<()>;
    /// `lock(ticks)`.
    fn npc_lock(&mut self, n: &Self::N, ticks: i32) -> Result<()>;
    /// `faceLocation(at)` (`None`: null).
    fn npc_face_location(&mut self, n: &Self::N, at: Option<Loc>) -> Result<()>;
    /// `faceTemporary(entity, ticks)`.
    fn npc_face_temporary(&mut self, n: &Self::N, other: &Self::N, ticks: i32) -> Result<()>;
    /// `animate(getProperties().getAttackAnimation())`.
    fn npc_attack_animate(&mut self, n: &Self::N) -> Result<()>;
    /// `animate(getProperties().getDeathAnimation())`.
    fn npc_death_animate(&mut self, n: &Self::N) -> Result<()>;
    fn npc_animate(&mut self, n: &Self::N, id: i32) -> Result<()>;
    /// `visualize(new Animation(anim, priority), Graphics.create(gfx))`.
    fn npc_visualize(&mut self, n: &Self::N, anim: i32, gfx: i32) -> Result<()>;
    fn npc_graphics(&mut self, n: &Self::N, id: i32) -> Result<()>;
    /// `Graphics.send(Graphics.create(id), location)`.
    fn graphics_at(&mut self, id: i32, at: Loc) -> Result<()>;
    fn npc_teleport(&mut self, n: &Self::N, at: Loc) -> Result<()>;
    fn npc_clear(&mut self, n: &Self::N) -> Result<()>;
    /// `getProperties().getCurrentCombatLevel()`.
    fn npc_combat_level(&mut self, n: &Self::N) -> Result<i32>;
    /// `DeathTask.isDead(npc)`.
    fn npc_dead(&mut self, n: &Self::N) -> Result<bool>;
    /// `getImpactHandler().manualHit(source, hit, type[, delay])` on a player.
    fn hit_player(&mut self, p: &Self::P, source: &Self::N, hit: i32, kind: Hitsplat)
    -> Result<()>;
    /// The same on an NPC (the source a player or an NPC); `delay` is the
    /// four-argument form's ticks (`None`: the three-argument form).
    fn hit_npc(
        &mut self,
        n: &Self::N,
        source: Source<Self::P, Self::N>,
        hit: i32,
        kind: Hitsplat,
        delay: Option<i32>,
    ) -> Result<()>;
    /// `applyPoison(p, source, damage)`.
    fn apply_poison(&mut self, p: &Self::P, source: &Self::N, damage: i32) -> Result<()>;
    /// `NPC.tick()`, `NPC.onImpact`, `NPC.finalizeDeath` (`super`).
    fn super_tick(&mut self, n: &Self::N) -> Result<()>;
    /// `super.onImpact(entity, state)` with the state's hits before it
    /// (`None` without a state); answers them as the state holds them after
    /// it (a dead victim's hits are neutralised there).
    fn super_on_impact(
        &mut self,
        n: &Self::N,
        hits: Option<(i32, i32)>,
    ) -> Result<Option<(i32, i32)>>;
    fn super_finalize_death(&mut self, n: &Self::N) -> Result<()>;

    // --- scenery ----------------------------------------------------------
    fn object_id(&mut self, o: &Self::O) -> Result<i32>;
    fn object_location(&mut self, o: &Self::O) -> Result<Loc>;
    /// `getLocation().getLocalX()`, `getLocalY()`.
    fn object_local(&mut self, o: &Self::O) -> Result<(i32, i32)>;
    fn object_rotation(&mut self, o: &Self::O) -> Result<i32>;
    fn object_type(&mut self, o: &Self::O) -> Result<i32>;
    fn object_active(&mut self, o: &Self::O) -> Result<bool>;
    fn object_name(&mut self, o: &Self::O) -> Result<String>;
    /// `object.transform(id, rotation, type)`.
    fn object_transform(
        &mut self,
        o: &Self::O,
        id: i32,
        rotation: i32,
        kind: i32,
    ) -> Result<Self::O>;
    /// `new Scenery(id, location, type, rotation)`.
    fn object_new(&mut self, id: i32, at: Loc, kind: i32, rotation: i32) -> Result<Self::O>;
    /// `SceneryBuilder.replace(remove, construct)`.
    fn replace(&mut self, remove: &Self::O, construct: &Self::O) -> Result<()>;
    /// `RegionManager.getObject(location)`.
    fn object_at(&mut self, at: Loc) -> Result<Option<Self::O>>;
    /// `location.isNextTo(npc)`.
    fn next_to(&mut self, at: Loc, n: &Self::N) -> Result<bool>;
    /// `getLocation().getRegion().isActive()` of an NPC.
    fn npc_region_active(&mut self, n: &Self::N) -> Result<bool>;
}

/// `manualHit`'s hitsplat type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hitsplat {
    Normal,
    Poison,
    /// `null`.
    Default,
}

/// A hit's source.
#[derive(Clone, Debug, PartialEq)]
pub enum Source<P, N> {
    Player(P),
    Npc(N),
}

/// `Location.transform(x, y, z)`.
pub fn transform(at: Loc, x: i32, y: i32, z: i32) -> Loc {
    [
        at[0].wrapping_add(x),
        at[1].wrapping_add(y),
        at[2].wrapping_add(z) % 4,
    ]
}

/// `Location.getRegionId()`.
pub fn region_id_of(at: Loc) -> i32 {
    ((at[0] >> 6) << 8) | (at[1] >> 6)
}

/// `Location.withinDistance(other, dist)`.
pub fn within_distance(a: Loc, b: Loc, dist: i32) -> bool {
    if a[2] != b[2] {
        return false;
    }
    let dx = b[0].wrapping_sub(a[0]);
    let dy = b[1].wrapping_sub(a[1]);
    f64::from(dx.wrapping_mul(dx).wrapping_add(dy.wrapping_mul(dy))).sqrt() <= f64::from(dist)
}

/// `Direction.getLogicalDirection(location, l)` as its step.
pub fn logical_direction(location: Loc, l: Loc) -> (i32, i32) {
    let offset_x = l[0].wrapping_sub(location[0]).wrapping_abs();
    let offset_y = l[1].wrapping_sub(location[1]).wrapping_abs();
    if offset_x > offset_y {
        if l[0] > location[0] { (1, 0) } else { (-1, 0) }
    } else if l[1] < location[1] {
        (0, -1)
    } else {
        (0, 1)
    }
}

fn session<H: Host>(h: &mut H, s: usize) -> Result<&mut Session<H::N, H::O, H::R>> {
    h.world().sessions.get_mut(s).ok_or(Error::Null)
}

// --- PestControlActivityPlugin -------------------------------------------

/// `register()` of the novice activity (the scanned instance): the other
/// two activities, the defined plugins and the zones, then the pulse; the
/// other two only start their pulse. `ActivityManager.register` runs
/// `configure()` after it ([`configure`]).
pub fn register<H: Host>(h: &mut H, boat: Boat) -> Result<()> {
    if h.world().activities.is_empty() {
        h.world().activities = Boat::ALL.iter().map(|b| Activity::new(*b)).collect();
    }
    if boat == Boat::Novice {
        h.register_activity(Boat::Intermediate)?;
        h.register_activity(Boat::Veteran)?;
        for class in [
            "PCPortalNPC",
            "PCSquireNPC",
            "PCTorcherNPC",
            "PCDefilerNPC",
            "PCRavagerNPC",
            "PCShifterNPC",
            "PCSplatterNPC",
            "PCSpinnerNPC",
            "PCBrawlerNPC",
            "PCObjectHandler",
            "PestControlSquire",
            "VoidSealPlugin",
        ] {
            h.define_plugin(class)?;
        }
        h.configure_zone("lander")?;
        h.configure_zone("island")?;
    }
    h.submit(Pulse::Activity(boat), 1)
}

/// `configure()`.
pub fn configure<H: Host>(h: &mut H, boat: Boat) -> Result<()> {
    h.register_region(boat, REGION)
}

/// The activity's pulse (`pulse()`): false, it never stops.
pub fn activity_pulse<H: Host>(h: &mut H, boat: Boat) -> Result<bool> {
    // sessions.removeIf(session -> session != null && session.update())
    let list = h.activity(boat).sessions.clone();
    let mut kept = Vec::with_capacity(list.len());
    for s in list {
        if !session_update(h, s)? {
            kept.push(s);
        }
    }
    h.activity(boat).sessions = kept;
    let a = h.activity(boat);
    a.ticks = a.ticks.wrapping_add(1);
    if a.waiting.len() >= MAX_TEAM_SIZE && a.ticks < 475 {
        a.ticks = 495;
    }
    let ticks = a.ticks;
    if (ticks < 450 && ticks % 100 == 0) || ticks % 50 == 0 || ticks == 495 {
        let waiting = h.activity(boat).waiting.heap.clone();
        for p in &waiting {
            update_time(h, boat, p)?;
        }
    }
    if h.activity(boat).ticks >= 500 {
        if h.activity(boat).waiting.len() >= MIN_TEAM_SIZE {
            activity_start_game(h, boat)?;
        } else {
            h.activity(boat).ticks = 400;
        }
    }
    Ok(false)
}

/// `start()`: a new session on a new copy of the island.
pub fn activity_start_game<H: Host>(h: &mut H, boat: Boat) -> Result<()> {
    let region = h.create_region(REGION)?;
    let s = h.world().sessions.len();
    h.world().sessions.push(Session {
        region: region.clone(),
        boat,
        barricades: Vec::new(),
        ticks: 0,
        squire: None,
        aportals: Vec::new(),
        portals: [None, None, None, None],
        ids: [None; 4],
        active: true,
    });
    start_game(h, s)?;
    h.add_region_zone(&region, boat)?;
    h.activity(boat).sessions.push(s);
    h.activity(boat).ticks = 0;
    update_player_count(h, boat)
}

/// `end(session, success)`.
pub fn end<H: Host>(h: &mut H, s: usize, success: bool) -> Result<()> {
    if !session(h, s)?.active {
        return Ok(());
    }
    let (region, boat) = {
        let x = session(h, s)?;
        (x.region.clone(), x.boat)
    };
    for p in h.chunk_players(&region)? {
        h.teleport(&p, leave_location(boat))?;
        if !success {
            h.open_squire_end(&p, 0, None)?;
        } else if h.int_attribute(&p, "pc_zeal", 0)? >= 50 {
            let amount = boat.ordinal() + 2;
            h.increase_pest_points(&p, amount)?;
            let coins = h.combat_level(&p)?.wrapping_mul(10);
            if !h.inventory_add(&p, 995, coins)? {
                h.drop_item(&p, 995, coins)?;
            }
            let word = match boat.ordinal() {
                0 => "two",
                1 => "three",
                _ => "four",
            };
            h.open_squire_end(&p, 1, Some(word))?;
        } else {
            h.open_squire_end(&p, 2, None)?;
        }
        h.remove_attribute(&p, "pc_zeal")?;
        h.remove_player_session(&p)?;
        h.full_restore(&p)?;
        if h.poisoned(&p)? {
            h.cure_poison(&p)?;
        }
        h.cancel_death_task(&p)?;
        h.submit(Pulse::Restore(p.clone()), 1)?;
    }
    h.clear_region_zones(&region)?;
    session(h, s)?.active = false;
    Ok(())
}

/// The restore pulse's `pulse()`.
pub fn restore_pulse<H: Host>(h: &mut H, p: &H::P) -> Result<bool> {
    h.restore_skills(p)?;
    Ok(true)
}

/// `leave(e, logout)` of a player.
pub fn activity_leave<H: Host>(h: &mut H, boat: Boat, p: &H::P, logout: bool) -> Result<bool> {
    if !logout {
        h.close_overlay(p)?;
    } else {
        h.set_location(p, leave_location(boat))?;
        h.teleport(p, leave_location(boat))?;
    }
    queue_remove(h, boat, p)?;
    update_player_count(h, boat)?;
    h.super_leave(boat, p, logout)
}

/// `start(p, login, args)`.
pub fn activity_start<H: Host>(h: &mut H, boat: Boat, p: &H::P) -> Result<bool> {
    if h.combat_level(p)? < boat.requirement() && !h.admin(p)? {
        h.message(
            p,
            &format!(
                "You need a combat level of {} or higher to board this lander.",
                boat.requirement()
            ),
        )?;
        return Ok(false);
    }
    queue_add(h, boat, p)?;
    open_lander_interface(h, boat, p)?;
    Ok(true)
}

/// `openLanderInterface(p)`.
pub fn open_lander_interface<H: Host>(h: &mut H, boat: Boat, p: &H::P) -> Result<()> {
    h.open_overlay(p, LANDER_INTERFACE)?;
    update_time(h, boat, p)?;
    update_player_count(h, boat)?;
    let points = h.pest_points(p)?;
    h.string(p, &format!("Points: {points}"), LANDER_INTERFACE, 16)?;
    h.string(p, boat.display_name(), LANDER_INTERFACE, 3)
}

/// `updateTime(p)`.
pub fn update_time<H: Host>(h: &mut H, boat: Boat, p: &H::P) -> Result<()> {
    let ticks = 500i32.wrapping_sub(h.activity(boat).ticks);
    let text = if ticks > 99 {
        format!("Next Departure: {} min", ticks / 100)
    } else if ticks > 50 {
        "Next Departure: 1 min".to_string()
    } else {
        "Next Departure: 30 seconds".to_string()
    };
    h.string(p, &text, LANDER_INTERFACE, 13)
}

/// `updatePlayerCount()`.
pub fn update_player_count<H: Host>(h: &mut H, boat: Boat) -> Result<()> {
    let waiting = h.activity(boat).waiting.heap.clone();
    let size = waiting.len();
    for p in &waiting {
        h.string(p, &format!("Players Ready: {size}"), LANDER_INTERFACE, 14)?;
    }
    Ok(())
}

/// `death(e, killer)` of a player: `Some(location)` region check passed.
pub fn activity_death<H: Host>(h: &mut H, boat: Boat, p: &H::P) -> Result<bool> {
    let at = h.location(p)?;
    if h.region_id_at(at)? == REGION
        && let Some(s) = h.player_session(p)?
    {
        let region = session(h, s)?.region.clone();
        let l = h.base(&region)?;
        let x = h.next_int(4)?;
        let y = h.next_int(6)?;
        h.teleport(p, transform(l, 32 + x, 49 + y, 0))?;
        return Ok(true);
    }
    h.super_death(boat, p)
}

// --- PestControlSession ---------------------------------------------------

/// `update()`: true when the session has finished.
pub fn session_update<H: Host>(h: &mut H, s: usize) -> Result<bool> {
    let region = session(h, s)?.region.clone();
    if !h.region_active(&region)? {
        return Ok(true);
    }
    if let Some(squire) = session(h, s)?.squire.clone()
        && !h.npc_active(&squire)?
    {
        end(h, s, false)?;
        return Ok(true);
    }
    let ticks = session(h, s)?.ticks;
    if ticks % 100 == 0 {
        send_string(h, s, &format!("{} min", 20i32.wrapping_sub(ticks / 100)), 0)?;
    }
    let x = session(h, s)?;
    x.ticks = x.ticks.wrapping_add(1);
    match x.ticks {
        50 | 100 | 150 | 200 => {
            let index = (x.ticks / 50 - 1) as usize;
            let id = x.ids[index].ok_or(Error::Null)?;
            remove_portal_shield(h, s, id)?;
            Ok(false)
        }
        2000 => {
            end(h, s, true)?;
            Ok(true)
        }
        _ => Ok(false),
    }
}

/// `sendMessage(message)`.
pub fn send_message<H: Host>(h: &mut H, s: usize, message: &str) -> Result<()> {
    let region = session(h, s)?.region.clone();
    for p in h.region_players(&region)? {
        if h.player_active(&p)? {
            h.message(&p, message)?;
        }
    }
    Ok(())
}

/// `sendString(message, child)`.
pub fn send_string<H: Host>(h: &mut H, s: usize, message: &str, child: i32) -> Result<()> {
    let region = session(h, s)?.region.clone();
    for p in h.region_players(&region)? {
        if h.player_active(&p)? {
            h.string(&p, message, GAME_INTERFACE, child)?;
        }
    }
    Ok(())
}

/// `addZealGained(player, zeal)`.
pub fn add_zeal_gained<H: Host>(h: &mut H, p: &H::P, zeal: i32) -> Result<()> {
    let total = zeal.wrapping_add(h.int_attribute(p, "pc_zeal", 0)?);
    h.set_int_attribute(p, "pc_zeal", total)?;
    let col = if total > 50 { "<col=00FF00>" } else { "" };
    if total > 350 {
        h.string(p, &format!("{col}LOTS!"), GAME_INTERFACE, 11)
    } else {
        h.string(p, &format!("{col}{total}"), GAME_INTERFACE, 11)
    }
}

/// `sendConfig(value)`.
pub fn send_config<H: Host>(h: &mut H, s: usize, value: i32) -> Result<()> {
    let region = session(h, s)?.region.clone();
    for p in h.region_players(&region)? {
        if h.player_active(&p)? {
            h.varp(&p, 719, value)?;
        }
    }
    Ok(())
}

/// `removePortalShield(index)`.
pub fn remove_portal_shield<H: Host>(h: &mut H, s: usize, index: i32) -> Result<()> {
    let message = match index {
        0 => Some("The purple, western portal shield has dropped!"),
        1 => Some("The blue, eastern portal shield has dropped!"),
        2 => Some("The yellow, south-eastern portal shield has dropped!"),
        3 => Some("The red, south-western portal shield has dropped!"),
        _ => None,
    };
    let region = session(h, s)?.region.clone();
    for p in h.region_players(&region)? {
        if h.player_active(&p)? {
            h.interface_config(&p, GAME_INTERFACE, 18i32.wrapping_add(index << 1), true)?;
            // sendMessage(null) of an index outside 0..3.
            h.message(&p, message.ok_or(Error::Null)?)?;
        }
    }
    let squire = session(h, s)?.squire.clone().ok_or(Error::Null)?;
    h.npc_chat(&squire, message.ok_or(Error::Null)?)?;
    let portal = usize::try_from(index)
        .ok()
        .and_then(|i| session_ref(h, s).ok()?.portals.get(i).cloned())
        .ok_or(Error::Index)?
        .ok_or(Error::Null)?;
    h.npc_retransform(&portal)?;
    session(h, s)?.aportals.push(portal);
    Ok(())
}

fn session_ref<H: Host>(h: &mut H, s: usize) -> Result<&Session<H::N, H::O, H::R>> {
    h.world().sessions.get(s).ok_or(Error::Null)
}

/// `startGame(waitingPlayers)`.
pub fn start_game<H: Host>(h: &mut H, s: usize) -> Result<()> {
    let (region, boat) = {
        let x = session(h, s)?;
        (x.region.clone(), x.boat)
    };
    h.flag_active(&region)?;
    init_barricades_list(h, s)?;
    let mut list: Vec<i32> = (0..4).collect();
    // Collections.shuffle(list, RANDOM).
    for i in (2..=list.len()).rev() {
        let j = h.next_int(i as i32)?;
        list.swap(i - 1, j as usize);
    }
    h.toggle_multicombat(&region)?;
    h.set_music(&region, 588)?;
    session(h, s)?.ids = [Some(list[0]), Some(list[1]), Some(list[2]), Some(list[3])];
    let mut count = 0usize;
    let health = format!(
        "<col=00FF00>{}",
        if boat.ordinal() == 0 { 200 } else { 250 }
    );
    let mut remaining = Vec::new();
    while let Some(p) = queue_poll(h, boat)? {
        if h.connected(&p)? {
            count += 1;
            if count > MAX_TEAM_SIZE {
                remaining.push(p);
                continue;
            }
            add_player(h, s, &p, &health)?;
        }
    }
    for p in remaining {
        let priority = h.prior(&p)?.wrapping_add(1);
        h.message(
            &p,
            &format!("You have been given priority level {priority} over other players in joining the next"),
        )?;
        h.message(&p, "game.")?;
        h.set_int_attribute(&p, "pc_prior", priority)?;
        queue_add(h, boat, &p)?;
    }
    spawn_npcs(h, s)
}

/// `addPlayer(p, portalHealth)`.
fn add_player<H: Host>(h: &mut H, s: usize, p: &H::P, health: &str) -> Result<()> {
    h.lock(p, 1)?;
    h.set_int_attribute(p, "pc_zeal", 0)?;
    h.remove_attribute(p, "pc_prior")?;
    h.set_player_session(p, s)?;
    h.open_overlay(p, GAME_INTERFACE)?;
    h.string(p, "200", GAME_INTERFACE, 1)?;
    for i in 0..4 {
        h.string(p, health, GAME_INTERFACE, 13 + i)?;
    }
    let region = session(h, s)?.region.clone();
    let l = h.base(&region)?;
    let x = h.next_int(4)?;
    let y = h.next_int(6)?;
    h.teleport(p, transform(l, 32 + x, 49 + y, 0))?;
    h.varp(p, 1147, 0)?;
    h.npc_id_dialogue(
        p,
        SQUIRE_DIALOGUE,
        Face::Furious,
        &[
            "You must defend the Void Knight while the portals are",
            "unsummoned. The ritual takes twenty minutes though,",
            "so you can help out by destroying them yourselves!",
            "Now GO GO GO!",
        ],
    )
}

/// `initBarricadesList()`.
fn init_barricades_list<H: Host>(h: &mut H, s: usize) -> Result<()> {
    let region = session(h, s)?.region.clone();
    for object in h.region_objects(&region)? {
        for (x, y) in OBJECT_OFFSETS {
            let (lx, ly) = h.object_local(&object)?;
            if lx == x && ly == y && h.object_id(&object)? != PHANTOM_OBJECT {
                session(h, s)?.barricades.push(object.clone());
            }
        }
    }
    Ok(())
}

/// `spawnNPCs()`.
fn spawn_npcs<H: Host>(h: &mut H, s: usize) -> Result<()> {
    let (region, boat) = {
        let x = session(h, s)?;
        (x.region.clone(), x.boat)
    };
    let l = h.base(&region)?;
    let base = match boat.ordinal() {
        1 => 6150,
        2 => 7551,
        _ => 6142,
    };
    let offsets = [(4, 31), (56, 28), (45, 10), (21, 9)];
    for (i, (x, y)) in offsets.into_iter().enumerate() {
        let n = h.npc_create(base + i as i32, transform(l, x, y, 0))?;
        session(h, s)?.portals[i] = Some(n);
    }
    let id = 3782 + if h.next_boolean()? { 3 } else { 0 };
    let squire = h.npc_create(id, transform(l, 32, 32, 0))?;
    session(h, s)?.squire = Some(squire.clone());
    add_npc(h, s, &squire)?;
    for i in 0..4 {
        let npc = session(h, s)?.portals[i].clone().ok_or(Error::Null)?;
        add_npc(h, s, &npc)?;
        let id = h.npc_id(&npc)?;
        h.npc_transform(&npc, id.wrapping_add(4))?;
    }
    let knight = h.npc_create(3781, transform(l, 30, 47, 0))?;
    add_npc(h, s, &knight)?;
    Ok(())
}

/// `addNPC(npc)`.
pub fn add_npc<H: Host>(h: &mut H, s: usize, npc: &H::N) -> Result<()> {
    h.set_npc_session(npc, s)?;
    h.set_no_spawn_return(npc)?;
    h.npc_init(npc)
}
