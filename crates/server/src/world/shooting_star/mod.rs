//! Shooting stars (`content.global.activity.shootingstar`): ShootingStar
//! with ShootingStarType, ShootingStarMiningPulse, ShootingStarPlugin (the
//! world-event tick listener, the noticeboard, the star's "mine" and
//! "prospect", the ring of the star sprite's teleport dialogue, the login
//! news and the three commands), StarBonus, StarChartPlugin and
//! StarSpriteDialogue (`sprite`).
//!
//! Everything outside the classes is a [`Host`] service: the draws (Kotlin's
//! `Random.Default`, `RandomFunction.random(int)`, `Math.random()`), the
//! ServerStore archives, SceneryBuilder, the star sprite NPC, the
//! ShootingStarBots, the news, the player's skills, containers, attributes,
//! dialogue senders and teleport. Verified against the original by
//! `fixtures/shooting-star` (docs/shooting-stars.md).
pub mod sprite;

use crate::world::gathering::tools::Tool;

pub type Loc = [i32; 3];

#[derive(Clone, Debug, PartialEq)]
pub enum Error {
    /// A Kotlin/Java null dereference (`!!`, a null receiver).
    Null,
    /// `String.toInt()` of something that is not a number.
    NumberFormat(String),
    /// An array index out of bounds (`ShootingStarType.values()[level]`).
    Index(i32),
    /// A ClassCastException (an attribute of another type).
    Cast(String),
    /// A host failure.
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

/// The skills the classes name.
pub const FIREMAKING: i32 = 11;
pub const CRAFTING: i32 = 12;
pub const MINING: i32 = 14;
/// `Items.STARDUST_13727`.
pub const STAR_DUST: i32 = 13727;
/// `Items.RING_OF_THE_STAR_SPRITE_14652`.
pub const RING: i32 = 14652;
/// `Items.ANCIENT_BLUEPRINT_14651`.
pub const BLUEPRINT: i32 = 14651;
/// The star sprite's NPC id.
pub const STAR_SPRITE: i32 = 8091;
/// `Scenery.SHOOTING_STAR_NOTICEBOARD_38669`.
pub const NOTICEBOARD: i32 = 38669;
/// The noticeboard's interface.
pub const SCOREBOARD_INTERFACE: i32 = 787;
/// StarChartPlugin's interface and the six charts' scenery.
pub const CHART_INTERFACE: i32 = 104;
pub const CHARTS: [i32; 6] = [25582, 25581, 25580, 25583, 25579, 25578];
/// The archives the classes write.
pub const STORE: &str = "shooting-star";
pub const RING_STORE: &str = "daily-star-ring";
pub const DAILY_STORE: &str = "daily-shooting-star";
/// StarBonus's identifier.
pub const BONUS_TIMER: &str = "shootingstar:bonus";

/// `ShootingStarType`: object id, experience, total stardust and rate,
/// LEVEL_1 to LEVEL_9.
pub const TYPES: [(i32, i32, i32, f64); 9] = [
    (38668, 14, 1200, 0.05),
    (38667, 25, 700, 0.1),
    (38666, 29, 439, 0.3),
    (38665, 32, 250, 0.4),
    (38664, 47, 175, 0.5),
    (38663, 71, 80, 0.70),
    (38662, 114, 40, 0.80),
    (38661, 145, 25, 0.85),
    (38660, 210, 15, 0.95),
];

/// `ShootingStarPlugin.SHOOTING_STARS`.
pub fn star_ids() -> [i32; 9] {
    TYPES.map(|t| t.0)
}

/// `ShootingStar.crash_locations`, in declaration order (a LinkedHashMap).
pub const CRASH_LOCATIONS: [(&str, Loc); 42] = [
    ("East of Dark Wizards' Tower", [2925, 3339, 0]),
    ("Crafting Guild", [2940, 3280, 0]),
    ("Falador East Bank", [3030, 3349, 0]),
    ("Rimmington mining site", [2974, 3240, 0]),
    ("Karamja northwestern mining site", [2737, 3223, 0]),
    ("Brimhaven mining site", [2743, 3143, 0]),
    ("South Crandor mining site", [2822, 3239, 0]),
    ("Karamja mining site", [2854, 3032, 0]),
    ("Shilo Village mining site", [2826, 2997, 0]),
    ("Relleka mining site", [2682, 3700, 0]),
    ("Jatizso mine", [2393, 3815, 0]),
    ("Lunar Isle mine", [2140, 3939, 0]),
    ("Miscellania coal mine", [2529, 3887, 0]),
    ("Ardougne mining site", [2600, 3232, 0]),
    ("Ardougne eastern mine", [2706, 3334, 0]),
    ("Kandarin Coal trucks", [2589, 3485, 0]),
    ("Yanille Bank", [2603, 3087, 0]),
    ("Port Khazard mine", [2626, 3140, 0]),
    ("Al Kharid bank", [3276, 3176, 0]),
    ("Al Kharid mining site", [3296, 3297, 0]),
    ("Duel Arena bank chest", [3342, 3267, 0]),
    ("Kharidian Desert clay mine", [3426, 3159, 0]),
    ("Nardah mining site", [3320, 2872, 0]),
    ("Nardah bank", [3434, 2888, 0]),
    ("Granite and sandstone quarry", [3170, 2913, 0]),
    ("South-east Varrock mine", [3292, 3353, 0]),
    ("South-west Varrock mine", [3176, 3362, 0]),
    ("Varrock east bank", [3259, 3407, 0]),
    ("Lumbridge Swamp south-east mine", [3227, 3150, 0]),
    ("Burgh de Rott bank", [3500, 3219, 0]),
    ("Canifis Bank", [3504, 3487, 0]),
    ("Mos Le'Harmless bank", [3687, 2969, 0]),
    ("Gnome stronghold Bank", [2460, 3432, 0]),
    ("Lletya bank", [2329, 3163, 0]),
    ("Piscatoris mining site", [2336, 3636, 0]),
    ("North Edgeville mining site", [3101, 3569, 0]),
    ("Southern wilderness mine", [3025, 3591, 0]),
    ("Wilderness Volcano bank", [3188, 3695, 0]),
    ("Wilderness hobgoblin mine", [3020, 3809, 0]),
    ("Pirates' Hideout mine", [3059, 3940, 0]),
    ("Lava Maze mining site", [3062, 3885, 0]),
    ("Mage Arena bank", [3093, 3962, 0]),
];

/// `crash_locations.get(name)`.
pub fn crash_location(name: &str) -> Option<Loc> {
    CRASH_LOCATIONS
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, at)| *at)
}

/// A ServerStore archive value: what the classes write (Kotlin `Int`,
/// `String`, `Boolean`) and what a parsed store file can hold.
#[derive(Clone, Debug, PartialEq)]
pub enum Stored {
    Int(i32),
    Long(i64),
    Double(f64),
    Str(String),
    Bool(bool),
}

/// An entity attribute value the classes read or write.
#[derive(Clone, Debug, PartialEq)]
pub enum Attr {
    Int(i32),
    Bool(bool),
}

/// The facial expressions the star sprite names.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Expr {
    Neutral,
    HalfAsking,
    Asking,
    Friendly,
    HalfGuilty,
}
impl Expr {
    pub fn name(self) -> &'static str {
        match self {
            Expr::Neutral => "NEUTRAL",
            Expr::HalfAsking => "HALF_ASKING",
            Expr::Asking => "ASKING",
            Expr::Friendly => "FRIENDLY",
            Expr::HalfGuilty => "HALF_GUILTY",
        }
    }
}

/// Every service the classes call.
pub trait Host {
    /// A scenery object (`new Scenery(id, location)`).
    type Obj: Clone;
    /// The star sprite NPC.
    type Npc: Clone;
    /// A ShootingStarBot.
    type Bot: Clone;
    /// A player.
    type Player: Clone + PartialEq;

    /// `Random.Default.nextInt(bound)` (Kotlin's `Collection.random()`).
    fn kotlin_random(&mut self, bound: i32) -> Result<i32>;
    /// `RandomFunction.random(bound)` for a bound above zero.
    fn random(&mut self, bound: i32) -> Result<i32>;
    /// `Math.random()`.
    fn math_random(&mut self) -> Result<f64>;

    /// A value of `ServerStore.getArchive(archive)`.
    fn store_get(&mut self, archive: &str, key: &str) -> Result<Option<Stored>>;
    /// `getArchive(archive)[key] = value`.
    fn store_put(&mut self, archive: &str, key: &str, value: Stored) -> Result<()>;
    /// `getArchive(archive).isEmpty()`.
    fn store_is_empty(&mut self, archive: &str) -> Result<bool>;

    /// `new Scenery(id, location)`.
    fn new_scenery(&mut self, id: i32, at: Option<Loc>) -> Result<Self::Obj>;
    /// `SceneryBuilder.add(object)`.
    fn scenery_add(&mut self, object: &Self::Obj) -> Result<()>;
    /// `SceneryBuilder.remove(object)`.
    fn scenery_remove(&mut self, object: &Self::Obj) -> Result<bool>;
    /// `SceneryBuilder.replace(old, new)`.
    fn scenery_replace(&mut self, old: &Self::Obj, new: &Self::Obj) -> Result<bool>;
    /// `object.isActive()`.
    fn scenery_active(&mut self, object: &Self::Obj) -> Result<bool>;

    /// `new NPC(id)`.
    fn new_npc(&mut self, id: i32) -> Result<Self::Npc>;
    /// `npc.location = at`.
    fn npc_set_location(&mut self, npc: &Self::Npc, at: Option<Loc>) -> Result<()>;
    /// `npc.init()`.
    fn npc_init(&mut self, npc: &Self::Npc) -> Result<()>;
    /// `npc.clear()`.
    fn npc_clear(&mut self, npc: &Self::Npc) -> Result<()>;

    /// `ShootingStarBot.new()`.
    fn new_bot(&mut self) -> Result<Self::Bot>;
    fn bot_is_idle(&mut self, bot: &Self::Bot) -> Result<bool>;
    fn bot_is_mining(&mut self, bot: &Self::Bot) -> Result<bool>;
    fn bot_activate(&mut self, bot: &Self::Bot, instant: bool) -> Result<()>;
    fn bot_sleep(&mut self, bot: &Self::Bot) -> Result<()>;

    /// `Repository.sendNews(text)` and ContentAPI `sendNews(text)` (both
    /// icon 12, colour CC6600).
    fn news(&mut self, text: &str) -> Result<()>;
    /// `GameWorld.settings?.isDevMode == true`.
    fn dev_mode(&mut self) -> Result<bool>;
    /// `GameWorld.ticks`.
    fn world_ticks(&mut self) -> Result<i32>;
    /// `ServerConstants.SHOOTING_STAR_RING`.
    fn ring_enabled(&mut self) -> Result<bool>;
    /// `log(class, Log.FINE, text)`.
    fn log_fine(&mut self, class: &str, text: &str) -> Result<()>;

    fn username(&mut self, p: &Self::Player) -> Result<String>;
    fn is_artificial(&mut self, p: &Self::Player) -> Result<bool>;
    fn static_level(&mut self, p: &Self::Player, skill: i32) -> Result<i32>;
    fn level(&mut self, p: &Self::Player, skill: i32) -> Result<i32>;
    /// `skills.addExperience(skill, xp)` (and `rewardXP`).
    fn add_experience(&mut self, p: &Self::Player, skill: i32, xp: f64) -> Result<()>;
    /// `SkillingTool.getPickaxe(player)`.
    fn pickaxe(&mut self, p: &Self::Player) -> Result<Option<Tool>>;
    /// `player.animate(Animation(id))`.
    fn animate(&mut self, p: &Self::Player, id: i32) -> Result<()>;
    /// `familiarManager.getBoost(skill)`.
    fn familiar_boost(&mut self, p: &Self::Player, skill: i32) -> Result<i32>;
    /// The packet dispatch's, `Player.sendMessage`'s and ContentAPI's message.
    fn message(&mut self, p: &Self::Player, text: &str) -> Result<()>;

    /// `dialogueInterpreter.sendDialogue(lines)`.
    fn send_dialogue(&mut self, p: &Self::Player, lines: &[&str]) -> Result<()>;
    /// `dialogueInterpreter.sendOptions(title, options)`.
    fn send_options(&mut self, p: &Self::Player, title: &str, options: &[&str]) -> Result<()>;
    /// `dialogueInterpreter.sendItemMessage(item, lines)`.
    fn send_item_message(&mut self, p: &Self::Player, item: i32, lines: &[&str]) -> Result<()>;
    /// ContentAPI `sendDialogue(player, text)` (its line split).
    fn api_dialogue(&mut self, p: &Self::Player, text: &str) -> Result<()>;

    fn free_slots(&mut self, p: &Self::Player) -> Result<i32>;
    /// `inventory.contains(id, amount)`.
    fn contains(&mut self, p: &Self::Player, id: i32, amount: i32) -> Result<bool>;
    /// `inventory.getAmount(id)`.
    fn amount(&mut self, p: &Self::Player, id: i32) -> Result<i32>;
    /// `bank.getAmount(id)`.
    fn bank_amount(&mut self, p: &Self::Player, id: i32) -> Result<i32>;
    /// `inventory.add(Item(id, amount))`.
    fn inventory_add(&mut self, p: &Self::Player, id: i32, amount: i32) -> Result<bool>;
    /// `inventory.add(Item(id, amount), player)` (the ground when full).
    fn inventory_add_or_drop(&mut self, p: &Self::Player, id: i32, amount: i32) -> Result<bool>;
    /// `inventory.remove(Item(id, amount))`.
    fn inventory_remove(&mut self, p: &Self::Player, id: i32, amount: i32) -> Result<bool>;
    /// `hasAnItem(player, id).container != null`.
    fn has_an_item(&mut self, p: &Self::Player, id: i32) -> Result<bool>;
    /// ContentAPI `addItemOrDrop`.
    fn add_item_or_drop(&mut self, p: &Self::Player, id: i32, amount: i32) -> Result<()>;
    fn in_inventory(&mut self, p: &Self::Player, id: i32, amount: i32) -> Result<bool>;
    fn in_bank(&mut self, p: &Self::Player, id: i32, amount: i32) -> Result<bool>;
    fn in_equipment(&mut self, p: &Self::Player, id: i32, amount: i32) -> Result<bool>;
    /// ContentAPI `removeItem(player, Item(id, amount), INVENTORY)`.
    fn remove_item(&mut self, p: &Self::Player, id: i32, amount: i32) -> Result<bool>;
    /// ContentAPI `addItem(player, id, amount)`.
    fn add_item(&mut self, p: &Self::Player, id: i32, amount: i32) -> Result<bool>;

    fn attribute(&mut self, p: &Self::Player, key: &str, default: Attr) -> Result<Attr>;
    fn set_attribute(&mut self, p: &Self::Player, key: &str, value: Attr) -> Result<()>;
    fn increment_attribute(&mut self, p: &Self::Player, key: &str, amount: i32) -> Result<()>;

    /// `setInterfaceText(player, text, iface, child)`.
    fn interface_text(
        &mut self,
        p: &Self::Player,
        text: &str,
        iface: i32,
        child: i32,
    ) -> Result<()>;
    /// ContentAPI `openInterface(player, id)`.
    fn open_interface(&mut self, p: &Self::Player, id: i32) -> Result<()>;
    /// `interfaceManager.open(Component(id))` (StarChartPlugin).
    fn open_component(&mut self, p: &Self::Player, id: i32) -> Result<()>;
    /// ContentAPI `teleport(player, at, type)`.
    fn teleport(&mut self, p: &Self::Player, at: Loc, minigame: bool) -> Result<bool>;
    /// `requireQuest(player, quest, message)`.
    fn require_quest(&mut self, p: &Self::Player, quest: &str, message: &str) -> Result<bool>;
    /// `hasRequirement(player, quest)` (its message on).
    fn has_requirement(&mut self, p: &Self::Player, quest: &str) -> Result<bool>;
    /// `openDialogue(player, RingDialogue(star))`: the file starts at stage
    /// 0 with [`RingDialogue::new`]'s warning flag.
    fn open_ring_dialogue(&mut self, p: &Self::Player, file: RingDialogue) -> Result<()>;
    /// `savedData.globalData.starSpriteDelay = value`.
    fn set_star_sprite_delay(&mut self, p: &Self::Player, value: i64) -> Result<()>;

    /// `getOrStartTimer<StarBonus>(player)`: whether one was running.
    fn bonus_get_or_start(&mut self, p: &Self::Player) -> Result<()>;
    /// The StarBonus timer's `ticksLeft`.
    fn bonus_ticks(&mut self, p: &Self::Player) -> Result<i32>;
    fn set_bonus_ticks(&mut self, p: &Self::Player, ticks: i32) -> Result<()>;

    /// The DialoguePlugin's senders (StarSpriteDialogue).
    fn npc(&mut self, p: &Self::Player, lines: &[&str]) -> Result<()>;
    fn player_lines(&mut self, p: &Self::Player, lines: &[&str]) -> Result<()>;
    fn options(&mut self, p: &Self::Player, options: &[&str]) -> Result<()>;
    fn npcl(&mut self, p: &Self::Player, expr: Expr, text: &str) -> Result<()>;
    fn playerl(&mut self, p: &Self::Player, expr: Expr, text: &str) -> Result<()>;
    /// The plugin's (or the file's) `end()`.
    fn end(&mut self, p: &Self::Player) -> Result<()>;
}

/// `colorize(line)` (core.tools.Globals).
pub fn colorize(line: &str) -> String {
    let mut out = line
        .replace("%R", "<col=ff0000>")
        .replace("%O", "<col=ff6600>")
        .replace("%Y", "<col=ffff00>")
        .replace("%G", "<col=66ff33>")
        .replace("%B", "<col=3366ff>")
        .replace("%P", "<col=cc00ff>");
    // `Regex("%[0-9a-fA-F]{6}")`, left to right without overlap.
    let mut replaced = String::with_capacity(out.len());
    let bytes = out.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 7 <= bytes.len()
            && bytes[i + 1..i + 7].iter().all(u8::is_ascii_hexdigit)
        {
            replaced.push_str("<col=");
            replaced.push_str(&out[i + 1..i + 7]);
            replaced.push('>');
            i += 7;
        } else {
            let c = out[i..].chars().next().expect("in bounds");
            replaced.push(c);
            i += c.len_utf8();
        }
    }
    out = replaced;
    out + "</col> "
}

/// `secondsToTicks(seconds)`.
pub fn seconds_to_ticks(seconds: i32) -> i32 {
    seconds.wrapping_mul(1000) / 600
}

/// `RandomFunction.roll(chance)`.
pub fn roll(h: &mut (impl Host + ?Sized), chance: i32) -> Result<bool> {
    if chance <= 1 {
        return Ok(true);
    }
    Ok(h.random(chance)? == 1)
}

/// `RandomFunction.random(max)`: zero for a bound of zero or less.
fn random_function(h: &mut (impl Host + ?Sized), max: i32) -> Result<i32> {
    if max <= 0 {
        return Ok(0);
    }
    h.random(max)
}

/// ServerStore's `getInt(key, default)`.
fn get_int(h: &mut (impl Host + ?Sized), archive: &str, key: &str, default: i32) -> Result<i32> {
    Ok(match h.store_get(archive, key)? {
        Some(Stored::Long(v)) => v as i32,
        Some(Stored::Double(v)) => v as i32,
        Some(Stored::Int(v)) => v,
        _ => default,
    })
}
/// ServerStore's `getString(key, default)`.
fn get_string(
    h: &mut (impl Host + ?Sized),
    archive: &str,
    key: &str,
    default: &str,
) -> Result<String> {
    Ok(match h.store_get(archive, key)? {
        Some(Stored::Str(v)) => v,
        _ => default.to_owned(),
    })
}
/// ServerStore's `getBoolean(key, default)`.
pub fn get_boolean(
    h: &mut (impl Host + ?Sized),
    archive: &str,
    key: &str,
    default: bool,
) -> Result<bool> {
    Ok(match h.store_get(archive, key)? {
        Some(Stored::Bool(v)) => v,
        _ => default,
    })
}

/// Kotlin's `String.toLowerCase()` of a username.
pub fn lower(name: &str) -> String {
    name.to_lowercase()
}

/// `ShootingStar`: the one star of the world.
pub struct Star<H: Host + ?Sized> {
    /// `level.ordinal`.
    pub level: usize,
    pub location: String,
    pub max_dust: i32,
    pub dust_left: i32,
    pub star_sprite: H::Npc,
    pub star_object: H::Obj,
    /// `starObject.location`.
    pub object_at: Option<Loc>,
    pub is_discovered: bool,
    pub ticks: i32,
    pub is_spawned: bool,
    pub sprite_spawned: bool,
    pub first_star: bool,
    pub self_bots: Vec<H::Bot>,
    /// `activePlayers` (a HashSet: one entry per player).
    pub active_players: Vec<H::Player>,
}

impl<H: Host + ?Sized> Star<H> {
    /// `ShootingStar()`: the level is `values().random()`.
    pub fn new(h: &mut H) -> Result<Self> {
        let level = h.kotlin_random(TYPES.len() as i32)? as usize;
        let star_sprite = h.new_npc(STAR_SPRITE)?;
        let location = "Canifis Bank".to_owned();
        let at = crash_location(&location);
        let star_object = h.new_scenery(TYPES[level].0, at)?;
        Ok(Self {
            level,
            location,
            max_dust: TYPES[level].2,
            dust_left: TYPES[level].2,
            star_sprite,
            star_object,
            object_at: at,
            is_discovered: false,
            ticks: 0,
            is_spawned: false,
            sprite_spawned: false,
            first_star: true,
            self_bots: Vec::new(),
            active_players: Vec::new(),
        })
    }

    /// `miningLevel`.
    pub fn mining_level(&self) -> i32 {
        (self.level as i32 + 1) * 10
    }
    pub fn object_id(&self) -> i32 {
        TYPES[self.level].0
    }
    pub fn exp(&self) -> i32 {
        TYPES[self.level].1
    }
    pub fn rate(&self) -> f64 {
        TYPES[self.level].3
    }

    /// `degrade()`.
    pub fn degrade(&mut self, h: &mut H) -> Result<()> {
        if self.level == 0 {
            return self.spawn_sprite(h);
        }
        self.level -= 1;
        self.max_dust = TYPES[self.level].2;
        self.dust_left = TYPES[self.level].2;
        h.store_put(STORE, "level", Stored::Int(self.level as i32))?;
        h.store_put(STORE, "dustLeft", Stored::Int(self.dust_left))?;
        let new_star = h.new_scenery(self.object_id(), self.object_at)?;
        h.scenery_replace(&self.star_object, &new_star)?;
        self.star_object = new_star;
        Ok(())
    }

    /// `clear()`.
    pub fn clear(&mut self, h: &mut H) -> Result<()> {
        h.scenery_remove(&self.star_object)?;
        self.clear_sprite(h)
    }

    /// `fire()`.
    pub fn fire(&mut self, h: &mut H) -> Result<()> {
        h.scenery_add(&self.star_object)?;
        if !self.is_spawned {
            for _ in 0..=2 {
                let bot = h.new_bot()?;
                self.self_bots.push(bot);
            }
        }
        if self.level + 1 > 5 {
            let mut idle = Vec::new();
            for bot in &self.self_bots {
                if h.bot_is_idle(bot)? {
                    idle.push(bot.clone());
                }
            }
            for bot in idle {
                h.bot_activate(&bot, true)?;
            }
        }
        self.is_spawned = true;
        h.news(&format!(
            "A shooting star level {} just crashed near {}!",
            self.level + 1,
            self.location
        ))?;
        h.store_put(STORE, "level", Stored::Int(self.level as i32))?;
        h.store_put(STORE, "location", Stored::Str(self.location.clone()))?;
        h.store_put(STORE, "isDiscovered", Stored::Bool(self.is_discovered))?;
        h.store_put(STORE, "dustLeft", Stored::Int(self.dust_left))
    }

    /// `rebuildVars()`.
    pub fn rebuild_vars(&mut self, h: &mut H) -> Result<()> {
        let mut level = random_function(h, 9)?;
        self.level = usize::try_from(level)
            .ok()
            .filter(|l| *l < TYPES.len())
            .ok_or(Error::Index(level))?;
        let at = h.kotlin_random(CRASH_LOCATIONS.len() as i32)?;
        self.location = CRASH_LOCATIONS
            .get(at as usize)
            .ok_or_else(|| Error::Binding(format!("location draw {at}")))?
            .0
            .to_owned();
        self.is_discovered = false;
        self.dust_left = TYPES[self.level].2;
        self.ticks = 0;
        self.sprite_spawned = false;
        if self.first_star && !h.store_is_empty(STORE)? {
            level = get_int(h, STORE, "level", level)?;
            self.level = usize::try_from(level)
                .ok()
                .filter(|l| *l < TYPES.len())
                .ok_or(Error::Index(level))?;
            let location = self.location.clone();
            self.location = get_string(h, STORE, "location", &location)?;
            self.is_discovered = get_boolean(h, STORE, "isDiscovered", false)?;
            let dust = self.dust_left;
            self.dust_left = get_int(h, STORE, "dustLeft", dust)?;
            let ticks = self.ticks;
            self.ticks = get_int(h, STORE, "ticks", ticks)?;
            self.sprite_spawned = get_boolean(h, STORE, "spriteSpawned", false)?;
        }
        self.max_dust = TYPES[self.level].2;
        self.object_at = crash_location(&self.location);
        self.star_object = h.new_scenery(self.object_id(), self.object_at)?;
        Ok(())
    }

    /// `spawnSprite()`.
    pub fn spawn_sprite(&mut self, h: &mut H) -> Result<()> {
        let mut mining = Vec::new();
        for bot in &self.self_bots {
            if h.bot_is_mining(bot)? {
                mining.push(bot.clone());
            }
        }
        for bot in mining {
            h.bot_sleep(&bot)?;
        }
        h.scenery_remove(&self.star_object)?;
        self.is_spawned = false;
        h.npc_set_location(&self.star_sprite, self.object_at)?;
        h.npc_init(&self.star_sprite)?;
        self.sprite_spawned = true;
        h.store_put(STORE, "spriteSpawned", Stored::Bool(true))
    }

    /// `clearSprite()`.
    pub fn clear_sprite(&mut self, h: &mut H) -> Result<()> {
        h.npc_clear(&self.star_sprite)?;
        self.sprite_spawned = false;
        h.store_put(STORE, "spriteSpawned", Stored::Bool(false))
    }

    /// `decDust()`.
    pub fn dec_dust(&mut self, h: &mut H) -> Result<()> {
        self.dust_left = self.dust_left.wrapping_sub(1);
        if self.dust_left <= 0 {
            self.degrade(h)?;
        }
        h.store_put(STORE, "dustLeft", Stored::Int(self.dust_left))
    }

    /// `mine(player)`: the pulse `pulseManager.run` is given (the caller
    /// runs it: [`MiningPulse::start`]).
    pub fn mine(&self, p: &H::Player) -> MiningPulse<H> {
        MiningPulse::new(p.clone(), self.star_object.clone())
    }

    /// `prospect(player)`.
    pub fn prospect(&self, h: &mut H, p: &H::Player) -> Result<()> {
        let size = format!(
            "This is a size {} star. A Mining level of at least {} is",
            self.level + 1,
            self.mining_level()
        );
        let dust = format!(
            "required to mine this layer. There is {} stardust remaining",
            self.dust_left
        );
        h.send_dialogue(p, &[&size, &dust, "until the next layer."])
    }

    /// `notifyNewPlayer(player)`.
    pub fn notify_new_player(&mut self, h: &mut H, p: &H::Player) -> Result<()> {
        if self.active_players.len() < 3 {
            let mut leaving = None;
            for bot in &self.self_bots {
                if h.bot_is_mining(bot)? {
                    leaving = Some(bot.clone());
                    break;
                }
            }
            if let Some(bot) = leaving {
                h.bot_sleep(&bot)?;
            }
        }
        if !self.active_players.contains(p) {
            self.active_players.push(p.clone());
        }
        Ok(())
    }

    /// `notifyPlayerLeave(player)`.
    pub fn notify_player_leave(&mut self, h: &mut H, p: &H::Player) -> Result<()> {
        self.active_players.retain(|a| a != p);
        if self.active_players.len() < 3 {
            let mut joining = None;
            for bot in &self.self_bots {
                if h.bot_is_idle(bot)? {
                    joining = Some(bot.clone());
                    break;
                }
            }
            if let Some(bot) = joining {
                h.bot_activate(&bot, true)?;
            }
        }
        Ok(())
    }
}

/// `ShootingStarPlugin`'s companion: the star, the tick delay and the
/// scoreboard (each entry the discoverer's name and `GameWorld.ticks`).
pub struct Stars<H: Host + ?Sized> {
    pub star: Star<H>,
    pub tick_delay: i32,
    pub scoreboard: Vec<(String, i32)>,
}

/// The locations the ring's dialogue warns of.
const WILDERNESS: [&str; 6] = [
    "North Edgeville mining site",
    "Southern wilderness mine",
    "Wilderness hobgoblin mine",
    "Pirates' Hideout mine",
    "Lava Maze mining site",
    "Mage Arena bank",
];

impl<H: Host + ?Sized> Stars<H> {
    /// The companion's initialisation: `ShootingStar()`, then the tick
    /// delay (200 in dev mode, else 25000).
    pub fn new(h: &mut H) -> Result<Self> {
        let star = Star::new(h)?;
        let tick_delay = if h.dev_mode()? { 200 } else { 25000 };
        Ok(Self {
            star,
            tick_delay,
            scoreboard: Vec::new(),
        })
    }

    /// `login(player)`.
    pub fn login(&mut self, h: &mut H, p: &H::Player) -> Result<()> {
        if self.star.is_spawned && !self.star.sprite_spawned {
            h.message(
                p,
                &format!(
                    "<img=12><col=CC6600>News: A shooting star (Level {}) has just crashed near the {}!",
                    self.star.level + 1,
                    self.star.location
                ),
            )?;
        }
        Ok(())
    }

    /// `tick()`: the world event.
    pub fn tick(&mut self, h: &mut H) -> Result<()> {
        let star = &mut self.star;
        star.ticks = star.ticks.wrapping_add(1);
        let max_delay = self.tick_delay + self.tick_delay / 3;
        if star.ticks > max_delay && star.sprite_spawned {
            star.clear_sprite(h)?;
        }
        if star.first_star && !star.is_spawned && !star.sprite_spawned {
            star.rebuild_vars(h)?;
            if star.sprite_spawned {
                star.spawn_sprite(h)?;
            } else {
                star.fire(h)?;
            }
            star.first_star = false;
        }
        if star.ticks >= self.tick_delay && !star.sprite_spawned {
            star.clear(h)?;
            star.rebuild_vars(h)?;
            star.fire(h)?;
        }
        h.store_put(STORE, "ticks", Stored::Int(star.ticks))
    }

    /// `submitScoreBoard(player)`.
    pub fn submit_score_board(&mut self, h: &mut H, p: &H::Player) -> Result<()> {
        if self.scoreboard.len() == 5 {
            self.scoreboard.remove(0);
        }
        let name = h.username(p)?;
        let at = h.world_ticks()?;
        self.scoreboard.push((name, at));
        Ok(())
    }

    /// The noticeboard's "read".
    pub fn read(&mut self, h: &mut H, p: &H::Player) -> Result<bool> {
        for (index, (name, time)) in self.scoreboard.clone().into_iter().enumerate() {
            let now = h.world_ticks()?;
            let elapsed = seconds_to_ticks(now.wrapping_sub(time)) / 60;
            let index = index as i32;
            h.interface_text(
                p,
                &format!("{elapsed} minutes ago"),
                SCOREBOARD_INTERFACE,
                index + 6,
            )?;
            h.interface_text(p, &name, SCOREBOARD_INTERFACE, index + 11)?;
        }
        h.open_interface(p, SCOREBOARD_INTERFACE)?;
        Ok(true)
    }

    /// The ring's "rub" and "operate".
    pub fn ring(&mut self, h: &mut H, p: &H::Player) -> Result<bool> {
        let name = lower(&h.username(p)?);
        if get_boolean(h, RING_STORE, &name, false)? {
            h.api_dialogue(p, "The ring is still recharging.")?;
            return Ok(true);
        }
        let file = RingDialogue::new(&self.star);
        h.open_ring_dialogue(p, file)?;
        Ok(true)
    }

    /// `::tostar`.
    pub fn to_star(&mut self, h: &mut H, p: &H::Player) -> Result<()> {
        let [x, y, z] = self.star.object_at.ok_or(Error::Null)?;
        h.teleport(p, [x + 1, y + 1, z], false).map(|_| ())
    }

    /// `::submit`.
    pub fn submit(&mut self, h: &mut H) -> Result<()> {
        self.star.clear(h)?;
        self.star.rebuild_vars(h)?;
        self.star.fire(h)
    }

    /// `::resetsprite`.
    pub fn reset_sprite(&mut self, h: &mut H, p: &H::Player) -> Result<()> {
        h.set_star_sprite_delay(p, 0)
    }

    /// `startup()`.
    pub fn startup(&mut self, h: &mut H) -> Result<()> {
        h.log_fine("ShootingStarPlugin", "Shooting Stars initialized.")
    }
}

/// The ring's DialogueFile (`RingDialogue`): its stage and the warning
/// flag taken when it was made.
#[derive(Clone, Debug, PartialEq)]
pub struct RingDialogue {
    pub stage: i32,
    pub should_warn: bool,
}

impl RingDialogue {
    pub fn new<H: Host + ?Sized>(star: &Star<H>) -> Self {
        Self {
            stage: 0,
            should_warn: WILDERNESS.contains(&star.location.as_str()),
        }
    }

    /// `handle(componentID, buttonID)`.
    pub fn handle<H: Host + ?Sized>(
        &mut self,
        stars: &mut Stars<H>,
        h: &mut H,
        p: &H::Player,
        button: i32,
    ) -> Result<()> {
        match self.stage {
            0 => {
                let line = if stars.star.sprite_spawned {
                    "The star sprite has already been freed."
                } else {
                    "The star sprite is still trapped."
                };
                h.send_dialogue(p, &[line])?;
                self.stage += if self.should_warn { 1 } else { 2 };
            }
            1 => {
                h.send_dialogue(p, &["WARNING: The star is located in the wilderness."])?;
                self.stage += 1;
            }
            2 => {
                h.send_options(p, "Teleport to the star?", &["Yes", "No"])?;
                self.stage += 1;
            }
            3 => match button {
                1 => Self::teleport_to_star(stars, h, p)?,
                2 => h.end(p)?,
                _ => {}
            },
            _ => {}
        }
        Ok(())
    }

    fn teleport_to_star<H: Host + ?Sized>(
        stars: &mut Stars<H>,
        h: &mut H,
        p: &H::Player,
    ) -> Result<()> {
        let location = stars.star.location.clone();
        let allowed = match location.to_lowercase().as_str() {
            "canifis bank" => h.require_quest(p, "PRIEST_IN_PERIL", "to access this.")?,
            "burgh de rott bank" => h.has_requirement(p, "IN_AID_OF_THE_MYREQUE")?,
            "crafting guild" => h.static_level(p, CRAFTING)? >= 40,
            "lletya bank" => h.has_requirement(p, "MOURNINGS_END_PART_I")?,
            "jatizso mine" => h.has_requirement(p, "THE_FREMENNIK_ISLES")?,
            "south crandor mining site" => h.has_requirement(p, "DRAGON_SLAYER")?,
            "shilo village mining site" => h.has_requirement(p, "SHILO_VILLAGE")?,
            "mos le'harmless bank" => h.has_requirement(p, "CABIN_FEVER")?,
            "lunar isle mine" => h.has_requirement(p, "LUNAR_DIPLOMACY")?,
            "miscellania coal mine" => {
                h.require_quest(p, "THE_FREMENNIK_TRIALS", "to access this.")?
            }
            _ => true,
        };
        if !allowed {
            h.api_dialogue(p, "Magical forces prevent your teleportation.")?;
            return Ok(());
        }
        let [x, y, z] = crash_location(&location).ok_or(Error::Null)?;
        if h.teleport(p, [x, y - 1, z], true)? {
            let name = lower(&h.username(p)?);
            h.store_put(RING_STORE, &name, Stored::Bool(true))?;
        }
        Ok(())
    }
}

/// `ShootingStarMiningPulse`: a SkillPulse of delay 1 whose node is the
/// star object it was made with.
pub struct MiningPulse<H: Host + ?Sized> {
    pub player: H::Player,
    pub node: H::Obj,
    pub tool: Option<Tool>,
    /// The pulse's own `ticks`.
    pub ticks: i32,
    /// `Pulse.running` (the constructor's `super.stop()` clears it).
    pub running: bool,
    /// `Pulse.ticksPassed`.
    pub ticks_passed: i32,
}

impl<H: Host + ?Sized> MiningPulse<H> {
    pub fn new(player: H::Player, node: H::Obj) -> Self {
        Self {
            player,
            node,
            tool: None,
            ticks: 0,
            running: false,
            ticks_passed: 0,
        }
    }

    /// `start()`: nothing while the star is not spawned; otherwise the
    /// player joins the star, then SkillPulse.start.
    pub fn start(&mut self, stars: &mut Stars<H>, h: &mut H) -> Result<()> {
        if !stars.star.is_spawned {
            return Ok(());
        }
        let p = self.player.clone();
        if !h.is_artificial(&p)? {
            stars.star.notify_new_player(h, &p)?;
        }
        if self.check_requirements(stars, h)? {
            self.running = true;
            self.message(h, 0)?;
        }
        Ok(())
    }

    /// `stop()`: SkillPulse.stop (the animation reset, the flag), then the
    /// player leaves the star.
    pub fn stop(&mut self, stars: &mut Stars<H>, h: &mut H) -> Result<()> {
        let p = self.player.clone();
        h.animate(&p, -1)?;
        self.running = false;
        if !h.is_artificial(&p)? {
            stars.star.notify_player_leave(h, &p)?;
        }
        Ok(())
    }

    /// `Pulse.update()` (the node checks: the player is active, the star
    /// object answers [`Host::scenery_active`]); whether the pulse is done.
    pub fn update(&mut self, stars: &mut Stars<H>, h: &mut H) -> Result<bool> {
        if !h.scenery_active(&self.node)? {
            self.stop(stars, h)?;
            return Ok(true);
        }
        if !self.running {
            return Ok(true);
        }
        self.ticks_passed += 1;
        if self.ticks_passed >= 1 {
            self.ticks_passed = 0;
            if self.pulse(stars, h)? {
                self.stop(stars, h)?;
                return Ok(true);
            }
            return Ok(!self.running);
        }
        Ok(false)
    }

    /// SkillPulse's `pulse()`: whether the pulse is done.
    pub fn pulse(&mut self, stars: &mut Stars<H>, h: &mut H) -> Result<bool> {
        if !self.check_requirements(stars, h)? {
            return Ok(true);
        }
        let animation = self.tool.ok_or(Error::Null)?.animation;
        h.animate(&self.player.clone(), animation)?;
        self.reward(stars, h)
    }

    /// `checkRequirements()`.
    pub fn check_requirements(&mut self, stars: &mut Stars<H>, h: &mut H) -> Result<bool> {
        let p = self.player.clone();
        self.tool = h.pickaxe(&p)?;
        if !h.scenery_active(&stars.star.star_object)? || !stars.star.is_spawned {
            return Ok(false);
        }
        if !stars.star.is_discovered && !h.is_artificial(&p)? {
            let bonus = 75i32.wrapping_mul(h.static_level(&p, MINING)?);
            h.add_experience(&p, MINING, f64::from(bonus))?;
            let name = h.username(&p)?;
            h.news(&format!(
                "{name} is the discoverer of the crashed star near {}!",
                stars.star.location
            ))?;
            stars.submit_score_board(h, &p)?;
            stars.star.is_discovered = true;
            h.store_put(STORE, "isDiscovered", Stored::Bool(true))?;
            return Ok(h.level(&p, MINING)? >= stars.star.mining_level());
        }
        if h.level(&p, MINING)? < stars.star.mining_level() {
            h.send_dialogue(
                &p,
                &[&format!(
                    "You need a Mining level of at least {} in order to mine this layer.",
                    stars.star.mining_level()
                )],
            )?;
            return Ok(false);
        }
        if self.tool.is_none() {
            h.message(&p, "You do not have a pickaxe to use.")?;
            return Ok(false);
        }
        if h.free_slots(&p)? < 1 && !h.contains(&p, STAR_DUST, 1)? {
            h.send_dialogue(
                &p,
                &["Your inventory is too full to hold any more stardust."],
            )?;
            return Ok(false);
        }
        Ok(true)
    }

    /// `reward()`.
    fn reward(&mut self, stars: &mut Stars<H>, h: &mut H) -> Result<bool> {
        self.ticks = self.ticks.wrapping_add(1);
        if self.ticks % 4 != 0 {
            return Ok(false);
        }
        if !self.check_reward(stars, h)? {
            return Ok(false);
        }
        if h.dev_mode()? {
            stars.star.dust_left = 1;
        }
        let p = self.player.clone();
        let key = "shooting-star:bonus-xp";
        let bonus = match h.attribute(&p, key, Attr::Int(0))? {
            Attr::Int(v) => f64::from(v),
            Attr::Bool(_) => return Err(Error::Cast(format!("{key} is not an Int"))),
        };
        let mut xp = f64::from(stars.star.exp());
        if bonus > 0.0 {
            let delta = bonus.min(xp);
            h.increment_attribute(&p, "/save:shooting-star:bonus-xp", (-delta) as i32)?;
            xp += delta;
            let left = match h.attribute(&p, key, Attr::Int(0))? {
                Attr::Int(v) => v,
                Attr::Bool(_) => return Err(Error::Cast(format!("{key} is not an Int"))),
            };
            if left <= 0 {
                h.message(&p, "You have obtained all of your bonus xp from the star.")?;
            }
        }
        h.add_experience(&p, MINING, xp)?;
        let dust = h
            .amount(&p, STAR_DUST)?
            .wrapping_add(h.bank_amount(&p, STAR_DUST)?);
        if dust < 200 {
            h.inventory_add(&p, STAR_DUST, 1)?;
        }
        if h.ring_enabled()? && !h.has_an_item(&p, BLUEPRINT)? {
            self.roll_blueprint(stars, h)?;
        }
        stars.star.dec_dust(h)?;
        Ok(false)
    }

    /// `rollBlueprint(player)`.
    fn roll_blueprint(&mut self, stars: &mut Stars<H>, h: &mut H) -> Result<()> {
        let chance = [10000, 5000, 4000, 3000, 2000, 1000, 750, 500, 250][stars.star.level];
        if roll(h, chance)? {
            let p = self.player.clone();
            h.add_item_or_drop(&p, BLUEPRINT, 1)?;
            h.message(
                &p,
                &colorize("%RWhile mining the star you find an ancient-looking blueprint."),
            )?;
            let name = h.username(&p)?;
            h.news(&format!(
                "{name} found an Ancient Blueprint while mining a shooting star!"
            ))?;
        }
        Ok(())
    }

    /// `message(type)`.
    pub fn message(&mut self, h: &mut H, kind: i32) -> Result<()> {
        if kind == 0 {
            h.message(&self.player.clone(), "You swing your pickaxe at the rock.")?;
        }
        Ok(())
    }

    /// `checkReward()`.
    fn check_reward(&mut self, stars: &mut Stars<H>, h: &mut H) -> Result<bool> {
        let p = self.player.clone();
        let level = 1i32
            .wrapping_add(h.level(&p, MINING)?)
            .wrapping_add(h.familiar_boost(&p, MINING)?);
        let ratio = self.tool.ok_or(Error::Null)?.ratio;
        let host = h.math_random()? * (100.0 * stars.star.rate());
        let client = h.math_random()?
            * (f64::from(level.wrapping_sub(stars.star.mining_level())) * (1.0 + ratio));
        Ok(host < client)
    }
}

/// `StarBonus.run(entity)` for a player: the warnings at 500 and 0 ticks
/// left, then `ticksLeft-- > 0`.
pub fn bonus_run<H: Host + ?Sized>(h: &mut H, p: &H::Player, ticks_left: &mut i32) -> Result<bool> {
    if *ticks_left == 500 {
        h.message(
            p,
            "<col=f0f095>You have 5 minutes of your mining bonus left</col>",
        )?;
    } else if *ticks_left == 0 {
        h.message(p, "<col=FF0000>Your mining bonus has run out!</col>")?;
    }
    let before = *ticks_left;
    *ticks_left = ticks_left.wrapping_sub(1);
    Ok(before > 0)
}

/// `StarBonus.save`: `root["ticksLeft"] = ticksLeft.toString()`.
pub fn bonus_save(ticks_left: i32) -> String {
    ticks_left.to_string()
}

/// `StarBonus.parse`: `root["ticksLeft"].toString().toInt()`.
pub fn bonus_parse(value: &str) -> Result<i32> {
    crate::world::global_items2::parse_int(value).map_err(|_| Error::NumberFormat(value.to_owned()))
}
