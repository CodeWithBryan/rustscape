//! `GraniteSplittingPlugin`: a chisel used on 2kg or 5kg granite.
use super::{Host, Result};

/// The class name.
pub const CLASS: &str = "content.global.handlers.item.withitem.GraniteSplittingPlugin";
/// `super(1755)`: the chisel.
pub const ALLOWED: [i32; 1] = [1755];
/// The granite: 500g, 2kg (`TWO_KG`) and 5kg (`FIVE_KG`), the keys of the
/// two `addHandler` calls (2kg first).
pub const GRANITE_500G: i32 = 6979;
pub const GRANITE_2KG: i32 = 6981;
pub const GRANITE_5KG: i32 = 6983;
pub const KEYS: [i32; 2] = [GRANITE_2KG, GRANITE_5KG];

const NO_ROOM: &str = "You need four inventory slots to split this.";

/// `handle(event)` with the used item's id. Always true.
pub fn handle(h: &mut (impl Host + ?Sized), used: i32) -> Result<bool> {
    if used == GRANITE_2KG {
        if h.free_slots()? < 4 {
            h.message(NO_ROOM)?;
        } else if h.remove(GRANITE_2KG, 1)? {
            h.add(GRANITE_500G, 4)?;
            h.message("You chisel the 2kg granite into four smaller pieces.")?;
        }
    }
    if used == GRANITE_5KG {
        if h.free_slots()? < 4 {
            h.message(NO_ROOM)?;
        } else if h.remove(GRANITE_5KG, 1)? {
            h.add(GRANITE_2KG, 2)?;
            h.add(GRANITE_500G, 2)?;
            h.message("You chisel the 5kg granite into four smaller pieces.")?;
        }
    }
    Ok(true)
}
