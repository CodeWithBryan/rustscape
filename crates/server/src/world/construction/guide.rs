//! ConstructionGuideBook: the Construction guide's "read" (8463). On a
//! dev-mode beta world the beta resources are added first (each one the
//! inventory does not hold in that amount); then `storeBookInHouse` and
//! the book's message.
//!
//! Checked by fixtures/construction-house (cases flagged `guide`).
use super::{
    Result,
    furnish::Furnish,
    storage::{self, Storage},
};

pub const CLASS: &str = "content.global.skill.construction.ConstructionGuideBook";
/// The `on(CONSTRUCTION_GUIDE_8463, ITEM, "read")` lambda.
pub const LAMBDA: &str =
    "content.global.skill.construction.ConstructionGuideBook$defineListeners$1";
/// Items.CONSTRUCTION_GUIDE_8463.
pub const CONSTRUCTION_GUIDE: i32 = 8463;
pub const MESSAGE: &str = "Upon reading the book you discover you're supposed to use these resources to test out construction. Report all bugs on the forums.";
/// RESOURCES (id, amount), in order.
pub const RESOURCES: [(i32, i32); 27] = [
    (8794, 1),
    (2347, 1),
    (4819, 500000),
    (4820, 500000),
    (1539, 500000),
    (4821, 500000),
    (4822, 500000),
    (4823, 500000),
    (4824, 500000),
    (961, 500000),
    (8779, 500000),
    (8781, 500000),
    (8783, 500000),
    (8791, 500000),
    (8785, 500000),
    (8787, 500000),
    (8789, 500000),
    (8418, 500000),
    (8420, 500000),
    (8422, 500000),
    (8424, 500000),
    (8426, 500000),
    (8428, 500000),
    (8430, 500000),
    (8432, 500000),
    (8434, 500000),
    (8436, 500000),
];

/// The systems the guide reaches outside the house library.
pub trait Guide: Storage {
    /// `settings!!.isDevMode && settings!!.isBeta`.
    fn dev_beta(&mut self) -> Result<bool>;
    /// `player.inventory.add(item, player)` of a beta resource.
    fn add_resource(&mut self, player: &Self::P, id: i32, amount: i32) -> Result<()>;
}

/// The "read" listener: always true.
pub fn read<H: Guide>(host: &mut H, player: &H::P) -> Result<bool> {
    if host.dev_beta()? {
        for (id, amount) in RESOURCES {
            if !Furnish::contains(host, player, id, amount)? {
                host.add_resource(player, id, amount)?;
            }
        }
    }
    storage::store_book_in_house(host, player, CONSTRUCTION_GUIDE)?;
    host.message(player, MESSAGE)?;
    Ok(true)
}
