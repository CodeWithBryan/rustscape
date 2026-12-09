//! Puro-Puro (`content.minigame.puropuro`): PuroPuroPlugin (the "puro puro"
//! MapZone on region 10307 with its minimap state, the 35 wheat sets and
//! their world pulse, `pushThrough`, and its PuroOptionHandler: the jar
//! generator, the impling scroll's "toggle-view" and Elnock's "trade"),
//! CropCircleController (the crop circle that moves every 1,500 ticks, its
//! "enter" into the maze and the maze's "leave", the login message) and
//! ImpDefenderBehavior (the imp defenders that free the implings of jars
//! carried near them).
//!
//! Differential corpus: `fixtures/hunter` (oracle/hunter, group 10). Every
//! outside call is a [`Host`] method, in the original's order. The
//! classes' static state (the wheat list and PULSE, CropCircleController's
//! companion) is [`Puro`] and [`CropCircle`], kept by the host. Elnock's
//! `openShop` (ElnockInquisitorDialogue, not ported here) and the
//! dialogues the plugin defines are host services.
use super::pitfall::skill_success_chance;
use super::{Error, Loc, Result};

pub const PLUGIN_CLASS: &str = "content.minigame.puropuro.PuroPuroPlugin";
pub const OPTION_CLASS: &str = "content.minigame.puropuro.PuroPuroPlugin$PuroOptionHandler";
pub const CROP_CLASS: &str = "content.minigame.puropuro.CropCircleController";
pub const DEFENDER_CLASS: &str = "content.minigame.puropuro.ImpDefenderBehavior";
/// The plugins `newInstance` defines, in its order.
pub const DEFINED: [&str; 4] = [
    "content.minigame.puropuro.FairyAerykaDialogue",
    "content.minigame.puropuro.WanderingImplingDialogue",
    "content.minigame.puropuro.ElnockInquisitorDialogue",
    OPTION_CLASS,
];

/// The zone's name and region.
pub const ZONE: &str = "puro puro";
pub const REGION: i32 = 10307;
/// `MinimapState` states: the maze's (2) and the normal one (0).
pub const MINIMAP_MAZE: i32 = 2;
pub const MINIMAP_NORMAL: i32 = 0;
/// The wheat that walls the maze: its id and scenery type.
pub const WHEAT: i32 = 25021;
pub const WHEAT_TYPE: i32 = 22;
/// The wheat's animations: growing back and wilting.
pub const GROW: i32 = 6596;
pub const WILT: i32 = 6599;
/// The scenery ids `interact` pushes through.
pub const PUSH_IDS: [i32; 6] = [25016, 25029, 25019, 25018, 25020, 25021];
/// `pushThrough`'s level, its force movement's arrival and animation.
pub const PUSH_LEVEL: i32 = 17;
pub const PUSH_ARRIVE: i32 = 265;
pub const PUSH_ANIMATION: i32 = 6595;
/// Hunter, Thieving (`Skills`).
pub const HUNTER: i32 = 21;
pub const THIEVING: i32 = 17;
/// The magic box and the imp boxes, which the portal refuses.
pub const MAGIC_BOX: i32 = 10025;
pub const IMP_BOX_2: i32 = 10027;
pub const IMP_BOX_1: i32 = 10028;
/// Elnock Inquisitor, the impling scroll, the jar generator and its jars.
pub const ELNOCK: i32 = 6070;
pub const SCROLL: i32 = 11273;
pub const JAR_GENERATOR: i32 = 11258;
pub const BUTTERFLY_JAR: i32 = 10012;
pub const IMPLING_JAR: i32 = 11260;
pub const GENERATE_ANIMATION: i32 = 6592;
/// The scroll's overlay.
pub const SCROLL_OVERLAY: i32 = 169;
/// The imp defender, its animations and the imp repellent.
pub const DEFENDER: i32 = 6074;
pub const DEFENDER_FACE: i32 = 6628;
pub const DEFENDER_FREE: i32 = 6629;
pub const IMP_REPELLENT: i32 = 11262;

pub const LEVEL_MESSAGE: &str = "You need a Hunting level of at least 17 to enter the maze.";
pub const IMP_BOX_LINES: [&str; 3] = [
    "Something prevents you from entering. You think the portal is",
    "offended by your imp boxes. They are not popular on imp",
    "and impling planes.",
];
pub const IN_THE_WAY: &str = "An object on the other side is in your way.";
pub const PUSH: &str = "You use your strength to push through the wheat.";
pub const PUSH_HARD: &str =
    "You use your strength to push through the wheat. It's hard work though.";
pub const ONLY_IN_MAZE: &str = "You can only use this in the Puro Puro Maze.";
pub const CROP_IMP_BOX: &str = "Something prevents you from entering. You think the portal is offended by your imp box. They are not popular on imp and impling planes.";
pub const BE_FREE: &str = "Be free!";

/// PuroPuroPlugin.configure's wheat sets: (rotation, the two tiles).
pub const WHEAT_SETS: [(i32, [Loc; 2]); 35] = [
    (0, [[2606, 4329, 0], [2606, 4328, 0]]),
    (1, [[2596, 4331, 0], [2597, 4331, 0]]),
    (0, [[2580, 4326, 0], [2580, 4325, 0]]),
    (1, [[2595, 4308, 0], [2596, 4308, 0]]),
    (0, [[2603, 4314, 0], [2603, 4313, 0]]),
    (1, [[2599, 4305, 0], [2600, 4305, 0]]),
    (0, [[2577, 4327, 0], [2577, 4328, 0]]),
    (1, [[2587, 4334, 0], [2586, 4334, 0]]),
    (0, [[2609, 4310, 0], [2609, 4309, 0]]),
    (1, [[2586, 4302, 0], [2587, 4302, 0]]),
    (0, [[2574, 4310, 0], [2574, 4311, 0]]),
    (1, [[2582, 4337, 0], [2581, 4337, 0]]),
    (0, [[2571, 4316, 0], [2571, 4315, 0]]),
    (1, [[2601, 4340, 0], [2602, 4340, 0]]),
    (0, [[2612, 4324, 0], [2612, 4323, 0]]),
    (1, [[2584, 4296, 0], [2583, 4296, 0]]),
    (0, [[2568, 4329, 0], [2568, 4330, 0]]),
    (1, [[2595, 4343, 0], [2596, 4343, 0]]),
    (0, [[2615, 4315, 0], [2615, 4314, 0]]),
    (1, [[2601, 4293, 0], [2600, 4293, 0]]),
    (0, [[2565, 4310, 0], [2565, 4311, 0]]),
    (1, [[2582, 4346, 0], [2583, 4346, 0]]),
    (0, [[2568, 4348, 0], [2568, 4347, 0]]),
    (0, [[2615, 4347, 0], [2615, 4348, 0]]),
    (0, [[2612, 4345, 0], [2612, 4344, 0]]),
    (0, [[2614, 4292, 0], [2614, 4291, 0]]),
    (0, [[2568, 4292, 0], [2568, 4291, 0]]),
    (0, [[2571, 4295, 0], [2571, 4294, 0]]),
    (0, [[2575, 4297, 0], [2575, 4298, 0]]),
    (0, [[2584, 4330, 0], [2584, 4329, 0]]),
    (0, [[2599, 4329, 0], [2599, 4330, 0]]),
    (1, [[2602, 4312, 0], [2601, 4312, 0]]),
    (1, [[2610, 4312, 0], [2611, 4312, 0]]),
    (1, [[2570, 4309, 0], [2569, 4309, 0]]),
    (0, [[2583, 4304, 0], [2583, 4303, 0]]),
];

/// CropCircleController's sites, in the original's order.
pub const CIRCLE_SITES: [(&str, Loc); 8] = [
    ("Doric's Hut", [2953, 3444, 0]),
    ("Yanille", [2583, 3104, 0]),
    ("Draynor", [3113, 3274, 0]),
    ("Rimmington", [2978, 3216, 0]),
    ("The Grand Exchange", [3141, 3461, 0]),
    ("Northern Lumbridge", [3160, 3296, 0]),
    ("Southern Varrock", [3218, 3348, 0]),
    ("Northern Ardougne", [2644, 3350, 0]),
];
/// The circle's centre ("enter"), its surrounding pieces, the maze's exit
/// ("leave", "quick-leave"), the maze's arrival and the default exit.
pub const CIRCLE_CENTER: i32 = 24991;
pub const CIRCLE_SURROUNDING: [i32; 4] = [24984, 24985, 24986, 24987];
pub const PURO_EXIT: i32 = 25014;
pub const PURO_LOCATION: Loc = [2591, 4320, 0];
pub const DEFAULT_EXIT: Loc = [3158, 3300, 0];
/// The saved exit attribute.
pub const EXIT_ATTRIBUTE: &str = "/save:puro-exit";
pub const CIRCLE_INTERVAL: i32 = 1500;

/// `Direction.getLogicalDirection(from, to)` as its step.
pub fn logical_direction(from: Loc, to: Loc) -> (i32, i32) {
    let dx = (to[0] - from[0]).abs();
    let dy = (to[1] - from[1]).abs();
    if dx > dy {
        if to[0] > from[0] { (1, 0) } else { (-1, 0) }
    } else if to[1] < from[1] {
        (0, -1)
    } else {
        (0, 1)
    }
}

/// `Location.getSurroundingTiles()`.
pub fn surrounding_tiles(at: Loc) -> [Loc; 8] {
    let [x, y, z] = at;
    [
        [x - 1, y - 1, z],
        [x, y - 1, z],
        [x + 1, y - 1, z],
        [x + 1, y, z],
        [x + 1, y + 1, z],
        [x, y + 1, z],
        [x - 1, y + 1, z],
        [x - 1, y, z],
    ]
}

/// An entity a zone callback is given.
#[derive(Clone, Debug, PartialEq)]
pub enum Who<P, N> {
    Player(P),
    Npc(N),
}

/// The node an option or `interact` names: its id and kind.
#[derive(Clone, Debug, PartialEq)]
pub enum Node<N, S, I> {
    Npc(N, i32),
    Scenery(S, i32),
    Item(I, i32),
}
impl<N, S, I> Node<N, S, I> {
    pub fn id(&self) -> i32 {
        match self {
            Node::Npc(_, id) | Node::Scenery(_, id) | Node::Item(_, id) => *id,
        }
    }
}

/// Every call the Puro-Puro classes make outside themselves.
pub trait Host {
    type Player: Clone;
    type Npc: Clone;
    type Scenery: Clone;
    type Item: Clone;

    // -------------------------------------------------- registration
    /// `ZoneBuilder.configure(zone)`'s `setUid(name.hashCode())`.
    fn set_zone_uid(&mut self, uid: i32) -> Result<()>;
    /// `registerRegion(id)`.
    fn register_region(&mut self, region: i32) -> Result<()>;
    /// `ClassScanner.definePlugin(plugin)` (the option handler's
    /// `newInstance` is [`option_new_instance`], run by the host).
    fn define_plugin(&mut self, class: &str) -> Result<()>;
    /// `NPCDefinition.forId(id).getHandlers().put(key, plugin)`.
    fn put_npc_handler(&mut self, id: i32, key: &str) -> Result<()>;
    /// `ItemDefinition.forId(id).getHandlers().put(key, plugin)`.
    fn put_item_handler(&mut self, id: i32, key: &str) -> Result<()>;

    // -------------------------------------------------- the world
    /// `GameWorld.getTicks()`.
    fn ticks(&mut self) -> Result<i32>;
    /// ContentAPI `getWorldTicks()` (the same tick, through the API).
    fn api_ticks(&mut self) -> Result<i32>;
    /// `RandomFunction.RANDOM.nextInt(bound)`.
    fn random(&mut self, bound: i32) -> Result<i32>;
    /// `RandomFunction.randomDouble(max)`: `ThreadLocalRandom`, unseeded.
    fn random_double(&mut self, max: f64) -> Result<f64>;
    /// Kotlin's `Array.random()` (the unseeded `Random.Default`): an index.
    fn kotlin_random(&mut self, size: i32) -> Result<i32>;
    /// `ZoneBorders(x1, y1, x2, y2).getRandomLoc()` (two unseeded `new Random()` draws).
    fn borders_random_loc(&mut self, borders: [i32; 4]) -> Result<Loc>;
    /// `new Scenery(id, location, type, rotation)`.
    fn new_scenery(&mut self, id: i32, at: Loc, kind: i32, rotation: i32) -> Result<Self::Scenery>;
    /// `SceneryBuilder.add(object)`.
    fn scenery_add(&mut self, object: &Self::Scenery) -> Result<()>;
    /// `SceneryBuilder.remove(object)`.
    fn scenery_remove(&mut self, object: &Self::Scenery) -> Result<bool>;
    /// `object.getLocation()`.
    fn scenery_location(&mut self, object: &Self::Scenery) -> Result<Loc>;
    /// `RegionManager.getObject(location) != null`.
    fn object_at(&mut self, at: Loc) -> Result<bool>;
    /// ContentAPI `animateScenery(object, id)`.
    fn animate_scenery(&mut self, object: &Self::Scenery, id: i32) -> Result<()>;
    /// `animationDuration(new Animation(id))` (the definition's ticks).
    fn animation_duration(&mut self, id: i32) -> Result<i32>;
    /// `GameWorld.getPulser().submit(PULSE)` (the host runs [`Puro::pulse_update`]).
    fn submit_wheat_pulse(&mut self) -> Result<()>;
    /// ContentAPI `submitWorldPulse(pulse)` (the host runs [`WheatPulse::update`]).
    fn submit_world_pulse(&mut self, pulse: WheatPulse<Self::Scenery>) -> Result<()>;
    /// ContentAPI `sendNews(message)`.
    fn send_news(&mut self, message: &str) -> Result<()>;

    // -------------------------------------------------- zones
    /// `MapZone.enter(e)` (the base).
    fn base_enter(&mut self, e: &Who<Self::Player, Self::Npc>) -> Result<bool>;
    /// `MapZone.leave(e, logout)` (the base).
    fn base_leave(&mut self, e: &Who<Self::Player, Self::Npc>, logout: bool) -> Result<bool>;
    /// `PacketRepository.send(MinimapState, new MinimapStateContext(p, state))`.
    fn minimap_state(&mut self, p: &Self::Player, state: i32) -> Result<()>;
    /// `player.getInterfaceManager().close()`.
    fn close_interface(&mut self, p: &Self::Player) -> Result<()>;
    /// `player.getInterfaceManager().closeOverlay()`.
    fn close_overlay(&mut self, p: &Self::Player) -> Result<()>;
    /// `player.getInterfaceManager().getOverlay() != null`.
    fn has_overlay(&mut self, p: &Self::Player) -> Result<bool>;
    /// `player.getInterfaceManager().openOverlay(new Component(id))`.
    fn open_overlay(&mut self, p: &Self::Player, id: i32) -> Result<()>;
    /// `player.getZoneMonitor().isInZone(name)`.
    fn in_zone(&mut self, p: &Self::Player, name: &str) -> Result<bool>;

    // -------------------------------------------------- the player
    /// `player.getLocation()`.
    fn player_location(&mut self, p: &Self::Player) -> Result<Loc>;
    /// `player.getSkills().getStaticLevel(skill)` (ContentAPI `getStatLevel`).
    fn static_level(&mut self, p: &Self::Player, skill: i32) -> Result<i32>;
    /// `player.sendMessage(text)` (ContentAPI `sendMessage` records as the same).
    fn message(&mut self, p: &Self::Player, text: &str) -> Result<()>;
    /// ContentAPI `sendMessage(player, text)`.
    fn api_message(&mut self, p: &Self::Player, text: &str) -> Result<()>;
    /// `player.getDialogueInterpreter().sendDialogue(lines...)`.
    fn send_dialogue(&mut self, p: &Self::Player, lines: &[&str]) -> Result<()>;
    /// ContentAPI `sendDialogue(player, message)` (its `splitLines`).
    fn api_send_dialogue(&mut self, p: &Self::Player, message: &str) -> Result<()>;
    /// `player.getInventory().contains(id, amount)` (ContentAPI `inInventory`).
    fn inventory_contains(&mut self, p: &Self::Player, id: i32, amount: i32) -> Result<bool>;
    /// `player.getInventory().containsItem(new Item(id))` (an amount of 1).
    fn inventory_contains_item(&mut self, p: &Self::Player, id: i32) -> Result<bool>;
    /// `player.getInventory().add(new Item(id))`.
    fn inventory_add(&mut self, p: &Self::Player, id: i32) -> Result<bool>;
    /// `player.getInventory().remove(item)` (the node's own item).
    fn inventory_remove(&mut self, p: &Self::Player, item: &Self::Item) -> Result<bool>;
    /// ContentAPI `removeItem(player, item)` of a new Item of the id.
    fn api_remove_item(&mut self, p: &Self::Player, id: i32) -> Result<bool>;
    /// `player.setAttribute(key, true)`.
    fn set_attribute_true(&mut self, p: &Self::Player, key: &str) -> Result<()>;
    /// ContentAPI `setAttribute(player, key, location)`.
    fn set_location_attribute(&mut self, p: &Self::Player, key: &str, at: Loc) -> Result<()>;
    /// ContentAPI `getAttribute(player, key, default)` of a Location.
    fn location_attribute(&mut self, p: &Self::Player, key: &str, default: Loc) -> Result<Loc>;
    /// `player.lock(ticks)`.
    fn lock(&mut self, p: &Self::Player, ticks: i32) -> Result<()>;
    /// `player.animate(new Animation(id))`.
    fn animate(&mut self, p: &Self::Player, id: i32) -> Result<()>;
    /// ContentAPI `forceMove(player, start, dest, startArrive, destArrive, null, anim, null)`.
    fn force_move(
        &mut self,
        p: &Self::Player,
        start: Loc,
        dest: Loc,
        start_arrive: i32,
        dest_arrive: i32,
        anim: i32,
    ) -> Result<()>;
    /// ContentAPI `teleport(player, location, TeleportType.PURO_PURO)`.
    fn teleport_puro(&mut self, p: &Self::Player, to: Loc) -> Result<bool>;
    /// `ElnockInquisitorDialogue.openShop(player)`.
    fn open_elnock_shop(&mut self, p: &Self::Player) -> Result<()>;

    // -------------------------------------------------- items
    /// `item.getCharge()`.
    fn item_charge(&mut self, item: &Self::Item) -> Result<i32>;
    /// `item.setCharge(charge)`.
    fn set_item_charge(&mut self, item: &Self::Item, charge: i32) -> Result<()>;
    /// `new Item(id).getName()`.
    fn item_name(&mut self, id: i32) -> Result<String>;

    // -------------------------------------------------- the imp defenders
    /// `self.isWalks = walks`, `isNeverWalks`, `walkRadius`.
    fn set_walks(&mut self, npc: &Self::Npc, walks: bool) -> Result<()>;
    fn set_never_walks(&mut self, npc: &Self::Npc, never: bool) -> Result<()>;
    fn set_walk_radius(&mut self, npc: &Self::Npc, radius: i32) -> Result<()>;
    /// `self.getLocation()`.
    fn npc_location(&mut self, npc: &Self::Npc) -> Result<Loc>;
    /// ContentAPI `getAttribute(npc, "next-capture-tick", 0)`.
    fn next_capture_tick(&mut self, npc: &Self::Npc) -> Result<i32>;
    /// ContentAPI `setAttribute(npc, "next-capture-tick", tick)`.
    fn set_next_capture_tick(&mut self, npc: &Self::Npc, tick: i32) -> Result<()>;
    /// ContentAPI `setAttribute(npc, "capture-target", player)` and
    /// `"capture-item"` (the impling's jar, a new Item of the id).
    fn set_capture(&mut self, npc: &Self::Npc, player: &Self::Player, jar: i32) -> Result<()>;
    /// ContentAPI `getAttribute(npc, "capture-target", null)` and
    /// `getAttribute(npc, "capture-item", null)`, in that order.
    fn capture(&mut self, npc: &Self::Npc) -> Result<(Option<Self::Player>, Option<i32>)>;
    /// `RegionManager.getLocalPlayers(location, distance)`.
    fn local_players(&mut self, at: Loc, distance: i32) -> Result<Vec<Self::Player>>;
    /// ContentAPI `submitIndividualPulse(npc, pulse)` (the host runs [`ReleasePulse::update`]).
    fn submit_release_pulse(&mut self, npc: &Self::Npc, pulse: ReleasePulse) -> Result<()>;
    /// ContentAPI `face(npc, player)`.
    fn npc_face(&mut self, npc: &Self::Npc, player: &Self::Player) -> Result<()>;
    /// ContentAPI `animate(npc, id)`.
    fn npc_animate(&mut self, npc: &Self::Npc, id: i32) -> Result<()>;
    /// ContentAPI `sendChat(npc, text)`.
    fn npc_chat(&mut self, npc: &Self::Npc, text: &str) -> Result<()>;
    /// ContentAPI `resetFace(npc)`.
    fn npc_reset_face(&mut self, npc: &Self::Npc) -> Result<()>;
    /// `GroundItemManager.create(new Item(id), location, player)`.
    fn ground_create(&mut self, id: i32, at: Loc, owner: &Self::Player) -> Result<()>;
}

/// A wheat set (`PuroPuroPlugin.WheatSet`).
#[derive(Clone, Debug)]
pub struct WheatSet<S> {
    pub rot: i32,
    pub locations: [Loc; 2],
    pub objects: [Option<S>; 2],
    pub next_whilt: i32,
    pub busy_ticks: i32,
    pub removed: bool,
}
impl<S: Clone> WheatSet<S> {
    pub fn new(rot: i32, locations: [Loc; 2]) -> Self {
        Self {
            rot,
            locations,
            objects: [None, None],
            next_whilt: 0,
            busy_ticks: 0,
            removed: false,
        }
    }
    /// `init()`.
    pub fn init<H: Host<Scenery = S>>(&mut self, h: &mut H) -> Result<()> {
        for (index, location) in self.locations.into_iter().enumerate() {
            let object = h.new_scenery(WHEAT, location, WHEAT_TYPE, self.rot)?;
            h.scenery_add(&object)?;
            self.objects[index] = Some(object);
        }
        self.set_next_whilt(h)
    }
    /// `setNextWhilt()`: the tick plus `random(40, 300)`.
    pub fn set_next_whilt<H: Host<Scenery = S>>(&mut self, h: &mut H) -> Result<()> {
        let ticks = h.ticks()?;
        self.next_whilt = ticks.wrapping_add(40 + h.random(260)?);
        Ok(())
    }
    /// `canWhilt()`.
    pub fn can_whilt<H: Host<Scenery = S>>(&self, h: &mut H) -> Result<bool> {
        Ok(h.ticks()? > self.next_whilt && h.ticks()? > self.busy_ticks)
    }
    /// `whilt()`.
    pub fn whilt<H: Host<Scenery = S>>(&mut self, h: &mut H) -> Result<()> {
        self.busy_ticks = h.ticks()?.wrapping_add(5);
        for object in self.objects.clone() {
            let Some(object) = object else { continue };
            if self.removed {
                h.submit_world_pulse(WheatPulse::new(object.clone(), false))?;
                h.scenery_add(&object)?;
                continue;
            }
            h.submit_world_pulse(WheatPulse::new(object, true))?;
        }
        self.removed = !self.removed;
        self.set_next_whilt(h)
    }
}

/// The world pulse `whilt` submits for one wheat object: it animates the
/// object (growing back or wilting), waits the animation's duration and
/// then (wilting) removes it.
#[derive(Clone, Debug)]
pub struct WheatPulse<S> {
    pub object: S,
    /// Wilting (6599, then removed); growing back (6596) otherwise.
    pub wilting: bool,
    pub counter: i32,
    pub delay: i32,
    pub ticks_passed: i32,
    pub running: bool,
}
impl<S: Clone> WheatPulse<S> {
    pub fn new(object: S, wilting: bool) -> Self {
        Self {
            object,
            wilting,
            counter: 0,
            delay: 1,
            ticks_passed: 0,
            running: true,
        }
    }
    /// `Pulse.update()`: true once the pulse is done.
    pub fn update<H: Host<Scenery = S>>(&mut self, h: &mut H) -> Result<bool> {
        if !self.running {
            return Ok(true);
        }
        self.ticks_passed += 1;
        if self.ticks_passed < self.delay {
            return Ok(false);
        }
        self.ticks_passed = 0;
        match self.pulse(h) {
            Ok(true) => {
                self.running = false;
                Ok(true)
            }
            Ok(false) => Ok(!self.running),
            Err(Error::Binding(e)) => Err(Error::Binding(e)),
            // Pulse.update catches the exception and stops.
            Err(_) => {
                self.running = false;
                Ok(true)
            }
        }
    }
    /// The anonymous pulse's `pulse()`.
    pub fn pulse<H: Host<Scenery = S>>(&mut self, h: &mut H) -> Result<bool> {
        let first = self.counter == 0;
        self.counter += 1;
        let animation = if self.wilting { WILT } else { GROW };
        if first {
            h.animate_scenery(&self.object, animation)?;
            self.delay = h.animation_duration(animation)?;
            return Ok(false);
        }
        if self.wilting {
            h.scenery_remove(&self.object)?;
        }
        Ok(true)
    }
}

/// PuroPuroPlugin's static state: the wheat list and PULSE (`running`
/// starts true at class initialisation; `newInstance` stops it).
#[derive(Clone, Debug)]
pub struct Puro<S> {
    pub wheat: Vec<WheatSet<S>>,
    pub running: bool,
    pub ticks_passed: i32,
}
impl<S> Default for Puro<S> {
    fn default() -> Self {
        Self {
            wheat: Vec::new(),
            running: true,
            ticks_passed: 0,
        }
    }
}

/// `String.hashCode()`.
pub fn java_hash(s: &str) -> i32 {
    s.encode_utf16()
        .fold(0i32, |h, c| h.wrapping_mul(31).wrapping_add(i32::from(c)))
}

impl<S: Clone> Puro<S> {
    /// `newInstance(arg)`: PULSE stopped, the zone configured, the four
    /// plugins defined.
    pub fn new_instance<H: Host<Scenery = S>>(&mut self, h: &mut H) -> Result<()> {
        self.running = false;
        h.set_zone_uid(java_hash(ZONE))?;
        self.configure(h)?;
        for class in DEFINED {
            h.define_plugin(class)?;
        }
        Ok(())
    }
    /// `configure()`: region 10307 and the 35 wheat sets (added to the
    /// static list on every call).
    pub fn configure<H: Host<Scenery = S>>(&mut self, h: &mut H) -> Result<()> {
        h.register_region(REGION)?;
        for (rot, locations) in WHEAT_SETS {
            self.wheat.push(WheatSet::new(rot, locations));
        }
        Ok(())
    }
    /// `enter(e)`.
    pub fn enter<H: Host<Scenery = S>>(
        &mut self,
        h: &mut H,
        e: &Who<H::Player, H::Npc>,
    ) -> Result<bool> {
        if let Who::Player(p) = e {
            h.minimap_state(p, MINIMAP_MAZE)?;
        }
        if !self.running {
            // spawnWheat()
            for i in 0..self.wheat.len() {
                let mut set = self.wheat[i].clone();
                let done = set.init(h);
                self.wheat[i] = set;
                done?;
            }
            self.ticks_passed = 0;
            self.running = true;
            h.submit_wheat_pulse()?;
        }
        h.base_enter(e)
    }
    /// `leave(e, logout)`.
    pub fn leave<H: Host<Scenery = S>>(
        &mut self,
        h: &mut H,
        e: &Who<H::Player, H::Npc>,
        logout: bool,
    ) -> Result<bool> {
        if let Who::Player(p) = e
            && !logout
        {
            h.close_interface(p)?;
            h.close_overlay(p)?;
            h.minimap_state(p, MINIMAP_NORMAL)?;
        }
        h.base_leave(e, logout)
    }
    /// `interact(e, target, option)`: a player's option on the wheat pushes
    /// through it (a target of those ids that is not a scenery fails its
    /// cast); anything else is the base's false.
    pub fn interact<H: Host<Scenery = S>>(
        &mut self,
        h: &mut H,
        e: &Who<H::Player, H::Npc>,
        target: &Node<H::Npc, S, H::Item>,
    ) -> Result<bool> {
        if let Who::Player(p) = e
            && PUSH_IDS.contains(&target.id())
        {
            let Node::Scenery(object, _) = target else {
                return Err(Error::Cast);
            };
            push_through(h, p, object)?;
            return Ok(true);
        }
        Ok(false)
    }
    /// PULSE's `update()` on the world pulser: true once it is to be
    /// dropped (stopped).
    pub fn pulse_update<H: Host<Scenery = S>>(&mut self, h: &mut H) -> Result<bool> {
        if !self.running {
            return Ok(true);
        }
        self.ticks_passed += 1;
        if self.ticks_passed < 1 {
            return Ok(false);
        }
        self.ticks_passed = 0;
        match self.pulse(h) {
            Ok(()) => Ok(!self.running),
            Err(Error::Binding(e)) => Err(Error::Binding(e)),
            Err(_) => {
                self.running = false;
                Ok(true)
            }
        }
    }
    /// PULSE's `pulse()`: every set that can wilt does (always false).
    pub fn pulse<H: Host<Scenery = S>>(&mut self, h: &mut H) -> Result<()> {
        for i in 0..self.wheat.len() {
            if self.wheat[i].can_whilt(h)? {
                let mut set = self.wheat[i].clone();
                let done = set.whilt(h);
                self.wheat[i] = set;
                done?;
            }
        }
        Ok(())
    }
}

/// `hasImplingBox(player)`: the magic box, then the imp boxes.
pub fn has_imp_box<H: Host>(h: &mut H, p: &H::Player) -> Result<bool> {
    for id in [MAGIC_BOX, IMP_BOX_2, IMP_BOX_1] {
        if h.inventory_contains(p, id, 1)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// `pushThrough(player, object)`.
pub fn push_through<H: Host>(h: &mut H, p: &H::Player, object: &H::Scenery) -> Result<()> {
    if h.static_level(p, HUNTER)? < PUSH_LEVEL {
        return h.message(p, LEVEL_MESSAGE);
    }
    if has_imp_box(h, p)? {
        return h.send_dialogue(p, &IMP_BOX_LINES);
    }
    // `object.getLocation().transform(Direction.getLogicalDirection(
    // player.getLocation(), object.getLocation()), 1)`, in Java's order.
    let at = h.scenery_location(object)?;
    let from = h.player_location(p)?;
    let to = h.scenery_location(object)?;
    let (dx, dy) = logical_direction(from, to);
    let dest = [at[0] + dx, at[1] + dy, at[2]];
    if h.object_at(dest)? {
        return h.message(p, IN_THE_WAY);
    }
    if h.random(2)? == 0 {
        h.message(p, PUSH)?;
    } else {
        h.message(p, PUSH_HARD)?;
    }
    h.set_attribute_true(p, "cantMove")?;
    let start = h.player_location(p)?;
    h.force_move(p, start, dest, 0, PUSH_ARRIVE, PUSH_ANIMATION)
}

/// PuroOptionHandler's `newInstance`: its five handler keys.
pub fn option_new_instance<H: Host>(h: &mut H) -> Result<()> {
    h.put_npc_handler(ELNOCK, "option:trade")?;
    h.put_item_handler(SCROLL, "option:toggle-view")?;
    h.put_item_handler(JAR_GENERATOR, "option:butterfly-jar")?;
    h.put_item_handler(JAR_GENERATOR, "option:impling-jar")?;
    h.put_item_handler(JAR_GENERATOR, "option:check")
}

/// PuroOptionHandler's `isWalk(player, node)`: not for an item.
pub fn option_is_walk<N, S, I>(node: &Node<N, S, I>) -> bool {
    !matches!(node, Node::Item(..))
}

/// PuroOptionHandler's `handle(player, node, option)` (always true).
pub fn option_handle<H: Host>(
    h: &mut H,
    p: &H::Player,
    node: &Node<H::Npc, H::Scenery, H::Item>,
    option: &str,
) -> Result<bool> {
    match node.id() {
        JAR_GENERATOR => {
            let Node::Item(item, _) = node else {
                return Err(Error::Cast);
            };
            jar_generator(h, p, item, option)?;
        }
        ELNOCK => h.open_elnock_shop(p)?,
        SCROLL => {
            if !h.in_zone(p, ZONE)? {
                h.message(p, ONLY_IN_MAZE)?;
            } else if h.has_overlay(p)? {
                h.close_overlay(p)?;
            } else {
                h.open_overlay(p, SCROLL_OVERLAY)?;
            }
        }
        _ => {}
    }
    Ok(true)
}

/// `getPercent(item)`: the charge less 1000, plus 100.
fn percent<H: Host>(h: &mut H, item: &H::Item) -> Result<i32> {
    Ok(h.item_charge(item)?.wrapping_sub(1000).wrapping_add(100))
}

/// `handleJarGenerator(player, item, option)`.
fn jar_generator<H: Host>(h: &mut H, p: &H::Player, item: &H::Item, option: &str) -> Result<()> {
    match option {
        "butterfly-jar" | "impling-jar" => generate(h, p, item, option),
        "check" => {
            let text = format!(
                "Your jar generator has a charge percentage of {}.",
                percent(h, item)?
            );
            h.message(p, &text)
        }
        _ => Ok(()),
    }
}

/// `generate(player, item, option)`.
fn generate<H: Host>(h: &mut H, p: &H::Player, item: &H::Item, option: &str) -> Result<()> {
    let jar = if option == "butterfly-jar" {
        BUTTERFLY_JAR
    } else {
        IMPLING_JAR
    };
    let cost = if jar == BUTTERFLY_JAR { 1 } else { 3 };
    if percent(h, item)?.wrapping_sub(cost) < 0 {
        let name = h.item_name(jar)?.to_lowercase();
        let text =
            format!("Your jar generator doesn't have enough charges to make another {name}.");
        return h.message(p, &text);
    }
    h.lock(p, 5)?;
    h.animate(p, GENERATE_ANIMATION)?;
    h.inventory_add(p, jar)?;
    let charge = h.item_charge(item)?;
    h.set_item_charge(item, charge.wrapping_sub(cost))?;
    let name = h.item_name(jar)?.to_lowercase();
    h.message(p, &format!("Your jar generator generates a {name}."))?;
    if percent(h, item)? <= 0 {
        h.inventory_remove(p, item)?;
        h.message(p, "Your jar generator runs out of charges.")?;
    }
    Ok(())
}

/// CropCircleController's companion state.
#[derive(Clone, Debug)]
pub struct CropCircle<S> {
    pub current_name: String,
    pub active: Vec<S>,
    pub next_circle: i32,
}
impl<S> Default for CropCircle<S> {
    fn default() -> Self {
        Self {
            current_name: String::new(),
            active: Vec::new(),
            next_circle: 0,
        }
    }
}

impl<S: Clone> CropCircle<S> {
    /// `tick()`.
    pub fn tick<H: Host<Scenery = S>>(&mut self, h: &mut H) -> Result<()> {
        if h.api_ticks()? < self.next_circle {
            return Ok(());
        }
        // deconstructOldCircle()
        for object in self.active.clone() {
            h.scenery_remove(&object)?;
        }
        self.active.clear();
        let index = h.kotlin_random(CIRCLE_SITES.len() as i32)?;
        let (name, at) = *CIRCLE_SITES.get(index as usize).ok_or(Error::Index)?;
        // constructCircle(loc)
        let center = h.new_scenery(CIRCLE_CENTER, at, 10, 0)?;
        h.scenery_add(&center)?;
        self.active.push(center);
        for (index, tile) in surrounding_tiles(at).into_iter().enumerate() {
            let id = CIRCLE_SURROUNDING[index % 4];
            let piece = h.new_scenery(id, tile, 10, (index as i32 / 4) * 2)?;
            h.scenery_add(&piece)?;
            self.active.push(piece);
        }
        h.send_news(&format!("A crop circle has appeared near {name}."))?;
        self.next_circle = h.api_ticks()?.wrapping_add(CIRCLE_INTERVAL);
        self.current_name = name.to_string();
        Ok(())
    }
    /// `login(player)`.
    pub fn login<H: Host<Scenery = S>>(&self, h: &mut H, p: &H::Player) -> Result<()> {
        let text = format!("A crop circle is active near {}.", self.current_name);
        h.api_message(p, &text)
    }
}

/// The crop circle's "enter" (always true).
pub fn circle_enter<H: Host>(h: &mut H, p: &H::Player) -> Result<bool> {
    if has_imp_box(h, p)? {
        h.api_send_dialogue(p, CROP_IMP_BOX)?;
        return Ok(true);
    }
    h.teleport_puro(p, PURO_LOCATION)?;
    let at = h.player_location(p)?;
    h.set_location_attribute(p, EXIT_ATTRIBUTE, at)?;
    Ok(true)
}

/// The maze exit's "leave" and "quick-leave" (always true).
pub fn circle_leave<H: Host>(h: &mut H, p: &H::Player) -> Result<bool> {
    let exit = h.location_attribute(p, EXIT_ATTRIBUTE, DEFAULT_EXIT)?;
    h.teleport_puro(p, exit)?;
    Ok(true)
}

/// ImpDefenderBehavior's `onCreation`.
pub fn defender_on_creation<H: Host>(h: &mut H, npc: &H::Npc) -> Result<()> {
    h.set_walks(npc, true)?;
    h.set_never_walks(npc, false)?;
    h.set_walk_radius(npc, 30)
}

/// ImpDefenderBehavior's `tick` (always true).
pub fn defender_tick<H: Host>(h: &mut H, npc: &H::Npc) -> Result<bool> {
    // RandomFunction.roll(10)
    if h.random(10)? != 1 {
        return Ok(true);
    }
    let next = h.next_capture_tick(npc)?;
    if h.api_ticks()? < next {
        return Ok(true);
    }
    let at = h.npc_location(npc)?;
    for player in h.local_players(at, 2)? {
        let mut jar = None;
        for t in super::bnet::BNET.iter().filter(|t| t.imp.is_some()) {
            if h.inventory_contains_item(&player, t.reward)? {
                jar = Some(t.reward);
                break;
            }
        }
        let Some(jar) = jar else { continue };
        h.set_capture(npc, &player, jar)?;
        let ticks = h.api_ticks()?;
        let delay = 25 + h.random(75)?;
        h.set_next_capture_tick(npc, ticks.wrapping_add(delay))?;
        h.submit_release_pulse(npc, ReleasePulse::default())?;
        break;
    }
    Ok(true)
}

/// ImpDefenderBehavior's `TryReleasePulse` (delay 1, then the face
/// animation's duration).
#[derive(Clone, Debug)]
pub struct ReleasePulse {
    pub counter: i32,
    pub delay: i32,
    pub ticks_passed: i32,
    pub running: bool,
}
impl Default for ReleasePulse {
    fn default() -> Self {
        Self {
            counter: 0,
            delay: 1,
            ticks_passed: 0,
            running: true,
        }
    }
}
impl ReleasePulse {
    /// `Pulse.update()` (as the NPC's pulse manager runs it): true once done.
    pub fn update<H: Host>(&mut self, h: &mut H, npc: &H::Npc) -> Result<bool> {
        if !self.running {
            return Ok(true);
        }
        self.ticks_passed += 1;
        if self.ticks_passed < self.delay {
            return Ok(false);
        }
        self.ticks_passed = 0;
        match self.pulse(h, npc) {
            Ok(true) => {
                self.running = false;
                Ok(true)
            }
            Ok(false) => Ok(!self.running),
            Err(Error::Binding(e)) => Err(Error::Binding(e)),
            Err(_) => {
                self.running = false;
                Ok(true)
            }
        }
    }
    /// `pulse()`.
    pub fn pulse<H: Host>(&mut self, h: &mut H, npc: &H::Npc) -> Result<bool> {
        let (player, jar) = h.capture(npc)?;
        let (Some(player), Some(jar)) = (player, jar) else {
            return Ok(true);
        };
        let counter = self.counter;
        self.counter += 1;
        match counter {
            0 => {
                h.npc_face(npc, &player)?;
                h.npc_animate(npc, DEFENDER_FACE)?;
                self.delay = h.animation_duration(DEFENDER_FACE)?;
                Ok(false)
            }
            1 => {
                let repellent = h.inventory_contains(&player, IMP_REPELLENT, 1)?;
                let base = h.random_double(100.0)?;
                let bonus = if repellent { 20.0 } else { 0.0 };
                let level = h.static_level(&player, THIEVING)?;
                let chance = skill_success_chance(35.0 + bonus, 280.0 + bonus, level);
                if chance < base {
                    h.npc_chat(npc, BE_FREE)?;
                    h.npc_animate(npc, DEFENDER_FREE)?;
                    h.api_remove_item(&player, jar)?;
                    let [x, y, _] = h.npc_location(npc)?;
                    let at = h.borders_random_loc([x - 2, y - 2, x + 2, y + 2])?;
                    h.ground_create(IMPLING_JAR, at, &player)?;
                }
                h.npc_reset_face(npc)?;
                Ok(true)
            }
            _ => Ok(true),
        }
    }
}
