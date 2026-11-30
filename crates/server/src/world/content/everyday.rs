//! The everyday calls content makes, as shared services: the types the
//! [`Services`] members take and the ContentAPI functions content calls,
//! written over those members in the original's order.
//!
//! A port that gives or takes items, makes an NPC talk overhead, plays an
//! animation, sets a varp or an attribute, opens an interface or rewards
//! experience calls these and needs no `Host` of its own. Each [`Services`]
//! member is one original call on another class (`Container.add`,
//! `Entity.sendChat`, `Animator.animate`, ...); each function here is the
//! body of the ContentAPI.kt function of the same name (ContentAPI.kt is
//! compiled unchanged by the kit, so its body's calls are what a corpus
//! records). docs/content-porting.md ("Shared services") lists them.
use super::Services;
use crate::world::dialogue::{self as d, NodeHandle, Result, Text};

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

/// `Animator.Priority`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Priority {
    Low,
    Mid,
    High,
    VeryHigh,
}

/// A new `Animation`: `Animation(id)` and `Animation.create(id)` are
/// `delay` 0 and `Priority.MID`; `Animation(id, priority)`,
/// `Animation(id, delay)` and `Animation(id, delay, priority)` set them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Anim {
    pub id: i32,
    pub delay: i32,
    pub priority: Priority,
}
impl Anim {
    /// `Animation(id)`.
    pub fn new(id: i32) -> Self {
        Self::with(id, 0, Priority::Mid)
    }
    /// `Animation(id, delay, priority)`.
    pub fn with(id: i32, delay: i32, priority: Priority) -> Self {
        Self {
            id,
            delay,
            priority,
        }
    }
}

/// A new `Graphics`: `Graphics(id)`/`Graphics.create(id)` are height and
/// delay 0; `Graphics(id, height)` and `Graphics(id, height, delay)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Gfx {
    pub id: i32,
    pub height: i32,
    pub delay: i32,
}
impl Gfx {
    /// `Graphics(id)`.
    pub fn new(id: i32) -> Self {
        Self::with(id, 0, 0)
    }
    /// `Graphics(id, height, delay)`.
    pub fn with(id: i32, height: i32, delay: i32) -> Self {
        Self { id, height, delay }
    }
}

/// A value content stores in a player's attributes (`setAttribute(key,
/// value)` with an Int, Long, Boolean or String) and reads back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Attr {
    Int(i32),
    Long(i64),
    Bool(bool),
    Text(Text),
}

/// An `item` argument of ContentAPI's `removeItem`: an `Item` or an item id
/// (`Item(id)`, amount 1).
pub enum ItemArg<'a, I> {
    Item(&'a I),
    Id(i32),
}

// --- Items: ContentAPI.kt ---------------------------------------------------

/// `addItem(player, id, amount, container)`: `container.add(Item(id, amount))`.
pub fn add_item<H: Services>(
    host: &mut H,
    player: &NodeHandle,
    id: i32,
    amount: i32,
    container: ApiContainer,
) -> Result<bool> {
    let c = match container {
        ApiContainer::Inventory => Container::Inventory,
        ApiContainer::Bank => Container::Bank,
        ApiContainer::Equipment => Container::Equipment,
    };
    let item = host.new_item_amount(id, amount)?;
    host.container_add(player, c, &item)
}

/// `removeItem(player, item, container)`: an id becomes `Item(id)`; the bank
/// tries the active bank, then the secondary one.
pub fn remove_item<H: Services>(
    host: &mut H,
    player: &NodeHandle,
    item: ItemArg<'_, H::Item>,
    container: ApiContainer,
) -> Result<bool> {
    let built;
    let it = match item {
        ItemArg::Item(item) => item,
        ItemArg::Id(id) => {
            built = host.new_item(id)?;
            &built
        }
    };
    match container {
        ApiContainer::Inventory => host.container_remove(player, Container::Inventory, it),
        ApiContainer::Bank => Ok(host.container_remove(player, Container::Bank, it)?
            || host.container_remove(player, Container::BankSecondary, it)?),
        ApiContainer::Equipment => host.container_remove(player, Container::Equipment, it),
    }
}

/// `addItemOrDrop(player, id, amount)`: one add (a single item or a
/// stackable), else `amount` adds of one; what does not fit is dropped under
/// the player (`GroundItemManager.create(item, player)`).
pub fn add_item_or_drop<H: Services>(
    host: &mut H,
    player: &NodeHandle,
    id: i32,
    amount: i32,
) -> Result<()> {
    let item = host.new_item_amount(id, amount)?;
    if amount == 1 || host.item_stackable(&item)? {
        if !host.container_add(player, Container::Inventory, &item)? {
            host.drop_item(&item, player)?;
        }
    } else {
        let single = host.new_item_amount(id, 1)?;
        for _ in 0..amount.max(0) {
            if !host.container_add(player, Container::Inventory, &single)? {
                host.drop_item(&single, player)?;
            }
        }
    }
    Ok(())
}

/// `inInventory(player, id, amount)`: `inventory.contains(id, amount)`.
pub fn in_inventory<H: Services>(
    host: &mut H,
    player: &NodeHandle,
    id: i32,
    amount: i32,
) -> Result<bool> {
    host.container_contains(player, Container::Inventory, id, amount)
}

/// `amountInInventory(player, id)`: `inventory.getAmount(id)`.
pub fn amount_in_inventory<H: Services>(host: &mut H, player: &NodeHandle, id: i32) -> Result<i32> {
    host.container_amount(player, Container::Inventory, id)
}

/// `amountInBank(player, id, includeSecondary)`: the primary bank's first
/// slot of the id, plus the secondary bank's when included (the private
/// `getAmountInBank` scan of each bank's `toArray()`).
pub fn amount_in_bank<H: Services>(
    host: &mut H,
    player: &NodeHandle,
    id: i32,
    include_secondary: bool,
) -> Result<i32> {
    let primary = host.bank_first_amount(player, Container::BankPrimary, id)?;
    let secondary = if include_secondary {
        host.bank_first_amount(player, Container::BankSecondary, id)?
    } else {
        0
    };
    Ok(primary.wrapping_add(secondary))
}

/// `inBank(player, id, amount)`: `amountInBank(player, id) >= amount`.
pub fn in_bank<H: Services>(
    host: &mut H,
    player: &NodeHandle,
    id: i32,
    amount: i32,
) -> Result<bool> {
    Ok(amount_in_bank(host, player, id, true)? >= amount)
}

/// `amountInEquipment(player, id)`: the item in the id's equipment slot,
/// counted only when it is that id.
pub fn amount_in_equipment<H: Services>(host: &mut H, player: &NodeHandle, id: i32) -> Result<i32> {
    let slot = host.item_equip_slot(id)?;
    let Some(equipped) = host.container_get(player, Container::Equipment, slot)? else {
        return Ok(0);
    };
    if host.item_id(&equipped)? == id {
        host.item_amount(&equipped)
    } else {
        Ok(0)
    }
}

/// `inEquipment(player, id, amount)`: `amountInEquipment(player, id) >= amount`.
pub fn in_equipment<H: Services>(
    host: &mut H,
    player: &NodeHandle,
    id: i32,
    amount: i32,
) -> Result<bool> {
    Ok(amount_in_equipment(host, player, id)? >= amount)
}

/// `freeSlots(player)`: `inventory.freeSlots()`.
pub fn free_slots<H: Services>(host: &mut H, player: &NodeHandle) -> Result<i32> {
    host.container_free_slots(player, Container::Inventory)
}

/// `hasSpaceFor(player, item)`: `inventory.hasSpaceFor(item)`.
pub fn has_space_for<H: Services>(
    host: &mut H,
    player: &NodeHandle,
    item: &H::Item,
) -> Result<bool> {
    host.container_has_space_for(player, Container::Inventory, item)
}

// --- Chat, animations, graphics ---------------------------------------------

/// `sendChat(entity, message)` without a delay: `entity.sendChat(message)`.
/// (With a delay above -1 the original queues a script; that form is not
/// offered.)
pub fn send_chat<H: Services>(
    host: &mut H,
    entity: Actor<'_, H::Npc>,
    message: &str,
) -> Result<()> {
    host.send_chat(entity, &d::text(message)).map(|_| ())
}

/// `animate(entity, anim, forced)`: `animator.forceAnimation(animation)`
/// when forced, else `animator.animate(animation)` (an id is `Animation(id)`).
pub fn animate<H: Services>(
    host: &mut H,
    entity: Actor<'_, H::Npc>,
    anim: Anim,
    forced: bool,
) -> Result<()> {
    if forced {
        host.force_animation(entity, anim)
    } else {
        host.animate(entity, anim).map(|_| ())
    }
}

/// `visualize(entity, anim, gfx)`: `entity.visualize(Animation, Graphics)`
/// (ids become `Animation(id)` and `Graphics(id)`).
pub fn visualize<H: Services>(
    host: &mut H,
    entity: Actor<'_, H::Npc>,
    anim: Anim,
    gfx: Gfx,
) -> Result<()> {
    host.visualize(entity, Some(anim), Some(gfx)).map(|_| ())
}

// --- Attributes ---------------------------------------------------------------

/// `getAttribute(entity, attribute, default)`: the stored value, or the
/// default when there is none (`"/save:"` is ignored when reading).
pub fn get_attribute<H: Services>(
    host: &mut H,
    player: &NodeHandle,
    key: &str,
    default: Attr,
) -> Result<Attr> {
    Ok(host.attribute(player, key)?.unwrap_or(default))
}

/// `getAttribute(entity, attribute, default)` read as an Int (`Cast` for
/// another stored type: the original's unchecked cast fails at its use).
pub fn get_attribute_int<H: Services>(
    host: &mut H,
    player: &NodeHandle,
    key: &str,
    default: i32,
) -> Result<i32> {
    match get_attribute(host, player, key, Attr::Int(default))? {
        Attr::Int(v) => Ok(v),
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
    match get_attribute(host, player, key, Attr::Bool(default))? {
        Attr::Bool(v) => Ok(v),
        _ => Err(d::Error::Cast),
    }
}

/// `setAttribute(entity, attribute, value)`: a `"/save:"` key is saved with
/// the player.
pub fn set_attribute<H: Services>(
    host: &mut H,
    player: &NodeHandle,
    key: &str,
    value: Attr,
) -> Result<()> {
    host.put_attribute(player, key, value)
}

/// `removeAttribute(entity, attribute)`: the key without `"/save:"`.
pub fn remove_attribute<H: Services>(host: &mut H, player: &NodeHandle, key: &str) -> Result<()> {
    host.remove_attribute_key(player, &key.replace("/save:", ""))
}

// --- Messages, skills, random ---------------------------------------------------

/// `sendMessage(player, message)`: `player.sendMessages(*splitLines(message, 86))`.
pub fn send_message<H: Services>(host: &mut H, player: &NodeHandle, message: &str) -> Result<()> {
    let lines = crate::world::plain_dialogue::split_lines(&d::text(message), 86)
        .map_err(|e| d::Error::Binding(e.to_string()))?;
    host.send_messages(player, &lines)
}

/// `rewardXP(player, skill, amount)`: `skills.addExperience(skill, amount)`.
pub fn reward_xp<H: Services>(
    host: &mut H,
    player: &NodeHandle,
    skill: i32,
    amount: f64,
) -> Result<()> {
    host.add_experience(player, skill, amount)
}

/// `RandomFunction.roll(chance)`: true for a chance of 1 or less, otherwise
/// whether `random(chance)` drew 1.
pub fn roll<H: Services>(host: &mut H, chance: i32) -> Result<bool> {
    if chance <= 1 {
        return Ok(true);
    }
    Ok(super::random_below(host, chance)? == 1)
}

/// `getStatLevel(entity, skill)`: `skills.getStaticLevel(skill)` of the
/// player (the shared `tutors::Host` answers the skills).
pub fn get_stat_level<H: super::lumbridge::tutors::Host>(
    host: &mut H,
    player: &NodeHandle,
    skill: i32,
) -> Result<i32> {
    host.static_level(player, skill)
}

/// `getDynLevel(entity, skill)`: `skills.getLevel(skill)` of the player.
pub fn get_dyn_level<H: super::lumbridge::tutors::Host>(
    host: &mut H,
    player: &NodeHandle,
    skill: i32,
) -> Result<i32> {
    host.skill_level(player, skill)
}
