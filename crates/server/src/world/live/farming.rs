//! Farming in the live world (`world::farming`, docs/farming.md): the
//! `CropGrowth` timer on the players' timer managers (registered, run every
//! 500 ticks, saved and parsed with the save file's timers) and the
//! patches' varbits.
//!
//! SeedlingGrowth (`farming:seedling`) and StumpGrowth (`farming:stump`)
//! run the same way, every tick: a seedling's sapling replaces it in the
//! inventory or the bank (super::items::seedlings answers the containers),
//! a stump grows back through the CropGrowth timer, started on the
//! player's manager when the stump's run needs it.
//!
//! The timer runs beside the engine timers: [`Farmed`] wraps the timers'
//! `Context` (the live [`super::timers::Host`] while the world runs,
//! [`super::timers::Saving`] while a save file is written or read) and
//! answers the `CropGrowth` class itself; every other class goes to the
//! wrapped context unchanged. The patch map lives on the timer
//! (`Timer::content`).
//!
//! The same context answers the summoning incubator's `IncubatorTimer`
//! (`world::summoning::incubator`, super::items::incubator): its eggs live
//! on the timer too, and the farming hosts answer its clock, messages and
//! varbits.
//!
//! While a save file is written or parsed the varbits are the save's
//! projected varp map (`CoreData::varps`, the timer callbacks' state: the
//! file's `core_data.varp` is parsed into it before the timers, and
//! `Player::publish` copies it back to the canonical map after the parse),
//! with each write also put on the canonical player's varp map; the varps'
//! layouts come from [`FarmingDefs`]. The frames a parse would send are
//! queued ([`super::timers::TimerCall::Varp`]) and sent right after it,
//! before `reinitVarps` sends every varp again.
use super::{
    P,
    host::Live,
    inner::Inner,
    timers::{Host as TimerHost, Saving, TimerCall},
};
use crate::{
    definitions::item_config::json::Json,
    player::{
        core_data::{CoreData, Varps},
        variables,
    },
    timers::{self, Error, Handle, Manager, Result, Timer, content::Natives},
    world::brewing::{self, Brewing},
    world::farming::{
        self, Crops, FarmingPatch, Level, PatchDefinition,
        compost::{self, Compost, CompostBins},
        crops,
        seedlings::{self, Garden, Seedlings, Stumps},
    },
    world::summoning::incubator::{self, Incubator},
};
use std::{collections::HashMap, sync::Arc};

/// `FarmingPatch.nodeMap` over the cache's scenery definitions and the
/// farming varbits' layouts.
#[derive(Default)]
pub struct FarmingDefs {
    pub by_varbit: HashMap<i32, PatchDefinition>,
    /// varbit -> (varp, start bit, mask).
    pub layouts: HashMap<i32, (i32, i32, i32)>,
}

fn binding(e: impl std::fmt::Debug) -> farming::Error {
    farming::Error::Binding(format!("{e:?}"))
}
fn timer_error(e: farming::Error) -> Error {
    match e {
        farming::Error::Null => Error::Null,
        farming::Error::Cast => Error::Type,
        farming::Error::Number => Error::Number,
        farming::Error::Index => Error::Index,
        farming::Error::Binding(m) => Error::Binding(m),
    }
}

/// `LocalTime.now().getMinute()` of the clock's time, in UTC (the minute
/// of every zone whose offset is a whole number of hours).
fn local_minute(millis: i64) -> i32 {
    millis.div_euclid(60_000).rem_euclid(60) as i32
}

impl Live {
    /// `FarmingPatch`'s companion: the patch definitions of every patch
    /// node (its `nodeMap`), the farming varbits' layouts.
    pub fn install_farming(&mut self) -> std::result::Result<(), String> {
        let mut defs = FarmingDefs::default();
        let scene = &mut self.walk.scene.definitions;
        for node in farming::data::patch_nodes() {
            let def = scene.for_id(node);
            let (varbit, name, children) = {
                let d = def.read();
                (
                    d.config_file_id,
                    d.name.clone().unwrap_or_else(|| "null".into()),
                    d.children_ids.clone(),
                )
            };
            let children = children.map(|c| {
                c.read()
                    .iter()
                    .map(|id| {
                        let name = if *id == -1 {
                            "null".to_string()
                        } else {
                            scene
                                .for_id(*id)
                                .read()
                                .name
                                .clone()
                                .unwrap_or_else(|| "null".into())
                        };
                        (*id, name)
                    })
                    .collect::<Vec<_>>()
            });
            defs.by_varbit
                .insert(varbit, PatchDefinition { name, children });
        }
        let mut assets = self.inner.varbits.clone();
        let varbits = FarmingPatch::all()
            .map(|p| p.varbit())
            .chain(CompostBins::ALL.iter().map(|b| b.varbit()))
            // The incubators' varbits (super::items::incubator), which
            // IncubatorTimer's onRegister sets while a save is parsed.
            .chain([incubator::TAVERLEY_VARBIT, incubator::YANILLE_VARBIT])
            // The brewing vats' and barrels' varbits (super::items::brewing),
            // which BrewGrowth's parse sets while a save is parsed.
            .chain(brewing::BrewingVat::VARBITS);
        for id in varbits {
            let definition = self
                .inner
                .state
                .identity()
                .varbits()
                .for_id(id, &mut assets)
                .map_err(|e| format!("farming varbit {id}: {e:?}"))?;
            let d = definition.read();
            let mask = d.mask().map_err(|e| format!("varbit {id}: {e:?}"))?;
            defs.layouts.insert(id, (d.varp_id, d.start_bit, mask));
        }
        self.inner.timers.farming = Some(Arc::new(defs));
        Ok(())
    }

    /// `getOrStartTimer<CropGrowth>(player)` and `f` over its patch map
    /// with the live farming host.
    pub fn with_crops<T>(
        &mut self,
        p: &P,
        f: impl FnOnce(&mut Crops, &mut LiveFarm<'_>) -> farming::Result<T>,
    ) -> farming::Result<T> {
        let timer = self
            .with_timers(p, |natives, manager| {
                if let Some(timer) = manager.get_where(|t| t.class_name == crops::CLASS)? {
                    return Ok(timer);
                }
                let timer = crop_timer();
                manager.register(Some(&timer), &mut (), &mut Farmed { inner: natives })?;
                Ok(timer)
            })
            .map_err(binding)?;
        let mut crops = take(&timer).map_err(binding)?;
        let mut host = LiveFarm {
            live: self,
            p: p.clone(),
        };
        let result = f(&mut crops, &mut host);
        put(&timer, crops);
        result
    }

    /// `f` over `p`'s Compost timer (`None` when none runs) with the live
    /// farming host; a timer `f` started (`getOrStartTimer<Compost>`) is
    /// registered after it, with the bins it made.
    pub fn with_compost<T>(
        &mut self,
        p: &P,
        f: impl FnOnce(&mut Option<Compost>, &mut LiveFarm<'_>) -> farming::Result<T>,
    ) -> farming::Result<T> {
        let timer = self
            .with_timers(p, |_, manager| {
                manager.get_where(|t| t.class_name == compost::CLASS)
            })
            .map_err(binding)?;
        let mut slot = match &timer {
            Some(t) => Some(take_compost(t).map_err(binding)?),
            None => None,
        };
        let mut host = LiveFarm {
            live: self,
            p: p.clone(),
        };
        let result = f(&mut slot, &mut host);
        match (timer, slot) {
            (Some(t), Some(c)) => put_compost(&t, c),
            (Some(t), None) => put_compost(&t, Compost::default()),
            (None, Some(c)) => {
                let timer = compost_timer(c);
                self.with_timers(p, |natives, manager| {
                    manager.register(Some(&timer), &mut (), &mut Farmed { inner: natives })
                })
                .map_err(binding)?;
            }
            (None, None) => {}
        }
        result
    }

    /// `getOrStartTimer<SeedlingGrowth>(player)` and `f` over its
    /// seedlings with the live farming host.
    pub fn with_seedlings<T>(
        &mut self,
        p: &P,
        f: impl FnOnce(&mut Seedlings, &mut LiveFarm<'_>) -> farming::Result<T>,
    ) -> farming::Result<T> {
        let timer = self
            .with_timers(p, |natives, manager| {
                if let Some(timer) =
                    manager.get_where(|t| t.class_name == seedlings::SEEDLING_CLASS)?
                {
                    return Ok(timer);
                }
                let timer = seedling_timer(Seedlings::default());
                manager.register(Some(&timer), &mut (), &mut Farmed { inner: natives })?;
                Ok(timer)
            })
            .map_err(binding)?;
        let mut content: Seedlings = take_any(&timer, "SeedlingGrowth").map_err(binding)?;
        let mut host = LiveFarm {
            live: self,
            p: p.clone(),
        };
        let result = f(&mut content, &mut host);
        put_any(&timer, content);
        result
    }

    /// `getOrStartTimer<StumpGrowth>(player)` and `f` over its stumps
    /// with the live farming host.
    pub fn with_stumps<T>(
        &mut self,
        p: &P,
        f: impl FnOnce(&mut Stumps, &mut LiveFarm<'_>) -> farming::Result<T>,
    ) -> farming::Result<T> {
        let timer = self
            .with_timers(p, |natives, manager| {
                if let Some(timer) =
                    manager.get_where(|t| t.class_name == seedlings::STUMP_CLASS)?
                {
                    return Ok(timer);
                }
                let timer = stump_timer(Stumps::default());
                manager.register(Some(&timer), &mut (), &mut Farmed { inner: natives })?;
                Ok(timer)
            })
            .map_err(binding)?;
        let mut content: Stumps = take_any(&timer, "StumpGrowth").map_err(binding)?;
        let mut host = LiveFarm {
            live: self,
            p: p.clone(),
        };
        let result = f(&mut content, &mut host);
        put_any(&timer, content);
        result
    }

    /// The content of `p`'s timer of `class` (SeedlingGrowth or
    /// StumpGrowth), if one runs (no timer is started).
    pub fn farm_timer_of<T: Clone + 'static>(&self, p: &P, class: &str) -> Option<T> {
        let slot = self.inner.players.get(&p.node())?;
        let timer = slot
            .canonical
            .player
            .with_profile(|profile| {
                profile
                    .timers
                    .get_where(|t| t.class_name == class)
                    .ok()
                    .flatten()
            })
            .ok()
            .flatten()?;
        let t = timer.read();
        t.content
            .as_ref()
            .and_then(|c| c.downcast_ref::<T>())
            .cloned()
    }

    /// The bins of `p`'s Compost timer, if one runs.
    pub fn compost_of(&self, p: &P) -> Option<Compost> {
        let slot = self.inner.players.get(&p.node())?;
        let timer = slot
            .canonical
            .player
            .with_profile(|profile| {
                profile
                    .timers
                    .get_where(|t| t.class_name == compost::CLASS)
                    .ok()
                    .flatten()
            })
            .ok()
            .flatten()?;
        let t = timer.read();
        t.content
            .as_ref()
            .and_then(|c| c.downcast_ref::<Compost>())
            .cloned()
    }

    /// The patch map of `p`'s CropGrowth, if one runs (no timer is started).
    pub fn crops_of(&self, p: &P) -> Option<Crops> {
        let slot = self.inner.players.get(&p.node())?;
        let timer = slot
            .canonical
            .player
            .with_profile(|profile| {
                profile
                    .timers
                    .get_where(|t| t.class_name == crops::CLASS)
                    .ok()
                    .flatten()
            })
            .ok()
            .flatten()?;
        let t = timer.read();
        t.content
            .as_ref()
            .and_then(|c| c.downcast_ref::<Crops>())
            .cloned()
    }
}

/// A new `CropGrowth`: `PersistTimer(500, "farming:crops", isSoft = true)`.
pub fn crop_timer() -> Handle {
    let mut timer = Timer::new(
        crops::INTERVAL,
        crops::IDENTIFIER.into(),
        crops::CLASS.into(),
        true,
    );
    timer.is_soft = true;
    timer.content = Some(Box::new(Crops::default()));
    Handle::new(timer)
}

fn is_crops(timer: &Handle) -> bool {
    timer.read().class_name == crops::CLASS
}

/// A new `Compost`: `PersistTimer(500, "farming:compost", isSoft = true)`.
pub fn compost_timer(bins: Compost) -> Handle {
    let mut timer = Timer::new(
        compost::INTERVAL,
        compost::IDENTIFIER.into(),
        compost::CLASS.into(),
        true,
    );
    timer.is_soft = true;
    timer.content = Some(Box::new(bins));
    Handle::new(timer)
}

fn is_compost(timer: &Handle) -> bool {
    timer.read().class_name == compost::CLASS
}

/// A new `SeedlingGrowth`: `PersistTimer(1, "farming:seedling", isSoft = true)`.
pub fn seedling_timer(content: Seedlings) -> Handle {
    let mut timer = Timer::new(
        seedlings::INTERVAL,
        seedlings::SEEDLING_IDENTIFIER.into(),
        seedlings::SEEDLING_CLASS.into(),
        true,
    );
    timer.is_soft = true;
    timer.content = Some(Box::new(content));
    Handle::new(timer)
}

/// A new `StumpGrowth`: `PersistTimer(1, "farming:stump", isSoft = true)`.
pub fn stump_timer(content: Stumps) -> Handle {
    let mut timer = Timer::new(
        seedlings::INTERVAL,
        seedlings::STUMP_IDENTIFIER.into(),
        seedlings::STUMP_CLASS.into(),
        true,
    );
    timer.is_soft = true;
    timer.content = Some(Box::new(content));
    Handle::new(timer)
}

/// A new `IncubatorTimer`: `PersistTimer(500, "incubation")`.
pub fn incubator_timer(content: Incubator) -> Handle {
    let mut timer = Timer::new(
        incubator::INTERVAL,
        incubator::IDENTIFIER.into(),
        incubator::TIMER_CLASS.into(),
        true,
    );
    timer.content = Some(Box::new(content));
    Handle::new(timer)
}

/// A new `BrewGrowth`: `PersistTimer(brewCycleTime, "cooking:brewing",
/// isSoft = true)` holding `content`'s vats.
pub fn growth_timer(content: Brewing) -> Handle {
    let mut timer = Timer::new(
        brewing::CYCLE,
        brewing::GROWTH_IDENTIFIER.into(),
        brewing::GROWTH_CLASS.into(),
        true,
    );
    timer.is_soft = true;
    timer.content = Some(Box::new(content));
    Handle::new(timer)
}

/// A new `KeldaStoutGrowth`: `PersistTimer(500, "cooking:brewing-kelda",
/// isSoft = true)` (its state is varbit 736).
pub fn kelda_timer() -> Handle {
    let mut timer = Timer::new(
        brewing::KELDA_INTERVAL,
        brewing::KELDA_IDENTIFIER.into(),
        brewing::KELDA_CLASS.into(),
        true,
    );
    timer.is_soft = true;
    Handle::new(timer)
}

fn is_growth(timer: &Handle) -> bool {
    timer.read().class_name == brewing::GROWTH_CLASS
}
fn is_kelda(timer: &Handle) -> bool {
    timer.read().class_name == brewing::KELDA_CLASS
}

pub(in crate::world::live) fn brewing_error(e: brewing::Error) -> Error {
    match e {
        brewing::Error::Null => Error::Null,
        brewing::Error::Cast => Error::Type,
        brewing::Error::Number => Error::Number,
        brewing::Error::Index => Error::Index,
        brewing::Error::NoSuchElement => Error::Binding("java.util.NoSuchElementException".into()),
        brewing::Error::Binding(m) => Error::Binding(m),
    }
}

fn is_incubator(timer: &Handle) -> bool {
    timer.read().class_name == incubator::TIMER_CLASS
}

fn incubator_error(e: incubator::Error) -> Error {
    match e {
        incubator::Error::Null => Error::Null,
        incubator::Error::Cast => Error::Type,
        incubator::Error::Number => Error::Number,
        incubator::Error::ArrayIndex
        | incubator::Error::ListIndex
        | incubator::Error::StringIndex => Error::Index,
        incubator::Error::Binding(m) => Error::Binding(m),
    }
}

fn is_seedlings(timer: &Handle) -> bool {
    timer.read().class_name == seedlings::SEEDLING_CLASS
}
fn is_stumps(timer: &Handle) -> bool {
    timer.read().class_name == seedlings::STUMP_CLASS
}

/// A SeedlingGrowth's or StumpGrowth's list taken out for an operation.
pub(in crate::world::live) fn take_any<T: 'static>(timer: &Handle, class: &str) -> Result<T> {
    let mut t = timer.write();
    let content = t
        .content
        .take()
        .ok_or_else(|| Error::Binding(format!("{class}'s list is held by another operation")))?;
    match content.downcast::<T>() {
        Ok(v) => Ok(*v),
        Err(other) => {
            t.content = Some(other);
            Err(Error::Binding(format!("{class} fields of another kind")))
        }
    }
}
pub(in crate::world::live) fn put_any<T: Send + Sync + 'static>(timer: &Handle, v: T) {
    timer.write().content = Some(Box::new(v));
}

/// The bins taken out of the timer for an operation.
fn take_compost(timer: &Handle) -> Result<Compost> {
    let mut t = timer.write();
    let content = t
        .content
        .take()
        .ok_or_else(|| Error::Binding("Compost's bin map is held by another operation".into()))?;
    match content.downcast::<Compost>() {
        Ok(bins) => Ok(*bins),
        Err(other) => {
            t.content = Some(other);
            Err(Error::Binding("Compost fields of another kind".into()))
        }
    }
}
fn put_compost(timer: &Handle, bins: Compost) {
    timer.write().content = Some(Box::new(bins));
}

/// The patch map taken out of the timer for an operation.
fn take(timer: &Handle) -> Result<Crops> {
    let mut t = timer.write();
    let content = t.content.take().ok_or_else(|| {
        Error::Binding("CropGrowth's patch map is held by another operation".into())
    })?;
    match content.downcast::<Crops>() {
        Ok(crops) => Ok(*crops),
        Err(other) => {
            t.content = Some(other);
            Err(Error::Binding("CropGrowth fields of another kind".into()))
        }
    }
}
fn put(timer: &Handle, crops: Crops) {
    timer.write().content = Some(Box::new(crops));
}

// ---------------------------------------------------- the farming hosts

/// `farming::Host` over the live world, for one player.
pub struct LiveFarm<'a> {
    pub live: &'a mut Live,
    pub p: P,
}

impl farming::Host for LiveFarm<'_> {
    fn varbit(&mut self, id: i32) -> farming::Result<i32> {
        self.live
            .inner
            .variables(&self.p, |ctx, owner| {
                variables::get_varbit(ctx, Some(owner), id)
            })
            .map_err(binding)
    }
    fn set_varbit(&mut self, id: i32, value: i32) -> farming::Result<()> {
        self.live
            .inner
            .variables(&self.p, |ctx, owner| {
                variables::set_varbit(ctx, Some(owner), id, value, false)
            })
            .map_err(binding)
    }
    fn now(&mut self) -> farming::Result<i64> {
        Ok((self.live.inner.clock)())
    }
    fn minute(&mut self) -> farming::Result<i32> {
        Ok(local_minute((self.live.inner.clock)()))
    }
    fn next_int(&mut self, bound: i32) -> farming::Result<i32> {
        self.live
            .inner
            .generators
            .shared_next_int(bound)
            .ok_or_else(|| farming::Error::Binding("RandomFunction.RANDOM.nextInt".into()))
    }
    fn log(&mut self, origin: &str, level: Level, message: &str) -> farming::Result<()> {
        self.live
            .inner
            .log_line(format!("[{origin}] {}: {message}", level.name()));
        Ok(())
    }
    fn username(&mut self) -> farming::Result<String> {
        Ok(self.live.inner.slot(&self.p).name.clone())
    }
    fn debug(&mut self, message: &str) -> farming::Result<()> {
        let debug = self
            .live
            .inner
            .canonical(&self.p)
            .player
            .attributes()
            .boolean("debug", false)
            .unwrap_or(false);
        if debug {
            self.live.inner.message(&self.p, message).map_err(binding)?;
        }
        Ok(())
    }
    fn patch_definition(&mut self, varbit: i32) -> farming::Result<Option<PatchDefinition>> {
        let defs = self.live.inner.timers.farming.clone().ok_or_else(|| {
            farming::Error::Binding("FarmingPatch's definitions are not installed".into())
        })?;
        Ok(defs.by_varbit.get(&varbit).cloned())
    }
}

/// `farming::Host` while a save file is written or read.
pub struct SavingFarm<'a, 's> {
    pub saving: &'a mut Saving<'s>,
    pub p: P,
    /// The save's projected varps (the timer callbacks' `CoreData`), which
    /// `Player::publish` copies over the canonical map after a parse: a
    /// varbit is read from and written to them, so a parse's offline
    /// catch-up survives the publish. `None` outside a save operation.
    pub varps: Option<&'a mut Varps>,
}

impl SavingFarm<'_, '_> {
    fn defs(&self) -> farming::Result<Arc<FarmingDefs>> {
        self.saving.farming.defs.clone().ok_or_else(|| {
            farming::Error::Binding("FarmingPatch's definitions are not installed".into())
        })
    }
    fn layout(&self, id: i32) -> farming::Result<(i32, i32, i32)> {
        self.defs()?
            .layouts
            .get(&id)
            .copied()
            .ok_or_else(|| farming::Error::Binding(format!("varbit {id} outside farming")))
    }
    fn values(&self) -> farming::Result<variables::Values> {
        self.saving
            .farming
            .values
            .clone()
            .ok_or(farming::Error::Null)
    }
    /// A varp's value: the projected map's while a save operation holds one
    /// (it holds every canonical varp and the file's own), else the
    /// canonical map's.
    fn varp(&self, varp: i32) -> farming::Result<i32> {
        Ok(match self.varps.as_deref() {
            Some(varps) => varps.get(varp),
            None => self.values()?.get(varp),
        }
        .unwrap_or(0))
    }
}

impl farming::Host for SavingFarm<'_, '_> {
    fn varbit(&mut self, id: i32) -> farming::Result<i32> {
        let (varp, start, mask) = self.layout(id)?;
        let current = self.varp(varp)?;
        Ok(current.wrapping_shr(start as u32) & mask)
    }
    fn set_varbit(&mut self, id: i32, value: i32) -> farming::Result<()> {
        let (varp, start, mask) = self.layout(id)?;
        let values = self.values()?;
        let current = self.varp(varp)? & !mask.wrapping_shl(start as u32);
        let new = current | (value & mask).wrapping_shl(start as u32);
        if let Some(varps) = self.varps.as_deref_mut() {
            varps.insert(varp, new);
        }
        values.put(varp, Some(new));
        self.saving
            .calls
            .push(TimerCall::Varp(self.p.clone(), varp, new));
        Ok(())
    }
    fn now(&mut self) -> farming::Result<i64> {
        let clock = self
            .saving
            .farming
            .clock
            .clone()
            .ok_or_else(|| farming::Error::Binding("the clock while a save is read".into()))?;
        Ok(clock())
    }
    fn minute(&mut self) -> farming::Result<i32> {
        let now = farming::Host::now(self)?;
        Ok(local_minute(now))
    }
    fn next_int(&mut self, bound: i32) -> farming::Result<i32> {
        self.saving
            .generators
            .shared_next_int(bound)
            .ok_or_else(|| farming::Error::Binding("RandomFunction.RANDOM.nextInt".into()))
    }
    fn log(&mut self, origin: &str, level: Level, message: &str) -> farming::Result<()> {
        self.saving
            .lines
            .push(format!("[{origin}] {}: {message}", level.name()));
        Ok(())
    }
    fn username(&mut self) -> farming::Result<String> {
        Ok(self.saving.farming.username.clone())
    }
    fn debug(&mut self, message: &str) -> farming::Result<()> {
        self.saving
            .calls
            .push(TimerCall::Debug(self.p.clone(), message.into()));
        Ok(())
    }
    fn patch_definition(&mut self, varbit: i32) -> farming::Result<Option<PatchDefinition>> {
        Ok(self.defs()?.by_varbit.get(&varbit).cloned())
    }
}

/// A save file is written or read without running a timer: SeedlingGrowth's
/// containers are never asked for there.
impl Garden for SavingFarm<'_, '_> {
    fn inventory_slot(&mut self, _: i32) -> farming::Result<Option<i32>> {
        Err(farming::Error::Binding(
            "the inventory while a save is read".into(),
        ))
    }
    fn inventory_replace(&mut self, _: i32, _: i32) -> farming::Result<()> {
        Err(farming::Error::Binding(
            "the inventory while a save is read".into(),
        ))
    }
    fn bank_holds(&mut self, _: i32) -> farming::Result<bool> {
        Err(farming::Error::Binding(
            "the bank while a save is read".into(),
        ))
    }
    fn bank_remove(&mut self, _: i32, _: i32) -> farming::Result<bool> {
        Err(farming::Error::Binding(
            "the bank while a save is read".into(),
        ))
    }
    fn bank_add(&mut self, _: i32) -> farming::Result<bool> {
        Err(farming::Error::Binding(
            "the bank while a save is read".into(),
        ))
    }
}

/// What [`SavingFarm`] needs of the file's player, set by
/// `Inner::environment_run`.
#[derive(Default)]
pub struct SavingFarming {
    pub defs: Option<Arc<FarmingDefs>>,
    /// The canonical player's varp map (shared, not copied).
    pub values: Option<variables::Values>,
    pub clock: Option<Arc<crate::auth::Clock>>,
    pub username: String,
}

impl Inner {
    /// [`SavingFarming`] for the player whose file is written or read.
    pub fn saving_farming(&self, p: &P) -> SavingFarming {
        SavingFarming {
            defs: self.timers.farming.clone(),
            values: self.canonical(p).player.variables().values(),
            clock: Some(self.clock.clone()),
            username: self.slot(p).name.clone(),
        }
    }
}

// ---------------------------------------------------- the timer context

/// The state a timer callback runs with: the save's projected core data
/// while a save file is written or read, nothing in the running world.
pub trait FarmState {
    /// The projected varps a save operation publishes, if any.
    fn projected_varps(&mut self) -> Option<&mut Varps>;
}
impl FarmState for () {
    fn projected_varps(&mut self) -> Option<&mut Varps> {
        None
    }
}
impl FarmState for CoreData {
    fn projected_varps(&mut self) -> Option<&mut Varps> {
        Some(&mut self.varps)
    }
}

/// A timers context that can make the farming host of its player.
pub trait FarmBinding {
    type Farm<'a>: Garden + incubator::Host + brewing::Host
    where
        Self: 'a;
    /// The host, over `varps` when the callback's state projects them.
    fn farm<'a>(&'a mut self, varps: Option<&'a mut Varps>) -> Self::Farm<'a>;
}

impl<'n, 'h> FarmBinding for Natives<'n, TimerHost<'h>> {
    type Farm<'a>
        = LiveFarm<'a>
    where
        Self: 'a;
    fn farm<'a>(&'a mut self, _: Option<&'a mut Varps>) -> LiveFarm<'a> {
        let p = self.entity.clone();
        LiveFarm {
            live: &mut *self.host.ctx.live,
            p,
        }
    }
}

impl<'n, 's> FarmBinding for Natives<'n, Saving<'s>> {
    type Farm<'a>
        = SavingFarm<'a, 's>
    where
        Self: 'a;
    fn farm<'a>(&'a mut self, varps: Option<&'a mut Varps>) -> SavingFarm<'a, 's> {
        let p = self.entity.clone();
        SavingFarm {
            saving: &mut *self.host,
            p,
            varps,
        }
    }
}

/// The timers' `Context` with `CropGrowth` answered here.
pub struct Farmed<'w, C> {
    pub inner: &'w mut C,
}

impl<C: FarmBinding> Farmed<'_, C> {
    /// `f` over an IncubatorTimer's eggs with the farming host, which
    /// answers the incubator's services (super::items::incubator).
    fn incubator<T>(
        &mut self,
        timer: &Handle,
        varps: Option<&mut Varps>,
        f: impl FnOnce(&mut Incubator, &mut C::Farm<'_>) -> incubator::Result<T>,
    ) -> Result<T> {
        let mut eggs = take_any::<Incubator>(timer, incubator::TIMER_CLASS)?;
        let result = {
            let mut farm = self.inner.farm(varps);
            f(&mut eggs, &mut farm)
        };
        put_any(timer, eggs);
        result.map_err(incubator_error)
    }

    /// `f` over a BrewGrowth's vats with the farming host, which answers
    /// the timer's services (super::items::brewing).
    fn brewing<T>(
        &mut self,
        timer: &Handle,
        varps: Option<&mut Varps>,
        f: impl FnOnce(&mut Brewing, &mut C::Farm<'_>) -> brewing::Result<T>,
    ) -> Result<T> {
        let mut vats = take_any::<Brewing>(timer, brewing::GROWTH_CLASS)?;
        let result = {
            let mut farm = self.inner.farm(varps);
            f(&mut vats, &mut farm)
        };
        put_any(timer, vats);
        result.map_err(brewing_error)
    }

    fn crops<T>(
        &mut self,
        timer: &Handle,
        varps: Option<&mut Varps>,
        f: impl FnOnce(&mut Crops, &mut C::Farm<'_>) -> farming::Result<T>,
    ) -> Result<T> {
        let mut crops = take(timer)?;
        let result = {
            let mut farm = self.inner.farm(varps);
            f(&mut crops, &mut farm)
        };
        put(timer, crops);
        result.map_err(timer_error)
    }

    fn list<L: Send + Sync + 'static, T>(
        &mut self,
        timer: &Handle,
        class: &str,
        varps: Option<&mut Varps>,
        f: impl FnOnce(&mut L, &mut C::Farm<'_>) -> farming::Result<T>,
    ) -> Result<T> {
        let mut list = take_any::<L>(timer, class)?;
        let result = {
            let mut farm = self.inner.farm(varps);
            f(&mut list, &mut farm)
        };
        put_any(timer, list);
        result.map_err(timer_error)
    }

    fn compost<T>(
        &mut self,
        timer: &Handle,
        varps: Option<&mut Varps>,
        f: impl FnOnce(&mut Compost, &mut C::Farm<'_>) -> farming::Result<T>,
    ) -> Result<T> {
        let mut bins = take_compost(timer)?;
        let result = {
            let mut farm = self.inner.farm(varps);
            f(&mut bins, &mut farm)
        };
        put_compost(timer, bins);
        result.map_err(timer_error)
    }
}

/// A farming host whose clock answers one reading.
struct Frozen<H> {
    h: H,
    now: i64,
}

impl<H: farming::Host> farming::Host for Frozen<H> {
    fn varbit(&mut self, id: i32) -> farming::Result<i32> {
        self.h.varbit(id)
    }
    fn set_varbit(&mut self, id: i32, value: i32) -> farming::Result<()> {
        self.h.set_varbit(id, value)
    }
    fn now(&mut self) -> farming::Result<i64> {
        Ok(self.now)
    }
    fn minute(&mut self) -> farming::Result<i32> {
        self.h.minute()
    }
    fn next_int(&mut self, bound: i32) -> farming::Result<i32> {
        self.h.next_int(bound)
    }
    fn log(&mut self, origin: &str, level: Level, message: &str) -> farming::Result<()> {
        self.h.log(origin, level, message)
    }
    fn username(&mut self) -> farming::Result<String> {
        self.h.username()
    }
    fn debug(&mut self, message: &str) -> farming::Result<()> {
        self.h.debug(message)
    }
    fn patch_definition(&mut self, varbit: i32) -> farming::Result<Option<PatchDefinition>> {
        self.h.patch_definition(varbit)
    }
}

impl<C: FarmBinding> Farmed<'_, C> {
    /// `StumpGrowth.run`. The clock is read once for the whole run (the
    /// original reads it for each stump, the same millisecond in practice)
    /// so that the CropGrowth a due stump's `getPatchFor` starts is
    /// registered on the manager before the stumps are walked.
    fn run_stumps<S>(
        &mut self,
        timer: &Handle,
        manager: &mut Manager,
        state: &mut S,
    ) -> Result<bool>
    where
        S: FarmState,
        C: timers::Context<S>,
    {
        let mut stumps = take_any::<Stumps>(timer, seedlings::STUMP_CLASS)?;
        let result = self.walk_stumps(&mut stumps, manager, state);
        put_any(timer, stumps);
        result
    }

    fn walk_stumps<S>(
        &mut self,
        stumps: &mut Stumps,
        manager: &mut Manager,
        state: &mut S,
    ) -> Result<bool>
    where
        S: FarmState,
        C: timers::Context<S>,
    {
        let now = {
            let mut farm = self.inner.farm(state.projected_varps());
            farming::Host::now(&mut farm).map_err(timer_error)?
        };
        let due = stumps
            .stumps
            .iter()
            .any(|s| now > s.ttl && FarmingPatch::for_varbit(s.varbit).is_some());
        let crop = if due {
            Some(match manager.get_where(|t| t.class_name == crops::CLASS)? {
                Some(t) => t,
                None => {
                    let t = crop_timer();
                    manager.register(Some(&t), state, self)?;
                    t
                }
            })
        } else {
            None
        };
        let mut patches = match &crop {
            Some(t) => Some(take(t)?),
            None => None,
        };
        let result = {
            let mut farm = Frozen {
                h: self.inner.farm(state.projected_varps()),
                now,
            };
            stumps.run(&mut farm, |h, fp| {
                let c = patches.as_mut().ok_or_else(|| {
                    farming::Error::Binding("CropGrowth was not started for the stump".into())
                })?;
                let i = c.get_patch(fp, true).expect("an added patch");
                c.patches[i].1.regrow_if_tree_stump(h)
            })
        };
        if let (Some(t), Some(c)) = (crop, patches) {
            put(&t, c);
        }
        result.map_err(timer_error)
    }
}

impl<S: FarmState, C: timers::Context<S> + FarmBinding> timers::Context<S> for Farmed<'_, C> {
    fn is_player(&self, state: &S) -> bool {
        self.inner.is_player(state)
    }
    fn modal_open(&mut self, state: &mut S) -> Result<bool> {
        self.inner.modal_open(state)
    }
    fn script_delay(&mut self, state: &mut S) -> Result<i32> {
        self.inner.script_delay(state)
    }
    fn ticks(&mut self, state: &mut S) -> Result<i32> {
        self.inner.ticks(state)
    }
    fn entity_name(&mut self, state: &mut S) -> Result<Option<String>> {
        self.inner.entity_name(state)
    }
    fn before_register(
        &mut self,
        timer: &Handle,
        manager: &mut Manager,
        state: &mut S,
    ) -> Result<()> {
        if is_crops(timer)
            || is_compost(timer)
            || is_seedlings(timer)
            || is_stumps(timer)
            || is_incubator(timer)
            || is_growth(timer)
            || is_kelda(timer)
        {
            return Ok(());
        }
        self.inner.before_register(timer, manager, state)
    }
    fn on_register(&mut self, timer: &Handle, manager: &mut Manager, state: &mut S) -> Result<()> {
        if is_crops(timer) {
            return self.crops(timer, state.projected_varps(), |c, h| c.on_register(h));
        }
        if is_compost(timer) || is_seedlings(timer) || is_stumps(timer) {
            // `player = entity as? Player!!`: the timer's host knows its
            // player.
            return Ok(());
        }
        if is_incubator(timer) {
            let player = self.inner.is_player(state);
            return self.incubator(timer, state.projected_varps(), |t, h| {
                t.on_register(h, player)
            });
        }
        if is_growth(timer) {
            return self.brewing(timer, state.projected_varps(), |b, h| b.on_register(h));
        }
        if is_kelda(timer) {
            return Ok(());
        }
        self.inner.on_register(timer, manager, state)
    }
    fn on_removal(&mut self, timer: &Handle, manager: &mut Manager, state: &mut S) -> Result<()> {
        if is_crops(timer)
            || is_compost(timer)
            || is_seedlings(timer)
            || is_stumps(timer)
            || is_incubator(timer)
            || is_growth(timer)
            || is_kelda(timer)
        {
            return Ok(());
        }
        self.inner.on_removal(timer, manager, state)
    }
    fn run(&mut self, timer: &Handle, manager: &mut Manager, state: &mut S) -> Result<bool> {
        if is_crops(timer) {
            return self.crops(timer, state.projected_varps(), |c, h| c.run(h));
        }
        if is_compost(timer) {
            return self.compost(timer, state.projected_varps(), |c, h| c.run(h));
        }
        if is_seedlings(timer) {
            return self.list(
                timer,
                seedlings::SEEDLING_CLASS,
                state.projected_varps(),
                |s: &mut Seedlings, h| s.run(h),
            );
        }
        if is_stumps(timer) {
            return self.run_stumps(timer, manager, state);
        }
        if is_incubator(timer) {
            let player = self.inner.is_player(state);
            return self.incubator(timer, state.projected_varps(), |t, h| t.run(h, player));
        }
        if is_growth(timer) {
            return self.brewing(timer, state.projected_varps(), |b, h| b.run(h));
        }
        if is_kelda(timer) {
            let mut farm = self.inner.farm(state.projected_varps());
            return brewing::kelda_run(&mut farm).map_err(brewing_error);
        }
        self.inner.run(timer, manager, state)
    }
    fn initial_delay(
        &mut self,
        timer: &Handle,
        manager: &mut Manager,
        state: &mut S,
    ) -> Result<i32> {
        if is_crops(timer) {
            return self.crops(timer, state.projected_varps(), |_, h| {
                Crops::initial_delay(h)
            });
        }
        if is_compost(timer) {
            return Ok(Compost::initial_delay());
        }
        if is_seedlings(timer) || is_stumps(timer) {
            // RSTimer.getInitialRunDelay: the run interval.
            return Ok(seedlings::INTERVAL);
        }
        if is_incubator(timer) {
            return Ok(incubator::INITIAL_DELAY);
        }
        if is_growth(timer) {
            return Ok(brewing::CYCLE);
        }
        if is_kelda(timer) {
            return Ok(brewing::KELDA_INTERVAL);
        }
        self.inner.initial_delay(timer, manager, state)
    }
    fn save(
        &mut self,
        timer: &Handle,
        root: &mut Json,
        manager: &mut Manager,
        state: &mut S,
    ) -> Result<()> {
        if is_crops(timer) {
            return self.crops(timer, state.projected_varps(), |c, h| c.save(h, root));
        }
        if is_compost(timer) {
            return self.compost(timer, state.projected_varps(), |c, _| c.save(root));
        }
        if is_seedlings(timer) {
            return self.list(
                timer,
                seedlings::SEEDLING_CLASS,
                state.projected_varps(),
                |s: &mut Seedlings, _| s.save(root),
            );
        }
        if is_stumps(timer) {
            return self.list(
                timer,
                seedlings::STUMP_CLASS,
                state.projected_varps(),
                |s: &mut Stumps, _| s.save(root),
            );
        }
        if is_incubator(timer) {
            return self.incubator(timer, state.projected_varps(), |t, _| t.save(root));
        }
        if is_growth(timer) {
            return self.brewing(timer, state.projected_varps(), |b, _| b.save(root));
        }
        if is_kelda(timer) {
            // PersistTimer's own save: nothing beyond the identifier.
            return Ok(());
        }
        self.inner.save(timer, root, manager, state)
    }
    fn parse(
        &mut self,
        timer: &Handle,
        data: &Json,
        manager: &mut Manager,
        state: &mut S,
    ) -> Result<()> {
        if is_crops(timer) {
            return self.crops(timer, state.projected_varps(), |c, h| c.parse(h, data));
        }
        if is_compost(timer) {
            return self.compost(timer, state.projected_varps(), |c, h| c.parse(h, data));
        }
        if is_seedlings(timer) {
            return self.list(
                timer,
                seedlings::SEEDLING_CLASS,
                state.projected_varps(),
                |s: &mut Seedlings, _| s.parse(data),
            );
        }
        if is_stumps(timer) {
            return self.list(
                timer,
                seedlings::STUMP_CLASS,
                state.projected_varps(),
                |s: &mut Stumps, _| s.parse(data),
            );
        }
        if is_incubator(timer) {
            return self.incubator(timer, state.projected_varps(), |t, _| t.parse(data));
        }
        if is_growth(timer) {
            return self.brewing(timer, state.projected_varps(), |b, h| b.parse(h, data));
        }
        if is_kelda(timer) {
            return Ok(());
        }
        self.inner.parse(timer, data, manager, state)
    }
    fn resolve(
        &mut self,
        identifier: &str,
        manager: &mut Manager,
        state: &mut S,
    ) -> Result<Option<Handle>> {
        // TimerRegistry.getTimerInstance: CropGrowth's prototype is
        // registered under its identifier (the registry's keys are ROOT
        // lowercase).
        if rs09_game_core::java_lower::lowercase_root(identifier) == crops::IDENTIFIER {
            return Ok(Some(crop_timer()));
        }
        if rs09_game_core::java_lower::lowercase_root(identifier) == compost::IDENTIFIER {
            return Ok(Some(compost_timer(Compost::default())));
        }
        if rs09_game_core::java_lower::lowercase_root(identifier) == seedlings::SEEDLING_IDENTIFIER
        {
            return Ok(Some(seedling_timer(Seedlings::default())));
        }
        if rs09_game_core::java_lower::lowercase_root(identifier) == seedlings::STUMP_IDENTIFIER {
            return Ok(Some(stump_timer(Stumps::default())));
        }
        if rs09_game_core::java_lower::lowercase_root(identifier) == incubator::IDENTIFIER {
            return Ok(Some(incubator_timer(Incubator::default())));
        }
        if rs09_game_core::java_lower::lowercase_root(identifier) == brewing::GROWTH_IDENTIFIER {
            return Ok(Some(growth_timer(Brewing::default())));
        }
        if rs09_game_core::java_lower::lowercase_root(identifier) == brewing::KELDA_IDENTIFIER {
            return Ok(Some(kelda_timer()));
        }
        self.inner.resolve(identifier, manager, state)
    }
    fn run_failure(
        &mut self,
        class_name: &str,
        entity_name: Option<&str>,
        state: &mut S,
    ) -> Result<()> {
        self.inner.run_failure(class_name, entity_name, state)
    }
    fn unknown_timer(&mut self, identifier: &str, state: &mut S) -> Result<()> {
        self.inner.unknown_timer(identifier, state)
    }
    fn exception(&mut self, error: &Error, state: &mut S) -> Result<()> {
        self.inner.exception(error, state)
    }
}
