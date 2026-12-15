//! The Mage Training Arena (`content/minigame/mta`): the entrance and
//! option plugin (`MageTrainingArenaPlugin`), the four room types
//! (`MTAType`), their zone base (`MTAZone`), the rewards shop (`MTAShop`
//! with its ComponentPlugin) and the four rooms (`impl/AlchemistZone`,
//! `impl/EnchantingZone`, `impl/GraveyardZone`, `impl/TelekineticZone`:
//! submodules).
//!
//! Differential corpus: `fixtures/mta` (oracle/mta), replayed by
//! `tests/mta.rs` over these functions with the oracle's declared state.
//! Every outside call is a [`Host`] method, named after the original call
//! it stands for; the statics (the shop's stock and viewers, each room's
//! `PLAYERS`, pulse flags, guardian and bonus state, the alchemy costs)
//! are the host's ([`Statics`]).
pub mod alchemist;
pub mod enchanting;
pub mod graveyard;
pub mod listeners;
pub mod shop;
pub mod telekinetic;

pub use shop::{SHOP_ITEMS, SHOP_PRICES};

/// The scanned class, the shop's and the options' class names.
pub const PLUGIN_CLASS: &str = "content.minigame.mta.MageTrainingArenaPlugin";
pub const SHOP_CLASS: &str = "content.minigame.mta.MTAShop";
pub const LISTENERS_CLASS: &str = "content.minigame.mta.MTAListeners";

/// `MageTrainingArenaPlugin.PROGRESS_HAT`.
pub const PROGRESS_HAT: i32 = 6885;
/// The entrance doorway, the rewards guardian, the maze guardian.
pub const ENTRANCE: i32 = 10721;
pub const REWARDS_GUARDIAN: i32 = 3103;
pub const MAZE_GUARDIAN: i32 = 3102;
/// The hat's dialogue key (ProgressHatDialogue's `getIds`).
pub const HAT_DIALOGUE: i32 = 3096;
/// Every room's exit portal (MTAZone.interact).
pub const EXIT_PORTAL: i32 = 10782;
/// The arena's entrance hall: the rooms' spawn and logout location.
pub const HALL: Loc = [3363, 3302, 0];
/// `ServerConstants.HOME_LOCATION` (Lumbridge).
pub const HOME: Loc = [3222, 3218, 0];
/// `Skills.MAGIC`.
pub const MAGIC: i32 = 6;

pub type Loc = [i32; 3];

#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    /// A NullPointerException.
    Null,
    /// Another exception the original throws (its class name).
    Throw(String),
    /// A failure of the binding, not of the original.
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

/// A player container the arena reads or changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cont {
    Inventory,
    Equipment,
    /// `getBank()`: the active bank.
    Bank,
}
impl Cont {
    pub fn name(self) -> &'static str {
        match self {
            Cont::Inventory => "inventory",
            Cont::Equipment => "equipment",
            Cont::Bank => "bank",
        }
    }
}

/// An argument of `DialogueInterpreter.open(id, args...)`.
#[derive(Clone, Debug, PartialEq)]
pub enum DArg {
    /// The plugin object itself (`this`).
    Plugin,
    Bool(bool),
    /// The node of the option (its id).
    Node(i32),
}

/// `MTAType`, in ordinal order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Type {
    Telekinetic,
    Alchemists,
    Enchanters,
    Graveyard,
}

impl Type {
    pub const ALL: [Type; 4] = [
        Type::Telekinetic,
        Type::Alchemists,
        Type::Enchanters,
        Type::Graveyard,
    ];
    pub fn ordinal(self) -> i32 {
        self as i32
    }
    /// The portal's object id.
    pub fn object(self) -> i32 {
        match self {
            Type::Telekinetic => 10778,
            Type::Alchemists => 10780,
            Type::Enchanters => 10779,
            Type::Graveyard => 10781,
        }
    }
    /// The overlay component.
    pub fn overlay(self) -> i32 {
        match self {
            Type::Telekinetic => 198,
            Type::Alchemists => 194,
            Type::Enchanters => 195,
            Type::Graveyard => 196,
        }
    }
    /// The start location (none for the theatre, which builds its own).
    pub fn start(self) -> Option<Loc> {
        match self {
            Type::Telekinetic => None,
            Type::Alchemists => Some([3366, 9623, 2]),
            Type::Enchanters => Some([3363, 9649, 0]),
            Type::Graveyard => Some([3363, 9639, 1]),
        }
    }
    /// The end location (`exit`'s teleport).
    pub fn end(self) -> Loc {
        match self {
            Type::Telekinetic => [3363, 3316, 0],
            Type::Alchemists => [3363, 3320, 0],
            Type::Enchanters => [3361, 3318, 0],
            Type::Graveyard => [3365, 3318, 0],
        }
    }
    /// The zone's name.
    pub fn zone_name(self) -> &'static str {
        match self {
            Type::Telekinetic => telekinetic::NAME,
            Type::Alchemists => alchemist::NAME,
            Type::Enchanters => enchanting::NAME,
            Type::Graveyard => graveyard::NAME,
        }
    }
    /// `forId(id)`.
    pub fn for_id(id: i32) -> Option<Type> {
        Self::ALL.into_iter().find(|t| t.object() == id)
    }
    /// The type's room, as a [`Room`].
    pub fn room(self) -> Room {
        match self {
            Type::Telekinetic => Room::Telekinetic,
            Type::Alchemists => Room::Alchemist,
            Type::Enchanters => Room::Enchanting,
            Type::Graveyard => Room::Graveyard,
        }
    }
}

/// A zone object of the arena: the three singletons and the theatre (the
/// static `TELEKINETIC` zone and every player's own share its behaviour).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Room {
    Telekinetic,
    Alchemist,
    Enchanting,
    Graveyard,
}
impl Room {
    /// The zone's items, cleaned on leave.
    pub fn items(self) -> &'static [i32] {
        match self {
            Room::Telekinetic => &[],
            Room::Alchemist => &alchemist::ITEMS,
            Room::Enchanting => &enchanting::ITEMS,
            Room::Graveyard => &graveyard::ITEMS,
        }
    }
    /// `MTAType.forZone(this)`: the type whose zone is this object, else
    /// TELEKINETIC (a player's own theatre is no type's zone).
    pub fn for_zone(self) -> Type {
        match self {
            Room::Telekinetic => Type::Telekinetic,
            Room::Alchemist => Type::Alchemists,
            Room::Enchanting => Type::Enchanters,
            Room::Graveyard => Type::Graveyard,
        }
    }
    pub fn name(self) -> &'static str {
        self.for_zone().zone_name()
    }
}

/// The original's statics the arena keeps between calls (the host owns
/// them; the replay starts each case from a fresh class load).
#[derive(Clone, Debug)]
pub struct Statics<P, N> {
    /// `MTAShop`'s container (one amount a slot) and `viewers`.
    pub stock: [i32; 24],
    pub viewers: Vec<P>,
    /// Each zone object's `type` field (set on the first `enter`).
    pub types: [Option<Type>; 4],
    pub alchemist: alchemist::Statics<P, N>,
    pub enchanting: enchanting::Statics<P, N>,
    pub graveyard: graveyard::Statics<P>,
}
impl<P, N> Default for Statics<P, N> {
    fn default() -> Self {
        Self {
            stock: [100; 24],
            viewers: Vec::new(),
            types: [None; 4],
            alchemist: Default::default(),
            enchanting: Default::default(),
            graveyard: Default::default(),
        }
    }
}
impl<P, N> Statics<P, N> {
    /// The zone object's `type` field.
    pub fn zone_type(&mut self, room: Room) -> &mut Option<Type> {
        &mut self.types[room as usize]
    }
}

/// The calls the arena makes outside itself.
pub trait Host {
    /// A player, an NPC, a scenery object and a ground item.
    type P: Clone + PartialEq + std::fmt::Debug;
    type N: Clone + PartialEq + std::fmt::Debug;
    type S: Clone + std::fmt::Debug;
    type G: Clone + PartialEq + std::fmt::Debug;

    fn statics(&mut self) -> &mut Statics<Self::P, Self::N>;

    // ActivityData ("isStartedMta", "getPizazzPoints", "incrementPizazz",
    // "decrementPizazz", "isBonesToPeaches", "setBonesToPeaches",
    // "getSolvedMazes", "setSolvedMazes").
    fn started_mta(&mut self, p: &Self::P) -> Result<bool>;
    fn pizazz(&mut self, p: &Self::P, index: i32) -> Result<i32>;
    fn increment_pizazz(&mut self, p: &Self::P, index: i32, amount: i32) -> Result<()>;
    fn decrement_pizazz(&mut self, p: &Self::P, index: i32, amount: i32) -> Result<()>;
    fn bones_to_peaches(&mut self, p: &Self::P) -> Result<bool>;
    fn set_bones_to_peaches(&mut self, p: &Self::P, value: bool) -> Result<()>;
    fn solved_mazes(&mut self, p: &Self::P) -> Result<i32>;
    fn set_solved_mazes(&mut self, p: &Self::P, value: i32) -> Result<()>;

    /// `skills.hasLevel(skill, level)` ("hasLevel").
    fn has_level(&mut self, p: &Self::P, skill: i32, level: i32) -> Result<bool>;
    /// `skills.addExperience(skill, amount, playerMod)` ("addExperience").
    fn add_experience(&mut self, p: &Self::P, skill: i32, amount: f64, modded: bool) -> Result<()>;

    /// `dialogueInterpreter.sendDialogue(lines...)` ("sendDialogue").
    fn send_dialogue(&mut self, p: &Self::P, lines: &[&str]) -> Result<()>;
    /// `dialogueInterpreter.open(id, args...)` ("openDialogue").
    fn open_dialogue(&mut self, p: &Self::P, id: i32, args: &[DArg]) -> Result<()>;
    /// `dialogueInterpreter.getDialogue() != null` ("hasDialogue").
    fn has_dialogue(&mut self, p: &Self::P) -> Result<bool>;
    /// `dialogueInterpreter.addAction(action)` with TelekineticZone.win's
    /// five-maze message ("addAction").
    fn add_win_action(&mut self, p: &Self::P) -> Result<()>;
    /// `sendMessage(text)` / `getPacketDispatch().sendMessage(text)`
    /// ("message").
    fn message(&mut self, p: &Self::P, text: &str) -> Result<()>;
    /// `interfaceManager.openOverlay(new Component(id))`, `closeOverlay()`.
    fn open_overlay(&mut self, p: &Self::P, id: i32) -> Result<()>;
    fn close_overlay(&mut self, p: &Self::P) -> Result<()>;
    /// `interfaceManager.open(component)` of the shop (197, its close
    /// event removes the viewer) ("openInterface").
    fn open_shop_interface(&mut self, p: &Self::P) -> Result<()>;
    /// `packetDispatch.sendString(text, iface, child)` ("sendString").
    fn send_string(&mut self, p: &Self::P, text: &str, iface: i32, child: i32) -> Result<()>;
    /// `packetDispatch.sendInterfaceConfig(iface, child, hidden)`.
    fn send_interface_config(
        &mut self,
        p: &Self::P,
        iface: i32,
        child: i32,
        hidden: bool,
    ) -> Result<()>;
    /// `InterfaceContainer.generateItems(p, items, {"Buy", "Value"}, 197,
    /// 16, 4, 7)` ("generateItems"; the items as (id, amount)).
    fn generate_shop_items(&mut self, p: &Self::P, items: &[(i32, i32)]) -> Result<()>;
    /// `player.isActive()`.
    fn is_active(&mut self, p: &Self::P) -> Result<bool>;

    /// `container.containsItem(new Item(id, amount))` ("containsItem").
    fn contains_item(&mut self, p: &Self::P, c: Cont, id: i32, amount: i32) -> Result<bool>;
    /// `container.contains(id, amount)` ("contains").
    fn contains(&mut self, p: &Self::P, c: Cont, id: i32, amount: i32) -> Result<bool>;
    /// `container.getAmount(id)` ("getAmount").
    fn amount(&mut self, p: &Self::P, c: Cont, id: i32) -> Result<i32>;
    /// `container.remove(new Item(id, amount))` ("remove").
    fn remove(&mut self, p: &Self::P, c: Cont, id: i32, amount: i32) -> Result<bool>;
    /// `container.add(new Item(id, amount))` ("add").
    fn add(&mut self, p: &Self::P, c: Cont, id: i32, amount: i32) -> Result<bool>;
    /// `inventory.add(item, player)`: dropped when it does not fit
    /// ("addOrDrop").
    fn add_or_drop(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<()>;
    /// `container.hasSpaceFor(new Item(id, amount))` ("hasSpaceFor").
    fn has_space_for(&mut self, p: &Self::P, c: Cont, id: i32, amount: i32) -> Result<bool>;
    /// `inventory.freeSlots()` ("freeSlots").
    fn free_slots(&mut self, p: &Self::P) -> Result<i32>;
    /// `player.hasItem(new Item(id, 1))` ("hasItem").
    fn has_item(&mut self, p: &Self::P, id: i32) -> Result<bool>;
    /// ContentAPI `hasAnItem(player, id)`: the container holding it
    /// (inventory, equipment, the active bank), or none ("hasAnItem").
    fn has_an_item(&mut self, p: &Self::P, id: i32) -> Result<Option<Cont>>;
    /// `ItemDefinition.forId(id).getName()` (Item.getName).
    fn item_name(&mut self, id: i32) -> Result<String>;

    /// `player.getLocation()`.
    fn location(&mut self, p: &Self::P) -> Result<Loc>;
    /// `entity.teleport(location)` ("teleport").
    fn teleport(&mut self, p: &Self::P, to: Loc) -> Result<()>;
    /// `player.setLocation(location)` ("setLocation").
    fn set_location(&mut self, p: &Self::P, to: Loc) -> Result<()>;
    /// `properties.setSpawnLocation(location)` ("setSpawnLocation").
    fn set_spawn(&mut self, p: &Self::P, to: Loc) -> Result<()>;
    /// `AgilityHandler.walk(player, -1, start, end, new Animation(anim),
    /// 0.0, null)` ("agilityWalk").
    fn agility_walk(&mut self, p: &Self::P, start: Loc, end: Loc, anim: i32) -> Result<()>;
    /// `player.lock(ticks)` ("lock"); `lock()` is `lock(MAX_VALUE)`, which a
    /// host answers with the indefinite lock (`Lock.lock()`), not a duration.
    fn lock(&mut self, p: &Self::P, ticks: i32) -> Result<()>;
    /// `player.unlock()` ("unlock").
    fn unlock(&mut self, p: &Self::P) -> Result<()>;
    /// `player.animate(Animation.create(id))` ("animate").
    fn animate(&mut self, p: &Self::P, id: i32) -> Result<()>;
    /// `getImpactHandler().manualHit(player, hit, NORMAL)` ("manualHit").
    fn manual_hit(&mut self, p: &Self::P, hit: i32) -> Result<()>;
    /// `packetDispatch.sendPositionedGraphics(Graphics.create(id), at)`.
    fn positioned_graphics(&mut self, p: &Self::P, id: i32, at: Loc) -> Result<()>;

    /// `getAttribute(key, 0)` of an Integer attribute ("getAttribute").
    fn attr_int(&mut self, p: &Self::P, key: &str, default: i32) -> Result<i32>;
    /// `getAttribute(key, false)` of a Boolean attribute.
    fn attr_bool(&mut self, p: &Self::P, key: &str, default: bool) -> Result<bool>;
    /// `setAttribute(key, value)` of an Integer / Boolean.
    fn set_attr_int(&mut self, p: &Self::P, key: &str, value: i32) -> Result<()>;
    fn set_attr_bool(&mut self, p: &Self::P, key: &str, value: bool) -> Result<()>;
    /// `removeAttribute(key)` ("removeAttribute").
    fn remove_attr(&mut self, p: &Self::P, key: &str) -> Result<()>;

    /// `getAttribute("alchemist-session", null) != null` ("getAttribute"),
    /// and `setAttribute("alchemist-session", new AlchemistSession(p))`
    /// ("setAttribute").
    fn alch_session(&mut self, p: &Self::P) -> Result<bool>;
    fn set_alch_session(&mut self, p: &Self::P, indexer: i32) -> Result<()>;

    /// `RandomFunction.random(bound)` / `getRandomElement` (one
    /// `RANDOM.nextInt(bound)`, 0 for a bound below 1) ("random").
    fn random(&mut self, bound: i32) -> Result<i32>;
    /// `Collections.shuffle(list)`'s draws: `nextInt(bound)` of its
    /// private generator ("shuffle").
    fn shuffle_draw(&mut self, bound: i32) -> Result<i32>;
    /// `GameWorld.getSettings().isDevMode()`.
    fn dev_mode(&mut self) -> Result<bool>;

    /// `npc.sendChat(text)` ("npcChat").
    fn npc_chat(&mut self, n: &Self::N, text: &str) -> Result<()>;
    /// `RegionManager.getNpc(location, id, distance)` ("getNpc").
    fn find_npc(&mut self, at: Loc, id: i32, distance: i32) -> Result<Option<Self::N>>;
    /// `NPC.create(id, location)`, then (the theatre's guardian)
    /// `setWalks(true)`, then `init()` ("npcCreate").
    fn spawn_npc(&mut self, id: i32, at: Loc, walks: bool) -> Result<Self::N>;
    /// `npc.clear()` ("npcClear").
    fn clear_npc(&mut self, n: &Self::N) -> Result<()>;

    /// The scenery's id, location, and its "life" attribute
    /// (`getAttributes().getAttribute("life", 4)`, "sceneryLife").
    fn scenery_id(&mut self, s: &Self::S) -> Result<i32>;
    fn scenery_life(&mut self, s: &Self::S, default: i32) -> Result<i32>;
    fn set_scenery_life(&mut self, s: &Self::S, life: i32) -> Result<()>;
    /// `SceneryBuilder.replace(object, object.transform(id), ticks)` (-1:
    /// the two-argument replace) ("replace").
    fn replace_scenery(&mut self, s: &Self::S, to: i32, ticks: i32) -> Result<()>;

    /// The pulses' world calls: `isRunning()`, `restart()` + `start()` +
    /// `GameWorld.getPulser().submit(pulse)` ("pulseStart"), `stop()`.
    fn pulse_running(&mut self, pulse: WorldPulse) -> Result<bool>;
    fn pulse_start(&mut self, pulse: WorldPulse) -> Result<()>;
    fn pulse_stop(&mut self, pulse: WorldPulse) -> Result<()>;
    /// `setDelay(delay)` of a running pulse ("pulseDelay").
    fn pulse_delay(&mut self, pulse: WorldPulse, delay: i32) -> Result<()>;
    /// `GameWorld.getPulser().submit(new Pulse(1, player) {...})`: the
    /// shop's point update ("submitPoints").
    fn submit_points_pulse(&mut self, p: &Self::P) -> Result<()>;
    /// `register(new ZoneBorders(...))` of a room ("registerBorders").
    fn register_borders(&mut self, room: Room, borders: [i32; 5], zero_check: bool) -> Result<()>;

    /// The enchanting chamber's ground items.
    fn ground_create(&mut self, g: &Self::G) -> Result<()>;
    fn ground_destroy(&mut self, g: &Self::G) -> Result<()>;
    /// A private dragonstone (6903) for the player at a location: its
    /// respawning ground item ("groundNew").
    fn ground_dragonstone(&mut self, p: &Self::P, at: Loc) -> Result<Self::G>;
    /// `item.setDropper(player)` ("setDropper").
    fn ground_set_dropper(&mut self, g: &Self::G, p: &Self::P) -> Result<()>;
    /// `DSPAWNS`, by player name.
    fn spawns(&mut self, p: &Self::P) -> Result<&mut Option<Vec<Self::G>>>;

    /// The theatre: the player's `"tele-zone"` attribute and the zone's
    /// world calls (telekinetic.rs).
    fn theatre(&mut self, p: &Self::P) -> Result<Option<telekinetic::Theatre<Self::G, Self::N>>>;
    fn set_theatre(
        &mut self,
        p: &Self::P,
        zone: Option<telekinetic::Theatre<Self::G, Self::N>>,
    ) -> Result<()>;
    /// `DynamicRegion.create(13463)`, the zone's `setUid` and
    /// `registerRegion`: the new region's south-west corner.
    fn theatre_region(&mut self, owner: Option<&Self::P>) -> Result<Loc>;
    /// The statue ground item (6888, private to the player) at a location
    /// ("statueNew"), its location and whether it was removed.
    fn statue_new(&mut self, p: &Self::P, at: Loc) -> Result<Self::G>;
    fn ground_location(&mut self, g: &Self::G) -> Result<Loc>;
    /// `Pathfinder.find(from, to)`: successful, moveNear, the points' count
    /// ("find").
    fn find_path(&mut self, from: Loc, to: Loc) -> Result<(bool, bool, i32)>;
    /// The statue mover's `Pulse(1, player)` ("submitMover").
    fn submit_mover(&mut self, p: &Self::P, dir: telekinetic::Dir) -> Result<()>;
    /// `PacketRepository.send(CameraViewPacket, new CameraContext(player,
    /// type, x, y, height, speed, zoom))` ("camera").
    /// The arguments: x, y, height, speed, zoom speed.
    fn camera(&mut self, p: &Self::P, kind: Camera, args: [i32; 5]) -> Result<()>;
}

/// The arena's world pulses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorldPulse {
    Alchemist,
    Enchanting,
    Graveyard,
}
impl WorldPulse {
    pub fn name(self) -> &'static str {
        match self {
            WorldPulse::Alchemist => "alchemist",
            WorldPulse::Enchanting => "enchanting",
            WorldPulse::Graveyard => "graveyard",
        }
    }
}

/// `CameraContext.CameraType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Camera {
    Position,
    Rotation,
    Reset,
}
impl Camera {
    pub fn name(self) -> &'static str {
        match self {
            Camera::Position => "POSITION",
            Camera::Rotation => "ROTATION",
            Camera::Reset => "RESET",
        }
    }
}

/// The node of an option, as the plugin reads it.
#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    pub id: i32,
    pub location: Loc,
    /// `node instanceof GroundItem`.
    pub ground: bool,
}

/// The option handler lines `newInstance` puts, in order (`ZoneBuilder`'s
/// configures and `ClassScanner.definePlugins` sit between the
/// enter lines and the statue's, as [`new_instance_order`] lists).
pub const ITEM_KEYS: [(i32, &str); 4] = [
    (PROGRESS_HAT, "option:destroy"),
    (PROGRESS_HAT, "option:talk-to"),
    (telekinetic::STATUE, "option:observe"),
    (telekinetic::STATUE, "option:reset"),
];
pub const SCENERY_KEYS: [(i32, &str); 5] = [
    (ENTRANCE, "option:enter"),
    (10778, "option:enter"),
    (10780, "option:enter"),
    (10779, "option:enter"),
    (10781, "option:enter"),
];
pub const NPC_KEYS: [(i32, &str); 2] = [
    (REWARDS_GUARDIAN, "option:trade-with"),
    (MAZE_GUARDIAN, "option:talk-to"),
];
/// The classes `newInstance` defines, in order.
pub const DEFINED: [&str; 11] = [
    "content.minigame.mta.CharmedWarriorDialogue",
    "content.minigame.mta.EntranceGuardianDialogue",
    "content.minigame.mta.RewardsGuardianDialogue",
    "content.minigame.mta.ProgressHatDialogue",
    "content.minigame.mta.EnchantmentGuardianDialogue",
    "content.minigame.mta.EnchantSpell",
    "content.minigame.mta.GraveyardGuardianDialogue",
    "content.minigame.mta.AlchemyGuardianDialogue",
    "content.minigame.mta.TelekineticGrabSpell",
    "content.minigame.mta.TelekineticGuardianDialogue",
    "content.minigame.mta.MazeGuardianDialogue",
];

/// One step of `newInstance`, in the original's order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Install {
    Item(i32, &'static str),
    Scenery(i32, &'static str),
    Npc(i32, &'static str),
    /// `ZoneBuilder.configure(type.getZone())`.
    Configure(Type),
    Define(&'static str),
}

/// `newInstance`'s registrations, in order.
pub fn new_instance_order() -> Vec<Install> {
    let mut out = vec![
        Install::Item(PROGRESS_HAT, "option:destroy"),
        Install::Item(PROGRESS_HAT, "option:talk-to"),
        Install::Scenery(ENTRANCE, "option:enter"),
        Install::Npc(REWARDS_GUARDIAN, "option:trade-with"),
    ];
    for t in Type::ALL {
        out.push(Install::Configure(t));
        out.push(Install::Scenery(t.object(), "option:enter"));
    }
    out.push(Install::Item(telekinetic::STATUE, "option:observe"));
    out.push(Install::Item(telekinetic::STATUE, "option:reset"));
    out.push(Install::Npc(MAZE_GUARDIAN, "option:talk-to"));
    out.extend(DEFINED.iter().map(|c| Install::Define(c)));
    out
}

/// `ZoneBuilder.configure(zone)`: the zone's `configure()` (the room's
/// borders, its pulse stopped; the static theatre builds its region).
pub fn configure<H: Host>(h: &mut H, t: Type) -> Result<()> {
    match t {
        Type::Telekinetic => telekinetic::configure_static(h),
        Type::Alchemists => alchemist::configure(h),
        Type::Enchanters => enchanting::configure(h),
        Type::Graveyard => graveyard::configure(h),
    }
}

/// `MageTrainingArenaPlugin.handle(player, node, option)`: always true.
pub fn handle<H: Host>(h: &mut H, p: &H::P, node: &Node, option: &str) -> Result<bool> {
    match node.id {
        ENTRANCE => {
            if !h.has_level(p, MAGIC, 7)? {
                h.send_dialogue(
                    p,
                    &["You need a Magic level of at least 7 to enter the guild."],
                )?;
            } else {
                let here = h.location(p)?;
                let d = direction(here, node.location);
                let end = transform(here, d, 2);
                h.agility_walk(p, here, end, 1426)?;
            }
        }
        REWARDS_GUARDIAN => {
            if !h.started_mta(p)? {
                h.open_dialogue(
                    p,
                    REWARDS_GUARDIAN,
                    &[DArg::Plugin, DArg::Bool(true), DArg::Bool(true)],
                )?;
            } else {
                shop::open(h, p)?;
            }
        }
        PROGRESS_HAT => {
            let args = if option == "destroy" {
                vec![DArg::Node(node.id), DArg::Bool(true), DArg::Bool(true)]
            } else {
                vec![]
            };
            h.open_dialogue(p, HAT_DIALOGUE, &args)?;
        }
        MAZE_GUARDIAN => {
            h.open_dialogue(p, node.id, &[DArg::Node(node.id)])?;
        }
        _ => {}
    }
    match option {
        "enter" => {
            if let Some(t) = Type::for_id(node.id) {
                enter_type(h, p, t)?;
            }
        }
        "reset" | "observe" => {
            let mut zone = telekinetic::get_zone(h, p)?;
            if option == "reset" {
                telekinetic::reset(h, p, &mut zone)?;
            } else {
                telekinetic::observe(h, p, &mut zone)?;
            }
            h.set_theatre(p, Some(zone))?;
        }
        _ => {}
    }
    Ok(true)
}

/// `isWalk(player, node)`: false only for the statue ground item.
pub fn is_walk(node: &Node) -> bool {
    !(node.ground && node.id == telekinetic::STATUE)
}

/// `getDestination(player, node)`: a tile beyond the maze guardian, else
/// none.
pub fn destination(player: Loc, node: &Node) -> Option<Loc> {
    (node.id == MAZE_GUARDIAN).then(|| {
        let d = direction(player, node.location);
        transform(node.location, d, -1)
    })
}

/// `Direction.getDirection(from, to)`.
pub fn direction(from: Loc, to: Loc) -> crate::world::force_movement::Direction {
    crate::world::force_movement::Direction::get(
        to[0].wrapping_sub(from[0]),
        to[1].wrapping_sub(from[1]),
    )
}

/// `location.transform(direction, steps)`.
pub fn transform(at: Loc, d: crate::world::force_movement::Direction, steps: i32) -> Loc {
    let (sx, sy) = crate::world::agility_pyramid::steps(d);
    [
        at[0].wrapping_add(sx.wrapping_mul(steps)),
        at[1].wrapping_add(sy.wrapping_mul(steps)),
        at[2],
    ]
}

/// `MTAType.enter(player)`.
pub fn enter_type<H: Host>(h: &mut H, p: &H::P, t: Type) -> Result<()> {
    if !h.started_mta(p)?
        || (!h.contains_item(p, Cont::Inventory, PROGRESS_HAT, 1)?
            && !h.contains_item(p, Cont::Equipment, PROGRESS_HAT, 1)?)
    {
        h.send_dialogue(
            p,
            &[
                "You need a Pizazz Progress Hat in order to enter. Talk to the",
                "Entrance Guardian if you don't have one.",
            ],
        )?;
        return Ok(());
    }
    if !has_requirement(h, p, t)? {
        return Ok(());
    }
    if let Some(start) = t.start() {
        h.teleport(p, start)?;
    } else {
        telekinetic::start(h, p)?;
    }
    h.message(p, &format!("You've entered the {}.", t.zone_name()))
}

/// Each type's `hasRequirement(player)`.
fn has_requirement<H: Host>(h: &mut H, p: &H::P, t: Type) -> Result<bool> {
    match t {
        Type::Telekinetic => {
            if !h.has_level(p, MAGIC, 33)? {
                h.send_dialogue(
                    p,
                    &[
                        "You need to be able to cast the Telekinetic Grab spell in order to",
                        "enter.",
                    ],
                )?;
                return Ok(false);
            }
        }
        Type::Alchemists => {
            if !h.has_level(p, MAGIC, 21)? {
                h.send_dialogue(
                    p,
                    &[
                        "You need to be able to cast the Telekinetic Grab spell in order to",
                        "enter.",
                    ],
                )?;
                return Ok(false);
            }
            if h.contains(p, Cont::Inventory, 995, 1)? {
                h.send_dialogue(
                    p,
                    &["You cannot take money into the Alchemists' Playground."],
                )?;
                return Ok(false);
            }
        }
        Type::Enchanters => {
            if !h.has_level(p, MAGIC, 7)? {
                h.send_dialogue(
                    p,
                    &[
                        "You need to be able to cast the Lvl-1 Enchant spell in order to",
                        "enter.",
                    ],
                )?;
                return Ok(false);
            }
        }
        Type::Graveyard => {
            if !h.has_level(p, MAGIC, 15)? {
                h.send_dialogue(
                    p,
                    &[
                        "You need to be able to cast the Bones to Bananas spell in order to",
                        "enter.",
                    ],
                )?;
                return Ok(false);
            }
            if h.contains(p, Cont::Inventory, 1963, 1)?
                || h.contains(p, Cont::Inventory, 6883, 1)?
            {
                h.send_dialogue(p, &["You can't take bananas or peaches into the arena."])?;
                return Ok(false);
            }
        }
    }
    Ok(true)
}

/// `MTAType.exit(player)` (ALCHEMISTS' override first pays the reward).
pub fn exit_type<H: Host>(h: &mut H, p: &H::P, t: Type) -> Result<()> {
    if t == Type::Alchemists {
        let earn = h.attr_int(p, "alch-earn", 0)?;
        if earn != 0 {
            if h.has_space_for(p, Cont::Bank, 995, earn)? {
                h.add(p, Cont::Bank, 995, earn)?;
            }
            h.send_dialogue(
                p,
                &[&format!(
                    "You've been awarded {earn} coins straight into your bank as a reward!"
                )],
            )?;
        }
    }
    h.teleport(p, t.end())
}

// ------------------------------------------------------------------ MTAZone

/// `MTAZone.enter(entity)` for a player (the subclasses' own enter runs
/// first, then calls this); true.
pub fn zone_enter<H: Host>(h: &mut H, p: &H::P, room: Room) -> Result<bool> {
    let t = {
        let slot = h.statics().zone_type(room);
        if slot.is_none() {
            *slot = Some(room.for_zone());
        }
        *slot
    };
    if let Some(t) = t {
        h.open_overlay(p, t.overlay())?;
        update(h, p, room)?;
    }
    h.set_spawn(p, HALL)?;
    Ok(true)
}

/// `MTAZone.canRequest(type, player, target)`: false.
pub fn can_request<H: Host>(h: &mut H, p: &H::P) -> Result<bool> {
    h.send_dialogue(p, &["You can't do that right now."])?;
    Ok(false)
}

/// `MTAZone.interact(e, target, option)` for a player: the exit portal
/// takes the option.
pub fn zone_interact<H: Host>(h: &mut H, p: &H::P, room: Room, target: i32) -> Result<bool> {
    if target == EXIT_PORTAL {
        let t = (*h.statics().zone_type(room)).ok_or(Error::Null)?;
        exit_type(h, p, t)?;
        return Ok(true);
    }
    Ok(false)
}

/// `MTAZone.teleport(e, type, node)` for a player.
pub fn zone_teleport<H: Host>(h: &mut H, p: &H::P, kind: i32) -> Result<bool> {
    if kind != -1 {
        h.message(p, "You can't teleport out of the training arena!")?;
        return Ok(false);
    }
    Ok(true)
}

/// `MTAZone.leave(entity, logout)` for a player; true.
pub fn zone_leave<H: Host>(h: &mut H, p: &H::P, room: Room, logout: bool) -> Result<bool> {
    if logout {
        h.set_location(p, HALL)?;
    } else {
        h.set_spawn(p, HOME)?;
    }
    clean_items(h, p, room)?;
    h.close_overlay(p)?;
    Ok(true)
}

/// `MTAZone.cleanItems(player)`.
fn clean_items<H: Host>(h: &mut H, p: &H::P, room: Room) -> Result<()> {
    for &id in room.items() {
        for c in [Cont::Inventory, Cont::Equipment] {
            if h.contains_item(p, c, id, 1)? {
                let amount = h.amount(p, c, id)?;
                h.remove(p, c, id, amount)?;
            }
        }
    }
    Ok(())
}

/// `MTAZone.incrementPoints(player, index, amount)`.
pub fn increment_points<H: Host>(
    h: &mut H,
    p: &H::P,
    room: Room,
    index: i32,
    amount: i32,
) -> Result<()> {
    h.increment_pizazz(p, index, amount)?;
    update(h, p, room)
}

/// `update(player)`: MTAZone's (child 9, nothing while the zone has no
/// type) or the room's override.
pub fn update<H: Host>(h: &mut H, p: &H::P, room: Room) -> Result<()> {
    if room == Room::Telekinetic {
        return telekinetic::update(h, p);
    }
    let t = *h.statics().zone_type(room);
    let child = match room {
        Room::Enchanting => match t {
            None => return Ok(()),
            Some(_) => 9,
        },
        Room::Alchemist => 3,
        Room::Graveyard | Room::Telekinetic => 12,
    };
    let t = t.ok_or(Error::Null)?;
    let points = h.pizazz(p, t.ordinal())?;
    h.send_string(p, &points.to_string(), t.overlay(), child)
}
