//! The godsword's hilts: `GodswordHiltAttachPlugin` (a hilt used on the
//! blade, [`attach`]) and `GodswordDismantlePlugin` (the godswords'
//! "dismantle", [`dismantle`]).
//!
//! An event item is passed as its (id, amount, slot); whether the object a
//! slot's `replace(null, slot, false)` gives back is that very item is the
//! host's answer.
use super::{Error, Host, Result};
use rs09_game_core::java_lower::lowercase_root;

pub const ATTACH_CLASS: &str = "content.global.handlers.item.withitem.GodswordHiltAttachPlugin";
pub const DISMANTLE_CLASS: &str = "content.global.handlers.item.GodswordDismantlePlugin";
/// `super(11702, 11704, 11706, 11708)`: the hilts.
pub const HILTS: [i32; 4] = [11702, 11704, 11706, 11708];
/// `addHandler(11690, ITEM_TYPE, this)`: the blade.
pub const BLADE: i32 = 11690;
/// The godswords whose definitions get "option:dismantle".
pub const GODSWORDS: [i32; 4] = [11694, 11696, 11698, 11700];
/// `Sounds.GODWARS_GODSWORD_FIX_3889`.
pub const FIX_SOUND: i32 = 3889;

/// An event item: id, amount and slot.
pub type EventItem = (i32, i32, i32);

/// `StringUtils.isPlusN(word)`.
fn is_plus_n(word: Option<&str>) -> Result<bool> {
    let Some(word) = word else { return Ok(false) };
    let s: Vec<u16> = lowercase_root(word).encode_utf16().collect();
    let first = *s.first().ok_or(Error::Index)?;
    let c = char::from_u32(u32::from(first));
    Ok(matches!(c, Some('a' | 'e' | 'i' | 'o' | 'u'))
        || (c == Some('h') && s.len() > 1 && s[1] != u16::from(b'e')))
}

/// GodswordHiltAttachPlugin's `handle(event)`: `used` is the event's used
/// item (`None` a null), `base` its base item.
pub fn attach(
    h: &mut (impl Host + ?Sized),
    used: Option<EventItem>,
    base: EventItem,
) -> Result<bool> {
    let Some(item) = used else {
        return Ok(false);
    };
    if !h.contains_item(item.0, item.1)? || !h.contains_item(base.0, base.1)? {
        return Ok(false);
    }
    if !h.replace_null_is(item)? || !h.replace_null_is(base)? {
        h.update_inventory()?;
        return Ok(false);
    }
    let godsword = item.0.wrapping_sub(8);
    h.add_items(&[(godsword, 1)])?;
    let name = h.item_name(godsword)?;
    h.play_audio(FIX_SOUND)?;
    let article = if is_plus_n(name.as_deref())? {
        "n "
    } else {
        " "
    };
    h.message(&format!(
        "You attach the hilt to the blade and make a{article}{}.",
        name.as_deref().unwrap_or("null")
    ))?;
    Ok(true)
}

/// GodswordDismantlePlugin's `handle(player, node, option)`: `item` is the
/// node. Always true.
pub fn dismantle(h: &mut (impl Host + ?Sized), item: EventItem) -> Result<bool> {
    if item.2 < 0 || h.slot_id(item.2)? != item.0 {
        return Ok(true);
    }
    if h.free_slot()? == -1 {
        h.message("Not enough space in your inventory!")?;
        return Ok(true);
    }
    h.message("You detach the hilt from the blade.")?;
    h.replace_null_is(item)?;
    h.add_items(&[
        (BLADE, 1),
        (11702i32.wrapping_add(item.0.wrapping_sub(11694)), 1),
    ])?;
    Ok(true)
}
