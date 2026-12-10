//! Small `UseWithHandler` plugins of `content.global.handlers.item.withitem`:
//! `FirelighterPlugin` ([`firelighter`]) and `LavaScalePlugin` with the
//! `AntifireMakePlugin` its `newInstance` defines ([`lava_scale`],
//! [`antifire`]).
//!
//! An event item is passed as its id; the registrations are the caller's.
use super::{Error, Host, Result};

pub const FIRELIGHTER_CLASS: &str = "content.global.handlers.item.withitem.FirelighterPlugin";
pub const LAVA_CLASS: &str = "content.global.handlers.item.withitem.LavaScalePlugin";
pub const ANTIFIRE_CLASS: &str =
    "content.global.handlers.item.withitem.LavaScalePlugin$AntifireMakePlugin";

/// FirelighterPlugin's `super(1511)` and `LOGS`.
pub const LOGS: i32 = 1511;
/// `FireLighter`'s lighter and log, in declaration order (the keys of the
/// `addHandler` calls).
pub const LIGHTERS: [(i32, i32); 5] = [
    (7329, 7404),
    (7330, 7405),
    (7331, 7406),
    (10326, 10329),
    (10327, 10328),
];
/// The lighters alone.
pub const LIGHTER_IDS: [i32; 5] = [7329, 7330, 7331, 10326, 10327];

/// LavaScalePlugin's `super(14695)` (the scale), its key 233 (the pestle
/// and mortar), the shards 14768 and the grinding animation 364.
pub const LAVA_SCALE: i32 = 14695;
pub const PESTLE: i32 = 233;
pub const SHARDS: i32 = 14768;
pub const GRIND_ANIM: i32 = 364;
/// AntifireMakePlugin's `super(2454, 2456, 2458, 2452)` (the antifire
/// doses), its key the shards, and the animation 363.
pub const ANTIFIRES: [i32; 4] = [2454, 2456, 2458, 2452];
pub const ANTIFIRE_ANIM: i32 = 363;
/// `Skills.HERBLORE`.
pub const HERBLORE: i32 = 15;

/// FirelighterPlugin's `handle(event)`: the used item's and the base
/// item's ids. Always true; a pair without a lighter is
/// `FireLighter.forLighter`'s null.
pub fn firelighter(h: &mut (impl Host + ?Sized), used: i32, base: i32) -> Result<bool> {
    let id = if used == LOGS { base } else { used };
    let (lighter, log) = LIGHTERS
        .iter()
        .copied()
        .find(|(l, _)| *l == id)
        .ok_or(Error::Null)?;
    if h.remove_items(&[(lighter, 1), (LOGS, 1)])? {
        h.add(log, 1)?;
    }
    Ok(true)
}

/// LavaScalePlugin's `handle(event)`. Always true.
pub fn lava_scale(h: &mut (impl Host + ?Sized)) -> Result<bool> {
    if h.remove(LAVA_SCALE, 1)? {
        let shards = h.random_between(3, 6)?;
        h.add(SHARDS, shards)?;
        h.player_animate(GRIND_ANIM)?;
        h.send_message("You grind the scales into fine shards.")?;
    }
    Ok(true)
}

/// `getReq(id)`: the shards a dose takes.
pub fn shards_per_potion(id: i32) -> i32 {
    match id {
        2452 => 4,
        2454 => 3,
        2456 => 2,
        2458 => 1,
        _ => 4,
    }
}

/// AntifireMakePlugin's `handle(event)`: `with` is the event's used-with
/// item's id. Always true.
pub fn antifire(h: &mut (impl Host + ?Sized), with: i32) -> Result<bool> {
    let count = h.inventory_amount(with)?;
    let total = count.wrapping_mul(shards_per_potion(with));
    if h.contains(SHARDS, total)? {
        h.remove_items(&[(SHARDS, total), (with, count)])?;
        h.add(with.wrapping_add(12301), count)?;
        h.player_animate(ANTIFIRE_ANIM)?;
        h.add_experience(HERBLORE, 27.5 * f64::from(total), None)?;
        h.send_messages(&[
            &format!(
                "You drop a total of {total} lava scales in the potions and upgrade all of the"
            ),
            "potions of the same dose into extended antifire potions.",
        ])?;
    } else {
        h.send_message("You don't have enough shards to upgrade all your potions of that dose.")?;
    }
    Ok(true)
}
