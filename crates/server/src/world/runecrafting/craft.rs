//! `RuneCraftPulse` (crafting runes at an altar, combining runes) and
//! `CombinationRunePlugin` with `CombinationRune.forAltar`.
use super::{
    Altar, COMBINATION_RUNES, CombinationRune, Error, Host, RUNES, Result, Rune, Talisman,
    rune_for_item, rune_for_name, talisman_for_item, talisman_named,
};

pub const PULSE_CLASS: &str = "content.global.skill.runecrafting.RuneCraftPulse";
pub const COMBINATION_CLASS: &str = "content.global.skill.runecrafting.CombinationRunePlugin";
/// `RUNE_ESSENCE`, `PURE_ESSENCE`, `BINDING_NECKLACE`.
pub const RUNE_ESSENCE: i32 = 1436;
pub const PURE_ESSENCE: i32 = 7936;
pub const BINDING_NECKLACE: i32 = 5521;
/// `ANIMATION` (791, HIGH), `GRAPHICS` (186, 100), `Sounds.BIND_RUNES_2710`.
pub const ANIMATION: i32 = 791;
pub const GRAPHICS: (i32, i32) = (186, 100);
pub const BIND_RUNES: i32 = 2710;
/// `Skills.RUNECRAFTING`.
pub const RUNECRAFTING: i32 = 20;
/// `EquipmentContainer.SLOT_AMULET`.
pub const SLOT_AMULET: i32 = 2;
/// `"/save:" + STATS_BASE + ":" + STATS_RC`.
pub const STATS_KEY: &str = "/save:stats_manager:essence_crafted";
/// `OrbProjUtils.ATTR_GOP_TEAM` and `orbProjAltars`.
pub const GOP_TEAM: &str = "gop_team";
pub const ORB_ALTARS: [&str; 8] = [
    "AIR", "MIND", "WATER", "EARTH", "FIRE", "BODY", "CHAOS", "NATURE",
];
/// The Fist of Guthix runecrafting gloves.
pub const AIR_GLOVES: i32 = 12863;
pub const WATER_GLOVES: i32 = 12864;
pub const EARTH_GLOVES: i32 = 12865;
/// The diary tasks: `CRAFT_NATURE_RUNES`, `CRAFT_196_AIR_RUNES_AT_ONCE`,
/// `SWAMP_WATER_ALTAR_CRAFT_RUNE`.
pub const CRAFT_NATURE_RUNES: i32 = 3;
pub const CRAFT_196_AIR_RUNES_AT_ONCE: i32 = 2;
pub const SWAMP_WATER_ALTAR_CRAFT_RUNE: i32 = 11;

/// `OuraniaTable`.
pub const OURANIA_TABLE: [[i32; 14]; 11] = [
    [
        2, 7, 15, 30, 60, 105, 165, 250, 400, 700, 1300, 2500, 5000, 10000,
    ],
    [
        3, 9, 21, 45, 85, 145, 225, 400, 1000, 2200, 4600, 6700, 8500, 10000,
    ],
    [
        8, 23, 55, 110, 220, 430, 850, 1650, 3250, 4750, 6150, 7500, 8800, 10000,
    ],
    [
        20, 60, 120, 250, 500, 1000, 2000, 4000, 5300, 6500, 7600, 8500, 9300, 10000,
    ],
    [
        40, 120, 240, 500, 1000, 2000, 4000, 5500, 6500, 7300, 8050, 8750, 9400, 10000,
    ],
    [
        80, 250, 600, 1300, 2650, 4150, 5250, 6250, 7000, 7700, 8350, 8950, 9500, 10000,
    ],
    [
        100, 300, 700, 1500, 3050, 4450, 5500, 6450, 7200, 7900, 8500, 9050, 9550, 10000,
    ],
    [
        200, 700, 1700, 3500, 5000, 6200, 7100, 7800, 8300, 8700, 9100, 9400, 9700, 10000,
    ],
    [
        400, 1000, 2450, 3900, 5250, 6300, 7100, 7800, 8400, 8900, 9300, 9600, 9800, 10000,
    ],
    [
        650, 1650, 3300, 4750, 6100, 7100, 7800, 8400, 8900, 9300, 9600, 9800, 9900, 10000,
    ],
    [
        900, 2200, 3750, 5200, 6550, 7500, 8100, 8600, 9000, 9300, 9600, 9800, 9900, 10000,
    ],
];

/// The used item a combination pulse holds: its id and amount.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Used {
    pub id: i32,
    pub amount: i32,
}

/// `new RuneCraftPulse(player, node, altar, combination, combo)` over
/// `SkillPulse` (`resetAnimation = false`) and `Pulse(1, player, node)`.
#[derive(Debug, Clone, PartialEq)]
pub struct RuneCraftPulse {
    pub altar: &'static Altar,
    pub node: Option<Used>,
    pub combination: bool,
    pub combo: Option<&'static CombinationRune>,
    pub talisman: Option<&'static Talisman>,
    /// `Pulse.running` (the constructor's `super.stop()` leaves it false).
    pub running: bool,
    pub ticks_passed: i32,
}

impl RuneCraftPulse {
    pub fn new(
        altar: &'static Altar,
        node: Option<Used>,
        combination: bool,
        combo: Option<&'static CombinationRune>,
    ) -> Self {
        Self {
            altar,
            node,
            combination,
            combo,
            talisman: None,
            running: false,
            ticks_passed: 0,
        }
    }

    /// `altar.getRune()`; null for Ourania.
    fn rune(&self) -> Option<&'static Rune> {
        self.altar.rune()
    }

    /// `SkillPulse.start()`: the requirements, then `Pulse.start()` and
    /// `message(0)` (which says nothing).
    pub fn start<H: Host + ?Sized>(&mut self, h: &mut H) -> Result<()> {
        if self.check_requirements(h)? {
            self.running = true;
        }
        Ok(())
    }

    /// `SkillPulse.stop()` without the animation reset: `Pulse.stop()`.
    pub fn stop(&mut self) {
        self.running = false;
    }

    /// `Pulse.update()` (the delay is one tick; the player and the item
    /// are always active): whether the runner drops the pulse. A body that
    /// threw is the error (the original prints it, stops the pulse and
    /// drops it).
    pub fn update<H: Host + ?Sized>(&mut self, h: &mut H) -> Result<bool> {
        if !self.running {
            return Ok(true);
        }
        self.ticks_passed = self.ticks_passed.wrapping_add(1);
        if self.ticks_passed >= 1 {
            self.ticks_passed = 0;
            match self.pulse(h) {
                Ok(true) => {
                    self.stop();
                    return Ok(true);
                }
                Ok(false) => return Ok(!self.running),
                // `catch (Exception e)`: printed, stopped, finished. A
                // binding failure is not a Java exception and propagates.
                Err(Error::Binding(e)) => {
                    self.stop();
                    return Err(Error::Binding(e));
                }
                Err(_) => {
                    self.stop();
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// `SkillPulse.pulse()`.
    pub fn pulse<H: Host + ?Sized>(&mut self, h: &mut H) -> Result<bool> {
        if !self.check_requirements(h)? {
            return Ok(true);
        }
        self.animate(h)?;
        self.reward(h)
    }

    /// `checkRequirements()`.
    pub fn check_requirements<H: Host + ?Sized>(&mut self, h: &mut H) -> Result<bool> {
        let altar = self.altar;
        let ourania = altar.is_ourania();
        match altar.name {
            "ASTRAL" if !h.has_requirement(super::LUNAR_DIPLOMACY)? => return Ok(false),
            "DEATH" if !h.has_requirement(super::MOURNINGS_END_PART_II)? => return Ok(false),
            "BLOOD" if !h.has_requirement(super::LEGACY_OF_SEERGAZE)? => return Ok(false),
            _ => {}
        }
        let rune = self.rune();
        if !ourania {
            let level = rune.ok_or(Error::Null)?.level;
            if h.dyn_level(RUNECRAFTING)? < level {
                h.message(&format!(
                    "You need a Runecrafting level of at least {level} to craft this rune."
                ))?;
                return Ok(false);
            }
        }
        if self.combination && h.amount_in_inventory(PURE_ESSENCE)? == 0 {
            h.message("You need pure essence to craft this rune.")?;
            return Ok(false);
        }
        if !ourania
            && !rune.ok_or(Error::Null)?.is_normal()
            && h.amount_in_inventory(PURE_ESSENCE)? == 0
        {
            h.message("You need pure essence to craft this rune.")?;
            return Ok(false);
        }
        if !ourania
            && rune.ok_or(Error::Null)?.is_normal()
            && h.amount_in_inventory(PURE_ESSENCE)? == 0
            && h.amount_in_inventory(RUNE_ESSENCE)? == 0
        {
            h.message("You need rune essence or pure essence in order to craft this rune.")?;
            return Ok(false);
        }
        if ourania && h.amount_in_inventory(PURE_ESSENCE)? == 0 {
            h.message("You need pure essence to craft this rune.")?;
            return Ok(false);
        }
        if self.combination {
            let level = self.combo.ok_or(Error::Null)?.level;
            if h.dyn_level(RUNECRAFTING)? < level {
                h.message(&format!(
                    "You need a Runecrafting level of at least {level} to combine this rune."
                ))?;
                return Ok(false);
            }
        }
        if let Some(node) = self.node
            && h.item_name(node.id)?.contains("rune")
            && !self.has_spell_imbue(h)?
        {
            let r = rune_for_item(node.id).ok_or(Error::Null)?;
            let t = talisman_named(r.name).ok_or(Error::Null)?;
            if h.amount_in_inventory(t.item)? == 0 {
                h.message("You don't have the correct talisman to combine this rune.")?;
                return Ok(false);
            }
            self.talisman = Some(t);
        }
        h.lock(4)?;
        Ok(true)
    }

    /// `animate()`.
    pub fn animate<H: Host + ?Sized>(&mut self, h: &mut H) -> Result<()> {
        h.player_animate(ANIMATION, "HIGH")?;
        h.player_graphics(GRAPHICS.0, GRAPHICS.1)?;
        h.play_audio(BIND_RUNES)
    }

    /// `reward()`.
    pub fn reward<H: Host + ?Sized>(&mut self, h: &mut H) -> Result<bool> {
        if !self.combination {
            self.craft(h)?;
        } else {
            self.combine(h)?;
        }
        Ok(true)
    }

    /// `getEssenceItem()`: the essence's id and the inventory's amount.
    fn essence_item<H: Host + ?Sized>(&self, h: &mut H) -> Result<(i32, i32)> {
        let rune = self.rune();
        if self.altar.is_ourania() && h.amount_in_inventory(PURE_ESSENCE)? > 0 {
            return Ok((PURE_ESSENCE, h.amount_in_inventory(PURE_ESSENCE)?));
        }
        if !rune.ok_or(Error::Null)?.is_normal() && h.amount_in_inventory(PURE_ESSENCE)? > 0 {
            return Ok((PURE_ESSENCE, h.amount_in_inventory(PURE_ESSENCE)?));
        }
        if rune.ok_or(Error::Null)?.is_normal() && h.amount_in_inventory(RUNE_ESSENCE)? > 0 {
            return Ok((RUNE_ESSENCE, h.amount_in_inventory(RUNE_ESSENCE)?));
        }
        Ok((PURE_ESSENCE, h.amount_in_inventory(PURE_ESSENCE)?))
    }

    /// `craft()`.
    fn craft<H: Host + ?Sized>(&mut self, h: &mut H) -> Result<()> {
        let item = self.essence_item(h)?;
        let amount = h.inventory_amount(item.0)?;
        if self.altar.is_ourania() {
            if h.remove_item(item.0, item.1)? {
                h.message("You bind the temple's power into runes.")?;
                h.increment_attribute(STATS_KEY, amount)?;
                let values = if h.dyn_level(RUNECRAFTING)? == 99 {
                    &OURANIA_TABLE[10]
                } else {
                    let index = h.dyn_level(RUNECRAFTING)? / 10;
                    usize::try_from(index)
                        .ok()
                        .and_then(|i| OURANIA_TABLE.get(i))
                        .ok_or(Error::Index)?
                };
                for _ in 0..amount {
                    let roll = h.random(10000)?;
                    let mut rune = None;
                    for (j, value) in values.iter().enumerate() {
                        if roll < *value {
                            rune = Some(&RUNES[13 - j]);
                            break;
                        }
                    }
                    let rune = rune.ok_or(Error::Null)?;
                    h.reward_xp(RUNECRAFTING, rune.experience * 2.0)?;
                    h.add_item_or_drop(rune.item, 1)?;
                }
            }
            return Ok(());
        }
        let rune = self.rune().ok_or(Error::Null)?;
        let mut total: i32 = 0;
        for _ in 0..amount {
            total = total.wrapping_add(self.multiplier(h)?);
        }
        if h.remove_item(item.0, item.1)? {
            let name = if self.combination {
                h.item_name(self.combo.ok_or(Error::Null)?.item)?
            } else {
                h.item_name(rune.item)?
            };
            h.message(&format!(
                "You bind the temple's power into {}s.",
                java_lower(&name)
            ))?;
            h.add_item_or_drop(rune.item, total)?;
            h.increment_attribute(STATS_KEY, amount)?;
            let base = rune.experience;
            let mut xp = base * f64::from(amount);
            let gloves = match self.altar.name {
                "AIR" => h.in_equipment(AIR_GLOVES, 1)?,
                "WATER" => h.in_equipment(WATER_GLOVES, 1)?,
                "EARTH" => h.in_equipment(EARTH_GLOVES, 1)?,
                _ => false,
            };
            if gloves {
                let bonus = h.fog_charges(amount)?;
                xp += xp * f64::from(bonus) / f64::from(amount);
            }
            if h.gop_team()? && ORB_ALTARS.contains(&self.altar.name) {
                xp += base * f64::from(amount);
            }
            h.reward_xp(RUNECRAFTING, xp)?;
            if self.altar.name == "NATURE" {
                h.finish_task("KARAMJA", 2, CRAFT_NATURE_RUNES)?;
            }
            if self.altar.name == "AIR" && total >= 196 {
                h.finish_task("FALADOR", 2, CRAFT_196_AIR_RUNES_AT_ONCE)?;
            }
            if self.altar.name == "WATER" && rune.name == "WATER" {
                h.finish_task("LUMBRIDGE", 1, SWAMP_WATER_ALTAR_CRAFT_RUNE)?;
            }
        }
        Ok(())
    }

    /// `combine()`.
    fn combine<H: Host + ?Sized>(&mut self, h: &mut H) -> Result<()> {
        let node = self.node.ok_or(Error::Null)?;
        let remove = if h.item_name(node.id)?.contains("talisman") {
            (node.id, node.amount)
        } else if let Some(t) = self.talisman {
            (t.item, 1)
        } else {
            let r = rune_for_item(node.id).ok_or(Error::Null)?;
            (talisman_named(r.name).ok_or(Error::Null)?.item, 1)
        };
        let imbued = self.has_spell_imbue(h)?;
        let go = if !imbued {
            h.remove_item(remove.0, remove.1)?
        } else {
            imbued
        };
        if !go {
            return Ok(());
        }
        let essence = h.inventory_amount(PURE_ESSENCE)?;
        let rune = if h.item_name(node.id)?.contains("rune") {
            rune_for_item(node.id).ok_or(Error::Null)?.item
        } else {
            let t = talisman_for_item(node.id).ok_or(Error::Null)?;
            rune_for_name(t.name).ok_or(Error::Null)?.item
        };
        let runes = h.inventory_amount(rune)?;
        let amount = essence.min(runes);
        if h.remove_item(PURE_ESSENCE, amount)? && h.remove_item(rune, amount)? {
            let combo = self.combo.ok_or(Error::Null)?;
            for _ in 0..amount {
                if random_range(h, 1, 3)? == 1 || h.equipment_contains(BINDING_NECKLACE)? {
                    h.add_item_or_drop(combo.item, 1)?;
                    h.reward_xp(RUNECRAFTING, combo.experience)?;
                }
            }
            if h.equipment_contains(BINDING_NECKLACE)? {
                // get(SLOT_AMULET).setCharge(get(SLOT_AMULET).getCharge() - 1):
                // the receiver is read before the argument.
                let receiver = h.equipment_item(SLOT_AMULET)?;
                h.equipment_item(SLOT_AMULET)?.ok_or(Error::Null)?;
                let charge = h.equipment_charge(SLOT_AMULET)?;
                receiver.ok_or(Error::Null)?;
                h.set_equipment_charge(SLOT_AMULET, charge.wrapping_sub(1))?;
                h.equipment_item(SLOT_AMULET)?.ok_or(Error::Null)?;
                let charge = h.equipment_charge(SLOT_AMULET)?;
                if 1000i32.wrapping_sub(charge) > 14
                    && h.equipment_remove(BINDING_NECKLACE, true)?
                {
                    h.message("Your binding necklace crumbles into dust.")?;
                }
            }
        }
        Ok(())
    }

    /// `hasSpellImbue()`.
    fn has_spell_imbue<H: Host + ?Sized>(&self, h: &mut H) -> Result<bool> {
        let until = h.attribute_int("spell:imbue", 0)?;
        Ok(until > h.world_ticks()?)
    }

    /// `getMultiplier()`.
    pub fn multiplier<H: Host + ?Sized>(&self, h: &mut H) -> Result<i32> {
        if self.altar.is_ourania() {
            return Ok(1);
        }
        let level = h.dyn_level(RUNECRAFTING)?;
        let revision = h.formula_revision()?;
        let diary = h.diary_complete("LUMBRIDGE", 1)?;
        multiplier(h, level, self.rune().ok_or(Error::Null)?, revision, diary)
    }
}

/// `RuneCraftPulse.getMultiplier(rcLevel, rune, revision, lumbridgeDiary)`.
pub fn multiplier<H: Host + ?Sized>(
    h: &mut H,
    level: i32,
    rune: &Rune,
    revision: i32,
    diary: bool,
) -> Result<i32> {
    let levels = rune.multiple;
    let mut i: i32 = 0;
    for l in levels {
        if level >= *l {
            i += 1;
        }
    }
    if levels.len() as i32 > i && revision >= 573 {
        let at = |k: i32| {
            usize::try_from(k)
                .ok()
                .and_then(|k| levels.get(k).copied())
                .ok_or(Error::Index)
        };
        let a = at(i - 1)?.max(rune.level);
        let b = at(i)?;
        if b <= 99 || revision >= 581 {
            let chance = (f64::from(level) - f64::from(a)) / (f64::from(b) - f64::from(a));
            if random_double(h, 0.0, 1.0)? < chance {
                i += 1;
            }
        }
    }
    if diary && matches!(rune.name, "AIR" | "WATER" | "FIRE" | "EARTH") && get_random(h, 10)? == 0 {
        i += 1;
    }
    Ok(if i != 0 { i } else { 1 })
}

/// `RandomFunction.random(a, b)`.
pub fn random_range<H: Host + ?Sized>(h: &mut H, a: i32, b: i32) -> Result<i32> {
    let n = b.wrapping_sub(a).wrapping_abs();
    Ok(a.min(b).wrapping_add(if n == 0 { 0 } else { h.random(n)? }))
}

/// `RandomFunction.random(double a, double b)`.
pub fn random_double<H: Host + ?Sized>(h: &mut H, a: f64, b: f64) -> Result<f64> {
    let min = a.min(b);
    let max = a.max(b);
    Ok(min + (max - min) * h.next_double()?)
}

/// `RandomFunction.getRandom(maxValue)`: `(int) (Math.random() * (max + 1))`.
pub fn get_random<H: Host + ?Sized>(h: &mut H, max: i32) -> Result<i32> {
    Ok((h.math_random()? * f64::from(max.wrapping_add(1))) as i32)
}

/// `String.toLowerCase()` of an item name.
fn java_lower(text: &str) -> String {
    rs09_game_core::java_lower::lowercase_root(text)
}

/// `CombinationRune.forAltar(altar, item)`: `None` for no combination.
pub fn combination_for_altar<H: Host + ?Sized>(
    h: &mut H,
    altar: Option<&'static Altar>,
    item: i32,
) -> Result<Option<&'static CombinationRune>> {
    for rune in &COMBINATION_RUNES {
        for alt in rune.altars {
            if Some(alt) == altar.map(|a| a.name) {
                let element = if h.item_name(item)?.contains("talisman") {
                    talisman_for_item(item).ok_or(Error::Null)?.name
                } else {
                    rune_for_item(item).ok_or(Error::Null)?.name
                };
                if alt == element {
                    continue;
                }
                if rune.runes.contains(&element) {
                    return Ok(Some(rune));
                }
            }
        }
    }
    Ok(None)
}

/// `CombinationRunePlugin`'s used items (its constructor's).
pub const COMBINATION_USED: [i32; 8] = [1438, 1444, 1440, 1442, 555, 557, 556, 554];

/// `CombinationRunePlugin.handle(event)`: the used item and the altar.
pub fn combination_handle<H: Host + ?Sized>(h: &mut H, used: Used, with: i32) -> Result<bool> {
    let altar = super::altar_for_object(with);
    let Some(combo) = combination_for_altar(h, altar, used.id)? else {
        return Ok(false);
    };
    let altar = altar.ok_or(Error::Null)?;
    h.run_rune_craft(RuneCraftPulse::new(altar, Some(used), true, Some(combo)))?;
    Ok(true)
}
