//! Sorceress's Garden: the pinned `content/minigame/sorceress` package.
//! GardenObjectsPlugin (its `defineListeners` handlers and their pulses,
//! SqirkJuicePlugin, SqirkMakingDialogue, OsmanDialogue, the season and
//! herb tables), SorceressGardenObject (the gates), SorceressElementalNPC
//! (its definitions, `configure`, `canTeleport`, `tick`, `sendTeleport` and
//! `getRespawnLocation`), SorceressApprenticePlugin and
//! SorceressApprenticeDialogue (with its static `teleport`),
//! DelMontyDialogue and SorcceresDialouge.
//!
//! Differential corpus: `fixtures/sorceress-garden`
//! (oracle/sorceress-garden), replayed by `tests/sorceress_garden.rs` over
//! this module with the oracle's declared state. Every outside call is a
//! [`Host`] method.

/// The scanned classes, in the class scan's order.
pub const LISTENER_CLASS: &str = "content.minigame.sorceress.GardenObjectsPlugin";
pub const APPRENTICE_PLUGIN_CLASS: &str = "content.minigame.sorceress.SorceressApprenticePlugin";
pub const ELEMENTAL_CLASS: &str = "content.minigame.sorceress.SorceressElementalNPC";
pub const DEL_MONTY_CLASS: &str = "content.minigame.sorceress.DelMontyDialogue";
pub const SORCERESS_CLASS: &str = "content.minigame.sorceress.SorcceresDialouge";
pub const OSMAN_CLASS: &str = "content.minigame.sorceress.GardenObjectsPlugin$OsmanDialogue";
/// The classes GardenObjectsPlugin and SorceressApprenticePlugin define.
pub const GATE_CLASS: &str = "content.minigame.sorceress.SorceressGardenObject";
pub const JUICE_CLASS: &str = "content.minigame.sorceress.GardenObjectsPlugin$SqirkJuicePlugin";

/// `Skills.COOKING`, `THIEVING`, `FARMING`.
pub const COOKING: i32 = 7;
pub const THIEVING: i32 = 17;
pub const FARMING: i32 = 19;

pub const FOUNTAIN: i32 = 21764;
pub const SHELVES: i32 = 21794;
pub const PESTLE: i32 = 233;
pub const BEER_GLASS: i32 = 1919;
pub const SQIRK_DIALOGUE: i32 = 43382;
pub const APPRENTICE: i32 = 5532;
pub const APPRENTICE_LADDER: i32 = 21781;
pub const SORCERESS: i32 = 5531;
pub const DEL_MONTY: i32 = 5563;
pub const OSMAN: [i32; 2] = [924, 5282];
/// The overlay the garden's teleports open.
pub const FADE_OVERLAY: i32 = 115;
/// `UseWithHandler.ITEM_TYPE`.
pub const ITEM_TYPE: i32 = 0;
/// The trees' ids in `SQIRK_TREES` order.
pub const SQIRK_TREES: [i32; 4] = [21767, 21768, 21769, 21766];
/// `HERBS_ITEMS`.
pub const HERB_ITEMS: [i32; 18] = [
    199, 201, 203, 205, 207, 209, 211, 213, 215, 217, 219, 2485, 3049, 3051, 199, 201, 203, 205,
];
/// The fruits and juices (OsmanDialogue's FRUITS and JUICES, in order).
pub const FRUITS: [i32; 4] = [10844, 10845, 10846, 10847];
pub const JUICES: [i32; 4] = [10848, 10849, 10850, 10851];
/// OsmanDialogue's companion items.
pub const KEY_PRINT: i32 = 2423;
pub const BRONZE_BAR: i32 = 2349;
pub const ROPE: i32 = 954;
pub const SKIRT: i32 = 1013;
pub const YELLOW_WIG: i32 = 2419;
pub const PASTE: i32 = 2424;
/// `Quests.PRINCE_ALI_RESCUE`.
pub const PRINCE_ALI_RESCUE: &str = "PRINCE_ALI_RESCUE";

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

/// `GardenObjectsPlugin.SeasonDefinitions`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Season {
    pub name: &'static str,
    pub tree: i32,
    pub level: i32,
    pub farm_exp: f64,
    pub exp: f64,
    pub fruit: i32,
    pub juice: i32,
    pub fruit_amt: i32,
    pub boost: i32,
    pub energy: i32,
    pub osman_exp: f64,
    pub gate: i32,
    pub respawn: Loc,
}

#[rustfmt::skip]
pub const SEASONS: [Season; 4] = [
    Season { name: "WINTER", tree: 21769, level: 1, farm_exp: 30.0, exp: 70.0, fruit: 10847, juice: 10851, fruit_amt: 5, boost: 0, energy: 10, osman_exp: 350.0, gate: 21709, respawn: [2907, 5470, 0] },
    Season { name: "SPRING", tree: 21767, level: 25, farm_exp: 40.0, exp: 337.5, fruit: 10844, juice: 10848, fruit_amt: 4, boost: 1, energy: 20, osman_exp: 1350.0, gate: 21753, respawn: [2916, 5473, 0] },
    Season { name: "AUTUMN", tree: 21768, level: 45, farm_exp: 50.0, exp: 783.3, fruit: 10846, juice: 10850, fruit_amt: 3, boost: 2, energy: 30, osman_exp: 2350.0, gate: 21731, respawn: [2913, 5467, 0] },
    Season { name: "SUMMER", tree: 21766, level: 65, farm_exp: 60.0, exp: 1500.0, fruit: 10845, juice: 10849, fruit_amt: 2, boost: 3, energy: 40, osman_exp: 3000.0, gate: 21687, respawn: [2910, 5476, 0] },
];

/// `SeasonDefinitions.forTreeId`, `forGateId`, `forFruitId`, `forJuiceId`.
pub fn for_tree(id: i32) -> Option<&'static Season> {
    SEASONS.iter().find(|s| s.tree == id)
}
pub fn for_gate(id: i32) -> Option<&'static Season> {
    SEASONS.iter().find(|s| s.gate == id)
}
pub fn for_fruit(id: i32) -> Option<&'static Season> {
    SEASONS.iter().find(|s| s.fruit == id)
}
pub fn for_juice(id: i32) -> Option<&'static Season> {
    SEASONS.iter().find(|s| s.juice == id)
}

/// `GardenObjectsPlugin.HerbDefinition`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Herb {
    pub id: i32,
    pub exp: f64,
    pub respawn: Loc,
}
pub const HERBS: [Herb; 4] = [
    Herb {
        id: 21671,
        exp: 30.0,
        respawn: [2907, 5470, 0],
    },
    Herb {
        id: 21668,
        exp: 40.0,
        respawn: [2916, 5473, 0],
    },
    Herb {
        id: 21670,
        exp: 50.0,
        respawn: [2913, 5467, 0],
    },
    Herb {
        id: 21669,
        exp: 60.0,
        respawn: [2910, 5476, 0],
    },
];
pub fn herb(id: i32) -> Option<&'static Herb> {
    HERBS.iter().find(|h| h.id == id)
}

/// `SorceressElementalNPC.ElementalDefinition`: each id's movement path.
#[rustfmt::skip]
pub const ELEMENTALS: [(i32, &[Loc]); 26] = [
    (5533, &[[2908, 5460, 0], [2898, 5460, 0]]),
    (5534, &[[2900, 5448, 0], [2900, 5455, 0]]),
    (5535, &[[2905, 5449, 0], [2899, 5449, 0]]),
    (5536, &[[2903, 5451, 0], [2903, 5455, 0], [2905, 5455, 0], [2905, 5451, 0]]),
    (5537, &[[2903, 5457, 0], [2917, 5457, 0]]),
    (5538, &[[2908, 5455, 0], [2917, 5455, 0]]),
    (5539, &[[2922, 5471, 0], [2922, 5459, 0]]),
    (5540, &[[2924, 5463, 0], [2928, 5463, 0], [2928, 5461, 0], [2924, 5461, 0]]),
    (5541, &[[2924, 5461, 0], [2926, 5461, 0], [2926, 5458, 0], [2924, 5458, 0]]),
    (5542, &[[2928, 5458, 0], [2928, 5460, 0], [2934, 5460, 0], [2934, 5458, 0]]),
    (5543, &[[2931, 5477, 0], [2931, 5470, 0]]),
    (5544, &[[2935, 5469, 0], [2928, 5469, 0]]),
    (5545, &[[2925, 5464, 0], [2925, 5475, 0]]),
    (5546, &[[2931, 5477, 0], [2931, 5470, 0]]),
    (5547, &[[2907, 5488, 0], [2907, 5482, 0]]),
    (5548, &[[2907, 5490, 0], [2907, 5495, 0]]),
    (5549, &[[2910, 5493, 0], [2910, 5487, 0]]),
    (5550, &[[2918, 5483, 0], [2918, 5485, 0], [2915, 5485, 0], [2915, 5483, 0], [2912, 5483, 0], [2912, 5485, 0], [2915, 5485, 0], [2915, 5483, 0]]),
    (5551, &[[2921, 5486, 0], [2923, 5486, 0], [2923, 5490, 0], [2923, 5486, 0]]),
    (5552, &[[2921, 5491, 0], [2923, 5491, 0], [2923, 5495, 0], [2921, 5495, 0]]),
    (5553, &[[2899, 5466, 0], [2899, 5468, 0], [2897, 5468, 0], [2897, 5466, 0], [2897, 5468, 0], [2899, 5468, 0]]),
    (5554, &[[2897, 5470, 0], [2891, 5470, 0]]),
    (5555, &[[2897, 5471, 0], [2899, 5471, 0], [2899, 5478, 0], [2897, 5478, 0]]),
    (5556, &[[2896, 5483, 0], [2900, 5483, 0], [2900, 5480, 0], [2897, 5480, 0], [2897, 5481, 0], [2896, 5481, 0], [2896, 5482, 0]]),
    (5557, &[[2896, 5483, 0], [2896, 5481, 0], [2891, 5481, 0], [2891, 5483, 0]]),
    (5558, &[[2889, 5485, 0], [2900, 5485, 0]]),
];
/// `SorceressElementalNPC.getIds()`.
pub fn elemental_ids() -> Vec<i32> {
    ELEMENTALS.iter().map(|(id, _)| *id).collect()
}
/// `ElementalDefinition.forId(id)`'s path.
pub fn elemental_path(id: i32) -> Option<&'static [Loc]> {
    ELEMENTALS.iter().find(|(i, _)| *i == id).map(|(_, p)| *p)
}
/// `getRespawnLocation()`.
pub fn respawn_location(id: i32) -> Option<Loc> {
    match id {
        5533..=5538 => Some([2913, 5467, 0]),
        5539..=5546 => Some([2916, 5473, 0]),
        5547..=5552 => Some([2910, 5476, 0]),
        5553..=5558 => Some([2907, 5470, 0]),
        _ => None,
    }
}

/// The directions `canTeleport` compares.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
    pub fn named(name: &str) -> Option<Self> {
        Some(match name {
            "NORTH_WEST" => Self::NorthWest,
            "NORTH" => Self::North,
            "NORTH_EAST" => Self::NorthEast,
            "WEST" => Self::West,
            "EAST" => Self::East,
            "SOUTH_WEST" => Self::SouthWest,
            "SOUTH" => Self::South,
            "SOUTH_EAST" => Self::SouthEast,
            _ => return None,
        })
    }
}

/// The FacialExpressions this content names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Expr {
    Friendly,
    HalfGuilty,
    Furious,
    Thinking,
    OldNormal,
}
impl Expr {
    pub fn name(self) -> &'static str {
        match self {
            Expr::Friendly => "FRIENDLY",
            Expr::HalfGuilty => "HALF_GUILTY",
            Expr::Furious => "FURIOUS",
            Expr::Thinking => "THINKING",
            Expr::OldNormal => "OLD_NORMAL",
        }
    }
}

/// An entity a visual call is made on: a player, or an NPC (with its id).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Actor<P, N> {
    Player(P),
    Npc(N, i32),
}

/// Who speaks in `interpreter.sendDialogues`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Speaker {
    /// The player.
    Player,
    /// The dialogue's NPC (an entity of this id).
    Npc(i32),
    /// `sendDialogues(int id, ...)`.
    Id(i32),
}

/// An argument of `DialogueInterpreter.open(key, args...)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Arg<N> {
    Npc(N, i32),
    Int(i32),
    /// Anything else (a String: the casts fail).
    Other,
}

/// The `on` types.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Scenery,
}

/// The `defineListeners` handlers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Handler {
    PickFruit,
    DrinkFrom,
    Search,
    PickHerb,
}

/// The `on` lines of `defineListeners`, in order.
pub fn listeners() -> Vec<(Vec<i32>, Kind, &'static str, Handler)> {
    vec![
        (
            SQIRK_TREES.to_vec(),
            Kind::Scenery,
            "pick-fruit",
            Handler::PickFruit,
        ),
        (
            vec![FOUNTAIN],
            Kind::Scenery,
            "drink-from",
            Handler::DrinkFrom,
        ),
        (vec![SHELVES], Kind::Scenery, "search", Handler::Search),
        (
            HERBS.iter().map(|h| h.id).collect(),
            Kind::Scenery,
            "pick",
            Handler::PickHerb,
        ),
    ]
}

/// The dialogue classes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dialogue {
    SqirkMaking,
    Osman,
    DelMonty,
    Sorceress,
    Apprentice,
}
impl Dialogue {
    pub fn ids(self) -> &'static [i32] {
        match self {
            Dialogue::SqirkMaking => &[SQIRK_DIALOGUE],
            Dialogue::Osman => &OSMAN,
            Dialogue::DelMonty => &[DEL_MONTY],
            Dialogue::Sorceress => &[SORCERESS],
            Dialogue::Apprentice => &[APPRENTICE],
        }
    }
    /// `getClass().getSimpleName()`.
    pub fn simple_name(self) -> &'static str {
        match self {
            Dialogue::SqirkMaking => "SqirkMakingDialogue",
            Dialogue::Osman => "OsmanDialogue",
            Dialogue::DelMonty => "DelMontyDialogue",
            Dialogue::Sorceress => "SorcceresDialouge",
            Dialogue::Apprentice => "SorceressApprenticeDialogue",
        }
    }
    /// `getClass().getName()`.
    pub fn class_name(self) -> &'static str {
        match self {
            Dialogue::SqirkMaking => "content.minigame.sorceress.SqirkMakingDialogue",
            Dialogue::Osman => OSMAN_CLASS,
            Dialogue::DelMonty => DEL_MONTY_CLASS,
            Dialogue::Sorceress => SORCERESS_CLASS,
            Dialogue::Apprentice => "content.minigame.sorceress.SorceressApprenticeDialogue",
        }
    }
}

/// A logout listener this content puts: `p.location = respawn`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Logout(pub Loc);

/// What each pulse of this content is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PulseKind<P, N> {
    /// pick-fruit's `Pulse(2, player)`.
    Fruit { p: P, season: usize, counter: i32 },
    /// drink-from's `Pulse(1, player)`.
    Fountain { p: P, counter: i32 },
    /// handleElementalGarden's `Pulse(2, player)`.
    Herb { p: P, herb: usize, counter: i32 },
    /// sendTeleport's `Pulse(1)`.
    Elemental { npc: N, id: i32, p: P, delay: i32 },
    /// SorcceresDialouge.tele's `Pulse(2, player)`.
    Expel { p: P },
    /// SorceressApprenticeDialogue.teleport's `Pulse(1)`.
    Apprentice { p: P, counter: i32 },
}

/// One pulse: the original's Pulse fields and its body's state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pulse<P, N> {
    pub kind: PulseKind<P, N>,
    pub delay: i32,
    pub ticks: i32,
    pub running: bool,
}
impl<P: Clone, N: Clone> Pulse<P, N> {
    fn new(delay: i32, kind: PulseKind<P, N>) -> Self {
        Self {
            kind,
            delay,
            ticks: 0,
            running: true,
        }
    }
    /// The node the pulse checks (`Pulse(delay, player)`), if any.
    pub fn check(&self) -> Option<P> {
        match &self.kind {
            PulseKind::Fruit { p, .. }
            | PulseKind::Fountain { p, .. }
            | PulseKind::Herb { p, .. }
            | PulseKind::Expel { p } => Some(p.clone()),
            PulseKind::Elemental { .. } | PulseKind::Apprentice { .. } => None,
        }
    }
    /// The player the pulse acts on.
    pub fn player(&self) -> P {
        match &self.kind {
            PulseKind::Fruit { p, .. }
            | PulseKind::Fountain { p, .. }
            | PulseKind::Herb { p, .. }
            | PulseKind::Expel { p }
            | PulseKind::Elemental { p, .. }
            | PulseKind::Apprentice { p, .. } => p.clone(),
        }
    }

    /// `Pulse.update()`: `true` when the pulse is finished. The body's
    /// exception is caught (printed by the original), the pulse stopped,
    /// and returned here for the caller's log.
    pub fn update<H: Host<P = P, N = N> + ?Sized>(&mut self, h: &mut H) -> (bool, Option<Error>) {
        if let Some(p) = self.check() {
            match h.active(&p) {
                Ok(true) => {}
                Ok(false) => {
                    self.running = false;
                    return (true, None);
                }
                Err(e) => {
                    self.running = false;
                    return (true, Some(e));
                }
            }
        }
        if !self.running {
            return (true, None);
        }
        self.ticks += 1;
        if self.ticks >= self.delay {
            self.ticks = 0;
            match self.pulse(h) {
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

    /// The body (`pulse()`).
    pub fn pulse<H: Host<P = P, N = N> + ?Sized>(&mut self, h: &mut H) -> Result<bool> {
        match &mut self.kind {
            PulseKind::Fruit { p, season, counter } => {
                let def = &SEASONS[*season];
                if *counter == 1 {
                    h.add(p, def.fruit, 1)?;
                    h.open_overlay(p, FADE_OVERLAY)?;
                    h.minimap_state(p, 2)?;
                } else if *counter == 3 {
                    h.teleport(p, def.respawn)?;
                } else if *counter == 4 {
                    h.unlock(p)?;
                    h.remove_logout_listener(p, "garden")?;
                    h.dispatch_message(
                        p,
                        "An elemental force emanating from the garden teleports you away.",
                    )?;
                    h.minimap_state(p, 0)?;
                    h.close_interfaces(p)?;
                    h.close_overlay(p)?;
                    h.unlock(p)?;
                    return Ok(true);
                }
                *counter += 1;
                Ok(false)
            }
            PulseKind::Fountain { p, counter } => {
                let at = *counter;
                *counter += 1;
                match at {
                    1 => h.animate(&Actor::Player(p.clone()), 5796)?,
                    4 => h.graphics(&Actor::Player(p.clone()), [111, 100, 1])?,
                    5 => h.animate(&Actor::Player(p.clone()), 714)?,
                    6 => h.open_overlay(p, FADE_OVERLAY)?,
                    7 => h.minimap_state(p, 2)?,
                    9 => h.teleport(p, [3321, 3141, 0])?,
                    11 => {
                        h.unlock(p)?;
                        h.animate(&Actor::Player(p.clone()), -1)?;
                        h.close_interfaces(p)?;
                        h.close_overlay(p)?;
                        h.minimap_state(p, 0)?;
                        return Ok(true);
                    }
                    _ => {}
                }
                Ok(false)
            }
            PulseKind::Herb { p, herb, counter } => {
                let def = &HERBS[*herb];
                if *counter == 1 {
                    for _ in 0..2 {
                        // RandomFunction.random(0, HERBS_ITEMS.size).
                        let index = h.next_int(HERB_ITEMS.len() as i32)?;
                        let id = *HERB_ITEMS.get(index as usize).ok_or(Error::Index)?;
                        h.add(p, id, 1)?;
                    }
                    h.dispatch_message(p, "You pick up a herb.")?;
                    h.open_overlay(p, FADE_OVERLAY)?;
                    h.minimap_state(p, 2)?;
                } else if *counter == 3 {
                    h.teleport(p, def.respawn)?;
                } else if *counter == 4 {
                    h.unlock(p)?;
                    h.dispatch_message(
                        p,
                        "An elemental force emanating from the garden teleports you away.",
                    )?;
                    h.minimap_state(p, 0)?;
                    h.close_interfaces(p)?;
                    h.close_overlay(p)?;
                    h.remove_logout_listener(p, "garden")?;
                    h.unlock(p)?;
                    return Ok(true);
                }
                *counter += 1;
                Ok(false)
            }
            PulseKind::Elemental { npc, id, p, delay } => {
                let me = Actor::Npc(npc.clone(), *id);
                if *delay == 0 {
                    h.dispatch_message(
                        p,
                        "You've been spotted by an elemental and teleported out of its garden.",
                    )?;
                    h.graphics(&Actor::Player(p.clone()), [110, 100, 0])?;
                    h.open_overlay(p, FADE_OVERLAY)?;
                    h.minimap_state(p, 2)?;
                    h.face(&me, Some(&Actor::Player(p.clone())))?;
                } else if *delay == 6 {
                    let respawn = respawn_location(*id).ok_or(Error::Null)?;
                    h.teleport(p, respawn)?;
                    h.minimap_state(p, 0)?;
                    h.close_overlay(p)?;
                    h.close_interfaces(p)?;
                    h.face(&me, None)?;
                    h.unlock(p)?;
                    return Ok(true);
                }
                *delay += 1;
                Ok(false)
            }
            PulseKind::Expel { p } => {
                h.unlock(p)?;
                h.teleport(p, [3321, 3143, 0])?;
                Ok(true)
            }
            PulseKind::Apprentice { p, counter } => {
                let at = *counter;
                *counter += 1;
                match at {
                    2 => h.teleport(p, [2912, 5474, 0])?,
                    3 => {
                        h.graphics(&Actor::Player(p.clone()), [110, 0, 0])?;
                        h.unlock(p)?;
                        return Ok(true);
                    }
                    _ => {}
                }
                Ok(false)
            }
        }
    }
}

/// Everything the package's classes call outside themselves.
pub trait Host {
    /// A player as the host knows it.
    type P: Clone;
    /// An NPC as the host knows it.
    type N: Clone;

    // Registrations.
    /// `UseWithHandler.addHandler(id, type, handler)`.
    fn use_handler(&mut self, id: i32, kind: i32, allowed: &[i32]) -> Result<()>;
    /// `DialoguePlugin.init()`: `DialogueInterpreter.add(id, plugin)`.
    fn add_dialogue(&mut self, id: i32, dialogue: Dialogue) -> Result<()>;
    /// `ClassScanner.definePlugin(plugin)` (its simple name), before the
    /// plugin's registration runs.
    fn define_plugin(&mut self, simple_name: &str) -> Result<()>;
    /// `SceneryDefinition.forId(id).getHandlers().put(key, handler)`.
    fn scenery_handler(&mut self, id: i32, key: &str, simple_name: &str) -> Result<()>;
    /// `NPCDefinition.forId(id).getHandlers().put(key, handler)`.
    fn npc_handler(&mut self, id: i32, key: &str, simple_name: &str) -> Result<()>;
    /// `on(id, type, option) { ... }`.
    fn on(&mut self, id: i32, kind: Kind, option: &str, handler: Handler) -> Result<()>;
    /// AbstractNPC's `newInstance`: the class registered for its ids.
    fn abstract_npc(&mut self, ids: &[i32]) -> Result<()>;

    // The player.
    fn location(&mut self, p: &Self::P) -> Result<Loc>;
    /// `player.location = location` (a logout listener's).
    fn set_location(&mut self, p: &Self::P, location: Loc) -> Result<()>;
    /// `Node.isActive()`.
    fn active(&mut self, p: &Self::P) -> Result<bool>;
    fn lock(&mut self, p: &Self::P) -> Result<()>;
    fn unlock(&mut self, p: &Self::P) -> Result<()>;
    /// `player.logoutListeners[key] = listener`.
    fn logout_listener(&mut self, p: &Self::P, key: &str, listener: Logout) -> Result<()>;
    /// `player.logoutListeners.remove(key)`.
    fn remove_logout_listener(&mut self, p: &Self::P, key: &str) -> Result<()>;
    fn static_level(&mut self, p: &Self::P, skill: i32) -> Result<i32>;
    /// `skills.addExperience(skill, experience, true)`.
    fn add_experience(&mut self, p: &Self::P, skill: i32, experience: f64) -> Result<()>;
    /// The inventory's `add(new Item(id, amount))`.
    fn add(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<bool>;
    /// The inventory's `remove(new Item(id, amount))`.
    fn remove(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<bool>;
    /// The inventory's `containsItem(new Item(id, amount))`.
    fn contains_item(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<bool>;
    /// The inventory's `contains(id, amount)`.
    fn contains(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<bool>;
    /// The inventory's `containItems(ids...)`.
    fn contain_items(&mut self, p: &Self::P, ids: &[i32]) -> Result<bool>;
    /// The inventory's `getAmount(item)`.
    fn amount(&mut self, p: &Self::P, id: i32) -> Result<i32>;
    fn free_slots(&mut self, p: &Self::P) -> Result<i32>;
    /// The inventory's `refresh()`.
    fn refresh(&mut self, p: &Self::P) -> Result<()>;
    fn open_overlay(&mut self, p: &Self::P, id: i32) -> Result<()>;
    fn close_overlay(&mut self, p: &Self::P) -> Result<()>;
    /// `interfaceManager.close()`.
    fn close_interfaces(&mut self, p: &Self::P) -> Result<()>;
    /// `PacketRepository.send(MinimapState.class, new MinimapStateContext(player, state))`.
    fn minimap_state(&mut self, p: &Self::P, state: i32) -> Result<()>;
    /// `properties.teleportLocation = location`.
    fn teleport(&mut self, p: &Self::P, location: Loc) -> Result<()>;
    /// `packetDispatch.sendMessage(text)`.
    fn dispatch_message(&mut self, p: &Self::P, text: &str) -> Result<()>;
    /// `player.sendMessage(text)`.
    fn send_message(&mut self, p: &Self::P, text: &str) -> Result<()>;
    /// `getLocks().isInteractionLocked()`.
    fn interaction_locked(&mut self, p: &Self::P) -> Result<bool>;
    /// `DeathTask.isDead(player)`.
    fn is_dead(&mut self, p: &Self::P) -> Result<bool>;
    /// `getSavedData().getGlobalData().hasSpokenToApprentice()`.
    fn spoken_to_apprentice(&mut self, p: &Self::P) -> Result<bool>;
    /// `getSavedData().getGlobalData().setApprentice(value)`.
    fn set_apprentice(&mut self, p: &Self::P, value: bool) -> Result<()>;
    /// `questRepository.getQuest(PRINCE_ALI_RESCUE).getStage(player)`.
    fn quest_stage(&mut self, p: &Self::P) -> Result<i32>;
    /// `quest.setStage(player, stage)`.
    fn set_quest_stage(&mut self, p: &Self::P, stage: i32) -> Result<()>;
    /// ContentAPI `hasRequirement(player, PRINCE_ALI_RESCUE)` (message true).
    fn has_requirement(&mut self, p: &Self::P) -> Result<bool>;
    /// ContentAPI `handleAutowalkDoor(player, gate)` (its answer unread).
    fn autowalk_door(&mut self, p: &Self::P, gate: i32, at: Loc) -> Result<()>;

    // Entities.
    fn animate(&mut self, who: &Actor<Self::P, Self::N>, id: i32) -> Result<()>;
    /// `graphics(new Graphics(id, height, delay))`.
    fn graphics(&mut self, who: &Actor<Self::P, Self::N>, graphic: [i32; 3]) -> Result<()>;
    /// `face(entity)`.
    fn face(
        &mut self,
        who: &Actor<Self::P, Self::N>,
        target: Option<&Actor<Self::P, Self::N>>,
    ) -> Result<()>;
    /// `faceTemporary(entity, ticks)`.
    fn face_temporary(
        &mut self,
        who: &Actor<Self::P, Self::N>,
        target: &Actor<Self::P, Self::N>,
        ticks: i32,
    ) -> Result<()>;
    /// `sendChat(text)`.
    fn send_chat(&mut self, who: &Actor<Self::P, Self::N>, text: &str) -> Result<()>;
    /// `Projectile.create(npc, player, graphic).send()`.
    fn projectile(&mut self, npc: &Self::N, id: i32, p: &Self::P, graphic: i32) -> Result<()>;
    /// `GameWorld.getPulser().submit(pulse)`.
    fn submit(&mut self, pulse: Pulse<Self::P, Self::N>) -> Result<()>;
    /// `RandomFunction.RANDOM.nextInt(bound)`.
    fn next_int(&mut self, bound: i32) -> Result<i32>;

    // The elementals.
    /// `RegionManager.getLocalPlayers(location)`.
    fn local_players(&mut self, at: Loc) -> Result<Vec<Self::P>>;
    /// `CombatSwingHandler.isProjectileClipped(npc, player, false)`.
    fn projectile_clipped(&mut self, npc: &Self::N, id: i32, p: &Self::P) -> Result<bool>;
    /// `super.configure()` (AbstractNPC's).
    fn base_configure(&mut self, npc: &Self::N, id: i32) -> Result<()>;
    /// `configureMovementPath(path)`.
    fn movement_path(&mut self, npc: &Self::N, id: i32, path: &[Loc]) -> Result<()>;
    fn set_walks(&mut self, npc: &Self::N, id: i32, walks: bool) -> Result<()>;
    /// `super.tick()` (NPC.tick).
    fn base_tick(&mut self, npc: &Self::N, id: i32) -> Result<()>;
    /// The NPC's `location` field.
    fn npc_location(&mut self, npc: &Self::N) -> Result<Option<Loc>>;
    /// `getDirection()`.
    fn npc_direction(&mut self, npc: &Self::N) -> Result<Option<Direction>>;

    // Dialogues.
    /// `DialogueInterpreter.open(key, args...)`.
    fn open_dialogue(&mut self, p: &Self::P, key: i32, args: &[i32]) -> Result<bool>;
    /// `interpreter.sendDialogues(entity or id, expression, messages)`.
    fn send_dialogues(
        &mut self,
        p: &Self::P,
        who: Speaker,
        expression: Option<Expr>,
        lines: &[&str],
    ) -> Result<()>;
    /// `interpreter.sendDialogue(messages)`.
    fn send_dialogue(&mut self, p: &Self::P, lines: &[&str]) -> Result<()>;
    /// `interpreter.sendOptions(title, options)`.
    fn send_options(&mut self, p: &Self::P, title: &str, options: &[&str]) -> Result<()>;
    /// `interpreter.sendItemMessage(item, messages)`.
    fn send_item_message(&mut self, p: &Self::P, item: i32, lines: &[&str]) -> Result<()>;
    /// `interpreter.close()` (DialoguePlugin.end).
    fn close(&mut self, p: &Self::P) -> Result<()>;
}

/// `GardenObjectsPlugin.defineListeners()`.
pub fn define_listeners<H: Host + ?Sized>(h: &mut H) -> Result<()> {
    // SqirkJuicePlugin().newInstance(null).
    h.use_handler(PESTLE, ITEM_TYPE, &FRUITS)?;
    // SqirkMakingDialogue().init().
    h.add_dialogue(SQIRK_DIALOGUE, Dialogue::SqirkMaking)?;
    // ClassScanner.definePlugin(SorceressGardenObject()).
    h.define_plugin("SorceressGardenObject")?;
    for s in &SEASONS {
        h.scenery_handler(s.gate, "option:open", "SorceressGardenObject")?;
    }
    for (ids, kind, option, handler) in listeners() {
        for id in ids {
            h.on(id, kind, option, handler)?;
        }
    }
    Ok(())
}

/// `SorceressApprenticePlugin.newInstance(arg)`.
pub fn apprentice_new_instance<H: Host + ?Sized>(h: &mut H) -> Result<()> {
    h.npc_handler(APPRENTICE, "option:teleport", "SorceressApprenticePlugin")?;
    h.scenery_handler(
        APPRENTICE_LADDER,
        "option:climb-up",
        "SorceressApprenticePlugin",
    )?;
    h.define_plugin("SorceressApprenticeDialogue")?;
    h.add_dialogue(APPRENTICE, Dialogue::Apprentice)
}

/// A dialogue class's `init()` (the class scan's DIALOGUE branch).
pub fn init_dialogue<H: Host + ?Sized>(h: &mut H, dialogue: Dialogue) -> Result<()> {
    for &id in dialogue.ids() {
        h.add_dialogue(id, dialogue)?;
    }
    Ok(())
}

/// A `defineListeners` handler on its scenery.
pub fn handle<H: Host + ?Sized>(h: &mut H, handler: Handler, p: &H::P, node: i32) -> Result<bool> {
    match handler {
        Handler::PickFruit => {
            if let Some(index) = SEASONS.iter().position(|s| s.tree == node) {
                let def = &SEASONS[index];
                h.lock(p)?;
                h.logout_listener(p, "garden", Logout(def.respawn))?;
                h.animate(&Actor::Player(p.clone()), 2280)?;
                h.add_experience(p, THIEVING, def.exp)?;
                h.add_experience(p, FARMING, def.farm_exp)?;
                h.submit(Pulse::new(
                    2,
                    PulseKind::Fruit {
                        p: p.clone(),
                        season: index,
                        counter: 0,
                    },
                ))?;
            }
            Ok(true)
        }
        Handler::DrinkFrom => {
            h.lock(p)?;
            h.submit(Pulse::new(
                1,
                PulseKind::Fountain {
                    p: p.clone(),
                    counter: 0,
                },
            ))?;
            Ok(true)
        }
        Handler::Search => {
            if h.free_slots(p)? < 1 {
                h.send_message(
                    p,
                    "You don't have enough space in your inventory to take a beer glass.",
                )?;
            } else {
                h.send_message(p, "You take an empty beer glass off the shelves.")?;
                h.add(p, BEER_GLASS, 1)?;
            }
            Ok(true)
        }
        Handler::PickHerb => {
            if let Some(index) = HERBS.iter().position(|d| d.id == node) {
                // handleElementalGarden.
                let def = &HERBS[index];
                h.lock(p)?;
                h.logout_listener(p, "garden", Logout(def.respawn))?;
                h.animate(&Actor::Player(p.clone()), 827)?;
                h.add_experience(p, FARMING, def.exp)?;
                h.submit(Pulse::new(
                    2,
                    PulseKind::Herb {
                        p: p.clone(),
                        herb: index,
                        counter: 0,
                    },
                ))?;
            }
            Ok(true)
        }
    }
}

/// A logout listener of this content: `p.location = respawn`.
pub fn logout<H: Host + ?Sized>(h: &mut H, p: &H::P, listener: Logout) -> Result<()> {
    h.set_location(p, listener.0)
}

/// `SorceressGardenObject.handle(player, node, option)`.
pub fn gate<H: Host + ?Sized>(h: &mut H, p: &H::P, id: i32, at: Loc) -> Result<bool> {
    if let Some(def) = for_gate(id) {
        if h.static_level(p, THIEVING)? < def.level {
            let text = format!(
                "You need Thieving level of {} to pick the lock of this gate.",
                def.level
            );
            h.send_item_message(p, 10692, &[&text])?;
            return Ok(true);
        }
        h.autowalk_door(p, id, at)?;
    }
    Ok(true)
}

/// `SorceressApprenticePlugin.handle(player, node, option)` (the NPC's
/// "teleport"; the ladder's "climb-up" does nothing).
pub fn apprentice_option<H: Host + ?Sized>(
    h: &mut H,
    p: &H::P,
    npc: Option<(&H::N, i32)>,
    option: &str,
) -> Result<bool> {
    if option == "teleport" {
        let (npc, id) = npc.ok_or(Error::Cast)?;
        if h.spoken_to_apprentice(p)? {
            teleport(h, npc, id, p)?;
        } else {
            h.send_dialogues(
                p,
                Speaker::Npc(id),
                None,
                &["I can't do that now, I'm far too busy sweeping."],
            )?;
        }
    }
    Ok(true)
}

/// `SorceressApprenticeDialogue.teleport(npc, player)`.
pub fn teleport<H: Host + ?Sized>(h: &mut H, npc: &H::N, id: i32, p: &H::P) -> Result<()> {
    if !h.has_requirement(p)? {
        return Ok(());
    }
    let me = Actor::Npc(npc.clone(), id);
    h.face_temporary(&me, &Actor::Player(p.clone()), 4)?;
    h.graphics(&me, [108, 0, 0])?;
    h.lock(p)?;
    h.projectile(npc, id, p, 109)?;
    h.send_chat(&me, "Senventior Disthinte Molesko!")?;
    h.submit(Pulse::new(
        1,
        PulseKind::Apprentice {
            p: p.clone(),
            counter: 0,
        },
    ))
}

/// `SqirkJuicePlugin.handle(event)`: the used fruit on the pestle.
pub fn juice<H: Host + ?Sized>(h: &mut H, p: &H::P, used: i32) -> Result<bool> {
    let Some(def) = for_fruit(used) else {
        return Ok(true);
    };
    let amt = h.amount(p, used)?;
    if !h.contain_items(p, &[BEER_GLASS])? {
        h.open_dialogue(p, SQIRK_DIALOGUE, &[0])?;
        return Ok(true);
    }
    if amt < def.fruit_amt {
        h.open_dialogue(p, SQIRK_DIALOGUE, &[1, used])?;
        return Ok(true);
    }
    h.animate(&Actor::Player(p.clone()), 364)?;
    h.add_experience(p, COOKING, 5.0)?;
    h.remove(p, used, def.fruit_amt)?;
    h.remove(p, BEER_GLASS, 1)?;
    h.add(p, def.juice, 1)?;
    let text = format!("You squeeze {} sq'irks into an empty glass.", def.fruit_amt);
    h.send_dialogue(p, &[&text])?;
    Ok(true)
}

/// `SorceressElementalNPC.configure()`.
pub fn configure<H: Host + ?Sized>(h: &mut H, npc: &H::N, id: i32) -> Result<()> {
    h.base_configure(npc, id)?;
    if let Some(path) = elemental_path(id) {
        h.movement_path(npc, id, path)?;
        h.set_walks(npc, id, true)?;
    }
    Ok(())
}

/// `SorceressElementalNPC.canTeleport(t)`.
pub fn can_teleport<H: Host + ?Sized>(h: &mut H, npc: &H::N, t: &H::P) -> Result<bool> {
    let direction = h.npc_direction(npc)?;
    let me = |h: &mut H| -> Result<Loc> { h.npc_location(npc)?.ok_or(Error::Null) };
    // Each clause reads the target's location again, as the original's
    // `t.getLocation()` calls do, and stops at the first false.
    if direction == Some(Direction::East) {
        let dx = h.location(t)?[0] - me(h)?[0];
        if dx < 4 {
            let dx = h.location(t)?[0] - me(h)?[0];
            if dx > -1 {
                let dy = h.location(t)?[1] - me(h)?[1];
                if dy == 0 {
                    return Ok(true);
                }
            }
        }
    }
    if direction == Some(Direction::West) {
        let dx = me(h)?[0] - h.location(t)?[0];
        if dx < 4 {
            let dx = me(h)?[0] - h.location(t)?[0];
            if dx > -1 {
                let dy = h.location(t)?[1] - me(h)?[1];
                if dy == 0 {
                    return Ok(true);
                }
            }
        }
    }
    if direction == Some(Direction::North) {
        let dy = h.location(t)?[1] - me(h)?[1];
        if dy < 4 {
            let dy = h.location(t)?[1] - me(h)?[1];
            if dy > -1 {
                let dx = h.location(t)?[0] - me(h)?[0];
                if dx == 0 {
                    return Ok(true);
                }
            }
        }
    }
    if direction == Some(Direction::South) {
        let dy = me(h)?[1] - h.location(t)?[1];
        if dy < 4 {
            let dy = me(h)?[1] - h.location(t)?[1];
            if dy > -1 {
                let dx = h.location(t)?[0] - me(h)?[0];
                if dx == 0 {
                    return Ok(true);
                }
            }
        }
    }
    Ok(false)
}

/// `SorceressElementalNPC.tick()`.
pub fn tick<H: Host + ?Sized>(h: &mut H, npc: &H::N, id: i32) -> Result<()> {
    h.base_tick(npc, id)?;
    let at = h.npc_location(npc)?.ok_or(Error::Null)?;
    for p in h.local_players(at)? {
        if !h.active(&p)?
            || h.interaction_locked(&p)?
            || h.is_dead(&p)?
            || !can_teleport(h, npc, &p)?
            || !h.projectile_clipped(npc, id, &p)?
        {
            continue;
        }
        h.animate(&Actor::Npc(npc.clone(), id), 5803)?;
        send_teleport(h, npc, id, &p)?;
    }
    Ok(())
}

/// `SorceressElementalNPC.sendTeleport(player)`.
pub fn send_teleport<H: Host + ?Sized>(h: &mut H, npc: &H::N, id: i32, p: &H::P) -> Result<()> {
    h.lock(p)?;
    h.submit(Pulse::new(
        1,
        PulseKind::Elemental {
            npc: npc.clone(),
            id,
            p: p.clone(),
            delay: 0,
        },
    ))
}

/// One open dialogue plugin: its class, `stage`, `npc` and the fields of
/// its own.
#[derive(Clone, Debug, PartialEq)]
pub struct Talk<N> {
    pub dialogue: Dialogue,
    pub stage: i32,
    pub npc: Option<(N, i32)>,
    /// OsmanDialogue's `quest` (set by `open` after the NPC's cast) and
    /// `itemCount`.
    pub quest: bool,
    pub item_count: i32,
    /// SqirkMakingDialogue's `dialogueId` and `definition` (a season).
    pub dialogue_id: i32,
    pub definition: Option<usize>,
}

impl<N: Clone> Talk<N> {
    pub fn new(dialogue: Dialogue) -> Self {
        Self {
            dialogue,
            stage: 0,
            npc: None,
            quest: false,
            item_count: 0,
            dialogue_id: 0,
            definition: None,
        }
    }

    /// `npc(messages)`: the NPC field speaking, or the first id without
    /// one; FRIENDLY for ids up to 8591.
    fn npc<H: Host<N = N> + ?Sized>(&self, h: &mut H, p: &H::P, lines: &[&str]) -> Result<()> {
        let (who, id) = match &self.npc {
            None => {
                let id = self.dialogue.ids()[0];
                (Speaker::Id(id), id)
            }
            Some((_, id)) => (Speaker::Npc(*id), *id),
        };
        let expr = if id > 8591 {
            Expr::OldNormal
        } else {
            Expr::Friendly
        };
        h.send_dialogues(p, who, Some(expr), lines)
    }
    fn player<H: Host<N = N> + ?Sized>(&self, h: &mut H, p: &H::P, lines: &[&str]) -> Result<()> {
        h.send_dialogues(p, Speaker::Player, None, lines)
    }
    /// `interpreter.sendDialogues(npc, expression, ...)` with the NPC field
    /// (null: a NullPointerException in the speaker's read).
    fn with_npc<H: Host<N = N> + ?Sized>(
        &self,
        h: &mut H,
        p: &H::P,
        expr: Option<Expr>,
        lines: &[&str],
    ) -> Result<()> {
        let id = self.npc.as_ref().map(|(_, id)| *id).ok_or(Error::Null)?;
        h.send_dialogues(p, Speaker::Npc(id), expr, lines)
    }
    fn options<H: Host<N = N> + ?Sized>(
        &self,
        h: &mut H,
        p: &H::P,
        options: &[&str],
    ) -> Result<()> {
        h.send_options(p, "Select an Option", options)
    }
    fn end<H: Host<N = N> + ?Sized>(&self, h: &mut H, p: &H::P) -> Result<()> {
        h.close(p)
    }

    /// `open(args)`.
    pub fn open<H: Host<N = N> + ?Sized>(
        &mut self,
        h: &mut H,
        p: &H::P,
        args: &[Arg<N>],
    ) -> Result<bool> {
        if self.dialogue == Dialogue::SqirkMaking {
            return self.sqirk_open(h, p, args);
        }
        // `npc = (NPC) args[0]`.
        match args.first() {
            Some(Arg::Npc(n, id)) => self.npc = Some((n.clone(), *id)),
            Some(_) => return Err(Error::Cast),
            None => return Err(Error::Index),
        }
        match self.dialogue {
            Dialogue::DelMonty => {
                self.player(h, p, &["Hey kitty!"])?;
                self.stage = 1;
            }
            Dialogue::Sorceress => {
                self.npc(h, p, &["What are you doing in my house?"])?;
                self.stage = 0;
            }
            Dialogue::Apprentice => {
                if h.spoken_to_apprentice(p)? {
                    h.send_dialogues(
                        p,
                        Speaker::Player,
                        Some(Expr::HalfGuilty),
                        &[
                            "Hey apprentice, do you want to try out",
                            "your teleport skills again?",
                        ],
                    )?;
                    self.stage = 0;
                } else {
                    self.player(h, p, &["Hello. What are you doing?"])?;
                    self.stage = 10;
                }
            }
            Dialogue::Osman => return self.osman_open(h, p),
            Dialogue::SqirkMaking => unreachable!(),
        }
        Ok(true)
    }

    /// `handle(interfaceId, buttonId)`.
    pub fn handle<H: Host<N = N> + ?Sized>(
        &mut self,
        h: &mut H,
        p: &H::P,
        button: i32,
    ) -> Result<bool> {
        match self.dialogue {
            Dialogue::DelMonty => {
                // `case 100` and `default` send the same line.
                let line = if self.stage == 100 {
                    "Meow."
                } else {
                    "\"Meow.\""
                };
                self.with_npc(h, p, Some(Expr::HalfGuilty), &[line])?;
                self.stage = 0;
            }
            Dialogue::Sorceress => self.sorceress_handle(h, p, button)?,
            Dialogue::Apprentice => self.apprentice_handle(h, p, button)?,
            Dialogue::SqirkMaking => self.sqirk_handle(h, p)?,
            Dialogue::Osman => self.osman_handle(h, p, button)?,
        }
        Ok(true)
    }

    fn sqirk_open<H: Host<N = N> + ?Sized>(
        &mut self,
        h: &mut H,
        p: &H::P,
        args: &[Arg<N>],
    ) -> Result<bool> {
        // `dialogueId = args[0] as Int`.
        self.dialogue_id = match args.first() {
            Some(Arg::Int(v)) => *v,
            Some(_) => return Err(Error::Cast),
            None => return Err(Error::Index),
        };
        match self.dialogue_id {
            0 => h.send_dialogues(
                p,
                Speaker::Player,
                Some(Expr::Thinking),
                &[
                    "I should get an empty beer glass to",
                    "hold the juice before I squeeze the fruit.",
                ],
            )?,
            1 => {
                let fruit = match args.get(1) {
                    Some(Arg::Int(v)) => *v,
                    Some(_) => return Err(Error::Cast),
                    None => return Err(Error::Index),
                };
                self.definition = SEASONS.iter().position(|s| s.fruit == fruit);
                if self.definition.is_none() {
                    self.end(h, p)?;
                }
                h.send_dialogues(
                    p,
                    Speaker::Player,
                    Some(Expr::Thinking),
                    &[
                        "I think I should wait till I have",
                        "enough fruits to make a full glass.",
                    ],
                )?;
            }
            _ => {}
        }
        self.stage = 0;
        Ok(true)
    }

    fn sqirk_handle<H: Host<N = N> + ?Sized>(&mut self, h: &mut H, p: &H::P) -> Result<()> {
        match self.dialogue_id {
            0 => self.end(h, p)?,
            1 => match self.stage {
                0 => {
                    let def = &SEASONS[self.definition.ok_or(Error::Null)?];
                    let text = format!(
                        "You need {} sq'irks of this kind to fill a glass of juice.",
                        def.fruit_amt
                    );
                    h.send_dialogue(p, &[&text])?;
                    self.stage = 1;
                }
                1 => self.end(h, p)?,
                _ => {}
            },
            _ => {}
        }
        Ok(())
    }

    fn sorceress_handle<H: Host<N = N> + ?Sized>(
        &mut self,
        h: &mut H,
        p: &H::P,
        button: i32,
    ) -> Result<()> {
        match self.stage {
            0 => {
                self.options(
                    h,
                    p,
                    &[
                        "None of your business!",
                        "I'm here to kill you!",
                        "Can I have some sq'irks please?",
                        "I'm just passing by.",
                    ],
                )?;
                self.stage = 1;
            }
            1 => match button {
                1 => {
                    h.send_dialogues(
                        p,
                        Speaker::Player,
                        Some(Expr::Furious),
                        &["None of your business!"],
                    )?;
                    self.stage = 10;
                }
                2 => {
                    self.player(h, p, &["I'm here to kill you!"])?;
                    self.stage = 20;
                }
                3 => {
                    self.player(h, p, &["Can I have some sq'irks please?"])?;
                    self.stage = 30;
                }
                4 => {
                    self.player(h, p, &["I'm just passing by."])?;
                    self.stage = 40;
                }
                _ => {}
            },
            10 => {
                self.player(h, p, &["I go where I like and do what I like."])?;
                self.stage = 11;
            }
            11 => {
                self.npc(h, p, &["Not in my house. Be gone!"])?;
                self.stage = 12;
            }
            12 | 21 => {
                self.end(h, p)?;
                self.tele(h, p)?;
            }
            20 => {
                self.npc(h, p, &["I think not!"])?;
                self.stage = 21;
            }
            30 => {
                self.npc(h, p, &["What do you want them for?"])?;
                self.stage = 31;
            }
            31 => {
                self.player(h, p, &["Someone asked me to bring them some."])?;
                self.stage = 32;
            }
            32 => {
                self.npc(h, p, &["Who?"])?;
                self.stage = 33;
            }
            33 => {
                self.player(
                    h,
                    p,
                    &[
                        "<col=0000FF>You find yourself compelled to answer truthfully:</col>",
                        "Osman.",
                    ],
                )?;
                self.stage = 34;
            }
            34 => {
                self.npc(
                    h,
                    p,
                    &[
                        "In that case I'm sorry, you can't. I have had a falling",
                        "out with him recently and would rather not oblige him.",
                    ],
                )?;
                self.stage = 35;
            }
            35 | 40 => self.end(h, p)?,
            _ => {}
        }
        Ok(())
    }

    /// SorcceresDialouge.tele().
    fn tele<H: Host<N = N> + ?Sized>(&mut self, h: &mut H, p: &H::P) -> Result<()> {
        let (npc, id) = self.npc.clone().ok_or(Error::Null)?;
        h.send_chat(&Actor::Npc(npc, id), "Be gone intruder!")?;
        h.lock(p)?;
        h.submit(Pulse::new(2, PulseKind::Expel { p: p.clone() }))
    }

    fn apprentice_handle<H: Host<N = N> + ?Sized>(
        &mut self,
        h: &mut H,
        p: &H::P,
        button: i32,
    ) -> Result<()> {
        let s = self.stage;
        match s {
            0 => {
                h.send_dialogues(
                    p,
                    Speaker::Npc(self.npc_id()?),
                    Some(Expr::HalfGuilty),
                    &[
                        "Okay, here goes - and remember, to",
                        "return just drink from the fountain.",
                    ],
                )?;
                self.stage = 1;
            }
            1 | 145 => {
                if s == 145 {
                    h.set_apprentice(p, true)?;
                }
                let (npc, id) = self.npc.clone().ok_or(Error::Null)?;
                teleport(h, &npc, id, p)?;
                self.end(h, p)?;
            }
            10 => {
                self.npc(
                    h,
                    p,
                    &[
                        "Cleaning, cleaning, always cleaning. This apprenticeship",
                        "isn't all that it was cracked up to be.",
                    ],
                )?;
                self.stage = 11;
            }
            11 => {
                self.player(h, p, &["Whose apprentice are you?"])?;
                self.stage = 12;
            }
            12 => {
                self.npc(
                    h,
                    p,
                    &[
                        "Oh, Aadeela, the sorceress upstairs, said she'd teach me",
                        "magic, she did. And here I am scrubbing floors without",
                        "a spell to help me.",
                    ],
                )?;
                self.stage = 13;
            }
            13 => {
                self.options(
                    h,
                    p,
                    &[
                        "I could cast a Water Blast or a Wind Blast spell?",
                        "Surely there must be upsides to the task?",
                    ],
                )?;
                self.stage = 14;
            }
            14 => match button {
                1 => {
                    self.player(
                        h,
                        p,
                        &[
                            "I could cast a Water Blast or a Wind Blast spell to",
                            "hurry things along if you'd like?",
                        ],
                    )?;
                    self.stage = 110;
                }
                2 => {
                    self.player(h, p, &["Surely there must be upsides to the task?"])?;
                    self.stage = 120;
                }
                _ => {}
            },
            110 => {
                self.npc(
                    h,
                    p,
                    &[
                        "No, no, she'd kill me or worse if she knew I was using",
                        "Magic to do chores. Her last apprentice - well I'd",
                        "rather not say.",
                    ],
                )?;
                self.stage = 111;
            }
            111 => {
                self.player(h, p, &["Oh go on, what happend to them?"])?;
                self.stage = 112;
            }
            112 => {
                self.npc(h, p, &["They say she turned them into little spiders."])?;
                self.stage = 113;
            }
            113 => {
                self.player(h, p, &["Oh, that's too bad. I had better leave you to it."])?;
                self.stage = 114;
            }
            114 | 125 | 141 => self.end(h, p)?,
            120 => {
                self.npc(
                    h,
                    p,
                    &[
                        "Nope. Clean this, clean that. When I'm finished cleaning",
                        "here I have to go help out in the garden.",
                    ],
                )?;
                self.stage = 121;
            }
            121 => {
                self.player(h, p, &["What garden?"])?;
                self.stage = 122;
            }
            122 => {
                self.npc(h, p, &["Oh, I shouldn't have told you."])?;
                self.stage = 123;
            }
            123 => {
                self.options(
                    h,
                    p,
                    &[
                        "You're right, you shouldn't have.",
                        "Oh, you can talk to me. I can see you're having a bad day.",
                    ],
                )?;
                self.stage = 124;
            }
            124 => match button {
                1 => {
                    self.player(h, p, &["You're right, you shouldn't have."])?;
                    self.stage = 125;
                }
                2 => {
                    self.player(
                        h,
                        p,
                        &[
                            "Oh, you can talk to me. I can see you're having a bad",
                            "day.",
                        ],
                    )?;
                    self.stage = 126;
                }
                _ => {}
            },
            126 => {
                self.npc(h, p, &["You know you're right. Nobody listens to me."])?;
                self.stage = 127;
            }
            127 => {
                self.player(h, p, &["A sympathetic ear can do wonders."])?;
                self.stage = 128;
            }
            128 => {
                self.npc(
                    h,
                    p,
                    &[
                        "Yes, if I just let my frustrations out, I'd feel a lot",
                        "better. Now what was I saying?",
                    ],
                )?;
                self.stage = 129;
            }
            129 => {
                self.player(h, p, &["You mentioned something about the garden."])?;
                self.stage = 130;
            }
            130 => {
                self.npc(h, p, &["Oh yeah, the dreadful garden of hers."])?;
                self.stage = 131;
            }
            131 => {
                self.player(h, p, &["Where is it?"])?;
                self.stage = 132;
            }
            132 => {
                self.npc(h, p, &["Oh, it's nowhere."])?;
                self.stage = 133;
            }
            133 => {
                self.player(h, p, &["What do you mean?"])?;
                self.stage = 134;
            }
            134 => {
                self.npc(
                    h,
                    p,
                    &[
                        "Well it's here, but not really. You see the sorceress is",
                        "trying out some new type of compression magic.",
                    ],
                )?;
                self.stage = 135;
            }
            135 => {
                self.player(
                    h,
                    p,
                    &["Oh, that sounds interesting - so how does it work?"],
                )?;
                self.stage = 136;
            }
            136 => {
                self.npc(
                    h,
                    p,
                    &[
                        "It would take too long to explain and, to be honest, I",
                        "don't really understand how it works.",
                    ],
                )?;
                self.stage = 137;
            }
            137 => {
                self.player(
                    h,
                    p,
                    &["Fair enough, but tell me, how do you get to the", "garden?"],
                )?;
                self.stage = 138;
            }
            138 => {
                self.npc(h, p, &["By magic! The sorceress did teach me one spell."])?;
                self.stage = 139;
            }
            139 => {
                self.options(
                    h,
                    p,
                    &[
                        "Wow, cast the spell on me. It will be good Magic training for you.",
                        "Oh, that's nice. Well it's been great talking to you.",
                    ],
                )?;
                self.stage = 140;
            }
            140 => match button {
                1 => {
                    self.player(
                        h,
                        p,
                        &[
                            "Wow, cast the spell on me. It will be good Magic",
                            "training for you.",
                        ],
                    )?;
                    self.stage = 142;
                }
                2 => {
                    self.player(
                        h,
                        p,
                        &["Oh, that's nice. Well it's been great", "talking to you."],
                    )?;
                    self.stage = 141;
                }
                _ => {}
            },
            142 => {
                self.npc(h, p, &["You wouldn't mind?"])?;
                self.stage = 143;
            }
            143 => {
                self.player(h, p, &["Of course not. I'd be glad to help."])?;
                self.stage = 144;
            }
            144 => {
                self.npc(
                    h,
                    p,
                    &[
                        "Okay, here goes! Remember, to return, just drink from",
                        "the fountain.",
                    ],
                )?;
                self.stage = 145;
            }
            _ => {}
        }
        Ok(())
    }

    fn npc_id(&self) -> Result<i32> {
        self.npc.as_ref().map(|(_, id)| *id).ok_or(Error::Null)
    }
}

mod osman;
