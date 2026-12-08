//! Runecrafting (`content.global.skill.runecrafting`) and the essence mine
//! teleport (`content.global.travel.EssenceTeleport`).
//!
//! Differential corpus: `fixtures/runecrafting` (oracle/runecrafting),
//! replayed by `tests/runecrafting.rs` over these functions with the
//! oracle's declared state. Every outside call is a [`Host`] method; the
//! live world answers them in `world::live::items::runecrafting`.
//!
//! - [`data`]: `Rune`, `Altar`, `Talisman`, `Tiara`, `Staff`,
//!   `MysteriousRuins` (RunecraftingData.kt, Rune.java), their lookups and
//!   `Talisman.locate`;
//! - [`essence`]: `EssenceTeleport.teleport` and `home` with their pulses
//!   and `EssenceTeleport.Wizard`;
//! - [`plugin`]: `RunecraftingPlugin` (its registrations and `handle`);
//! - [`craft`]: `RuneCraftPulse`, `CombinationRune.forAltar` and
//!   `CombinationRunePlugin`;
//! - [`ruins`]: the `MysteriousRuinListener` port;
//! - [`enchant`]: the `TalismanEnchantingListener` port;
//! - [`pouch`]: `RunePouchPlugin` and `PouchManager`;
//! - [`abyss`]: `AbyssPlugin`, `AbyssLoc` and `AbyssalNPC`'s pouch drop.
pub mod abyss;
pub mod craft;
pub mod data;
pub mod enchant;
pub mod essence;
pub mod plugin;
pub mod pouch;
pub mod ruins;

pub use data::*;

pub const PLUGIN_CLASS: &str = "content.global.skill.runecrafting.RunecraftingPlugin";
pub const ESSENCE_CLASS: &str = "content.global.travel.EssenceTeleport";

#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    /// A NullPointerException.
    Null,
    /// A ClassCastException.
    Cast,
    /// An IndexOutOfBoundsException.
    Index,
    /// A failure of the binding, not of the original.
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

/// A location as `[x, y, z]`.
pub type Loc = [i32; 3];

/// What kind of node a handler receives.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Scenery,
    Npc,
    Item,
}

/// The node an option handler receives: its kind, id and location.
#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    pub kind: Kind,
    pub id: i32,
    /// `node.getLocation()`; an item in the inventory has none.
    pub location: Option<Loc>,
}

/// `Quests.RUNE_MYSTERIES.questName` and the others the content names.
pub const RUNE_MYSTERIES: &str = "Rune Mysteries";
pub const LUNAR_DIPLOMACY: &str = "Lunar Diplomacy";
pub const MOURNINGS_END_PART_II: &str = "Mourning's End Part II";
pub const LEGACY_OF_SEERGAZE: &str = "Legacy of Seergaze";
pub const LOST_CITY: &str = "Lost City";

/// Every call the ported classes make outside themselves, for one player
/// (the player of the option, the dialogue or the pulse).
pub trait Host {
    /// An NPC node.
    type Npc: Clone;

    /// `player.sendMessage(text)` / ContentAPI `sendMessage`.
    fn message(&mut self, text: &str) -> Result<()>;
    /// `player.getQuestRepository().isComplete(quest)`.
    fn quest_repository_complete(&mut self, quest: &str) -> Result<bool>;
    /// `player.getDetails().getRights() == Rights.ADMINISTRATOR`.
    fn is_administrator(&mut self) -> Result<bool>;
    /// ContentAPI `hasRequirement(player, quest)`.
    fn has_requirement(&mut self, quest: &str) -> Result<bool>;
    /// `player.getLocation()`.
    fn player_location(&mut self) -> Result<Loc>;
    /// `lock(player, ticks)` / `player.lock(ticks)`.
    fn lock(&mut self, ticks: i32) -> Result<()>;
    /// `unlock(player)`.
    fn unlock(&mut self) -> Result<()>;
    /// `player.getProperties().setTeleportLocation(to)`, also ContentAPI
    /// `teleport(player, to)` (INSTANT) and `player.teleport(to)`.
    fn teleport(&mut self, to: Loc) -> Result<()>;
    /// `player.graphics(new Graphics(id, height))`.
    fn player_graphics(&mut self, id: i32, height: i32) -> Result<()>;
    /// ContentAPI `getVarp(player, id)`.
    fn varp(&mut self, id: i32) -> Result<i32>;
    /// `player.inventory.contains(id, amount)`.
    fn inventory_contains(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `player.inventory.getSlot(new Item(id))`.
    fn inventory_slot(&mut self, id: i32) -> Result<i32>;
    /// `player.inventory[slot]`: the item's id, `None` for no item.
    fn inventory_item(&mut self, slot: i32) -> Result<Option<i32>>;
    /// `item.getCharge()` of the item `inventory_item(slot)` answered.
    fn item_charge(&mut self, slot: i32) -> Result<i32>;
    /// `item.setCharge(charge)` of that item.
    fn set_item_charge(&mut self, slot: i32, charge: i32) -> Result<()>;
    /// `player.inventory.remove(new Item(id, amount))`.
    fn inventory_remove(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `player.inventory.add(new Item(id, amount))`.
    fn inventory_add(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `savedData.globalData.resetAbyss()`.
    fn reset_abyss(&mut self) -> Result<()>;
    /// `savedData.globalData.hasAbyssCharge(index)`.
    fn has_abyss_charge(&mut self, index: i32) -> Result<bool>;
    /// `savedData.globalData.setAbyssCharge(index)`.
    fn set_abyss_charge(&mut self, index: i32) -> Result<()>;
    /// `savedData.globalData.essenceTeleporter`.
    fn essence_teleporter(&mut self) -> Result<i32>;
    /// `savedData.globalData.essenceTeleporter = id`.
    fn set_essence_teleporter(&mut self, id: i32) -> Result<()>;
    /// `RandomFunction.random(bound)` (`RANDOM.nextInt`, 0 without a draw
    /// for a bound below 1).
    fn random(&mut self, bound: i32) -> Result<i32>;
    /// `player.dispatch(new TeleportEvent(TELE_OTHER, TeleportMethod.NPC,
    /// npc, to))`.
    fn dispatch_teleport(&mut self, npc: &Self::Npc, to: Loc) -> Result<()>;
    /// `playGlobalAudio(at, id, delay, loops)` (the default radius).
    fn global_audio(&mut self, at: Loc, id: i32, delay: i32, loops: i32) -> Result<()>;
    /// `Projectile.create(npc, player, id).send()`.
    fn projectile_to_player(&mut self, npc: &Self::Npc, id: i32) -> Result<()>;
    /// `Projectile.create(from, to, id, startHeight, endHeight, delay,
    /// speed, angle, distance).send()`.
    fn projectile_between(&mut self, from: Loc, to: Loc, id: i32, numbers: [i32; 6]) -> Result<()>;
    /// `GameWorld.getPulser().submit(pulse)`.
    fn submit(&mut self, pulse: WorldPulse<Self::Npc>) -> Result<()>;

    /// `npc.getId()`.
    fn npc_id(&mut self, npc: &Self::Npc) -> Result<i32>;
    /// `npc.animate(new Animation(id))`.
    fn npc_animate(&mut self, npc: &Self::Npc, id: i32) -> Result<()>;
    /// `npc.faceTemporary(player, ticks)`.
    fn npc_face_player(&mut self, npc: &Self::Npc, ticks: i32) -> Result<()>;
    /// `npc.graphics(new Graphics(id, height))`.
    fn npc_graphics(&mut self, npc: &Self::Npc, id: i32, height: i32) -> Result<()>;
    /// `npc.sendChat(text)`.
    fn npc_chat(&mut self, npc: &Self::Npc, text: &str) -> Result<()>;

    /// `player.getInterfaceManager().openOverlay(new Component(id))`.
    fn open_overlay(&mut self, id: i32) -> Result<()>;
    /// `player.getInterfaceManager().close()`.
    fn close_interfaces(&mut self) -> Result<()>;
    /// `player.getInterfaceManager().closeOverlay()`.
    fn close_overlay(&mut self) -> Result<()>;
    /// `PacketRepository.send(MinimapState.class, new
    /// MinimapStateContext(player, state))`.
    fn minimap_state(&mut self, state: i32) -> Result<()>;
    /// `ClimbActionHandler.climb(player, null, to)`.
    fn climb(&mut self, to: Loc) -> Result<()>;
    /// `player.getPulseManager().run(pulse)` of a `RuneCraftPulse`: the
    /// manager starts it (`pulse.start(h)`) and keeps it while it runs.
    fn run_rune_craft(&mut self, pulse: craft::RuneCraftPulse) -> Result<()>;

    /// ContentAPI `getDynLevel(player, skill)`.
    fn dyn_level(&mut self, skill: i32) -> Result<i32>;
    /// ContentAPI `amountInInventory(player, id)`.
    fn amount_in_inventory(&mut self, id: i32) -> Result<i32>;
    /// `player.getInventory().getAmount(id)`.
    fn inventory_amount(&mut self, id: i32) -> Result<i32>;
    /// `item.getName()` (the definition's name).
    fn item_name(&mut self, id: i32) -> Result<String>;
    /// `player.getAttribute(key, default)` of an int attribute.
    fn attribute_int(&mut self, key: &str, default: i32) -> Result<i32>;
    /// `GameWorld.getTicks()`.
    fn world_ticks(&mut self) -> Result<i32>;
    /// `player.animate(new Animation(id, priority))`.
    fn player_animate(&mut self, id: i32, priority: &str) -> Result<()>;
    /// ContentAPI `animate(player, id, forced)`.
    fn animate_api(&mut self, id: i32, forced: bool) -> Result<()>;
    /// ContentAPI `playAudio(player, id)`.
    fn play_audio(&mut self, id: i32) -> Result<()>;
    /// ContentAPI `removeItem(player, new Item(id, amount), INVENTORY)`.
    fn remove_item(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// ContentAPI `addItemOrDrop(player, id, amount)`.
    fn add_item_or_drop(&mut self, id: i32, amount: i32) -> Result<()>;
    /// `player.incrementAttribute(key, amount)`.
    fn increment_attribute(&mut self, key: &str, amount: i32) -> Result<()>;
    /// `RandomFunction.RANDOM.nextDouble()`.
    fn next_double(&mut self) -> Result<f64>;
    /// `Math.random()`.
    fn math_random(&mut self) -> Result<f64>;
    /// ContentAPI `rewardXP(player, skill, xp)`.
    fn reward_xp(&mut self, skill: i32, xp: f64) -> Result<()>;
    /// ContentAPI `inEquipment(player, id, amount)`.
    fn in_equipment(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `FOGGlovesManager.updateCharges(player, charges)`.
    fn fog_charges(&mut self, charges: i32) -> Result<i32>;
    /// ContentAPI `getAttribute(player, ATTR_GOP_TEAM, Team.NONE) !=
    /// Team.NONE`.
    fn gop_team(&mut self) -> Result<bool>;
    /// `achievementDiaryManager.finishTask(player, type, level, task)`.
    fn finish_task(&mut self, diary: &str, level: i32, task: i32) -> Result<()>;
    /// `achievementDiaryManager.getDiary(type).isComplete(level)`.
    fn diary_complete(&mut self, diary: &str, level: i32) -> Result<bool>;
    /// `ServerConstants.RUNECRAFTING_FORMULA_REVISION`.
    fn formula_revision(&mut self) -> Result<i32>;
    /// `player.getEquipment().containsItem(new Item(id))`.
    fn equipment_contains(&mut self, id: i32) -> Result<bool>;
    /// `player.getEquipment().get(slot)`: the item's id.
    fn equipment_item(&mut self, slot: i32) -> Result<Option<i32>>;
    /// `getCharge()` of that item.
    fn equipment_charge(&mut self, slot: i32) -> Result<i32>;
    /// `setCharge(charge)` of that item.
    fn set_equipment_charge(&mut self, slot: i32, charge: i32) -> Result<()>;
    /// `player.getEquipment().remove(new Item(id), fire)`.
    fn equipment_remove(&mut self, id: i32, fire: bool) -> Result<bool>;

    /// ContentAPI `isQuestComplete(player, quest)`.
    fn quest_complete(&mut self, quest: &str) -> Result<bool>;
    /// `ItemDefinition.canEnterEntrana(player)`.
    fn can_enter_entrana(&mut self) -> Result<bool>;
    /// ContentAPI `getItemFromEquipment(player, slot)`: the item's id.
    fn item_from_equipment(&mut self, slot: &str) -> Result<Option<i32>>;
    /// ContentAPI `setVarp(player, index, value, save)`.
    fn set_varp(&mut self, index: i32, value: i32, save: bool) -> Result<()>;
    /// ContentAPI `setVarbit(player, id, value, save)`.
    fn set_varbit(&mut self, id: i32, value: i32, save: bool) -> Result<()>;
    /// ContentAPI `queueScript(player, delay, strength)` of a listener
    /// script.
    fn queue_script(&mut self, delay: i32, strength: &str, script: ruins::Script) -> Result<()>;
    /// ContentAPI `stopExecuting(player)`.
    fn stop_executing(&mut self) -> Result<bool>;
    /// `inInventory(player, id, amount)`.
    fn in_inventory(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `sendDialogue(player, message)`.
    fn send_dialogue(&mut self, message: &str) -> Result<()>;
    /// `sendDialogueOptions(player, title, options...)`.
    fn send_dialogue_options(&mut self, title: &str, options: &[&str]) -> Result<()>;
    /// `addDialogueAction(player, action)`: TalismanEnchantingListener's
    /// action for `altar` ([`enchant::dialogue_action`]).
    fn add_dialogue_action(&mut self, altar: &'static Altar) -> Result<()>;
    /// `visualize(player, Animation(anim, priority), Graphics(gfx, height))`.
    fn visualize(&mut self, anim: i32, priority: &str, gfx: i32, height: i32) -> Result<()>;
    /// `addItem(player, id, amount)` to the inventory.
    fn add_item(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `delayScript(player, ticks)`.
    fn delay_script(&mut self, ticks: i32) -> Result<bool>;
    /// `player.skills.getLevel(skill)`.
    fn skill_level(&mut self, skill: i32) -> Result<i32>;
    /// ContentAPI `freeSlots(player)`.
    fn free_slots(&mut self) -> Result<i32>;
    /// ContentAPI `replaceAllItems(player, itemId, replaceId)`.
    fn replace_all_items(&mut self, id: i32, replace: i32) -> Result<()>;
    /// `player.dialogueInterpreter.open(key, Item(item))`.
    fn open_dialogue(&mut self, key: i32, item: i32) -> Result<()>;
    // ---- AbyssPlugin, AbyssLoc and AbyssalNPC.
    /// Kotlin's `Random.nextDouble()` (`Random.Default`).
    fn kotlin_random_double(&mut self) -> Result<f64>;
    /// `RegionManager.isTeleportPermitted(location)`.
    fn teleport_permitted(&mut self, at: Loc) -> Result<bool>;
    /// `RegionManager.getObject(location) != null`.
    fn object_at(&mut self, at: Loc) -> Result<bool>;
    /// `npc.visualize(Animation(anim), Graphics(gfx))`.
    fn npc_visualize(&mut self, npc: &Self::Npc, anim: i32, gfx: i32) -> Result<()>;
    /// `npc.updateMasks.reset()`.
    fn npc_reset_masks(&mut self, npc: &Self::Npc) -> Result<()>;
    /// `player.skills.decrementPrayerPoints(amount)`.
    fn decrement_prayer_points(&mut self, amount: f64) -> Result<()>;
    /// `removeTimer<class>(player)`.
    fn remove_timer(&mut self, class: &str) -> Result<()>;
    /// `registerTimer(player, spawnTimer<Skulled>(interval))`.
    fn register_skulled(&mut self, interval: i32) -> Result<()>;
    /// `player.dialogueInterpreter.open(npc.id, npc, true)`.
    fn open_npc_dialogue(&mut self, npc: &Self::Npc) -> Result<()>;
    /// `getTool(player, pickaxe)?.animation`: its id and priority.
    fn tool_animation(&mut self, pickaxe: bool) -> Result<Option<(i32, &'static str)>>;
    /// `node.getName()` (a scenery's definition name).
    fn node_name(&mut self, node: &Node) -> Result<Option<String>>;
    /// `log(origin, type, message)`.
    fn log(&mut self, origin: &str, level: &str, message: &str) -> Result<()>;
    /// `getStatLevel(player, skill)`: the static level.
    fn stat_level(&mut self, skill: i32) -> Result<i32>;
    /// `player.hasItem(Item(id))`: inventory, bank or equipment.
    fn has_item(&mut self, id: i32) -> Result<bool>;
    /// `getAttribute(player, key, default)` of a Boolean.
    fn attribute_bool(&mut self, key: &str, default: bool) -> Result<bool>;
    /// `setAttribute(player, key, value)`.
    fn set_attribute_bool(&mut self, key: &str, value: bool) -> Result<()>;
    /// The NPC's `getDefinition().getDropTables().createDrop(Item(id), player, npc, npc.location)`.
    fn create_drop(&mut self, id: i32) -> Result<()>;
}

/// A pulse the ported classes submit to the world's pulser.
#[derive(Debug, Clone, PartialEq)]
pub enum WorldPulse<N> {
    /// `EssenceTeleport.teleport`'s `Pulse(1)`.
    Teleport { npc: N, counter: i32 },
    /// `EssenceTeleport.home`'s `Pulse(1)`, with the wizard's location.
    Home { to: Loc, counter: i32 },
    /// RunecraftingPlugin's squeeze-through `Pulse(4, player)`.
    Squeeze { to: Loc },
    /// AbyssPlugin's teleport `Pulse(2, player)`.
    Abyss { npc: N, to: abyss::AbyssLoc },
}
impl<N: Clone> WorldPulse<N> {
    /// The pulse's delay.
    pub fn delay(&self) -> i32 {
        match self {
            Self::Teleport { .. } | Self::Home { .. } => 1,
            Self::Squeeze { .. } => 4,
            Self::Abyss { .. } => 2,
        }
    }
    /// Whether the pulse names the player as a node it checks.
    pub fn checks_player(&self) -> bool {
        matches!(self, Self::Squeeze { .. } | Self::Abyss { .. })
    }
    /// The anonymous class's name.
    pub fn class(&self) -> &'static str {
        match self {
            Self::Teleport { .. } => "content.global.travel.EssenceTeleport$teleport$1",
            Self::Home { .. } => "content.global.travel.EssenceTeleport$home$1",
            Self::Squeeze { .. } => "content.global.skill.runecrafting.RunecraftingPlugin$1",
            Self::Abyss { .. } => abyss::PULSE_CLASS,
        }
    }
    /// `pulse()`: whether the pulse is done.
    pub fn pulse<H: Host<Npc = N> + ?Sized>(&mut self, h: &mut H) -> Result<bool> {
        match self {
            Self::Teleport { npc, counter } => {
                let at = *counter;
                *counter = counter.wrapping_add(1);
                essence::teleport_step(h, npc, at)
            }
            Self::Home { to, counter } => {
                let at = *counter;
                *counter = counter.wrapping_add(1);
                essence::home_step(h, *to, at)
            }
            Self::Squeeze { to } => plugin::squeeze_step(h, *to),
            Self::Abyss { npc, to } => abyss::teleport_step(h, npc, *to),
        }
    }
}
