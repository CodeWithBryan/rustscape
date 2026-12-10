//! The lunar book: `LunarListeners` (every listener it registers with its
//! bodies and `LunarData`'s tables) and the lunar `MagicSpell` plugins
//! (`MagicImbueSpell`, `VengeanceSpell`, `HealSpell`, `StatRestoreSpell`,
//! `StatBoostSpell`), ported from the pinned sources.
//!
//! The listeners run on `SpellListeners.run` ([`modern::run`]): their keys
//! are [`registered`], their bodies [`invoke`]. The plugins run on
//! `MagicSpell.castSpell` ([`plugins::cast_spell`]): their classes are
//! `plugins::Class`'s lunar variants and their `cast` is [`cast`]. Every
//! outside call is one method of [`Host`] (which extends
//! [`plugins::Host`]), made in the original's order; the replay of
//! `fixtures/modern-spells` records them as the original's recording world
//! does. The entity a service acts on is [`Who`]: the caster, or another
//! player (a target or one of `RegionManager.getLocalPlayers`).
use super::book::{SpellBook, SpellbookChangeSource};
use super::modern::{
    self as m, Animation, Attr, Error, Graphics, ItemNode, Result, Script, Strength, Target,
};
use super::plugins::{self as p, CastTarget, Spell};
use super::runes::SPELL_RUNES;

/// The entity a service acts on: the caster, or another node (a player).
#[derive(Debug)]
pub enum Who<'a, N> {
    Caster,
    Other(&'a N),
}
impl<N> Clone for Who<'_, N> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<N> Copy for Who<'_, N> {}

/// One entry of `RegionManager.getLocalPlayers(location, distance)`.
#[derive(Debug, Clone, PartialEq)]
pub enum Local<N> {
    /// The caster itself (`it == player`).
    Caster,
    Other(N),
}

/// A `Consumables` entry as the share spells read it.
#[derive(Debug, Clone, PartialEq)]
pub enum Consumable {
    /// A `Potion`: its `Consumables` constant's name and its ids (four
    /// doses down to one).
    Potion { name: String, ids: Vec<i32> },
    /// Any other consumable (the cast to `Potion` fails).
    Other,
}

/// The services of the lunar bodies beyond [`plugins::Host`]'s. Each method
/// is one recorded call of the original (its name in the corpus is given),
/// except the plain accessors.
pub trait Host: p::Host {
    /// `node is Player` (a plain read).
    fn is_player_node(&mut self, node: &Self::Node) -> bool;
    /// `player.username` (a plain read).
    fn username(&mut self, who: Who<'_, Self::Node>) -> Result<String>;
    /// `entity.location` (a plain read).
    fn location_of(&mut self, who: Who<'_, Self::Node>) -> Result<[i32; 3]>;

    /// `RegionManager.getLocalPlayers(location, distance)` ("localPlayers").
    fn local_players(&mut self, at: [i32; 3], distance: i32) -> Result<Vec<Local<Self::Node>>>;
    /// `player.isActive` ("active").
    fn active(&mut self, who: Who<'_, Self::Node>) -> Result<bool>;
    /// `player.locks.isInteractionLocked` ("interactionLocked").
    fn interaction_locked_of(&mut self, who: Who<'_, Self::Node>) -> Result<bool>;
    /// `player.settings.isAcceptAid` ("acceptAid").
    fn accept_aid(&mut self, who: Who<'_, Self::Node>) -> Result<bool>;
    /// `player.isTeleBlocked` ("teleBlocked").
    fn tele_blocked_of(&mut self, who: Who<'_, Self::Node>) -> Result<bool>;
    /// `player.ironmanManager.isIronman` ("ironman").
    fn ironman(&mut self, who: Who<'_, Self::Node>) -> Result<bool>;
    /// `entity.zoneMonitor.teleport(type, null)` of the caster
    /// ("zoneTeleport"): whether its zones let it teleport.
    fn zone_teleport(&mut self, kind: i32) -> Result<bool>;
    /// `player.interfaceManager.isOpened` ("interfaceOpened").
    fn interface_opened_of(&mut self, who: Who<'_, Self::Node>) -> Result<bool>;
    /// `player.zoneMonitor.isInZone(name)` of an entity ("inZone").
    fn in_zone_of(&mut self, who: Who<'_, Self::Node>, name: &str) -> Result<bool>;
    /// `properties.combatPulse.isInCombat` ("combatPulseInCombat").
    fn combat_pulse_in_combat(&mut self, who: Who<'_, Self::Node>) -> Result<bool>;
    /// `packetDispatch.sendString(text, iface, child)` ("sendString").
    fn send_string_of(
        &mut self,
        who: Who<'_, Self::Node>,
        text: &str,
        iface: i32,
        child: i32,
    ) -> Result<()>;
    /// `Graphics.send(graphics, location)` ("graphicsAt"): the positioned
    /// graphic for the players around it.
    fn graphics_at(&mut self, graphics: Graphics, at: [i32; 3]) -> Result<()>;
    /// `entity.getAttribute(key, default)` ("getAttribute").
    fn attribute_of(&mut self, who: Who<'_, Self::Node>, key: &str) -> Result<Option<Attr>>;
    /// `entity.setAttribute(key, value)` ("setAttribute").
    fn set_attribute_of(&mut self, who: Who<'_, Self::Node>, key: &str, value: Attr) -> Result<()>;
    /// ContentAPI `openInterface(player, id)` ("openInterface").
    fn open_interface_of(&mut self, who: Who<'_, Self::Node>, id: i32) -> Result<()>;
    /// ContentAPI `setInterfaceText(player, text, iface, child)`
    /// ("interfaceText").
    fn interface_text(
        &mut self,
        who: Who<'_, Self::Node>,
        text: &str,
        iface: i32,
        child: i32,
    ) -> Result<()>;
    /// ContentAPI `openSingleTab(player, id)` ("openSingleTab").
    fn open_single_tab(&mut self, id: i32) -> Result<()>;
    /// ContentAPI `isPoisoned(entity)` ("isPoisoned").
    fn poisoned(&mut self, who: Who<'_, Self::Node>) -> Result<bool>;
    /// ContentAPI `curePoison(entity)` ("curePoison").
    fn cure_poison(&mut self, who: Who<'_, Self::Node>) -> Result<()>;
    /// ContentAPI `sendMessage(player, text)` ("sendMessage").
    fn api_message_of(&mut self, who: Who<'_, Self::Node>, text: &str) -> Result<()>;
    /// `entity.visualize(animation, graphics)` ("visualize").
    fn visualize_of(
        &mut self,
        who: Who<'_, Self::Node>,
        animation: Animation,
        graphics: Graphics,
    ) -> Result<()>;
    /// `entity.graphics(graphics)` ("graphics").
    fn graphics_of(&mut self, who: Who<'_, Self::Node>, graphics: Graphics) -> Result<()>;
    /// `player.face(entity)` or ContentAPI `face(player, entity)`
    /// ("faceEntity"): the entity (the caster itself when a plugin is cast
    /// on its own player) and its id.
    fn face_entity(&mut self, target: Who<'_, Self::Node>, id: i32) -> Result<()>;
    /// `skills.lifepoints` ("lifepoints").
    fn lifepoints(&mut self, who: Who<'_, Self::Node>) -> Result<i32>;
    /// `skills.maximumLifepoints` ("maxLifepoints").
    fn maximum_lifepoints(&mut self, who: Who<'_, Self::Node>) -> Result<i32>;
    /// `skills.getLevel(skill)` of an entity ("level").
    fn level_of(&mut self, who: Who<'_, Self::Node>, skill: i32) -> Result<i32>;
    /// `skills.getStaticLevel(skill)` ("staticLevel").
    fn static_level(&mut self, who: Who<'_, Self::Node>, skill: i32) -> Result<i32>;
    /// `skills.heal(amount)` ("heal").
    fn heal(&mut self, who: Who<'_, Self::Node>, amount: i32) -> Result<()>;
    /// ContentAPI `impact(player, amount, NORMAL)` on the caster ("impact").
    fn impact(&mut self, amount: i32) -> Result<()>;
    /// `impactHandler.manualHit(player, amount, type)` on the caster
    /// ("manualHit"): the hitsplat type's name, or `None`.
    fn manual_hit(&mut self, amount: i32, kind: Option<&str>) -> Result<()>;
    /// `settings.runEnergy` ("runEnergy").
    fn run_energy(&mut self, who: Who<'_, Self::Node>) -> Result<f64>;
    /// `settings.runEnergy = value` ("setRunEnergy").
    fn set_run_energy(&mut self, who: Who<'_, Self::Node>, value: f64) -> Result<()>;
    /// `settings.specialEnergy` ("specialEnergy").
    fn special_energy(&mut self, who: Who<'_, Self::Node>) -> Result<i32>;
    /// `settings.specialEnergy = value` ("setSpecialEnergy").
    fn set_special_energy(&mut self, who: Who<'_, Self::Node>, value: i32) -> Result<()>;
    /// ContentAPI `freeSlots(player)` ("freeSlots").
    fn free_slots(&mut self) -> Result<i32>;
    /// ContentAPI `removeItem(player, Item(id, amount))` from the inventory
    /// ("removeItem").
    fn remove_item(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `RandomFunction.randomDouble(max)` ("randomDouble").
    fn random_double(&mut self, max: f64) -> Result<f64>;
    /// `animationDuration(Animation(id))` or `Animation(id).duration`
    /// ("animationDuration").
    fn animation_duration(&mut self, id: i32) -> Result<i32>;
    /// ContentAPI `delayEntity(player, ticks)` ("delayEntity").
    fn delay_entity(&mut self, ticks: i32) -> Result<()>;
    /// ContentAPI `sendGraphics(id, location)` ("sendGraphics").
    fn send_graphics(&mut self, id: i32, at: [i32; 3]) -> Result<()>;
    /// ContentAPI `resetAnimator(player)` ("resetAnimator").
    fn reset_animator(&mut self) -> Result<()>;
    /// `getOrStartTimer<T>(player)` ("getOrStartTimer").
    fn get_or_start_timer(&mut self, identifier: &str) -> Result<()>;
    /// `SkillRestore.getHealAmount(player)` of that timer ("healAmount").
    fn heal_amount(&mut self) -> Result<i32>;
    /// `teleporter.send(location, type)` ("teleport").
    fn teleport_as(&mut self, at: [i32; 3], kind: &str) -> Result<bool>;
    /// The pulse's `delay = ticks` ("pulseDelay").
    fn pulse_delay(&mut self, ticks: i32) -> Result<()>;

    /// `CompostBins.forObject(scenery) != null` ("compostBin").
    fn compost_bin(&mut self, node: &Self::Node) -> Result<bool>;
    /// `CompostBins.forObjectID(id) != null` ("compostBinId").
    fn compost_bin_id(&mut self, id: i32) -> Result<bool>;
    /// `FarmingPatch.forObject(scenery) != null` ("farmingPatch").
    fn farming_patch(&mut self, node: &Self::Node) -> Result<bool>;
    /// `fPatch.getPatchFor(player)` ("patchFor").
    fn patch_for(&mut self) -> Result<()>;
    /// A `Patch` read ("patch"): `isWeedy`, `isEmptyAndWeeded`, `isGrown`,
    /// `isDead`, `isDiseased`, `isFertilized`.
    fn patch(&mut self, query: &str) -> Result<bool>;
    /// `patch.cureDisease()` ("cureDisease").
    fn cure_disease(&mut self) -> Result<()>;
    /// `patch.compost = CompostType.SUPERCOMPOST` ("compost").
    fn supercompost(&mut self) -> Result<()>;

    /// `npc.definition.name` ("npcName").
    fn npc_name(&mut self, node: &Self::Node) -> Result<String>;
    /// `npc.definition.combatLevel` ("npcCombatLevel").
    fn npc_combat_level(&mut self, node: &Self::Node) -> Result<i32>;
    /// `npc.definition.handlers[LIFEPOINTS]` as text, `None` for null
    /// ("npcLifepoints").
    fn npc_lifepoints(&mut self, node: &Self::Node) -> Result<Option<String>>;
    /// `npc.getSwingHandler(false).calculateHit(npc, player, 1.0)`
    /// ("npcMaxHit").
    fn npc_max_hit(&mut self, node: &Self::Node) -> Result<i32>;
    /// `npc.isPoisonImmune` ("poisonImmune").
    fn npc_poison_immune(&mut self, node: &Self::Node) -> Result<bool>;

    /// ContentAPI `addItemOrDrop(player, id, amount)` ("addItemOrDrop").
    fn add_item_or_drop(&mut self, id: i32, amount: i32) -> Result<()>;
    /// `player.skills.prayerPoints` ("prayerPoints").
    fn prayer_points(&mut self) -> Result<f64>;
    /// `player.skills.decrementPrayerPoints(amount)` ("decrementPrayer").
    fn decrement_prayer_points(&mut self, amount: f64) -> Result<()>;
    /// `player.getExtension<WeaponInterface>(...) != null` ("extension").
    fn weapon_interface(&mut self) -> Result<bool>;
    /// `weaponInterface.selectAutoSpell(button, adjustAttackStyle, forced)`
    /// ("selectAutoSpell").
    fn select_auto_spell(&mut self, button: i32, adjust: bool, forced: bool) -> Result<()>;
    /// `player.dispatch(SpellbookChangeEvent(old, new, source))`
    /// ("dispatch").
    fn spellbook_change(
        &mut self,
        old: SpellBook,
        new: SpellBook,
        source: SpellbookChangeSource,
    ) -> Result<()>;
    /// `player.spellBookManager.setSpellBook(book)` ("setSpellBook").
    fn set_spell_book(&mut self, book: SpellBook) -> Result<()>;
    /// `player.spellBookManager.update(player)`: the book's tab and varbit
    /// 357 ("updateSpellBook").
    fn update_spell_book(&mut self) -> Result<()>;
    /// SpellbookSwapDialogue's `interpreter.sendOptions(title, options)`
    /// ("options").
    fn swap_options(&mut self, title: &str, options: &[&str]) -> Result<()>;
    /// `player.interfaceManager.openTab(Component(id))` ("openTab").
    fn open_tab(&mut self, id: i32) -> Result<()>;
    /// SpellbookSwapDialogue's `end()`: the interpreter closes it
    /// ("endDialogue").
    fn end_dialogue(&mut self) -> Result<()>;

    /// `Consumables.getConsumableById(id)?.consumable` ("consumable").
    fn consumable(&mut self, id: i32) -> Result<Option<Consumable>>;
    /// `potion.getEffect().activate(player)` ("potionEffect").
    fn potion_effect(&mut self, who: Who<'_, Self::Node>, potion: &str) -> Result<()>;
}

// ------------------------------------------------------------------ data

/// `Lunar.*` button ids.
pub mod button {
    pub const BARBARIAN_TELEPORT: i32 = 0;
    pub const CURE_OTHER: i32 = 1;
    pub const FERTILE_SOIL: i32 = 2;
    pub const CURE_GROUP: i32 = 3;
    pub const NPC_CONTACT: i32 = 4;
    pub const ENERGY_TRANSFER: i32 = 5;
    pub const MONSTER_EXAMINE: i32 = 6;
    pub const HUMIDIFY: i32 = 7;
    pub const HUNTER_KIT: i32 = 8;
    pub const STAT_SPY: i32 = 9;
    pub const DREAM: i32 = 10;
    pub const PLANK_MAKE: i32 = 11;
    pub const SPELLBOOK_SWAP: i32 = 12;
    pub const MAGIC_IMBUE: i32 = 13;
    pub const VENGEANCE: i32 = 14;
    pub const BAKE_PIE: i32 = 15;
    pub const HOME_TELEPORT: i32 = 16;
    pub const FISHING_GUILD_TELEPORT: i32 = 17;
    pub const KHAZARD_TELEPORT: i32 = 18;
    pub const VENGEANCE_OTHER: i32 = 19;
    pub const MOONCLAN_TELEPORT: i32 = 20;
    pub const CATHERBY_TELEPORT: i32 = 21;
    pub const STRING_JEWELLERY: i32 = 22;
    pub const CURE_ME: i32 = 23;
    pub const WATERBIRTH_TELEPORT: i32 = 24;
    pub const SUPERGLASS_MAKE: i32 = 25;
    pub const BOOST_POTION_SHARE: i32 = 26;
    pub const STAT_RESTORE_POT_SHARE: i32 = 27;
    pub const ICE_PLATEAU_TELEPORT: i32 = 28;
    pub const HEAL_OTHER: i32 = 29;
    pub const HEAL_GROUP: i32 = 30;
    pub const OURANIA_TELEPORT: i32 = 31;
    pub const CURE_PLANT: i32 = 32;
    pub const MOONCLAN_GROUP_TELEPORT: i32 = 33;
    pub const WATERBIRTH_GROUP_TELEPORT: i32 = 34;
    pub const BARBARIAN_GROUP_TELEPORT: i32 = 35;
    pub const KHAZARD_GROUP_TELEPORT: i32 = 36;
    pub const FISHING_GUILD_GROUP_TELEPORT: i32 = 37;
    pub const CATHERBY_GROUP_TELEPORT: i32 = 38;
    pub const ICE_PLATEAU_GROUP_TELEPORT: i32 = 39;
}

/// `Items` ids the bodies name.
pub const ASTRAL: i32 = 9075;
pub const FIRE: i32 = 554;
pub const WATER: i32 = 555;
pub const AIR: i32 = 556;
pub const EARTH: i32 = 557;
pub const MIND: i32 = 558;
pub const BODY: i32 = 559;
pub const DEATH: i32 = 560;
pub const NATURE: i32 = 561;
pub const LAW: i32 = 563;
pub const COSMIC: i32 = 564;
pub const BLOOD: i32 = 565;
pub const HUNTER_KIT: i32 = 11159;
pub const MOLTEN_GLASS: i32 = 1775;
pub const BUCKET_OF_SAND: i32 = 1783;
pub const SODA_ASH: i32 = 1781;
pub const SEAWEED: i32 = 401;
pub const SWAMP_WEED: i32 = 10978;
pub const COINS: i32 = 995;
pub const VIAL: i32 = 229;

/// `Skills` slots.
const HITPOINTS: i32 = 3;
const COOKING: i32 = 7;
const CRAFTING: i32 = 12;

/// A teleport listener: level, runes, experience, destination and, for a
/// group teleport, the destination's name.
pub struct Teleport {
    pub button: i32,
    pub level: i32,
    pub runes: &'static [(i32, i32)],
    pub experience: f64,
    pub at: [i32; 3],
    pub group: Option<&'static str>,
}

const MOONCLAN: [i32; 3] = [2111, 3916, 0];
const WATERBIRTH: [i32; 3] = [2527, 3739, 0];
const BARBARIAN: [i32; 3] = [2544, 3572, 0];
const KHAZARD: [i32; 3] = [2656, 3157, 0];
const FISHING_GUILD: [i32; 3] = [2611, 3393, 0];
const CATHERBY: [i32; 3] = [2804, 3433, 0];
const ICE_PLATEAU: [i32; 3] = [2972, 3873, 0];
/// The lunar home teleport's destination.
pub const LUNAR_HOME: [i32; 3] = [2100, 3914, 0];

const fn tele(
    button: i32,
    level: i32,
    runes: &'static [(i32, i32)],
    experience: f64,
    at: [i32; 3],
    group: Option<&'static str>,
) -> Teleport {
    Teleport {
        button,
        level,
        runes,
        experience,
        at,
        group,
    }
}

/// The teleport listeners in `defineListeners` order.
pub const TELEPORTS: [Teleport; 15] = {
    use self::button as b;
    [
        tele(
            b::MOONCLAN_TELEPORT,
            69,
            &[(ASTRAL, 2), (LAW, 1), (EARTH, 2)],
            66.0,
            MOONCLAN,
            None,
        ),
        tele(
            b::MOONCLAN_GROUP_TELEPORT,
            70,
            &[(ASTRAL, 2), (LAW, 1), (EARTH, 4)],
            67.0,
            MOONCLAN,
            Some("Moonclan Island"),
        ),
        tele(
            b::OURANIA_TELEPORT,
            71,
            &[(ASTRAL, 2), (LAW, 1), (EARTH, 6)],
            69.0,
            [2469, 3247, 0],
            None,
        ),
        tele(
            b::WATERBIRTH_TELEPORT,
            72,
            &[(ASTRAL, 2), (LAW, 1), (WATER, 1)],
            71.0,
            WATERBIRTH,
            None,
        ),
        tele(
            b::WATERBIRTH_GROUP_TELEPORT,
            73,
            &[(ASTRAL, 2), (LAW, 1), (WATER, 5)],
            72.0,
            WATERBIRTH,
            Some("Waterbirth Island"),
        ),
        tele(
            b::BARBARIAN_TELEPORT,
            75,
            &[(ASTRAL, 2), (LAW, 2), (FIRE, 3)],
            76.0,
            BARBARIAN,
            None,
        ),
        // The original's level is 77 for the group (its comment says 76).
        tele(
            b::BARBARIAN_GROUP_TELEPORT,
            77,
            &[(ASTRAL, 2), (LAW, 2), (FIRE, 6)],
            77.0,
            BARBARIAN,
            Some("Barbarian Outpost"),
        ),
        tele(
            b::KHAZARD_TELEPORT,
            78,
            &[(ASTRAL, 2), (LAW, 2), (WATER, 4)],
            80.0,
            KHAZARD,
            None,
        ),
        tele(
            b::KHAZARD_GROUP_TELEPORT,
            79,
            &[(ASTRAL, 2), (LAW, 2), (WATER, 8)],
            81.0,
            KHAZARD,
            Some("Port Khazard"),
        ),
        tele(
            b::FISHING_GUILD_TELEPORT,
            85,
            &[(ASTRAL, 3), (LAW, 3), (WATER, 10)],
            89.0,
            FISHING_GUILD,
            None,
        ),
        tele(
            b::FISHING_GUILD_GROUP_TELEPORT,
            86,
            &[(ASTRAL, 3), (LAW, 3), (WATER, 14)],
            90.0,
            FISHING_GUILD,
            Some("Fishing Guild"),
        ),
        tele(
            b::CATHERBY_TELEPORT,
            87,
            &[(ASTRAL, 3), (LAW, 3), (WATER, 10)],
            92.0,
            CATHERBY,
            None,
        ),
        tele(
            b::CATHERBY_GROUP_TELEPORT,
            88,
            &[(ASTRAL, 3), (LAW, 3), (WATER, 15)],
            93.0,
            CATHERBY,
            Some("Catherby"),
        ),
        tele(
            b::ICE_PLATEAU_TELEPORT,
            89,
            &[(ASTRAL, 3), (LAW, 3), (WATER, 8)],
            96.0,
            ICE_PLATEAU,
            None,
        ),
        tele(
            b::ICE_PLATEAU_GROUP_TELEPORT,
            90,
            &[(ASTRAL, 3), (LAW, 3), (WATER, 16)],
            99.0,
            ICE_PLATEAU,
            Some("Ice Plateau"),
        ),
    ]
};

/// `StringJewelleryItems`: unstrung and strung, in declaration order.
pub const STRING_JEWELLERY: [(i32, i32); 10] = [
    (1673, 1692),
    (1675, 1694),
    (1677, 1696),
    (1679, 1698),
    (1681, 1700),
    (1683, 1702),
    (6579, 6581),
    (4082, 4081),
    (1714, 1716),
    (1720, 1722),
];

/// `HumidifyItems`: empty and full, in declaration order.
pub const HUMIDIFY: [(i32, i32); 20] = [
    (229, 227),
    (1831, 1823),
    (1829, 1823),
    (1827, 1823),
    (1825, 1823),
    (1925, 1929),
    (1923, 1921),
    (1935, 1937),
    (5331, 5340),
    (5333, 5340),
    (5334, 5340),
    (5335, 5340),
    (5336, 5340),
    (5337, 5340),
    (5338, 5340),
    (5339, 5340),
    (6667, 6668),
    (7688, 7690),
    (731, 732),
    (1980, 4458),
];

/// `PlankType`: log, plank and price.
pub const PLANKS: [(i32, i32, i32); 4] = [
    (1511, 960, 70),
    (1521, 8778, 175),
    (6333, 8780, 350),
    (6332, 8782, 1050),
];

/// `HunterKitInteraction`'s contents.
pub const HUNTER_KIT_CONTENTS: [i32; 7] = [10150, 10010, 10006, 10031, 10029, 596, 10008];

/// `statSpySkills`: skill and the two children.
pub const STAT_SPY_SKILLS: [(i32, i32, i32); 24] = [
    (0, 1, 2),
    (3, 5, 6),
    (14, 9, 10),
    (2, 13, 14),
    (16, 17, 18),
    (13, 21, 22),
    (1, 25, 26),
    (15, 29, 30),
    (10, 33, 34),
    (4, 37, 38),
    (17, 41, 42),
    (7, 45, 46),
    (5, 49, 50),
    (12, 53, 54),
    (11, 57, 58),
    (6, 61, 62),
    (9, 65, 66),
    (8, 69, 70),
    (20, 73, 74),
    (18, 77, 78),
    (19, 81, 82),
    (22, 85, 86),
    (21, 89, 90),
    (23, 93, 94),
];

/// The interfaces the bodies open.
pub const TELEPORT_OTHER: i32 = 326;
pub const NPC_CONTACT_INTERFACE: i32 = 429;
pub const MONSTER_STAT: i32 = 522;
pub const PLAYER_STATS: i32 = 523;
/// The spellbook swap dialogue's id.
pub const SWAP_DIALOGUE: i32 = 3_264_731;

// ------------------------------------------------------------------ listeners

/// A body `LunarListeners.defineListeners` registers with `onCast`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Listener {
    Home,
    /// A row of [`TELEPORTS`].
    Teleport(usize),
    BakePie,
    CurePlant,
    MonsterExamine,
    NpcContact,
    CureOther,
    Humidify,
    CureMe,
    HunterKit,
    CureGroup,
    StatSpy,
    SuperglassMake,
    Dream,
    StringJewellery,
    FertileSoil,
    PlankMake,
    EnergyTransfer,
    SpellbookSwap,
}

/// The `onCast` registrations (all generic keys, the default range 10).
pub fn registered(button: i32, kind: i32) -> Option<Listener> {
    use self::button as b;
    use Listener::*;
    use m::kind as k;
    if kind == k::NONE
        && let Some(row) = TELEPORTS.iter().position(|t| t.button == button)
    {
        return Some(Teleport(row));
    }
    Some(match (button, kind) {
        (b::HOME_TELEPORT, k::NONE) => Home,
        (b::BAKE_PIE, k::NONE) => BakePie,
        (b::CURE_PLANT, k::OBJECT) => CurePlant,
        (b::MONSTER_EXAMINE, k::NPC) => MonsterExamine,
        (b::NPC_CONTACT, k::NONE) => NpcContact,
        (b::CURE_OTHER, k::PLAYER) => CureOther,
        (b::HUMIDIFY, k::NONE) => Humidify,
        (b::CURE_ME, k::NONE) => CureMe,
        (b::HUNTER_KIT, k::NONE) => HunterKit,
        (b::CURE_GROUP, k::NONE) => CureGroup,
        (b::STAT_SPY, k::PLAYER) => StatSpy,
        (b::SUPERGLASS_MAKE, k::NONE) => SuperglassMake,
        (b::DREAM, k::NONE) => Dream,
        (b::STRING_JEWELLERY, k::NONE) => StringJewellery,
        (b::FERTILE_SOIL, k::OBJECT) => FertileSoil,
        (b::PLANK_MAKE, k::ITEM) => PlankMake,
        (b::ENERGY_TRANSFER, k::PLAYER) => EnergyTransfer,
        (b::SPELLBOOK_SWAP, k::NONE) => SpellbookSwap,
        _ => return None,
    })
}

/// Every registration key of `LunarListeners` with its range.
pub fn registrations() -> Vec<String> {
    let mut keys = Vec::new();
    for button in 0..64 {
        for kind in [
            m::kind::NPC,
            m::kind::OBJECT,
            m::kind::ITEM,
            m::kind::PLAYER,
            m::kind::NONE,
        ] {
            if registered(button, kind).is_some() {
                keys.push(format!("lunar:{button}:{kind}=10"));
            }
        }
    }
    keys
}

/// The caster, as the entity a service acts on.
fn me<'a, N>() -> Who<'a, N> {
    Who::Caster
}

/// `SpellListener.visualizeSpell(player, anim, gfx, height, soundID)` on an
/// entity: the entity's own `tablet-spell` attribute is read.
fn visualize_spell<H: Host>(
    h: &mut H,
    who: Who<'_, H::Node>,
    anim: i32,
    gfx: i32,
    height: i32,
    sound: i32,
) -> Result<()> {
    if attr_bool_of(h, who, "tablet-spell")? {
        return Ok(());
    }
    h.visualize_of(
        who,
        Animation {
            id: anim,
            priority: "MID",
        },
        Graphics {
            id: gfx,
            height,
            delay: 0,
        },
    )?;
    if sound != -1 {
        let at = h.location_of(who)?;
        h.global_audio(at, sound, 0, 1, 8)?;
    }
    Ok(())
}

fn attr_bool_of<H: Host>(h: &mut H, who: Who<'_, H::Node>, key: &str) -> Result<bool> {
    match h.attribute_of(who, key)? {
        None => Ok(false),
        Some(Attr::Bool(v)) => Ok(v),
        Some(_) => Err(Error::Cast),
    }
}

/// `SpellListener.removeRunes(player, removeAttr)`.
fn remove_runes<H: Host>(h: &mut H, remove_attr: bool) -> Result<()> {
    if remove_attr {
        return m::remove_runes(h);
    }
    let runes = match h.attribute(SPELL_RUNES)? {
        None => Vec::new(),
        Some(Attr::Items(items)) => items,
        Some(_) => return Err(Error::Cast),
    };
    h.inventory_remove(&runes).map(|_| ())
}

/// The body of a listener (the `onCast` lambda).
pub fn invoke<H: Host>(h: &mut H, listener: Listener, node: &Target<H::Node>) -> Result<()> {
    use Listener::*;
    match listener {
        Home => {
            m::requires(h, 0, &[])?;
            m::home_teleport(h, LUNAR_HOME)?;
            m::set_delay(h, 5)
        }
        Teleport(row) => {
            let t = &TELEPORTS[row];
            m::requires(h, t.level, t.runes)?;
            if !h.tele_blocked_of(me())? {
                let at = h.location_of(me())?;
                h.global_audio(at, TELEPORT_ALL, 0, 1, 8)?;
            }
            match t.group {
                None => send_teleport(h, t.experience, t.at),
                Some(name) => send_group_teleport(h, t.experience, name, t.at),
            }
        }
        BakePie => {
            m::requires(h, 65, &[(ASTRAL, 1), (FIRE, 5), (WATER, 4)])?;
            bake_pie(h)
        }
        CurePlant => {
            m::requires(h, 66, &[(ASTRAL, 1), (EARTH, 8)])?;
            let Target::Node(obj, _) = node else {
                return Err(Error::Null);
            };
            cure_plant(h, obj)
        }
        MonsterExamine => {
            m::requires(h, 66, &[(ASTRAL, 1), (MIND, 1), (COSMIC, 1)])?;
            let Target::Node(npc, id) = node else {
                return Err(Error::Null);
            };
            monster_examine(h, npc, *id)
        }
        NpcContact => {
            m::requires(h, 67, &[(ASTRAL, 1), (COSMIC, 1), (AIR, 2)])?;
            h.open_interface_of(me(), NPC_CONTACT_INTERFACE)?;
            h.set_attribute_of(me(), "contact-caller", Attr::Str(CONTACT_LAMBDA.into()))
        }
        CureOther => {
            m::requires(h, 68, &[(ASTRAL, 1), (LAW, 1), (EARTH, 10)])?;
            match node {
                Target::Node(n, id) => cure_other(h, n, *id),
                _ => Ok(()),
            }
        }
        Humidify => {
            m::requires(h, 68, &[(ASTRAL, 1), (WATER, 3), (FIRE, 1)])?;
            humidify(h)
        }
        CureMe => {
            m::requires(h, 71, &[(ASTRAL, 2), (LAW, 1), (COSMIC, 2)])?;
            cure_me(h)
        }
        HunterKit => {
            m::requires(h, 71, &[(ASTRAL, 2), (EARTH, 2)])?;
            if h.free_slots()? == 0 {
                return h.api_message("Not enough inventory space!");
            }
            remove_runes(h, true)?;
            if h.add_item(HUNTER_KIT, 1)? {
                visualize_spell(h, me(), 6303, 1074, 0, 3615)?;
                m::add_xp(h, 70.0)?;
                m::set_delay(h, 2)?;
            }
            Ok(())
        }
        CureGroup => {
            m::requires(h, 74, &[(ASTRAL, 2), (LAW, 2), (COSMIC, 2)])?;
            cure_group(h)
        }
        StatSpy => {
            m::requires(h, 75, &[(COSMIC, 2), (ASTRAL, 2), (BODY, 5)])?;
            match node {
                Target::Node(n, id) => stat_spy(h, n, *id),
                _ => Ok(()),
            }
        }
        SuperglassMake => {
            m::requires(h, 77, &[(ASTRAL, 2), (FIRE, 6), (AIR, 10)])?;
            superglass_make(h)
        }
        Dream => {
            m::requires(h, 79, &[(ASTRAL, 2), (BODY, 5), (COSMIC, 1)])?;
            dream(h)
        }
        StringJewellery => {
            m::requires(h, 80, STRING_RUNES)?;
            let mut items = Vec::new();
            for item in h.inventory_slots()?.into_iter().flatten() {
                if STRING_JEWELLERY.iter().any(|(u, _)| *u == item.id) {
                    items.push(item);
                }
            }
            h.run_pulse(p::Pulse::StringJewellery { items, counter: 0 })
        }
        FertileSoil => {
            m::requires(h, 83, &[(ASTRAL, 3), (NATURE, 2), (EARTH, 15)])?;
            match node {
                Target::Node(n, id) => fertile_soil(h, n, *id),
                _ => Ok(()),
            }
        }
        PlankMake => {
            m::requires(h, 86, &[(ASTRAL, 2), (NATURE, 1), (EARTH, 15)])?;
            let Target::Item(item) = node else {
                return Err(Error::Null);
            };
            plank_make(h, *item)
        }
        EnergyTransfer => {
            m::requires(h, 91, &[(ASTRAL, 3), (LAW, 2), (NATURE, 1)])?;
            match node {
                Target::Node(n, id) => energy_transfer(h, n, *id),
                _ => Ok(()),
            }
        }
        SpellbookSwap => {
            m::requires(h, 96, &[(LAW, 1), (COSMIC, 2), (ASTRAL, 3)])?;
            h.lock(4)?;
            visualize_spell(h, me(), 6299, 1062, 0, -1)?;
            h.remove_weak_scripts()?;
            h.open_dialogue(SWAP_DIALOGUE)?;
            h.register_timer("spellbook:swap", 200)?;
            m::set_delay(h, 3)
        }
    }
}

/// `Sounds.TELEPORT_ALL_200`.
const TELEPORT_ALL: i32 = 200;
const STRING_RUNES: &[(i32, i32)] = &[(ASTRAL, 2), (EARTH, 10), (WATER, 5)];
/// The class of `npcContact`'s lambda (the `contact-caller` attribute).
pub const CONTACT_LAMBDA: &str = "content.global.skill.magic.lunar.LunarListeners$npcContact$1";

/// `sendTeleport(player, xp, location)`.
fn send_teleport<H: Host>(h: &mut H, experience: f64, at: [i32; 3]) -> Result<()> {
    if h.teleport_as(at, "LUNAR")? {
        m::add_xp(h, experience)?;
        remove_runes(h, true)?;
        m::set_delay(h, 5)?;
    }
    Ok(())
}

/// `sendGroupTeleport(player, xp, destName, location)`.
fn send_group_teleport<H: Host>(
    h: &mut H,
    experience: f64,
    name: &str,
    at: [i32; 3],
) -> Result<()> {
    let here = h.location_of(me())?;
    let caster = h.username(me())?;
    for local in h.local_players(here, 1)? {
        let Local::Other(other) = local else {
            continue;
        };
        let it = Who::Other(&other);
        if h.tele_blocked_of(it)? || !h.active(it)? || !h.accept_aid(it)? || h.ironman(it)? {
            continue;
        }
        h.set_attribute_of(it, "t-o_location", Attr::Location(at))?;
        h.open_interface_of(it, TELEPORT_OTHER)?;
        h.interface_text(it, &caster, TELEPORT_OTHER, 1)?;
        h.interface_text(it, name, TELEPORT_OTHER, 3)?;
    }
    send_teleport(h, experience, at)
}

/// SpellbookSwapDialogue's title.
pub const SWAP_TITLE: &str = "Select a Spellbook";

/// `SpellbookSwapDialogue.open(args)`: the perk (more than one argument)
/// offers all three books, the spell the other two.
pub fn swap_open<H: Host>(h: &mut H, perk: bool) -> Result<bool> {
    if perk {
        h.swap_options(SWAP_TITLE, &["Modern", "Ancient", "Lunar"])?;
    } else {
        h.swap_options(SWAP_TITLE, &["Ancient", "Modern"])?;
    }
    Ok(true)
}

/// `SpellbookSwapDialogue.handle(interfaceId, buttonId)` at `stage` (the
/// stage never moves from 0: every answer ends the dialogue).
pub fn swap_handle<H: Host>(h: &mut H, perk: bool, stage: i32, button: i32) -> Result<bool> {
    if stage != 0 {
        return Ok(true);
    }
    if perk {
        // SpellBook.values()[buttonId - 1].
        let book = usize::try_from(button.wrapping_sub(1))
            .ok()
            .and_then(|i| SpellBook::ALL.get(i).copied())
            .ok_or(Error::Index)?;
        h.set_spell_book(book)?;
        h.open_tab(book.interface_id())?;
        h.end_dialogue()?;
        return Ok(true);
    }
    let book = if button == 1 {
        SpellBook::Ancient
    } else {
        SpellBook::Modern
    };
    if book == SpellBook::Ancient && !h.has_requirement("Desert Treasure", true)? {
        h.packet_message("You need to complete Desert Treasure to use Ancient Magicks.")?;
        h.end_dialogue()?;
        return Ok(true);
    }
    // player.getAttribute("spell:runes", new ArrayList<>()).
    let runes = match h.attribute("spell:runes")? {
        None => Vec::new(),
        Some(Attr::Items(items)) => items,
        Some(_) => return Err(Error::Cast),
    };
    if !runes.is_empty() && h.inventory_remove(&runes)? {
        h.remove_attribute("spell:runes")?;
        h.remove_attribute("tablet-spell")?;
    }
    h.add_experience(m::MAGIC, 130.0)?;
    h.spellbook_change(
        SpellBook::Lunar,
        book,
        SpellbookChangeSource::SpellbookSwapCast,
    )?;
    h.set_spell_book(book)?;
    h.open_tab(book.interface_id())?;
    h.packet_message(
        "You have 2 minutes before your spellbook changes back to the Lunar Spellbook!",
    )?;
    h.end_dialogue()?;
    Ok(true)
}

/// The `contact-caller` lambda NPCContactInterface invokes.
pub fn contact_caller<H: Host>(h: &mut H) -> Result<()> {
    remove_runes(h, true)?;
    m::add_xp(h, 63.0)?;
    m::set_delay(h, 3)?;
    visualize_spell(h, me(), 4413, 728, 130, 3618)
}

fn bake_pie<H: Host>(h: &mut H) -> Result<()> {
    let mut pies = Vec::new();
    for item in h.inventory_slots()?.into_iter().flatten() {
        let Some(pie) = crate::world::cooking::for_id(item.id) else {
            continue;
        };
        if !pie.name.to_lowercase().contains("pie") {
            continue;
        }
        if h.level(COOKING)? < pie.level {
            continue;
        }
        pies.push(item);
    }
    if pies.is_empty() {
        h.message("You have no pies which you have the level to cook.")?;
        return Err(Error::IllegalState);
    }
    h.run_pulse(p::Pulse::BakePie { pies, counter: 0 })
}

/// The bake-pie pulse's `pulse()`.
pub fn bake_pie_pulse<H: Host>(h: &mut H, pies: &mut Vec<ItemNode>, counter: i32) -> Result<bool> {
    let Some(item) = pies.first().copied() else {
        return Ok(true);
    };
    if counter == 0 {
        let d = h.animation_duration(4413)?;
        h.pulse_delay(d.wrapping_add(1))?;
    }
    let pie = crate::world::cooking::for_id(item.id).ok_or(Error::Null)?;
    visualize_spell(h, me(), 4413, 746, 75, 2879)?;
    m::add_xp(h, 60.0)?;
    h.add_experience(COOKING, pie.experience)?;
    m::set_delay(h, 3)?;
    h.inventory_remove(&[(item.id, item.amount)])?;
    h.inventory_add(pie.cooked, 1)?;
    pies.remove(0);
    remove_runes(h, pies.is_empty())?;
    Ok(false)
}

fn cure_plant<H: Host>(h: &mut H, obj: &H::Node) -> Result<()> {
    let refuse = |h: &mut H, text: &str| -> Result<()> {
        h.api_message(text)?;
        Err(Error::IllegalState)
    };
    if h.compost_bin(obj)? {
        return refuse(h, "Bins don't often get diseased.");
    }
    if !h.farming_patch(obj)? {
        return refuse(h, "Umm... this spell won't cure that!");
    }
    h.patch_for()?;
    if h.patch("isWeedy")? {
        return refuse(h, "The weeds are healthy enough already.");
    }
    if h.patch("isEmptyAndWeeded")? {
        return refuse(h, "There's nothing there to cure.");
    }
    if h.patch("isGrown")? {
        return refuse(h, "That's not diseased.");
    }
    if h.patch("isDead")? {
        return refuse(
            h,
            "It says 'Cure' not 'Resurrect'. Although death may arise from disease, it is not in itself a disease and hence cannot be cured. So there.",
        );
    }
    if !h.patch("isDiseased")? {
        return refuse(h, "It is growing just fine.");
    }
    h.cure_disease()?;
    remove_runes(h, true)?;
    m::add_xp(h, 60.0)?;
    visualize_spell(h, me(), 4409, 748, 100, 2882)?;
    m::set_delay(h, 3)
}

fn monster_examine<H: Host>(h: &mut H, npc: &H::Node, id: i32) -> Result<()> {
    let there = h.node_location(npc)?.ok_or(Error::Null)?;
    let here = h.location_of(me())?;
    if !(there[2] == here[2] && p::distance(there, here) <= 15.0) {
        h.api_message("You must get closer to use this spell.")?;
        return Err(Error::IllegalState);
    }
    h.face_entity(Who::Other(npc), id)?;
    visualize_spell(h, me(), 6293, 1060, 0, 3620)?;
    remove_runes(h, true)?;
    m::add_xp(h, 66.0)?;
    m::set_delay(h, 3)?;
    h.open_single_tab(MONSTER_STAT)?;
    let name = h.npc_name(npc)?;
    h.interface_text(me(), &format!("Monster name : {name}"), MONSTER_STAT, 0)?;
    let level = h.npc_combat_level(npc)?;
    h.interface_text(me(), &format!("Combat Level : {level}"), MONSTER_STAT, 1)?;
    let hp = h.npc_lifepoints(npc)?.unwrap_or_else(|| "0".into());
    h.interface_text(me(), &format!("Hitpoints : {hp}"), MONSTER_STAT, 2)?;
    let hit = h.npc_max_hit(npc)?;
    h.interface_text(me(), &format!("Max hit : {hit}"), MONSTER_STAT, 3)?;
    let status = if h.npc_poison_immune(npc)? {
        "This creature is immune to poison."
    } else {
        "This creature is not immune to poison."
    };
    h.interface_text(me(), status, MONSTER_STAT, 4)
}

/// The checks the "other player" spells share: a player, active and not
/// interaction locked, accepting aid.
fn aid_target<H: Host>(h: &mut H, node: &H::Node, not_player: &str, no_aid: &str) -> Result<()> {
    if !h.is_player_node(node) {
        h.api_message(not_player)?;
        return Err(Error::IllegalState);
    }
    let it = Who::Other(node);
    if !h.active(it)? || h.interaction_locked_of(it)? {
        h.api_message("This player is busy.")?;
        return Err(Error::IllegalState);
    }
    if !h.accept_aid(it)? {
        h.api_message(no_aid)?;
        return Err(Error::IllegalState);
    }
    Ok(())
}

fn cure_other<H: Host>(h: &mut H, node: &H::Node, id: i32) -> Result<()> {
    aid_target(
        h,
        node,
        "You can only cast this spell on other players.",
        "This player is not accepting any aid.",
    )?;
    let it = Who::Other(node);
    if !h.poisoned(it)? {
        h.api_message("This player is not poisoned.")?;
        return Err(Error::IllegalState);
    }
    h.face_entity(Who::Other(node), id)?;
    visualize_spell(h, me(), 4411, 736, 130, 2886)?;
    visualize_spell(h, it, -1, 736, 130, 2889)?;
    remove_runes(h, true)?;
    h.cure_poison(it)?;
    h.api_message_of(it, "You have been cured of poison.")?;
    m::add_xp(h, 65.0)
}

fn humidify<H: Host>(h: &mut H) -> Result<()> {
    let mut empties = Vec::new();
    for item in h.inventory_slots()?.into_iter().flatten() {
        if HUMIDIFY.iter().any(|(e, _)| *e == item.id) {
            empties.push(item);
        }
    }
    if empties.is_empty() {
        h.api_message("You have nothing in your inventory that this spell can humidify.")?;
        return Err(Error::IllegalState);
    }
    remove_runes(h, true)?;
    let ticks = h.animation_duration(6294)?;
    h.delay_entity(ticks)?;
    visualize_spell(h, me(), 6294, 1061, 20, 3614)?;
    for item in empties {
        let full = HUMIDIFY
            .iter()
            .find(|(e, _)| *e == item.id)
            .ok_or(Error::Null)?
            .1;
        if h.remove_item(item.id, 1)? {
            h.add_item(full, 1)?;
        }
    }
    m::add_xp(h, 65.0)
}

fn cure_me<H: Host>(h: &mut H) -> Result<()> {
    if !h.poisoned(me())? {
        h.api_message("You are not poisoned.")?;
        return Err(Error::IllegalState);
    }
    remove_runes(h, true)?;
    visualize_spell(h, me(), 4411, 742, 90, 2884)?;
    h.cure_poison(me())?;
    m::add_xp(h, 69.0)?;
    h.play_audio(2900, 0, 1, 8)?;
    h.api_message("You have been cured of poison.")
}

fn cure_group<H: Host>(h: &mut H) -> Result<()> {
    remove_runes(h, true)?;
    visualize_spell(h, me(), 4409, 744, 130, 2882)?;
    h.cure_poison(me())?;
    let here = h.location_of(me())?;
    for local in h.local_players(here, 1)? {
        let Local::Other(other) = local else {
            continue;
        };
        let it = Who::Other(&other);
        if !h.active(it)? || h.interaction_locked_of(it)? {
            continue;
        }
        if !h.accept_aid(it)? {
            continue;
        }
        h.cure_poison(it)?;
        h.api_message_of(it, "You have been cured of poison.")?;
        visualize_spell(h, it, -1, 744, 130, 2889)?;
    }
    m::add_xp(h, 74.0)
}

fn stat_spy<H: Host>(h: &mut H, node: &H::Node, id: i32) -> Result<()> {
    if !h.is_player_node(node) {
        h.api_message("You can only cast this spell on players.")?;
        return Err(Error::IllegalState);
    }
    remove_runes(h, true)?;
    h.face_entity(Who::Other(node), id)?;
    h.animate(Some(Animation {
        id: 6293,
        priority: "MID",
    }))?;
    h.play_audio(3620, 0, 1, 8)?;
    h.add_experience(m::MAGIC, 76.0)?;
    let here = h.location_of(me())?;
    h.send_graphics(1060, here)?;
    let it = Who::Other(node);
    let there = h.location_of(it)?;
    h.send_graphics(734, there)?;
    h.global_audio(there, 3621, 0, 1, 8)?;
    for (skill, dynamic, fixed) in STAT_SPY_SKILLS {
        let level = h.level_of(it, skill)?;
        h.interface_text(me(), &level.to_string(), PLAYER_STATS, dynamic)?;
        let level = h.static_level(it, skill)?;
        h.interface_text(me(), &level.to_string(), PLAYER_STATS, fixed)?;
    }
    let name = h.username(it)?;
    h.interface_text(me(), &name, PLAYER_STATS, 99)?;
    h.open_single_tab(PLAYER_STATS)
}

fn superglass_make<H: Host>(h: &mut H) -> Result<()> {
    let inv = h.inventory_slots()?;
    let weed = h
        .amount_in_inventory(SODA_ASH)?
        .wrapping_add(h.amount_in_inventory(SEAWEED)?)
        .wrapping_add(h.amount_in_inventory(SWAMP_WEED)?);
    let sand = h.amount_in_inventory(BUCKET_OF_SAND)?;
    let mut index = 0;
    let size = sand.min(weed);
    if index != size && size != 0 {
        for item in inv.into_iter().flatten() {
            if index == size {
                break;
            }
            if [SODA_ASH, SEAWEED, SWAMP_WEED].contains(&item.id) {
                if h.remove_item(item.id, item.amount)?
                    && h.remove_item(BUCKET_OF_SAND, 1)?
                    && add_molten(h)?
                {
                    index += 1;
                } else {
                    break;
                }
            }
        }
    } else if weed == 0 || sand == 0 || size == 0 {
        h.api_message("You lack the required ingredients.")?;
    }
    if index == size && size != 0 {
        remove_runes(h, true)?;
        visualize_spell(h, me(), 4413, 729, 120, 2896)?;
        h.add_experience(CRAFTING, 10.0 * f64::from(index))?;
        m::add_xp(h, 78.0)?;
    }
    Ok(())
}

fn add_molten<H: Host>(h: &mut H) -> Result<bool> {
    if h.random_double(1.0)? < 0.3 {
        h.add_item(MOLTEN_GLASS, 2)
    } else {
        h.add_item(MOLTEN_GLASS, 1)
    }
}

/// `DREAM_HEAL_INTERVAL_TICKS`, `DREAM_HARD_RESET_INTERVAL_TICKS`,
/// `DREAM_HARD_RESET_DELAY_TICKS`.
const DREAM_HEAL: i32 = 50;
const DREAM_RESET: i32 = 90;
const DREAM_RESET_DELAY: i32 = 0;

fn dream<H: Host>(h: &mut H) -> Result<()> {
    if h.lifepoints(me())? >= h.static_level(me(), HITPOINTS)? {
        h.api_message(
            "You have no need to cast this spell since your hitpoints are already full.",
        )?;
        return Err(Error::IllegalState);
    }
    h.get_or_start_timer("skillrestore")?;
    let start = h.animation_duration(6295)?;
    let next_heal = h.ticks()?.wrapping_add(start).wrapping_add(DREAM_HEAL);
    h.animate(Some(Animation {
        id: 6295,
        priority: "MID",
    }))?;
    remove_runes(h, true)?;
    m::add_xp(h, 82.0)?;
    h.delay_entity(start)?;
    h.queue_script(
        start,
        Strength::Weak,
        false,
        Script::Dream {
            next_heal,
            next_reset: -1,
            waiting: false,
        },
    )
}

/// Dream's queued lambda at a stage.
pub fn dream_script<H: Host>(
    h: &mut H,
    next_heal: &mut i32,
    next_reset: &mut i32,
    waiting: &mut bool,
    stage: i32,
) -> Result<bool> {
    if stage == 0 {
        let at = h.location_of(me())?;
        h.send_graphics(1056, at)?;
        h.play_audio(3619, 0, 1, 8)?;
        return h.delay_script(5);
    }
    if *waiting {
        *waiting = false;
        *next_reset = h.ticks()?.wrapping_add(DREAM_RESET);
    } else if *next_reset != -1 && h.ticks()? >= *next_reset {
        h.reset_animator()?;
        *waiting = true;
        return h.delay_script(DREAM_RESET_DELAY);
    } else if *next_reset == -1 {
        *next_reset = h.ticks()?.wrapping_add(DREAM_RESET);
    }
    h.animate(Some(Animation {
        id: 6296,
        priority: "MID",
    }))?;
    let at = h.location_of(me())?;
    h.send_graphics(1056, at)?;
    if h.ticks()? >= *next_heal {
        let amount = h.heal_amount()?;
        h.heal(me(), amount)?;
        *next_heal = next_heal.wrapping_add(DREAM_HEAL);
        if h.lifepoints(me())? >= h.static_level(me(), HITPOINTS)? {
            h.animate(Some(Animation {
                id: 6297,
                priority: "MID",
            }))?;
            return h.stop_executing();
        }
    }
    h.delay_script(5)
}

/// The string-jewellery pulse's `pulse()`.
pub fn string_jewellery_pulse<H: Host>(
    h: &mut H,
    items: &mut Vec<ItemNode>,
    counter: &mut i32,
) -> Result<bool> {
    h.remove_attribute(SPELL_RUNES)?;
    let Some(item) = items.first().copied() else {
        return Ok(true);
    };
    m::requires(h, 80, STRING_RUNES)?;
    if *counter == 0 {
        let d = h.animation_duration(4412)?;
        h.pulse_delay(d.wrapping_add(1))?;
    }
    let strung = STRING_JEWELLERY
        .iter()
        .find(|(u, _)| *u == item.id)
        .ok_or(Error::Null)?
        .1;
    m::set_delay(h, 3)?;
    if h.remove_item(item.id, item.amount)? && h.add_item(strung, 1)? {
        remove_runes(h, true)?;
        visualize_spell(h, me(), 4412, 730, 100, 2903)?;
        h.add_experience(CRAFTING, 4.0)?;
        m::add_xp(h, 83.0)?;
        items.remove(0);
        remove_runes(h, items.is_empty())?;
    }
    *counter = counter.wrapping_add(1);
    Ok(items.is_empty())
}

fn fertile_soil<H: Host>(h: &mut H, node: &H::Node, id: i32) -> Result<()> {
    let refuse = |h: &mut H, text: &str| -> Result<()> {
        h.api_message(text)?;
        Err(Error::IllegalState)
    };
    if h.compost_bin_id(id)? {
        return refuse(h, "No, that would be silly.");
    }
    if !h.farming_patch(node)? {
        return refuse(h, "Um... I don't want to fertilize that!");
    }
    h.patch_for()?;
    if h.patch("isGrown")? {
        return refuse(h, "Composting isn't going to make it get any bigger.");
    }
    if h.patch("isFertilized")? {
        return refuse(h, "This patch has already been composted.");
    }
    remove_runes(h, true)?;
    h.animate(Some(Animation {
        id: 4413,
        priority: "MID",
    }))?;
    let at = h.node_location(node)?.ok_or(Error::Null)?;
    h.send_graphics(724, at)?;
    h.global_audio(at, 2891, 0, 1, 8)?;
    h.supercompost()?;
    h.api_message("You fertilize the soil.")?;
    m::add_xp(h, 87.0)
}

fn plank_make<H: Host>(h: &mut H, item: ItemNode) -> Result<()> {
    let Some(&(_, plank, price)) = PLANKS.iter().find(|(log, _, _)| *log == item.id) else {
        h.api_message("You need to use this spell on logs.")?;
        return Err(Error::IllegalState);
    };
    if h.amount_in_inventory(COINS)? < price || !h.remove_item(COINS, price)? {
        h.api_message(&format!(
            "You need {price} coins to convert that log into a plank."
        ))?;
        return Err(Error::IllegalState);
    }
    h.lock(3)?;
    m::set_delay(h, 3)?;
    visualize_spell(h, me(), 6298, 1063, 120, 3617)?;
    remove_runes(h, true)?;
    h.replace_slot(item.slot, plank, 1)?;
    m::add_xp(h, 90.0)?;
    h.viewed_tab(m::MAGIC_TAB)
}

fn energy_transfer<H: Host>(h: &mut H, node: &H::Node, id: i32) -> Result<()> {
    aid_target(
        h,
        node,
        "You can only cast this spell on other players.",
        "This player is not accepting any aid.",
    )?;
    if 10 >= h.lifepoints(me())? {
        h.api_message("You need more hitpoints to cast this spell.")?;
        return Err(Error::IllegalState);
    }
    let it = Who::Other(node);
    h.face_entity(Who::Other(node), id)?;
    visualize_spell(h, me(), 4411, 738, 90, 2885)?;
    h.visualize_of(
        it,
        Animation {
            id: -1,
            priority: "MID",
        },
        Graphics {
            id: 738,
            height: 0,
            delay: 0,
        },
    )?;
    let hp = (f64::from(h.lifepoints(me())?) * 0.10).floor();
    let mut run = hp;
    if run > 100.0 - h.run_energy(it)? {
        run = 100.0 - h.run_energy(it)?;
    }
    if run < 0.0 {
        run = 0.0;
    }
    let target = h.run_energy(it)?;
    h.set_run_energy(it, target + run)?;
    let mine = h.run_energy(me())?;
    h.set_run_energy(me(), mine - run)?;
    h.impact(hp as i32)?;
    let mut energy: i32 = 100;
    energy = energy.wrapping_sub(h.special_energy(it)?);
    if energy < 0 {
        energy = 0;
    }
    if energy > h.special_energy(me())? {
        energy = h.special_energy(me())?;
    }
    let target = h.special_energy(it)?;
    h.set_special_energy(it, target.wrapping_add(energy))?;
    let mine = h.special_energy(me())?;
    h.set_special_energy(me(), mine.wrapping_sub(energy))?;
    remove_runes(h, true)?;
    m::add_xp(h, 100.0)
}

// ------------------------------------------------------------- plugins

/// A lunar plugin's class, level, experience, visuals and runes.
type PluginRow = (
    p::Class,
    i32,
    f64,
    Option<Animation>,
    Option<Graphics>,
    &'static [(i32, i32)],
);

/// The lunar `MagicSpell` plugins' registrations (each class's
/// `newInstance`): button, class, level, experience, animation, graphic and
/// runes.
pub fn registered_plugin(button: i32) -> Option<Spell> {
    use p::Class::*;
    let anim = |id| Animation {
        id,
        priority: "MID",
    };
    let gfx = |id, height| Graphics {
        id,
        height,
        delay: 0,
    };
    let (class, level, experience, animation, graphic, runes): PluginRow = match button {
        button::MAGIC_IMBUE => (
            MagicImbue,
            82,
            86.0,
            None,
            None,
            &[(ASTRAL, 2), (FIRE, 7), (WATER, 7)],
        ),
        button::VENGEANCE_OTHER => (
            Vengeance,
            93,
            78.0,
            Some(anim(4411)),
            Some(gfx(725, 96)),
            &[(ASTRAL, 3), (DEATH, 2), (EARTH, 10)],
        ),
        button::VENGEANCE => (
            Vengeance,
            94,
            112.0,
            Some(anim(4410)),
            Some(gfx(726, 96)),
            &[(ASTRAL, 4), (DEATH, 2), (EARTH, 10)],
        ),
        button::BOOST_POTION_SHARE => (
            StatBoost,
            84,
            88.0,
            None,
            None,
            &[(ASTRAL, 3), (EARTH, 12), (WATER, 10)],
        ),
        button::STAT_RESTORE_POT_SHARE => (
            StatRestore,
            81,
            84.0,
            None,
            None,
            &[(ASTRAL, 2), (EARTH, 10), (WATER, 10)],
        ),
        button::HEAL_OTHER => (
            Heal,
            92,
            101.0,
            None,
            None,
            &[(BLOOD, 1), (LAW, 3), (ASTRAL, 3)],
        ),
        button::HEAL_GROUP => (
            Heal,
            92,
            101.0,
            None,
            None,
            &[(BLOOD, 3), (LAW, 6), (ASTRAL, 4)],
        ),
        _ => return None,
    };
    Some(Spell {
        class,
        book: super::SpellBook::Lunar,
        spell_id: button,
        level,
        experience,
        animation,
        graphic,
        audio: None,
        runes: Some(runes),
    })
}

/// A lunar plugin class's `cast(entity, target)`.
pub fn cast<H: Host>(
    h: &mut H,
    spell: &Spell,
    target: &CastTarget<H::Node, H::Ground>,
) -> Result<bool> {
    match spell.class {
        p::Class::MagicImbue => magic_imbue(h, spell),
        p::Class::Vengeance => vengeance(h, spell, target),
        p::Class::Heal => heal(h, spell, target),
        p::Class::StatBoost | p::Class::StatRestore => match target {
            CastTarget::Item(item) => share(h, spell, *item),
            _ => Err(Error::Cast),
        },
        _ => Err(Error::Binding("not a lunar plugin".into())),
    }
}

fn magic_imbue<H: Host>(h: &mut H, spell: &Spell) -> Result<bool> {
    if m::attr_int(h, "spell:imbue", 0)? > h.ticks()? {
        h.message("You already have this activated.")?;
        return Ok(false);
    }
    if !p::meets_requirements(h, spell, true, true)? {
        return Ok(false);
    }
    let until = h.ticks()?.wrapping_add(20);
    h.set_attribute("spell:imbue", Attr::Int(until))?;
    let d = h.animation_duration(722)?;
    h.lock(d.wrapping_add(1))?;
    h.graphics(Some(Graphics {
        id: 141,
        height: 96,
        delay: 0,
    }))?;
    h.animate(Some(Animation {
        id: 722,
        priority: "MID",
    }))?;
    h.play_audio(2888, 0, 1, 8)?;
    h.packet_message("You are charged to combine runes!")?;
    Ok(true)
}

fn vengeance<H: Host>(
    h: &mut H,
    spell: &Spell,
    target: &CastTarget<H::Node, H::Ground>,
) -> Result<bool> {
    let ticks = h.ticks()?;
    let other = spell.spell_id == button::VENGEANCE_OTHER;
    if m::attr_int(h, "vengeance_delay", -1)? > ticks {
        h.packet_message("You can only cast vengeance spells once every 30 seconds.")?;
        return Ok(false);
    }
    let node = player_target(h, target);
    if other && node.is_none() {
        return Ok(false);
    }
    // `(Player) (vengOther ? target : entity)`.
    let who = match node {
        Some((n, _)) if other => n,
        _ => Who::Caster,
    };
    if other && !h.accept_aid(who)? {
        h.packet_message("The player is not accepting any aid.")?;
        return Ok(false);
    }
    if !p::meets_requirements(h, spell, true, true)? {
        return Ok(false);
    }
    h.animate(spell.animation)?;
    h.graphics_of(who, spell.graphic.ok_or(Error::Null)?)?;
    h.set_attribute("vengeance_delay", Attr::Int(ticks.wrapping_add(50)))?;
    h.set_attribute_of(who, "vengeance", Attr::Bool(true))?;
    let at = h.location_of(who)?;
    h.global_audio(at, if other { 2908 } else { 2907 }, 0, 1, 8)?;
    Ok(true)
}

/// A cast target that is a `Player`: the caster's own player (id 0 in the
/// recording) or another player's node.
pub(crate) fn player_target<'a, H: Host>(
    h: &mut H,
    target: &'a CastTarget<H::Node, H::Ground>,
) -> Option<(Who<'a, H::Node>, i32)> {
    match target {
        CastTarget::Caster => Some((Who::Caster, 0)),
        CastTarget::Entity(n, id) if h.is_player_node(n) => Some((Who::Other(n), *id)),
        _ => None,
    }
}

fn heal<H: Host>(
    h: &mut H,
    spell: &Spell,
    target: &CastTarget<H::Node, H::Ground>,
) -> Result<bool> {
    let group = spell.spell_id == button::HEAL_GROUP;
    let eleven = (f64::from(h.static_level(me(), HITPOINTS)?) * 0.11) as i32;
    if h.lifepoints(me())? < eleven {
        h.message("You need at least 11 percent of your original hitpoints in order to do this.")?;
        return Ok(false);
    }
    if !group {
        let Some((it, id)) = player_target(h, target) else {
            return Ok(false);
        };
        h.face_entity(it, id)?;
        if !h.active(it)? || h.interaction_locked_of(it)? {
            h.packet_message("This player is busy.")?;
            return Ok(false);
        }
        if !h.accept_aid(it)? {
            h.packet_message("The player is not accepting any aid.")?;
            return Ok(false);
        }
        if h.lifepoints(it)? == h.level_of(it, HITPOINTS)? {
            h.packet_message("The player already has full hitpoints.")?;
            return Ok(false);
        }
        if !p::meets_requirements(h, spell, true, true)? {
            return Ok(false);
        }
        let transfer = (f64::from(h.lifepoints(me())?) * 0.75) as i32;
        h.manual_hit(transfer, None)?;
        h.heal(it, transfer)?;
        h.animate(Some(Animation {
            id: 4411,
            priority: "MID",
        }))?;
        let here = h.location_of(me())?;
        h.global_audio(here, 2895, 0, 1, 8)?;
        let there = h.location_of(it)?;
        h.global_audio(there, 2892, 0, 1, 8)?;
        h.graphics_of(
            it,
            Graphics {
                id: 738,
                height: 90,
                delay: 0,
            },
        )?;
        return Ok(true);
    }
    if !p::meets_requirements(h, spell, true, true)? {
        return Ok(false);
    }
    let percentage = (f64::from(h.lifepoints(me())?) * 0.75).ceil() as i32;
    let here = h.location_of(me())?;
    let mut players = Vec::new();
    for local in h.local_players(here, 1)? {
        let Local::Other(other) = local else {
            continue;
        };
        let it = Who::Other(&other);
        if !h.accept_aid(it)? || !h.active(it)? || h.lifepoints(it)? == h.maximum_lifepoints(it)? {
            continue;
        }
        players.push(other);
    }
    if players.is_empty() {
        h.packet_message("There are no players around to replenish.")?;
        return Ok(false);
    }
    if percentage < 1 {
        h.packet_message("You don't have enough hitpoints left to cast this spell.")?;
        return Ok(false);
    }
    h.manual_hit(percentage, Some("NORMAL"))?;
    h.animate(Some(Animation {
        id: 1979,
        priority: "MID",
    }))?;
    h.global_audio(here, 2894, 0, 1, 8)?;
    for other in &players {
        let it = Who::Other(other);
        let at = h.location_of(it)?;
        h.global_audio(at, 2892, 0, 1, 8)?;
        h.graphics_of(
            it,
            Graphics {
                id: 734,
                height: 90,
                delay: 0,
            },
        )?;
        h.heal(it, percentage)?;
    }
    Ok(true)
}

/// `StatRestoreSpell.acceptedPotions`.
const RESTORES: [&str; 5] = ["RESTORE", "SUPER_RESTO", "PRAYER", "ENERGY", "SUPER_ENERGY"];

fn share<H: Host>(h: &mut H, spell: &Spell, item: ItemNode) -> Result<bool> {
    let boost = spell.class == p::Class::StatBoost;
    h.viewed_tab(m::MAGIC_TAB)?;
    if h.consumable(item.id)?.is_none() {
        h.packet_message("You can only cast this spell on a potion.")?;
        return Ok(false);
    }
    // `(Potion) Consumables.getConsumableById(id).getConsumable()`: the
    // lookup again, then the cast.
    let Consumable::Potion { name, ids } = h.consumable(item.id)?.ok_or(Error::Null)? else {
        return Err(Error::Cast);
    };
    let refused = if boost {
        let lower = h.item_name(item.id).ok_or(Error::Null)?.to_lowercase();
        !h.tradeable(item.id)?
            || lower.contains("restore")
            || lower.contains("zamorak")
            || lower.contains("saradomin")
    } else {
        !h.tradeable(item.id)? || !RESTORES.contains(&name.as_str())
    };
    if refused {
        h.packet_message("You can't cast this spell on that item.")?;
        return Ok(false);
    }
    let here = h.location_of(me())?;
    let local = h.local_players(here, 1)?;
    let len = ids.len() as i32;
    let doses = match ids.iter().position(|id| *id == item.id) {
        Some(i) => len - i as i32,
        // `Integer.parseInt(name.replaceAll("[^\\d.]", ""))`.
        None => {
            let name = h.item_name(item.id).ok_or(Error::Null)?;
            let digits: String = name
                .chars()
                .filter(|c| c.is_ascii_digit() || *c == '.')
                .collect();
            digits
                .parse::<i32>()
                .map_err(|_| Error::Binding("java.lang.NumberFormatException".into()))?
        }
    };
    if boost && local.is_empty() {
        return Ok(false);
    }
    if !p::meets_requirements(h, spell, true, false)? {
        return Ok(false);
    }
    let mut size = 0;
    for entry in &local {
        if size >= doses {
            break;
        }
        let Local::Other(o) = entry else {
            continue;
        };
        let it = Who::Other(o);
        if !h.active(it)? || h.interaction_locked_of(it)? {
            continue;
        }
        if !h.accept_aid(it)? {
            continue;
        }
        h.graphics_of(it, SHARE_GFX)?;
        let at = h.location_of(it)?;
        h.global_audio(at, if boost { 2902 } else { 2897 }, 0, 1, 8)?;
        h.potion_effect(it, &name)?;
        size += 1;
    }
    if size == 0 {
        h.packet_message(
            "There is nobody around that has accept aid on to share the potion with you.",
        )?;
        return Ok(false);
    }
    p::meets_requirements(h, spell, true, true)?;
    let finish = |h: &mut H| -> Result<()> {
        let index = (len - doses) + size;
        if index > len - 1 {
            h.inventory_add(VIAL, 1)?;
        } else {
            h.inventory_add(ids[index as usize], 1)?;
        }
        Ok(())
    };
    if boost {
        if h.inventory_remove(&[(item.id, item.amount)])? {
            h.potion_effect(me(), &name)?;
            h.global_audio(here, 2901, 0, 1, 8)?;
            h.animate(Some(SHARE_ANIM))?;
            h.graphics(Some(SHARE_GFX))?;
            finish(h)?;
        }
    } else {
        h.potion_effect(me(), &name)?;
        h.global_audio(here, 2899, 0, 1, 8)?;
        h.animate(Some(SHARE_ANIM))?;
        h.graphics(Some(SHARE_GFX))?;
        if h.inventory_remove(&[(item.id, item.amount)])? {
            finish(h)?;
        }
    }
    Ok(true)
}

const SHARE_ANIM: Animation = Animation {
    id: 4413,
    priority: "MID",
};
const SHARE_GFX: Graphics = Graphics {
    id: 733,
    height: 130,
    delay: 0,
};

// ------------------------------------------------------------ altars

/// `MagicAltarListener`'s `ANCIENT_ALTAR` (`Scenery.ALTAR_6552`).
pub const ANCIENT_ALTAR: i32 = 6552;
/// `MagicAltarListener`'s `LUNAR_ALTAR` (`Scenery.ALTAR_17010`, Lunar Isle).
pub const LUNAR_ALTAR: i32 = 17010;
/// Its one registration: `on(intArrayOf(ANCIENT_ALTAR, LUNAR_ALTAR),
/// IntType.SCENERY, "pray-at", "pray")`.
pub const ALTAR_OPTIONS: [&str; 2] = ["pray-at", "pray"];

/// `MagicAltarListener`'s handler on either altar: the quest and level
/// gate, then the swap. It always answers true.
pub fn pray_at_altar<H: Host>(h: &mut H, altar: i32) -> Result<bool> {
    if altar_requirements(h, altar)? {
        swap_spell_book(h, altar)?;
    }
    Ok(true)
}

/// `meetsRequirements(player, altar)`: Desert Treasure and magic 50 at the
/// ancient altar, Lunar Diplomacy and magic 65 at the lunar one.
fn altar_requirements<H: Host>(h: &mut H, altar: i32) -> Result<bool> {
    let ancient = altar == ANCIENT_ALTAR;
    let level = if ancient { 50 } else { 65 };
    let quest = if ancient {
        "Desert Treasure"
    } else {
        "Lunar Diplomacy"
    };
    if !h.has_requirement(quest, true)? {
        return Ok(false);
    }
    if h.static_level(me(), m::MAGIC)? < level {
        h.api_message(&format!(
            "You need a Magic level of at least {level} in order to do this."
        ))?;
        return Ok(false);
    }
    Ok(true)
}

/// `swapSpellBook(player, altar)`: to the altar's book, or back to the
/// standard book from it.
fn swap_spell_book<H: Host>(h: &mut H, altar: i32) -> Result<()> {
    let ancient = altar == ANCIENT_ALTAR;
    m::Host::lock(h, 3)?;
    h.play_audio(2674, 0, 1, 8)?;
    h.animate(Some(Animation {
        id: 645,
        priority: "MID",
    }))?;
    if ancient {
        let points = h.prayer_points()?;
        h.decrement_prayer_points(points)?;
    }
    if h.weapon_interface()? && h.autocast()?.is_some() {
        h.select_auto_spell(-1, true, true)?;
    }
    let book = if ancient {
        SpellBook::Ancient
    } else {
        SpellBook::Lunar
    };
    let current = SpellBook::for_interface(p::Host::spell_book(h)?);
    // SpellbookChangeEvent's non-null old book.
    let old = SpellBook::for_interface(p::Host::spell_book(h)?).ok_or(Error::Null)?;
    let (new, text) = if current == Some(book) {
        let text = if ancient {
            "You feel a strange drain upon your memory..."
        } else {
            "Modern spells activated!"
        };
        (SpellBook::Modern, text)
    } else {
        let text = if ancient {
            "You feel a strange wisdom fill your mind..."
        } else {
            "Lunar spells activated!"
        };
        (book, text)
    };
    h.spellbook_change(old, new, SpellbookChangeSource::Altar)?;
    h.api_message(text)?;
    h.set_spell_book(new)?;
    h.update_spell_book()
}

// ------------------------------------------------------------ hunter kit

/// `HunterKitInteraction`'s option: `on(Items.HUNTER_KIT_11159, ITEM, "open")`.
pub const HUNTER_KIT_OPTION: &str = "open";

/// `HunterKitInteraction`'s "open": six free slots, then the kit's removal
/// and each of its contents added or dropped.
pub fn hunter_kit_open<H: Host>(h: &mut H) -> Result<bool> {
    if h.free_slots()? < 6 {
        h.api_message("You don't have enough inventory space.")?;
        return Ok(false);
    }
    if h.remove_item(HUNTER_KIT, 1)? {
        for item in HUNTER_KIT_CONTENTS {
            h.add_item_or_drop(item, 1)?;
        }
    }
    Ok(true)
}
