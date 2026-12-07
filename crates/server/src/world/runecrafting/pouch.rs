//! `RunePouchPlugin` (the pouches' "fill", "empty", "check" and "drop") and
//! `PouchManager` (`addToPouch`, `withdrawFromPouch`, `checkAmount`,
//! `checkRequirement`, `isDecayedPouch`, `repair`), over the player's
//! persisted pouches (`player::persisted::pouches`, which also holds
//! `save` and `parse`).
use super::{Error, Host, Result};
use crate::{
    definitions::item::Registry,
    inventory::container::Factory,
    player::persisted::pouches::{Manager, Pouch},
};

pub const PLUGIN_CLASS: &str = "content.global.skill.runecrafting.RunePouchPlugin";
/// `Items.SMALL_POUCH_5509` and the others.
pub const SMALL: i32 = 5509;
pub const MEDIUM: i32 = 5510;
pub const LARGE: i32 = 5512;
pub const GIANT: i32 = 5514;
/// The items `RunePouchPlugin.newInstance` registers (5509 to 5515).
pub const ITEMS: std::ops::RangeInclusive<i32> = 5509..=5515;
/// `Items.RUNE_ESSENCE_1436`, `Items.PURE_ESSENCE_7936`.
pub const RUNE_ESSENCE: i32 = 1436;
pub const PURE_ESSENCE: i32 = 7936;
/// The dialogue "drop" opens (no dialogue has this id).
pub const DROP_DIALOGUE: i32 = 9878;
/// `Skills.RUNECRAFTING`.
const RUNECRAFTING: i32 = 20;

/// The player's pouches with the services their containers need.
pub struct Pouches<'a> {
    pub manager: &'a mut Manager,
    pub factory: &'a Factory,
    pub items: &'a Registry,
}

fn native(e: crate::player::save::Error) -> Error {
    Error::Binding(format!("pouch container: {e:?}"))
}
fn remake(pouch: &mut Pouch, factory: &Factory) -> Result<()> {
    pouch.remake_container(factory).map_err(native)
}

/// `RunePouchPlugin.handle(player, node, option)` of the pouch `id`.
pub fn handle<H: Host + ?Sized>(
    h: &mut H,
    pouches: &mut Pouches<'_>,
    id: i32,
    option: &str,
) -> Result<bool> {
    let rune = h.inventory_amount(RUNE_ESSENCE)?;
    let pure = h.inventory_amount(PURE_ESSENCE)?;
    if rune.wrapping_sub(pure) == 0 && option == "fill" {
        return Ok(true);
    }
    let (essence, amount) = if rune > pure {
        (RUNE_ESSENCE, rune)
    } else {
        (PURE_ESSENCE, pure)
    };
    match option {
        "fill" => add_to_pouch(h, pouches, id, amount, essence)?,
        "empty" => withdraw_from_pouch(h, pouches, id)?,
        "check" => check_amount(h, pouches, id)?,
        "drop" => h.open_dialogue(DROP_DIALOGUE, id)?,
        _ => {}
    }
    Ok(true)
}

/// `isDecayedPouch(pouchId)`.
pub fn is_decayed(manager: &Manager, id: i32) -> bool {
    if id == MEDIUM {
        return false;
    }
    let below = id.wrapping_sub(1);
    manager.pouches.iter().any(|p| p.id == below)
}

fn base_id(manager: &Manager, id: i32) -> i32 {
    if is_decayed(manager, id) {
        id.wrapping_sub(1)
    } else {
        id
    }
}

/// `checkRequirement(pouchId)`.
pub fn check_requirement<H: Host + ?Sized>(
    h: &mut H,
    manager: &Manager,
    pouch: i32,
) -> Result<bool> {
    let Some(p) = manager.pouches.iter().find(|p| p.id == pouch) else {
        return Ok(false);
    };
    let level = p.level;
    Ok(h.skill_level(RUNECRAFTING)? >= level)
}

/// `addToPouch(itemId, amount, essence)`.
pub fn add_to_pouch<H: Host + ?Sized>(
    h: &mut H,
    pouches: &mut Pouches<'_>,
    item: i32,
    amount: i32,
    essence: i32,
) -> Result<()> {
    let decayed = is_decayed(pouches.manager, item);
    let pouch_id = if decayed { item.wrapping_sub(1) } else { item };
    if !check_requirement(h, pouches.manager, pouch_id)? {
        return h.message("You lack the required level to use this pouch.");
    }
    let mut amt = amount;
    let other = match essence {
        RUNE_ESSENCE => PURE_ESSENCE,
        PURE_ESSENCE => RUNE_ESSENCE,
        _ => 0,
    };
    let Some(pouch) = pouches.manager.get_mut(pouch_id) else {
        return Ok(());
    };
    if amount > pouch.container.free_slots() {
        amt = pouch.container.free_slots();
    }
    if amt == pouch.container.free_slots() {
        h.message("Your pouch is full.")?;
    }
    if pouch.container.contains(other, 1) {
        return h.message("You can only store one type of essence in each pouch.");
    }
    let mut disappeared = false;
    if item != SMALL {
        pouch.charges = pouch.charges.wrapping_sub(amt);
    }
    if pouch.charges <= 0 {
        let loss = match pouch_id {
            MEDIUM => 1,
            LARGE => 2,
            GIANT => 3,
            _ => 0,
        };
        pouch.current_cap = pouch.current_cap.wrapping_sub(loss);
        if pouch.current_cap <= 0 {
            if h.remove_item(item, 1)? {
                disappeared = true;
                h.message("Your pouch has degraded completely.")?;
                pouch.current_cap = pouch.capacity;
                pouch.charges = pouch.max_charges;
                remake(pouch, pouches.factory)?;
                h.replace_all_items(item, item.wrapping_sub(1))?;
            }
        } else {
            if !decayed {
                h.replace_all_items(item, item.wrapping_add(1))?;
            }
            h.message("Your pouch has decayed through use.")?;
            pouch.charges = pouch.current_cap.wrapping_mul(9);
            remake(pouch, pouches.factory)?;
            if amt > pouch.current_cap {
                amt = pouch.current_cap;
            }
        }
    }
    if !disappeared && h.remove_item(essence, amt)? {
        Manager::add(pouch, essence, amt, pouches.items).map_err(native)?;
    }
    Ok(())
}

/// `withdrawFromPouch(itemId)`.
pub fn withdraw_from_pouch<H: Host + ?Sized>(
    h: &mut H,
    pouches: &mut Pouches<'_>,
    item: i32,
) -> Result<()> {
    let pouch_id = base_id(pouches.manager, item);
    let Some(pouch) = pouches.manager.get_mut(pouch_id) else {
        return Ok(());
    };
    let player_free = h.free_slots()?;
    let mut amount = pouch.current_cap.wrapping_sub(pouch.container.free_slots());
    if amount > player_free {
        amount = player_free;
    } else {
        h.message("Your pouch has no essence left in it.")?;
        if amount == 0 {
            return Ok(());
        }
    }
    let id = pouch.container.get(0).ok_or(Error::Null)?.read().id();
    Manager::remove(pouch, id, amount, pouches.items).map_err(native)?;
    Manager::shift(pouch, pouches.items).map_err(native)?;
    h.add_item(id, amount)?;
    Ok(())
}

/// `checkAmount(itemId)`.
pub fn check_amount<H: Host + ?Sized>(
    h: &mut H,
    pouches: &mut Pouches<'_>,
    item: i32,
) -> Result<()> {
    let pouch_id = base_id(pouches.manager, item);
    let Some(pouch) = pouches.manager.get_mut(pouch_id) else {
        return Ok(());
    };
    let free = pouch.container.free_slots();
    h.message(&format!("This pouch has space for {free} more essence."))
}

/// `repair(targetPouchId)`: one pouch (by either id) or, for `None`, all.
pub fn repair<H: Host + ?Sized>(
    h: &mut H,
    pouches: &mut Pouches<'_>,
    target: Option<i32>,
) -> Result<bool> {
    let ids: Vec<i32> = match target {
        Some(t) => vec![base_id(pouches.manager, t)],
        None => pouches.manager.pouches.iter().map(|p| p.id).collect(),
    };
    let mut repaired = false;
    for id in ids {
        let Some(pouch) = pouches.manager.get_mut(id) else {
            continue;
        };
        if pouch.current_cap == pouch.capacity && pouch.charges == pouch.max_charges {
            continue;
        }
        pouch.current_cap = pouch.capacity;
        pouch.charges = pouch.max_charges;
        let held = if pouch.container.empty() {
            None
        } else {
            let essence = pouch.container.get(0).ok_or(Error::Null)?.read().id();
            Some((essence, pouch.container.amount_id(essence, pouches.items)))
        };
        remake(pouch, pouches.factory)?;
        if let Some((essence, amount)) = held {
            Manager::add(pouch, essence, amount, pouches.items).map_err(native)?;
        }
        if id != SMALL {
            h.replace_all_items(id.wrapping_add(1), id)?;
        }
        repaired = true;
    }
    Ok(repaired)
}
