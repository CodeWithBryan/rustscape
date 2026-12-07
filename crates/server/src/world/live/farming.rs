//! Farming in the live world (`world::farming`, docs/farming.md): the
//! `CropGrowth` timer on the players' timer managers (registered, run every
//! 500 ticks, saved and parsed with the save file's timers) and the
//! patches' varbits.
//!
//! The timer runs beside the engine timers: [`Farmed`] wraps the timers'
//! `Context` (the live [`super::timers::Host`] while the world runs,
//! [`super::timers::Saving`] while a save file is written or read) and
//! answers the `CropGrowth` class itself; every other class goes to the
//! wrapped context unchanged. The patch map lives on the timer
//! (`Timer::content`).
//!
//! While a save file is parsed the varbits are the canonical player's varp
//! map written directly (the varps' layouts come from [`FarmingDefs`]); the
//! frames a parse would send are queued ([`super::timers::TimerCall::Varp`])
//! and sent right after it, before `reinitVarps` sends every varp again.
use super::{
    P,
    host::Live,
    inner::Inner,
    timers::{Host as TimerHost, Saving, TimerCall},
};
use crate::{
    definitions::item_config::json::Json,
    player::variables,
    timers::{self, Error, Handle, Manager, Result, Timer, content::Natives},
    world::farming::{
        self, Crops, FarmingPatch, Level, PatchDefinition,
        compost::{self, Compost, CompostBins},
        crops,
    },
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
            .chain(CompostBins::ALL.iter().map(|b| b.varbit()));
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
}

impl farming::Host for SavingFarm<'_, '_> {
    fn varbit(&mut self, id: i32) -> farming::Result<i32> {
        let (varp, start, mask) = self.layout(id)?;
        let current = self.values()?.get(varp).unwrap_or(0);
        Ok(current.wrapping_shr(start as u32) & mask)
    }
    fn set_varbit(&mut self, id: i32, value: i32) -> farming::Result<()> {
        let (varp, start, mask) = self.layout(id)?;
        let values = self.values()?;
        let current = values.get(varp).unwrap_or(0) & !mask.wrapping_shl(start as u32);
        let new = current | (value & mask).wrapping_shl(start as u32);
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

/// A timers context that can make the farming host of its player.
pub trait FarmBinding {
    type Farm<'a>: farming::Host
    where
        Self: 'a;
    fn farm(&mut self) -> Self::Farm<'_>;
}

impl<'n, 'h> FarmBinding for Natives<'n, TimerHost<'h>> {
    type Farm<'a>
        = LiveFarm<'a>
    where
        Self: 'a;
    fn farm(&mut self) -> LiveFarm<'_> {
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
    fn farm(&mut self) -> SavingFarm<'_, 's> {
        let p = self.entity.clone();
        SavingFarm {
            saving: &mut *self.host,
            p,
        }
    }
}

/// The timers' `Context` with `CropGrowth` answered here.
pub struct Farmed<'w, C> {
    pub inner: &'w mut C,
}

impl<C: FarmBinding> Farmed<'_, C> {
    fn crops<T>(
        &mut self,
        timer: &Handle,
        f: impl FnOnce(&mut Crops, &mut C::Farm<'_>) -> farming::Result<T>,
    ) -> Result<T> {
        let mut crops = take(timer)?;
        let result = {
            let mut farm = self.inner.farm();
            f(&mut crops, &mut farm)
        };
        put(timer, crops);
        result.map_err(timer_error)
    }

    fn compost<T>(
        &mut self,
        timer: &Handle,
        f: impl FnOnce(&mut Compost, &mut C::Farm<'_>) -> farming::Result<T>,
    ) -> Result<T> {
        let mut bins = take_compost(timer)?;
        let result = {
            let mut farm = self.inner.farm();
            f(&mut bins, &mut farm)
        };
        put_compost(timer, bins);
        result.map_err(timer_error)
    }
}

impl<S, C: timers::Context<S> + FarmBinding> timers::Context<S> for Farmed<'_, C> {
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
        if is_crops(timer) || is_compost(timer) {
            return Ok(());
        }
        self.inner.before_register(timer, manager, state)
    }
    fn on_register(&mut self, timer: &Handle, manager: &mut Manager, state: &mut S) -> Result<()> {
        if is_crops(timer) {
            return self.crops(timer, |c, h| c.on_register(h));
        }
        if is_compost(timer) {
            // `player = entity as? Player!!`: the bins already know theirs.
            return Ok(());
        }
        self.inner.on_register(timer, manager, state)
    }
    fn on_removal(&mut self, timer: &Handle, manager: &mut Manager, state: &mut S) -> Result<()> {
        if is_crops(timer) || is_compost(timer) {
            return Ok(());
        }
        self.inner.on_removal(timer, manager, state)
    }
    fn run(&mut self, timer: &Handle, manager: &mut Manager, state: &mut S) -> Result<bool> {
        if is_crops(timer) {
            return self.crops(timer, |c, h| c.run(h));
        }
        if is_compost(timer) {
            return self.compost(timer, |c, h| c.run(h));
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
            return self.crops(timer, |_, h| Crops::initial_delay(h));
        }
        if is_compost(timer) {
            return Ok(Compost::initial_delay());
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
            return self.crops(timer, |c, h| c.save(h, root));
        }
        if is_compost(timer) {
            return self.compost(timer, |c, _| c.save(root));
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
            return self.crops(timer, |c, h| c.parse(h, data));
        }
        if is_compost(timer) {
            return self.compost(timer, |c, h| c.parse(h, data));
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
