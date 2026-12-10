//! Small item-on-item listeners of `content.global.handlers.item.withitem`:
//! `CalquatKeg` ([`calquat`]), `WatermelonOnSack` ([`watermelon`]),
//! `HaySackOnSpear` ([`hay_sack`]), `OilFishingRodListener` ([`oil_rod`],
//! [`snail`], with their [`ItemPulse`]) and `PoisonedWeaponListeners`
//! ([`poison`], [`clean`]).
//!
//! Each is an `onUseWith(ITEM, used, with)` lambda; the registry's lookup
//! of the pair (either order) is the caller's. An event item is passed as
//! its (id, amount).
use super::{Error, Host, Result};

pub const CALQUAT_CLASS: &str = "content.global.handlers.item.withitem.CalquatKeg";
pub const WATERMELON_CLASS: &str = "content.global.handlers.item.withitem.WatermelonOnSack";
pub const HAY_SACK_CLASS: &str = "content.global.handlers.item.withitem.HaySackOnSpear";
pub const OIL_ROD_CLASS: &str = "content.global.handlers.item.withitem.OilFishingRodListener";
pub const POISON_CLASS: &str = "content.global.handlers.item.withitem.PoisonedWeaponListeners";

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

/// PoisonedWeaponListeners' `poisons`: `WEAPON_POISON_187`,
/// `WEAPON_POISON_PLUS_5937`, `WEAPON_POISON_PLUS_PLUS_5940`.
pub const POISONS: [i32; 3] = [187, 5937, 5940];
/// `CLEANING_CLOTH_3188`.
pub const CLEANING_CLOTH: i32 = 3188;

/// `PoisonSets`, in declaration order: base, p, p+, p++.
pub const POISON_SETS: [[i32; 4]; 59] = [
    [882, 883, 5616, 5622],       // BRONZE_ARROW
    [884, 885, 5617, 5623],       // IRON_ARROW
    [886, 887, 5618, 5624],       // STEEL_ARROW
    [888, 889, 5619, 5625],       // MITHRIL_ARROW
    [890, 891, 5620, 5626],       // ADAMANT_ARROW
    [892, 893, 5621, 5627],       // RUNE_ARROW
    [863, 871, 5655, 5662],       // IRON_KNIFE
    [864, 870, 5654, 5661],       // BRONZE_KNIFE
    [865, 872, 5656, 5663],       // STEEL_KNIFE
    [866, 873, 5657, 5664],       // MITHRIL_KNIFE
    [867, 875, 5659, 5666],       // ADAMANT_KNIFE
    [868, 876, 5660, 5667],       // RUNE_KNIFE
    [869, 874, 5658, 5665],       // BLACK_KNIFE
    [806, 812, 5628, 5635],       // BRONZE_DART
    [807, 813, 5629, 5636],       // IRON_DART
    [808, 814, 5630, 5637],       // STEEL_DART
    [3093, 3094, 5631, 5638],     // BLACK_DART
    [809, 815, 5632, 5639],       // MITHRIL_DART
    [810, 816, 5633, 5640],       // ADAMANT_DART
    [877, 878, 6061, 6062],       // BRONZE_BOLT
    [9139, 9286, 9293, 9300],     // BLURITE_BOLT
    [9140, 9287, 9294, 9301],     // IRON_BOLT
    [9141, 9288, 9295, 9302],     // STEEL_BOLT
    [13083, 13084, 13085, 13086], // BLACK_BOLT
    [9142, 9289, 9296, 9303],     // MITHRIL_BOLT
    [9143, 9290, 9297, 9304],     // ADAMANT_BOLT
    [9144, 9291, 9298, 9305],     // RUNE_BOLT
    [9145, 9292, 9299, 9306],     // SILVER_BOLT
    [811, 817, 5634, 5641],       // RUNE_DART
    [825, 831, 5643, 5648],       // IRON_JAVELIN
    [826, 832, 5642, 5649],       // BRONZE_JAVELIN
    [827, 833, 5644, 5650],       // STEEL_JAVELIN
    [828, 834, 5645, 5651],       // MITHRIL_JAVELIN
    [829, 835, 5646, 5652],       // ADAMANT_JAVELIN
    [830, 836, 5647, 5653],       // RUNE_JAVELIN
    [13879, 13880, 13881, 13882], // MORRIGAN_JAVELIN
    [1203, 1219, 5668, 5686],     // IRON_DAGGER
    [1205, 1221, 5670, 5688],     // BRONZE_DAGGER
    [1207, 1223, 5672, 5690],     // STEEL_DAGGER
    [1209, 1225, 5674, 5692],     // MITHRIL_DAGGER
    [1211, 1227, 5676, 5694],     // ADAMANT_DAGGER
    [1213, 1229, 5678, 5696],     // RUNE_DAGGER
    [1215, 1231, 5680, 5698],     // DRAGON_DAGGER
    [1217, 1233, 5682, 5700],     // BLACK_DAGGER
    [8872, 8874, 8876, 8878],     // BONE_DAGGER
    [1237, 1251, 5704, 5718],     // BRONZE_SPEAR
    [1239, 1253, 5706, 5720],     // IRON_SPEAR
    [1241, 1255, 5708, 5722],     // STEEL_SPEAR
    [1243, 1257, 5710, 5724],     // MITHRIL_SPEAR
    [1245, 1259, 5712, 5726],     // ADAMANT_SPEAR
    [1247, 1261, 5714, 5728],     // RUNE_SPEAR
    [1249, 1263, 5716, 5730],     // DRAGON_SPEAR
    [4580, 4582, 5734, 5736],     // BLACK_SPEAR
    [11367, 11379, 11382, 11384], // BRONZE_HASTA
    [11369, 11386, 11389, 11391], // IRON_HASTA
    [11371, 11393, 11396, 11398], // STEEL_HASTA
    [11373, 11400, 11403, 11405], // MITHRIL_HASTA
    [11375, 11407, 11410, 11412], // ADAMANT_HASTA
    [11377, 11414, 11417, 11419], // RUNE_HASTA
];

/// `poisonableItems`: the bases.
pub fn poisonable() -> Vec<i32> {
    POISON_SETS.iter().map(|s| s[0]).collect()
}

/// `poisonedItems`: each set's three poisoned ids, set by set.
pub fn poisoned() -> Vec<i32> {
    POISON_SETS.iter().flat_map(|s| s[1..].to_vec()).collect()
}

/// The first lambda: `used` (a poison) and `with` (a base, with its
/// amount).
pub fn poison(h: &mut (impl Host + ?Sized), used: i32, with: (i32, i32)) -> Result<bool> {
    let index = POISONS.iter().position(|p| *p == used);
    // `itemMap[with.id]!![index]`.
    let set = POISON_SETS
        .iter()
        .find(|s| s[0] == with.0)
        .ok_or(Error::Null)?;
    let product = *index.and_then(|i| set.get(i + 1)).ok_or(Error::Index)?;
    let amount = with.1.min(5);
    if h.remove_item_amount(with.0, amount)? {
        h.remove_item(used)?;
        h.add_item_or_drop(product, amount)?;
        h.add_item_or_drop(VIAL, 1)?;
        let name = h.item_name(with.0)?.ok_or(Error::Null)?;
        h.api_message(&format!(
            "You poison the {}.",
            rs09_game_core::java_lower::lowercase_root(&name)
        ))?;
    }
    Ok(true)
}

/// The second lambda: `with` is the poisoned item, with its amount.
pub fn clean(h: &mut (impl Host + ?Sized), with: (i32, i32)) -> Result<bool> {
    let Some(base) = POISON_SETS
        .iter()
        .find(|s| s[1..].contains(&with.0))
        .map(|s| s[0])
    else {
        return Ok(false);
    };
    let amount = with.1.min(5);
    h.remove_item_amount(with.0, amount)?;
    h.add_item_or_drop(base, amount)?;
    Ok(true)
}
