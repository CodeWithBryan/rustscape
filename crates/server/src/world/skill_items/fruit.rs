//! `content.global.handlers.item.withitem.FruitCutting`: the
//! `FruitCuttingListener` (a fruit used with the knife) and its
//! `FruitCuttingDialogue`, a DialogueFile whose first stage cuts a banana
//! at once and otherwise sends interface 140 (slice or dice) and acts on
//! its buttons 1 and 2.
//!
//! The dialogue never changes its stage: every handle of the open file
//! resends the interface (and reopens it) before acting on the button, and
//! after a cut the file stays open, so a later button cuts again.
use super::{Host, Result};

pub const CLASS: &str = "content.global.handlers.item.withitem.FruitCuttingListener";
pub const DIALOGUE_CLASS: &str = "content.global.handlers.item.withitem.FruitCuttingDialogue";

/// `Items.KNIFE_946`.
pub const KNIFE: i32 = 946;
/// The dialogue's `Animation(1192)`.
pub const ANIM: i32 = 1192;
/// The slice-or-dice interface.
pub const INTERFACE: i32 = 140;
/// `START_DIALOGUE`.
pub const START_DIALOGUE: i32 = 0;

/// `Fruit`: (fruit, chunk or -1, slice id, slice amount), in the enum's
/// order (`Fruit.cutable`).
pub const FRUITS: [(i32, i32, i32, i32); 5] = [
    (2114, 2116, 2118, 4),
    (1963, -1, 3162, 1),
    (2102, 2104, 2106, 1),
    (2120, 2122, 2124, 1),
    (2108, 2110, 2112, 1),
];

/// `Fruit.cutable`.
pub fn cutable() -> [i32; 5] {
    FRUITS.map(|f| f.0)
}

/// `FruitCuttingDialogue(fruit, chunk, slice)`'s fields.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dialogue {
    pub fruit: i32,
    pub chunk: i32,
    /// The slice item's (id, amount).
    pub slice: (i32, i32),
}

/// The listener's `onUseWith(ITEM, Fruit.cutable, KNIFE)` lambda: `used`
/// is the event's used item. `forChunkId`/`forSliceId` are `!!` on the
/// enum's maps (an id of no fruit throws; the registry only passes the
/// cutable ones).
pub fn use_with(h: &mut (impl Host + ?Sized), used: i32) -> Result<bool> {
    let row = FRUITS
        .iter()
        .find(|f| f.0 == used)
        .ok_or(super::Error::Null)?;
    h.open_fruit_dialogue(Dialogue {
        fruit: used,
        chunk: row.1,
        slice: (row.2, row.3),
    })?;
    Ok(true)
}

/// `getItemName(id).lowercase()`: a null name throws.
fn lower(h: &mut (impl Host + ?Sized), id: i32) -> Result<String> {
    Ok(h.item_name(id)?.ok_or(super::Error::Null)?.to_lowercase())
}

/// `FruitCuttingDialogue.handle(componentID, buttonID)` at `stage`.
pub fn handle(h: &mut (impl Host + ?Sized), d: &Dialogue, stage: i32, button: i32) -> Result<()> {
    if stage != START_DIALOGUE {
        return Ok(());
    }
    if d.chunk == -1 {
        if h.remove_item(d.fruit)? && h.add_item(d.slice.0, 1)? {
            h.animate(ANIM, true)?;
            let name = lower(h, d.fruit)?;
            h.api_message(&format!("You deftly chop the {name} into slices."))?;
        }
        return Ok(());
    }
    h.send_string("Would you like to...", INTERFACE, 4)?;
    h.send_item_on_interface(INTERFACE, 6, d.chunk, 1)?;
    h.send_item_on_interface(INTERFACE, 5, d.slice.0, 1)?;
    let name = lower(h, d.fruit)?;
    h.send_string(&format!("Slice the {name}"), INTERFACE, 2)?;
    let name = lower(h, d.fruit)?;
    h.send_string(&format!("Dice the {name}"), INTERFACE, 3)?;
    h.open_interface(INTERFACE)?;
    match button {
        1 => {
            h.close_interfaces()?;
            if h.remove_item(d.fruit)? && h.add_item(d.slice.0, d.slice.1)? {
                h.animate(ANIM, true)?;
                let name = lower(h, d.fruit)?;
                h.api_message(&format!("You cut the {name} into slices."))?;
            }
        }
        2 => {
            h.close_interfaces()?;
            if h.remove_item(d.fruit)? && h.add_item(d.chunk, 1)? {
                h.animate(ANIM, true)?;
                let name = lower(h, d.fruit)?;
                h.api_message(&format!("You cut the {name} into chunks."))?;
            }
        }
        _ => {}
    }
    Ok(())
}
