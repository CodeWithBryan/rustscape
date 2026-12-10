//! `AmmoMouldOnFurnace`: a steel bar used on a furnace makes cannonballs
//! (Dwarf Cannon, Smithing 35, an ammo mould), through a one-option skill
//! dialogue and an anonymous Pulse of ten ticks per bar.
use super::{Host, Result, SMITHING};

/// The class name and its lambda's label.
pub const CLASS: &str = "content.global.handlers.item.withobject.AmmoMouldOnFurnace";
/// `Items.STEEL_BAR_2353`, the used item of the registration.
pub const STEEL_BAR: i32 = 2353;
/// The furnaces of the registration, in its order.
pub const FURNACES: [i32; 12] = [
    4304, 6189, 11010, 11666, 12100, 12809, 18497, 26814, 30021, 30510, 36956, 37651,
];
/// `levelRequirement`.
pub const LEVEL: i32 = 35;
/// `Items.AMMO_MOULD_4`, `Items.CANNONBALL_2`.
pub const AMMO_MOULD: i32 = 4;
pub const CANNONBALL: i32 = 2;
/// `Sounds.FURNACE_2725`.
pub const FURNACE_SOUND: i32 = 2725;
/// `Quests.DWARF_CANNON`'s name and its `toString()`.
pub const QUEST: &str = "DWARF_CANNON";
pub const QUEST_NAME: &str = "Dwarf Cannon";

/// The used item of the event: its id and amount.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Used {
    pub id: i32,
    pub amount: i32,
}

/// The listener's `cannonBallOnUseWithHandler(player, used, with)`, with
/// the scenery's center location. Always true.
pub fn use_with(h: &mut (impl Host + ?Sized), used: Used, center: [i32; 3]) -> Result<bool> {
    h.face(center)?;
    if !h.quest_complete(QUEST)? {
        h.api_dialogue(&format!(
            "You need to complete the {QUEST_NAME} quest in order to do this."
        ))?;
        return Ok(true);
    }
    if h.dyn_level(SMITHING)? < LEVEL {
        h.api_dialogue(&format!(
            "You need a Smithing level of at least {LEVEL} in order to do this."
        ))?;
        return Ok(true);
    }
    if !h.in_inventory(AMMO_MOULD, 1)? {
        h.api_dialogue("You need an ammo mould in order to make a cannon ball.")?;
        return Ok(true);
    }
    h.open_cannonball_dialogue(used)?;
    Ok(true)
}

/// The dialogue's `getAll(index)`.
pub fn get_all(h: &mut (impl Host + ?Sized), used: Used) -> Result<i32> {
    h.amount_in_inventory(used.id)
}

/// The dialogue's `create(amount, index)`: the pulse's amount set, then
/// `submitIndividualPulse`.
pub fn create(h: &mut (impl Host + ?Sized), used: Used, amount: i32) -> Result<()> {
    h.submit_cannonball(CannonballPulse {
        tick: 0,
        amount,
        used,
    })
}

/// The anonymous Pulse (delay 1): `tick`, `amount` and the used item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CannonballPulse {
    pub tick: i32,
    pub amount: i32,
    pub used: Used,
}

impl CannonballPulse {
    /// `pulse()`: true ends it.
    pub fn pulse(&mut self, h: &mut (impl Host + ?Sized)) -> Result<bool> {
        let tick = self.tick;
        self.tick = self.tick.wrapping_add(1);
        match tick {
            0 => {
                h.api_message("You heat the steel bar into a liquid state.")?;
                h.animate(3243, false)?;
                h.play_audio(FURNACE_SOUND)?;
            }
            3 => {
                h.api_message("You pour the molten metal into your cannonball mould.")?;
                h.animate(827, false)?;
            }
            4 => h.api_message("The molten metal cools slowly to form 4 cannonballs.")?,
            7 => {
                if h.remove_item_amount(self.used.id, self.used.amount)? {
                    h.add_item(CANNONBALL, 4)?;
                    h.reward_xp(SMITHING, 25.6)?;
                }
                h.animate(827, false)?;
            }
            10 => {
                self.amount = self.amount.wrapping_sub(1);
                if self.amount == 0 || !h.in_inventory(STEEL_BAR, 1)? {
                    return Ok(true);
                }
                self.tick = 0;
            }
            _ => {}
        }
        Ok(false)
    }
}
