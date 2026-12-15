//! Barbarian pyre ships (`content/region/kandarin/handlers/PyreSiteListener.kt`):
//! the pyre site's (25286) "construct" with its checks, the ritual's queued
//! script (the carved log and the boat replacing each other beside the site,
//! the logs and bones taken, the Crafting and Firemaking experience, the
//! spirit, the reward and the prayer bonus charges), the site's destination
//! override, and the two spirits' NPC classes (FerociousBarbarianNPC's tick,
//! `isAttackable` and `finalizeDeath`; PeacefulBarbarianNPC has no override).
//!
//! A ritual's fields (the bones, the site, the log type, the axe and the two
//! holders) are a [`Ritual`] the host keeps with the queued script and hands
//! back to [`ritual`] at each stage. `usedLocations` (the listener's static
//! list) is [`Host::used_locations`].
//!
//! Corpus: `fixtures/pyre-site` (`cargo xtask pyre-site-oracle`).

/// A tile: x, y, plane.
pub type Loc = [i32; 3];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// A NullPointerException.
    Null,
    /// `Direction.get`'s IllegalArgumentException.
    IllegalArgument(String),
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

pub const LISTENER_CLASS: &str = "content.region.kandarin.handlers.PyreSiteListener";
pub const FEROCIOUS_CLASS: &str = "content.region.kandarin.handlers.FerociousBarbarianNPC";
pub const PEACEFUL_CLASS: &str = "content.region.kandarin.handlers.PeacefulBarbarianNPC";
/// The "construct" lambda and the destination override's.
pub const CONSTRUCT_LAMBDA: &str =
    "content.region.kandarin.handlers.PyreSiteListener$defineListeners$1";
pub const DEST_LAMBDA: &str = "content.region.kandarin.handlers.PyreSiteListener$defineListeners$2";
/// The ritual's queued script.
pub const RITUAL_SCRIPT: &str = "content.region.kandarin.handlers.PyreSiteListener$ritual$1";

/// `Scenery.PYRE_SITE_25286`.
pub const PYRE_SITE: i32 = 25286;
pub const CARVED_LOG_A: i32 = 25288;
pub const CARVED_LOG_B: i32 = 25289;
/// `PYRE_BOAT_25290` to `PYRE_BOAT_25294`.
pub const PYRE_BOATS: [i32; 5] = [25290, 25291, 25292, 25293, 25294];
pub const CHEWED_BONES: i32 = 11338;
pub const MANGLED_BONES: i32 = 11337;
pub const TINDERBOX: i32 = 590;
/// `FiremakingListener.bows`.
pub const BOWS: [i32; 12] = [841, 839, 843, 845, 849, 847, 853, 851, 857, 855, 861, 859];
pub const DRAGON_FULL_HELM: i32 = 11335;
pub const FEROCIOUS_SPIRIT: i32 = 752;
pub const PEACEFUL_SPIRIT: i32 = 754;
/// The peaceful spirit's animation, and the stage-4 delay's.
pub const SPIRIT_ANIM: i32 = 6724;

/// `BarbarianTraining.attributePyreShip`.
pub const ATTR_PYRE_SHIP: &str = "/save:barbtraining:pyreship";
/// `BarbarianTraining.attributePyrePrayerBonus`.
pub const ATTR_PRAYER_BONUS: &str = "/save:barbtraining:pyre-prayer-bonus";
/// `BarbarianTraining.attributeFerociousSpirit`.
pub const ATTR_FEROCIOUS: &str = "barbtraining:ferocious-spirit";

pub const CRAFTING: i32 = 12;
pub const WOODCUTTING: i32 = 8;
pub const FIREMAKING: i32 = 11;

/// `FremennikAchievementDiary.HardTasks.MAKE_BARBARIAN_PYRE_SHIP_ARCTIC_PINE`.
pub const ARCTIC_PINE_TASK: i32 = 4;

pub const IN_USE: &str = "This pyre site is in use currently.";
pub const NOT_STARTED: &str =
    "You must begin the relevant section of Otto Godblessed's barbarian training.";
pub const NO_BONES: &str = "You need chewed bones or mangled bones in order to do this.";
pub const NO_FIRE: &str = "You need a tinderbox or bow in order to do this.";
pub const NO_AXE: &str = "You will need some sort of woodcutting axe to carve the pyreship.";
pub const NO_LOGS: &str = "You don't have any logs.";
pub const SPIRIT_FIRST: &str = "You must defeat the barbarian spirit first.";
pub const LAID_TO_REST: [&str; 3] = [
    "The ancient barbarian is laid to rest. Your future prayer training is blessed,",
    "as his spirit ascends to a glorious afterlife. Spirits drop an object into your",
    "pack.",
];
pub const NOT_AFTER_YOU: &str = "It's not after you.";

/// The rewards: (item, minimum amount, chance rate) as `ChanceItem(id,
/// min, max, rate)`; the amount given is the item's, the minimum.
pub const REWARDS: [(i32, i32, f64); 22] = [
    (100, 2, 16.0),
    (11507, 1, 8.0),
    (11505, 1, 8.0),
    (11477, 1, 8.0),
    (11467, 1, 8.0),
    (11465, 1, 8.0),
    (11473, 1, 8.0),
    (11471, 1, 8.0),
    (11469, 1, 8.0),
    (11499, 1, 8.0),
    (11497, 1, 8.0),
    (11487, 1, 8.0),
    (11485, 1, 8.0),
    (560, 8, 36.0),
    (565, 4, 20.0),
    (9145, 5, 12.0),
    (867, 20, 12.0),
    (816, 20, 12.0),
    (9144, 10, 12.0),
    (892, 10, 12.0),
    (1602, 2, 16.0),
    (9419, 2, 12.0),
];

/// The woodcutting tools `SkillingTool.getHatchet` can answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    BronzeAxe,
    IronAxe,
    SteelAxe,
    BlackAxe,
    MithrilAxe,
    AdamantAxe,
    RuneAxe,
    DragonAxe,
    HatchetClass1,
    HatchetClass2,
    HatchetClass3,
    HatchetClass4,
    HatchetClass5,
    InfernoAdze,
}
impl Tool {
    /// `getAnimation(tool)`: the carving animation, none for the class
    /// hatchets and the inferno adze.
    pub fn animation(self) -> Option<i32> {
        Some(match self {
            Self::BronzeAxe => 3291,
            Self::IronAxe => 3290,
            Self::SteelAxe => 3289,
            Self::BlackAxe => 3288,
            Self::MithrilAxe => 3287,
            Self::AdamantAxe => 3286,
            Self::RuneAxe => 3285,
            Self::DragonAxe => 3292,
            _ => return None,
        })
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::BronzeAxe => "BRONZE_AXE",
            Self::IronAxe => "IRON_AXE",
            Self::SteelAxe => "STEEL_AXE",
            Self::BlackAxe => "BLACK_AXE",
            Self::MithrilAxe => "MITHRIL_AXE",
            Self::AdamantAxe => "ADAMANT_AXE",
            Self::RuneAxe => "RUNE_AXE",
            Self::DragonAxe => "DRAGON_AXE",
            Self::HatchetClass1 => "HATCHET_CLASS1",
            Self::HatchetClass2 => "HATCHET_CLASS2",
            Self::HatchetClass3 => "HATCHET_CLASS3",
            Self::HatchetClass4 => "HATCHET_CLASS4",
            Self::HatchetClass5 => "HATCHET_CLASS5",
            Self::InfernoAdze => "INFERNO_ADZE",
        }
    }
    pub fn named(name: &str) -> Option<Self> {
        [
            Self::BronzeAxe,
            Self::IronAxe,
            Self::SteelAxe,
            Self::BlackAxe,
            Self::MithrilAxe,
            Self::AdamantAxe,
            Self::RuneAxe,
            Self::DragonAxe,
            Self::HatchetClass1,
            Self::HatchetClass2,
            Self::HatchetClass3,
            Self::HatchetClass4,
            Self::HatchetClass5,
            Self::InfernoAdze,
        ]
        .into_iter()
        .find(|t| t.name() == name)
    }
}

/// PyreSiteListener's LogType, in declaration order: (log id, crafting
/// experience, firemaking experience, bonus charges). `level` is declared
/// but never read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogType {
    Normal,
    Achey,
    Oak,
    Willow,
    Teak,
    ArcticPine,
    Maple,
    Mahogany,
    Eucalyptus,
    Yew,
    Magic,
}
impl LogType {
    pub const ALL: [Self; 11] = [
        Self::Normal,
        Self::Achey,
        Self::Oak,
        Self::Willow,
        Self::Teak,
        Self::ArcticPine,
        Self::Maple,
        Self::Mahogany,
        Self::Eucalyptus,
        Self::Yew,
        Self::Magic,
    ];
    /// `log.logId` (Log's ids).
    pub fn log_id(self) -> i32 {
        match self {
            Self::Normal => 1511,
            Self::Achey => 2862,
            Self::Oak => 1521,
            Self::Willow => 1519,
            Self::Teak => 6333,
            Self::ArcticPine => 10810,
            Self::Maple => 1517,
            Self::Mahogany => 6332,
            Self::Eucalyptus => 12581,
            Self::Yew => 1515,
            Self::Magic => 1513,
        }
    }
    pub fn crafting_xp(self) -> f64 {
        match self {
            Self::Normal | Self::Achey => 10.0,
            Self::Oak => 15.0,
            Self::Willow => 22.5,
            Self::Teak => 26.2,
            Self::ArcticPine => 31.2,
            Self::Maple => 33.7,
            Self::Mahogany => 39.3,
            Self::Eucalyptus => 48.4,
            Self::Yew => 50.6,
            Self::Magic => 75.9,
        }
    }
    pub fn firemaking_xp(self) -> f64 {
        match self {
            Self::Normal | Self::Achey => 40.0,
            Self::Oak => 60.0,
            Self::Willow => 90.0,
            Self::Teak => 105.0,
            Self::ArcticPine => 125.0,
            Self::Maple => 135.0,
            Self::Mahogany => 157.5,
            Self::Eucalyptus => 193.5,
            Self::Yew => 202.5,
            Self::Magic => 303.8,
        }
    }
    pub fn bonus_charges(self) -> i32 {
        match self {
            Self::Normal | Self::Achey => 1,
            Self::Oak | Self::Willow => 2,
            Self::Teak | Self::ArcticPine | Self::Maple => 3,
            Self::Mahogany | Self::Eucalyptus | Self::Yew => 4,
            Self::Magic => 5,
        }
    }
}

/// A scenery's place: its tile, type and rotation (`Scenery.direction` is
/// `Direction.get(rotation)`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Site {
    pub location: Loc,
    pub kind: i32,
    pub rotation: i32,
}

/// `Direction.get(rotation)`'s steps.
pub fn direction_steps(rotation: i32) -> Result<(i32, i32)> {
    // NORTH_WEST 7, NORTH 0, NORTH_EAST 4, WEST 3, EAST 1, SOUTH_WEST 6,
    // SOUTH 2, SOUTH_EAST 5.
    Ok(match rotation {
        7 => (-1, 1),
        0 => (0, 1),
        4 => (1, 1),
        3 => (-1, 0),
        1 => (1, 0),
        6 => (-1, -1),
        2 => (0, -1),
        5 => (1, -1),
        other => {
            return Err(Error::IllegalArgument(format!(
                "Invalid direction value - {other}"
            )));
        }
    })
}

/// `Location.transform(dir, steps)`.
fn transform_dir(l: Loc, rotation: i32, steps: i32) -> Result<Loc> {
    let (dx, dy) = direction_steps(rotation)?;
    Ok([l[0] + dx * steps, l[1] + dy * steps, l[2]])
}

/// `Location.transform(dx, dy, dz)`: the plane is `(z + dz) % 4`.
fn transform(l: Loc, dx: i32, dy: i32, dz: i32) -> Loc {
    [l[0] + dx, l[1] + dy, (l[2] + dz) % 4]
}

/// `Location.withinDistance(other, dist)`: same plane, Euclidean.
pub fn within_distance(a: Loc, b: Loc, dist: i32) -> bool {
    if a[2] != b[2] {
        return false;
    }
    let (dx, dy) = (f64::from(a[0] - b[0]), f64::from(a[1] - b[1]));
    (dx * dx + dy * dy).sqrt() <= f64::from(dist)
}

/// `getLocation(ship)`: where the ship is built beside the site.
pub fn ship_location(site: &Site) -> Result<Loc> {
    let location = transform_dir(site.location, site.rotation, -2)?;
    let [x, y, _] = site.location;
    Ok(if x == 2507 || x == 2519 {
        transform(location, -1, 0, 0)
    } else if x == 2503 && y == 3498 {
        transform(location, -2, 0, 0)
    } else if x == 2503 {
        transform(location, -2, -1, 0)
    } else {
        location
    })
}

/// A ship scenery `replace` makes: `Scenery(newId, getLocation(ship), 10,
/// if (ship.location.x == 2503) 4 else 1)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ship {
    pub id: i32,
    pub location: Loc,
    pub kind: i32,
    pub rotation: i32,
}

/// A ritual's fields: the lambda's captures and its two holders.
#[derive(Clone, Debug, PartialEq)]
pub struct Ritual<N> {
    pub bones: i32,
    pub site: Site,
    pub log: LogType,
    pub tool: Tool,
    pub ship: Option<Ship>,
    pub spirit: Option<N>,
    pub southern: bool,
}

/// The world as the listener and the spirits see it.
pub trait Host {
    type P: Clone;
    /// An NPC.
    type N: Clone;
    fn attribute_int(&mut self, p: &Self::P, key: &str, default: i32) -> Result<i32>;
    fn set_attribute_int(&mut self, p: &Self::P, key: &str, value: i32) -> Result<()>;
    /// `getAttribute(player, attributeFerociousSpirit, null)`.
    fn ferocious_attribute(&mut self, p: &Self::P) -> Result<Option<Self::N>>;
    fn set_ferocious_attribute(&mut self, p: &Self::P, npc: &Self::N) -> Result<()>;
    fn remove_ferocious_attribute(&mut self, p: &Self::P) -> Result<()>;
    /// `inInventory(player, id)`.
    fn in_inventory(&mut self, p: &Self::P, id: i32) -> Result<bool>;
    /// `amountInInventory(player, id)`.
    fn amount_in_inventory(&mut self, p: &Self::P, id: i32) -> Result<i32>;
    /// `removeItem(player, Item(id))` from the inventory.
    fn remove_item(&mut self, p: &Self::P, id: i32) -> Result<bool>;
    fn add_item_or_drop(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<()>;
    fn send_dialogue(&mut self, p: &Self::P, text: &str) -> Result<()>;
    fn send_message(&mut self, p: &Self::P, text: &str) -> Result<()>;
    /// `SkillingTool.getHatchet(player)`.
    fn hatchet(&mut self, p: &Self::P) -> Result<Option<Tool>>;
    fn location(&mut self, p: &Self::P) -> Result<Loc>;
    /// PyreSiteListener's static `usedLocations`.
    fn used_locations(&mut self) -> &mut Vec<Loc>;
    /// `queueScript(player, 0, SOFT) { stage -> ritual }`.
    fn queue_ritual(&mut self, p: &Self::P, ritual: Ritual<Self::N>) -> Result<()>;
    fn delay_script(&mut self, p: &Self::P, ticks: i32) -> Result<bool>;
    fn stop_executing(&mut self, p: &Self::P) -> Result<bool>;
    fn lock(&mut self, p: &Self::P, ticks: i32) -> Result<()>;
    fn unlock(&mut self, p: &Self::P) -> Result<()>;
    fn animate(&mut self, p: &Self::P, anim: i32) -> Result<()>;
    /// `resetAnimator(player)`.
    fn reset_animator(&mut self, p: &Self::P) -> Result<()>;
    /// `Animation(id).duration`.
    fn animation_duration(&mut self, anim: i32) -> Result<i32>;
    fn reward_xp(&mut self, p: &Self::P, skill: i32, xp: f64) -> Result<()>;
    /// `SceneryBuilder.add(ship)`.
    fn scenery_add(&mut self, ship: &Ship) -> Result<()>;
    /// `SceneryBuilder.replace(old, new)`.
    fn scenery_replace(&mut self, old: &Ship, new: &Ship) -> Result<()>;
    /// `SceneryBuilder.remove(ship)`.
    fn scenery_remove(&mut self, ship: &Ship) -> Result<()>;
    /// `SceneryBuilder.add(Scenery(PYRE_SITE, site.location, type, rotation))`.
    fn scenery_add_site(&mut self, site: &Site) -> Result<()>;
    /// `getScenery(location)?.id`.
    fn scenery_id_at(&mut self, at: Loc) -> Result<Option<i32>>;
    /// `RandomFunction.roll(chance)`.
    fn roll(&mut self, chance: i32) -> Result<bool>;
    /// `RandomFunction.getChanceItem(rewards)`: the index chosen, if any.
    fn chance_item(&mut self, rates: &[f64]) -> Result<Option<usize>>;
    fn username(&mut self, p: &Self::P) -> Result<String>;
    fn send_news(&mut self, text: &str) -> Result<()>;
    /// `finishTask(player, FREMENNIK, HARD, task)`.
    fn finish_fremennik_hard(&mut self, p: &Self::P, task: i32) -> Result<()>;
    /// `PeacefulBarbarianNPC(754, at).init()`, then `face(player)` and
    /// `animate(Animation.create(6724))`.
    fn spawn_peaceful(&mut self, p: &Self::P, at: Loc) -> Result<Self::N>;
    /// `FerociousBarbarianNPC(752, at)` with its target, `init()` and
    /// `moveStep()`.
    fn spawn_ferocious(&mut self, p: &Self::P, at: Loc) -> Result<Self::N>;
    /// `npc.clear()`.
    fn npc_clear(&mut self, npc: &Self::N) -> Result<()>;
    /// `npc.isActive`.
    fn npc_active(&mut self, npc: &Self::N) -> Result<bool>;
    /// `npc.location`.
    fn npc_location(&mut self, npc: &Self::N) -> Result<Loc>;
    /// `player.isActive`.
    fn player_active(&mut self, p: &Self::P) -> Result<bool>;
    /// `properties.combatPulse.isAttacking`.
    fn npc_attacking(&mut self, npc: &Self::N) -> Result<bool>;
    /// `properties.combatPulse.attack(target)`.
    fn npc_attack(&mut self, npc: &Self::N, p: &Self::P) -> Result<()>;
}

/// The "construct" option on a pyre site (`on(PYRE_SITE, SCENERY,
/// "construct")`). Always handled.
pub fn construct<H: Host + ?Sized>(h: &mut H, p: &H::P, site: Site) -> Result<bool> {
    let used = h.used_locations().clone();
    for l in used {
        if within_distance(l, site.location, 3) {
            h.send_dialogue(p, IN_USE)?;
            return Ok(true);
        }
    }
    if h.attribute_int(p, ATTR_PYRE_SHIP, 0)? < 1 {
        h.send_dialogue(p, NOT_STARTED)?;
        return Ok(true);
    }
    if !h.in_inventory(p, CHEWED_BONES)? && !h.in_inventory(p, MANGLED_BONES)? {
        h.send_dialogue(p, NO_BONES)?;
        return Ok(true);
    }
    // anyInInventory(player, TINDERBOX, *bows): the first held answers.
    let mut lighter = false;
    for id in std::iter::once(TINDERBOX).chain(BOWS) {
        if h.in_inventory(p, id)? {
            lighter = true;
            break;
        }
    }
    if !lighter {
        h.send_dialogue(p, NO_FIRE)?;
        return Ok(true);
    }
    let Some(tool) = h.hatchet(p)? else {
        h.send_dialogue(p, NO_AXE)?;
        return Ok(true);
    };
    // LogType.getType: the first declared whose log is held.
    let mut log = None;
    for t in LogType::ALL {
        if h.in_inventory(p, t.log_id())? {
            log = Some(t);
            break;
        }
    }
    let Some(log) = log else {
        h.send_dialogue(p, NO_LOGS)?;
        return Ok(true);
    };
    if let Some(spirit) = h.ferocious_attribute(p)?
        && h.npc_active(&spirit)?
    {
        h.send_dialogue(p, SPIRIT_FIRST)?;
        return Ok(true);
    }
    start_ritual(h, p, site, log, tool)?;
    Ok(true)
}

/// `ritual(player, obj, logType, tool)` up to the queued script.
fn start_ritual<H: Host + ?Sized>(
    h: &mut H,
    p: &H::P,
    site: Site,
    log: LogType,
    tool: Tool,
) -> Result<()> {
    let bones = if h.in_inventory(p, CHEWED_BONES)? {
        CHEWED_BONES
    } else {
        MANGLED_BONES
    };
    h.used_locations().push(site.location);
    let at = h.location(p)?;
    let southern = within_distance(at, [2503, 3498, 0], 4);
    h.queue_ritual(
        p,
        Ritual {
            bones,
            site,
            log,
            tool,
            ship: None,
            spirit: None,
            southern,
        },
    )
}

/// The destination override: `node.location.transform(direction, 1)`.
pub fn destination(site: &Site) -> Result<Loc> {
    transform_dir(site.location, site.rotation, 1)
}

/// `replace(newId, ship, previousShip)`.
fn replace<H: Host + ?Sized>(
    h: &mut H,
    id: i32,
    site: &Site,
    previous: Option<Ship>,
) -> Result<Ship> {
    let ship = Ship {
        id,
        location: ship_location(site)?,
        kind: 10,
        rotation: if site.location[0] == 2503 { 4 } else { 1 },
    };
    match previous {
        None => h.scenery_add(&ship)?,
        Some(old) => h.scenery_replace(&old, &ship)?,
    }
    Ok(ship)
}

fn carve_anim<H: Host + ?Sized>(h: &mut H, p: &H::P, tool: Tool) -> Result<()> {
    if let Some(anim) = tool.animation() {
        h.animate(p, anim)?;
    }
    Ok(())
}

/// `getRandomItem(player)`: (item, amount).
fn random_item<H: Host + ?Sized>(h: &mut H, p: &H::P) -> Result<(i32, i32)> {
    if h.roll(256)? {
        let name = h.username(p)?;
        h.send_news(&format!(
            "{name} has just received a Dragon Full Helm from a pyre ship."
        ))?;
        return Ok((DRAGON_FULL_HELM, 1));
    }
    let rates: Vec<f64> = REWARDS.iter().map(|r| r.2).collect();
    // A null ChanceItem's `id` throws.
    let index = h.chance_item(&rates)?.ok_or(Error::Null)?;
    let (id, amount, _) = REWARDS.get(index).copied().ok_or(Error::Null)?;
    Ok((id, amount))
}

/// The ritual's queued script at `stage` (0 first).
pub fn ritual<H: Host + ?Sized>(
    h: &mut H,
    p: &H::P,
    r: &mut Ritual<H::N>,
    stage: i32,
) -> Result<bool> {
    match stage {
        0 => {
            h.lock(p, 30)?;
            // face(player, obj): a Scenery is neither a Location nor an
            // Entity, so nothing is faced.
            carve_anim(h, p, r.tool)?;
            r.ship = Some(replace(h, CARVED_LOG_A, &r.site, r.ship)?);
            h.delay_script(p, 4)
        }
        1 => {
            carve_anim(h, p, r.tool)?;
            r.ship = Some(replace(h, CARVED_LOG_B, &r.site, r.ship)?);
            h.delay_script(p, 4)
        }
        2 => {
            carve_anim(h, p, r.tool)?;
            r.ship = Some(replace(h, PYRE_BOATS[0], &r.site, r.ship)?);
            h.delay_script(p, 4)
        }
        3 => {
            r.ship = Some(replace(h, PYRE_BOATS[1], &r.site, r.ship)?);
            h.delay_script(p, 4)
        }
        4 => {
            if remove_if_enough(h, p, &[r.log.log_id(), r.bones])? {
                h.reset_animator(p)?;
                h.reward_xp(p, CRAFTING, r.log.crafting_xp())?;
                h.reward_xp(p, FIREMAKING, r.log.firemaking_xp())?;
                if r.bones == CHEWED_BONES {
                    let base = ship_location(&r.site)?;
                    let at = if r.southern {
                        transform(base, 2, 0, 0)
                    } else {
                        base
                    };
                    let spirit = h.spawn_peaceful(p, at)?;
                    r.spirit = Some(spirit);
                    for line in LAID_TO_REST {
                        h.send_message(p, line)?;
                    }
                    let (id, amount) = random_item(h, p)?;
                    h.add_item_or_drop(p, id, amount)?;
                    if h.attribute_int(p, ATTR_PYRE_SHIP, 0)? == 1 {
                        h.set_attribute_int(p, ATTR_PYRE_SHIP, 2)?;
                    }
                    let existing = h.attribute_int(p, ATTR_PRAYER_BONUS, 0)?;
                    h.set_attribute_int(
                        p,
                        ATTR_PRAYER_BONUS,
                        existing.wrapping_add(r.log.bonus_charges()),
                    )?;
                } else {
                    let at = transform_dir(r.site.location, r.site.rotation, 1)?;
                    let spirit = h.spawn_ferocious(p, at)?;
                    h.set_ferocious_attribute(p, &spirit)?;
                    h.unlock(p)?;
                }
            }
            if r.log == LogType::ArcticPine {
                h.finish_fremennik_hard(p, ARCTIC_PINE_TASK)?;
            }
            r.ship = Some(replace(h, PYRE_BOATS[2], &r.site, r.ship)?);
            let ticks = h.animation_duration(SPIRIT_ANIM)?;
            h.delay_script(p, ticks)
        }
        5 => {
            if let Some(spirit) = r.spirit.clone() {
                h.npc_clear(&spirit)?;
            }
            r.ship = Some(replace(h, PYRE_BOATS[3], &r.site, r.ship)?);
            h.delay_script(p, 4)
        }
        6 => {
            r.ship = Some(replace(h, PYRE_BOATS[4], &r.site, r.ship)?);
            h.delay_script(p, 4)
        }
        _ => {
            h.unlock(p)?;
            if let Some(ship) = r.ship {
                h.scenery_remove(&ship)?;
            }
            // Preserves the pyre site scenery.
            if ship_location(&r.site)? == r.site.location
                && h.scenery_id_at(r.site.location)? != Some(PYRE_SITE)
            {
                h.scenery_add_site(&r.site)?;
            }
            let at = r.site.location;
            let used = h.used_locations();
            if let Some(i) = used.iter().position(|l| *l == at) {
                used.remove(i);
            }
            h.stop_executing(p)
        }
    }
}

/// `removeItemsIfPlayerHasEnough(player, Item(log), Item(bones))`.
fn remove_if_enough<H: Host + ?Sized>(h: &mut H, p: &H::P, ids: &[i32]) -> Result<bool> {
    for id in ids {
        if h.amount_in_inventory(p, *id)? >= 1 {
            continue;
        }
        return Ok(false);
    }
    for id in ids {
        if h.remove_item(p, *id)? {
            continue;
        }
        return Ok(false);
    }
    Ok(true)
}

/// FerociousBarbarianNPC's `handleTickActions` for its target.
pub fn ferocious_tick<H: Host + ?Sized>(
    h: &mut H,
    npc: &H::N,
    target: Option<&H::P>,
) -> Result<()> {
    let Some(target) = target else {
        return Ok(());
    };
    // `!target.isActive || !target.location.withinDistance(location)`.
    let away = !h.player_active(target)? || {
        let target_at = h.location(target)?;
        let at = h.npc_location(npc)?;
        !within_distance(target_at, at, 15)
    };
    if away {
        h.npc_clear(npc)?;
    }
    if !h.npc_attacking(npc)? {
        h.npc_attack(npc, target)?;
    }
    Ok(())
}

/// FerociousBarbarianNPC's `isAttackable(entity, style, message)` past
/// the super call: `None` when the target check passes (the super's answer
/// stands).
pub fn ferocious_attackable<H: Host + ?Sized>(
    h: &mut H,
    attacker: &H::P,
    is_target: bool,
    message: bool,
) -> Result<Option<bool>> {
    if !is_target {
        if message {
            h.send_message(attacker, NOT_AFTER_YOU)?;
        }
        return Ok(Some(false));
    }
    Ok(None)
}

/// FerociousBarbarianNPC's `finalizeDeath(killer)` after the super call:
/// the target's attribute is removed.
pub fn ferocious_death<H: Host + ?Sized>(h: &mut H, killer: &H::P, is_target: bool) -> Result<()> {
    if is_target {
        h.remove_ferocious_attribute(killer)?;
    }
    Ok(())
}
