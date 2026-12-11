//! `content.global.handlers.item.BoltPouchListener` (the pouch's "open"
//! and "destroy" options and bolts used with it) and
//! `content.global.handlers.iface.BoltPouchInterface` (interface 433: its
//! `onOpen` update and the remove, wield and unwield buttons).
//!
//! The pouch keeps four slots: each slot's bolt id in a saved attribute
//! and its quantity in a varbit (2469-2472).
use super::{Host, Result};

pub const LISTENER_CLASS: &str = "content.global.handlers.item.BoltPouchListener";
pub const INTERFACE_CLASS: &str = "content.global.handlers.iface.BoltPouchInterface";
/// `log(this::class.java, ...)`'s origin.
const ORIGIN: &str = "BoltPouchInterface";

/// `Items.BOLT_POUCH_9433`.
pub const POUCH: i32 = 9433;
/// `Components.XBOWS_POUCH_433`.
pub const INTERFACE: i32 = 433;
/// `Sounds.DESTROY_OBJECT_2381`.
pub const DESTROY_SOUND: i32 = 2381;
/// `EquipmentSlot.AMMO.ordinal`.
pub const AMMO_SLOT: i32 = 13;
pub const DESTROY_MESSAGE: &str = "You can get another pouch from Hirko in Keldagrim.";

/// The four slots: (stored-id attribute, quantity varbit, remove button,
/// wield button, icon child, text child).
pub const SLOTS: [(&str, i32, i32, i32, i32, i32); 4] = [
    ("/save:boltpouch-slot1", 2469, 4, 3, 2, 25),
    ("/save:boltpouch-slot2", 2470, 8, 7, 6, 26),
    ("/save:boltpouch-slot3", 2471, 12, 11, 10, 27),
    ("/save:boltpouch-slot4", 2472, 16, 15, 14, 28),
];
pub const UNWIELD_EQUIP_SLOT: i32 = 19;
pub const ICON_EQUIP_SLOT: i32 = 18;
pub const TEXT_EQUIP_SLOT: i32 = 29;
pub const QTY_EQUIP_SLOT: i32 = 24;

/// `BOLT_POUCH_ALLOWED_ITEMS`, in the companion's order.
pub const ALLOWED: [i32; 61] = [
    877, 878, 6061, 6062, 9140, 9287, 9294, 9301, 9139, 9286, 9293, 9300, 9145, 9292, 9299, 9306,
    13083, 13084, 13085, 13086, 9141, 9288, 9295, 9302, 9142, 9289, 9296, 9303, 9143, 9290, 9297,
    9304, 9144, 9291, 9298, 9305, 879, 9236, 880, 9238, 9335, 9237, 9336, 9239, 9337, 9240, 9338,
    9241, 9339, 9242, 9340, 9243, 9341, 9244, 9342, 9245, 10158, 10159, 881, 13280, 8882,
];

/// `on(BOLT_POUCH, ITEM, "open")`.
pub fn open(h: &mut (impl Host + ?Sized)) -> Result<bool> {
    h.open_interface(INTERFACE)?;
    Ok(true)
}

/// `on(BOLT_POUCH, ITEM, "destroy")`: `item` is the event's item (id,
/// amount); the options' action is [`destroy_action`].
pub fn destroy(h: &mut (impl Host + ?Sized), item: (i32, i32)) -> Result<bool> {
    h.send_destroy_item(item.0, DESTROY_MESSAGE)?;
    h.add_pouch_destroy_action(item)?;
    Ok(true)
}

/// The destroy lambda's `addDialogueAction` body.
pub fn destroy_action(h: &mut (impl Host + ?Sized), item: (i32, i32), button: i32) -> Result<()> {
    if button == 3 && h.remove_item_amount(item.0, item.1)? {
        h.play_audio(DESTROY_SOUND)?;
        for (key, qty, ..) in SLOTS {
            drop_bolts(h, key, qty)?;
        }
    }
    Ok(())
}

/// `dropBolts(player, slotId, slotQty)`.
fn drop_bolts(h: &mut (impl Host + ?Sized), key: &str, qty_varbit: i32) -> Result<()> {
    let id = h.attribute(key, -1)?;
    let qty = h.get_varbit(qty_varbit)?;
    if qty == 0 {
        return Ok(());
    }
    h.produce_ground_item(id, qty)?;
    h.set_varbit(qty_varbit, 0, true)?;
    h.remove_attribute(key)
}

/// `onUseWith(ITEM, BOLT_POUCH, *BOLT_POUCH_ALLOWED_ITEMS)`: `with` is the
/// event's other item's id.
pub fn store(h: &mut (impl Host + ?Sized), with: i32) -> Result<bool> {
    let used = h.amount_in_inventory(with)?;
    let mut target = None;
    for (key, qty, ..) in SLOTS {
        if h.get_varbit(qty)? == 0 || (with == h.attribute(key, 0)? && h.get_varbit(qty)? < 255) {
            target = Some((key, qty));
            break;
        }
    }
    match target {
        Some((key, qty)) => {
            let current = h.get_varbit(qty)?;
            let space = 255 - current;
            let add = used.min(space);
            if h.remove_item_amount(with, add)? {
                h.set_varbit(qty, add.wrapping_add(current), true)?;
                h.set_attribute(key, with)?;
                h.api_message("You store some bolts in your pouch.")?;
            }
        }
        None => h.api_message("You don't have enough space in your bolt pouch to do that.")?,
    }
    Ok(true)
}

/// The interface's `onOpen(XBOWS_POUCH_433)`.
pub fn on_open(h: &mut (impl Host + ?Sized)) -> Result<bool> {
    update(h)?;
    Ok(true)
}

/// The interface's `on(XBOWS_POUCH_433)`: the button's action; true always.
pub fn button(h: &mut (impl Host + ?Sized), button: i32) -> Result<bool> {
    if let Some(&(key, qty, ..)) = SLOTS.iter().find(|s| s.2 == button) {
        remove(h, key, qty)?;
    } else if let Some(&(key, qty, ..)) = SLOTS.iter().find(|s| s.3 == button) {
        wield(h, key, qty)?;
    } else if button == UNWIELD_EQUIP_SLOT {
        unwield(h)?;
    }
    Ok(true)
}

/// The varbit error check: an attribute missing with a quantity set is
/// logged, reported and the slot reset.
fn invalid(h: &mut (impl Host + ?Sized), key: &str, qty_varbit: i32) -> Result<()> {
    let name = h.username()?;
    h.log_error(ORIGIN, &format!("Invalid bolt ID '{key}' for {name}."))?;
    h.api_message("ERROR: Invalid bolt ID. Please report this.")?;
    h.set_varbit(qty_varbit, 0, true)?;
    h.remove_attribute(key)
}

/// `removeBolts(player, slotId, slotQty)`.
fn remove(h: &mut (impl Host + ?Sized), key: &str, qty_varbit: i32) -> Result<()> {
    let id = h.attribute(key, -1)?;
    let qty = h.get_varbit(qty_varbit)?;
    if id == -1 && qty != 0 {
        return invalid(h, key, qty_varbit);
    }
    if qty == 0 {
        return h.api_message("There's nothing to remove from that slot.");
    }
    let slot = match qty_varbit {
        2469 => "first",
        2470 => "second",
        2471 => "third",
        _ => "fourth",
    };
    if h.add_item(id, qty)? {
        h.set_varbit(qty_varbit, 0, true)?;
        h.remove_attribute(key)?;
        h.api_message(&format!(
            "You remove all the bolts from the {slot} slot of your bolt pouch."
        ))?;
    } else {
        h.api_message("You don't have enough space in your inventory to do that.")?;
    }
    update(h)
}

/// `wieldBolts(player, slotId, slotQty)`.
fn wield(h: &mut (impl Host + ?Sized), key: &str, qty_varbit: i32) -> Result<()> {
    let ammo = h.equipped_ammo()?;
    let ammo_id = ammo.map_or(-1, |a| a.0);
    let id = h.attribute(key, -1)?;
    let qty = h.get_varbit(qty_varbit)?;
    if id == -1 && qty != 0 {
        return invalid(h, key, qty_varbit);
    }
    if qty == 0 {
        return h.api_message("There's nothing in that slot to wield.");
    }
    if !h.item_has_requirement(id)? {
        return Ok(());
    }
    if ammo_id == id {
        // `(ammo!!.amount + boltQty).coerceAtMost(Int.MAX_VALUE)`: the sum
        // wraps first.
        let amount = ammo.ok_or(super::Error::Null)?.1.wrapping_add(qty);
        h.replace_equipment_slot(AMMO_SLOT, id, amount)?;
        h.set_varbit(qty_varbit, 0, true)?;
        h.remove_attribute(key)?;
        h.api_message("You add the bolts to your equipped stack.")?;
        return update(h);
    }
    if ammo_id != -1 {
        if h.free_slots()? < 1 {
            return h.api_message("You don't have enough space in your inventory to do that.");
        }
        h.unequip(AMMO_SLOT, ammo_id)?;
    }
    if h.equip_add(id, qty, AMMO_SLOT)? {
        h.set_varbit(qty_varbit, 0, true)?;
        h.remove_attribute(key)?;
        h.api_message("You wield some bolts from your bolt pouch.")?;
    }
    update(h)
}

/// `unwieldBolts(player)`.
fn unwield(h: &mut (impl Host + ?Sized)) -> Result<()> {
    let ammo = h.equipped_ammo()?.map_or(-1, |a| a.0);
    if ammo == -1 {
        return h.api_message("You're not wielding anything.");
    }
    h.unequip(AMMO_SLOT, ammo)?;
    update(h)
}

/// `updateBolts(player)`.
fn update(h: &mut (impl Host + ?Sized)) -> Result<()> {
    let ammo = h.equipped_ammo()?;
    let qty = h.amount_in_equipment(ammo.map_or(0, |a| a.0))?;
    h.send_item_on_interface(INTERFACE, ICON_EQUIP_SLOT, ammo.map_or(-1, |a| a.0), 90)?;
    let name = match ammo {
        Some(a) => h.item_name(a.0)?,
        None => None,
    };
    h.send_string(
        name.as_deref().unwrap_or("Nothing"),
        INTERFACE,
        TEXT_EQUIP_SLOT,
    )?;
    if qty == 0 {
        h.send_string("<col=FF0033>0</col>", INTERFACE, QTY_EQUIP_SLOT)?;
    } else {
        h.send_string(
            &format!("<col=00C000>{qty}</col>"),
            INTERFACE,
            QTY_EQUIP_SLOT,
        )?;
    }
    for (key, _, _, _, icon, text) in SLOTS {
        let id = h.attribute(key, 0)?;
        if id == 0 {
            h.send_string("Nothing", INTERFACE, text)?;
            h.send_item_on_interface(INTERFACE, icon, -1, 1)?;
        } else {
            // A null name throws at setInterfaceText's parameter check.
            let name = h.item_name(id)?.ok_or(super::Error::Null)?;
            h.send_string(&name, INTERFACE, text)?;
            h.send_item_on_interface(INTERFACE, icon, id, 90)?;
        }
    }
    Ok(())
}
