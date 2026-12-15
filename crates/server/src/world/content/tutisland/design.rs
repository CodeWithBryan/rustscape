//! `CharacterDesign` (content/region/misc/tutisland/handlers/iface): the
//! design interface (771) stage 0 opens, and its buttons
//! (`CharacterDesignInterface` sends each to `handleButtons`).
//! `CharacterDesign.reopen` (no caller among the ported classes) and the
//! class's unused `STARTER_PACK`/`STARTER_BANK` are not ported.
use super::TutorialHost;
use crate::world::{
    content::{self, Attr},
    dialogue::{self as d, NodeHandle, Result},
    dialogue_dsl::{self, CloseEvent},
};

/// The design interface.
pub const IFACE: i32 = 771;
/// The attribute its close event reads.
pub const ACCEPTED: &str = "char-design:accepted";

const MALE_LOOKS: [&[i32]; 7] = [
    &[
        0, 1, 2, 3, 4, 5, 6, 7, 8, 91, 92, 93, 94, 95, 96, 97, 261, 262, 263, 264, 265, 266, 267,
        268,
    ],
    &[
        10, 11, 12, 13, 14, 15, 16, 17, 98, 99, 100, 101, 102, 103, 104, 305, 306, 307, 308,
    ],
    &[18, 19, 20, 21, 22, 23, 24, 25, 111, 112, 113, 114, 115, 116],
    &[26, 27, 28, 29, 30, 31, 105, 106, 107, 108, 109, 110],
    &[33, 34, 84, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126],
    &[36, 37, 38, 39, 40, 85, 86, 87, 88, 89, 90],
    &[42, 43],
];
const FEMALE_LOOKS: [&[i32]; 7] = [
    &[
        45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 135, 136, 137, 138, 139, 140, 141, 142, 143, 144,
        145, 146, 269, 270, 271, 272, 273, 274, 275, 276, 277, 278, 279, 280,
    ],
    &[1000],
    &[56, 57, 58, 59, 60, 153, 154, 155, 156, 157, 158],
    &[61, 62, 63, 64, 65, 147, 148, 149, 150, 151, 152],
    &[
        67, 68, 127, 159, 160, 161, 162, 163, 164, 165, 166, 167, 168,
    ],
    &[
        70, 71, 72, 73, 74, 75, 76, 77, 128, 129, 130, 131, 132, 133, 134,
    ],
    &[79, 80],
];
const HAIR_COLORS: [i32; 25] = [
    20, 19, 10, 18, 4, 5, 15, 7, 0, 6, 21, 9, 22, 17, 8, 16, 11, 24, 23, 3, 2, 1, 14, 13, 12,
];
const TORSO_COLORS: [i32; 29] = [
    24, 23, 2, 22, 12, 11, 6, 19, 4, 0, 9, 13, 25, 8, 15, 26, 21, 7, 20, 14, 10, 28, 27, 3, 5, 18,
    17, 1, 16,
];
const LEG_COLORS: [i32; 29] = [
    26, 24, 23, 3, 22, 13, 12, 7, 19, 5, 1, 10, 14, 25, 9, 0, 21, 8, 20, 15, 11, 28, 27, 4, 6, 18,
    17, 2, 16,
];
const FEET_COLORS: [i32; 6] = [0, 1, 2, 3, 4, 5];
const SKIN_COLORS: [i32; 8] = [7, 6, 5, 4, 3, 2, 1, 0];
/// `getAppearanceCache().length`.
const PARTS: i32 = 7;

/// `player.getAttribute(key, default)` as a Boolean.
fn attr_bool<H: TutorialHost>(h: &mut H, p: &NodeHandle, key: &str, default: bool) -> Result<bool> {
    match content::Services::attribute(h, p, key)? {
        None => Ok(default),
        Some(Attr::Bool(b)) => Ok(b),
        Some(_) => Err(d::Error::Cast),
    }
}

/// `(int) player.getAttribute(key, default)`.
fn attr_int<H: TutorialHost>(h: &mut H, p: &NodeHandle, key: &str, default: i32) -> Result<i32> {
    match content::Services::attribute(h, p, key)? {
        None => Ok(default),
        Some(Attr::Int(v)) => Ok(v),
        Some(_) => Err(d::Error::Cast),
    }
}

fn set<H: TutorialHost>(h: &mut H, p: &NodeHandle, key: &str, value: Attr) -> Result<()> {
    content::Services::put_attribute(h, p, key, value)
}

/// `CharacterDesign.open(player)`.
pub fn open<H: TutorialHost>(h: &mut H, p: &NodeHandle) -> Result<()> {
    h.tutorial_unlock(p)?;
    content::Services::remove_attribute_key(h, p, ACCEPTED)?;
    let dispatch = d::Host::dispatch(h, p)?;
    d::Host::send_player_on_interface(h, dispatch, IFACE, 79)?;
    let dispatch = d::Host::dispatch(h, p)?;
    d::Host::send_animation_interface(h, dispatch, 9806, IFACE, 79)?;
    let male = h.tutorial_gender_male(p)?;
    h.tutorial_change_gender(p, male)?;
    if let Some(c) = h.tutorial_open_component(p, IFACE)? {
        dialogue_dsl::Host::set_close_event(h, &c, CloseEvent::DesignAccepted)?;
    }
    reset(h, p)?;
    for child in [22, 92, 97] {
        let dispatch = d::Host::dispatch(h, p)?;
        d::Host::send_interface_config(h, dispatch, IFACE, child, false)?;
    }
    let male = h.tutorial_appearance_male(p)?;
    content::Services::set_varp(h, p, 1262, i32::from(male), false)
}

/// `CharacterDesign.handleButtons(player, buttonId)`.
pub fn handle_buttons<H: TutorialHost>(h: &mut H, p: &NodeHandle, button: i32) -> Result<bool> {
    match button {
        37 | 40 => h.tutorial_toggle_mouse_button(p)?,
        92 | 93 => change_look(h, p, 0, button == 93)?,
        97 | 98 => change_look(h, p, 1, button == 98)?,
        341 | 342 => change_look(h, p, 2, button == 342)?,
        345 | 346 => change_look(h, p, 3, button == 346)?,
        349 | 350 => change_look(h, p, 4, button == 350)?,
        353 | 354 => change_look(h, p, 5, button == 354)?,
        357 | 358 => change_look(h, p, 6, button == 358)?,
        49 | 52 => change_gender(h, p, button == 49)?,
        321 => {
            randomize(h, p, false)?;
            return Ok(true);
        }
        169 => {
            randomize(h, p, true)?;
            return Ok(true);
        }
        362 => {
            confirm(h, p, true)?;
            return Ok(true);
        }
        _ => {}
    }
    if (100..=124).contains(&button) {
        change_color(h, p, 0, &HAIR_COLORS, 100, button)?;
    }
    if (189..=217).contains(&button) {
        change_color(h, p, 2, &TORSO_COLORS, 189, button)?;
    }
    if (248..=276).contains(&button) {
        change_color(h, p, 5, &LEG_COLORS, 248, button)?;
    }
    if (307..=312).contains(&button) {
        change_color(h, p, 6, &FEET_COLORS, 307, button)?;
    }
    if (151..=158).contains(&button) {
        change_color(h, p, 4, &SKIN_COLORS, 158, button)?;
    }
    Ok(false)
}

fn change_gender<H: TutorialHost>(h: &mut H, p: &NodeHandle, male: bool) -> Result<()> {
    set(h, p, "male", Attr::Bool(male))?;
    content::Services::set_varp(h, p, 1262, i32::from(male), false)?;
    let (a, b) = if male { (1, 0) } else { (0, 1) };
    content::Services::set_varbit(h, p, 5008, a, false)?;
    content::Services::set_varbit(h, p, 5009, b, false)?;
    reset(h, p)
}

fn change_look<H: TutorialHost>(
    h: &mut H,
    p: &NodeHandle,
    index: i32,
    increment: bool,
) -> Result<()> {
    let first = format!("first-click:{index}");
    if index < 2 && !attr_bool(h, p, &first, false)? {
        return set(h, p, &first, Attr::Bool(true));
    }
    let current = attr_int(h, p, &format!("look:{index}"), 0)?;
    let value = value(h, p, "look", index, current, increment)?;
    set(h, p, &format!("look-val:{index}"), Attr::Int(value))
}

/// `array[Math.abs(buttonId - startId)]` (an index past the array is an
/// ArrayIndexOutOfBoundsException).
fn change_color<H: TutorialHost>(
    h: &mut H,
    p: &NodeHandle,
    index: i32,
    array: &[i32],
    start: i32,
    button: i32,
) -> Result<()> {
    let at = button.wrapping_sub(start).wrapping_abs();
    let colour = usize::try_from(at)
        .ok()
        .and_then(|i| array.get(i))
        .copied()
        .ok_or(d::Error::Index)?;
    set(h, p, &format!("color-val:{index}"), Attr::Int(colour))
}

fn reset<H: TutorialHost>(h: &mut H, p: &NodeHandle) -> Result<()> {
    for i in 0..PARTS {
        for key in ["look", "look-val", "color-val"] {
            content::Services::remove_attribute_key(h, p, &format!("{key}:{i}"))?;
        }
    }
    content::Services::remove_attribute_key(h, p, "first-click:0")?;
    content::Services::remove_attribute_key(h, p, "first-click:1")
}

/// `CharacterDesign.randomize(player, head)`.
pub fn randomize<H: TutorialHost>(h: &mut H, p: &NodeHandle, head: bool) -> Result<()> {
    if head {
        let up = content::random_below(h, 2)? == 1;
        change_look(h, p, 0, up)?;
        let up = content::random_below(h, 2)? == 1;
        change_look(h, p, 1, up)?;
        let b = content::random_between(h, 100, 124)?;
        change_color(h, p, 0, &HAIR_COLORS, 100, b)?;
        let b = content::random_between(h, 158, 151)?;
        change_color(h, p, 4, &SKIN_COLORS, 158, b)?;
    } else {
        for i in 0..PARTS {
            let up = content::random_below(h, 2)? == 1;
            change_look(h, p, i, up)?;
        }
        let b = content::random_between(h, 189, 217)?;
        change_color(h, p, 2, &TORSO_COLORS, 189, b)?;
        let b = content::random_between(h, 248, 276)?;
        change_color(h, p, 5, &LEG_COLORS, 248, b)?;
        let b = content::random_between(h, 307, 312)?;
        change_color(h, p, 6, &FEET_COLORS, 307, b)?;
    }
    confirm(h, p, false)
}

/// `confirm(player, close)`: accepted and closed (with `close`), then the
/// gender, each part's look and colour and the appearance's sync.
fn confirm<H: TutorialHost>(h: &mut H, p: &NodeHandle, close: bool) -> Result<()> {
    if close {
        set(h, p, ACCEPTED, Attr::Bool(true))?;
        h.tutorial_close_interface(p)?;
    }
    let male = h.tutorial_appearance_male(p)?;
    let male = attr_bool(h, p, "male", male)?;
    h.tutorial_set_gender(p, male)?;
    for i in 0..PARTS {
        let look = h.tutorial_look(p, i)?;
        let look = attr_int(h, p, &format!("look-val:{i}"), look)?;
        h.tutorial_change_look(p, i, look)?;
        let colour = h.tutorial_color(p, i)?;
        let colour = attr_int(h, p, &format!("color-val:{i}"), colour)?;
        h.tutorial_change_color(p, i, colour)?;
    }
    h.tutorial_appearance_sync(p)
}

/// `getValue(player, key, index, currentIndex, increment)`: the next or
/// previous look of the part (wrapping), its index kept under `key:index`;
/// an artificial player's head and jaw are drawn at random.
fn value<H: TutorialHost>(
    h: &mut H,
    p: &NodeHandle,
    key: &str,
    index: i32,
    current: i32,
    increment: bool,
) -> Result<i32> {
    let male = h.tutorial_appearance_male(p)?;
    let male = attr_bool(h, p, "male", male)?;
    let array = if male { MALE_LOOKS } else { FEMALE_LOOKS }[index as usize];
    let len = array.len() as i32;
    let at = |i: i32| {
        usize::try_from(i)
            .ok()
            .and_then(|i| array.get(i))
            .copied()
            .ok_or(d::Error::Index)
    };
    let (val, current) = if h.tutorial_is_artificial(p)? && index <= 1 {
        let current = content::random_below(h, len - 1)?;
        (at(current)?, current)
    } else if increment && current + 1 > len - 1 {
        (at(0)?, 0)
    } else if !increment && current - 1 < 0 {
        (at(len - 1)?, len - 1)
    } else if increment {
        (at(current + 1)?, current + 1)
    } else {
        (at(current - 1)?, current - 1)
    };
    set(h, p, &format!("{key}:{index}"), Attr::Int(current))?;
    Ok(val)
}
