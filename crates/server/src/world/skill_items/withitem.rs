//! Small item-on-item listeners of `content.global.handlers.item.withitem`:
//! `CalquatKeg` ([`calquat`]), `WatermelonOnSack` ([`watermelon`]),
//! `HaySackOnSpear` ([`hay_sack`]) and `OilFishingRodListener` ([`oil_rod`],
//! [`snail`], with their [`ItemPulse`]).
//!
//! Each is an `onUseWith(ITEM, used, with)` lambda; the registry's lookup
//! of the pair (either order) is the caller's. An event item is passed as
//! its (id, amount).
use super::{Host, Result};

pub const CALQUAT_CLASS: &str = "content.global.handlers.item.withitem.CalquatKeg";
pub const WATERMELON_CLASS: &str = "content.global.handlers.item.withitem.WatermelonOnSack";
pub const HAY_SACK_CLASS: &str = "content.global.handlers.item.withitem.HaySackOnSpear";
pub const OIL_ROD_CLASS: &str = "content.global.handlers.item.withitem.OilFishingRodListener";

/// `Items.CALQUAT_FRUIT_5980`, `KNIFE_946`, `CALQUAT_KEG_5769`.
pub const CALQUAT_FRUIT: i32 = 5980;
pub const KNIFE: i32 = 946;
pub const CALQUAT_KEG: i32 = 5769;
/// CalquatKeg's `animate(player, 2290)`.
pub const CALQUAT_ANIM: i32 = 2290;

/// WatermelonOnSack's `SACK` (`HAY_SACK_6058`) and `WATERMELON` (5982),
/// `SCARECROW_6059`.
pub const STABBED_SACK: i32 = 6058;
pub const WATERMELON: i32 = 5982;
pub const SCARECROW: i32 = 6059;
/// `Skills.FARMING`.
pub const FARMING: i32 = 19;

/// HaySackOnSpear's `HAYSACK` (`HAY_SACK_6057`) and `SPEAR`
/// (`BRONZE_SPEAR_1237`).
pub const HAY_SACK: i32 = 6057;
pub const SPEAR: i32 = 1237;

/// `Items.BLAMISH_OIL_1582`, `FISHING_ROD_307`, `VIAL_229`,
/// `OILY_FISHING_ROD_1585`.
pub const BLAMISH_OIL: i32 = 1582;
pub const FISHING_ROD: i32 = 307;
pub const VIAL: i32 = 229;
pub const OILY_ROD: i32 = 1585;
/// `Items.THIN_SNAIL_3363`, `PESTLE_AND_MORTAR_233`, `SAMPLE_BOTTLE_3377`,
/// `BLAMISH_SNAIL_SLIME_1581`, and the grinding animation 364.
pub const THIN_SNAIL: i32 = 3363;
pub const PESTLE: i32 = 233;
pub const SAMPLE_BOTTLE: i32 = 3377;
pub const SNAIL_SLIME: i32 = 1581;
pub const SNAIL_ANIM: i32 = 364;

/// CalquatKeg's lambda.
pub fn calquat(h: &mut (impl Host + ?Sized)) -> Result<bool> {
    if h.remove_item(CALQUAT_FRUIT)? {
        h.animate(CALQUAT_ANIM, false)?;
        h.add_item(CALQUAT_KEG, 1)?;
    }
    Ok(true)
}

/// WatermelonOnSack's lambda.
pub fn watermelon(h: &mut (impl Host + ?Sized)) -> Result<bool> {
    if h.stat_level(FARMING)? >= 23 {
        if h.remove_item(STABBED_SACK)? && h.remove_item(WATERMELON)? && h.add_item(SCARECROW, 1)? {
            h.reward_xp(FARMING, 25.0)?;
            h.api_message("You stab the watermelon on top of the spear, finishing your scarecrow")?;
        }
    } else {
        h.api_message("Your Farming level is not high enough to do this")?;
    }
    Ok(true)
}

/// HaySackOnSpear's lambda; `used` is the event's used item.
pub fn hay_sack(h: &mut (impl Host + ?Sized), used: (i32, i32)) -> Result<bool> {
    if h.remove_item_amount(used.0, used.1)? {
        h.add_item(STABBED_SACK, 1)?;
        h.api_message("You stab the hay sack with a bronze spear")?;
        h.remove_item(SPEAR)?;
    }
    Ok(true)
}

/// OilFishingRodListener's anonymous pulses (`Pulse()`: delay 1, never
/// done: each runs until the pulse manager stops it).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ItemPulse {
    pub kind: PulseKind,
    pub counter: i32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PulseKind {
    /// The oil on the rod, with the event's two items.
    Oil { used: (i32, i32), with: (i32, i32) },
    /// The snail in the pestle and mortar.
    Snail,
}

impl ItemPulse {
    /// The pulse's `pulse()`: always false.
    pub fn pulse(&mut self, h: &mut (impl Host + ?Sized)) -> Result<bool> {
        let counter = self.counter;
        self.counter = self.counter.wrapping_add(1);
        match self.kind {
            PulseKind::Oil { used, with } => {
                if counter == 1
                    && h.remove_item_amount(used.0, used.1)?
                    && h.remove_item_amount(with.0, with.1)?
                    && h.add_item(VIAL, 1)?
                    && h.add_item(OILY_ROD, 1)?
                {
                    h.api_message("You rub the oil into the fishing rod.")?;
                }
            }
            PulseKind::Snail => match counter {
                0 => h.animator_animate(SNAIL_ANIM)?,
                3 => {
                    if h.remove_item(THIN_SNAIL)? && h.remove_item(SAMPLE_BOTTLE)? {
                        h.add_item(SNAIL_SLIME, 1)?;
                    }
                }
                _ => {}
            },
        }
        Ok(false)
    }
}

/// OilFishingRodListener's first lambda (the oil on the rod).
pub fn oil_rod(h: &mut (impl Host + ?Sized), used: (i32, i32), with: (i32, i32)) -> Result<bool> {
    h.run_item_pulse(ItemPulse {
        kind: PulseKind::Oil { used, with },
        counter: 0,
    })?;
    Ok(true)
}

/// OilFishingRodListener's second lambda (the snail ground).
pub fn snail(h: &mut (impl Host + ?Sized)) -> Result<bool> {
    if h.contains(SAMPLE_BOTTLE, 1)? {
        h.run_item_pulse(ItemPulse {
            kind: PulseKind::Snail,
            counter: 0,
        })?;
    }
    Ok(true)
}
