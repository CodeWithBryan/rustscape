//! `TalismanEnchantingListener`: a talisman, a silver tiara or a
//! runecrafting staff used on an altar binds the talisman into the altar's
//! tiara or talisman staff.
use super::{ALTARS, Altar, Host, Result, ruins::Script};

pub const LISTENER_CLASS: &str = "content.global.skill.runecrafting.TalismanEnchantingListener";
/// `Items.TIARA_5525`, `Items.RUNECRAFTING_STAFF_13629`.
pub const TIARA: i32 = 5525;
pub const STAFF: i32 = 13629;
/// `ANIMATION` (791, HIGH) and `GRAPHICS` (186, 100).
pub const ANIMATION: i32 = 791;
pub const GRAPHICS: (i32, i32) = (186, 100);
/// `Skills.RUNECRAFTING`.
const RUNECRAFTING: i32 = 20;
/// `FaladorAchievementDiary.EasyTasks.MAKE_AIR_TIARA`,
/// `VarrockAchivementDiary.MediumTasks.CRAFT_EARTH_TIARA`.
pub const MAKE_AIR_TIARA: i32 = 11;
pub const CRAFT_EARTH_TIARA: i32 = 11;
pub const OPTIONS_TITLE: &str = "Do you want to enchant a tiara or staff?";
pub const OPTIONS: [&str; 2] = ["Tiara.", "Staff."];

/// One `onUseWith(SCENERY, [talisman, TIARA, STAFF], altar.objectId)` of
/// `defineListeners`, in `Altar.values()` order (an altar without a
/// talisman registers nothing).
pub fn registrations() -> Vec<(&'static Altar, [i32; 3])> {
    ALTARS
        .iter()
        .filter_map(|altar| Some((altar, [altar.talisman()?.item, TIARA, STAFF])))
        .collect()
}

/// The registered lambda: `used` on `altar`'s object.
pub fn handle_use<H: Host + ?Sized>(h: &mut H, altar: &'static Altar, used: i32) -> Result<bool> {
    let talisman = altar.talisman().map(|t| t.item);
    if Some(used) == talisman {
        handle_talisman_use(h, altar)?;
    } else if used == TIARA {
        enchant_talisman(h, altar, true)?;
    } else if used == STAFF {
        enchant_talisman(h, altar, false)?;
    }
    Ok(true)
}

/// `handleTalismanUse`: the tiara-or-staff options and their action.
fn handle_talisman_use<H: Host + ?Sized>(h: &mut H, altar: &'static Altar) -> Result<()> {
    h.send_dialogue_options(OPTIONS_TITLE, &OPTIONS)?;
    h.add_dialogue_action(altar)
}

/// The dialogue action `handleTalismanUse` adds: button 2 the tiara, 3 the
/// staff, anything else nothing.
pub fn dialogue_action<H: Host + ?Sized>(
    h: &mut H,
    altar: &'static Altar,
    button: i32,
) -> Result<()> {
    match button {
        2 => enchant_talisman(h, altar, true),
        3 => enchant_talisman(h, altar, false),
        _ => Ok(()),
    }
}

/// `checkRequirements(player, isTiara, talismanId, consumedBaseId)`.
fn check_requirements<H: Host + ?Sized>(
    h: &mut H,
    tiara: bool,
    talisman: i32,
    base: i32,
) -> Result<bool> {
    if !h.in_inventory(talisman, 1)? {
        h.send_dialogue("You don't have the required talisman.")?;
        return Ok(false);
    }
    if !h.in_inventory(base, 1)? {
        let what = if tiara {
            "silver tiara"
        } else {
            "talisman staff"
        };
        h.send_dialogue(&format!("You need a {what}."))?;
        return Ok(false);
    }
    Ok(true)
}

/// `enchantTalisman(player, altar, isTiara)`.
fn enchant_talisman<H: Host + ?Sized>(h: &mut H, altar: &'static Altar, tiara: bool) -> Result<()> {
    let talisman = altar.talisman().map(|t| t.item);
    let base = if tiara { TIARA } else { STAFF };
    let result = if tiara {
        altar.tiara().map(|t| t.item)
    } else {
        altar.staff().map(|s| s.item)
    };
    let (Some(_), Some(talisman)) = (result, talisman) else {
        return Ok(());
    };
    if !check_requirements(h, tiara, talisman, base)? {
        return Ok(());
    }
    h.queue_script(0, "SOFT", Script::Enchant { altar, tiara })
}

/// The queued script's body at `counter`.
pub fn script<H: Host + ?Sized>(
    h: &mut H,
    altar: &'static Altar,
    tiara: bool,
    counter: i32,
) -> Result<bool> {
    h.lock(3)?;
    match counter {
        0 => {
            h.visualize(ANIMATION, "HIGH", GRAPHICS.0, GRAPHICS.1)?;
            let kind = if tiara { "tiara" } else { "staff" };
            h.message(&format!(
                "You bind the power of the talisman into your {kind}."
            ))?;
            h.delay_script(2)
        }
        1 => {
            let talisman = altar.talisman().map(|t| t.item).ok_or(super::Error::Null)?;
            let base = if tiara { TIARA } else { STAFF };
            let (result, exp) = if tiara {
                let made = altar.tiara().ok_or(super::Error::Null)?;
                (made.item, made.experience)
            } else {
                (altar.staff().ok_or(super::Error::Null)?.item, 0.0)
            };
            if h.remove_item(base, 1)? && h.remove_item(talisman, 1)? {
                h.add_item(result, 1)?;
                h.reward_xp(RUNECRAFTING, exp)?;
                if tiara && altar.name == "AIR" {
                    h.finish_task("FALADOR", 0, MAKE_AIR_TIARA)?;
                }
                if tiara && altar.name == "EARTH" {
                    h.finish_task("VARROCK", 1, CRAFT_EARTH_TIARA)?;
                }
            }
            h.delay_script(1)
        }
        _ => h.stop_executing(),
    }
}
