//! `CropGrowth`: the persistent, soft timer ("farming:crops", 500 ticks)
//! that holds a player's patches and grows them on the real-time clock.
//!
//! The original keeps the patches in a `HashMap<FarmingPatch, Patch>`,
//! whose iteration order follows the enum constants' identity hash codes
//! (different on every JVM run); here they are kept in insertion order.
//! The corpus replays the order the original iterated.
use super::{
    Error, FarmingPatch, Host, Patch, PatchType, Plantable, Result, minutes_to_millis,
    patch::FlowerState, seconds_to_ticks,
};
use crate::definitions::item_config::json::Json;

/// The timer's identifier.
pub const IDENTIFIER: &str = "farming:crops";
/// The timer's class name.
pub const CLASS: &str = "CropGrowth";
/// The constructor's run interval.
pub const INTERVAL: i32 = 500;

/// The timer's fields: `patchMap`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Crops {
    pub patches: Vec<(FarmingPatch, Patch)>,
}

impl Crops {
    /// The index of `fp`'s patch in the map.
    pub fn index(&self, fp: FarmingPatch) -> Option<usize> {
        self.patches.iter().position(|(k, _)| *k == fp)
    }

    /// `getPatch(patch, addPatch)`: the map's patch, or a new one (added
    /// when `add`). Returns its index, or `None` for a new patch not added.
    pub fn get_patch(&mut self, fp: FarmingPatch, add: bool) -> Option<usize> {
        if let Some(i) = self.index(fp) {
            return Some(i);
        }
        if add {
            self.patches.push((fp, Patch::new(fp)));
            return Some(self.patches.len() - 1);
        }
        None
    }

    /// `getPatches()`.
    pub fn values(&self) -> impl Iterator<Item = &Patch> {
        self.patches.iter().map(|(_, p)| p)
    }

    /// What `isFlowerProtected` reads for the patch at `index`.
    pub fn flower(&self, index: usize) -> FlowerState {
        let fp = self.patches[index].1.flower_patch()?;
        let i = self.index(fp)?;
        let p = &self.patches[i].1;
        Some((p.plantable, p.is_grown()))
    }

    /// `patch.update()` for the patch at `index`.
    pub fn update(&mut self, h: &mut impl Host, index: usize) -> Result<()> {
        let flower = self.flower(index);
        self.patches[index].1.update(h, flower)
    }

    /// `onRegister`: `runOfflineCatchupLogic()`.
    pub fn on_register(&mut self, h: &mut impl Host) -> Result<()> {
        for index in 0..self.patches.len() {
            let patch = &self.patches[index].1;
            let kind = patch.patch.patch_type();
            let grown = patch.is_grown();
            let count = patch.fruit_or_berry_count(h)?;
            let should = !grown
                || (kind == PatchType::BushPatch && count < 4)
                || (kind == PatchType::FruitTreePatch && count < 6)
                || (patch.plantable == Some(Plantable::WILLOW_SAPLING) && patch.harvest_amt < 6);
            if !(should && !patch.is_dead && !patch.is_chopped_fruit_tree(h)?) {
                continue;
            }
            let mut stages: i32 = if !grown {
                if patch.is_weedy(h)? || patch.is_empty_and_weeded(h)? {
                    patch.current_growth_stage % 4
                } else {
                    let p = patch.plantable.ok_or(Error::Null)?;
                    p.row().stages.wrapping_sub(patch.current_growth_stage)
                }
            } else {
                0
            };
            if patch.plantable.is_some() {
                if kind == PatchType::BushPatch {
                    let c = patch.fruit_or_berry_count(h)?;
                    stages = stages.wrapping_add(4.min(4 - c));
                }
                if kind == PatchType::FruitTreePatch {
                    let c = patch.fruit_or_berry_count(h)?;
                    stages = stages.wrapping_add(6.min(6 - c));
                }
                if patch.plantable == Some(Plantable::WILLOW_SAPLING) {
                    stages = stages.wrapping_add(6.min(6 - patch.harvest_amt));
                }
            }
            let now = h.now()?;
            let mut simulated = patch.next_growth;
            while simulated < now
                && {
                    let go = stages > 0;
                    stages = stages.wrapping_sub(1);
                    go
                }
                && !self.patches[index].1.is_dead
            {
                let step =
                    minutes_to_millis(i64::from(self.patches[index].1.stage_growth_minutes()));
                self.update(h, index)?;
                simulated = simulated.wrapping_add(step);
            }
        }
        Ok(())
    }

    /// `getInitialRunDelay()`: ticks to the next five-minute mark of the
    /// real-time clock.
    pub fn initial_delay(h: &mut impl Host) -> Result<i32> {
        let minute = h.minute()?;
        let until = 5 - minute % 5;
        let ticks = seconds_to_ticks(until * 60);
        h.debug(&format!(
            "[CropGrowth] Scheduled first growth cycle for {ticks} ticks from now."
        ))?;
        Ok(ticks)
    }

    /// `run(entity)`: whether the timer runs again.
    pub fn run(&mut self, h: &mut impl Host) -> Result<bool> {
        let mut remove = Vec::new();
        for index in 0..self.patches.len() {
            let state = self.patches[index].1.current_state(h)?;
            if (1..=3).contains(&state) && self.patches[index].1.next_growth == 0 {
                self.patches[index].1.next_growth = h.now()?.wrapping_add(60000);
                continue;
            }
            let patch = &self.patches[index].1;
            if patch.next_growth < h.now()?.wrapping_add(240_000)
                && !patch.is_dead
                && !patch.is_chopped_fruit_tree(h)?
            {
                let minutes = i64::from(patch.stage_growth_minutes());
                self.patches[index].1.next_growth =
                    h.now()?.wrapping_add(minutes_to_millis(minutes));
                self.update(h, index)?;
            }
            if self.patches[index].1.current_state(h)? == 0 {
                remove.push(self.patches[index].0);
            }
        }
        self.patches.retain(|(fp, _)| !remove.contains(fp));
        Ok(!self.patches.is_empty())
    }

    /// `save(root, entity)`.
    pub fn save(&self, h: &mut impl Host, root: &mut Json) -> Result<()> {
        let mut patches = Vec::new();
        for (key, patch) in &self.patches {
            let mut p = Json::object();
            let mut put = |k: &str, v: Json| p.put(k, v).map(|_| ()).map_err(|_| Error::Cast);
            put("patch-ordinal", Json::Int(i64::from(key.ordinal())))?;
            put(
                "patch-plantable-ordinal",
                Json::Int(patch.plantable.map_or(-1, |p| i64::from(p.ordinal()))),
            )?;
            put("patch-watered", Json::Bool(patch.is_watered))?;
            put("patch-diseased", Json::Bool(patch.is_diseased))?;
            put("patch-dead", Json::Bool(patch.is_dead))?;
            put(
                "patch-stage",
                Json::Int(i64::from(patch.current_growth_stage)),
            )?;
            let state = patch.current_state(h)?;
            let mut put = |k: &str, v: Json| p.put(k, v).map(|_| ()).map_err(|_| Error::Cast);
            put("patch-state", Json::Int(i64::from(state)))?;
            put("patch-nextGrowth", Json::Int(patch.next_growth))?;
            put("patch-harvestAmt", Json::Int(i64::from(patch.harvest_amt)))?;
            put("patch-checkHealth", Json::Bool(patch.is_check_health))?;
            put(
                "patch-compost",
                Json::Int(i64::from(patch.compost.ordinal())),
            )?;
            put("patch-paidprot", Json::Bool(patch.protection_paid))?;
            put("patch-croplives", Json::Int(i64::from(patch.crop_lives)))?;
            patches.push(p);
        }
        root.put("patches", Json::Array(patches))
            .map(|_| ())
            .map_err(|_| Error::Cast)
    }

    /// `parse(root, entity)`.
    pub fn parse(&mut self, h: &mut impl Host, root: &Json) -> Result<()> {
        let data = match root.get("patches") {
            Some(Json::Array(rows)) => rows,
            None | Some(Json::Null) => return Err(Error::Null),
            Some(_) => return Err(Error::Cast),
        };
        for d in data {
            let p = match d {
                Json::Object(_) => d,
                Json::Null => return Err(Error::Null),
                _ => return Err(Error::Cast),
            };
            let int = |key: &str| -> Result<i32> {
                let text = p.get(key).unwrap_or(&Json::Null).text();
                rs09_game_core::java_string::parse_i32(&text).ok_or(Error::Number)
            };
            let boolean = |key: &str| -> Result<bool> {
                match p.get(key) {
                    Some(Json::Bool(v)) => Ok(*v),
                    None | Some(Json::Null) => Err(Error::Null),
                    Some(_) => Err(Error::Cast),
                }
            };
            let patch_ordinal = int("patch-ordinal")?;
            let plantable_ordinal = int("patch-plantable-ordinal")?;
            let watered = boolean("patch-watered")?;
            let diseased = boolean("patch-diseased")?;
            let dead = boolean("patch-dead")?;
            let stage = int("patch-stage")?;
            let next_growth = {
                let text = p.get("patch-nextGrowth").unwrap_or(&Json::Null).text();
                rs09_game_core::java_string::parse_i64(&text).ok_or(Error::Number)?
            };
            let harvest_amt = match p.get("patch-harvestAmt") {
                None | Some(Json::Null) => 0,
                Some(v) => {
                    rs09_game_core::java_string::parse_i32(&v.text()).ok_or(Error::Number)?
                }
            };
            let check_health = boolean("patch-checkHealth")?;
            let saved_state = int("patch-state")?;
            let compost_ordinal = int("patch-compost")?;
            let protection_paid = boolean("patch-paidprot")?;
            let crop_lives = match p.get("patch-croplives") {
                None | Some(Json::Null) => 3,
                Some(v) => {
                    rs09_game_core::java_string::parse_i32(&v.text()).ok_or(Error::Number)?
                }
            };
            let fp = usize::try_from(patch_ordinal)
                .ok()
                .filter(|i| *i < FarmingPatch::COUNT)
                .map(FarmingPatch)
                .ok_or(Error::Index)?;
            let plantable = if plantable_ordinal != -1 {
                Some(
                    usize::try_from(plantable_ordinal)
                        .ok()
                        .filter(|i| *i < Plantable::COUNT)
                        .map(Plantable)
                        .ok_or(Error::Index)?,
                )
            } else {
                None
            };
            let mut patch = Patch::with(
                fp,
                plantable,
                stage,
                diseased,
                dead,
                watered,
                next_growth,
                harvest_amt,
                check_health,
            );
            patch.crop_lives = crop_lives;
            patch.compost = *usize::try_from(compost_ordinal)
                .ok()
                .and_then(|i| super::CompostType::ALL.get(i))
                .ok_or(Error::Index)?;
            patch.protection_paid = protection_paid;
            patch.set_current_state(h, saved_state)?;
            let value = patch.plantable.map_or(0, |p| p.row().value);
            if saved_state.wrapping_sub(value) > patch.current_growth_stage {
                patch.set_current_state(h, saved_state)?;
            } else {
                patch.set_current_state(h, value.wrapping_add(patch.current_growth_stage))?;
            }
            if self.index(fp).is_none() {
                self.patches.push((fp, patch));
            }
        }
        Ok(())
    }
}
