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
//! - [`plugin`]: `RunecraftingPlugin` (its registrations and `handle`).
pub mod data;
pub mod essence;
pub mod plugin;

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
    /// `player.getPulseManager().run(new RuneCraftPulse(player, null,
    /// altar, false, null))`.
    fn run_craft_pulse(&mut self, altar: &'static Altar) -> Result<()>;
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
}
impl<N: Clone> WorldPulse<N> {
    /// The pulse's delay.
    pub fn delay(&self) -> i32 {
        match self {
            Self::Teleport { .. } | Self::Home { .. } => 1,
            Self::Squeeze { .. } => 4,
        }
    }
    /// Whether the pulse names the player as a node it checks.
    pub fn checks_player(&self) -> bool {
        matches!(self, Self::Squeeze { .. })
    }
    /// The anonymous class's name.
    pub fn class(&self) -> &'static str {
        match self {
            Self::Teleport { .. } => "content.global.travel.EssenceTeleport$teleport$1",
            Self::Home { .. } => "content.global.travel.EssenceTeleport$home$1",
            Self::Squeeze { .. } => "content.global.skill.runecrafting.RunecraftingPlugin$1",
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
        }
    }
}
