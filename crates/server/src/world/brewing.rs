//! Brewing: `content.global.skill.cooking.fermenting`'s `Brewable`, `Vat`
//! (with `BrewingStage` and `BrewingVat`), `BrewGrowth` (a
//! `PersistTimer(36000, "cooking:brewing", isSoft = true)` holding the
//! player's two vats), `KeldaStoutGrowth` (`PersistTimer(500,
//! "cooking:brewing-kelda", isSoft = true)` with `KeldaBypasses`),
//! `BrewingListener`, `AppleMushListener` and `CalquatDecant`'s tables,
//! `combineKegs` and `pourIntoGlass`.
//!
//! The vat map lives on the timer ([`Brewing`], the live world's
//! `Timer::content`); the handlers take the player's running BrewGrowth as
//! a slot (`None` when none runs) and report a timer `getOrStartTimer`
//! starts through [`Actions::start_growth`]. Every queued lambda is a
//! [`Script`] run by [`run_script`] with the script's stage. Every outside
//! call is a [`Host`] or [`Actions`] method.
//!
//! Checked against the JVM corpus fixtures/brewing (oracle/brewing, the
//! unchanged classes over recording adapters; the replay is
//! suite::brewing). See docs/brewing.md.
use crate::{definitions::item_config::json::Json, scripts::Strength};
use rs09_game_core::java_string;
use std::collections::BTreeMap;

pub const PACKAGE: &str = "content.global.skill.cooking.fermenting";
pub const LISTENER_CLASS: &str = "content.global.skill.cooking.fermenting.BrewingListener";
pub const MUSH_CLASS: &str = "content.global.skill.cooking.fermenting.AppleMushListener";
pub const GROWTH_CLASS: &str = "content.global.skill.cooking.fermenting.BrewGrowth";
pub const KELDA_CLASS: &str = "content.global.skill.cooking.fermenting.KeldaStoutGrowth";
/// `brewCycleTime`: six hours of ticks, BrewGrowth's run interval.
pub const CYCLE: i32 = 6 * 60 * 100;
pub const GROWTH_IDENTIFIER: &str = "cooking:brewing";
pub const KELDA_IDENTIFIER: &str = "cooking:brewing-kelda";
pub const KELDA_INTERVAL: i32 = 5 * 100;

pub const COOKING: i32 = 7;
pub const KELDAGRIM_REGION: i32 = 11679;
pub const PORT_PHASMATYS_REGION: i32 = 14747;

/// Item ids.
pub const BUCKET: i32 = 1925;
pub const BUCKET_OF_WATER: i32 = 1929;
pub const EMPTY_POT: i32 = 1931;
pub const COOKING_APPLE: i32 = 1955;
pub const BEER_GLASS: i32 = 1919;
pub const CALQUAT_KEG: i32 = 5769;
pub const ALE_YEAST: i32 = 5767;
pub const BARLEY_MALT: i32 = 6008;
pub const THE_STUFF: i32 = 8988;
pub const APPLE_MUSH: i32 = 5992;
pub const MUSHROOM: i32 = 6004;
pub const KELDA_HOPS: i32 = 6113;

/// Scenery ids.
pub const VAT_EMPTY: i32 = 7437;
pub const VAT_WATER: i32 = 7438;
pub const VAT_MALT: i32 = 7441;
pub const VAT_KELDA: i32 = 8871;
pub const VALVES: [i32; 2] = [7442, 7443];
/// `vatsNeedingYeast`.
pub const VATS_NEEDING_YEAST: [i32; 11] = [
    7444, 7449, 7454, 7459, 7464, 7469, 7474, 7479, 7484, 7489, 8871,
];
/// `drainBarrels`.
pub const DRAIN_BARRELS: [i32; 3] = [7408, 7409, 7410];
/// `barrels`.
pub const BARRELS: [i32; 21] = [
    8870, 7411, 7413, 7415, 7417, 7419, 7421, 7423, 7425, 7427, 7429, 7412, 7414, 7416, 7418, 7420,
    7422, 7424, 7426, 7428, 7430,
];
/// AppleMushListener's `emptyAppleBarrels`, `fullAppleBarrels` and
/// `appleTaps`.
pub const EMPTY_APPLE_BARRELS: [i32; 2] = [7403, 8807];
pub const FULL_APPLE_BARRELS: [i32; 2] = [7404, 8808];
pub const APPLE_TAPS: [i32; 2] = [7406, 8737];
/// The apple barrels' attribute.
pub const APPLES_ATTRIBUTE: &str = "/save:cooking:brewing-apples";

/// Animations.
pub const ANIM_POUR: i32 = 2283;
pub const ANIM_ADD: i32 = 2295;
pub const ANIM_VALVE: i32 = 780;
pub const ANIM_GLASS: i32 = 2285;
pub const ANIM_KEG: i32 = 2284;
pub const ANIM_MUSH: i32 = 2306;
/// ContentAPI `forceMove`'s default animation.
pub const FORCE_MOVE_ANIM: i32 = 819;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// A `NullPointerException` (`!!`, a missing JSON value cast).
    Null,
    /// A `ClassCastException`.
    Cast,
    /// A `NumberFormatException`.
    Number,
    /// An `ArrayIndexOutOfBoundsException`.
    Index,
    /// `Map.getValue`'s `NoSuchElementException` (a region with no vat).
    NoSuchElement,
    /// A service of the host failed or is not ported.
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

pub type Loc = [i32; 3];

/// `Brewable`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Brewable {
    DwarvenStout,
    AsgarnianAle,
    GreenmansAle,
    WizardBomb,
    DragonBitter,
    MoonlightMead,
    AxemansFolly,
    ChefsDelight,
    SlayersRespite,
    Cider,
    KeldaStout,
}

/// One `Brewable` row.
pub struct Row {
    pub display_name: &'static str,
    pub item: i32,
    pub level: i32,
    pub product: &'static [i32],
    pub xp: f64,
    pub vat_offset: i32,
    pub barrel_offset: i32,
    pub amount: i32,
}

impl Brewable {
    pub const ALL: [Brewable; 11] = [
        Brewable::DwarvenStout,
        Brewable::AsgarnianAle,
        Brewable::GreenmansAle,
        Brewable::WizardBomb,
        Brewable::DragonBitter,
        Brewable::MoonlightMead,
        Brewable::AxemansFolly,
        Brewable::ChefsDelight,
        Brewable::SlayersRespite,
        Brewable::Cider,
        Brewable::KeldaStout,
    ];
    pub const fn row(self) -> Row {
        #[allow(clippy::too_many_arguments)]
        const fn r(
            display_name: &'static str,
            item: i32,
            level: i32,
            product: &'static [i32],
            xp: f64,
            vat_offset: i32,
            barrel_offset: i32,
            amount: i32,
        ) -> Row {
            Row {
                display_name,
                item,
                level,
                product,
                xp,
                vat_offset,
                barrel_offset,
                amount,
            }
        }
        match self {
            Brewable::DwarvenStout => r(
                "Dwarven Stout",
                5994,
                19,
                &[1913, 5777, 5747, 5857],
                215.0,
                4,
                8,
                4,
            ),
            Brewable::AsgarnianAle => r(
                "Asgarnian Ale",
                5996,
                26,
                &[1905, 5785, 5739, 5865],
                248.0,
                10,
                16,
                4,
            ),
            Brewable::GreenmansAle => r(
                "Greenman's Ale",
                255,
                29,
                &[1909, 5793, 5743, 5873],
                281.0,
                16,
                24,
                4,
            ),
            Brewable::WizardBomb => r(
                "Wizard's Mind Bomb",
                5998,
                34,
                &[1907, 5801, 5741, 5881],
                341.0,
                22,
                32,
                4,
            ),
            Brewable::DragonBitter => r(
                "Dragon Bitter",
                6000,
                39,
                &[1911, 5809, 5745, 5889],
                347.0,
                28,
                40,
                4,
            ),
            Brewable::MoonlightMead => r(
                "Moonlight Mead",
                6004,
                44,
                &[2955, 5817, 5749, 5897],
                380.0,
                34,
                48,
                4,
            ),
            Brewable::AxemansFolly => r(
                "Axeman's Folly",
                6043,
                49,
                &[5751, 5825, 5753, 5905],
                413.0,
                40,
                56,
                1,
            ),
            Brewable::ChefsDelight => r(
                "Chef's Delight",
                1975,
                54,
                &[5755, 5833, 5757, 5913],
                446.0,
                46,
                64,
                4,
            ),
            Brewable::SlayersRespite => r(
                "Slayer's Respite",
                6002,
                59,
                &[5759, 5841, 5761, 5921],
                479.0,
                52,
                72,
                4,
            ),
            Brewable::Cider => r(
                "cider",
                5992,
                14,
                &[5763, 5849, 5765, 5929],
                182.0,
                58,
                80,
                4,
            ),
            Brewable::KeldaStout => r("Kelda Stout", 6113, 22, &[6118], 0.0, 68, 3, 1),
        }
    }
    pub fn ordinal(self) -> usize {
        self as usize
    }
    pub fn name(self) -> &'static str {
        [
            "DWARVEN_STOUT",
            "ASGARNIAN_ALE",
            "GREENMANS_ALE",
            "WIZARD_BOMB",
            "DRAGON_BITTER",
            "MOONLIGHT_MEAD",
            "AXEMANS_FOLLY",
            "CHEFS_DELIGHT",
            "SLAYERS_RESPITE",
            "CIDER",
            "KELDA_STOUT",
        ][self as usize]
    }
    /// `Brewable.getIngredients()`.
    pub fn ingredients() -> Vec<i32> {
        Self::ALL.iter().map(|b| b.row().item).collect()
    }
    /// `Brewable.getBrewable(itemId)`.
    pub fn for_item(id: i32) -> Option<Brewable> {
        Self::ALL.into_iter().find(|b| b.row().item == id)
    }
}

/// `BrewingStage`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Empty,
    Water,
    Malt,
    Mixed,
    Brewing1,
    Brewing2,
    Done,
    Mature,
    Bad,
}

impl Stage {
    pub const ALL: [Stage; 9] = [
        Stage::Empty,
        Stage::Water,
        Stage::Malt,
        Stage::Mixed,
        Stage::Brewing1,
        Stage::Brewing2,
        Stage::Done,
        Stage::Mature,
        Stage::Bad,
    ];
    pub fn ordinal(self) -> usize {
        self as usize
    }
    pub fn name(self) -> &'static str {
        [
            "EMPTY", "WATER", "MALT", "MIXED", "BREWING1", "BREWING2", "DONE", "MATURE", "BAD",
        ][self as usize]
    }
}

/// `BrewingVat`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum BrewingVat {
    Keldagrim,
    PortPhas,
}

impl BrewingVat {
    pub const ALL: [BrewingVat; 2] = [BrewingVat::Keldagrim, BrewingVat::PortPhas];
    pub fn varbit(self) -> i32 {
        match self {
            BrewingVat::Keldagrim => 736,
            BrewingVat::PortPhas => 737,
        }
    }
    pub fn ordinal(self) -> i32 {
        self as i32
    }
    /// BrewingListener's `varbits.getValue(regionId)`.
    pub fn for_region(region: i32) -> Result<BrewingVat> {
        match region {
            PORT_PHASMATYS_REGION => Ok(BrewingVat::PortPhas),
            KELDAGRIM_REGION => Ok(BrewingVat::Keldagrim),
            _ => Err(Error::NoSuchElement),
        }
    }
    /// Every varbit the vats and barrels use.
    pub const VARBITS: [i32; 4] = [736, 737, 738, 739];
}

/// `Vat`.
#[derive(Clone, Debug, PartialEq)]
pub struct Vat {
    pub vat: BrewingVat,
    pub the_stuff: bool,
    pub next_brew: i64,
    pub stage: Stage,
    pub item: Option<Brewable>,
}

/// `brewCycleTime * 600`: the cycle in milliseconds.
const CYCLE_MILLIS: i64 = (CYCLE * 600) as i64;

impl Vat {
    pub fn new(vat: BrewingVat) -> Self {
        Vat {
            vat,
            the_stuff: false,
            next_brew: 0,
            stage: Stage::Empty,
            item: None,
        }
    }
    fn barrel(&self) -> i32 {
        self.vat.varbit() + 2
    }
    fn item(&self) -> Result<Brewable> {
        self.item.ok_or(Error::Null)
    }

    /// `addTheStuff()`.
    pub fn add_the_stuff(&mut self, h: &mut impl Actions) -> Result<()> {
        if !self.the_stuff && h.remove_item(THE_STUFF, 1)? {
            self.the_stuff = true;
            let d = h.animation_duration(ANIM_POUR)?;
            h.lock(d)?;
            h.animate(ANIM_POUR)?;
            h.message("You add The Stuff to the mixture in the vat.")
        } else {
            h.message("Nothing interesting happens.")
        }
    }

    /// `addIngredient(item)`: the checks; the SOFT script does the rest.
    pub fn add_ingredient(&mut self, h: &mut impl Actions, item: i32) -> Result<bool> {
        let Some(ingredient) = Brewable::for_item(item) else {
            return Ok(false);
        };
        let row = ingredient.row();
        if h.dyn_level(COOKING)? < row.level {
            h.dialogue(&format!(
                "You need a Cooking level of at least {} in order to brew {}.",
                row.level, row.display_name
            ))?;
            return Ok(false);
        }
        if !h.in_inventory(item, row.amount)? {
            let word = ingredient_word(h, item)?;
            h.dialogue(&format!("You need 4 {word}."))?;
            return Ok(false);
        }
        h.queue_script(
            0,
            Strength::Soft,
            Script::Ingredient {
                vat: self.vat,
                item,
            },
        )?;
        Ok(true)
    }

    /// `addYeast()`.
    pub fn add_yeast(&mut self, h: &mut impl Actions) -> Result<()> {
        if h.remove_item(ALE_YEAST, 1)? {
            h.add_item(EMPTY_POT, 1)?;
            let d = h.animation_duration(ANIM_POUR)?;
            h.lock(d)?;
            h.animate(ANIM_ADD)?;
            h.message("You add a pot of ale yeast to the vat.")?;
            h.message("The contents of the vat have begun to ferment.")?;
            self.stage = Stage::Brewing1;
            self.next_brew = h.now()?.wrapping_add(CYCLE_MILLIS);
            self.update_vat(h)
        } else {
            h.message("Nothing interesting happens.")
        }
    }

    /// `brew(forceStep, forceGood, forceMature, forceBad)`.
    pub fn brew(&mut self, h: &mut impl Host, force: [bool; 4]) -> Result<bool> {
        let resp = self.internal_brew(h, force)?;
        self.update_vat(h)?;
        Ok(resp)
    }

    /// `canBrew()`.
    pub fn can_brew(&self) -> bool {
        matches!(self.stage, Stage::Brewing1 | Stage::Brewing2)
    }

    fn internal_brew(&mut self, h: &mut impl Host, force: [bool; 4]) -> Result<bool> {
        let [step, good, mature, bad] = force;
        self.next_brew = h.now()?.wrapping_add(CYCLE_MILLIS);
        if !self.can_brew() {
            return Ok(false);
        }
        if h.random(5)? == 0 || step || good || mature || bad {
            if (h.random(4)? == 0 || bad) && !good && !mature {
                self.stage = Stage::Bad;
                return Ok(false);
            }
            self.stage = if self.stage == Stage::Brewing1 {
                Stage::Brewing2
            } else {
                Stage::Done
            };
        }
        if self.stage == Stage::Done {
            let name = self.item()?.row().display_name;
            h.message(&format!(
                "Perhaps I should have a look and see if my {name} has brewed..."
            ))?;
            let roll = if self.the_stuff { 2 } else { 20 };
            if (h.random(roll)? == 0 || mature) && !good {
                self.stage = Stage::Mature;
            }
            return Ok(false);
        }
        Ok(true)
    }

    /// `turnValve()`.
    pub fn turn_valve(&mut self, h: &mut impl Actions) -> Result<()> {
        if self.stage == Stage::Empty {
            return h.queue_script(1, Strength::Weak, Script::Valve(ValveText::Nothing));
        }
        if h.varbit(self.barrel())? > 0 {
            return h.queue_script(1, Strength::Weak, Script::Valve(ValveText::Full));
        }
        if self.can_brew() {
            return h.queue_script(1, Strength::Weak, Script::Valve(ValveText::Fermenting));
        }
        let d = h.animation_duration(ANIM_VALVE)?;
        h.lock(d)?;
        h.animate(ANIM_VALVE)?;
        h.message("You turn the valve.")?;
        if matches!(self.stage, Stage::Mature | Stage::Done) {
            h.reward_xp(COOKING, self.item()?.row().xp)?;
            h.queue_script(2, Strength::Soft, Script::ValveFinish { vat: self.vat })
        } else {
            self.fill_barrel(h)?;
            self.empty_vat(h)?;
            self.update_vat(h)
        }
    }

    fn empty_vat(&mut self, h: &mut impl Host) -> Result<()> {
        self.item = None;
        self.the_stuff = false;
        self.stage = Stage::Empty;
        self.update_vat(h)
    }

    fn fill_barrel(&mut self, h: &mut impl Host) -> Result<()> {
        let value = match self.stage {
            Stage::Empty => 0,
            Stage::Water | Stage::Malt | Stage::Mixed | Stage::Brewing1 | Stage::Brewing2 => 4,
            Stage::Done | Stage::Mature => match self.item {
                Some(item) => {
                    let mut v = item.row().barrel_offset + (8 - 1);
                    if self.stage == Stage::Mature {
                        v += 128;
                    }
                    v
                }
                None => 0,
            },
            Stage::Bad => {
                if self.item == Some(Brewable::Cider) {
                    2
                } else {
                    1
                }
            }
        };
        h.set_varbit(self.barrel(), value, true)
    }

    /// `levelBarrel(container)`.
    pub fn level_barrel(&mut self, h: &mut impl Actions, container: i32) -> Result<bool> {
        let mut value = h.varbit(self.barrel())?;
        if value == 0 {
            return Ok(false);
        }
        let mature = value >= 128;
        let base = if mature { value - 128 } else { value };
        let mut servings = if base == 3 { 1 } else { base % 8 + 1 };
        let brewable = if base == 3 {
            Brewable::KeldaStout
        } else {
            usize::try_from(base / 8 - 1)
                .ok()
                .and_then(|i| Brewable::ALL.get(i).copied())
                .ok_or(Error::Index)?
        };
        let product = brewable.row().product;
        if container == BEER_GLASS {
            if h.remove_item(container, 1)? {
                h.animate(ANIM_GLASS)?;
                value = value.wrapping_sub(1);
                servings -= 1;
                let index = if mature { 2 } else { 0 };
                h.message(&format!(
                    "You pour a glass of {}.",
                    brewable.row().display_name
                ))?;
                h.add_item(*product.get(index).ok_or(Error::Index)?, 1)?;
            }
        } else if brewable == Brewable::KeldaStout {
            h.dialogue("You must use a glass to level Kelda Stout.")?;
            return Ok(false);
        } else if container == CALQUAT_KEG && h.remove_item(container, 1)? {
            h.animate(ANIM_KEG)?;
            let take = servings.min(4);
            value = value.wrapping_sub(take);
            servings -= take;
            let kegs = Kegs::of(brewable).ok_or(Error::Null)?;
            h.add_item(kegs.by_dose(take, mature), 1)?;
        }
        if servings == 0 {
            h.message("The barrel is now empty.")?;
            value = 0;
        }
        h.set_varbit(self.barrel(), value, true)?;
        Ok(servings != 0)
    }

    /// `drainBarrel()`.
    pub fn drain_barrel(&mut self, h: &mut impl Host) -> Result<()> {
        h.message("You drain the barrel.")?;
        h.set_varbit(self.barrel(), 0, true)
    }

    /// `isVatEmpty()`.
    pub fn is_vat_empty(&self) -> bool {
        self.stage == Stage::Empty
    }

    /// `isBarrelEmpty()`.
    pub fn is_barrel_empty(&self, h: &mut impl Host) -> Result<bool> {
        Ok(h.varbit(self.barrel())? == 0)
    }

    fn display(&self) -> i32 {
        let offset = |plus: i32| self.item.map_or(0, |i| i.row().vat_offset + plus);
        match self.stage {
            Stage::Empty => 0,
            Stage::Water => 1,
            Stage::Malt => 2,
            Stage::Mixed => offset(0),
            Stage::Brewing1 => offset(1),
            Stage::Brewing2 => offset(2),
            Stage::Done => offset(3),
            Stage::Mature => offset(4),
            Stage::Bad => {
                if self.item == Some(Brewable::Cider) {
                    65
                } else {
                    64
                }
            }
        }
    }

    /// `updateVat()`.
    pub fn update_vat(&self, h: &mut impl Host) -> Result<()> {
        h.set_varbit(self.vat.varbit(), self.display(), true)
    }
}

/// `item.name`, with an "s" for the bittercap mushroom.
fn ingredient_word(h: &mut impl Actions, item: i32) -> Result<String> {
    let name = h.item_name(item)?;
    Ok(if item == MUSHROOM {
        format!("{name}s")
    } else {
        name
    })
}

/// `BrewGrowth.vatMap`: a `HashMap<Int, Vat>` keyed by the vat's ordinal
/// (0 and 1, which the map iterates in ascending order).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Brewing {
    pub vats: BTreeMap<i32, Vat>,
}

impl Brewing {
    /// `getVat(brewingVat, addVat)`.
    pub fn get_vat(&mut self, vat: BrewingVat, add: bool) -> Vat {
        match self.vats.get(&vat.ordinal()) {
            Some(v) => v.clone(),
            None => {
                let v = Vat::new(vat);
                if add {
                    self.vats.insert(vat.ordinal(), v.clone());
                }
                v
            }
        }
    }

    /// `f` over the map's vat of `vat` (`getVat(vat, true)`).
    pub fn with_vat<T>(&mut self, vat: BrewingVat, f: impl FnOnce(&mut Vat) -> T) -> T {
        let v = self
            .vats
            .entry(vat.ordinal())
            .or_insert_with(|| Vat::new(vat));
        f(v)
    }

    /// `onRegister(entity)`: every brewing vat caught up.
    pub fn on_register(&mut self, h: &mut impl Host) -> Result<()> {
        let keys: Vec<i32> = self.vats.keys().copied().collect();
        for k in keys {
            if let Some(vat) = self.vats.get_mut(&k)
                && vat.can_brew()
            {
                catch_up(h, vat)?;
            }
        }
        Ok(())
    }

    /// `save(root, entity)`: the vats past their malt as rows.
    pub fn save(&self, root: &mut Json) -> Result<()> {
        let mut rows = Vec::new();
        for (key, vat) in &self.vats {
            if matches!(vat.stage, Stage::Empty | Stage::Water | Stage::Malt) {
                continue;
            }
            let mut v = Json::object();
            let put = |v: &mut Json, k: &str, value: Json| {
                v.put(k, value).map(|_| ()).map_err(|_| Error::Cast)
            };
            put(&mut v, "brew-ordinal", Json::Int(i64::from(*key)))?;
            put(&mut v, "brew-stuff", Json::Bool(vat.the_stuff))?;
            put(&mut v, "brewing-nextBrew", Json::Int(vat.next_brew))?;
            put(
                &mut v,
                "brewing-stage",
                Json::Int(vat.stage.ordinal() as i64),
            )?;
            put(
                &mut v,
                "brewing-item",
                vat.item
                    .map_or(Json::Null, |i| Json::Int(i.ordinal() as i64)),
            )?;
            rows.push(v);
        }
        root.put("brewing", Json::Array(rows))
            .map(|_| ())
            .map_err(|_| Error::Cast)
    }

    /// `parse(root, entity)`: what was read before a failure is kept.
    pub fn parse(&mut self, h: &mut impl Host, root: &Json) -> Result<()> {
        let rows = match root.get("brewing") {
            Some(Json::Array(rows)) => rows,
            None | Some(Json::Null) => return Err(Error::Null),
            Some(_) => return Err(Error::Cast),
        };
        for row in rows {
            match row {
                Json::Object(_) => {}
                Json::Null => return Err(Error::Null),
                _ => return Err(Error::Cast),
            }
            // `v[key].toString()`: "null" for a missing value.
            let text = |k: &str| row.get(k).map_or_else(|| "null".to_string(), Json::text);
            let ordinal = java_string::parse_i32(&text("brew-ordinal")).ok_or(Error::Number)?;
            let stuff = text("brew-stuff").eq_ignore_ascii_case("true");
            let next = java_string::parse_i64(&text("brewing-nextBrew")).ok_or(Error::Number)?;
            let stage = java_string::parse_i32(&text("brewing-stage")).ok_or(Error::Number)?;
            let stage = usize::try_from(stage)
                .ok()
                .and_then(|i| Stage::ALL.get(i).copied())
                .ok_or(Error::Index)?;
            // `v["brewing-item"]?.toString()?.toIntOrNull()?.let { values().getOrNull(it) }`.
            let item = match row.get("brewing-item") {
                None | Some(Json::Null) => None,
                Some(v) => java_string::parse_i32(&v.text())
                    .and_then(|i| usize::try_from(i).ok())
                    .and_then(|i| Brewable::ALL.get(i).copied()),
            };
            if let std::collections::btree_map::Entry::Vacant(slot) = self.vats.entry(ordinal) {
                let vat = usize::try_from(ordinal)
                    .ok()
                    .and_then(|i| BrewingVat::ALL.get(i).copied())
                    .ok_or(Error::Index)?;
                let vat = Vat {
                    vat,
                    the_stuff: stuff,
                    next_brew: next,
                    stage,
                    item,
                };
                slot.insert(vat.clone());
                vat.update_vat(h)?;
            }
        }
        Ok(())
    }

    /// `run(entity)`.
    pub fn run(&mut self, h: &mut impl Host) -> Result<bool> {
        let snapshot: Vec<i32> = self.vats.keys().copied().collect();
        for k in snapshot {
            // A vat an earlier `removeIf` took out of the map is still in
            // the copied list: it was empty, so it cannot brew.
            let brewing = self.vats.get(&k).is_some_and(Vat::can_brew);
            if brewing {
                let vat = self.vats.get_mut(&k).expect("a vat");
                vat.brew(h, [false; 4])?;
            } else {
                let keys: Vec<i32> = self.vats.keys().copied().collect();
                for key in keys {
                    let vat = &self.vats[&key];
                    if vat.is_vat_empty() && vat.is_barrel_empty(h)? {
                        self.vats.remove(&key);
                    }
                }
            }
        }
        Ok(!self.vats.is_empty())
    }
}

/// `secondsToTicks(seconds)` in `Int` arithmetic.
pub fn seconds_to_ticks(seconds: i32) -> i32 {
    seconds.wrapping_mul(1000) / 600
}

/// `catchUp(vat)`.
fn catch_up(h: &mut impl Host, vat: &mut Vat) -> Result<()> {
    if vat.next_brew < h.now()? {
        let seconds = h.now()?.wrapping_sub(vat.next_brew) / 1000;
        let cycles = if seconds > i64::from(i32::MAX) {
            1024
        } else {
            seconds_to_ticks(seconds as i32) / CYCLE
        };
        let mut i = 0;
        while i <= cycles {
            if !vat.brew(h, [false; 4])? {
                break;
            }
            i += 1;
        }
    }
    Ok(())
}

/// `KeldaStoutGrowth.run(entity)`.
pub fn kelda_run(h: &mut impl Host) -> Result<bool> {
    let current = h.varbit(736)?;
    match current {
        69 => {
            h.set_varbit(736, current + 1, false)?;
            Ok(true)
        }
        70 => {
            h.set_varbit(736, current + 1, false)?;
            h.message("Perhaps I should have a look and see if my Kelda Stout has brewed...")?;
            Ok(false)
        }
        _ => Ok(false),
    }
}

/// `CalquatDecant.CalquatKegs`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Kegs {
    pub four: i32,
    pub glass: i32,
    pub four_mature: i32,
    pub mature_glass: i32,
}

impl Kegs {
    /// `calquatDrinks[brewable]`: the brewables with four products.
    pub fn of(b: Brewable) -> Option<Kegs> {
        let p = b.row().product;
        (p.len() == 4).then(|| Kegs {
            four: p[1],
            glass: p[0],
            four_mature: p[3],
            mature_glass: p[2],
        })
    }
    /// The plain kegs four to one, then the mature ones.
    pub fn ids(&self) -> [i32; 8] {
        let (f, m) = (self.four, self.four_mature);
        [f, f - 2, f - 4, f - 6, m, m - 2, m - 4, m - 6]
    }
    /// `getKegByDose(kegs, dose, mature)`.
    pub fn by_dose(&self, dose: i32, mature: bool) -> i32 {
        let four = if mature { self.four_mature } else { self.four };
        match dose {
            1..=4 => four - 2 * (4 - dose),
            _ => CALQUAT_KEG,
        }
    }
    /// `getDoseByKeg(itemId, kegs)`.
    pub fn dose(&self, id: i32) -> i32 {
        match self.ids().iter().position(|k| *k == id) {
            Some(i) => 4 - (i as i32 % 4),
            None => 0,
        }
    }
    /// `isMature(itemId, kegs)`.
    pub fn is_mature(&self, id: i32) -> bool {
        self.ids()[4..].contains(&id)
    }
    /// Every drink's kegs in `calquatDrinks`' order (the enum's).
    pub fn all() -> Vec<(Brewable, Kegs)> {
        Brewable::ALL
            .into_iter()
            .filter_map(|b| Kegs::of(b).map(|k| (b, k)))
            .collect()
    }
}

/// `CalquatDecant.allKegIds`.
pub fn all_keg_ids() -> Vec<i32> {
    let mut out: Vec<i32> = Vec::new();
    for (_, k) in Kegs::all() {
        for id in k.ids() {
            if !out.contains(&id) {
                out.push(id);
            }
        }
    }
    out
}

/// `CalquatDecant.getKeg(itemId)`: the last drink naming the id (the
/// lookup map's later entries replace earlier ones).
pub fn get_keg(id: i32) -> Option<(Brewable, Kegs)> {
    Kegs::all()
        .into_iter()
        .rev()
        .find(|(_, k)| k.ids().contains(&id))
}

/// `CalquatDecant.isKeg(itemId)`.
pub fn is_keg(id: i32) -> bool {
    get_keg(id).is_some()
}

/// An inventory item: id and slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Held {
    pub id: i32,
    pub slot: i32,
}

/// `CalquatDecant.combineKegs(player, used, with)`.
pub fn combine_kegs(h: &mut impl Actions, used: Held, with: Held) -> Result<bool> {
    let Some((used_brewable, kegs)) = get_keg(used.id) else {
        return Ok(false);
    };
    let Some((with_brewable, _)) = get_keg(with.id) else {
        return Ok(false);
    };
    if used_brewable != with_brewable {
        return Ok(false);
    }
    let used_mature = kegs.is_mature(used.id);
    let with_mature = kegs.is_mature(with.id);
    if used_mature != with_mature {
        return Ok(false);
    }
    let used_dose = kegs.dose(used.id);
    let with_dose = kegs.dose(with.id);
    if used_dose == 4 || with_dose == 4 || used_dose == 0 || with_dose == 0 {
        return Ok(false);
    }
    let total = used_dose + with_dose;
    let full = total / 4;
    let leftover = total % 4;
    if full != 0 {
        h.replace_slot(with.slot, kegs.by_dose(4, used_mature), with.id)?;
    }
    if leftover != 0 && full == 0 {
        h.replace_slot(with.slot, kegs.by_dose(leftover, used_mature), with.id)?;
    } else if leftover != 0 {
        h.replace_slot(used.slot, kegs.by_dose(leftover, used_mature), used.id)?;
    }
    if leftover == 0 || full == 0 {
        h.replace_slot(used.slot, CALQUAT_KEG, used.id)?;
    }
    let amount = if total >= 4 {
        "four"
    } else if total == 3 {
        "three"
    } else {
        "two"
    };
    h.message(&format!("You have combined the kegs into {amount} pints."))?;
    h.play_audio(2401)?;
    Ok(true)
}

/// `CalquatDecant.pourIntoGlass(player, glass, keg)`.
pub fn pour_into_glass(h: &mut impl Actions, glass: Held, keg: Held) -> Result<bool> {
    let Some((_, kegs)) = get_keg(keg.id) else {
        return Ok(false);
    };
    let dose = kegs.dose(keg.id);
    let mature = kegs.is_mature(keg.id);
    if dose == 0 {
        return Ok(false);
    }
    let fill = if mature {
        kegs.mature_glass
    } else {
        kegs.glass
    };
    h.replace_slot(glass.slot, fill, glass.id)?;
    h.replace_slot(keg.slot, kegs.by_dose(dose - 1, mature), keg.id)?;
    Ok(true)
}

/// The timers' services.
pub trait Host {
    /// `getVarbit(player, id)`.
    fn varbit(&mut self, id: i32) -> Result<i32>;
    /// `setVarbit(player, id, value, save)`.
    fn set_varbit(&mut self, id: i32, value: i32, save: bool) -> Result<()>;
    /// `sendMessage(player, text)`.
    fn message(&mut self, text: &str) -> Result<()>;
    /// `System.currentTimeMillis()`.
    fn now(&mut self) -> Result<i64>;
    /// `RandomFunction.random(bound)`.
    fn random(&mut self, bound: i32) -> Result<i32>;
}

/// The listeners' and scripts' services.
pub trait Actions: Host {
    /// `player.location.regionId`.
    fn region(&mut self) -> Result<i32>;
    /// `player.location`.
    fn location(&mut self) -> Result<Loc>;
    /// `sendDialogue(player, text)`.
    fn dialogue(&mut self, text: &str) -> Result<()>;
    /// `removeItem(player, Item(id, amount))` from the inventory.
    fn remove_item(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `addItem(player, id, amount)`.
    fn add_item(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `inInventory(player, id, amount)`.
    fn in_inventory(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `getDynLevel(player, skill)`.
    fn dyn_level(&mut self, skill: i32) -> Result<i32>;
    /// `item.name`.
    fn item_name(&mut self, id: i32) -> Result<String>;
    /// `Animation(id).duration`.
    fn animation_duration(&mut self, id: i32) -> Result<i32>;
    /// `animate(player, Animation(id))`.
    fn animate(&mut self, id: i32) -> Result<()>;
    /// `lock(player, ticks)`.
    fn lock(&mut self, ticks: i32) -> Result<()>;
    /// `unlock(player)`.
    fn unlock(&mut self) -> Result<()>;
    /// `stopWalk(player)`.
    fn stop_walk(&mut self) -> Result<()>;
    /// `rewardXP(player, skill, xp)`.
    fn reward_xp(&mut self, skill: i32, xp: f64) -> Result<()>;
    /// `queueScript(player, delay, strength) { ... }`.
    fn queue_script(&mut self, delay: i32, strength: Strength, script: Script) -> Result<()>;
    /// `delayScript(player, ticks)`.
    fn delay_script(&mut self, ticks: i32) -> Result<bool>;
    /// `stopExecuting(player)`.
    fn stop_executing(&mut self) -> Result<bool>;
    /// `getOrStartTimer<BrewGrowth>(player)` without a running one: the new
    /// timer's `registerTimer` (its `onRegister` runs over `timer`).
    fn start_growth(&mut self, timer: &mut Brewing) -> Result<()>;
    /// `registerTimer(player, KeldaStoutGrowth())`.
    fn register_kelda(&mut self) -> Result<()>;
    /// `getAttribute(player, key, false)`.
    fn attribute(&mut self, key: &str) -> Result<bool>;
    /// `setAttribute(player, key, true)`.
    fn set_attribute(&mut self, key: &str) -> Result<()>;
    /// `removeAttribute(player, key)`.
    fn remove_attribute(&mut self, key: &str) -> Result<()>;
    /// `forceWalk(player, dest, type)`.
    fn force_walk(&mut self, dest: Loc, kind: &str) -> Result<()>;
    /// `face(player, location)`.
    fn face(&mut self, at: Loc) -> Result<()>;
    /// `forceMove(player, start, dest, startArrive, destArrive, anim = anim)`.
    fn force_move(
        &mut self,
        start: Loc,
        dest: Loc,
        start_arrive: i32,
        dest_arrive: i32,
        anim: i32,
    ) -> Result<()>;
    /// `sendGraphics(id, location)`.
    fn send_graphics(&mut self, id: i32, at: Loc) -> Result<()>;
    /// `getScenery(location)`: its id.
    fn scenery(&mut self, at: Loc) -> Result<Option<i32>>;
    /// `replaceScenery(scenery, with, ticks)`.
    fn replace_scenery(&mut self, id: i32, at: Loc, with: i32, ticks: i32) -> Result<()>;
    /// `replaceSlot(player, slot, Item(with), Item(old), INVENTORY)`.
    fn replace_slot(&mut self, slot: i32, with: i32, old: i32) -> Result<()>;
    /// `playAudio(player, id)`.
    fn play_audio(&mut self, id: i32) -> Result<()>;
}

/// The text of a `turnValve` WEAK script.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValveText {
    Nothing,
    Full,
    Fermenting,
}

impl ValveText {
    pub fn text(self) -> &'static str {
        match self {
            ValveText::Nothing => "Nothing interesting happens.",
            ValveText::Full => "The barrel is already full.",
            ValveText::Fermenting => "The contents of the vat haven't finished fermenting yet.",
        }
    }
}

/// AppleMushListener's `BarrelLocations`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BarrelLocations {
    pub start: Loc,
    pub jump: Loc,
    pub tap: Loc,
    pub stand: Loc,
}

/// `barrelLocations[region]`.
pub fn barrel_locations(region: i32) -> Option<BarrelLocations> {
    let b = |start, jump, tap, stand| BarrelLocations {
        start,
        jump,
        tap,
        stand,
    };
    match region {
        14747 => Some(b(
            [3676, 9959, 0],
            [3676, 9957, 0],
            [3677, 9959, 0],
            [3678, 9959, 0],
        )),
        11679 => Some(b(
            [2914, 10193, 1],
            [2914, 10191, 1],
            [2915, 10193, 1],
            [2916, 10193, 1],
        )),
        9780 => Some(b(
            [2484, 3375, 0],
            [2484, 3373, 0],
            [2485, 3375, 0],
            [2486, 3375, 0],
        )),
        _ => None,
    }
}

/// A queued lambda with what it captured.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Script {
    /// The water-on-vat lambda's script.
    Water,
    /// The malt-on-vat lambda's script.
    Malt,
    /// `Vat.addIngredient`'s script.
    Ingredient {
        vat: BrewingVat,
        item: i32,
    },
    /// `turnValve`'s message scripts.
    Valve(ValveText),
    /// `turnValve`'s SOFT script of a done vat.
    ValveFinish {
        vat: BrewingVat,
    },
    /// The "Level" option's script.
    Level,
    /// `KeldaBypasses.keldaAddHops`, `keldaAddYeast`, `keldaTurnValve`.
    KeldaHops,
    KeldaYeast,
    KeldaValve,
    /// `AppleMushListener.startMushing`'s script.
    Mush {
        barrel: i32,
        at: Loc,
        locations: Option<BarrelLocations>,
        fast: bool,
    },
}

impl Script {
    /// The lambda's class.
    pub fn lambda(&self) -> &'static str {
        match self {
            Script::Water => {
                "content.global.skill.cooking.fermenting.BrewingListener$defineListeners$1$1"
            }
            Script::Malt => {
                "content.global.skill.cooking.fermenting.BrewingListener$defineListeners$3$1"
            }
            Script::Ingredient { .. } => {
                "content.global.skill.cooking.fermenting.Vat$addIngredient$1"
            }
            Script::Valve(ValveText::Nothing) => {
                "content.global.skill.cooking.fermenting.Vat$turnValve$1"
            }
            Script::Valve(ValveText::Full) => {
                "content.global.skill.cooking.fermenting.Vat$turnValve$2"
            }
            Script::Valve(ValveText::Fermenting) => {
                "content.global.skill.cooking.fermenting.Vat$turnValve$3"
            }
            Script::ValveFinish { .. } => "content.global.skill.cooking.fermenting.Vat$turnValve$4",
            Script::Level => {
                "content.global.skill.cooking.fermenting.BrewingListener$defineListeners$9$1"
            }
            Script::KeldaHops => {
                "content.global.skill.cooking.fermenting.KeldaBypasses$keldaAddHops$1"
            }
            Script::KeldaYeast => {
                "content.global.skill.cooking.fermenting.KeldaBypasses$keldaAddYeast$1"
            }
            Script::KeldaValve => {
                "content.global.skill.cooking.fermenting.KeldaBypasses$keldaTurnValve$1"
            }
            Script::Mush { .. } => {
                "content.global.skill.cooking.fermenting.AppleMushListener$startMushing$1"
            }
        }
    }
}

/// `getOrStartTimer<BrewGrowth>(player)`.
fn growth<'a>(h: &mut impl Actions, slot: &'a mut Option<Brewing>) -> Result<&'a mut Brewing> {
    if slot.is_none() {
        let mut timer = Brewing::default();
        h.start_growth(&mut timer)?;
        *slot = Some(timer);
    }
    Ok(slot.as_mut().expect("a timer"))
}

/// BrewingListener's `getVat(player)`, with `f` over it.
fn with_vat<H: Actions, T>(
    h: &mut H,
    slot: &mut Option<Brewing>,
    f: impl FnOnce(&mut Vat, &mut H) -> Result<T>,
) -> Result<T> {
    let vat = BrewingVat::for_region(h.region()?)?;
    with_vat_of(h, slot, vat, f)
}

fn with_vat_of<H: Actions, T>(
    h: &mut H,
    slot: &mut Option<Brewing>,
    vat: BrewingVat,
    f: impl FnOnce(&mut Vat, &mut H) -> Result<T>,
) -> Result<T> {
    let timer = growth(h, slot)?;
    timer.with_vat(vat, |v| f(v, h))
}

/// The registrations of BrewingListener and AppleMushListener.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Handler {
    Water,
    MushOnVat,
    Malt,
    TheStuff,
    Ingredient,
    Yeast,
    Valve,
    Drain,
    Level,
    LevelWith,
    Apples,
    Tap,
}

impl Handler {
    pub const ALL: [Handler; 12] = [
        Handler::Water,
        Handler::MushOnVat,
        Handler::Malt,
        Handler::TheStuff,
        Handler::Ingredient,
        Handler::Yeast,
        Handler::Valve,
        Handler::Drain,
        Handler::Level,
        Handler::LevelWith,
        Handler::Apples,
        Handler::Tap,
    ];
    /// The listener's class.
    pub fn class(self) -> &'static str {
        match self {
            Handler::Apples | Handler::Tap => MUSH_CLASS,
            _ => LISTENER_CLASS,
        }
    }
    /// The lambda's class.
    pub fn lambda(self) -> String {
        let n = match self {
            Handler::Apples => 1,
            Handler::Tap => 2,
            h => {
                Handler::ALL
                    .iter()
                    .position(|x| *x == h)
                    .expect("a handler")
                    + 1
            }
        };
        format!("{}$defineListeners${n}", self.class())
    }
    /// The used items of a use-with registration (`None` for an `on`).
    pub fn used(self) -> Option<Vec<i32>> {
        Some(match self {
            Handler::Water => vec![BUCKET_OF_WATER],
            Handler::MushOnVat => vec![APPLE_MUSH],
            Handler::Malt => vec![BARLEY_MALT],
            Handler::TheStuff => vec![THE_STUFF],
            Handler::Ingredient => Brewable::ingredients(),
            Handler::Yeast => vec![ALE_YEAST],
            Handler::LevelWith => vec![BEER_GLASS, CALQUAT_KEG],
            Handler::Apples => vec![COOKING_APPLE],
            Handler::Tap => vec![BUCKET],
            Handler::Valve | Handler::Drain | Handler::Level => return None,
        })
    }
    /// Whether the use-with registration is the `IntArray` overload.
    pub fn array(self) -> bool {
        matches!(self, Handler::Ingredient | Handler::LevelWith)
    }
    /// The scenery of the registration.
    pub fn targets(self) -> Vec<i32> {
        match self {
            Handler::Water | Handler::MushOnVat => vec![VAT_EMPTY],
            Handler::Malt => vec![VAT_WATER],
            Handler::TheStuff | Handler::Ingredient => vec![VAT_MALT],
            Handler::Yeast => VATS_NEEDING_YEAST.to_vec(),
            Handler::Valve => VALVES.to_vec(),
            Handler::Drain => DRAIN_BARRELS.to_vec(),
            Handler::Level | Handler::LevelWith => BARRELS.to_vec(),
            Handler::Apples => EMPTY_APPLE_BARRELS.to_vec(),
            Handler::Tap => APPLE_TAPS.to_vec(),
        }
    }
    /// The option of an `on` registration.
    pub fn option(self) -> Option<&'static str> {
        match self {
            Handler::Valve => Some("turn"),
            Handler::Drain => Some("Drain"),
            Handler::Level => Some("Level"),
            _ => None,
        }
    }
    /// BrewingListener's registrations, then AppleMushListener's.
    pub fn brewing() -> &'static [Handler] {
        &Handler::ALL[..10]
    }
    pub fn mush() -> &'static [Handler] {
        &Handler::ALL[10..]
    }
}

/// A handler's call: the player's used item (for a use-with) and the
/// scenery (its id and location).
pub fn handle(
    h: &mut impl Actions,
    slot: &mut Option<Brewing>,
    handler: Handler,
    used: i32,
    with: i32,
    at: Loc,
) -> Result<bool> {
    match handler {
        Handler::Water => {
            if h.remove_item(BUCKET_OF_WATER, 2)? {
                h.queue_script(0, Strength::Weak, Script::Water)?;
            } else {
                h.dialogue("You need 2 buckets of water.")?;
            }
            Ok(true)
        }
        Handler::MushOnVat => {
            with_vat(h, slot, |v, h| v.add_ingredient(h, used))?;
            Ok(true)
        }
        Handler::Malt => {
            if h.in_inventory(BARLEY_MALT, 2)? {
                h.queue_script(0, Strength::Soft, Script::Malt)?;
            } else {
                h.dialogue("You need 2 barley malt.")?;
            }
            Ok(true)
        }
        Handler::TheStuff => {
            if h.in_inventory(THE_STUFF, 1)? {
                with_vat(h, slot, |v, h| v.add_the_stuff(h))?;
            }
            Ok(true)
        }
        Handler::Ingredient => {
            if used == APPLE_MUSH {
                h.dialogue("Apple mush needs to be added to an empty vat.")?;
                return Ok(false);
            }
            if used == KELDA_HOPS && h.region()? != KELDAGRIM_REGION {
                h.message("Nothing interesting happens.")?;
                return Ok(false);
            }
            if used == KELDA_HOPS && h.region()? == KELDAGRIM_REGION {
                h.queue_script(0, Strength::Weak, Script::KeldaHops)?;
                return Ok(true);
            }
            with_vat(h, slot, |v, h| v.add_ingredient(h, used))?;
            Ok(true)
        }
        Handler::Yeast => {
            if h.in_inventory(ALE_YEAST, 1)? {
                if with == VAT_KELDA && h.region()? == KELDAGRIM_REGION && h.varbit(736)? == 68 {
                    h.queue_script(0, Strength::Weak, Script::KeldaYeast)?;
                    return Ok(true);
                }
                with_vat(h, slot, |v, h| v.add_yeast(h))?;
            }
            Ok(true)
        }
        Handler::Valve => {
            if h.region()? == KELDAGRIM_REGION && (69..=70).contains(&h.varbit(736)?) {
                h.message("The contents of the vat haven't finished fermenting yet.")?;
            } else if h.region()? == KELDAGRIM_REGION && h.varbit(736)? == 71 {
                h.queue_script(0, Strength::Soft, Script::KeldaValve)?;
            } else {
                with_vat(h, slot, |v, h| v.turn_valve(h))?;
            }
            Ok(true)
        }
        Handler::Drain => {
            with_vat(h, slot, |v, h| v.drain_barrel(h))?;
            Ok(true)
        }
        Handler::Level => {
            h.queue_script(1, Strength::Weak, Script::Level)?;
            Ok(true)
        }
        Handler::LevelWith => {
            with_vat(h, slot, |v, h| v.level_barrel(h, used))?;
            Ok(true)
        }
        Handler::Apples => {
            if h.dyn_level(COOKING)? < 14 {
                h.dialogue("You need a Cooking level of at least 14 in order to do this.")?;
                return Ok(true);
            }
            if !h.in_inventory(COOKING_APPLE, 4)? {
                h.dialogue("You need 4 cooking apples to make apple mush.")?;
                return Ok(true);
            }
            if !h.in_inventory(BUCKET, 1)? {
                h.dialogue("You need a bucket to collect the apple mush.")?;
                return Ok(true);
            }
            if h.in_inventory(COOKING_APPLE, 4)? {
                start_mushing(h, with, at)?;
            }
            Ok(true)
        }
        Handler::Tap => {
            if h.attribute(APPLES_ATTRIBUTE)? {
                if h.remove_item(BUCKET, 1)? {
                    h.add_item(APPLE_MUSH, 1)?;
                    h.message("You fill a bucket with apple mush.")?;
                }
                h.remove_attribute(APPLES_ATTRIBUTE)?;
                return Ok(true);
            }
            h.message("Nothing interesting happens.")?;
            Ok(false)
        }
    }
}

/// `startMushing(player, barrel)`.
fn start_mushing(h: &mut impl Actions, barrel: i32, at: Loc) -> Result<()> {
    let init = h.location()?;
    let locations = barrel_locations(h.region()?);
    let fast = locations.is_some_and(|l| l.start == init);
    h.queue_script(
        1,
        Strength::Soft,
        Script::Mush {
            barrel,
            at,
            locations,
            fast,
        },
    )?;
    h.unlock()
}

/// `swapBarrel(barrel)`.
fn swap_barrel(h: &mut impl Actions, id: i32, at: Loc) -> Result<()> {
    let new = if let Some(i) = EMPTY_APPLE_BARRELS.iter().position(|b| *b == id) {
        FULL_APPLE_BARRELS[i]
    } else if let Some(i) = FULL_APPLE_BARRELS.iter().position(|b| *b == id) {
        EMPTY_APPLE_BARRELS[i]
    } else {
        return Ok(());
    };
    h.replace_scenery(id, at, new, -1)
}

/// `ticksToCycles(1)`.
const ONE_TICK_CYCLES: i32 = 600 / 20;

/// One run of a queued script at `stage`.
pub fn run_script(
    h: &mut impl Actions,
    slot: &mut Option<Brewing>,
    script: Script,
    stage: i32,
) -> Result<bool> {
    match script {
        Script::Water => {
            h.add_item(BUCKET, 2)?;
            let d = h.animation_duration(ANIM_POUR)?;
            h.lock(d)?;
            h.animate(ANIM_POUR)?;
            h.message("You add some water to the vat.")?;
            let varbit = BrewingVat::for_region(h.region()?)?.varbit();
            h.set_varbit(varbit, 1, true)?;
            h.stop_executing()
        }
        Script::Malt => match stage {
            0 => {
                if !h.remove_item(BARLEY_MALT, 1)? {
                    return h.stop_executing();
                }
                let d = h.animation_duration(ANIM_ADD)?;
                h.lock(d.wrapping_mul(2).wrapping_add(2))?;
                h.animate(ANIM_ADD)?;
                h.message("You add some barley malt to the vat.")?;
                h.delay_script(d.wrapping_add(1))
            }
            1 => {
                if !h.remove_item(BARLEY_MALT, 1)? {
                    return h.stop_executing();
                }
                h.stop_walk()?;
                h.animate(ANIM_ADD)?;
                let varbit = BrewingVat::for_region(h.region()?)?.varbit();
                h.set_varbit(varbit, 2, true)?;
                let d = h.animation_duration(ANIM_ADD)?;
                h.delay_script(d.wrapping_add(1))
            }
            2 => {
                h.stop_walk()?;
                h.stop_executing()
            }
            _ => h.stop_executing(),
        },
        Script::Ingredient { vat, item } => {
            with_vat_of(h, slot, vat, |v, h| ingredient_stage(h, v, item, stage))
        }
        Script::Valve(text) => {
            h.message(text.text())?;
            h.stop_executing()
        }
        Script::ValveFinish { vat } => with_vat_of(h, slot, vat, |v, h| {
            let name = v.item()?.row().display_name;
            h.message(&format!("The barrel now contains 8 pints of {name}."))?;
            v.fill_barrel(h)?;
            v.empty_vat(h)?;
            v.update_vat(h)?;
            h.stop_executing()
        }),
        Script::Level => {
            let again = if h.in_inventory(BEER_GLASS, 1)? {
                with_vat(h, slot, |v, h| v.level_barrel(h, BEER_GLASS))?
            } else if h.in_inventory(CALQUAT_KEG, 1)? {
                with_vat(h, slot, |v, h| v.level_barrel(h, CALQUAT_KEG))?
            } else {
                h.dialogue("You need a container to level the barrel.")?;
                false
            };
            if again {
                h.delay_script(1)
            } else {
                h.stop_executing()
            }
        }
        Script::KeldaHops => {
            h.stop_walk()?;
            if !h.remove_item(KELDA_HOPS, 1)? {
                return h.stop_executing();
            }
            h.message("You add some Kelda hops to the vat.")?;
            let d = h.animation_duration(ANIM_ADD)?;
            h.lock(d.wrapping_add(1))?;
            h.animate(ANIM_ADD)?;
            let v = h.varbit(736)?;
            h.set_varbit(736, v.wrapping_add(66), false)?;
            h.stop_executing()
        }
        Script::KeldaYeast => {
            if !h.remove_item(ALE_YEAST, 1)? {
                return h.stop_executing();
            }
            h.add_item(EMPTY_POT, 1)?;
            let d = h.animation_duration(ANIM_POUR)?;
            h.lock(d)?;
            h.animate(ANIM_ADD)?;
            h.message("You add a pot of ale yeast to the vat.")?;
            h.message("The contents of the vat have begun to ferment.")?;
            let v = h.varbit(736)?;
            h.set_varbit(736, v.wrapping_add(1), false)?;
            h.register_kelda()?;
            Ok(true)
        }
        Script::KeldaValve => {
            let d = h.animation_duration(ANIM_VALVE)?;
            h.lock(d)?;
            h.animate(ANIM_VALVE)?;
            h.message("You turn the valve.")?;
            h.delay_script(2)?;
            h.set_varbit(738, 3, true)?;
            h.set_varbit(736, 0, true)?;
            h.message("The barrel now contains 1 pint of Kelda Stout.")?;
            h.stop_executing()
        }
        Script::Mush {
            barrel,
            at,
            locations,
            fast,
        } => mush_stage(h, barrel, at, locations, fast, stage),
    }
}

fn ingredient_stage(h: &mut impl Actions, v: &mut Vat, item: i32, stage: i32) -> Result<bool> {
    let ingredient = Brewable::for_item(item).ok_or(Error::Null)?;
    let row = ingredient.row();
    match stage {
        0 => {
            if !add_one(h, item, row.item)? {
                return h.stop_executing();
            }
            let word = ingredient_word(h, item)?;
            h.message(&format!("You add some {word} to the vat."))?;
            let d = h.animation_duration(ANIM_ADD)?;
            if row.amount == 1 {
                h.lock(d)?;
                v.item = Some(ingredient);
                v.stage = Stage::Mixed;
                v.update_vat(h)?;
                return h.stop_executing();
            }
            h.lock(d.wrapping_mul(4).wrapping_add(3))?;
            h.delay_script(d.wrapping_add(1))
        }
        1 | 2 => {
            if !add_one(h, item, row.item)? {
                return h.stop_executing();
            }
            let d = h.animation_duration(ANIM_ADD)?;
            h.delay_script(d.wrapping_add(1))
        }
        3 => {
            if !add_one(h, item, row.item)? {
                return h.stop_executing();
            }
            v.item = Some(ingredient);
            v.stage = Stage::Mixed;
            v.update_vat(h)?;
            let d = h.animation_duration(ANIM_ADD)?;
            h.delay_script(d)
        }
        4 => {
            h.stop_walk()?;
            h.stop_executing()
        }
        _ => h.stop_executing(),
    }
}

/// One more ingredient in: its bucket back for apple mush, the walk
/// stopped and the animation; false when it could not be removed.
fn add_one(h: &mut impl Actions, item: i32, ingredient: i32) -> Result<bool> {
    if !h.remove_item(item, 1)? {
        return Ok(false);
    }
    if ingredient == APPLE_MUSH {
        h.add_item(BUCKET, 1)?;
    }
    h.stop_walk()?;
    h.animate(ANIM_ADD)?;
    Ok(true)
}

fn mush_stage(
    h: &mut impl Actions,
    barrel: i32,
    at: Loc,
    locations: Option<BarrelLocations>,
    fast: bool,
    stage: i32,
) -> Result<bool> {
    let l = || locations.ok_or(Error::Null);
    match stage {
        0 => {
            h.stop_walk()?;
            h.force_walk(l()?.start, "smart")?;
            let d = h.animation_duration(ANIM_MUSH)?;
            h.lock(d.wrapping_add(7))?;
            h.delay_script(if fast { 1 } else { 4 })
        }
        1 => {
            h.face(at)?;
            if !h.remove_item(COOKING_APPLE, 4)? {
                return h.stop_executing();
            }
            h.set_attribute(APPLES_ATTRIBUTE)?;
            h.delay_script(0)
        }
        2 => {
            h.force_move(l()?.start, at, 0, ONE_TICK_CYCLES, ANIM_MUSH)?;
            h.send_graphics(if barrel == 7403 { 414 } else { 413 }, at)?;
            swap_barrel(h, barrel, at)?;
            let d = h.animation_duration(ANIM_MUSH)?;
            h.delay_script(d.wrapping_sub(1))
        }
        3 => {
            h.force_move(at, l()?.jump, 0, ONE_TICK_CYCLES, FORCE_MOVE_ANIM)?;
            h.delay_script(2)
        }
        4 => {
            h.stop_walk()?;
            h.delay_script(1)
        }
        5 => {
            h.unlock()?;
            h.stop_walk()?;
            h.force_walk(l()?.stand, "smart")?;
            h.lock(5)?;
            h.delay_script(4)
        }
        6 => {
            h.stop_walk()?;
            h.face(l()?.tap)?;
            h.delay_script(1)
        }
        7 => {
            if h.remove_item(BUCKET, 1)? {
                h.add_item(APPLE_MUSH, 1)?;
                h.message("You fill a bucket with apple mush.")?;
            }
            h.remove_attribute(APPLES_ATTRIBUTE)?;
            if let Some(id) = h.scenery(at)? {
                swap_barrel(h, id, at)?;
            }
            h.unlock()?;
            h.stop_executing()
        }
        _ => h.stop_executing(),
    }
}

/// The `::brew` command's body over the player's vats
/// (`getOrStartTimer<BrewGrowth>(player).getVats()`, each `brew(...)`).
pub fn command_brew(
    h: &mut impl Actions,
    slot: &mut Option<Brewing>,
    force: [bool; 4],
) -> Result<()> {
    let timer = growth(h, slot)?;
    for vat in timer.vats.values_mut() {
        vat.brew(h, force)?;
    }
    Ok(())
}
