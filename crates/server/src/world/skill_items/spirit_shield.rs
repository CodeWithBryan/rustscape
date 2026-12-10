//! `content.global.handlers.item.withobject.SpiritShieldBlessListener`: the
//! holy elixir and the spirit shield used on an altar ([`bless`]), a sigil
//! used on an anvil ([`attach`]) with its dialogue action
//! ([`attach_action`]).
use super::{Host, Result};

pub const CLASS: &str = "content.global.handlers.item.withobject.SpiritShieldBlessListener";
/// `REQUIRED_PRAYER_LEVEL_TO_BLESS_SHIELD`, `..._TO_ATTACH_SIGIL`,
/// `REQUIRED_SMITHING_LEVEL_TO_ATTACH_SIGIL`.
pub const BLESS_PRAYER: i32 = 85;
pub const SIGIL_PRAYER: i32 = 90;
pub const SIGIL_SMITHING: i32 = 85;
/// `Skills.PRAYER`, `Skills.SMITHING`.
pub const PRAYER: i32 = 5;
pub const SMITHING: i32 = 13;
/// `ANIMATION`.
pub const ANIMATION: i32 = 898;
/// `Items.HOLY_ELIXIR_13754`, `SPIRIT_SHIELD_13734`,
/// `BLESSED_SPIRIT_SHIELD_13736`, `HAMMER_2347`.
pub const ELIXIR: i32 = 13754;
pub const SHIELD: i32 = 13734;
pub const BLESSED: i32 = 13736;
pub const HAMMER: i32 = 2347;
/// `COMPONENTS` (the used items of the altar registration).
pub const COMPONENTS: [i32; 2] = [ELIXIR, SHIELD];
/// `ALTARS`.
pub const ALTARS: [i32; 11] = [
    409, 2640, 4008, 18254, 19145, 24343, 26287, 27661, 34616, 36972, 39842,
];
/// `SIGILS_SHIELDS_MAP`, in its (insertion) order.
pub const SIGILS: [(i32, i32); 4] = [
    (13746, 13738),
    (13748, 13740),
    (13750, 13742),
    (13752, 13744),
];
/// `ANVILS`.
pub const ANVILS: [i32; 8] = [2782, 2783, 4306, 6150, 22725, 26817, 26822, 37622];

/// The altar registration's lambda.
pub fn bless(h: &mut (impl Host + ?Sized)) -> Result<bool> {
    if !h.in_inventory(ELIXIR, 1)? || !h.in_inventory(SHIELD, 1)? {
        h.api_message(
            "You need a holy elixir and an unblessed spirit shield in order to do this.",
        )?;
        return Ok(true);
    }
    // The level message does not return.
    if !h.has_level_dyn(PRAYER, BLESS_PRAYER)? {
        h.api_message(&format!(
            "You need a Prayer level of {BLESS_PRAYER} in order to bless the shield."
        ))?;
    }
    if !h.remove_item(ELIXIR)? {
        return Ok(false);
    }
    if !h.remove_item(SHIELD)? {
        return Ok(false);
    }
    if !h.add_item(BLESSED, 1)? {
        return Ok(false);
    }
    h.api_message("You successfully bless the shield using the holy elixir.")?;
    Ok(true)
}

/// The anvil registration's lambda; `used` is the sigil (its id and the
/// event item's amount).
pub fn attach(h: &mut (impl Host + ?Sized), used: (i32, i32)) -> Result<bool> {
    if !h.in_inventory(BLESSED, 1)? {
        h.api_message("You need a blessed spirit shield in order to continue.")?;
        return Ok(true);
    }
    if !h.has_level_dyn(PRAYER, SIGIL_PRAYER)? || !h.has_level_dyn(SMITHING, SIGIL_SMITHING)? {
        h.api_message(&format!(
            "You need a Prayer level of {SIGIL_PRAYER} and a Smithing level of {SIGIL_SMITHING} in order to attach the sigil."
        ))?;
        return Ok(true);
    }
    if !h.in_inventory(HAMMER, 1)? {
        h.api_message("You need a hammer in order to do this.")?;
        return Ok(true);
    }
    h.send_dialogue_options("Combine the two?", &["Yes", "No"])?;
    h.add_sigil_action(used)?;
    Ok(true)
}

/// The anvil lambda's `addDialogueAction` body.
pub fn attach_action(h: &mut (impl Host + ?Sized), used: (i32, i32), button: i32) -> Result<()> {
    if button != 2 {
        return Ok(());
    }
    if h.remove_item_amount(used.0, used.1)? && h.remove_item(BLESSED)? {
        // `SIGILS_SHIELDS_MAP[used.id]!!`.
        let product = SIGILS
            .iter()
            .find(|(sigil, _)| *sigil == used.0)
            .map(|(_, shield)| *shield)
            .ok_or(super::Error::Null)?;
        h.add_item(product, 1)?;
        h.animate(ANIMATION, false)?;
        // `used.name.lowercase(...)`: a null name fails.
        let name = h.item_name(used.0)?.ok_or(super::Error::Null)?;
        h.send_item_dialogue(
            product,
            &format!(
                "You successfully attach the {} to the blessed spirit shield.",
                name.to_lowercase()
            ),
        )?;
        let username = h.username()?;
        // `product.name` in a string template: "null" without one.
        let product_name = h.item_name(product)?.unwrap_or_else(|| "null".into());
        h.send_news(&format!("{username} has just made the {product_name}."))?;
    }
    Ok(())
}
