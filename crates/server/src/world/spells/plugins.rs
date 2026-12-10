//! The standard book's non-combat `MagicSpell` plugins and the cast path
//! they run on: `MagicSpell.castSpell` (its non-combat branch),
//! `meetsRequirements`, `checkLevelRequirement` and `visualize`, with
//! `EnchantSpell` (jewellery, all six levels), `EnchantCrossbowSpell` and
//! `BoltEnchantingInterface` (its handler and pulse), `ChargeSpell` and the
//! `SpellCharge` timer's `run`, `TelekineticGrabSpell` (its checks, visuals
//! and grab pulse) and `BountyLocateSpell`, ported from the pinned sources.
//!
//! Every outside call is one method of [`Host`] (which extends
//! [`modern::Host`]), made in the original's order; the replay of
//! `fixtures/modern-spells` records them as the original's recording world
//! does. `TeleotherSpells` (54, 59, 62) is here too; its accept interface
//! (326) is `global_handlers::ifaces::teleother`.
use super::SpellBook;
use super::modern::{self as m, Animation, Attr, Error, Event, Graphics, ItemNode, Result};
use super::runes::MagicStaff;

/// `MagicSpell`'s subclasses here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    Enchant,
    EnchantCrossbow,
    Charge,
    TelekineticGrab,
    BountyLocate,
    MagicImbue,
    Vengeance,
    Heal,
    StatBoost,
    StatRestore,
    AncientTeleport,
    Teleother,
}

impl Class {
    /// The class's simple name.
    pub fn name(self) -> &'static str {
        match self {
            Self::Enchant => "EnchantSpell",
            Self::EnchantCrossbow => "EnchantCrossbowSpell",
            Self::Charge => "ChargeSpell",
            Self::TelekineticGrab => "TelekineticGrabSpell",
            Self::BountyLocate => "BountyLocateSpell",
            Self::MagicImbue => "MagicImbueSpell",
            Self::Vengeance => "VengeanceSpell",
            Self::Heal => "HealSpell",
            Self::StatBoost => "StatBoostSpell",
            Self::StatRestore => "StatRestoreSpell",
            Self::AncientTeleport => "AncientTeleportPlugin",
            Self::Teleother => "TeleotherSpells",
        }
    }
}

/// One registered spell object: the `MagicSpell` fields and its class.
#[derive(Debug, Clone, PartialEq)]
pub struct Spell {
    pub class: Class,
    pub book: SpellBook,
    pub spell_id: i32,
    pub level: i32,
    pub experience: f64,
    pub animation: Option<Animation>,
    pub graphic: Option<Graphics>,
    /// The audio's id; `None` is a null audio.
    pub audio: Option<i32>,
    /// `runes`; `None` is a null array.
    pub runes: Option<&'static [(i32, i32)]>,
}

const fn anim(id: i32) -> Animation {
    Animation {
        id,
        priority: "MID",
    }
}
const fn gfx(id: i32, height: i32, delay: i32) -> Graphics {
    Graphics { id, height, delay }
}

pub const COSMIC: i32 = 564;
pub const WATER: i32 = 555;
pub const AIR: i32 = 556;
pub const FIRE: i32 = 554;
pub const EARTH: i32 = 557;
pub const MIND: i32 = 558;
pub const NATURE: i32 = 561;
pub const LAW: i32 = 563;
pub const BLOOD: i32 = 565;
pub const SOUL: i32 = 566;
pub const DEATH: i32 = 560;

/// `Items.ORB_6902`: what every MTA shape enchants into.
pub const MTA_ORB: i32 = 6902;
/// The MTA shapes every enchant level accepts (cube, cylinder,
/// icosahedron, pentamid, dragonstone).
pub const MTA_SHAPES: [i32; 5] = [6899, 6898, 6900, 6901, 6903];
/// `Items.DRAGONSTONE_6903`.
const MTA_DRAGONSTONE: i32 = 6903;

/// `EnchantSpell`'s six registrations: button, level, experience, the
/// jewellery map (its jewellery entries; the shapes follow) and the runes.
pub struct EnchantLevel {
    pub button: i32,
    pub level: i32,
    pub experience: f64,
    pub jewellery: [(i32, i32); 4],
    pub runes: &'static [(i32, i32)],
}
pub const ENCHANTS: [EnchantLevel; 6] = [
    EnchantLevel {
        button: 5,
        level: 7,
        experience: 17.5,
        jewellery: [(1637, 2550), (1656, 3853), (1694, 1727), (11072, 11074)],
        runes: &[(COSMIC, 1), (WATER, 1)],
    },
    EnchantLevel {
        button: 16,
        level: 27,
        experience: 37.0,
        jewellery: [(1639, 2552), (1658, 5521), (1696, 1729), (11076, 11079)],
        runes: &[(COSMIC, 1), (AIR, 3)],
    },
    EnchantLevel {
        button: 28,
        level: 49,
        experience: 59.0,
        jewellery: [(1641, 2568), (1660, 11194), (1698, 1725), (11085, 11088)],
        runes: &[(COSMIC, 1), (FIRE, 5)],
    },
    EnchantLevel {
        button: 36,
        level: 57,
        experience: 67.0,
        jewellery: [(1643, 2570), (1662, 11090), (1700, 1731), (11092, 11095)],
        runes: &[(COSMIC, 1), (EARTH, 10)],
    },
    EnchantLevel {
        button: 51,
        level: 68,
        experience: 78.0,
        jewellery: [(1645, 2572), (1664, 11113), (1702, 1704), (11115, 11126)],
        runes: &[(COSMIC, 1), (WATER, 15), (EARTH, 15)],
    },
    EnchantLevel {
        button: 61,
        level: 87,
        experience: 97.0,
        jewellery: [(6575, 6583), (6577, 11128), (6581, 6585), (11130, 11133)],
        runes: &[(COSMIC, 1), (FIRE, 20), (EARTH, 20)],
    },
];

const CHARGE_RUNES: &[(i32, i32)] = &[(FIRE, 3), (BLOOD, 3), (AIR, 3)];
const GRAB_RUNES: &[(i32, i32)] = &[(AIR, 1), (LAW, 1)];
const BOUNTY_RUNES: &[(i32, i32)] = &[(AIR, 1), (FIRE, 1), (LAW, 1)];

/// One ancient teleport: button, level, experience, destination, runes.
pub type AncientTeleport = (i32, i32, f64, [i32; 3], &'static [(i32, i32)]);

/// `AncientTeleportPlugin.newInstance`'s registrations: button, level,
/// experience, destination and runes (home, Paddewwa, Senntisten, Kharyrll,
/// Lassar, Dareeyak, Carrallangar, Annakarl, Ghorrock).
pub const ANCIENT_TELEPORTS: [AncientTeleport; 9] = [
    (28, 0, 0.0, [3087, 3495, 0], &[]),
    (
        20,
        54,
        64.0,
        [3098, 9882, 0],
        &[(LAW, 2), (FIRE, 1), (AIR, 1)],
    ),
    (21, 60, 70.0, [3320, 3338, 0], &[(SOUL, 1), (LAW, 2)]),
    (22, 66, 76.0, [3493, 3472, 0], &[(LAW, 2), (BLOOD, 1)]),
    (23, 72, 82.0, [3003, 3470, 0], &[(LAW, 2), (WATER, 4)]),
    (
        24,
        78,
        88.0,
        [2966, 3696, 0],
        &[(LAW, 2), (FIRE, 3), (AIR, 2)],
    ),
    (25, 84, 82.0, [3217, 3676, 0], &[(SOUL, 2), (LAW, 2)]),
    (26, 90, 100.0, [3287, 3883, 0], &[(BLOOD, 2), (LAW, 2)]),
    (27, 96, 106.0, [2972, 3873, 0], &[(LAW, 2), (WATER, 8)]),
];

/// `book.getSpell(button)` for the plugins the original registers in the
/// standard and ancient books (by their `newInstance`).
pub fn registered(book: SpellBook, button: i32) -> Option<Spell> {
    if book == SpellBook::Lunar {
        return super::lunar::registered_plugin(button);
    }
    if book == SpellBook::Ancient {
        let (_, level, experience, _, runes) = *ANCIENT_TELEPORTS.iter().find(|t| t.0 == button)?;
        // `new Item[0]` for the home teleport's varargs: an empty array.
        return Some(Spell {
            class: Class::AncientTeleport,
            book,
            spell_id: button,
            level,
            experience,
            animation: None,
            graphic: None,
            audio: None,
            runes: Some(runes),
        });
    }
    if book != SpellBook::Modern {
        return None;
    }
    let spell = |class, level, experience, animation, graphic, audio, runes| Spell {
        class,
        book,
        spell_id: button,
        level,
        experience,
        animation,
        graphic,
        audio,
        runes,
    };
    if let Some(e) = ENCHANTS.iter().find(|e| e.button == button) {
        return Some(spell(
            Class::Enchant,
            e.level,
            e.experience,
            Some(anim(712)),
            Some(gfx(114, 96, 0)),
            Some(115),
            Some(e.runes),
        ));
    }
    Some(match button {
        3 => spell(Class::EnchantCrossbow, 4, 0.0, None, None, None, None),
        58 => spell(
            Class::Charge,
            80,
            180.0,
            Some(anim(811)),
            Some(gfx(6, 96, 0)),
            Some(1651),
            Some(CHARGE_RUNES),
        ),
        19 => spell(
            Class::TelekineticGrab,
            33,
            43.0,
            Some(anim(2310)),
            Some(gfx(142, 88, 15)),
            Some(3007),
            Some(GRAB_RUNES),
        ),
        60 => spell(
            Class::BountyLocate,
            32,
            45.0,
            None,
            None,
            None,
            Some(BOUNTY_RUNES),
        ),
        54 | 59 | 62 => {
            let &(_, level, experience, _, _, runes) = TELEOTHERS.iter().find(|t| t.0 == button)?;
            spell(
                Class::Teleother,
                level,
                experience,
                Some(anim(1818)),
                Some(gfx(343, 0, 0)),
                Some(199),
                Some(runes),
            )
        }
        _ => return None,
    })
}

/// One teleother registration: button, level, experience, destination
/// name, location and runes.
pub type Teleother = (i32, i32, f64, &'static str, [i32; 3], &'static [(i32, i32)]);

/// `TeleotherSpells.newInstance`'s registrations (Lumbridge, Falador,
/// Camelot).
pub const TELEOTHERS: [Teleother; 3] = [
    (
        54,
        74,
        84.0,
        "Lumbridge",
        [3222, 3217, 0],
        &[(SOUL, 1), (LAW, 1), (EARTH, 1)],
    ),
    (
        59,
        82,
        92.0,
        "Falador",
        [2965, 3378, 0],
        &[(SOUL, 1), (LAW, 1), (WATER, 1)],
    ),
    (
        62,
        90,
        100.0,
        "Camelot",
        [2758, 3478, 0],
        &[(SOUL, 2), (LAW, 1)],
    ),
];

/// Every registration, by book and button.
pub fn registrations() -> Vec<Spell> {
    [SpellBook::Modern, SpellBook::Ancient, SpellBook::Lunar]
        .into_iter()
        .flat_map(|book| (0..64).filter_map(move |b| registered(book, b)))
        .collect()
}

/// `getDelay()`: 1 for `EnchantSpell`, 3 otherwise.
pub fn delay(spell: &Spell) -> i32 {
    if spell.class == Class::Enchant { 1 } else { 3 }
}

/// A ground item's fields (plain reads of the node).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GroundInfo {
    pub id: i32,
    pub amount: i32,
    pub charge: i32,
    pub at: [i32; 3],
}

/// The node `castSpell` is given.
#[derive(Debug, Clone, PartialEq)]
pub enum CastTarget<N, G> {
    /// The caster itself (the magic tab).
    Caster,
    /// An inventory item.
    Item(ItemNode),
    /// A ground item.
    Ground(G),
    /// Another entity (an NPC or a player) and its id.
    Entity(N, i32),
    /// Scenery and its id.
    Scenery(N, i32),
}

/// `EnchantingZone.Shapes.forItem`'s answer: a shape, or the bonus shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    Shape,
    Bonus,
}

/// The pulses the plugins run or submit, with what they captured.
#[derive(Debug, Clone, PartialEq)]
pub enum Pulse<G> {
    /// `BoltEnchantingInterface`'s `Pulse(1)`: the bolt row and the amount
    /// read before.
    Bolts { row: usize, amount: i32 },
    /// `TelekineticGrabSpell.getGrabPulse`: the target and the delay.
    Grab { ground: G, delay: i32 },
    /// `LunarListeners.bakePie`'s pulse: the pies left and its counter.
    BakePie { pies: Vec<ItemNode>, counter: i32 },
    /// `LunarListeners.stringJewellery`'s pulse: the jewellery left and its
    /// counter.
    StringJewellery { items: Vec<ItemNode>, counter: i32 },
}

impl<G> Pulse<G> {
    /// The class name and delay the trace names a pulse by.
    pub fn describe(&self) -> String {
        match self {
            Self::Bolts { .. } => {
                "content.global.handlers.iface.BoltEnchantingInterface$1 1".into()
            }
            Self::Grab { delay, .. } => {
                format!("content.minigame.mta.TelekineticGrabSpell$1 {delay}")
            }
            Self::BakePie { .. } => {
                "content.global.skill.magic.lunar.LunarListeners$bakePie$1 1".into()
            }
            Self::StringJewellery { .. } => {
                "content.global.skill.magic.lunar.LunarListeners$stringJewellery$1 1".into()
            }
        }
    }
}

/// `BountyHunterActivity` as `BountyLocateSpell` reads it: whether the
/// player has an entry, and its target's location.
#[derive(Debug, Clone, PartialEq)]
pub struct Bounty {
    /// `None`: no entry; `Some(None)`: an entry without a target.
    pub target: Option<Option<[i32; 3]>>,
}

/// Where the bounty locate's movement pulse goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Chase {
    /// The target player itself.
    Target,
    /// A tile at most 30 away on each axis.
    Tile([i32; 3]),
}

/// The services beyond [`modern::Host`]'s. Each method is one recorded
/// call of the original (its name in the corpus is given), except the plain
/// accessors.
pub trait Host: m::Host {
    /// A ground item node.
    type Ground: Clone;

    /// The ground item's fields (a plain read).
    fn ground_info(&mut self, ground: &Self::Ground) -> Result<GroundInfo>;
    /// `node.getLocation()` of an entity or scenery target (a plain read).
    fn node_location(&mut self, node: &Self::Node) -> Result<Option<[i32; 3]>>;
    /// `ground == SpecialGroundItems.AHAB_BEER.asGroundItem()` (identity).
    fn is_ahab_beer(&mut self, ground: &Self::Ground) -> bool;

    /// `player.spellBookManager.spellBook` ("spellBook").
    fn spell_book(&mut self) -> Result<i32>;
    /// `player.faceTemporary(target, ticks)` ("faceTemporary"): the target
    /// node (`None`: the caster itself) and its id.
    fn face_temporary(&mut self, target: Option<&Self::Node>, id: i32, ticks: i32) -> Result<()>;
    /// `skills.getLevel(skill, discardAssist)` ("levelAssist").
    fn level_assist(&mut self, skill: i32, discard_assist: bool) -> Result<i32>;
    /// `properties.autocastSpell`'s spell id ("autocast").
    fn autocast(&mut self) -> Result<Option<i32>>;
    /// `RandomFunction.getRandom(max)` ("random").
    fn random(&mut self, max: i32) -> Result<i32>;
    /// `RandomFunction.random(max)` ("randomInt"): `RANDOM.nextInt(max)`,
    /// 0 without a positive bound.
    fn random_int(&mut self, max: i32) -> Result<i32>;
    /// `entity.graphics(graphics)` ("graphics").
    fn graphics(&mut self, graphics: Option<Graphics>) -> Result<()>;
    /// `entity.animate(animation)` ("animate").
    fn animate(&mut self, animation: Option<Animation>) -> Result<()>;
    /// `skills.addExperience(skill, amount, playerMod)` ("xpMod").
    fn add_experience_mod(&mut self, skill: i32, amount: f64, player_mod: bool) -> Result<()>;
    /// `inventory.add(Item(id, amount, charge))` with a charge other than
    /// 1000 ("add" with the charge).
    fn inventory_add_charged(&mut self, id: i32, amount: i32, charge: i32) -> Result<bool>;
    /// ContentAPI `replaceSlot(player, slot, Item(id, amount))`
    /// ("replaceSlot"): the slot's previous item.
    fn replace_slot(&mut self, slot: i32, id: i32, amount: i32) -> Result<Option<ItemNode>>;
    /// `PlayerMonitor.log(player, DUPE_ALERT, message)` ("monitor").
    fn monitor(&mut self, kind: &str, message: &str) -> Result<()>;
    /// `EnchantingZone.Shapes.forItem(item)` ("shapeFor").
    fn shape_for(&mut self, item: i32) -> Result<Option<Shape>>;
    /// `EnchantingZone.ZONE.incrementPoints(player, index, points)`
    /// ("mtaPoints").
    fn mta_points(&mut self, index: i32, points: i32) -> Result<()>;
    /// `interfaceManager.open(Component(id))` ("openInterface").
    fn open_interface(&mut self, id: i32) -> Result<()>;
    /// `interfaceManager.close()` ("closeInterface").
    fn close_interface(&mut self) -> Result<bool>;
    /// `packetDispatch.sendItemZoomOnInterface(item, amount, zoom, iface,
    /// child)` ("itemZoom").
    fn item_zoom(
        &mut self,
        item: i32,
        amount: i32,
        zoom: i32,
        iface: i32,
        child: i32,
    ) -> Result<()>;
    /// `inventory.containsItem(Item(id, amount))` ("containsItem").
    fn contains_item(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `pulseManager.run(pulse)` ("run").
    fn run_pulse(&mut self, pulse: Pulse<Self::Ground>) -> Result<()>;
    /// `GameWorld.pulser.submit(pulse)` ("submit").
    fn submit_pulse(&mut self, pulse: Pulse<Self::Ground>) -> Result<()>;
    /// `locks.isLocked(key)` ("isLocked").
    fn is_locked(&mut self, key: &str) -> Result<bool>;
    /// `locks.lock(key, ticks)` ("lockNamed").
    fn lock_named(&mut self, key: &str, ticks: i32) -> Result<()>;
    /// ContentAPI `removeTimer(player, identifier)` ("removeTimer").
    fn remove_timer(&mut self, identifier: &str) -> Result<()>;
    /// ContentAPI `spawnTimer(identifier)` ("spawnTimer"): whether the
    /// registry gave an instance.
    fn spawn_timer(&mut self, identifier: &str) -> Result<bool>;
    /// ContentAPI `registerTimer(player, timer)` of the spawned instance
    /// ("registerTimer").
    fn register_timer(&mut self, identifier: &str, interval: i32) -> Result<()>;
    /// `locks.isInteractionLocked()` ("interactionLocked").
    fn interaction_locked(&mut self) -> Result<bool>;
    /// `locks.isComponentLocked()` ("componentLocked").
    fn component_locked(&mut self) -> Result<bool>;
    /// `CombatSwingHandler.isProjectileClipped(player, item, checkClose)`
    /// ("projectileClipped").
    fn projectile_clipped(&mut self, ground: &Self::Ground, check_close: bool) -> Result<bool>;
    /// `PickupHandler.canTake(player, item, type)` ("canTake").
    fn can_take(&mut self, ground: &Self::Ground, kind: i32) -> Result<bool>;
    /// `SpellBlocks.isBlocked(spellId, node)` ("spellBlocked").
    fn spell_blocked(&mut self, spell_id: i32, ground: &Self::Ground) -> Result<bool>;
    /// `dialogueInterpreter.sendDialogue(text)` ("interpreterDialogue").
    fn interpreter_dialogue(&mut self, text: &str) -> Result<()>;
    /// `dialogueInterpreter.open(id, NPC(id), true)` ("openDialogue").
    fn open_dialogue(&mut self, id: i32) -> Result<()>;
    /// `Projectile.create(start, end, id, startHeight, endHeight,
    /// startDelay, speed, angle, distance).send()` ("projectile").
    #[allow(clippy::too_many_arguments)]
    fn send_projectile(
        &mut self,
        start: [i32; 3],
        end: [i32; 3],
        id: i32,
        start_height: i32,
        end_height: i32,
        start_delay: i32,
        speed: i32,
        angle: i32,
        distance: i32,
    ) -> Result<()>;
    /// `GroundItemManager.get(id, location, player)` ("groundItem").
    fn ground_item(&mut self, id: i32, at: [i32; 3]) -> Result<Option<Self::Ground>>;
    /// `groundItem.isActive()` ("groundActive").
    fn ground_active(&mut self, ground: &Self::Ground) -> Result<bool>;
    /// `GroundItemManager.destroy(item)` ("destroyGround").
    fn destroy_ground(&mut self, ground: &Self::Ground) -> Result<()>;
    /// `packetDispatch.sendPositionedGraphics(graphics, location)`
    /// ("positionedGraphics").
    fn positioned_graphics(&mut self, graphics: Graphics, at: [i32; 3]) -> Result<()>;
    /// `TelekineticZone.getZone(player).moveStatue()` ("moveStatue").
    fn move_statue(&mut self) -> Result<()>;
    /// `entity.getExtension(BountyHunterActivity.class)` and the player's
    /// entry ("extension").
    fn bounty(&mut self) -> Result<Option<Bounty>>;
    /// ContentAPI `isStunned(player)` ("stunned").
    fn stunned(&mut self) -> Result<bool>;
    /// `player.inCombat()` ("inCombat").
    fn in_combat(&mut self) -> Result<bool>;
    /// `pulseManager.run(MovementPulse(player, target) { pulse() = true },
    /// STANDARD)` ("movementTo", "runTyped", "movementPulse").
    fn bounty_chase(&mut self, to: Chase) -> Result<()>;
    /// `RegionManager.getTeleportLocation(location, radius)`
    /// ("teleportLocationNear").
    fn teleport_location_near(&mut self, at: [i32; 3], radius: i32) -> Result<Option<[i32; 3]>>;
    /// `teleporter.send(location, NORMAL, audio)` ("teleportAudio").
    fn teleport_with_audio(&mut self, at: Option<[i32; 3]>, audio: i32) -> Result<bool>;
    /// `teleporter.currentTeleport.stop()` ("stopTeleport").
    fn stop_teleport(&mut self) -> Result<()>;
}

/// `Skills.MAGIC`.
const MAGIC: i32 = 6;
/// The staff of light.
const STAFF_OF_LIGHT: i32 = 14726;

/// The name `getName()` gives an item (a null name prints "null").
fn name<H: Host>(h: &mut H, id: i32) -> String {
    h.item_name(id).unwrap_or_else(|| "null".into())
}

/// `checkLevelRequirement(caster, message)` of a non-combat spell (the
/// assisted level: `getLevel(MAGIC, false)`).
fn check_level_requirement<H: Host>(h: &mut H, spell: &Spell, message: bool) -> Result<bool> {
    if h.level_assist(MAGIC, false)? < spell.level {
        if message {
            h.packet_message(&format!(
                "You need a Magic level of {} to cast this spell.",
                spell.level
            ))?;
        }
        return Ok(false);
    }
    Ok(true)
}

/// `MagicSpell.meetsRequirements(caster, message, remove)` for a player.
pub fn meets_requirements<H: Host>(
    h: &mut H,
    spell: &Spell,
    message: bool,
    remove: bool,
) -> Result<bool> {
    if !check_level_requirement(h, spell, message)? {
        return Ok(false);
    }
    if let Some(auto) = h.autocast()? {
        let first = h.equipment(3)?.ok_or(Error::Null)?;
        let slayer = h
            .item_name(first)
            .ok_or(Error::Null)?
            .contains("layer's staff");
        let second = h.equipment(3)?.ok_or(Error::Null)?;
        let void_knight = h
            .item_name(second)
            .ok_or(Error::Null)?
            .contains("knight mace");
        if (auto == 31 && !slayer) || (auto == 42 && !void_knight) {
            h.packet_message("You need the proper staff to autocast this spell.")?;
            return Ok(false);
        }
    }
    // The binding spells' delay reads the spell id whatever the book: Heal
    // Group is the lunar book's 30.
    if matches!(spell.spell_id, 12 | 30 | 56) && m::attr_int(h, "entangleDelay", 0)? > h.ticks()? {
        h.message("You have recently cast a binding spell.")?;
        return Ok(false);
    }
    if h.equipment(3)?.is_some() && h.equipment(3)? == Some(STAFF_OF_LIGHT) && h.random(100)? < 13 {
        h.message("Your staff negates the rune requirement of the spell.")?;
        return Ok(true);
    }
    let Some(runes) = spell.runes else {
        return Ok(true);
    };
    if let Some((id, _)) = m::has_runes(h, runes)? {
        if message {
            let name = name(h, id);
            h.packet_message(&format!(
                "You don't have enough {name}s to cast this spell."
            ))?;
        }
        return Ok(false);
    }
    if remove {
        let list = match h.attribute(super::runes::SPELL_RUNES)? {
            None => Vec::new(),
            Some(Attr::Items(items)) => items,
            Some(_) => return Err(Error::Cast),
        };
        for item in list {
            h.inventory_remove(&[item])?;
        }
        h.remove_attribute(super::runes::SPELL_RUNES)?;
    }
    Ok(true)
}

/// `MagicSpell.visualize(entity, target)`: graphics, animation and the
/// global audio with delay 20.
fn visualize<H: Host>(h: &mut H, spell: &Spell) -> Result<()> {
    h.graphics(spell.graphic)?;
    h.animate(spell.animation)?;
    let audio = spell.audio.ok_or(Error::Null)?;
    let here = h.location()?.ok_or(Error::Null)?;
    h.global_audio(here, audio, 20, 1, 8)
}

/// `getExperience(player)`: `EnchantSpell` gives three quarters in the
/// Enchantment Chamber.
fn experience<H: Host>(h: &mut H, spell: &Spell) -> Result<f64> {
    if spell.class == Class::Enchant && h.in_zone("Enchantment Chamber")? {
        return Ok(spell.experience - spell.experience * 0.25);
    }
    Ok(spell.experience)
}

/// `Location.getDistance(first, second)` (the squares in `int`).
pub fn distance(a: [i32; 3], b: [i32; 3]) -> f64 {
    let x = a[0].wrapping_sub(b[0]);
    let y = a[1].wrapping_sub(b[1]);
    f64::from(x.wrapping_mul(x).wrapping_add(y.wrapping_mul(y))).sqrt()
}

/// `this.withinDistance(other, dist)`.
fn within_distance(this: [i32; 3], other: [i32; 3], dist: i32) -> bool {
    other[2] == this[2] && distance(this, other) <= f64::from(dist)
}

/// `MagicSpell.castSpell(p, book, spellId, target)` for these plugins: the
/// cast of a spell no plugin registers is `false` after the delay check.
pub fn cast_spell<H: super::lunar::Host>(
    h: &mut H,
    book: SpellBook,
    spell_id: i32,
    target: &CastTarget<H::Node, H::Ground>,
) -> Result<bool> {
    if m::attr_int(h, "magic-delay", 0)? > h.ticks()? {
        return Ok(false);
    }
    let Some(spell) = registered(book, spell_id) else {
        return Ok(false);
    };
    if spell.book != book || h.spell_book()? != book.interface_id() {
        return Ok(false);
    }
    let (location, target_id) = match target {
        CastTarget::Caster => (None, 0),
        CastTarget::Item(item) => (None, item.id),
        CastTarget::Ground(g) => {
            let info = h.ground_info(g)?;
            (Some(info.at), info.id)
        }
        CastTarget::Entity(n, id) | CastTarget::Scenery(n, id) => (h.node_location(n)?, *id),
    };
    if let Some(there) = location {
        let here = h.location()?.ok_or(Error::Null)?;
        if !within_distance(there, here, 15) {
            return Ok(false);
        }
        h.face_location(Some(there))?;
    }
    match target {
        CastTarget::Caster => h.face_temporary(None, target_id, 1)?,
        CastTarget::Entity(n, _) => h.face_temporary(Some(n), target_id, 1)?,
        _ => {}
    }
    if cast(h, &spell, target, target_id)? {
        let xp = experience(h, &spell)?;
        h.add_experience_mod(MAGIC, xp, true)?;
        if m::attr_int(h, "magic-delay", 0)? <= h.ticks()? {
            let value = h.ticks()?.wrapping_add(delay(&spell));
            h.set_attribute("magic-delay", Attr::Int(value))?;
        }
        h.dispatch(Event::SpellCast(book, spell_id, Some(target_id)))?;
        return Ok(true);
    }
    Ok(false)
}

/// The spell class's `cast(entity, target)`.
fn cast<H: super::lunar::Host>(
    h: &mut H,
    spell: &Spell,
    target: &CastTarget<H::Node, H::Ground>,
    target_id: i32,
) -> Result<bool> {
    match spell.class {
        Class::Enchant => enchant(h, spell, target),
        Class::EnchantCrossbow => {
            h.open_interface(BOLT_INTERFACE)?;
            for (child, item) in BOLT_ZOOMS {
                h.item_zoom(item, 10, 270, BOLT_INTERFACE, child)?;
            }
            Ok(true)
        }
        Class::Charge => charge(h, spell),
        Class::TelekineticGrab => match target {
            CastTarget::Ground(g) => grab(h, spell, g),
            _ => Ok(false),
        },
        Class::BountyLocate => bounty(h, spell),
        Class::AncientTeleport => ancient_teleport(h, spell, target_id),
        Class::Teleother => teleother(h, spell, target),
        Class::MagicImbue
        | Class::Vengeance
        | Class::Heal
        | Class::StatBoost
        | Class::StatRestore => super::lunar::cast(h, spell, target),
    }
}

// ------------------------------------------------------------- teleother

/// `TeleotherSpells.cast(entity, target)`.
fn teleother<H: super::lunar::Host>(
    h: &mut H,
    spell: &Spell,
    target: &CastTarget<H::Node, H::Ground>,
) -> Result<bool> {
    use super::lunar::Who;
    // `target instanceof Player`: the caster's own player from the magic
    // tab, or another player's node.
    let Some((o, _)) = super::lunar::player_target(h, target) else {
        h.packet_message("You can only cast this spell on other players.")?;
        return Ok(false);
    };
    if !h.zone_teleport(0)? {
        return Ok(false);
    }
    if !h.active(o)? || h.tele_blocked_of(o)? || h.interface_opened_of(o)? {
        h.packet_message("The other player is currently busy.")?;
        return Ok(false);
    }
    if h.in_zone_of(o, "Wilderness")? && h.combat_pulse_in_combat(o)? {
        h.message("The other player has their hands full at the moment!")?;
        return Ok(true);
    }
    if !h.accept_aid(o)? {
        h.packet_message("The player is not accepting any aid.")?;
        return Ok(false);
    }
    if !meets_requirements(h, spell, true, true)? {
        return Ok(false);
    }
    let &(_, _, _, destination, location, _) = TELEOTHERS
        .iter()
        .find(|t| t.0 == spell.spell_id)
        .ok_or(Error::Null)?;
    visualize(h, spell)?;
    let there = h.location_of(o)?;
    h.graphics_at(gfx(342, 0, 0), there)?;
    let there = h.location_of(o)?;
    h.face_location(Some(there))?;
    h.set_attribute_of(o, "t-o_location", Attr::Location(location))?;
    let caster = h.username(Who::Caster)?;
    h.send_string_of(o, &caster, 326, 1)?;
    h.send_string_of(o, destination, 326, 3)?;
    h.open_interface_of(o, 326)?;
    Ok(true)
}

// ------------------------------------------------------------- ancient teleports

/// `AncientTeleportPlugin.cast(entity, target)`.
fn ancient_teleport<H: super::lunar::Host>(
    h: &mut H,
    spell: &Spell,
    target_id: i32,
) -> Result<bool> {
    if h.is_tele_blocked()? || !meets_requirements(h, spell, true, false)? {
        h.message("A magical force has stopped you from teleporting.")?;
        return Ok(false);
    }
    let &(_, _, _, location, _) = ANCIENT_TELEPORTS
        .iter()
        .find(|t| t.0 == spell.spell_id)
        .ok_or(Error::Null)?;
    if spell.spell_id == 28 {
        // The caster is a player (the class's only caster here).
        m::home_teleport(h, [3087, 3495, 0])?;
        h.dispatch(Event::SpellCast(
            SpellBook::Ancient,
            spell.spell_id,
            Some(target_id),
        ))?;
        return Ok(false);
    }
    let offset = h.random_int(3)?;
    let destination = [
        location[0],
        location[1].wrapping_add(offset),
        location[2] % 4,
    ];
    if h.teleport_as(destination, "ANCIENT")? {
        if !meets_requirements(h, spell, true, true)? {
            h.stop_teleport()?;
            return Ok(false);
        }
        if location == [3087, 3495, 0] {
            h.finish_task("VARROCK", 2, 11)?;
        }
        let runes = spell.runes.unwrap_or(&[]).to_vec();
        h.set_attribute("teleport:items", Attr::Items(runes))?;
        let delay = h.ticks()?.wrapping_add(5);
        h.set_attribute("magic-delay", Attr::Int(delay))?;
        return Ok(true);
    }
    Ok(false)
}

// ------------------------------------------------------------- enchanting

/// `EnchantSpell.cast`.
fn enchant<H: Host>(
    h: &mut H,
    spell: &Spell,
    target: &CastTarget<H::Node, H::Ground>,
) -> Result<bool> {
    let CastTarget::Item(item) = target else {
        return Ok(false);
    };
    h.viewed_tab(m::MAGIC_TAB)?;
    let level = ENCHANTS
        .iter()
        .find(|e| e.button == spell.spell_id)
        .ok_or(Error::Null)?;
    let enchanted = level
        .jewellery
        .iter()
        .find(|(from, _)| *from == item.id)
        .map(|(_, to)| *to)
        .or_else(|| MTA_SHAPES.contains(&item.id).then_some(MTA_ORB));
    let Some(enchanted) = enchanted else {
        h.packet_message("You can't use this spell on this item.")?;
        return Ok(false);
    };
    if !meets_requirements(h, spell, true, true)? {
        return Ok(false);
    }
    visualize(h, spell)?;
    let ret = h.replace_slot(item.slot, enchanted, 1)?;
    if ret != Some(*item) {
        let added = item_text(h, enchanted, 1);
        let replaced = match ret {
            None => "null".to_string(),
            Some(r) => item_text(h, r.id, r.amount),
        };
        let wanted = item_text(h, item.id, item.amount);
        h.monitor(
            "DUPE_ALERT",
            &format!(
                "Unknown slot-replacement problem when enchanting jewellery (adding {added} replaced {replaced} rather than {wanted})"
            ),
        )?;
    }
    if h.in_zone("Enchantment Chamber")? {
        h.graphics(Some(gfx(237, 110, 0)))?;
        let tier = match spell.spell_id {
            5 => 1,
            16 => 2,
            28 => 3,
            36 => 4,
            51 => 5,
            _ => 6,
        };
        let mut pizazz = 0;
        if item.id == MTA_DRAGONSTONE {
            pizazz = tier * 2;
        } else if let Some(shape) = h.shape_for(item.id)? {
            let mut convert = m::attr_int(h, "mta-convert", 0)?.wrapping_add(1);
            if convert >= 10 {
                pizazz = tier;
                convert = 0;
            }
            h.set_attribute("mta-convert", Attr::Int(convert))?;
            if shape == Shape::Bonus {
                pizazz += 1;
                let s = if pizazz != 1 { "s" } else { "" };
                h.message(&format!("You get {pizazz} bonus point{s}!"))?;
            }
        }
        if pizazz != 0 {
            // MTAType.ENCHANTERS.ordinal.
            h.mta_points(2, pizazz)?;
        }
    }
    Ok(true)
}

/// `Item.toString()`.
fn item_text<H: Host>(h: &mut H, id: i32, amount: i32) -> String {
    let name = name(h, id);
    format!("Item id={id}, name={name}, amount={amount}")
}

/// The bolt interface and the zooms `EnchantCrossbowSpell` sends: child
/// and bolt.
pub const BOLT_INTERFACE: i32 = 432;
const BOLT_ZOOMS: [(i32, i32); 10] = [
    (17, 879),
    (21, 9335),
    (25, 880),
    (28, 9336),
    (31, 9337),
    (34, 9338),
    (37, 9339),
    (40, 9340),
    (43, 9341),
    (46, 9342),
];

/// `BoltEnchantingInterface.Bolts`: button, bolt, level, runes, experience
/// and the enchanted bolt, in declaration order.
pub struct Bolt {
    pub button: i32,
    pub bolt: i32,
    pub level: i32,
    pub runes: &'static [(i32, i32)],
    pub experience: f64,
    pub enchanted: i32,
}
pub const BOLTS: [Bolt; 10] = [
    Bolt {
        button: 14,
        bolt: 879,
        level: 4,
        runes: &[(COSMIC, 1), (AIR, 2)],
        experience: 9.0,
        enchanted: 9236,
    },
    Bolt {
        button: 29,
        bolt: 9337,
        level: 7,
        runes: &[(COSMIC, 1), (MIND, 1), (WATER, 1)],
        experience: 17.0,
        enchanted: 9240,
    },
    Bolt {
        button: 18,
        bolt: 9335,
        level: 14,
        runes: &[(COSMIC, 1), (EARTH, 2)],
        experience: 19.0,
        enchanted: 9237,
    },
    Bolt {
        button: 22,
        bolt: 880,
        level: 24,
        runes: &[(COSMIC, 1), (WATER, 2)],
        experience: 29.0,
        enchanted: 9238,
    },
    Bolt {
        button: 32,
        bolt: 9338,
        level: 27,
        runes: &[(NATURE, 1), (COSMIC, 1), (AIR, 3)],
        experience: 37.0,
        enchanted: 9241,
    },
    Bolt {
        button: 26,
        bolt: 9336,
        level: 29,
        runes: &[(COSMIC, 1), (FIRE, 2)],
        experience: 33.0,
        enchanted: 9239,
    },
    Bolt {
        button: 35,
        bolt: 9339,
        level: 49,
        runes: &[(BLOOD, 1), (COSMIC, 1), (FIRE, 5)],
        experience: 59.0,
        enchanted: 9242,
    },
    Bolt {
        button: 38,
        bolt: 9340,
        level: 57,
        runes: &[(LAW, 2), (COSMIC, 1), (EARTH, 10)],
        experience: 67.0,
        enchanted: 9243,
    },
    Bolt {
        button: 41,
        bolt: 9341,
        level: 68,
        runes: &[(SOUL, 1), (COSMIC, 1), (EARTH, 15)],
        experience: 78.0,
        enchanted: 9244,
    },
    Bolt {
        button: 44,
        bolt: 9342,
        level: 87,
        runes: &[(DEATH, 1), (COSMIC, 1), (FIRE, 20)],
        experience: 97.0,
        enchanted: 9245,
    },
];

/// `BoltEnchantingInterface.usingStaff(player, rune)`.
fn bolt_staff<H: Host>(h: &mut H, rune: i32) -> Result<bool> {
    let Some(weapon) = h.equipment(3)? else {
        return Ok(false);
    };
    Ok(MagicStaff::for_id(rune).is_some_and(|s| s.staves().contains(&weapon)))
}

/// `BoltEnchantingInterface.handle(player, component, opcode, button, ...)`.
pub fn bolt_interface<H: Host>(h: &mut H, button: i32) -> Result<bool> {
    let Some(row) = BOLTS.iter().position(|b| b.button == button) else {
        return Ok(false);
    };
    let bolts = &BOLTS[row];
    h.close_interface()?;
    if h.level(MAGIC)? < bolts.level {
        h.packet_message(&format!(
            "You need a level of {} to cast this spell.",
            bolts.level
        ))?;
        return Ok(true);
    }
    for &(id, amount) in bolts.runes {
        if !h.contains_item(id, amount)? && !bolt_staff(h, id)? {
            h.packet_message("You do not have enough runes to cast this spell.")?;
            return Ok(true);
        }
    }
    let amount = h.inventory_amount(bolts.bolt)?;
    if amount < 1 {
        h.packet_message("You don't have any bolts to enchant.")?;
        return Ok(true);
    }
    if amount > 10 && !h.has_space_for(bolts.enchanted, 1)? {
        h.packet_message("Not enough space in your inventory!")?;
        return Ok(true);
    }
    h.graphics(Some(gfx(759, 0, 0)))?;
    h.animate(Some(anim(4462)))?;
    h.run_pulse(Pulse::Bolts { row, amount })?;
    Ok(true)
}

/// The bolt pulse's `pulse()`.
fn bolt_pulse<H: Host>(h: &mut H, row: usize, amount: i32) -> Result<bool> {
    let bolts = &BOLTS[row];
    let enchant = amount.min(10);
    h.inventory_remove(&[(bolts.bolt, enchant)])?;
    h.inventory_add(bolts.enchanted, enchant)?;
    for &(id, count) in bolts.runes {
        let staff = bolt_staff(h, id)?;
        if !h.contains_item(id, count)? && !staff {
            let name = name(h, id);
            h.packet_message(&format!(
                "You do not have enough {name}s to cast this spell."
            ))?;
            return Ok(true);
        }
        if !staff {
            h.inventory_remove(&[(id, count)])?;
        }
    }
    h.add_experience_mod(MAGIC, bolts.experience, true)?;
    h.packet_message("The magic of the runes coaxes out the true nature of the gem tips.")?;
    // Sounds.ENCHANTED_TIPPING_2921.
    h.play_audio(2921, 0, 1, 8)?;
    Ok(true)
}

/// A pulse's `pulse()`.
pub fn pulse<H: super::lunar::Host>(h: &mut H, pulse: &mut Pulse<H::Ground>) -> Result<bool> {
    match pulse {
        Pulse::Bolts { row, amount } => bolt_pulse(h, *row, *amount),
        Pulse::Grab { ground, delay } => grab_pulse(h, ground, *delay),
        Pulse::BakePie { pies, counter } => super::lunar::bake_pie_pulse(h, pies, *counter),
        Pulse::StringJewellery { items, counter } => {
            super::lunar::string_jewellery_pulse(h, items, counter)
        }
    }
}

// ------------------------------------------------------------- charge

/// The `SpellCharge` timer's identifier and interval.
pub const SPELL_CHARGE: &str = "magic:spellcharge";
pub const SPELL_CHARGE_TICKS: i32 = 700;

/// `ChargeSpell.cast`.
fn charge<H: Host>(h: &mut H, spell: &Spell) -> Result<bool> {
    if h.is_locked("charge_cast")? {
        h.packet_message("You need to wait for the spell to recharge.")?;
        return Ok(false);
    }
    if !meets_requirements(h, spell, true, true)? {
        return Ok(false);
    }
    h.lock_named("charge_cast", 100)?;
    visualize(h, spell)?;
    h.remove_timer(SPELL_CHARGE)?;
    if h.spawn_timer(SPELL_CHARGE)? {
        h.register_timer(SPELL_CHARGE, SPELL_CHARGE_TICKS)?;
    }
    h.packet_message("You feel charged with magic power.")?;
    Ok(true)
}

/// `SpellCharge.run(entity)` of a player: the message and sound, then the
/// timer ends.
pub fn spell_charge_run<H: Host>(h: &mut H) -> Result<bool> {
    h.api_message("Your magical charge fades away.")?;
    // Sounds.CHARGE_GONE_1650.
    h.play_audio(1650, 0, 1, 8)?;
    Ok(false)
}

// ------------------------------------------------------------- telekinetic grab

/// `TelekineticGrabSpell.SPELL_ID`.
pub const GRAB_SPELL: i32 = 19;

/// `TelekineticGrabSpell.canCast(entity, item)`.
fn can_grab<H: Host>(h: &mut H, spell: &Spell, ground: &H::Ground) -> Result<bool> {
    if h.interaction_locked()? || h.component_locked()? {
        return Ok(false);
    }
    if !h.projectile_clipped(ground, false)? {
        h.api_message("I can't reach that.")?;
        return Ok(false);
    }
    let info = h.ground_info(ground)?;
    if !h.has_space_for(info.id, info.amount)? {
        h.api_message("You don't have enough inventory space.")?;
        return Ok(false);
    }
    if !h.can_take(ground, 1)? {
        return Ok(false);
    }
    if h.spell_blocked(GRAB_SPELL, ground)? {
        h.interpreter_dialogue("You can't do that.")?;
        return Ok(false);
    }
    meets_requirements(h, spell, true, true)
}

/// `TelekineticGrabSpell.cast`.
fn grab<H: Host>(h: &mut H, spell: &Spell, ground: &H::Ground) -> Result<bool> {
    if !can_grab(h, spell, ground)? {
        return Ok(false);
    }
    h.lock(2)?;
    // visualize: the base, then the facing and the projectile.
    visualize(h, spell)?;
    let at = h.ground_info(ground)?.at;
    h.face_location(Some(at))?;
    let here = h.location()?.ok_or(Error::Null)?;
    // Projectile.getSpeed(entity, location): (int) (46 + distance * 5).
    let speed = (46.0 + distance(here, at) * 5.0) as i32;
    h.send_projectile(here, at, 143, 40, 0, 41, speed, 5, 11)?;
    // getDelay(ground.location.getDistance(entity.location)).
    let delay = (2.0 + distance(at, here) * 0.5) as i32;
    h.submit_pulse(Pulse::Grab {
        ground: ground.clone(),
        delay,
    })?;
    Ok(true)
}

/// The grab pulse's `pulse()`.
fn grab_pulse<H: Host>(h: &mut H, ground: &H::Ground, delay: i32) -> Result<bool> {
    let target = h.ground_info(ground)?;
    let Some(g) = h.ground_item(target.id, target.at)? else {
        h.packet_message("Too late!")?;
        return Ok(true);
    };
    if h.is_ahab_beer(&g) {
        // Ahab's dialogue (NPC 2692).
        h.open_dialogue(2692)?;
        return Ok(true);
    }
    let info = h.ground_info(&g)?;
    let tele_zone = h.in_zone("Telekinetic Theatre")? && info.id == 6888;
    if !h.ground_active(&g)? {
        h.packet_message("Too late!")?;
        return Ok(true);
    }
    // Sounds.VULNERABILITY_IMPACT_3008.
    h.play_audio(3008, 0, 1, 8)?;
    if !tele_zone {
        if info.charge == 1000 {
            h.inventory_add(info.id, info.amount)?;
        } else {
            h.inventory_add_charged(info.id, info.amount, info.charge)?;
        }
    } else {
        h.move_statue()?;
        h.lock(delay)?;
    }
    h.positioned_graphics(gfx(144, 0, 0), target.at)?;
    if !tele_zone {
        h.destroy_ground(&g)?;
    }
    Ok(true)
}

// ------------------------------------------------------------- bounty locate

/// `BountyLocateSpell.cast`.
fn bounty<H: Host>(h: &mut H, spell: &Spell) -> Result<bool> {
    let Some(activity) = h.bounty()? else {
        h.packet_message("You can only use this spell in the Bounty Hunter craters.")?;
        return Ok(false);
    };
    let Some(Some(location)) = activity.target else {
        h.packet_message("You don't have a target to teleport to.")?;
        return Ok(true);
    };
    if h.has_timer("frozen")? || h.stunned()? {
        let what = if h.stunned()? { "stunned." } else { "frozen." };
        h.packet_message(&format!("You can't use this when {what}"))?;
        return Ok(true);
    }
    let combat = h.in_combat()?;
    if !meets_requirements(h, spell, true, combat)? {
        return Ok(false);
    }
    if combat {
        h.packet_message("You were fighting recently so you'll run instead of teleport.")?;
        let here = h.location()?.ok_or(Error::Null)?;
        let mut to = Chase::Target;
        if !within_distance(location, here, 30) {
            let x = location[0].wrapping_sub(here[0]).clamp(-30, 30);
            let y = location[1].wrapping_sub(here[1]).clamp(-30, 30);
            to = Chase::Tile([
                here[0].wrapping_add(x),
                here[1].wrapping_add(y),
                here[2] % 4,
            ]);
        }
        h.bounty_chase(to)?;
        return Ok(true);
    }
    let destination = h.teleport_location_near(location, 5)?;
    if h.teleport_with_audio(destination, -1)? {
        if !meets_requirements(h, spell, true, true)? {
            h.stop_teleport()?;
            return Ok(false);
        }
        let value = h.ticks()?.wrapping_add(5);
        h.set_attribute("magic-delay", Attr::Int(value))?;
        return Ok(true);
    }
    Ok(false)
}
