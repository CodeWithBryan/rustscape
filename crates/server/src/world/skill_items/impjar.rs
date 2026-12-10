//! `ImpJarCreatePlugin`: anchovy oil, imp repellent, the lamp oil still
//! (lamp oil, refined repellent, filled lamps) and the impling jar.
//!
//! An event item is passed as its (id, amount, slot); the still's varp 425
//! is the host's.
use super::{Host, Result};

pub const CLASS: &str = "content.global.handlers.item.withitem.ImpJarCreatePlugin";
/// `super(...)`: the allowed nodes.
pub const ALLOWED: [i32; 9] = [6097, 11264, 1939, 4525, 4535, 4546, 4700, 11262, 10012];
/// `FLOWERS`.
pub const FLOWERS: [i32; 20] = [
    2460, 2461, 2462, 2463, 2464, 2465, 2466, 2467, 2468, 2469, 2470, 2471, 2472, 2473, 2474, 2475,
    2476, 2477, 6010, 6012,
];
/// The anchovy paste (an `addHandler` key), the anchovy oil, the vial.
pub const ANCHOVY_PASTE: i32 = 11266;
pub const ANCHOVY_OIL: i32 = 11264;
pub const VIAL: i32 = 229;
/// The still's wrapper (whose children are keyed) and the still itself.
pub const STILL_WRAPPER: i32 = 5908;
pub const STILL: i32 = 5909;
/// The still's varp: 0 empty, 32 lamp oil, 64 imp repellent.
pub const STILL_VARP: i32 = 425;
/// The swamp tar, the imp repellent, the butterfly jar, the impling jar.
pub const SWAMP_TAR: i32 = 1939;
pub const REPELLENT: i32 = 11262;
pub const BUTTERFLY_JAR: i32 = 10012;
pub const IMPLING_JAR: i32 = 11260;

/// What the event was used with.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum With {
    /// A scenery (`instanceof Scenery`).
    Scenery,
    /// An item: (id, amount, slot).
    Item((i32, i32, i32)),
}

/// `handle(event)`: `used` is the event's used item. Always true.
pub fn handle(h: &mut (impl Host + ?Sized), used: (i32, i32, i32), with: With) -> Result<bool> {
    let with = match with {
        With::Scenery => {
            let id = used.0;
            if (4525..=4700).contains(&id)
                || id == SWAMP_TAR
                || id == REPELLENT
                || id == BUTTERFLY_JAR
            {
                fill_oil_still(h, used)?;
            }
            return Ok(true);
        }
        With::Item(with) => with,
    };
    if with.0 == 6097 {
        make_oil(h)?;
    } else if used.0 == ANCHOVY_OIL {
        make_repellent(h, used, with)?;
    }
    Ok(true)
}

fn fill_oil_still(h: &mut (impl Host + ?Sized), used: (i32, i32, i32)) -> Result<()> {
    let config = h.get_varp(STILL_VARP)?;
    if used.0 == REPELLENT || used.0 == BUTTERFLY_JAR {
        if config == 0 && used.0 == REPELLENT {
            h.replace_slot(VIAL, used.2)?;
            h.send_message("You refine some imp repellent.")?;
            h.set_varp(STILL_VARP, 64, true)?;
            return Ok(());
        } else if config == 32 {
            h.send_message("There is already lamp oil in the still.")?;
            return Ok(());
        } else if config == 64 {
            if used.0 == REPELLENT {
                h.send_message("There is already imp repellent in the still.")?;
            } else {
                h.replace_slot(IMPLING_JAR, used.2)?;
                h.set_varp(STILL_VARP, 0, true)?;
                h.send_message("You turn the butterfly jar into an impling jar.")?;
            }
            return Ok(());
        }
        h.send_message("There is no refined imp repellent in the still.")?;
        return Ok(());
    }
    if config == 64 {
        h.send_message("There is already imp repellent in the still.")?;
        return Ok(());
    }
    if config == 32 && used.0 == SWAMP_TAR {
        h.send_message("There is already lamp oil in the still.")?;
        return Ok(());
    }
    if used.0 == SWAMP_TAR {
        if h.remove(SWAMP_TAR, 1)? {
            h.set_varp(STILL_VARP, 32, true)?;
            h.send_message("You refine some swamp tar into lamp oil.")?;
        }
    } else if config == 0 {
        h.send_message("There is no oil in the still.")?;
    } else if h.contains(4525, 1)?
        || h.contains(4535, 1)?
        || h.contains(4546, 1)?
        || h.contains(4700, 1)?
    {
        let replace = match used.0 {
            4525 => 4522,
            4535 => 4537,
            4546 => 4548,
            _ => 4701,
        };
        h.replace_slot(replace, used.2)?;
        h.set_varp(STILL_VARP, 0, true)?;
        h.send_message("You fill the item with oil.")?;
    }
    Ok(())
}

fn make_repellent(
    h: &mut (impl Host + ?Sized),
    oil: (i32, i32, i32),
    with: (i32, i32, i32),
) -> Result<()> {
    if FLOWERS.contains(&with.0) && h.remove(with.0, with.1)? {
        h.replace_slot(REPELLENT, oil.2)?;
        h.send_message(
            "You mix the flower petals with the anchovy oil to make a very strange-smelling concoction.",
        )?;
    }
    Ok(())
}

fn make_oil(h: &mut (impl Host + ?Sized)) -> Result<()> {
    if !h.contains(VIAL, 1)? {
        h.send_message("You need an empty vial to put your anchovy oil into.")?;
        return Ok(());
    }
    if !h.contains(ANCHOVY_PASTE, 8)? {
        h.send_message("You need 8 anchovy paste's in order to make anchovy oil.")?;
        return Ok(());
    }
    if h.remove_items(&[(ANCHOVY_PASTE, 8), (VIAL, 1)])? {
        h.add(ANCHOVY_OIL, 1)?;
    }
    Ok(())
}
