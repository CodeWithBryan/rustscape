//! The standard book's listener-based spells: `SpellListeners.run` and the
//! `SpellListener` helpers (`requires`, `removeRunes`, `addXP`,
//! `visualizeSpell`, `setDelay`, `showMagicTab`) with `ModernListeners`'
//! registrations and bodies, ported from the pinned `SpellListeners.kt`,
//! `SpellListener.kt`, `ModernListeners.kt`, `ModernData.kt` and
//! `HomeTeleportHelper.kt`.
//!
//! Every outside call is one method of [`Host`], made in the original's
//! order; the replay of `fixtures/modern-spells` (oracle/modern-spells)
//! records them exactly as the original's recording world does. The
//! movement pulse that walks to a scenery target and the scripts the bodies
//! queue are values the host keeps and hands back ([`movement_update`],
//! [`script`], [`skill_create`]).
use super::SpellBook;
use super::runes::{MagicStaff, RuneServices, SPELL_RUNES, rune_cost};

/// `SpellListener.NPC`, `OBJECT`, `ITEM`, `PLAYER`, `NONE`, `GROUND_ITEM`.
pub mod kind {
    pub const NPC: i32 = -1;
    pub const OBJECT: i32 = -2;
    pub const ITEM: i32 = -3;
    pub const PLAYER: i32 = -4;
    pub const NONE: i32 = -5;
    pub const GROUND_ITEM: i32 = -6;
}

/// `Skills.MAGIC`, `Skills.SMITHING`.
pub const MAGIC: i32 = 6;
pub const SMITHING: i32 = 13;
/// The interface tab `showMagicTab` views.
pub const MAGIC_TAB: i32 = 6;

#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    /// A NullPointerException.
    Null,
    /// An index outside an array's bounds.
    Index,
    /// A ClassCastException (an attribute of another type).
    Cast,
    /// An IllegalStateException: `requires`' refusal (caught by
    /// `SpellListeners.run`) or another one (thrown on).
    IllegalState,
    /// A required service failed; preceding effects are kept.
    Binding(String),
}

pub type Result<T> = std::result::Result<T, Error>;

impl Error {
    /// The original's exception class, as the corpus names it.
    pub fn class(&self) -> &str {
        match self {
            Self::Null => "Null",
            Self::Index => "Index",
            Self::Cast => "Cast",
            Self::IllegalState => "java.lang.IllegalStateException",
            Self::Binding(s) => s,
        }
    }
}

/// An attribute value as the player's store holds it.
#[derive(Debug, Clone, PartialEq)]
pub enum Attr {
    Int(i32),
    Bool(bool),
    /// An `ArrayList<Item>` (`spell:runes`): id and amount.
    Items(Vec<(i32, i32)>),
    Str(String),
    /// A `Location` (the group teleports' `t-o_location`).
    Location([i32; 3]),
}

/// An inventory item a spell is cast on: its id, amount and slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItemNode {
    pub id: i32,
    pub amount: i32,
    pub slot: i32,
}

/// The node `SpellListeners.run` is given.
#[derive(Debug, Clone, PartialEq)]
pub enum Target<N> {
    /// `null` (the magic tab).
    None,
    /// An inventory item (the ITEM type).
    Item(ItemNode),
    /// Another node (scenery, an NPC, a player, a ground item) and its id.
    Node(N, i32),
}

impl<N> Target<N> {
    /// `node?.id ?: 0`.
    pub fn id(&self) -> i32 {
        match self {
            Self::None => 0,
            Self::Item(i) => i.id,
            Self::Node(_, id) => *id,
        }
    }
    fn event_id(&self) -> Option<i32> {
        match self {
            Self::None => None,
            _ => Some(self.id()),
        }
    }
}

/// `Animation(id, priority)` as the bodies build it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Animation {
    pub id: i32,
    /// `Animator.Priority` by name: "MID" for `Animation(id)`.
    pub priority: &'static str,
}
/// `Graphics(id, height, delay)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Graphics {
    pub id: i32,
    pub height: i32,
    pub delay: i32,
}
const fn anim(id: i32) -> Animation {
    Animation {
        id,
        priority: "MID",
    }
}
const fn gfx(id: i32, height: i32) -> Graphics {
    Graphics {
        id,
        height,
        delay: 0,
    }
}

/// An event a body dispatches (`player.dispatch(...)`).
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    /// `SpellCastEvent(book, spellId, target)`: the target's id.
    SpellCast(SpellBook, i32, Option<i32>),
    /// `TeleportEvent(NORMAL, TeleportMethod.SPELL, -1, location)`.
    Teleport([i32; 3]),
    /// `ItemAlchemizationEvent(itemId, isHigh)`.
    ItemAlchemization(i32, bool),
    /// `ResourceProducedEvent(itemId, amount, source, -1)`: the source's id.
    ResourceProduced(i32, i32, i32),
}

/// `QueueStrength`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Strength {
    Weak,
    Normal,
    Strong,
    Soft,
}
impl Strength {
    pub fn name(self) -> &'static str {
        match self {
            Self::Weak => "WEAK",
            Self::Normal => "NORMAL",
            Self::Strong => "STRONG",
            Self::Soft => "SOFT",
        }
    }
}

/// A script a body queued (`queueScript(player, delay, strength, persist)`),
/// with what its lambda captured.
#[derive(Debug, Clone, PartialEq)]
pub enum Script {
    /// `homeTeleport`'s script: the destination.
    HomeTeleport([i32; 3]),
    /// `chargeOrb`'s script: the orb, the obelisk's id, the amount asked
    /// for and the `crafted` counter the lambda captured.
    ChargeOrb {
        orb: usize,
        node: i32,
        amount: i32,
        crafted: i32,
    },
    /// The lunar `dream`'s script: the next heal tick, the next hard-reset
    /// tick and whether it waits for that reset.
    Dream {
        next_heal: i32,
        next_reset: i32,
        waiting: bool,
    },
}

/// `MovementPulse(player, node, Pathfinder.SMART)` of `SpellListeners.run`:
/// the listener, its range and its node.
#[derive(Debug, Clone, PartialEq)]
pub struct MovementPulse<N> {
    pub listener: Listener,
    pub button: i32,
    pub range: i32,
    pub node: Target<N>,
}

/// The services of the bodies. Each method is one recorded call of the
/// original (its name in the corpus is given), except the plain accessors
/// at the end.
pub trait Host {
    /// A node the host passes through (a scenery target).
    type Node: Clone;

    /// `player.scripts.removeWeakScripts()` ("removeWeakScripts").
    fn remove_weak_scripts(&mut self) -> Result<()>;
    /// `player.pulseManager.run(MovementPulse)` ("movementPulse").
    fn movement_pulse(&mut self, pulse: MovementPulse<Self::Node>) -> Result<()>;
    /// The base `MovementPulse.update()`: one step of the walk
    /// ("walkStep"); false while the walk goes on.
    fn walk_step(&mut self) -> Result<bool>;
    /// `Pulse.stop()` of the movement pulse ("stopPulse").
    fn stop_pulse(&mut self) -> Result<()>;
    /// `node.centerLocation` ("centerLocation").
    fn center_location(&mut self, node: &Target<Self::Node>) -> Result<Option<[i32; 3]>>;
    /// `node.getFaceLocation(from)` ("nodeFaceLocation").
    fn node_face_location(
        &mut self,
        node: &Target<Self::Node>,
        from: [i32; 3],
    ) -> Result<Option<[i32; 3]>>;
    /// `hasLineOfSight(player, node)` ("lineOfSight").
    fn line_of_sight(&mut self, node: &Target<Self::Node>) -> Result<bool>;
    /// `player.faceLocation(location)` ("faceLocation").
    fn face_location(&mut self, location: Option<[i32; 3]>) -> Result<()>;

    /// `player.getAttribute(key, default)`: the stored value
    /// ("getAttribute").
    fn attribute(&mut self, key: &str) -> Result<Option<Attr>>;
    /// `player.setAttribute(key, value)` ("setAttribute").
    fn set_attribute(&mut self, key: &str, value: Attr) -> Result<()>;
    /// `player.removeAttribute(key)` ("removeAttribute").
    fn remove_attribute(&mut self, key: &str) -> Result<()>;
    /// `GameWorld.ticks` ("ticks").
    fn ticks(&mut self) -> Result<i32>;
    /// `player.skills.getLevel(skill)` ("level").
    fn level(&mut self, skill: i32) -> Result<i32>;
    /// `player.skills.addExperience(skill, amount)` ("xp").
    fn add_experience(&mut self, skill: i32, amount: f64) -> Result<()>;
    /// `player.sendMessage(text)` ("message").
    fn message(&mut self, text: &str) -> Result<()>;
    /// ContentAPI `sendMessage(player, text)` ("sendMessage").
    fn api_message(&mut self, text: &str) -> Result<()>;
    /// `player.packetDispatch.sendMessage(text)` ("packetMessage").
    fn packet_message(&mut self, text: &str) -> Result<()>;
    /// ContentAPI `sendDialogue(player, text)` ("dialogue").
    fn dialogue(&mut self, text: &str) -> Result<()>;
    /// `player.equipment.get(slot)`: the item id ("equipment").
    fn equipment(&mut self, slot: i32) -> Result<Option<i32>>;
    /// `player.inventory.getAmount(id)` ("amount").
    fn inventory_amount(&mut self, id: i32) -> Result<i32>;
    /// `player.inventory.remove(*items)` ("remove").
    fn inventory_remove(&mut self, items: &[(i32, i32)]) -> Result<bool>;
    /// `player.isTeleBlocked` ("teleBlocked").
    fn is_tele_blocked(&mut self) -> Result<bool>;
    /// `player.teleporter.send(location, NORMAL)` ("teleport").
    fn teleport(&mut self, location: [i32; 3]) -> Result<bool>;
    /// `player.dispatch(event)` ("dispatch").
    fn dispatch(&mut self, event: Event) -> Result<()>;
    /// ContentAPI `hasRequirement(player, quest, message)`
    /// ("hasRequirement"): the quest by its `Quests` name.
    fn has_requirement(&mut self, quest: &str, message: bool) -> Result<bool>;
    /// `achievementDiaryManager.finishTask(player, type, level, index)`
    /// ("finishTask"): the `DiaryType` by name.
    fn finish_task(&mut self, diary: &str, level: i32, index: i32) -> Result<()>;
    /// `achievementDiaryManager.getDiary(type).level` ("diaryLevel").
    fn diary_level(&mut self, diary: &str) -> Result<i32>;
    /// `houseManager.location.exitLocation` ("houseExit").
    fn house_exit(&mut self) -> Result<Option<[i32; 3]>>;
    /// `houseManager.preEnter(player, buildingMode)` ("housePreEnter").
    fn house_pre_enter(&mut self, building: bool) -> Result<()>;
    /// `houseManager.getEnterLocation()` ("houseEnterLocation").
    fn house_enter_location(&mut self) -> Result<Option<[i32; 3]>>;
    /// `houseManager.postEnter(player, buildingMode)` ("housePostEnter").
    fn house_post_enter(&mut self, building: bool) -> Result<()>;
    /// `ServerConstants.HOME_LOCATION` ("homeLocation").
    fn home_location(&mut self) -> Result<Option<[i32; 3]>>;
    /// `player.walkingQueue.reset()` ("resetWalk").
    fn reset_walk(&mut self) -> Result<()>;
    /// `player.pulseManager.clear()` ("clearPulses").
    fn clear_pulses(&mut self) -> Result<()>;
    /// `player.timers.getTimer(name) != null` ("getTimer").
    fn has_timer(&mut self, name: &str) -> Result<bool>;
    /// `player.locks.isTeleportLocked` ("teleportLocked").
    fn teleport_locked(&mut self) -> Result<bool>;
    /// `player.zoneMonitor.isRestricted(restriction)` ("restricted"), by
    /// the restriction's name.
    fn restricted(&mut self, restriction: &str) -> Result<bool>;
    /// `queueScript(player, delay, strength, persist) { ... }`
    /// ("queueScript").
    fn queue_script(
        &mut self,
        delay: i32,
        strength: Strength,
        persist: bool,
        script: Script,
    ) -> Result<()>;
    /// `delayScript(player, ticks)` ("delayScript").
    fn delay_script(&mut self, ticks: i32) -> Result<bool>;
    /// `stopExecuting(player)` ("stopExecuting").
    fn stop_executing(&mut self) -> Result<bool>;
    /// `playGlobalAudio(location, id, delay, loops, radius)`
    /// ("globalAudio").
    fn global_audio(
        &mut self,
        location: [i32; 3],
        id: i32,
        delay: i32,
        loops: i32,
        radius: i32,
    ) -> Result<()>;
    /// `player.packetDispatch.sendGraphic(id)` ("sendGraphic").
    fn send_graphic(&mut self, id: i32) -> Result<()>;
    /// `player.packetDispatch.sendAnimation(id)` ("sendAnimation").
    fn send_animation(&mut self, id: i32) -> Result<()>;
    /// `player.properties.teleportLocation = location`
    /// ("teleportLocation").
    fn set_teleport_location(&mut self, location: [i32; 3]) -> Result<()>;

    /// `player.inventory.add(Item(id, amount))` ("add").
    fn inventory_add(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `player.inventory.hasSpaceFor(Item(id, amount))` ("hasSpaceFor").
    fn has_space_for(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `player.inventory.toArray()`: each slot's item ("toArray").
    fn inventory_slots(&mut self) -> Result<Vec<Option<ItemNode>>>;
    /// ContentAPI `inInventory(player, id, amount)` ("inInventory").
    fn in_inventory(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// ContentAPI `amountInInventory(player, id)` ("amountInInventory").
    fn amount_in_inventory(&mut self, id: i32) -> Result<i32>;
    /// ContentAPI `addItem(player, id, amount)` to the inventory
    /// ("addItem").
    fn add_item(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `player.pulseManager.current is MovementPulse` ("currentPulse").
    fn current_pulse_is_movement(&mut self) -> Result<bool>;
    /// `player.zoneMonitor.isInZone(name)` ("inZone").
    fn in_zone(&mut self, name: &str) -> Result<bool>;
    /// `savedData.activityData.isBonesToPeaches` ("bonesToPeaches").
    fn bones_to_peaches(&mut self) -> Result<bool>;
    /// `setCurrentScriptState(player, state)` ("setScriptState").
    fn set_script_state(&mut self, state: i32) -> Result<()>;
    /// ContentAPI `playAudio(player, id, delay, loops)` with no location
    /// ("playAudio").
    fn play_audio(&mut self, id: i32, delay: i32, loops: i32, radius: i32) -> Result<()>;
    /// `player.visualize(animation, graphics)` ("visualize").
    fn visualize(&mut self, animation: Animation, graphics: Graphics) -> Result<()>;
    /// `player.lock(ticks)` ("lock").
    fn lock(&mut self, ticks: i32) -> Result<()>;
    /// `player.animator.forceAnimation(Animation(id))` ("forceAnimation"),
    /// MID priority.
    fn force_animation(&mut self, id: i32) -> Result<()>;
    /// `player.interfaceManager.setViewedTab(tab)` ("viewedTab").
    fn viewed_tab(&mut self, tab: i32) -> Result<()>;
    /// `player.pulseManager.run(SmeltingPulse(player, item, bar, amount,
    /// heat))` ("run"): the bar's ordinal in `smelting::BARS`.
    fn run_smelting(&mut self, item: ItemNode, bar: usize, amount: i32, heat: bool) -> Result<()>;
    /// `sendSkillDialogue(player) { withItems(orb) ... }` ("skillDialogue"):
    /// the host keeps the dialogue and answers its callbacks through
    /// [`skill_max_amount`] and [`skill_create`].
    fn skill_dialogue(&mut self, dialogue: SkillDialogue) -> Result<()>;

    /// `player.location` (a plain read).
    fn location(&mut self) -> Result<Option<[i32; 3]>>;
    /// `ItemDefinition.forId(id).name` (a plain read).
    fn item_name(&mut self, id: i32) -> Option<String>;
    /// `ItemDefinition.isTradeable` (a plain read).
    fn tradeable(&mut self, id: i32) -> Result<bool>;
    /// `ItemDefinition.isAlchemizable` (a plain read).
    fn alchemizable(&mut self, id: i32) -> Result<bool>;
    /// `ItemDefinition.getAlchemyValue(high)` (a plain read).
    fn alchemy_value(&mut self, id: i32, high: bool) -> Result<i32>;
    /// MTAListeners: `AlchemistItem.getCost()` (a plain read of the
    /// playground's shuffled cost).
    fn mta_alch_cost(&mut self, item: crate::world::mta::alchemist::Item) -> Result<i32>;
    /// MTAListeners: `AlchemistZone.freeConvert` (a plain read).
    fn mta_free_convert(&mut self) -> Result<Option<crate::world::mta::alchemist::Item>>;
    /// `player.dialogueInterpreter.sendDialogue(lines...)`
    /// ("interpreterDialogue", the lines joined by '|').
    fn send_dialogue_lines(&mut self, lines: &[&str]) -> Result<()>;
}

/// The charge-orb skill dialogue: the orb's row in [`CHARGE_ORBS`] and the
/// obelisk's id (the lambda's `node`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SkillDialogue {
    pub orb: usize,
    pub node: i32,
}

// ------------------------------------------------------------------ listeners

/// A body `ModernListeners.defineListeners` registers with `onCast`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Listener {
    Home,
    Varrock,
    Lumbridge,
    Falador,
    Camelot,
    Ardougne,
    Watchtower,
    Trollheim,
    ApeAtoll,
    House,
    LowAlchemy,
    HighAlchemy,
    Superheat,
    BonesToBananas,
    BonesToPeaches,
    ChargeOrb,
    /// `MTASpellListeners`' low (false) or high (true) alchemy on one of
    /// the playground's items (world::mta::listeners).
    MtaAlchemy(bool),
    /// A `LunarListeners` body.
    Lunar(super::lunar::Listener),
}

/// `Modern.*` button ids.
pub mod button {
    pub const HOME_TELEPORT: i32 = 0;
    pub const BONES_TO_BANANAS: i32 = 9;
    pub const LOW_ALCHEMY: i32 = 13;
    pub const VARROCK_TELEPORT: i32 = 15;
    pub const LUMBRIDGE_TELEPORT: i32 = 18;
    pub const FALADOR_TELEPORT: i32 = 21;
    pub const TELEPORT_TO_HOUSE: i32 = 23;
    pub const SUPERHEAT: i32 = 25;
    pub const CAMELOT_TELEPORT: i32 = 26;
    pub const ARDOUGNE_TELEPORT: i32 = 32;
    pub const HIGH_ALCHEMY: i32 = 34;
    pub const CHARGE_WATER_ORB: i32 = 35;
    pub const WATCHTOWER_TELEPORT: i32 = 37;
    pub const CHARGE_EARTH_ORB: i32 = 39;
    pub const BONES_TO_PEACHES: i32 = 40;
    pub const TROLLHEIM_TELEPORT: i32 = 44;
    pub const CHARGE_FIRE_ORB: i32 = 46;
    pub const APE_ATOLL_TELEPORT: i32 = 47;
    pub const CHARGE_AIR_ORB: i32 = 49;
}

/// `ChargeOrbData`: obelisk, runes, level, experience, graphics, sound and
/// the charged orb, in declaration order.
pub struct ChargeOrbData {
    pub obelisk: i32,
    pub runes: [(i32, i32); 3],
    pub level: i32,
    pub experience: f64,
    pub graphics: Graphics,
    pub sound: i32,
    pub orb: i32,
}
pub const CHARGE_ORBS: [ChargeOrbData; 4] = [
    ChargeOrbData {
        obelisk: 2151,
        runes: [(COSMIC, 3), (WATER, 30), (UNPOWERED_ORB, 1)],
        level: 56,
        experience: 66.0,
        graphics: gfx(149, 90),
        sound: 118,
        orb: 571,
    },
    ChargeOrbData {
        obelisk: 29415,
        runes: [(COSMIC, 3), (EARTH, 30), (UNPOWERED_ORB, 1)],
        level: 60,
        experience: 70.0,
        graphics: gfx(151, 90),
        sound: 115,
        orb: 575,
    },
    ChargeOrbData {
        obelisk: 2153,
        runes: [(COSMIC, 3), (FIRE, 30), (UNPOWERED_ORB, 1)],
        level: 63,
        experience: 73.0,
        graphics: gfx(152, 90),
        sound: 117,
        orb: 569,
    },
    ChargeOrbData {
        obelisk: 2152,
        runes: [(COSMIC, 3), (AIR, 30), (UNPOWERED_ORB, 1)],
        level: 66,
        experience: 76.0,
        graphics: gfx(150, 90),
        sound: 116,
        orb: 573,
    },
];

/// `Items` ids the bodies name.
pub const FIRE: i32 = 554;
pub const WATER: i32 = 555;
pub const AIR: i32 = 556;
pub const EARTH: i32 = 557;
pub const NATURE: i32 = 561;
pub const LAW: i32 = 563;
pub const COSMIC: i32 = 564;
pub const UNPOWERED_ORB: i32 = 567;
pub const BANANA: i32 = 1963;
pub const PEACH: i32 = 6883;
pub const COINS: i32 = 995;

/// The `onCast` registrations by key: the generic ones
/// (`book:spell:type`) and the id-specific ones (`book:spell:type:id`).
/// The charge-orb lines pass their range 3 positionally, so it lands in
/// the vararg ids: each orb is registered for its obelisk and for id 3,
/// both with the default range 10.
fn registered(button: i32, kind: i32, id: Option<i32>) -> Option<Listener> {
    use crate::world::spells::modern::button as b;
    use Listener::*;
    match id {
        Some(id) => {
            if kind == self::kind::ITEM {
                // MTASpellListeners' onCast(LOW/HIGH_ALCHEMY, ITEM, *MTA_ALCH_ITEMS).
                let high = match button {
                    b::LOW_ALCHEMY => false,
                    b::HIGH_ALCHEMY => true,
                    _ => return None,
                };
                return crate::world::mta::listeners::ALCH_ITEMS
                    .contains(&id)
                    .then_some(MtaAlchemy(high));
            }
            if kind != self::kind::OBJECT {
                return None;
            }
            let orb = CHARGE_ORBS
                .iter()
                .position(|o| o.obelisk == id || id == 3)?;
            let orb_button = [
                b::CHARGE_WATER_ORB,
                b::CHARGE_EARTH_ORB,
                b::CHARGE_FIRE_ORB,
                b::CHARGE_AIR_ORB,
            ];
            // Each orb's own obelisk, or id 3 for every orb.
            let index = if id == 3 {
                orb_button.iter().position(|x| *x == button)?
            } else {
                orb
            };
            (orb_button[index] == button).then_some(ChargeOrb)
        }
        None => Some(match (button, kind) {
            (b::HOME_TELEPORT, self::kind::NONE) => Home,
            (b::VARROCK_TELEPORT, self::kind::NONE) => Varrock,
            (b::LUMBRIDGE_TELEPORT, self::kind::NONE) => Lumbridge,
            (b::FALADOR_TELEPORT, self::kind::NONE) => Falador,
            (b::CAMELOT_TELEPORT, self::kind::NONE) => Camelot,
            (b::ARDOUGNE_TELEPORT, self::kind::NONE) => Ardougne,
            (b::WATCHTOWER_TELEPORT, self::kind::NONE) => Watchtower,
            (b::TROLLHEIM_TELEPORT, self::kind::NONE) => Trollheim,
            (b::APE_ATOLL_TELEPORT, self::kind::NONE) => ApeAtoll,
            (b::TELEPORT_TO_HOUSE, self::kind::NONE) => House,
            (b::LOW_ALCHEMY, self::kind::ITEM) => LowAlchemy,
            (b::HIGH_ALCHEMY, self::kind::ITEM) => HighAlchemy,
            (b::SUPERHEAT, self::kind::ITEM) => Superheat,
            (b::BONES_TO_BANANAS, self::kind::NONE) => BonesToBananas,
            (b::BONES_TO_PEACHES, self::kind::NONE) => BonesToPeaches,
            _ => return None,
        }),
    }
}

/// Every registration key of `ModernListeners` with its range, as
/// `SpellListeners.spellRanges` holds them ("book:spell:type[:id]=range").
pub fn registrations() -> Vec<String> {
    let mut keys = Vec::new();
    for button in 0..64 {
        for kind in [kind::NONE, kind::ITEM] {
            if registered(button, kind, None).is_some() {
                keys.push(format!("modern:{button}:{kind}=10"));
            }
        }
        for id in crate::world::mta::listeners::ALCH_ITEMS {
            if registered(button, kind::ITEM, Some(id)).is_some() {
                keys.push(format!("modern:{button}:{}:{id}=10", kind::ITEM));
            }
        }
        for orb in &CHARGE_ORBS {
            for id in [orb.obelisk, 3] {
                if registered(button, kind::OBJECT, Some(id)).is_some() {
                    keys.push(format!("modern:{button}:{}:{id}=10", kind::OBJECT));
                }
            }
        }
    }
    keys.sort();
    keys.dedup();
    keys
}

/// `SpellListeners.get(spellID, type, id, book)`, then the generic key: the
/// listener ModernListeners registered for it, if any.
pub fn listener(book: &str, button: i32, kind: i32, id: i32) -> Option<Listener> {
    match book {
        "modern" => registered(button, kind, Some(id)).or_else(|| registered(button, kind, None)),
        "lunar" => super::lunar::registered(button, kind).map(Listener::Lunar),
        _ => None,
    }
}

/// `SpellListeners.run(button, type, book, player, node)` with a listener
/// already found by [`listener`] (a key the original does not register
/// does nothing there).
pub fn run<H: super::lunar::Host>(
    h: &mut H,
    found: Listener,
    button: i32,
    kind: i32,
    book: &str,
    node: Target<H::Node>,
) -> Result<()> {
    // The range: none of these registrations passes one.
    let range = 10;
    h.remove_weak_scripts()?;
    if [
        self::kind::NPC,
        self::kind::OBJECT,
        self::kind::PLAYER,
        self::kind::GROUND_ITEM,
    ]
    .contains(&kind)
    {
        return h.movement_pulse(MovementPulse {
            listener: found,
            button,
            range,
            node,
        });
    }
    match invoke(h, found, &node) {
        Ok(()) => {
            let book = match book.to_uppercase().as_str() {
                "MODERN" => SpellBook::Modern,
                "ANCIENT" => SpellBook::Ancient,
                "LUNAR" => SpellBook::Lunar,
                _ => return Err(Error::Binding("java.lang.IllegalArgumentException".into())),
            };
            h.dispatch(Event::SpellCast(book, button, node.event_id()))
        }
        Err(Error::IllegalState) => h.remove_attribute(SPELL_RUNES),
        Err(e) => Err(e),
    }
}

/// `SpellTablets`' Bones to Bananas tablet (`Items.BONES_TO_BANANAS_8014`).
pub const B2B_TABLET: i32 = 8014;
/// `SpellTablets`' Bones to Peaches tablet (`Items.BONES_TO_PEACHES_8015`).
pub const B2P_TABLET: i32 = 8015;
/// The option both tablets register.
pub const TABLET_OPTION: &str = "break";
/// SpellTablets' class.
pub const TABLETS_LISTENER: &str = "content.global.skill.magic.SpellTablets";

/// `SpellTablets`' two `on(tablet, ITEM, "break")` lambdas: `breakTablet`
/// (audio 979, animation 4069, `lock(5)`, `tablet-spell`), the spell run
/// through `SpellListeners.run(spell, NONE, "modern", player)` with no
/// node, then the tablet removed whatever the spell did.
pub fn break_tablet<H: super::lunar::Host>(h: &mut H, tablet: i32) -> Result<bool> {
    let button = match tablet {
        B2B_TABLET => 9,
        B2P_TABLET => 40,
        _ => {
            return Err(Error::Binding(format!(
                "SpellTablets has no tablet {tablet}"
            )));
        }
    };
    h.play_audio(979, 0, 1, 8)?;
    h.force_animation(4069)?;
    h.lock(5)?;
    h.set_attribute("tablet-spell", Attr::Bool(true))?;
    if let Some(found) = listener("modern", button, kind::NONE, 0) {
        run(h, found, button, kind::NONE, "modern", Target::None)?;
    }
    h.inventory_remove(&[(tablet, 1)])?;
    Ok(true)
}

/// The movement pulse's `update()`: in range and in sight of the node, it
/// faces it, stops the walk, runs the body (`pulse()`) and stops; otherwise
/// the base update walks on.
pub fn movement_update<H: super::lunar::Host>(
    h: &mut H,
    pulse: &MovementPulse<H::Node>,
) -> Result<bool> {
    let here = h.location()?.ok_or(Error::Null)?;
    let centre = h.center_location(&pulse.node)?.ok_or(Error::Null)?;
    let near = here[2] == centre[2]
        && (centre[0] - here[0]).abs().max((centre[1] - here[1]).abs()) <= pulse.range;
    if near && h.line_of_sight(&pulse.node)? {
        movement_arrive(h, pulse)?;
        h.stop_pulse()?;
        return Ok(true);
    }
    h.walk_step()
}

/// The override's step in range and in sight, before its `stop()`: faces
/// the node, resets the walk and runs `pulse()`.
pub fn movement_arrive<H: super::lunar::Host>(
    h: &mut H,
    pulse: &MovementPulse<H::Node>,
) -> Result<()> {
    let from = h.location()?.ok_or(Error::Null)?;
    let face = h.node_face_location(&pulse.node, from)?;
    h.face_location(face)?;
    h.reset_walk()?;
    movement_pulse(h, pulse).map(|_| ())
}

/// The movement pulse's `pulse()`: the body; requires'
/// IllegalStateException removes the runes attribute. Always true.
pub fn movement_pulse<H: super::lunar::Host>(
    h: &mut H,
    pulse: &MovementPulse<H::Node>,
) -> Result<bool> {
    match invoke(h, pulse.listener, &pulse.node) {
        Ok(()) => {}
        Err(Error::IllegalState) => h.remove_attribute(SPELL_RUNES)?,
        Err(e) => return Err(e),
    }
    Ok(true)
}

fn invoke<H: super::lunar::Host>(
    h: &mut H,
    listener: Listener,
    node: &Target<H::Node>,
) -> Result<()> {
    use Listener::*;
    let item = || match node {
        Target::Item(item) => Some(*item),
        _ => None,
    };
    match listener {
        Home => {
            if !attr_bool(h, "tutorial:complete", false)? {
                return Ok(());
            }
            requires(h, 0, &[])?;
            let dest = h.home_location()?.unwrap_or([3222, 3218, 0]);
            home_teleport(h, dest)?;
            set_delay(h, 5)
        }
        Varrock => {
            requires(h, 25, &[(FIRE, 1), (AIR, 3), (LAW, 1)])?;
            let alternate = attr_bool(h, "diaries:varrock:alttele", false)?;
            let dest = if alternate {
                [3165, 3472, 0]
            } else {
                [3213, 3424, 0]
            };
            send_teleport(h, 35.0, dest)
        }
        Lumbridge => {
            requires(h, 31, &[(EARTH, 1), (AIR, 3), (LAW, 1)])?;
            send_teleport(h, 41.0, [3221, 3219, 0])
        }
        Falador => {
            requires(h, 37, &[(WATER, 1), (AIR, 3), (LAW, 1)])?;
            send_teleport(h, 47.0, [2965, 3378, 0])
        }
        Camelot => {
            requires(h, 45, &[(AIR, 5), (LAW, 1)])?;
            h.finish_task(SEERS_VILLAGE, 1, 5)?;
            let headband = h.diary_level(SEERS_VILLAGE)? == 2
                && h.equipment(HEAD)?.unwrap_or(0) == SEERS_HEADBAND;
            let dest = if headband {
                [2725, 3485, 0]
            } else {
                [2758, 3478, 0]
            };
            send_teleport(h, 55.5, dest)
        }
        Ardougne => {
            if attr_bool(h, ARDOUGNE_TELE_ATTRIBUTE, false)? {
                requires(h, 51, &[(WATER, 2), (LAW, 2)])?;
                send_teleport(h, 61.0, [2662, 3307, 0])
            } else {
                h.dialogue("You haven't learnt how to cast this spell yet")
            }
        }
        Watchtower => {
            if !h.has_requirement("Watchtower", true)? {
                return Ok(());
            }
            requires(h, 58, &[(EARTH, 2), (LAW, 2)])?;
            send_teleport(h, 68.0, [2549, 3112, 0])
        }
        Trollheim => {
            if !h.has_requirement("Eadgar's Ruse", true)? {
                return Ok(());
            }
            requires(h, 61, &[(FIRE, 2), (LAW, 2)])?;
            send_teleport(h, 68.0, [2891, 3678, 0])
        }
        ApeAtoll => {
            if !h.has_requirement("Monkey Madness", true)? {
                return Ok(());
            }
            requires(h, 64, &[(FIRE, 2), (WATER, 2), (LAW, 2), (BANANA, 1)])?;
            send_teleport(h, 74.0, [2795, 2798, 1])
        }
        House => {
            requires(h, 40, &[(LAW, 1), (AIR, 1), (EARTH, 1)])?;
            house_teleport(h)
        }
        MtaAlchemy(high) => crate::world::mta::listeners::alchemy(h, item(), high),
        LowAlchemy | HighAlchemy => {
            let Some(item) = item() else {
                return Ok(());
            };
            let high = listener == HighAlchemy;
            if high {
                requires(h, 55, &[(FIRE, 5), (NATURE, 1)])?;
            } else {
                requires(h, 21, &[(FIRE, 3), (NATURE, 1)])?;
            }
            alchemize(h, item, high).map(|_| ())
        }
        Superheat => {
            let Some(item) = item() else {
                return Ok(());
            };
            requires(h, 43, &[(FIRE, 4), (NATURE, 1)])?;
            superheat(h, item)
        }
        BonesToBananas => {
            requires(h, 15, &[(EARTH, 2), (WATER, 2), (NATURE, 1)])?;
            bone_convert(h, true)
        }
        BonesToPeaches => {
            requires(h, 60, &[(EARTH, 4), (WATER, 4), (NATURE, 2)])?;
            bone_convert(h, false)
        }
        ChargeOrb => charge_orb(h, node),
        Lunar(found) => super::lunar::invoke(h, found, node),
    }
}

/// `DiaryType.SEERS_VILLAGE`, `EquipmentSlot.HEAD`, `Items.SEERS_HEADBAND_14631`.
const SEERS_VILLAGE: &str = "SEERS_VILLAGE";
const HEAD: i32 = 0;
const WEAPON: i32 = 3;
const SEERS_HEADBAND: i32 = 14631;
/// `PlagueCityListeners.ARDOUGNE_TELE_ATTRIBUTE`.
pub const ARDOUGNE_TELE_ATTRIBUTE: &str = "/save:Ardougne:teleport";

/// `HomeTeleportHelper`'s `HOME_ANIMATIONS` and `HOME_GRAPHICS`.
pub const HOME_ANIMATIONS: [i32; 18] = [
    1722, 1723, 1724, 1725, 2798, 2799, 2800, 3195, 4643, 4645, 4646, 4847, 4848, 4849, 4850, 4851,
    4852, 65535,
];
pub const HOME_GRAPHICS: [i32; 18] = [
    775, 800, 801, 802, 803, 804, 1703, 1704, 1705, 1706, 1707, 1708, 1709, 1710, 1711, 1712, 1713,
    65535,
];
/// `HomeTeleportHelper.getAudio(count)`.
fn home_audio(count: i32) -> i32 {
    match count {
        0 => 193,
        4 => 194,
        11 => 195,
        _ => -1,
    }
}

/// `homeTeleport(player, dest)`.
pub fn home_teleport<H: Host>(h: &mut H, dest: [i32; 3]) -> Result<()> {
    h.reset_walk()?;
    h.clear_pulses()?;
    if h.has_timer("teleblock")? {
        return h.api_message("A magical force prevents you from teleporting.");
    }
    if h.teleport_locked()? || h.restricted("TELEPORT")? {
        return h.api_message("A magical force has stopped you from teleporting.");
    }
    h.queue_script(0, Strength::Weak, false, Script::HomeTeleport(dest))
}

/// A queued script's lambda at a stage: its answer is the script's
/// (`true` ends it).
pub fn script<H: super::lunar::Host>(h: &mut H, script: &mut Script, stage: i32) -> Result<bool> {
    match script {
        Script::HomeTeleport(dest) => {
            if stage == 18 {
                h.set_teleport_location(*dest)?;
                h.dispatch(Event::Teleport(*dest))?;
                return h.stop_executing();
            }
            let here = h.location()?.ok_or(Error::Null)?;
            h.global_audio(here, home_audio(stage), 0, 1, 8)?;
            let index = usize::try_from(stage).map_err(|_| Error::Index)?;
            h.send_graphic(*HOME_GRAPHICS.get(index).ok_or(Error::Index)?)?;
            h.send_animation(*HOME_ANIMATIONS.get(index).ok_or(Error::Index)?)?;
            h.delay_script(1)
        }
        Script::ChargeOrb {
            orb,
            node,
            amount,
            crafted,
        } => {
            let spell = &CHARGE_ORBS[*orb];
            if h.level(MAGIC)? < spell.level {
                h.api_message(&format!(
                    "You need a magic level of {} to cast this spell.",
                    spell.level
                ))?;
                return h.stop_executing();
            }
            if let Some((id, _)) = has_runes(h, &spell.runes)? {
                let name = rune_name(h, id)?;
                h.api_message(&format!(
                    "You don't have enough {name}s to cast this spell."
                ))?;
                return h.stop_executing();
            }
            visualize_spell(h, CHARGE_ORB_ANIM, spell.graphics, spell.sound)?;
            remove_runes(h)?;
            if !h.add_item(spell.orb, 1)? {
                return h.stop_executing();
            }
            add_xp(h, spell.experience)?;
            set_delay(h, 3)?;
            *crafted = crafted.wrapping_add(1);
            if *crafted == 5 && spell.orb == WATER_ORB {
                h.dispatch(Event::ResourceProduced(spell.orb, *crafted, *node))?;
            }
            if *amount == *crafted {
                return h.stop_executing();
            }
            h.set_script_state(0)?;
            h.delay_script(6)
        }
        Script::Dream {
            next_heal,
            next_reset,
            waiting,
        } => super::lunar::dream_script(h, next_heal, next_reset, waiting, stage),
    }
}

const CHARGE_ORB_ANIM: Animation = anim(726);
const WATER_ORB: i32 = 571;

/// `attemptHouseTeleport(player)`.
fn house_teleport<H: Host>(h: &mut H) -> Result<()> {
    if h.is_tele_blocked()? {
        h.remove_attribute(SPELL_RUNES)?;
        return h.message("A magical force prevents you from teleporting.");
    }
    if h.house_exit()?.is_none() {
        return h.message("You do not have a house you can teleport to.");
    }
    h.house_pre_enter(false)?;
    let at = h.house_enter_location()?.ok_or(Error::Null)?;
    h.teleport(at)?;
    h.house_post_enter(false)?;
    remove_runes(h)?;
    add_xp(h, 30.0)?;
    set_delay(h, 5)
}

/// The alchemy animations and graphics.
const LOW_ALCH_ANIM: Animation = anim(9623);
const LOW_ALCH_STAFF_ANIM: Animation = anim(9625);
const HIGH_ALCH_ANIM: Animation = anim(9631);
const HIGH_ALCH_STAFF_ANIM: Animation = anim(9633);
const LOW_ALCH_GFX: Graphics = gfx(763, 0);
const HIGH_ALCH_GFX: Graphics = gfx(1691, 0);
const LOW_ALCH_STAFF_GFX: Graphics = gfx(1692, 0);
const HIGH_ALCH_STAFF_GFX: Graphics = gfx(1693, 0);
/// `Sounds.HIGH_ALCHEMY_97`, `LOW_ALCHEMY_98`, `SUPERHEAT_ALL_190`,
/// `BONES_TO_BANANAS_ALL_114`.
const HIGH_ALCHEMY_SOUND: i32 = 97;
const LOW_ALCHEMY_SOUND: i32 = 98;
const SUPERHEAT_SOUND: i32 = 190;
const BONES_SOUND: i32 = 114;

/// `ModernListeners.alchemize(player, item, high)` (not from the
/// explorer's ring).
pub fn alchemize<H: Host>(h: &mut H, item: ItemNode, high: bool) -> Result<bool> {
    if h.item_name(item.id).as_deref() == Some("Coins") {
        h.message("You can't alchemize something that's already gold!")?;
        return Ok(false);
    }
    if !h.tradeable(item.id)? && !h.alchemizable(item.id)? {
        h.message("You can't cast this spell on something like that.")?;
        return Ok(false);
    }
    if h.in_zone("Alchemists' Playground")? {
        h.message("You can only alch items from the cupboards!")?;
        return Ok(false);
    }
    let coins = h.alchemy_value(item.id, high)?;
    if item.amount > 1 && coins > 0 && !h.has_space_for(COINS, coins)? {
        h.message("Not enough space in your inventory!")?;
        return Ok(false);
    }
    if !h.current_pulse_is_movement()? {
        h.clear_pulses()?;
    }
    let weapon = h.equipment(WEAPON)?;
    if weapon.is_some_and(|w| MagicStaff::FireRune.staves().contains(&w)) {
        if high {
            h.visualize(HIGH_ALCH_STAFF_ANIM, HIGH_ALCH_STAFF_GFX)?;
        } else {
            h.visualize(LOW_ALCH_STAFF_ANIM, LOW_ALCH_STAFF_GFX)?;
        }
    } else if high {
        h.visualize(HIGH_ALCH_ANIM, HIGH_ALCH_GFX)?;
    } else {
        h.visualize(LOW_ALCH_ANIM, LOW_ALCH_GFX)?;
    }
    h.play_audio(
        if high {
            HIGH_ALCHEMY_SOUND
        } else {
            LOW_ALCHEMY_SOUND
        },
        0,
        1,
        8,
    )?;
    h.dispatch(Event::ItemAlchemization(item.id, high))?;
    if h.inventory_remove(&[(item.id, 1)])? && coins > 0 {
        h.inventory_add(COINS, coins)?;
    }
    remove_runes(h)?;
    add_xp(h, if high { 65.0 } else { 31.0 })?;
    h.viewed_tab(MAGIC_TAB)?;
    set_delay(h, 5)?;
    Ok(true)
}

/// `Items.ELEMENTAL_ORE_2892`.
const ELEMENTAL_ORE: i32 = 2892;

/// `ModernListeners.superheat(player, item)`.
fn superheat<H: Host>(h: &mut H, item: ItemNode) -> Result<()> {
    let name = h.item_name(item.id).ok_or(Error::Null)?;
    if !name.contains("ore") && !name.eq_ignore_ascii_case("coal") {
        return h.message("You can only cast this spell on ore.");
    }
    if item.id == ELEMENTAL_ORE {
        return h.api_message("Even this spell is not hot enough to heat this item.");
    }
    // returnBar: the bars from the highest down; every bar's ores are
    // checked (all, stopping at the first missing one) whether or not the
    // ore cast on is one of them.
    let bars = &crate::world::smelting::BARS;
    let mut found = None;
    for index in (0..bars.len()).rev() {
        let bar = &bars[index];
        let input = bar.ores.iter().any(|(id, _)| *id == item.id);
        let mut all = true;
        for &(ore, amount) in bar.ores {
            if !h.in_inventory(ore, amount)? {
                all = false;
                break;
            }
        }
        if input && all {
            found = Some(index);
            break;
        }
    }
    let Some(bar) = found else {
        return h.packet_message("You do not have the required ores to make this bar.");
    };
    let level = bars[bar].level;
    if h.level(SMITHING)? < level {
        return h.message(&format!(
            "You need a smithing level of {level} to superheat that ore."
        ));
    }
    h.lock(3)?;
    remove_runes(h)?;
    add_xp(h, 53.0)?;
    h.play_audio(SUPERHEAT_SOUND, 0, 1, 8)?;
    h.viewed_tab(MAGIC_TAB)?;
    h.run_smelting(item, bar, 1, true)?;
    set_delay(h, 3)
}

/// `GraveyardZone.BoneType`'s items, in declaration order.
const MTA_BONES: [i32; 4] = [6904, 6905, 6906, 6907];

/// `ModernListeners.boneConvert(player, bananas)`.
fn bone_convert<H: Host>(h: &mut H, bananas: bool) -> Result<()> {
    let in_mta = h.in_zone("Creature Graveyard")?;
    if in_mta && attr_bool(h, "tablet-spell", false)? {
        return h.message("You can not use this tablet in the Mage Training Arena.");
    }
    if !bananas && !h.bones_to_peaches()? && !attr_bool(h, "tablet-spell", false)? {
        return h.message("You can only learn this spell from the Mage Training Arena.");
    }
    let bones: Vec<i32> = if in_mta {
        MTA_BONES.to_vec()
    } else {
        crate::world::bone_burying::BONES
            .iter()
            .map(|b| b.0)
            .collect()
    };
    let fruit = if bananas { BANANA } else { PEACH };
    for item in h.inventory_slots()?.into_iter().flatten() {
        if !bones.contains(&item.id) {
            continue;
        }
        let held = h.inventory_amount(item.id)?;
        if in_mta {
            let ordinal = MTA_BONES
                .iter()
                .position(|b| *b == item.id)
                .ok_or(Error::Null)? as i32;
            let amount = held.wrapping_mul(ordinal + 1);
            if amount > 0 {
                h.inventory_remove(&[(item.id, held)])?;
                h.inventory_add(fruit, amount)?;
            }
        } else {
            h.inventory_remove(&[(item.id, held)])?;
            h.inventory_add(fruit, held)?;
        }
    }
    visualize_spell(h, BONE_CONVERT_ANIM, BONE_CONVERT_GFX, -1)?;
    h.play_audio(BONES_SOUND, 0, 1, 8)?;
    remove_runes(h)?;
    add_xp(h, if bananas { 25.0 } else { 65.0 })?;
    set_delay(h, 3)
}

const BONE_CONVERT_ANIM: Animation = anim(722);
const BONE_CONVERT_GFX: Graphics = gfx(141, 96);

/// `SpellListener.visualizeSpell(player, anim, gfx, soundID)` with the
/// default delay 0 and global sound.
fn visualize_spell<H: Host>(h: &mut H, a: Animation, g: Graphics, sound: i32) -> Result<()> {
    if attr_bool(h, "tablet-spell", false)? {
        return Ok(());
    }
    h.visualize(a, g)?;
    if sound != -1 {
        let here = h.location()?.ok_or(Error::Null)?;
        h.global_audio(here, sound, 0, 1, 8)?;
    }
    Ok(())
}

/// `ModernListeners.chargeOrb(player, node)`. `face(player, node)` does
/// nothing for scenery (neither a location nor an entity), so no call is
/// made for it.
fn charge_orb<H: Host>(h: &mut H, node: &Target<H::Node>) -> Result<()> {
    let node_id = match node {
        Target::None => return Ok(()),
        other => other.id(),
    };
    let Some(orb) = CHARGE_ORBS.iter().position(|o| o.obelisk == node_id) else {
        return Ok(());
    };
    let spell = &CHARGE_ORBS[orb];
    requires(h, spell.level, &spell.runes)?;
    h.remove_attribute(SPELL_RUNES)?;
    h.skill_dialogue(SkillDialogue { orb, node: node_id })
}

/// The charge-orb dialogue's `calculateMaxAmount`.
pub fn skill_max_amount<H: Host>(h: &mut H, _: &SkillDialogue) -> Result<i32> {
    h.amount_in_inventory(UNPOWERED_ORB)
}

/// The charge-orb dialogue's `create { _, amount -> ... }`: queues the
/// casting script (`queueScript(player, 0)`, weak).
pub fn skill_create<H: Host>(h: &mut H, dialogue: &SkillDialogue, amount: i32) -> Result<()> {
    h.queue_script(
        0,
        Strength::Weak,
        false,
        Script::ChargeOrb {
            orb: dialogue.orb,
            node: dialogue.node,
            amount,
            crafted: 0,
        },
    )
}

// ------------------------------------------------------------------ helpers

/// `getAttribute(key, default)` of an `Int`.
pub fn attr_int<H: Host>(h: &mut H, key: &str, default: i32) -> Result<i32> {
    match h.attribute(key)? {
        None => Ok(default),
        Some(Attr::Int(v)) => Ok(v),
        Some(_) => Err(Error::Cast),
    }
}
/// `getAttribute(key, default)` of a `Boolean`.
pub fn attr_bool<H: Host>(h: &mut H, key: &str, default: bool) -> Result<bool> {
    match h.attribute(key)? {
        None => Ok(default),
        Some(Attr::Bool(v)) => Ok(v),
        Some(_) => Err(Error::Cast),
    }
}

/// `SpellUtils.hasRunes(player, runes)`: the missing rune, or `None` after
/// storing the removal list in `spell:runes`.
pub fn has_runes<H: Host>(h: &mut H, runes: &[(i32, i32)]) -> Result<Option<(i32, i32)>> {
    struct Via<'a, H>(&'a mut H);
    impl<H: Host> RuneServices for Via<'_, H> {
        type Error = Error;
        fn weapon(&mut self) -> Result<Option<i32>> {
            self.0.equipment(3)
        }
        fn inventory_amount(&mut self, id: i32) -> Result<i32> {
            self.0.inventory_amount(id)
        }
    }
    match rune_cost(&mut Via(h), runes)? {
        Err(missing) => Ok(Some(missing)),
        Ok(remove) => {
            h.set_attribute(SPELL_RUNES, Attr::Items(remove))?;
            Ok(None)
        }
    }
}

/// The name `requires` prints for a missing rune, lowered (`Locale.ROOT`).
fn rune_name<H: Host>(h: &mut H, id: i32) -> Result<String> {
    let name = h.item_name(id).ok_or(Error::Null)?;
    Ok(rs09_game_core::java_lower::lowercase_root(&name))
}

/// `SpellListener.requires(player, magicLevel, runes)`: `Err(IllegalState)`
/// where the original throws.
pub fn requires<H: Host>(h: &mut H, level: i32, runes: &[(i32, i32)]) -> Result<()> {
    let delay = attr_int(h, "magic-delay", 0)?;
    if delay > h.ticks()? {
        return Err(Error::IllegalState);
    }
    if attr_bool(h, "tablet-spell", false)? {
        return Ok(());
    }
    if h.level(MAGIC)? < level {
        h.message(&format!(
            "You need a magic level of {level} to cast this spell."
        ))?;
        return Err(Error::IllegalState);
    }
    if let Some((id, _)) = has_runes(h, runes)? {
        let name = rune_name(h, id)?;
        h.message(&format!(
            "You don't have enough {name}s to cast this spell."
        ))?;
        return Err(Error::IllegalState);
    }
    // No listener here passes special equipment.
    Ok(())
}

/// `SpellListener.removeRunes(player)`.
pub fn remove_runes<H: Host>(h: &mut H) -> Result<()> {
    let runes = match h.attribute(SPELL_RUNES)? {
        None => Vec::new(),
        Some(Attr::Items(items)) => items,
        Some(_) => return Err(Error::Cast),
    };
    h.inventory_remove(&runes)?;
    h.remove_attribute(SPELL_RUNES)?;
    h.remove_attribute("tablet-spell")
}

/// `SpellListener.addXP(player, amount)`.
pub fn add_xp<H: Host>(h: &mut H, amount: f64) -> Result<()> {
    if attr_bool(h, "tablet-spell", false)? {
        return Ok(());
    }
    h.add_experience(MAGIC, amount)
}

/// `SpellListener.setDelay(player, delay)`: the tick plus the delay
/// (`setDelay(player, isTeleport)` is 5 for a teleport, otherwise 3).
pub fn set_delay<H: Host>(h: &mut H, delay: i32) -> Result<()> {
    let ticks = h.ticks()?;
    h.set_attribute("magic-delay", Attr::Int(ticks.wrapping_add(delay)))
}

/// `ModernListeners.sendTeleport(player, xp, location)`.
fn send_teleport<H: Host>(h: &mut H, experience: f64, location: [i32; 3]) -> Result<()> {
    if h.is_tele_blocked()? {
        h.remove_attribute(SPELL_RUNES)?;
        h.message("A magical force prevents you from teleporting.")?;
        return Ok(());
    }
    if h.teleport(location)? {
        h.dispatch(Event::Teleport(location))?;
        remove_runes(h)?;
        add_xp(h, experience)?;
        set_delay(h, 5)?;
    }
    Ok(())
}
