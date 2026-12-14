//! `MTAShop`: the Rewards Guardian's shop (interface 197), its restock
//! pulse and its ComponentPlugin (`MTAShop$MTAShopPlugin`).
use super::{Cont, Host, Result};

/// `ITEMS` (each stocked at 100).
pub const SHOP_ITEMS: [i32; 24] = [
    6908, 6910, 6912, 6914, 6916, 6918, 6920, 6922, 6924, 6889, 6926, 4695, 4696, 4697, 4698, 4694,
    4699, 564, 562, 561, 560, 563, 566, 565,
];
/// `PRICES`: Telekinetic, Alchemist, Enchantment, Graveyard.
pub const SHOP_PRICES: [[i32; 4]; 24] = [
    [30, 30, 300, 30],
    [60, 60, 600, 60],
    [150, 200, 1500, 150],
    [240, 240, 2400, 240],
    [400, 450, 4000, 400],
    [350, 400, 3000, 350],
    [120, 120, 1200, 120],
    [175, 225, 1500, 175],
    [450, 500, 5000, 450],
    [500, 550, 6000, 500],
    [200, 300, 2000, 200],
    [1, 1, 15, 1],
    [1, 1, 15, 1],
    [1, 1, 15, 1],
    [1, 1, 15, 1],
    [1, 1, 15, 1],
    [1, 1, 15, 1],
    [0, 0, 5, 0],
    [0, 1, 5, 1],
    [0, 1, 0, 1],
    [2, 1, 20, 1],
    [2, 0, 0, 0],
    [2, 2, 25, 2],
    [2, 2, 25, 2],
];
/// The Bones to Peaches unlock.
pub const BONES_TO_PEACHES: i32 = 6926;
/// The master wand.
pub const MASTER_WAND: i32 = 6914;
/// The shop's interface and the restock pulse's delay.
pub const INTERFACE: i32 = 197;
pub const RESTOCK_DELAY: i32 = 100;
/// The ComponentPlugin's opcodes: value and buy.
pub const VALUE_OPCODE: i32 = 155;
pub const BUY_OPCODE: i32 = 196;

/// The container's items, as `toArray()` gives them (id, amount).
fn items<H: Host>(h: &mut H) -> Vec<(i32, i32)> {
    let stock = h.statics().stock;
    SHOP_ITEMS.iter().copied().zip(stock).collect()
}

/// `open(player)`.
pub fn open<H: Host>(h: &mut H, p: &H::P) -> Result<()> {
    h.statics().viewers.push(p.clone());
    h.open_shop_interface(p)?;
    update(h)?;
    update_points(h, p)?;
    h.submit_points_pulse(p)
}

/// The component's close event: the viewer leaves the list (its first
/// entry).
pub fn close<H: Host>(h: &mut H, p: &H::P) {
    let viewers = &mut h.statics().viewers;
    if let Some(i) = viewers.iter().position(|v| v == p) {
        viewers.remove(i);
    }
}

/// `update()`: every active viewer's item list.
pub fn update<H: Host>(h: &mut H) -> Result<()> {
    let viewers = h.statics().viewers.clone();
    for p in viewers {
        if !h.is_active(&p)? {
            continue;
        }
        let list = items(h);
        h.generate_shop_items(&p, &list)?;
    }
    Ok(())
}

/// The restock pulse's `pulse()` (every 100 ticks): false.
pub fn restock<H: Host>(h: &mut H) -> Result<bool> {
    for slot in 0..SHOP_ITEMS.len() {
        let amount = h.statics().stock[slot];
        if amount < 100 {
            h.statics().stock[slot] = amount + 1;
        }
        update(h)?;
    }
    Ok(false)
}

/// The open's `Pulse(1, player)`: the points again, then done.
pub fn points_pulse<H: Host>(h: &mut H, p: &H::P) -> Result<bool> {
    update_points(h, p)?;
    Ok(true)
}

/// `buy(player, item, slot)`.
pub fn buy<H: Host>(h: &mut H, p: &H::P, slot: usize) -> Result<()> {
    let prices = SHOP_PRICES[slot];
    let id = SHOP_ITEMS[slot];
    if h.statics().stock[slot] < 1 {
        return h.message(p, "The shop has ran out of stock.");
    }
    if !h.has_space_for(p, Cont::Inventory, id, 1)? {
        return h.message(p, "You don't have enough inventory space.");
    }
    for (i, price) in prices.iter().enumerate() {
        if h.pizazz(p, i as i32)? < *price {
            return h.message(p, "You cannot afford that item.");
        }
    }
    if id == BONES_TO_PEACHES && h.bones_to_peaches(p)? {
        return h.message(p, "You already unlocked that spell.");
    }
    // `itemToRemove`: None is the original's null (no wand upgrade), Some
    // the ContainerisedItem (its container None when not found).
    let mut to_remove: Option<Option<Cont>> = None;
    if (1..=3).contains(&slot) {
        let required = SHOP_ITEMS[slot - 1];
        let found = h.has_an_item(p, required)?;
        to_remove = Some(found);
        if found.is_none() && !h.has_item(p, MASTER_WAND)? {
            return h.message(
                p,
                "You don't have the required wand in order to buy this upgrade.",
            );
        }
    }
    let stock = h.statics().stock[slot];
    // `container.getAmount(item) - 1 <= 0`: the slot is set to 0, else one
    // is removed.
    h.statics().stock[slot] = if stock - 1 <= 0 { 0 } else { stock - 1 };
    if id == BONES_TO_PEACHES {
        h.set_bones_to_peaches(p, true)?;
        h.send_dialogue(
            p,
            &["The guardian teaches you how to use the Bones to Peaches spell!"],
        )?;
    } else {
        let removed = match to_remove {
            None => true,
            // ContainerisedItem.remove: `container?.remove(Item(id)) ?: false`.
            Some(None) => false,
            Some(Some(c)) => h.remove(p, c, SHOP_ITEMS[slot - 1], 1)?,
        };
        if removed {
            h.add(p, Cont::Inventory, id, 1)?;
        }
    }
    for (i, price) in prices.iter().enumerate() {
        h.decrement_pizazz(p, i as i32, *price)?;
    }
    update_points(h, p)?;
    update(h)
}

/// `value(player, item, slot)`.
pub fn value<H: Host>(h: &mut H, p: &H::P, slot: usize) -> Result<()> {
    let prices = SHOP_PRICES[slot];
    let name = h.item_name(SHOP_ITEMS[slot])?;
    h.message(
        p,
        &format!(
            "The {name} costs {} Telekinetic, {} Alchemist,",
            prices[0], prices[1]
        ),
    )?;
    h.message(
        p,
        &format!(
            "{} Enchantment and {} Graveyard Pizazz Points.",
            prices[2], prices[3]
        ),
    )
}

/// `updatePoints(player)`.
pub fn update_points<H: Host>(h: &mut H, p: &H::P) -> Result<()> {
    for (index, child) in [(0, 8), (2, 9), (1, 10), (3, 11)] {
        let points = h.pizazz(p, index)?;
        h.send_string(p, &points.to_string(), INTERFACE, child)?;
    }
    Ok(())
}

/// `MTAShopPlugin.handle(player, component, opcode, button, slot, itemId)`:
/// true.
pub fn component_handle<H: Host>(h: &mut H, p: &H::P, opcode: i32, slot: i32) -> Result<bool> {
    // `container.get(slot)`: null outside the container.
    if slot < 0 || slot as usize >= SHOP_ITEMS.len() {
        return Ok(true);
    }
    let slot = slot as usize;
    if opcode == VALUE_OPCODE {
        value(h, p, slot)?;
    } else if opcode == BUY_OPCODE {
        buy(h, p, slot)?;
    }
    Ok(true)
}
