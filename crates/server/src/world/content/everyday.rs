//! The types of the everyday shared content services ([`Services`]'s
//! container, chat, animation, attribute, varp, interface, message, skill and
//! shop members) and two conveniences over them.
//!
//! A port that gives or takes items, makes an NPC talk overhead, plays an
//! animation, sets a varp or an attribute, opens an interface, sends a
//! message, rewards experience or opens a shop calls those members and needs
//! no `Host` of its own. The ContentAPI functions (`api_*`) are not written
//! here: the live world runs the ported bodies of world/content_api (checked
//! by content-api-oracle) through its binding (world/live/ported/content_api.rs).
//! docs/content-porting.md ("Shared services") lists them.
use super::Services;
use crate::world::dialogue::{self as d, NodeHandle, Result};

pub use crate::world::content_api::{Gfx, Priority};

/// Which of a player's containers a call is on: `getInventory()`,
/// `getBank()` (the active bank, as the original's getter picks it),
/// `getBankPrimary()`, `getBankSecondary()` or `getEquipment()`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Container {
    Inventory,
    Bank,
    BankPrimary,
    BankSecondary,
    Equipment,
}
impl Container {
    /// The recorded name of the container (the kit stand-in's `kind`).
    pub fn name(self) -> &'static str {
        match self {
            Self::Inventory => "inventory",
            Self::Bank => "bank",
            Self::BankPrimary => "bankPrimary",
            Self::BankSecondary => "bankSecondary",
            Self::Equipment => "equipment",
        }
    }
}

/// ContentAPI's `Container` argument (core/api/Container.kt). `BoB`, a
/// beast of burden's container, is not offered: familiars' containers are
/// not joined to content.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ApiContainer {
    Inventory,
    Bank,
    Equipment,
}
impl ApiContainer {
    /// The `Container` constant's name, as recorded.
    pub fn name(self) -> &'static str {
        match self {
            Self::Inventory => "INVENTORY",
            Self::Bank => "BANK",
            Self::Equipment => "EQUIPMENT",
        }
    }
}

/// An `Entity` content calls on: the player of the conversation or an NPC.
pub enum Actor<'a, N> {
    Player(&'a NodeHandle),
    Npc(&'a N),
}
impl<N> Clone for Actor<'_, N> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<N> Copy for Actor<'_, N> {}

/// A new `Animation`: `Animation(id)` and `Animation.create(id)` are
/// `Priority.MID`; `Animation(id, priority)` sets it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Anim {
    pub id: i32,
    pub priority: Priority,
}
impl Anim {
    /// `Animation(id)`.
    pub fn new(id: i32) -> Self {
        Self::with(id, Priority::Mid)
    }
    /// `Animation(id, priority)`.
    pub fn with(id: i32, priority: Priority) -> Self {
        Self { id, priority }
    }
}

/// A value content stores in a player's attributes (`setAttribute(key,
/// value)` with an Int, Long, Boolean or String) and reads back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Attr {
    Int(i32),
    Long(i64),
    Bool(bool),
    Text(String),
}

/// An `item` argument of ContentAPI's `removeItem`: an `Item` or an item id
/// (`Item(id)`, amount 1).
pub enum ItemArg<'a, I> {
    Item(&'a I),
    Id(i32),
}

/// `getAttribute(entity, attribute, default)` read as an Int (`Cast` for a
/// stored value of another type: the original's unchecked cast fails at its
/// use).
pub fn get_attribute_int<H: Services>(
    host: &mut H,
    player: &NodeHandle,
    key: &str,
    default: i32,
) -> Result<i32> {
    match host.api_get_attribute(player, key, Some(Attr::Int(default)))? {
        Some(Attr::Int(v)) => Ok(v),
        _ => Err(d::Error::Cast),
    }
}

/// `getAttribute(entity, attribute, default)` read as a Boolean.
pub fn get_attribute_bool<H: Services>(
    host: &mut H,
    player: &NodeHandle,
    key: &str,
    default: bool,
) -> Result<bool> {
    match host.api_get_attribute(player, key, Some(Attr::Bool(default)))? {
        Some(Attr::Bool(v)) => Ok(v),
        _ => Err(d::Error::Cast),
    }
}

/// `RandomFunction.roll(chance)`: true for a chance of 1 or less, otherwise
/// whether `random(chance)` drew 1.
pub fn roll<H: Services>(host: &mut H, chance: i32) -> Result<bool> {
    if chance <= 1 {
        return Ok(true);
    }
    Ok(super::random_below(host, chance)? == 1)
}
