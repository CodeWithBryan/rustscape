//! The skill-side item handlers that are not part of a skill's own library:
//! `content.global.skill.gather.PickaxeRepairPlugin` ([`pickaxe`]) and
//! `content.global.handlers.item.withitem.GraniteSplittingPlugin`
//! ([`granite`]).
//!
//! Differential corpus: `fixtures/skill-items` (oracle/skill-items),
//! replayed by `tests/skill_items.rs` over these functions with the
//! oracle's declared state. Every outside call is a [`Host`] method. The
//! live binding is `world/live/items/skill_items.rs` (docs/skill-items.md).

pub mod granite;
pub mod pickaxe;

/// A failure of a handler.
#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    /// A NullPointerException.
    Null,
    /// A ClassCastException.
    Cast,
    /// A failure of the binding, not of the original.
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

/// The calls the handlers make outside their own bodies, on the player
/// whose event is handled.
pub trait Host {
    /// `player.inventory.freeSlots()`.
    fn free_slots(&mut self) -> Result<i32>;
    /// `player.inventory.remove(Item(id, amount))`.
    fn remove(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `player.inventory.add(Item(id, amount))`.
    fn add(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `player.packetDispatch.sendMessage(text)`.
    fn message(&mut self, text: &str) -> Result<()>;
    /// `player.sendMessage(text)` (Kotlin content).
    fn send_message(&mut self, text: &str) -> Result<()>;
    /// ContentAPI `playAudio(player, id)`.
    fn play_audio(&mut self, id: i32) -> Result<()>;
}

/// `UseWithHandler.ITEM_TYPE`.
pub const ITEM_TYPE: i32 = 0;
