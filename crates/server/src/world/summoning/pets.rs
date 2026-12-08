//! The pet plugins of content/global/skill/summoning/familiar:
//! `FamiliarFeedPlugin` (food used on a pet) and `FamiliarItemOptionPlugin`
//! (a pet item's "drop" and "release"). Their registrations, as the
//! constructors and `newInstance` make them, and their `handle` bodies; the
//! manager's `eat` and `summon` are `world::familiars`, reached through
//! [`Host`].
//!
//! Differential corpus: `fixtures/summoning` (oracle/summoning, the pet
//! cases at its end), replayed by `tests/summoning.rs`. See
//! docs/summoning.md.
use crate::world::familiars::pets::PETS;

/// The failure classes the corpus pins.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// `NullPointerException`.
    Null,
    /// `ClassCastException` (`(Familiar) event.getUsedWith()` of an NPC
    /// that is not a familiar).
    Cast,
    /// A service of the binding failed.
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

/// `UseWithHandler.NPC_TYPE`.
pub const NPC_TYPE: i32 = 1;

/// The class names, for the live world's class scan.
pub const FEED_CLASS: &str = "content.global.skill.summoning.familiar.FamiliarFeedPlugin";
pub const ITEM_OPTION_CLASS: &str =
    "content.global.skill.summoning.familiar.FamiliarItemOptionPlugin";

/// `FamiliarFeedPlugin()`'s `super(...)`: the allowed nodes in order (321
/// and 1927 twice, as the original lists them).
#[rustfmt::skip]
pub const FEED_FOODS: [i32; 60] = [
    321, 363, 341, 15264, 345, 377, 353, 389, 7944, 349, 331, 327, 395, 383, 317, 371, 335, 359,
    15270, 1927, 321, 2132, 2134, 2136, 2138, 10816, 9986, 9978, 526, 1059, 225, 221, 592, 12125,
    12127, 313, 12129, 2970, 1977, 12130, 13379, 1963, 319, 365, 339, 347, 379, 355, 391, 7946,
    351, 329, 325, 397, 385, 315, 373, 333, 361, 1927,
];

/// `FamiliarFeedPlugin.newInstance`'s NPC ids, each `addHandler(id,
/// NPC_TYPE, this)` in order.
#[rustfmt::skip]
pub const FEED_NPCS: [i32; 173] = [
    761, 762, 763, 764, 765, 766, 3505, 3598, 6969, 7259, 7260, 6964, 7249, 7251, 6960, 7241, 7243,
    6962, 7245, 7247, 6966, 7253, 7255, 6958, 7237, 7239, 6915, 7277, 7278, 7279, 7280, 7018, 7019,
    7020, 6908, 7313, 7316, 6947, 7293, 7295, 7297, 7299, 6911, 7261, 7263, 7265, 7267, 7269, 6919,
    7301, 7303, 7305, 7307, 6949, 6952, 6955, 6913, 7271, 7273, 6945, 7319, 7321, 7323, 7325, 7327,
    6922, 6942, 7210, 7212, 7214, 7216, 7218, 7220, 7222, 7224, 7226, 6900, 6902, 6904, 6906, 768,
    769, 770, 771, 772, 773, 3504, 8214, 6968, 7257, 7258, 6965, 7250, 7252, 6961, 7242, 7244,
    6963, 7246, 7248, 6967, 7254, 7256, 6859, 7238, 7240, 6916, 7281, 7282, 7283, 7284, 7015, 7016,
    7017, 6909, 7314, 7317, 11413, 6948, 7294, 7296, 7298, 7300, 6912, 7262, 7264, 7266, 7268,
    7270, 6920, 7302, 7304, 7306, 7308, 6950, 6953, 6956, 6914, 7272, 7274, 13090, 6946, 7320,
    7322, 7324, 7326, 7328, 6923, 6943, 7211, 7213, 7215, 7217, 7219, 7221, 7223, 7225, 7227, 6901,
    6903, 6905, 6907, 774, 775, 776, 777, 778, 779, 3503, 8216, 6951, 6954, 6957,
];

/// What `event.getUsedWith()` is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UsedWith {
    /// An NPC that is not a `Familiar`.
    NotFamiliar,
    /// A familiar that is not a `Pet`.
    Familiar,
    /// A `Pet`.
    Pet,
}

/// An item node: id, amount and its inventory slot (-1 for none; the
/// corpus's items have none).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Item {
    pub id: i32,
    pub amount: i32,
    pub slot: i32,
}

/// The world the plugins reach; every method is one recorded call.
pub trait Host {
    /// `player.getFamiliarManager().eat(foodId, (Pet) f)`.
    fn eat(&mut self, food: i32) -> Result<()>;
    /// `player.getFamiliarManager().summon(item, pet)`.
    fn summon(&mut self, item: Item, pet: bool) -> Result<()>;
    /// `player.getInventory().remove(item)`.
    fn inventory_remove(&mut self, item: Item) -> Result<bool>;
    /// `player.getDialogueInterpreter().sendDialogues(player, null, lines)`.
    fn send_dialogues(&mut self, lines: &[&str]) -> Result<()>;
    /// `ItemDefinition.forId(id) != null` (unrecorded).
    fn definition_exists(&mut self, id: i32) -> Result<bool>;
    /// `ItemDefinition.forId(id).getHandlers().put(key, this)`.
    fn put_handler(&mut self, id: i32, key: &str) -> Result<()>;
}

/// `FamiliarFeedPlugin.handle(event)`.
pub fn feed<H: Host>(h: &mut H, with: UsedWith, food: i32) -> Result<bool> {
    match with {
        UsedWith::NotFamiliar => Err(Error::Cast),
        UsedWith::Familiar => Ok(false),
        UsedWith::Pet => {
            h.eat(food)?;
            Ok(true)
        }
    }
}

/// `FamiliarItemOptionPlugin.newInstance`: "option:drop" and
/// "option:release" on every pet's baby item (when its definition exists),
/// then on its grown and overgrown items when they are positive.
pub fn register_item_options<H: Host>(h: &mut H) -> Result<()> {
    for pet in PETS {
        if !h.definition_exists(pet.baby_item)? {
            continue;
        }
        h.put_handler(pet.baby_item, "option:drop")?;
        h.put_handler(pet.baby_item, "option:release")?;
        for id in [pet.grown_item, pet.overgrown_item] {
            if id > -1 {
                // ItemDefinition.forId(id).getHandlers(): a missing
                // definition throws.
                if !h.definition_exists(id)? {
                    return Err(Error::Null);
                }
                h.put_handler(id, "option:drop")?;
                h.put_handler(id, "option:release")?;
            }
        }
    }
    Ok(())
}

/// `FamiliarItemOptionPlugin.handle(player, node, option)`.
pub fn item_option<H: Host>(h: &mut H, item: Item, option: &str) -> Result<bool> {
    match option {
        "drop" => h.summon(item, true)?,
        "release" => {
            if item.id == 7771 {
                h.summon(item, true)?;
                return Ok(true);
            }
            if h.inventory_remove(item)? {
                h.send_dialogues(&["Run along; I'm setting you free."])?;
            }
        }
        _ => {}
    }
    Ok(true)
}
