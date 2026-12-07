//! `Patch`: one player's state of one `FarmingPatch`. Its growth state is the
//! player's varbit (`getCurrentState`/`setCurrentState`); the other fields
//! are the class's own.
use super::{
    CompostType, Error, FarmingPatch, Host, Level, PatchType, Plantable, Result, minutes_to_millis,
    random, roll,
};

/// The flower patch an allotment's `isFlowerProtected` reads
/// (`getPatchFor(player, false)`): its plantable and `isGrown()`, or `None`
/// when the map holds no patch for it (a fresh `Patch` has no plantable).
pub type FlowerState = Option<(Option<Plantable>, bool)>;

const ORIGIN: &str = "Patch";

#[derive(Clone, Debug, PartialEq)]
pub struct Patch {
    pub patch: FarmingPatch,
    pub plantable: Option<Plantable>,
    pub current_growth_stage: i32,
    pub is_diseased: bool,
    pub is_dead: bool,
    pub is_watered: bool,
    pub next_growth: i64,
    pub harvest_amt: i32,
    pub is_check_health: bool,
    pub disease_mod: i32,
    pub compost: CompostType,
    pub protection_paid: bool,
    pub crop_lives: i32,
}

/// `checkablePatches`.
const CHECKABLE: [PatchType; 6] = [
    PatchType::TreePatch,
    PatchType::BushPatch,
    PatchType::FruitTreePatch,
    PatchType::SpiritTreePatch,
    PatchType::CactusPatch,
    PatchType::CalquatTreePatch,
];

impl Patch {
    /// `Patch(player, patch)`.
    pub fn new(patch: FarmingPatch) -> Self {
        Self::with(patch, None, 0, false, false, false, 0, 0, false)
    }

    /// The primary constructor.
    #[allow(clippy::too_many_arguments)]
    pub fn with(
        patch: FarmingPatch,
        plantable: Option<Plantable>,
        current_growth_stage: i32,
        is_diseased: bool,
        is_dead: bool,
        is_watered: bool,
        next_growth: i64,
        harvest_amt: i32,
        is_check_health: bool,
    ) -> Self {
        Self {
            patch,
            plantable,
            current_growth_stage,
            is_diseased,
            is_dead,
            is_watered,
            next_growth,
            harvest_amt,
            is_check_health,
            disease_mod: 0,
            compost: CompostType::None,
            protection_paid: false,
            crop_lives: 3,
        }
    }

    fn value(&self) -> i32 {
        self.plantable.map_or(0, |p| p.row().value)
    }
    fn plantable_nn(&self) -> Result<Plantable> {
        self.plantable.ok_or(Error::Null)
    }
    fn kind(&self) -> PatchType {
        self.patch.patch_type()
    }

    /// `setNewHarvestAmount()`.
    pub fn set_new_harvest_amount(&mut self) {
        let compost_mod = match self.compost {
            CompostType::None => 0,
            CompostType::Compost => 1,
            CompostType::Supercompost => 2,
        };
        self.harvest_amt = match self.plantable {
            Some(Plantable::LIMPWURT_SEED) | Some(Plantable::WOAD_SEED) => 3,
            Some(Plantable::MUSHROOM_SPORE) => 6,
            Some(Plantable::WILLOW_SAPLING) => 0,
            _ => 1,
        };
        if let Some(p) = self.plantable {
            let applicable = p.row().applicable_patch;
            if !matches!(
                applicable,
                PatchType::FlowerPatch
                    | PatchType::BelladonnaPatch
                    | PatchType::MushroomPatch
                    | PatchType::EvilTurnipPatch
            ) {
                self.harvest_amt = self.harvest_amt.wrapping_add(compost_mod);
            }
        }
        self.crop_lives = 3 + compost_mod;
    }

    /// `rollLivesDecrement(farmingLevel, magicSecateurs)`.
    pub fn roll_lives_decrement(
        &mut self,
        h: &mut impl Host,
        farming_level: i32,
        magic_secateurs: bool,
    ) -> Result<()> {
        if self.kind() == PatchType::HerbPatch {
            let base = match self.plantable {
                Some(Plantable::GUAM_SEED) => Some(24),
                Some(Plantable::MARRENTILL_SEED) => Some(28),
                Some(Plantable::TARROMIN_SEED) => Some(31),
                Some(Plantable::HARRALANDER_SEED) => Some(36),
                Some(Plantable::GOUT_TUBER) => Some(39),
                Some(Plantable::RANARR_SEED) => Some(39),
                Some(Plantable::SPIRIT_WEED_SEED) => Some(43),
                Some(Plantable::TOADFLAX_SEED) => Some(43),
                Some(Plantable::IRIT_SEED) => Some(46),
                Some(Plantable::AVANTOE_SEED) => Some(50),
                Some(Plantable::KWUARM_SEED) => Some(54),
                Some(Plantable::SNAPDRAGON_SEED) => Some(57),
                Some(Plantable::CADANTINE_SEED) => Some(60),
                Some(Plantable::LANTADYME_SEED) => Some(64),
                Some(Plantable::DWARF_WEED_SEED) => Some(67),
                Some(Plantable::TORSTOL_SEED) => Some(71),
                _ => None,
            };
            let mut herb_save_low = match base {
                Some(b) => i32::wrapping_add(b, farming_level).min(80),
                None => -1,
            };
            if magic_secateurs {
                herb_save_low = (1.10 * f64::from(herb_save_low)).ceil() as i32;
            }
            let rand = random(h, 256)?;
            if rand > herb_save_low {
                self.crop_lives = self.crop_lives.wrapping_sub(1);
            }
        } else {
            let mut chance = match self.kind() {
                PatchType::Allotment => 8,
                PatchType::HopsPatch => 6,
                PatchType::CactusPatch => 3,
                _ => 0,
            };
            if magic_secateurs {
                chance += (1.10 * f64::from(chance)).ceil() as i32;
            }
            if roll(h, chance)? {
                self.crop_lives = self.crop_lives.wrapping_sub(1);
            }
        }
        if self.crop_lives <= 0 {
            self.clear(h)?;
        }
        Ok(())
    }

    /// `isWeedy()`.
    pub fn is_weedy(&self, h: &mut impl Host) -> Result<bool> {
        Ok((0..=2).contains(&self.current_state(h)?))
    }

    /// `isChoppedFruitTree()`.
    pub fn is_chopped_fruit_tree(&self, h: &mut impl Host) -> Result<bool> {
        Ok(self.kind() == PatchType::FruitTreePatch
            && self.current_state(h)? == self.value().wrapping_add(25))
    }

    /// `isEmptyAndWeeded()`.
    pub fn is_empty_and_weeded(&self, h: &mut impl Host) -> Result<bool> {
        Ok(self.current_state(h)? == 3)
    }

    /// `getCurrentState()`.
    pub fn current_state(&self, h: &mut impl Host) -> Result<i32> {
        h.varbit(self.patch.varbit())
    }

    /// `setCurrentState(state)`.
    pub fn set_current_state(&mut self, h: &mut impl Host, state: i32) -> Result<()> {
        h.set_varbit(self.patch.varbit(), state)?;
        self.update_bit(h)
    }

    /// `setVisualState(state)`.
    pub fn set_visual_state(&mut self, h: &mut impl Host, state: i32) -> Result<()> {
        let state = self.ensure_state_sanity(h, state)?;
        h.set_varbit(self.patch.varbit(), state)
    }

    fn plantable_name(&self) -> &'static str {
        self.plantable.map_or("none", |p| p.row().name)
    }

    /// `ensureStateSanity(state)`.
    pub fn ensure_state_sanity(&mut self, h: &mut impl Host, state: i32) -> Result<i32> {
        let Some(def) = h.patch_definition(self.patch.varbit())? else {
            return Ok(state);
        };
        if def.child_name_at(state) == def.child_name_at(3) {
            if state & 0x40 != 0 {
                self.is_dead = false;
                self.is_watered = false;
                let username = h.username()?;
                let message = format!(
                    "Patch for {username} at varbit {} with plantable {} was set to watered/dead at stage {}, which isn't valid.",
                    self.patch.varbit(),
                    self.plantable_name(),
                    self.current_growth_stage
                );
                h.log(ORIGIN, Level::Debug, &message)?;
                return Ok(state & !0x40);
            } else if state & 0x80 != 0 {
                self.is_diseased = false;
                let username = h.username()?;
                let message = format!(
                    "Patch for {username} at varbit {} with plantable {} was set to diseased at stage {}, which isn't valid.",
                    self.patch.varbit(),
                    self.plantable_name(),
                    self.current_growth_stage
                );
                h.log(ORIGIN, Level::Debug, &message)?;
                return Ok(state & !0x80);
            } else if (0..=3).contains(&state) {
            } else {
                let username = h.username()?;
                let message = format!(
                    "Patch for {username} at varbit {} with plantable {} was set to state {state} at growth stage {}, which isn't valid. We're not sure why this is happening.",
                    self.patch.varbit(),
                    self.plantable_name(),
                    self.current_growth_stage
                );
                h.log(ORIGIN, Level::Err, &message)?;
            }
        }
        Ok(state)
    }

    /// `isFertilized()`.
    pub fn is_fertilized(&self) -> bool {
        self.compost != CompostType::None
    }

    /// `isGrown()`.
    pub fn is_grown(&self) -> bool {
        self.current_growth_stage == self.plantable.map_or(0, |p| p.row().stages)
    }

    /// `updateBit()`.
    pub fn update_bit(&mut self, h: &mut impl Host) -> Result<()> {
        let varbit = self.patch.varbit();
        let stage = self.current_growth_stage;
        if self.is_check_health {
            match self.kind() {
                PatchType::FruitTreePatch => {
                    let p = self.plantable_nn()?.row();
                    h.set_varbit(varbit, p.value + p.stages + 20)
                }
                PatchType::BushPatch => {
                    let p = self.plantable_nn()?;
                    h.set_varbit(
                        varbit,
                        250 + (p.ordinal() - Plantable::REDBERRY_SEED.ordinal()),
                    )
                }
                PatchType::CactusPatch => h.set_varbit(varbit, 31),
                PatchType::TreePatch => {
                    let p = self.plantable_nn()?.row();
                    h.set_varbit(varbit, p.value + p.stages)
                }
                PatchType::SpiritTreePatch => {
                    let p = self.plantable_nn()?.row();
                    h.set_varbit(varbit, p.value + p.stages + 24)
                }
                PatchType::CalquatTreePatch => h.set_varbit(varbit, 34),
                other => h.log(
                    ORIGIN,
                    Level::Warn,
                    &format!(
                        "Invalid setting of isCheckHealth for patch type: {}at{}",
                        other.name(),
                        self.patch.name()
                    ),
                ),
            }
        } else {
            let value = self.value();
            match self.kind() {
                PatchType::Allotment | PatchType::FlowerPatch | PatchType::HopsPatch => {
                    let mut state = value.wrapping_add(stage);
                    if self.is_watered || self.is_dead {
                        state |= 0x40;
                    }
                    if self.is_diseased {
                        state |= 0x80;
                    }
                    if state != h.varbit(varbit)? {
                        self.set_visual_state(h, state)?;
                    }
                    Ok(())
                }
                PatchType::BushPatch => {
                    if self.is_dead {
                        let v = self.bush_death_value();
                        self.set_visual_state(h, v)
                    } else if self.is_diseased {
                        let v = self.bush_disease_value();
                        self.set_visual_state(h, v)
                    } else {
                        Ok(())
                    }
                }
                PatchType::TreePatch => {
                    let mut state = h.varbit(varbit)?;
                    if self.is_dead {
                        state |= 0x80;
                    } else if self.is_diseased {
                        state |= 0x40;
                    }
                    if state != h.varbit(varbit)? {
                        self.set_visual_state(h, state)?;
                    }
                    Ok(())
                }
                PatchType::SpiritTreePatch => self.offsets(h, 24, 12),
                PatchType::FruitTreePatch => self.offsets(h, 18, 12),
                PatchType::BelladonnaPatch => {
                    if self.is_dead {
                        self.set_visual_state(h, value + stage + 7)
                    } else if self.is_diseased {
                        self.set_visual_state(h, value + stage + 4)
                    } else {
                        self.set_visual_state(h, value + stage)
                    }
                }
                PatchType::CactusPatch => self.offsets(h, 16, 10),
                PatchType::HerbPatch => {
                    if self.is_dead {
                        let v = self.herb_death_value();
                        self.set_visual_state(h, v)
                    } else if self.is_diseased {
                        let v = self.herb_disease_value();
                        self.set_visual_state(h, v)
                    } else {
                        let mut state = value.wrapping_add(stage);
                        if self.patch == FarmingPatch::TROLL_STRONGHOLD_HERB
                            && self.plantable == Some(Plantable::SPIRIT_WEED_SEED)
                        {
                            state = 4 + stage;
                        }
                        self.set_visual_state(h, state)
                    }
                }
                PatchType::MushroomPatch => self.offsets(h, 16, 11),
                PatchType::CalquatTreePatch => self.offsets(h, 21, 14),
                other => h.log(
                    ORIGIN,
                    Level::Warn,
                    &format!(
                        "Invalid patch type attempted to be displayed: {}",
                        other.name()
                    ),
                ),
            }
        }
    }

    /// The death/disease branches that add a fixed offset to the state.
    fn offsets(&mut self, h: &mut impl Host, death: i32, disease: i32) -> Result<()> {
        let base = self.value().wrapping_add(self.current_growth_stage);
        if self.is_dead {
            self.set_visual_state(h, base + death)
        } else if self.is_diseased {
            self.set_visual_state(h, base + disease)
        } else {
            Ok(())
        }
    }

    /// `cureDisease()`.
    pub fn cure_disease(&mut self, h: &mut impl Host) -> Result<()> {
        h.set_varbit(
            self.patch.varbit(),
            self.value().wrapping_add(self.current_growth_stage),
        )?;
        self.is_diseased = false;
        self.update_bit(h)
    }

    /// `water()`.
    pub fn water(&mut self, h: &mut impl Host) -> Result<()> {
        self.is_watered = true;
        self.update_bit(h)
    }

    fn bush_disease_value(&self) -> i32 {
        let base = self.value() + self.current_growth_stage;
        match self.plantable {
            Some(Plantable::POISON_IVY_SEED) => base + 12,
            Some(Plantable::REDBERRY_SEED) | Some(Plantable::CADAVABERRY_SEED) => base + 65,
            _ => base + 64,
        }
    }

    fn bush_death_value(&self) -> i32 {
        let base = self.value() + self.current_growth_stage;
        match self.plantable {
            Some(Plantable::POISON_IVY_SEED) => base + 20,
            Some(Plantable::REDBERRY_SEED)
            | Some(Plantable::CADAVABERRY_SEED)
            | Some(Plantable::WHITEBERRY_SEED) => base + 129,
            _ => base + 128,
        }
    }

    fn herb_disease_value(&self) -> i32 {
        let stage = self.current_growth_stage;
        if self.plantable.map_or(-1, |p| p.row().value) <= 103 {
            let ordinal = self.plantable.map_or(0, |p| p.ordinal());
            128 + (ordinal - Plantable::GUAM_SEED.ordinal()) * 3 + stage - 1
        } else if self.plantable == Some(Plantable::SPIRIT_WEED_SEED) {
            211 + stage - 1
        } else {
            198 + stage - 1
        }
    }

    fn herb_death_value(&self) -> i32 {
        if self.plantable == Some(Plantable::GOUT_TUBER) {
            201 + self.current_growth_stage - 1
        } else {
            170 + self.current_growth_stage - 1
        }
    }

    /// `grow()`.
    fn grow(&mut self, h: &mut impl Host, flower: FlowerState) -> Result<()> {
        let scarecrow_growing = self.plantable == Some(Plantable::SCARECROW) && !self.is_grown();
        if (self.is_weedy(h)? || self.is_empty_and_weeded(h)? || scarecrow_growing)
            && self.current_state(h)? > 0
        {
            self.next_growth = h.now()?.wrapping_add(60000);
            let state = self.current_state(h)?;
            self.set_current_state(h, state - 1)?;
            self.current_growth_stage = self.current_growth_stage.wrapping_sub(1);
            return Ok(());
        }
        if self.is_diseased {
            self.is_dead = true;
            return Ok(());
        }
        self.disease_mod = if self.disease_mod < 0 {
            -128
        } else {
            match self.compost {
                CompostType::None => 0,
                CompostType::Compost => 8,
                CompostType::Supercompost => 13,
            }
        };
        if self.patch != FarmingPatch::TROLL_STRONGHOLD_HERB
            && random(h, 128)? <= 17 - self.disease_mod
            && !self.is_watered
            && !self.is_grown()
            && !self.protection_paid
            && !self.is_flower_protected(flower)
            && self.kind() != PatchType::EvilTurnipPatch
            && self.plantable != Some(Plantable::POISON_IVY_SEED)
            && self.current_growth_stage != 0
        {
            self.is_diseased = true;
            if self.disease_mod < 0 {
                self.disease_mod = 0;
            }
            return Ok(());
        }
        let stages = self.plantable.map(|p| p.row().stages);
        if self.is_checkable()
            && self.plantable.is_some()
            && stages == Some(self.current_growth_stage + 1)
        {
            self.is_check_health = true;
        }
        if matches!(
            self.kind(),
            PatchType::FruitTreePatch
                | PatchType::BushPatch
                | PatchType::CactusPatch
                | PatchType::CalquatTreePatch
        ) && stages == Some(self.current_growth_stage)
        {
            let count = self.fruit_or_berry_count(h)?;
            let restock = match self.kind() {
                PatchType::BushPatch => count < 4,
                PatchType::FruitTreePatch => count < 6,
                PatchType::CactusPatch => count < 3,
                _ => count < 6,
            };
            if restock {
                let state = self.current_state(h)?;
                self.set_current_state(h, state + 1)?;
            }
        }
        if self.kind() == PatchType::TreePatch && self.harvest_amt < 6 {
            self.harvest_amt += 1;
        }
        if stages.unwrap_or(0) > self.current_growth_stage && !self.is_grown() {
            self.current_growth_stage += 1;
            let state = self.current_state(h)?;
            self.set_current_state(h, state + 1)?;
            self.is_watered = false;
        }
        Ok(())
    }

    /// `regrowIfTreeStump()`.
    pub fn regrow_if_tree_stump(&mut self, h: &mut impl Host) -> Result<()> {
        if self.kind() == PatchType::TreePatch
            && let Some(p) = self.plantable
        {
            let row = p.row();
            if self.current_state(h)? == row.value + row.stages + 2 {
                let state = self.current_state(h)?;
                self.set_current_state(h, state - 1)?;
                self.is_watered = false;
            }
        }
        Ok(())
    }

    /// `update()`: `flower` is what `isFlowerProtected` would read.
    pub fn update(&mut self, h: &mut impl Host, flower: FlowerState) -> Result<()> {
        self.grow(h, flower)?;
        self.update_bit(h)
    }

    /// `plant(plantable)`.
    pub fn plant(&mut self, h: &mut impl Host, plantable: Plantable) -> Result<()> {
        let minutes = plantable.row().applicable_patch.stage_growth_time();
        self.next_growth = h.now()?.wrapping_add(minutes_to_millis(i64::from(minutes)));
        self.plantable = Some(plantable);
        self.is_dead = false;
        self.is_diseased = false;
        self.current_growth_stage = 0;
        self.set_current_state(h, plantable.row().value)
    }

    /// `clear()`.
    pub fn clear(&mut self, h: &mut impl Host) -> Result<()> {
        self.is_check_health = false;
        self.is_diseased = false;
        self.is_dead = false;
        self.plantable = None;
        h.set_varbit(self.patch.varbit(), 0)?;
        self.next_growth = 0;
        self.current_growth_stage = 3;
        self.set_current_state(h, 3)?;
        self.compost = CompostType::None;
        self.protection_paid = false;
        Ok(())
    }

    /// `getFruitOrBerryCount()`.
    pub fn fruit_or_berry_count(&self, h: &mut impl Host) -> Result<i32> {
        let Some(p) = self.plantable else {
            return Ok(0);
        };
        let row = p.row();
        Ok(self.current_state(h)? - row.value - row.stages)
    }

    /// `getStageGrowthMinutes()`.
    pub fn stage_growth_minutes(&self) -> i32 {
        let mut minutes = self.kind().stage_growth_time();
        if matches!(
            self.kind(),
            PatchType::FruitTreePatch | PatchType::CalquatTreePatch
        ) && self.is_grown()
        {
            minutes = 40;
        } else if self.plantable == Some(Plantable::WILLOW_SAPLING) && self.is_grown() {
            minutes = 5;
        }
        minutes
    }

    /// The flower patch `isFlowerProtected` reads, if any.
    pub fn flower_patch(&self) -> Option<FarmingPatch> {
        if self.kind() != PatchType::Allotment {
            return None;
        }
        match self.patch {
            FarmingPatch::S_FALADOR_ALLOTMENT_SE | FarmingPatch::S_FALADOR_ALLOTMENT_NW => {
                Some(FarmingPatch::S_FALADOR_FLOWER_C)
            }
            FarmingPatch::ARDOUGNE_ALLOTMENT_S | FarmingPatch::ARDOUGNE_ALLOTMENT_N => {
                Some(FarmingPatch::ARDOUGNE_FLOWER_C)
            }
            FarmingPatch::CATHERBY_ALLOTMENT_S | FarmingPatch::CATHERBY_ALLOTMENT_N => {
                Some(FarmingPatch::CATHERBY_FLOWER_C)
            }
            FarmingPatch::PORT_PHAS_ALLOTMENT_SE | FarmingPatch::PORT_PHAS_ALLOTMENT_NW => {
                Some(FarmingPatch::PORT_PHAS_FLOWER_C)
            }
            _ => None,
        }
    }

    /// `isFlowerProtected()` over the flower patch's state.
    pub fn is_flower_protected(&self, flower: FlowerState) -> bool {
        if self.flower_patch().is_none() {
            return false;
        }
        let (plantable, grown) = flower.unwrap_or((None, false));
        let protection = self.plantable.and_then(|p| p.row().protection_flower);
        if plantable == Some(Plantable::SCARECROW) && plantable == protection {
            return true;
        }
        plantable.is_some()
            && (plantable == protection || plantable == Plantable::for_item_id(14589))
            && grown
    }

    /// `isCheckable()`.
    pub fn is_checkable(&self) -> bool {
        CHECKABLE.contains(&self.kind())
    }
}
