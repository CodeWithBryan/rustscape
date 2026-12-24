//! Dragon Slayer's content outside its dialogues and its quest class: the
//! pinned DragonSlayerPlugin (Melzar's maze doors, ladders and chest, the
//! coloured key doors, the map pieces' "study", the Dwarven Mine chest, the
//! Lady Lumbridge's repair, Crandor's entrances, climbs, secret door and
//! wall, Elvarg's and Wormbrain's "attack", Oziach's "trade", the
//! destinations and walk flags), CrandorMapPlugin, DSMagicDoorPlugin with
//! DragonSlayer's companion `handleMagicDoor` and its pulse, DSListeners,
//! and the NPC classes MazeDemonNPC, MazeGhostNPC, MazeSkeletonNPC,
//! MazeZombieNPC, ZombieRatNPC, WormbrainNPC, MeldarMadNPC and ElvargNPC
//! (their members outside combat swings). The quest class itself is
//! `world::content::varrock::dragon_slayer` (the quests corpus).
//!
//! Differential corpus: `fixtures/dragon-slayer` (oracle/dragon-slayer),
//! replayed by `tests/dragon_slayer.rs` over this module with the oracle's
//! declared state. Every outside call is a [`Host`] method.

pub const PLUGIN_CLASS: &str =
    "content.region.misthalin.varrock.quest.dragonslayer.DragonSlayerPlugin";

pub const MAZE_KEY: i32 = 1542;
pub const RED_KEY: i32 = 1543;
pub const ORANGE_KEY: i32 = 1544;
pub const YELLOW_KEY: i32 = 1545;
pub const BLUE_KEY: i32 = 1546;
pub const PURPLE_KEY: i32 = 1547;
pub const GREEN_KEY: i32 = 1548;
pub const MAZE_PIECE: i32 = 1535;
pub const WORMBRAIN_PIECE: i32 = 1536;
pub const MAGIC_PIECE: i32 = 1537;
pub const CRANDOR_MAP: i32 = 1538;
pub const NAILS: (i32, i32) = (1539, 30);
pub const PLANK: i32 = 960;
pub const HAMMER: i32 = 2347;
pub const ELVARG_HEAD: i32 = 11279;
pub const MAP_COMPONENT: i32 = 547;
pub const ELVARG: i32 = 742;
pub const WORMBRAIN: i32 = 745;
pub const OZIACH: i32 = 747;
pub const MELZAR: i32 = 753;
pub const MAGIC_DOOR: i32 = 25115;
pub const DWARF_CHEST: i32 = 2587;
/// DSChestDialogue's key.
pub const DS_CHEST_DIALOGUE: i32 = 3802875;
/// DSListeners' Wormbrain cell door.
pub const CELL_DOOR: i32 = 40184;
/// `UseWithHandler.ITEM_TYPE` and `OBJECT_TYPE`.
pub const ITEM_TYPE: i32 = 0;
pub const OBJECT_TYPE: i32 = 2;
/// DSMagicDoorPlugin's `IDS`: the lobster pot, unfired bowl, silk and
/// wizard's mind bomb, in the saved flags' order.
pub const DOOR_ITEMS: [i32; 4] = [301, 1791, 950, 1907];
/// DSMagicDoorPlugin's `LOC`.
pub const DOOR_LOC: Loc = [3049, 9840, 0];
pub const HAMMER_ANIM: i32 = 3676;
pub const CLIMB_UP: i32 = 828;
pub const CLIMB_DOWN: i32 = 827;
pub const RAT_TAIL: i32 = 300;
pub const BONES: i32 = 526;
pub const ZOMBIE_RATS: [i32; 3] = [6088, 6089, 6090];
/// MeldarMadNPC's `MESSAGES`.
pub const MELZAR_MESSAGES: [&str; 4] = [
    "Feel the wrath of my feet!",
    "By the power of custard!",
    "Let me drink my tea in peace.",
    "Leave me alone, I need to feed my pet rock.",
];
/// `Skills.ATTACK`, `DEFENCE`, `STRENGTH`, `MAGIC`.
pub const ATTACK: i32 = 0;
pub const DEFENCE: i32 = 1;
pub const STRENGTH: i32 = 2;
pub const MAGIC: i32 = 6;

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

/// A scenery as the classes see it (id, tile, rotation).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Scenery {
    pub id: i32,
    pub at: Loc,
    pub rotation: i32,
}
impl Scenery {
    /// `Scenery.transform(id)`: the same tile and rotation.
    pub fn transform(self, id: i32) -> Scenery {
        Scenery { id, ..self }
    }
}

/// The node an option handler is invoked on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Node<N> {
    Scenery(Scenery),
    Npc(N),
    Item(i32),
}

/// An entity: the player, or an NPC.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Who<P, N> {
    Player(P),
    Npc(N),
}

/// A container of the player's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Container {
    Inventory,
    Bank,
}
impl Container {
    pub fn name(self) -> &'static str {
        match self {
            Container::Inventory => "inventory",
            Container::Bank => "bank",
        }
    }
}

/// The combat styles `isAttackable` is asked with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    Melee,
    Range,
    Magic,
}
impl Style {
    pub fn name(self) -> &'static str {
        match self {
            Style::Melee => "MELEE",
            Style::Range => "RANGE",
            Style::Magic => "MAGIC",
        }
    }
}

/// `Direction`, in the original's order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    NorthWest,
    North,
    NorthEast,
    West,
    East,
    SouthWest,
    South,
    SouthEast,
}
impl Direction {
    pub const ALL: [Direction; 8] = [
        Direction::NorthWest,
        Direction::North,
        Direction::NorthEast,
        Direction::West,
        Direction::East,
        Direction::SouthWest,
        Direction::South,
        Direction::SouthEast,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Direction::NorthWest => "NORTH_WEST",
            Direction::North => "NORTH",
            Direction::NorthEast => "NORTH_EAST",
            Direction::West => "WEST",
            Direction::East => "EAST",
            Direction::SouthWest => "SOUTH_WEST",
            Direction::South => "SOUTH",
            Direction::SouthEast => "SOUTH_EAST",
        }
    }
    pub fn of_name(name: &str) -> Option<Direction> {
        Direction::ALL.into_iter().find(|d| d.name() == name)
    }
    pub fn step(self) -> (i32, i32) {
        match self {
            Direction::NorthWest => (-1, 1),
            Direction::North => (0, 1),
            Direction::NorthEast => (1, 1),
            Direction::West => (-1, 0),
            Direction::East => (1, 0),
            Direction::SouthWest => (-1, -1),
            Direction::South => (0, -1),
            Direction::SouthEast => (1, -1),
        }
    }
    /// `Direction.getLogicalDirection(location, l)`.
    pub fn logical(from: Loc, to: Loc) -> Direction {
        let dx = (to[0] - from[0]).abs();
        let dy = (to[1] - from[1]).abs();
        if dx > dy {
            if to[0] > from[0] {
                Direction::East
            } else {
                Direction::West
            }
        } else if to[1] < from[1] {
            Direction::South
        } else {
            Direction::North
        }
    }
}

/// The classes of this content, in DragonSlayer.newInstance's order (the
/// listener last).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    CrandorMap,
    Plugin,
    MagicDoor,
    MazeDemon,
    MazeGhost,
    MazeSkeleton,
    MazeZombie,
    MeldarMad,
    Wormbrain,
    ZombieRat,
    Elvarg,
    Listeners,
}
impl Class {
    pub const ALL: [Class; 12] = [
        Class::CrandorMap,
        Class::Plugin,
        Class::MagicDoor,
        Class::MazeDemon,
        Class::MazeGhost,
        Class::MazeSkeleton,
        Class::MazeZombie,
        Class::MeldarMad,
        Class::Wormbrain,
        Class::ZombieRat,
        Class::Elvarg,
        Class::Listeners,
    ];
    pub fn simple_name(self) -> &'static str {
        match self {
            Class::CrandorMap => "CrandorMapPlugin",
            Class::Plugin => "DragonSlayerPlugin",
            Class::MagicDoor => "DSMagicDoorPlugin",
            Class::MazeDemon => "MazeDemonNPC",
            Class::MazeGhost => "MazeGhostNPC",
            Class::MazeSkeleton => "MazeSkeletonNPC",
            Class::MazeZombie => "MazeZombieNPC",
            Class::MeldarMad => "MeldarMadNPC",
            Class::Wormbrain => "WormbrainNPC",
            Class::ZombieRat => "ZombieRatNPC",
            Class::Elvarg => "ElvargNPC",
            Class::Listeners => "DSListeners",
        }
    }
    pub fn of_simple_name(name: &str) -> Option<Class> {
        Class::ALL.into_iter().find(|c| c.simple_name() == name)
    }
    /// An NPC class's `getIds()`.
    pub fn ids(self) -> &'static [i32] {
        match self {
            Class::MazeDemon => &[82],
            Class::MazeGhost => &[103],
            Class::MazeSkeleton => &[90],
            Class::MazeZombie => &[75],
            Class::MeldarMad => &[MELZAR],
            Class::Wormbrain => &[WORMBRAIN],
            Class::ZombieRat => &ZOMBIE_RATS,
            Class::Elvarg => &[ELVARG],
            _ => &[],
        }
    }
    /// The NPC class of an NPC id.
    pub fn of_npc(id: i32) -> Option<Class> {
        Class::ALL.into_iter().find(|c| c.ids().contains(&id))
    }
}

/// DragonSlayer.newInstance's `definePlugins`, by simple name (its own
/// corpus is the quests one; the DragonSlayer "define" case records it).
pub const QUEST_PLUGINS: [&str; 18] = [
    "CrandorMapPlugin",
    "DragonSlayerPlugin",
    "DSMagicDoorPlugin",
    "DragonSlayerCutscene",
    "MazeDemonNPC",
    "MazeGhostNPC",
    "MazeSkeletonNPC",
    "MazeZombieNPC",
    "MeldarMadNPC",
    "WormbrainNPC",
    "ZombieRatNPC",
    "DSChestDialogue",
    "GuildmasterDialogue",
    "ElvargNPC",
    "WormbrainDialogue",
    "OziachDialogue",
    "NedDialogue",
    "DukeHoracioDialogue",
];

/// The options DragonSlayerPlugin registers, in its `newInstance` order:
/// (definition kind, id, option).
pub const PLUGIN_OPTIONS: [(Kind, i32, &str); 36] = [
    (Kind::Scenery, MAGIC_DOOR, "open"),
    (Kind::Npc, OZIACH, "trade"),
    (Kind::Scenery, 2595, "open"),
    (Kind::Scenery, 32968, "open"),
    (Kind::Scenery, 2602, "open"),
    (Kind::Scenery, 2596, "open"),
    (Kind::Scenery, 1752, "climb-up"),
    (Kind::Scenery, 25038, "climb-up"),
    (Kind::Scenery, 25214, "open"),
    (Kind::Scenery, 1746, "climb-down"),
    (Kind::Scenery, 2605, "climb-down"),
    (Kind::Scenery, 2597, "open"),
    (Kind::Scenery, 1747, "climb-up"),
    (Kind::Scenery, 25045, "climb-down"),
    (Kind::Scenery, 2598, "open"),
    (Kind::Scenery, 2599, "open"),
    (Kind::Scenery, 2600, "open"),
    (Kind::Scenery, 2601, "open"),
    (Kind::Scenery, 2603, "open"),
    (Kind::Scenery, 2604, "search"),
    (Kind::Scenery, 2604, "close"),
    (Kind::Scenery, 1755, "climb-up"),
    (Kind::Item, MAZE_PIECE, "study"),
    (Kind::Item, MAGIC_PIECE, "study"),
    (Kind::Item, WORMBRAIN_PIECE, "study"),
    (Kind::Item, CRANDOR_MAP, "study"),
    (Kind::Scenery, DWARF_CHEST, "open"),
    (Kind::Npc, WORMBRAIN, "talk-to"),
    (Kind::Scenery, 25036, "repair"),
    (Kind::Scenery, 2589, "repair"),
    (Kind::Scenery, 25154, "enter"),
    (Kind::Scenery, 2606, "open"),
    (Kind::Scenery, 25213, "climb"),
    (Kind::Scenery, 25161, "climb-over"),
    (Kind::Npc, ELVARG, "attack"),
    (Kind::Npc, WORMBRAIN, "attack"),
];

/// A definition kind of a handler map.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Scenery,
    Npc,
    Item,
}

/// What a pulse of this content does when it runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PulseKind<N> {
    /// handleMagicDoor's `Pulse(1, player)` over the door at (3050, 9839).
    MagicDoor { object: Scenery, counter: i32 },
    /// ElvargNPC.commenceDeath's `Pulse(1, this)`: face three steps out.
    ElvargFace { npc: N, direction: Direction },
    /// ElvargNPC.finalizeDeath's `Pulse(1)`: the head scenery and the head.
    ElvargHead { object: Scenery, counter: i32 },
}

/// A pulse submitted to the world pulser (its node checks are the player's
/// or the NPC's, active while they are in the world).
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
    pub fn update<H: Host<N = N> + ?Sized>(
        &mut self,
        h: &mut H,
        p: &H::P,
    ) -> (bool, Option<Error>) {
        if !self.running {
            return (true, None);
        }
        self.ticks += 1;
        if self.ticks >= self.delay {
            self.ticks = 0;
            match self.pulse(h, p) {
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
    /// The body (`pulse()`); `p` is the player the pulse was made for.
    pub fn pulse<H: Host<N = N> + ?Sized>(&mut self, h: &mut H, p: &H::P) -> Result<bool> {
        match &mut self.kind {
            PulseKind::MagicDoor { object, counter } => {
                let object = *object;
                let now = *counter;
                *counter += 1;
                match now {
                    4 => {
                        let start = h.location(p)?;
                        let end = if h.location(p)?[0] == 3051 {
                            [3049, 9840, 0]
                        } else {
                            [3051, 9840, 0]
                        };
                        h.agility_walk(p, start, end)?;
                    }
                    5 => h.scenery_animation(p, Some(&object), 6637)?,
                    6 => {
                        h.scenery_animation(p, Some(&object), 6635)?;
                        return Ok(true);
                    }
                    _ => {}
                }
                Ok(false)
            }
            PulseKind::ElvargFace { npc, direction } => {
                let (sx, sy) = direction.step();
                let centre = h.npc_centre(npc)?;
                let npc = npc.clone();
                h.face_location(
                    &Who::Npc(npc),
                    [centre[0] + sx * 3, centre[1] + sy * 3, centre[2] % 4],
                )?;
                Ok(true)
            }
            PulseKind::ElvargHead { object, counter } => {
                *counter += 1;
                let (object, now) = (*object, *counter);
                let killer = Who::Player(p.clone());
                if now == 1 {
                    h.animate(&killer, 6654)?;
                } else if now == 4 {
                    h.scenery_replace(&object, &object.transform(25203))?;
                    if !h.add(p, ELVARG_HEAD, 1)? {
                        h.ground_create(p, ELVARG_HEAD, 1)?;
                    }
                    h.animate(&killer, 6655)?;
                    h.unlock(&killer)?;
                } else if now == 12 {
                    let there = h.get_object(object.at)?;
                    h.scenery_remove(there.as_ref())?;
                    return Ok(true);
                }
                Ok(false)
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

    // Registrations (the class scan's).
    /// `SceneryDefinition`/`NPCDefinition`/`ItemDefinition.forId(id)
    /// .getHandlers().put("option:" + option, handler)`.
    fn option_handler(&mut self, kind: Kind, id: i32, option: &str, class: Class) -> Result<()>;
    /// `UseWithHandler.addHandler(id, type, handler)` with its allowed nodes.
    fn use_handler(&mut self, id: i32, kind: i32, class: Class, allowed: &[i32]) -> Result<()>;
    /// AbstractNPC's `newInstance`: the class for its ids.
    fn abstract_npc(&mut self, class: Class, ids: &[i32]) -> Result<()>;
    /// InteractionListener `on(id, SCENERY, options...)`.
    fn on_scenery(&mut self, id: i32, options: &[&str]) -> Result<()>;
    /// InteractionListener `setDest(NPC, ids, options...)`.
    fn set_dest_npc(&mut self, ids: &[i32], options: &[&str]) -> Result<()>;
    /// `ClassScanner.definePlugins`'s plugin.
    fn define_plugin(&mut self, name: &str) -> Result<()>;

    // The player.
    fn location(&mut self, p: &Self::P) -> Result<Loc>;
    /// `quest.getStage(player)` (Dragon Slayer).
    fn quest_stage(&mut self, p: &Self::P) -> Result<i32>;
    /// ContentAPI `getQuestStage(player, quest)` by the quest's name.
    fn api_quest_stage(&mut self, p: &Self::P, quest: &str) -> Result<i32>;
    fn contains_item(&mut self, p: &Self::P, c: Container, id: i32, amount: i32) -> Result<bool>;
    /// `inventory.remove(item)`.
    fn remove(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<bool>;
    /// `inventory.add(item)`.
    fn add(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<bool>;
    /// `GroundItemManager.create(item, player)`.
    fn ground_create(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<()>;
    /// `GroundItemManager.create(item, location, player)`.
    fn ground_create_at(
        &mut self,
        p: Option<&Self::P>,
        id: i32,
        amount: i32,
        at: Loc,
    ) -> Result<()>;
    /// `player.getPacketDispatch().sendMessage(text)`.
    fn message(&mut self, p: &Self::P, text: &str) -> Result<()>;
    /// ContentAPI `sendMessage(player, text)`.
    fn api_message(&mut self, p: &Self::P, text: &str) -> Result<()>;
    /// ContentAPI `handleAutowalkDoor(player, door)` (its answer is not read).
    fn autowalk_door(&mut self, p: &Self::P, door: &Scenery) -> Result<()>;
    /// `ClimbActionHandler.climb(player, animation, destination)`.
    fn climb(&mut self, p: &Self::P, animation: i32, to: Loc) -> Result<()>;
    /// `ClimbActionHandler.climbLadder(player, ladder, option)` (its answer
    /// is not read).
    fn climb_ladder(&mut self, p: &Self::P, ladder: &Scenery, option: &str) -> Result<()>;
    /// `new ForceMovement(player, start, end, Animation(839)).run(player, speed)`.
    fn force_movement(
        &mut self,
        p: &Self::P,
        start: Loc,
        end: Loc,
        animation: i32,
        speed: i32,
    ) -> Result<()>;
    /// `AgilityHandler.walk(player, 0, start, end, null, 0.0, null)`.
    fn agility_walk(&mut self, p: &Self::P, start: Loc, end: Loc) -> Result<()>;
    /// `player.getAchievementDiaryManager().finishTask(player, KARAMJA, level, index)`.
    fn finish_karamja_task(&mut self, p: &Self::P, level: i32, index: i32) -> Result<()>;
    /// The saved quest data's `getDragonSlayerAttribute(name)`.
    fn ds_attribute(&mut self, p: &Self::P, name: &str) -> Result<bool>;
    fn set_ds_attribute(&mut self, p: &Self::P, name: &str, value: bool) -> Result<()>;
    /// `getDragonSlayerItem(name)`.
    fn ds_item(&mut self, p: &Self::P, name: &str) -> Result<bool>;
    /// `getDragonSlayerItems()[index] = true`.
    fn set_ds_item(&mut self, p: &Self::P, index: usize) -> Result<()>;
    fn ds_planks(&mut self, p: &Self::P) -> Result<i32>;
    fn set_ds_planks(&mut self, p: &Self::P, planks: i32) -> Result<()>;
    /// ContentAPI `setVarp(player, varp, value)`.
    fn set_varp(&mut self, p: &Self::P, varp: i32, value: i32) -> Result<()>;
    /// `player.getInterfaceManager().open(new Component(id))`.
    fn open_interface(&mut self, p: &Self::P, id: i32) -> Result<()>;
    /// `player.getPacketDispatch().sendSceneryAnimation(object, animation)`.
    fn scenery_animation(
        &mut self,
        p: &Self::P,
        object: Option<&Scenery>,
        animation: i32,
    ) -> Result<()>;
    /// `player.face(npc)`.
    fn face(&mut self, p: &Self::P, n: &Self::N) -> Result<()>;
    /// `player.getProperties().getCombatPulse().attack(npc)`.
    fn player_attack(&mut self, p: &Self::P, n: &Self::N) -> Result<()>;
    /// `ItemDefinition`'s name of an item (`Item.getName()`).
    fn item_name(&mut self, id: i32) -> Result<String>;

    // The dialogue interpreter.
    fn send_dialogue(&mut self, p: &Self::P, lines: &[&str]) -> Result<()>;
    fn send_item_message(&mut self, p: &Self::P, id: i32, lines: &[&str]) -> Result<()>;
    /// `sendDialogues(npc, null, lines)`.
    fn send_npc_dialogues(&mut self, p: &Self::P, n: &Self::N, lines: &[&str]) -> Result<()>;
    /// `interpreter.open(key, npc?, true?)`.
    fn open_dialogue(
        &mut self,
        p: &Self::P,
        key: i32,
        npc: Option<&Self::N>,
        flag: bool,
    ) -> Result<()>;

    // Entities.
    fn animate(&mut self, who: &Who<Self::P, Self::N>, id: i32) -> Result<()>;
    fn face_location(&mut self, who: &Who<Self::P, Self::N>, at: Loc) -> Result<()>;
    /// `lock(ticks)` (`None`: `lock()`).
    fn lock(&mut self, who: &Who<Self::P, Self::N>, ticks: Option<i32>) -> Result<()>;
    fn unlock(&mut self, who: &Who<Self::P, Self::N>) -> Result<()>;

    // NPCs.
    fn npc_id(&mut self, n: &Self::N) -> Result<i32>;
    /// The NPC's `getLocation()`.
    fn npc_location(&mut self, n: &Self::N) -> Result<Loc>;
    /// The NPC's `getCenterLocation()` (unrecorded).
    fn npc_centre(&mut self, n: &Self::N) -> Result<Loc>;
    /// `npc.getProperties().getCombatPulse().attack(player)`.
    fn npc_attack(&mut self, n: &Self::N, p: &Self::P) -> Result<()>;
    fn open_shop(&mut self, n: &Self::N, p: &Self::P) -> Result<()>;
    fn send_chat(&mut self, n: &Self::N, text: &str) -> Result<()>;
    fn set_direction(&mut self, n: &Self::N, d: Direction) -> Result<()>;
    /// The NPC's direction (`getDirection()`).
    fn direction(&mut self, n: &Self::N) -> Result<Direction>;
    /// `getSkills().setLevel(skill, level)`.
    fn set_level(&mut self, n: &Self::N, skill: i32, level: i32) -> Result<()>;
    /// The base classes' members the classes call through `super`.
    fn super_init(&mut self, n: &Self::N) -> Result<()>;
    fn super_finalize_death(
        &mut self,
        n: &Self::N,
        killer: Option<&Who<Self::P, Self::N>>,
    ) -> Result<()>;
    fn super_tick_actions(&mut self, n: &Self::N) -> Result<()>;
    fn super_attackable(
        &mut self,
        n: &Self::N,
        entity: &Who<Self::P, Self::N>,
        style: Option<Style>,
        message: bool,
    ) -> Result<bool>;
    /// `DeathTask.isDead(npc)`.
    fn is_dead(&mut self, n: &Self::N) -> Result<bool>;
    /// `getProperties().getCombatPulse().isAttacking()`.
    fn is_attacking(&mut self, n: &Self::N) -> Result<bool>;
    /// An entity's `getLocation()` (the player's or an NPC's).
    fn entity_location(&mut self, who: &Who<Self::P, Self::N>) -> Result<Loc> {
        match who {
            Who::Player(p) => self.location(p),
            Who::Npc(n) => self.npc_location(n),
        }
    }

    // The world.
    /// `RegionManager.getObject(location)`.
    fn get_object(&mut self, at: Loc) -> Result<Option<Scenery>>;
    /// `RegionManager.getLocalNPCs(location)`.
    fn local_npcs(&mut self, at: Loc) -> Result<Vec<Self::N>>;
    /// A scenery's `getCenterLocation()` (unrecorded).
    fn scenery_centre(&mut self, object: &Scenery) -> Result<Loc>;
    fn scenery_replace(&mut self, remove: &Scenery, construct: &Scenery) -> Result<()>;
    fn scenery_add(&mut self, object: &Scenery) -> Result<()>;
    /// `SceneryBuilder.remove(object)` (a null object throws).
    fn scenery_remove(&mut self, object: Option<&Scenery>) -> Result<()>;
    /// `GameWorld.getPulser().submit(pulse)`, made for the player (the
    /// pulse's checks and the head's killer).
    fn submit(&mut self, p: &Self::P, pulse: Pulse<Self::N>) -> Result<()>;
    /// `RandomFunction.random(a, b)` (`b` None: `random(a)`).
    fn random(&mut self, a: i32, b: Option<i32>) -> Result<i32>;
}

/// The class scan's registration of one class: an OptionHandler's or
/// UseWithHandler's `newInstance`, AbstractNPC's `newInstance`, the
/// listener's `defineListeners`.
pub fn define<H: Host + ?Sized>(h: &mut H, class: Class) -> Result<()> {
    match class {
        Class::CrandorMap => {
            let allowed = [MAGIC_PIECE, MAZE_PIECE, WORMBRAIN_PIECE];
            for id in [MAGIC_PIECE, MAZE_PIECE, WORMBRAIN_PIECE] {
                h.use_handler(id, ITEM_TYPE, class, &allowed)?;
            }
            Ok(())
        }
        Class::Plugin => {
            for (kind, id, option) in PLUGIN_OPTIONS {
                h.option_handler(kind, id, option, class)?;
            }
            Ok(())
        }
        Class::MagicDoor => h.use_handler(MAGIC_DOOR, OBJECT_TYPE, class, &DOOR_ITEMS),
        Class::Listeners => {
            h.on_scenery(CELL_DOOR, &["open"])?;
            h.set_dest_npc(&[WORMBRAIN], &["talk-to"])
        }
        _ => h.abstract_npc(class, class.ids()),
    }
}

/// DragonSlayer.newInstance's `definePlugins` (the quest's own registration;
/// its plugins are defined by [`define`]).
pub fn define_quest_plugins<H: Host + ?Sized>(h: &mut H) -> Result<()> {
    for name in QUEST_PLUGINS {
        h.define_plugin(name)?;
    }
    Ok(())
}

const SLAIN: [&str; 2] = [
    "You have already slain the dragon. Now you just need to return to Oziach for",
    "your reward!",
];

fn scenery_of<N>(node: &Node<N>) -> Result<Scenery> {
    match node {
        Node::Scenery(o) => Ok(*o),
        _ => Err(Error::Cast),
    }
}

fn npc_of<N: Clone>(node: &Node<N>) -> Result<N> {
    match node {
        Node::Npc(n) => Ok(n.clone()),
        _ => Err(Error::Cast),
    }
}

fn distance(a: Loc, b: Loc) -> f64 {
    let (dx, dy) = (a[0] - b[0], a[1] - b[1]);
    f64::from(dx * dx + dy * dy).sqrt()
}

/// `Location.withinDistance(other, dist)`.
pub fn within_distance(a: Loc, b: Loc, dist: i32) -> bool {
    a[2] == b[2] && distance(a, b) <= f64::from(dist)
}

/// `withinDistance(other)`: MapDistance.RENDERING (15).
pub fn within_render(a: Loc, b: Loc) -> bool {
    within_distance(a, b, 15)
}

fn has<H: Host + ?Sized>(h: &mut H, p: &H::P, id: i32) -> Result<bool> {
    h.contains_item(p, Container::Inventory, id, 1)
}

/// DragonSlayerPlugin's `handle(player, node, option)`.
pub fn plugin<H: Host + ?Sized>(
    h: &mut H,
    p: &H::P,
    node: &Node<H::N>,
    option: &str,
) -> Result<bool> {
    let id = match node {
        Node::Item(id) => *id,
        Node::Scenery(o) => o.id,
        Node::Npc(n) => h.npc_id(n)?,
    };
    match id {
        1755 => {
            if within_render(h.location(p)?, [2939, 9656, 0]) {
                h.climb(p, CLIMB_UP, [2939, 3256, 0])?;
            } else {
                h.climb_ladder(p, &scenery_of(node)?, option)?;
                return Ok(true);
            }
        }
        ELVARG => {
            if h.quest_stage(p)? == 40 && has(h, p, ELVARG_HEAD)? {
                h.message(p, SLAIN[0])?;
                h.message(p, SLAIN[1])?;
                return Ok(true);
            }
            if h.quest_stage(p)? > 40 {
                h.message(p, "You have already slain Elvarg the dragon.")?;
                return Ok(true);
            }
            let n = npc_of(node)?;
            h.player_attack(p, &n)?;
            h.face(p, &n)?;
        }
        25161 => {
            if h.location(p)?[0] >= 2847 {
                wall_jump(h, p)?;
                return Ok(true);
            }
            if h.quest_stage(p)? == 40 && has(h, p, ELVARG_HEAD)? {
                h.message(p, SLAIN[0])?;
                h.message(p, SLAIN[1])?;
                return Ok(true);
            }
            if h.quest_stage(p)? > 40 {
                h.message(p, "You have already slain the dragon.")?;
                return Ok(true);
            }
            if h.quest_stage(p)? == 40 && !has(h, p, ELVARG_HEAD)? {
                wall_jump(h, p)?;
                if h.location(p)?[0] <= 2845 {
                    let at = h.location(p)?;
                    for n in h.local_npcs(at)? {
                        if h.npc_id(&n)? == ELVARG {
                            h.npc_attack(&n, p)?;
                            return Ok(true);
                        }
                    }
                }
            }
        }
        25213 => {
            h.climb(p, CLIMB_UP, [2834, 3258, 0])?;
            h.finish_karamja_task(p, 1, 2)?;
        }
        2606 => {
            if h.location(p)?[1] < 9600 && !h.ds_attribute(p, "memorized")? && h.quest_stage(p)? != 100 {
                h.message(p, "The door is securely locked.")?;
            } else {
                if !h.ds_attribute(p, "memorized")? {
                    h.message(p, "You found a secret door.")?;
                    h.message(p, "You remember where the secret door is for future reference.")?;
                }
                h.finish_karamja_task(p, 1, 1)?;
                h.set_ds_attribute(p, "memorized", true)?;
                h.autowalk_door(p, &scenery_of(node)?)?;
            }
        }
        25154 => h.climb(p, CLIMB_UP, [2833, 9658, 0])?,
        25036 | 2589 => return repair(h, p),
        CRANDOR_MAP => h.open_interface(p, MAP_COMPONENT)?,
        WORMBRAIN => {
            if option == "attack" {
                h.player_attack(p, &npc_of(node)?)?;
                return Ok(true);
            }
            let n = npc_of(node)?;
            h.open_dialogue(p, WORMBRAIN, Some(&n), false)?;
        }
        MAZE_PIECE => h.send_item_message(
            p,
            MAZE_PIECE,
            &["This is a piece of map that you found in Melzar's Maze. You will need to join it to the other two map pieces before you can see the route to Crandor."],
        )?,
        WORMBRAIN_PIECE => h.send_item_message(
            p,
            WORMBRAIN_PIECE,
            &["This is a piece of map that you got from Wormbrain, the goblin thief. You will need to join it to the other two map pieces before you can see the route to Crandor."],
        )?,
        MAGIC_PIECE => h.send_item_message(
            p,
            MAGIC_PIECE,
            &["This is a piece of map that you found in a secret chest in the Dwarven Mine. You will need to join it to the other two map pieces before you can see the route to Crandor."],
        )?,
        DWARF_CHEST => {
            if !has(h, p, MAGIC_PIECE)? && !h.contains_item(p, Container::Bank, MAGIC_PIECE, 1)? {
                h.open_dialogue(p, DS_CHEST_DIALOGUE, None, false)?;
            } else {
                h.message(p, "You already have the map piece.")?;
            }
        }
        MAGIC_DOOR => {
            magic_door(h, p, true)?;
            return Ok(true);
        }
        OZIACH => {
            let n = npc_of(node)?;
            match h.quest_stage(p)? {
                100 => h.open_shop(&n, p)?,
                20 | 30 | 40 | 15 | 10 => {
                    let id = h.npc_id(&n)?;
                    h.open_dialogue(p, id, Some(&n), true)?;
                }
                _ => h.send_npc_dialogues(
                    p,
                    &n,
                    &["I ain't got nothing to sell ye, adventurer. Leave me be!"],
                )?,
            }
        }
        _ => {
            melzar_maze(h, p, node, option, id)?;
        }
    }
    Ok(true)
}

/// Crandor's wall: `ForceMovement(player, here, here + (x == 2845 ? 2 : -2), 839).run(player, 10)`.
fn wall_jump<H: Host + ?Sized>(h: &mut H, p: &H::P) -> Result<()> {
    let start = h.location(p)?;
    let here = h.location(p)?;
    let step = if h.location(p)?[0] == 2845 { 2 } else { -2 };
    let end = [here[0] + step, here[1], here[2] % 4];
    h.force_movement(p, start, end, 839, 10)
}

/// The Lady Lumbridge's hole (25036 and 2589, "repair").
fn repair<H: Host + ?Sized>(h: &mut H, p: &H::P) -> Result<bool> {
    if h.ds_attribute(p, "memorized")? {
        h.send_dialogue(
            p,
            &[
                "You don't need to mess about with broken ships now that you have",
                "found the secret passage from Karamja.",
            ],
        )?;
        return Ok(true);
    }
    if !h.contains_item(p, Container::Inventory, NAILS.0, NAILS.1)? {
        h.send_dialogue(p, &["You need 30 steel nails to attach the plank with."])?;
        return Ok(true);
    }
    if !has(h, p, PLANK)? {
        h.send_dialogue(
            p,
            &["You'll need to use wooden planks on this hole to patch it up."],
        )?;
        return Ok(true);
    }
    if !has(h, p, HAMMER)? {
        h.send_dialogue(p, &["You need a hammer to force the nails in with."])?;
        return Ok(true);
    }
    if h.remove(p, NAILS.0, NAILS.1)? && h.remove(p, PLANK, 1)? {
        h.lock(&Who::Player(p.clone()), Some(2))?;
        h.animate(&Who::Player(p.clone()), HAMMER_ANIM)?;
        let planks = h.ds_planks(p)?;
        h.set_ds_planks(p, planks.wrapping_add(1))?;
        if h.ds_planks(p)? < 3 {
            h.send_dialogue(
                p,
                &[
                    "You nail a plank over the hole, but you still need more planks to",
                    "close the hole completely.",
                ],
            )?;
        } else {
            h.set_ds_attribute(p, "repaired", true)?;
            h.set_varp(p, 177, 1967876)?;
            h.send_dialogue(
                p,
                &[
                    "You nail a final plank over the hole. You have successfully patched",
                    "the hole in the ship.",
                ],
            )?;
        }
    }
    Ok(true)
}

/// A coloured key door: the key used up and the door walked through, or
/// "securely locked". `true` when it opened (the original's `return true`).
fn key_door<H: Host + ?Sized>(h: &mut H, p: &H::P, door: &Node<H::N>, key: i32) -> Result<bool> {
    if !has(h, p, key)? {
        h.message(p, "This door is securely locked.")?;
        Ok(false)
    } else {
        h.remove(p, key, 1)?;
        h.message(p, "The key disintegrates as it unlocks the door.")?;
        h.autowalk_door(p, &scenery_of(door)?)?;
        Ok(true)
    }
}

/// DragonSlayerPlugin's `handleMelzarMaze` (its answer is not read).
fn melzar_maze<H: Host + ?Sized>(
    h: &mut H,
    p: &H::P,
    node: &Node<H::N>,
    option: &str,
    id: i32,
) -> Result<()> {
    match id {
        2603 => {
            h.message(p, "You open the chest.")?;
            let o = scenery_of(node)?;
            h.scenery_replace(&o, &o.transform(2604))?;
        }
        2605 => h.climb(p, CLIMB_DOWN, [2933, 9640, 0])?,
        2604 => match option {
            "search" => {
                if !has(h, p, MAZE_PIECE)? {
                    if !h.add(p, MAZE_PIECE, 1)? {
                        h.ground_create(p, MAZE_PIECE, 1)?;
                    }
                    h.send_item_message(p, MAZE_PIECE, &["You find a map piece in the chest."])?;
                } else {
                    h.message(p, "You find nothing in the chest.")?;
                }
            }
            "close" => {
                h.message(p, "You shut the chest.")?;
                let o = scenery_of(node)?;
                h.scenery_replace(&o, &o.transform(2603))?;
            }
            _ => {}
        },
        2601 => {
            key_door(h, p, node, GREEN_KEY)?;
        }
        2600 => {
            key_door(h, p, node, PURPLE_KEY)?;
        }
        2599 => {
            key_door(h, p, node, BLUE_KEY)?;
        }
        2598 => {
            key_door(h, p, node, YELLOW_KEY)?;
        }
        25045 => {
            if distance(h.location(p)?, [2925, 3259, 1]) < 3.0 {
                h.climb(p, CLIMB_UP, [2924, 3258, 0])?;
                return Ok(());
            }
            h.climb_ladder(p, &scenery_of(node)?, option)?;
        }
        1747 => {
            if distance(h.location(p)?, [2940, 3256, 1]) < 3.0 {
                h.climb(p, CLIMB_UP, [2940, 3256, 2])?;
                return Ok(());
            }
            h.climb_ladder(p, &scenery_of(node)?, option)?;
        }
        25214 => h.message(p, "The trapdoor can only be opened from below.")?,
        25038 => h.climb_ladder(p, &scenery_of(node)?, option)?,
        1752 => h.message(p, "The ladder is broken, I can't climb it.")?,
        1746 => {
            if distance(h.location(p)?, [2923, 3241, 1]) < 3.0 {
                h.climb(p, CLIMB_UP, [2923, 3241, 0])?;
                return Ok(());
            }
            if distance(h.location(p)?, [2932, 3245, 2]) < 3.0 {
                h.climb(p, CLIMB_UP, [2932, 3245, 1])?;
                return Ok(());
            }
            h.climb_ladder(p, &scenery_of(node)?, option)?;
        }
        2596 => {
            key_door(h, p, node, RED_KEY)?;
        }
        2597 => {
            // The orange door's locked branch has no break: it falls into
            // the locked doors' case below, as the original does.
            if key_door(h, p, node, ORANGE_KEY)? {
                return Ok(());
            }
            locked_door(h, p, node)?;
        }
        32968 | 2602 => locked_door(h, p, node)?,
        2595 => {
            if h.location(p)? == [2940, 3248, 0] {
                h.autowalk_door(p, &scenery_of(node)?)?;
                return Ok(());
            }
            if has(h, p, MAZE_KEY)? {
                h.message(p, "You use the key and the door opens.")?;
                h.autowalk_door(p, &scenery_of(node)?)?;
            } else {
                h.message(p, "This door is securely locked.")?;
            }
        }
        _ => {}
    }
    Ok(())
}

/// The maze's one-way doors (32968, 2602): open from the tiles they name.
fn locked_door<H: Host + ?Sized>(h: &mut H, p: &H::P, node: &Node<H::N>) -> Result<()> {
    for tiles in [
        &[[2931, 9640, 0]][..],
        &[[2927, 9649, 0]][..],
        &[[2924, 9654, 0], [2938, 3252, 0]][..],
    ] {
        let mut open = false;
        for &tile in tiles {
            if h.location(p)? == tile {
                open = true;
                break;
            }
        }
        if open {
            h.autowalk_door(p, &scenery_of(node)?)?;
            return Ok(());
        }
    }
    h.message(p, "The door is locked.")
}

/// DragonSlayerPlugin's `getDestination(node, n)`.
pub fn destination<H: Host + ?Sized>(
    h: &mut H,
    p: &H::P,
    target: &Node<H::N>,
) -> Result<Option<Loc>> {
    match target {
        Node::Scenery(o) if o.id == MAGIC_DOOR => {
            if h.location(p)?[0] <= 3049 {
                Ok(Some([3049, 9840, 0]))
            } else {
                Ok(Some([3051, 9840, 0]))
            }
        }
        Node::Scenery(o) if o.id == DWARF_CHEST => Ok(Some([3056, 9841, 0])),
        Node::Npc(n) => {
            if h.npc_id(n)? == WORMBRAIN {
                Ok(Some([3012, 3188, 0]))
            } else {
                Ok(None)
            }
        }
        _ => Ok(None),
    }
}

/// DragonSlayerPlugin's `isWalk()` and `isWalk(player, node)`.
pub fn walk<N>(node: &Node<N>) -> (bool, bool) {
    (false, !matches!(node, Node::Item(_)))
}

/// CrandorMapPlugin's `handle(event)`.
pub fn crandor_map<H: Host + ?Sized>(h: &mut H, p: &H::P) -> Result<bool> {
    if !has(h, p, MAGIC_PIECE)? || !has(h, p, MAZE_PIECE)? || !has(h, p, WORMBRAIN_PIECE)? {
        h.message(p, "You don't have all the map pieces yet.")?;
        return Ok(true);
    }
    if h.remove(p, MAGIC_PIECE, 1)?
        && h.remove(p, MAZE_PIECE, 1)?
        && h.remove(p, WORMBRAIN_PIECE, 1)?
    {
        h.add(p, CRANDOR_MAP, 1)?;
        h.send_item_message(
            p,
            CRANDOR_MAP,
            &["You put the three pieces together and assemble a map that shows the route through the reefs to Crandor."],
        )?;
    }
    Ok(true)
}

/// DSMagicDoorPlugin's `handle(event)`: `used` is the used item's id.
pub fn magic_door_use<H: Host + ?Sized>(h: &mut H, p: &H::P, used: i32) -> Result<bool> {
    if h.quest_stage(p)? < 20 {
        return Ok(true);
    }
    if h.remove(p, used, 1)? {
        let name = h.item_name(used)?.to_lowercase();
        h.message(p, &format!("You put {name} into the opening in the door."))?;
        let index = DOOR_ITEMS.iter().position(|&i| i == used).unwrap_or(0);
        h.set_ds_item(p, index)?;
        magic_door(h, p, false)?;
    }
    Ok(true)
}

/// DSMagicDoorPlugin's `getDestination(player, node)`.
pub const fn magic_door_destination() -> Loc {
    DOOR_LOC
}

/// DragonSlayer's `handleMagicDoor(player, interaction)`.
pub fn magic_door<H: Host + ?Sized>(h: &mut H, p: &H::P, interaction: bool) -> Result<bool> {
    let all = h.ds_item(p, "lobster")?
        && h.ds_item(p, "bowl")?
        && h.ds_item(p, "silk")?
        && h.ds_item(p, "wizard")?;
    if !all {
        if interaction {
            h.message(p, "You can't see any way to open the door.")?;
        }
        return Ok(true);
    }
    h.message(p, "The door opens...")?;
    let object = h.get_object([3050, 9839, 0])?.ok_or(Error::Null)?;
    h.face_location(&Who::Player(p.clone()), object.at)?;
    h.scenery_animation(p, Some(&object), 6636)?;
    h.submit(
        p,
        Pulse::new(1, PulseKind::MagicDoor { object, counter: 0 }),
    )?;
    Ok(true)
}

/// DSListeners' cell door (`on(CELL_DOOR_40184, SCENERY, "open")`).
pub fn cell_door<H: Host + ?Sized>(h: &mut H, p: &H::P) -> Result<bool> {
    h.api_message(p, "It's locked tight.")?;
    Ok(true)
}

/// DSListeners' `setDest(NPC, [745], "talk-to")`: the player's own tile
/// beside him (within one, max norm), else his, both on plane 0.
pub fn wormbrain_destination<H: Host + ?Sized>(h: &mut H, p: &H::P, n: &H::N) -> Result<Loc> {
    let here = h.location(p)?;
    let there = h.npc_location(n)?;
    let near =
        here[2] == there[2] && (here[0] - there[0]).abs().max((here[1] - there[1]).abs()) <= 1;
    // `Location.create(p.location.x, p.location.y, 0)`: each coordinate a
    // read of its own.
    if near {
        let (x, y) = (h.location(p)?[0], h.location(p)?[1]);
        Ok([x, y, 0])
    } else {
        let (x, y) = (h.npc_location(n)?[0], h.npc_location(n)?[1]);
        Ok([x, y, 0])
    }
}

/// The maze NPCs' `finalizeDeath(killer)`: super's, then near the class's
/// spot the class's key, by chance (the demon's always).
pub fn maze_npc_death<H: Host + ?Sized>(
    h: &mut H,
    class: Class,
    n: &H::N,
    killer: &Who<H::P, H::N>,
) -> Result<()> {
    h.super_finalize_death(n, Some(killer))?;
    let (centre, key, roll) = match class {
        Class::MazeDemon => ([2936, 9652, 0], GREEN_KEY, None),
        Class::MazeGhost => ([2926, 3253, 1], ORANGE_KEY, Some(4)),
        Class::MazeSkeleton => ([2927, 3253, 2], YELLOW_KEY, Some(5)),
        Class::MazeZombie => ([2933, 9641, 0], BLUE_KEY, Some(3)),
        _ => return Ok(()),
    };
    if within_render(h.entity_location(killer)?, centre) {
        if let Who::Player(p) = killer {
            if let Some(b) = roll {
                if h.random(0, Some(b))? != 2 {
                    return Ok(());
                }
            }
            let at = h.npc_location(n)?;
            h.ground_create_at(Some(p), key, 1, at)?;
        }
    }
    Ok(())
}

/// ZombieRatNPC's `finalizeDeath(killer)`.
pub fn zombie_rat_death<H: Host + ?Sized>(
    h: &mut H,
    n: &H::N,
    killer: &Who<H::P, H::N>,
) -> Result<()> {
    h.super_finalize_death(n, Some(killer))?;
    if let Who::Player(p) = killer {
        if h.random(0, Some(4))? == 2 {
            let at = h.npc_location(n)?;
            h.ground_create_at(Some(p), RED_KEY, 1, at)?;
        }
        let stage = h.api_quest_stage(p, "WITCHS_POTION")?;
        if stage > 0 && h.api_quest_stage(p, "WITCHS_POTION")? < 100 {
            let at = h.npc_location(n)?;
            h.ground_create_at(Some(p), RAT_TAIL, 1, at)?;
        }
        let at = h.npc_location(n)?;
        h.ground_create_at(Some(p), BONES, 1, at)?;
    }
    Ok(())
}

/// WormbrainNPC's `finalizeDeath(killer)`.
pub fn wormbrain_death<H: Host + ?Sized>(
    h: &mut H,
    n: &H::N,
    killer: &Who<H::P, H::N>,
) -> Result<()> {
    h.super_finalize_death(n, Some(killer))?;
    if let Who::Player(p) = killer {
        if h.quest_stage(p)? == 20
            && !has(h, p, WORMBRAIN_PIECE)?
            && !h.contains_item(p, Container::Bank, WORMBRAIN_PIECE, 1)?
        {
            let at = h.npc_location(n)?;
            h.ground_create_at(Some(p), WORMBRAIN_PIECE, 1, at)?;
            h.message(p, "Wormbrain drops a map piece on the floor.")?;
        }
    }
    Ok(())
}

/// WormbrainNPC's `isAttackable(entity, style, message)`.
pub fn wormbrain_attackable<H: Host + ?Sized>(
    h: &mut H,
    n: &H::N,
    entity: &Who<H::P, H::N>,
    style: Option<Style>,
    message: bool,
) -> Result<bool> {
    if let Who::Player(p) = entity {
        if h.quest_stage(p)? != 20 {
            if message {
                h.message(
                    p,
                    "The goblin is already in prison. You have no reason to attack him.",
                )?;
            }
            return Ok(false);
        }
    }
    h.super_attackable(n, entity, style, message)
}

/// MeldarMadNPC's `init()`.
pub fn melzar_init<H: Host + ?Sized>(h: &mut H, n: &H::N) -> Result<()> {
    h.super_init(n)?;
    h.set_level(n, MAGIC, 40)?;
    h.set_level(n, ATTACK, 30)?;
    h.set_level(n, STRENGTH, 35)?;
    h.set_level(n, DEFENCE, 10)
}

/// MeldarMadNPC's `handleTickActions()`.
pub fn melzar_tick<H: Host + ?Sized>(h: &mut H, n: &H::N) -> Result<()> {
    h.super_tick_actions(n)?;
    if !h.is_dead(n)? && h.is_attacking(n)? && h.random(0, Some(4))? == 1 {
        let i = h.random(MELZAR_MESSAGES.len() as i32, None)?;
        let text = usize::try_from(i)
            .ok()
            .and_then(|i| MELZAR_MESSAGES.get(i))
            .ok_or(Error::Index)?;
        h.send_chat(n, text)?;
    }
    Ok(())
}

/// MeldarMadNPC's `finalizeDeath(killer)`: the purple key for the killer
/// (a cast of the killer to Player).
pub fn melzar_death<H: Host + ?Sized>(h: &mut H, n: &H::N, killer: &Who<H::P, H::N>) -> Result<()> {
    h.super_finalize_death(n, Some(killer))?;
    let at = h.npc_location(n)?;
    match killer {
        Who::Player(p) => h.ground_create_at(Some(p), PURPLE_KEY, 1, at),
        Who::Npc(_) => Err(Error::Cast),
    }
}

/// ElvargNPC's `commenceDeath(killer)` (no super call).
pub fn elvarg_commence_death<H: Host + ?Sized>(h: &mut H, n: &H::N, killer: &H::P) -> Result<()> {
    let from = h.npc_location(n)?;
    let to = h.location(killer)?;
    let direction = Direction::logical(from, to);
    h.submit(
        killer,
        Pulse::new(
            1,
            PulseKind::ElvargFace {
                npc: n.clone(),
                direction,
            },
        ),
    )?;
    h.set_direction(n, direction)
}

/// ElvargNPC's `getRotation()`.
pub fn elvarg_rotation<H: Host + ?Sized>(h: &mut H, n: &H::N) -> Result<i32> {
    Ok(match h.direction(n)? {
        Direction::East => 3,
        Direction::North => 2,
        Direction::West => 1,
        _ => 0,
    })
}

/// ElvargNPC's `finalizeDeath(killer)`: the head scenery (25202) where she
/// lay, the killer faces it and is locked, and the pulse that cuts the head.
pub fn elvarg_death<H: Host + ?Sized>(h: &mut H, n: &H::N, killer: &H::P) -> Result<()> {
    h.super_finalize_death(n, Some(&Who::Player(killer.clone())))?;
    let at = h.npc_location(n)?;
    let rotation = elvarg_rotation(h, n)?;
    let object = Scenery {
        id: 25202,
        at,
        rotation,
    };
    h.scenery_add(&object)?;
    let centre = h.scenery_centre(&object)?;
    h.face_location(&Who::Player(killer.clone()), centre)?;
    h.lock(&Who::Player(killer.clone()), None)?;
    h.submit(
        killer,
        Pulse::new(1, PulseKind::ElvargHead { object, counter: 0 }),
    )
}

/// ElvargNPC's `isAttackable(entity, style, message)`.
pub fn elvarg_attackable<H: Host + ?Sized>(
    h: &mut H,
    n: &H::N,
    entity: &Who<H::P, H::N>,
    style: Option<Style>,
    message: bool,
) -> Result<bool> {
    let Who::Player(p) = entity else {
        return h.super_attackable(n, entity, style, message);
    };
    if h.quest_stage(p)? == 40 && has(h, p, ELVARG_HEAD)? {
        if message {
            h.message(p, SLAIN[0])?;
            h.message(p, SLAIN[1])?;
        }
        return Ok(false);
    }
    if h.quest_stage(p)? > 40 {
        if message {
            h.message(p, "You have already slain Elvarg.")?;
        }
        return Ok(false);
    }
    h.super_attackable(n, entity, style, message)
}

/// ElvargNPC's `getDragonfireProtection(fire)`.
pub const ELVARG_DRAGONFIRE_PROTECTION: i32 = 0x2 | 0x4 | 0x8;
