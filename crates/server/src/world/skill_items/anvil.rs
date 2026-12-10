//! The two dialogue plugins SmithingPlugin opens at an anvil:
//! `content.global.skill.smithing.DragonShieldDialogue` (key 82127843: the
//! dragon square shield's halves, the draconic visage on an anti-dragon
//! shield) and `content.region.asgarnia.trollheim.handlers.gwd.GodswordDialogue`
//! (key 62362: the godsword blade and its shards).
//!
//! Each plugin's `open` and `handle` take the plugin's `stage` (and the
//! godsword's `used` field) as state the caller keeps; the arguments are
//! `open`'s `Object...` as boxed integers (`None` a null).
use super::{Error, Host, Result, SMITHING};

/// The plugins' classes and keys.
pub const SHIELD_CLASS: &str = "content.global.skill.smithing.DragonShieldDialogue";
pub const SHIELD_KEY: i32 = 82127843;
pub const GODSWORD_CLASS: &str = "content.region.asgarnia.trollheim.handlers.gwd.GodswordDialogue";
pub const GODSWORD_KEY: i32 = 62362;

const HAMMER: i32 = 2347;
const SHIELD_LEFT: i32 = 2366;
const SHIELD_RIGHT: i32 = 2368;
const ANTI_DRAGON: i32 = 1540;
const VISAGE: i32 = 11286;
const DRAGON_SQ: i32 = 1187;
const DRAGONFIRE: i32 = 11284;
/// GodswordDialogue's `ANIMATION` and DragonShieldDialogue's animation.
pub const ANIMATION: i32 = 898;
/// GodswordDialogue's `BLADE`.
pub const BLADE: i32 = 11690;

/// `(int) args[i]`.
fn int_arg(args: &[Option<i32>], i: usize) -> Result<i32> {
    args.get(i).ok_or(Error::Index)?.ok_or(Error::Null)
}

/// DragonShieldDialogue's `open(args...)`.
pub fn shield_open(
    h: &mut (impl Host + ?Sized),
    args: &[Option<i32>],
    stage: &mut i32,
) -> Result<bool> {
    if !h.in_inventory(HAMMER, 1)? && !h.perk_active("BAREFISTED_SMITHING")? {
        // No return: the dialogue goes on.
        h.send_dialogue(&["You need a hammer to work the metal with."])?;
    }
    let kind = int_arg(args, 0)?;
    if kind == 1 {
        if !(h.in_inventory(SHIELD_RIGHT, 1)? && h.in_inventory(SHIELD_LEFT, 1)?) {
            h.send_dialogue(&["You need the other half of the shield."])?;
            return Ok(false);
        }
        h.send_dialogue(&[
            "You set to work trying to fix the ancient shield. It's seen some",
            "heavy action and needs some serious work doing to it.",
        ])?;
        *stage = 0;
    } else {
        if !h.in_inventory(ANTI_DRAGON, 1)? {
            h.send_dialogue(&["You need an anti-dragon shield to attach the visage to."])?;
            return Ok(false);
        }
        if !h.in_inventory(VISAGE, 1)? {
            h.send_dialogue(&["You don't have anything you could attach to the shield."])?;
            return Ok(false);
        }
        h.send_dialogue(&[
            "You set to work, trying to attach the ancient draconic",
            "visage to your anti-dragonbreath shield. It's not easy to",
            "work with the ancient artifact and it takes all of your",
            "skills as a master smith.",
        ])?;
        *stage = 10;
    }
    Ok(true)
}

/// DragonShieldDialogue's `handle(interfaceId, buttonId)`.
pub fn shield_handle(h: &mut (impl Host + ?Sized), stage: &mut i32) -> Result<bool> {
    match *stage {
        0 => {
            h.lock(5)?;
            h.animate(ANIMATION, false)?;
            if h.remove_item(SHIELD_RIGHT)? && h.remove_item(SHIELD_LEFT)? {
                h.send_dialogue(&[
                    "Even for an experienced armourer it is not an easy task, but",
                    "eventually it is ready. You have restored the dragon square shield to",
                    "its former glory.",
                ])?;
                h.add_item(DRAGON_SQ, 1)?;
                h.reward_xp(SMITHING, 75.0)?;
            }
            *stage = 1;
        }
        1 => h.end()?,
        10 => {
            h.lock(5)?;
            h.animate(ANIMATION, false)?;
            if h.remove_item(ANTI_DRAGON)? && h.remove_item(VISAGE)? {
                h.send_dialogue(&[
                    "Even for an experienced armourer it is not an easy task, but",
                    "eventually it is ready. You have crafted the",
                    "draconic visage and anti-dragonbreath shield into a",
                    "dragonfire shield.",
                ])?;
                h.add_item(DRAGONFIRE, 1)?;
                h.reward_xp(SMITHING, 2000.0)?;
            }
            *stage = 1;
        }
        _ => {}
    }
    Ok(true)
}

/// GodswordDialogue's `open(args...)`: `used = (int) args[0]`.
pub fn godsword_open(
    h: &mut (impl Host + ?Sized),
    args: &[Option<i32>],
    used: &mut i32,
) -> Result<bool> {
    *used = int_arg(args, 0)?;
    h.send_dialogue(&["You set to work, trying to fix the ancient sword."])?;
    Ok(true)
}

const DONE: [&str; 2] = [
    "Even for an experienced smith it is not an easy task, but eventually",
    "it is done.",
];

/// GodswordDialogue's `handle(interfaceId, buttonId)`.
pub fn godsword_handle(h: &mut (impl Host + ?Sized), used: i32, stage: &mut i32) -> Result<bool> {
    match *stage {
        0 => {
            let mut pass_blade = true;
            let mut remove = -1;
            if used == 11692 && h.contains(11710, 1)? {
                pass_blade = false;
                remove = 11710;
            }
            if used == 11710 && h.contain_items(&[11692])? {
                pass_blade = false;
                remove = 11692;
            }
            if used == 11688 && h.contains(11712, 1)? {
                pass_blade = false;
                remove = 11712;
            }
            if used == 11712 && h.contain_items(&[11688])? {
                pass_blade = false;
                remove = 11688;
            }
            if used == 11686 && h.contains(11714, 1)? {
                pass_blade = false;
                remove = 11714;
            }
            if used == 11714 && h.contain_items(&[11686])? {
                pass_blade = false;
                remove = 11686;
            }
            if !pass_blade {
                if h.remove(used, 1)? && h.remove(remove, 1)? {
                    h.player_lock(5)?;
                    h.player_animate(ANIMATION)?;
                    h.send_dialogue(&DONE)?;
                    h.add_experience(SMITHING, 100.0, Some(true))?;
                    h.add(BLADE, 1)?;
                }
                return Ok(true);
            }
            let mut base = -1;
            if used == 11710 {
                if h.contains(11712, 1)? {
                    base = 11712;
                } else if h.contains(11714, 1)? {
                    base = 11714;
                }
            }
            if used == 11712 {
                if h.contains(11710, 1)? {
                    base = 11710;
                } else if h.contains(11714, 1)? {
                    base = 11714;
                }
            }
            if used == 11714 {
                if h.contains(11712, 1)? {
                    base = 11712;
                } else if h.contains(11710, 1)? {
                    base = 11710;
                }
            }
            if base == -1 {
                h.end()?;
                h.message("You didn't have all the required items.")?;
                return Ok(true);
            }
            if h.remove(used, 1)? && h.remove(base, 1)? {
                let mut shard = -1;
                if used == 11710 && base == 11712 || used == 11712 && base == 11710 {
                    shard = 11686;
                } else if used == 11710 && base == 11714 || used == 11714 && base == 11710 {
                    shard = 11688;
                }
                if used == 11712 && base == 11714 || used == 11714 && base == 11712 {
                    shard = 11692;
                }
                h.player_lock(5)?;
                h.player_animate(ANIMATION)?;
                h.send_dialogue(&DONE)?;
                h.add_experience(SMITHING, 100.0, None)?;
                h.add(shard, 1)?;
            }
            *stage = 1;
        }
        1 => h.end()?,
        _ => {}
    }
    Ok(true)
}
