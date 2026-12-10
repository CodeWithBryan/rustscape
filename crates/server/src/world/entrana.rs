//! `ItemDefinition.canEnterEntrana` and `isAllowedOnEntrana`: the check the
//! law altar's ruins (and only they, in this port) make before letting a player
//! in.
//!
//! The host answers the player's familiar manager, the inventory's and
//! equipment's `toArray`, the skillcape perks setting and each definition's
//! `equipment_slot`/`bonuses` configuration and options; the replay host in
//! `oracle/entrana/native.rs` records them as the JVM oracle does.

/// A failure of the original's evaluation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// A `NullPointerException`.
    Null,
    /// A `ClassCastException` (a configuration of another type).
    Cast,
    /// A dependency the live world has not ported, by name.
    Refused(String),
}

pub type Result<T> = std::result::Result<T, Error>;

/// `entranaAllowedItems`, in source order.
pub const ALLOWED: [i32; 57] = [
    10553, 1580, 88, 3105, 10069, 10071, 2412, 2414, 2413, 10446, 10450, 10448, 3840, 3839, 3842,
    3841, 3844, 3843, 2579, 11126, 11124, 11122, 11120, 11118, 11133, 14081, 14077, 14076, 542,
    544, 4298, 4300, 4302, 4304, 4306, 1033, 1035, 426, 428, 538, 540, 2460, 2462, 2464, 2466,
    2468, 2470, 2472, 2474, 2476, 6082, 6106, 6107, 6108, 6109, 6110, 6111,
];
/// `entranaBannedItems` (the butterfly net is commented out in the source).
pub const BANNED: [i32; 9] = [11967, 10, 6, 8, 12, 10474, 13560, 13561, 13562];
/// `Items.RUNECRAFT_CAPE_9765` and `Items.RUNECRAFT_CAPET_9766`.
pub const RUNECRAFT_CAPE: i32 = 9765;
pub const RUNECRAFT_CAPET: i32 = 9766;
/// `EquipmentSlot`'s NECK, RING and AMMO ordinals.
const NECK: i32 = 2;
const RING: i32 = 12;
const AMMO: i32 = 13;
/// `EquipmentSlot.values().size`.
const SLOTS: i32 = 14;

/// The two containers `canEnterEntrana` walks, in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Holder {
    Inventory,
    Equipment,
}

pub trait Host {
    fn has_familiar(&mut self) -> Result<bool>;
    fn has_pet(&mut self) -> Result<bool>;
    /// `Container.toArray()`: every slot, empty ones `None`.
    fn to_array(&mut self, holder: Holder) -> Result<Vec<Option<i32>>>;
    /// `GameWorld.getSettings().getSkillcape_perks()`.
    fn skillcape_perks(&mut self) -> Result<bool>;
    /// `getConfiguration(EQUIP_SLOT, -1)`.
    fn equip_slot(&mut self, id: i32) -> Result<i32>;
    /// `getConfiguration(BONUS)`: `None` without one.
    fn bonuses(&mut self, id: i32) -> Result<Option<Vec<i32>>>;
    /// The definition's inventory options (`None`: the field is null).
    fn options(&mut self, id: i32) -> Result<Option<Vec<Option<String>>>>;
}

/// `ItemDefinition.canEnterEntrana(player)`.
pub fn can_enter_entrana<H: Host + ?Sized>(h: &mut H) -> Result<bool> {
    if h.has_familiar()? && !h.has_pet()? {
        return Ok(false);
    }
    for holder in [Holder::Inventory, Holder::Equipment] {
        for item in h.to_array(holder)? {
            let Some(id) = item else { continue };
            // `perks && id == 9765 || id == 9766`: the T cape passes regardless.
            if h.skillcape_perks()? && id == RUNECRAFT_CAPE || id == RUNECRAFT_CAPET {
                continue;
            }
            if !is_allowed_on_entrana(h, id)? {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

/// `equipSlot(id)`'s ordinal, if it names a slot.
fn slot<H: Host + ?Sized>(h: &mut H, id: i32) -> Result<Option<i32>> {
    let slot = h.equip_slot(id)?;
    Ok((0..SLOTS).contains(&slot).then_some(slot))
}

/// `ItemDefinition.forId(id).isAllowedOnEntrana()`.
pub fn is_allowed_on_entrana<H: Host + ?Sized>(h: &mut H, id: i32) -> Result<bool> {
    if ALLOWED.contains(&id) {
        return Ok(true);
    }
    if BANNED.contains(&id) {
        return Ok(false);
    }
    // Each comparison calls equipSlot again.
    for wanted in [AMMO, NECK, RING] {
        if slot(h, id)? == Some(wanted) {
            return Ok(true);
        }
    }
    if has_action(h.options(id)?.as_deref(), "summon") {
        return Ok(false);
    }
    Ok(match h.bonuses(id)? {
        None => true,
        Some(bonuses) => bonuses.iter().all(|&x| x == 0),
    })
}

/// `ItemDefinition.hasAction(name)`: a case-insensitive match among the options.
pub fn has_action(options: Option<&[Option<String>]>, name: &str) -> bool {
    options.is_some_and(|options| {
        options
            .iter()
            .flatten()
            .any(|action| action.eq_ignore_ascii_case(name))
    })
}
