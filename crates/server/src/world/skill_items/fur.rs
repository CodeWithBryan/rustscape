//! `content.global.handlers.iface.FurClothingInterface`: interface 477, the
//! hunter outfits Asyff (554) makes from furs. Its `open` sends the items
//! (`InterfaceContainer.generateItems`) and colours the name of each fur the
//! player holds enough of; `handle` buys or values the piece of the clicked
//! slot.
use super::{Host, Result};

pub const CLASS: &str = "content.global.handlers.iface.FurClothingInterface";

/// `FUR_CLOTHING_COMPONENT_ID`.
pub const INTERFACE: i32 = 477;
/// `generateItems(player, ITEMS, OPTIONS, 477, 26, 12, 33, 5000)`.
pub const CHILD: i32 = 26;
pub const X: i32 = 12;
pub const Y: i32 = 33;
pub const KEY: i32 = 5000;
/// `OPTIONS`.
pub const OPTIONS: [&str; 4] = ["Buy 10", "Buy 5", "Buy 1", "Value"];
/// `ITEMS.size` (the products at their slots, null elsewhere).
pub const ITEMS_LENGTH: usize = 359;
/// `DiaryType.VARROCK`'s ordinal.
pub const VARROCK: i32 = 1;
/// `colorize("%G...")`: `GREEN`, the text, `"</col>"` and a space.
const GREEN: &str = "<col=66ff33>";
/// Coins.
const COINS: i32 = 995;

/// One `FUR_CLOTHING` entry: its slot in `ITEMS` (`handle`'s `when`), the
/// required fur (id, amount), the price, the product, and the fur's text
/// child and text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Clothing {
    pub slot: i32,
    pub fur: (i32, i32),
    pub price: i32,
    pub product: i32,
    pub text_child: i32,
    pub text: &'static str,
}

const fn c(
    slot: i32,
    fur: (i32, i32),
    price: i32,
    product: i32,
    text_child: i32,
    text: &'static str,
) -> Clothing {
    Clothing {
        slot,
        fur,
        price,
        product,
        text_child,
        text,
    }
}

/// `FUR_CLOTHING.values()`, in order.
pub const CLOTHING: [Clothing; 20] = [
    c(34, (10117, 2), 20, 10065, 18, "Polar kebbit"),
    c(37, (10117, 2), 20, 10067, 18, "Polar kebbit"),
    c(43, (10121, 2), 20, 10053, 19, "Common kebbit"),
    c(46, (10121, 2), 20, 10055, 19, "Common kebbit"),
    c(51, (10119, 2), 20, 10057, 20, "Feldip weasel"),
    c(54, (10119, 2), 20, 10059, 20, "Feldip weasel"),
    c(59, (10123, 2), 20, 10061, 21, "Desert devil"),
    c(62, (10123, 2), 20, 10063, 21, "Desert devil"),
    c(166, (10095, 1), 500, 10045, 15, "Larupia"),
    c(169, (10095, 1), 100, 10043, 15, "Larupia"),
    c(172, (10095, 1), 100, 10041, 15, "Larupia"),
    c(177, (10099, 1), 750, 10051, 16, "Graahk"),
    c(180, (10099, 1), 150, 10049, 16, "Graahk"),
    c(183, (10099, 1), 150, 10047, 16, "Graahk"),
    c(189, (10103, 1), 1000, 10039, 17, "Kyatt"),
    c(192, (10103, 1), 200, 10037, 17, "Kyatt"),
    c(195, (10103, 1), 200, 10035, 17, "Kyatt"),
    c(334, (10115, 2), 600, 10075, 22, "Dark kebbit"),
    c(345, (10125, 2), 400, 10069, 23, "Spotted kebbit"),
    c(357, (10127, 2), 800, 10071, 24, "Dashing kebbit"),
];
/// `FUR_CLOTHING.DASH_CAPE`.
pub const DASH_CAPE: usize = 19;

/// `ITEMS`: each product (amount 1) at its slot, null elsewhere.
pub fn items() -> Vec<Option<(i32, i32)>> {
    let mut items = vec![None; ITEMS_LENGTH];
    for clothing in CLOTHING {
        items[clothing.slot as usize] = Some((clothing.product, 1));
    }
    items
}

/// `open(player, component)` (`super.open` does nothing): the items, then
/// the coroutine's loop over `FUR_CLOTHING.values()` (run here in line,
/// after the items: the original's runs on a coroutine thread).
pub fn open<H: Host + ?Sized>(h: &mut H) -> Result<()> {
    h.generate_items(&items(), &OPTIONS, INTERFACE, CHILD, X, Y, KEY)?;
    let mut checked: Vec<&str> = Vec::new();
    for clothing in CLOTHING {
        if checked.contains(&clothing.text) {
            continue;
        }
        if h.in_inventory(clothing.fur.0, clothing.fur.1)? {
            let text = format!("{GREEN}{}</col> ", clothing.text);
            h.send_string(&text, INTERFACE, clothing.text_child)?;
            checked.push(clothing.text);
        }
    }
    Ok(())
}

/// `handle(player, component, opcode, button, slot, itemId)`: false for a
/// slot with no piece, else the opcode's buy or value (another opcode does
/// nothing) and true.
pub fn handle<H: Host + ?Sized>(h: &mut H, opcode: i32, slot: i32) -> Result<bool> {
    let Some(index) = CLOTHING.iter().position(|c| c.slot == slot) else {
        return Ok(false);
    };
    match opcode {
        196 => buy(h, index, 1)?,
        124 => buy(h, index, 5)?,
        199 => buy(h, index, 10)?,
        155 => value(h, &CLOTHING[index])?,
        _ => {}
    }
    Ok(true)
}

/// `value(player, clothing)`: the product's name (`null` without one) and
/// the fur's name lower-cased (a fur without a name throws).
fn value<H: Host + ?Sized>(h: &mut H, clothing: &Clothing) -> Result<()> {
    let product = h
        .item_name(clothing.product)?
        .unwrap_or_else(|| "null".into());
    let fur = h
        .item_name(clothing.fur.0)?
        .ok_or(super::Error::Null)?
        .to_lowercase();
    h.api_message(&format!(
        "{product} requires {} {fur} and costs {} coins.",
        clothing.fur.1, clothing.price
    ))
}

/// `buy(player, clothing, amount)`: the fur and the coins checked (in that
/// order), both removed (the coins only when the fur was), then the product
/// added; the dashing kebbit cape finishes the Varrock diary's task (2, 2).
fn buy<H: Host + ?Sized>(h: &mut H, index: usize, amount: i32) -> Result<()> {
    let clothing = CLOTHING[index];
    let coins = clothing.price.wrapping_mul(amount);
    let fur = clothing.fur.1.wrapping_mul(amount);
    if !h.in_inventory(clothing.fur.0, fur)? {
        return h.api_dialogue("You don't have enough fur for that.");
    }
    if !h.in_inventory(COINS, coins)? {
        return h.api_dialogue("You can't afford that.");
    }
    if h.remove_item_amount(clothing.fur.0, fur)? && h.remove_item_amount(COINS, coins)? {
        h.add_item(clothing.product, amount)?;
        if index == DASH_CAPE {
            h.finish_diary_task(VARROCK, 2, 2)?;
        }
    }
    Ok(())
}
