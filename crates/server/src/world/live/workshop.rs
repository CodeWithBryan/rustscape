//! The workshop in the live world (`world::construction::workshop`):
//! WorkbenchListeners ("work-at" and "upgrade" on the workbenches, on(397)'s
//! category buttons, onClose(397) and onClose(396)), FlatpackListener (a
//! flatpack used on any hotspot object) and StaySeated for the workshop
//! stools: the seating and standing forceMoves (ContentAPI forceMove's
//! script, super::items::agility, with the callback), the queued scripts
//! and the seated timer.
//!
//! StaySeated's PersistTimer runs here as a world pulse of delay 1 per
//! seated player (the timer's `run` every tick; soft, so locks and delays
//! do not hold it). It is not written to the save: a seated player who
//! leaves the house has the timer removed by HouseZone.enter/leave first.
use super::{
    P,
    host::Live,
    house::{Visitor, fail},
};
use crate::{
    definitions::item::Shared,
    player::attributes::AttributeValue,
    pulses,
    world::{
        animation::Animation,
        construction::{
            Error, Result,
            visit::Visit,
            workshop::{self, Arrival, Next, Script, Workshop},
        },
        doors::Location,
        interaction_listeners::{self as listeners, Function, FunctionKind},
        interface_listeners::{Button, Callback},
    },
};

/// The classes the scan names.
pub const WORKBENCH_CLASS: &str =
    "content.global.skill.construction.decoration.workshop.WorkbenchListeners";
pub const FLATPACK_CLASS: &str = "content.global.skill.construction.FlatpackListener";
const WORK_AT_LAMBDA: &str =
    "content.global.skill.construction.decoration.workshop.WorkbenchListeners$defineListeners$1";
const UPGRADE_LAMBDA: &str =
    "content.global.skill.construction.decoration.workshop.WorkbenchListeners$defineListeners$2";
const FLATPACK_LAMBDA: &str =
    "content.global.skill.construction.FlatpackListener$defineListeners$1";
const SCRIPT_LAMBDA: &str =
    "content.global.skill.construction.decoration.workshop.WorkbenchListeners$defineListeners$1$1";
const KETTLE_LAMBDA: &str =
    "content.global.skill.construction.decoration.kitchen.StoveInteraction$defineListeners$1$1";
const GLORY_LAMBDA: &str =
    "content.global.skill.construction.decoration.questhall.MountedGlory$mountedGloryAction$1";
const SEATED_PULSE: &str = "content.global.skill.construction.decoration.StaySeated";

/// WorkbenchListeners' two `on` lambdas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkbenchOption {
    WorkAt,
    Upgrade,
}
impl crate::world::component_objects::NativeObject for WorkbenchOption {}

/// FlatpackListener's `onUseWith` lambda.
pub struct FlatpackUse;
impl crate::world::component_objects::NativeObject for FlatpackUse {}

/// WorkbenchListeners' on(397), onClose(397) and onClose(396).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkbenchInterface {
    Buttons,
    CloseWorkbench,
    CloseBuild,
}
impl crate::world::component_objects::NativeObject for WorkbenchInterface {}

impl Workshop for Visitor<'_> {
    fn int_attribute(&mut self, player: &P, key: &str) -> Result<Option<i32>> {
        let attributes = self.live.inner.canonical(player).player.attributes();
        match attributes.get(key) {
            None => Ok(None),
            Some(AttributeValue::Int(v)) => Ok(Some(v)),
            Some(_) => Err(Error::Cast),
        }
    }
    fn set_int_attribute(&mut self, player: &P, key: &str, value: i32) -> Result<()> {
        let attributes = self.live.inner.canonical(player).player.attributes();
        attributes.set_integer(key, value);
        Ok(())
    }
    fn set_bool_attribute(&mut self, player: &P, key: &str, value: bool) -> Result<()> {
        let attributes = self.live.inner.canonical(player).player.attributes();
        attributes.set_boolean(key, value);
        Ok(())
    }
    fn selection(&mut self, player: &P) -> Result<Option<usize>> {
        // The BuildHotspot is kept as its ordinal.
        Ok(self
            .int_attribute(player, workshop::ATTRIBUTE_WORKBENCH_SELECTION)?
            .map(|v| v as usize))
    }
    fn set_selection(&mut self, player: &P, hotspot: usize) -> Result<()> {
        self.set_int_attribute(
            player,
            workshop::ATTRIBUTE_WORKBENCH_SELECTION,
            hotspot as i32,
        )
    }
    fn remove_attribute(&mut self, player: &P, key: &str) -> Result<()> {
        let attributes = self.live.inner.canonical(player).player.attributes();
        attributes.remove(key);
        Ok(())
    }
    fn scenery_id_at(&mut self, location: &Location) -> Result<Option<i32>> {
        let [x, y, z] = location.coordinates();
        let live = &mut *self.live;
        Ok(live
            .walk
            .scene
            .context(&mut live.walk.maps)
            .object(Location::new(x, y, z), -1, -1)
            .map_err(|e| Error::Service(e.0))?
            .map(|o| o.read().id))
    }
    fn animation_duration(&mut self, id: i32) -> Result<i32> {
        Ok(Animation::new(id).duration(&mut self.live.walk.animations))
    }
    fn reward_xp(&mut self, player: &P, skill: i32, xp: f64) -> Result<()> {
        let added =
            crate::world::combat_pulse::Host::add_experience(self.live, player, skill, xp, false);
        self.live.inner.drain(player);
        added.map_err(fail)
    }
    fn amount(&mut self, player: &P, id: i32) -> Result<i32> {
        let item = self.native(id, 1);
        let canonical = &self.live.inner.canonical(player).player;
        Ok(canonical.inventory().amount(Some(&item)))
    }
    fn queue(&mut self, player: &P, script: Script) -> Result<()> {
        use super::scripts::{Queued, ScriptCall};
        let strength = match script {
            Script::OpenWorkbench => crate::scripts::Strength::Weak,
            _ => crate::scripts::Strength::Soft,
        };
        let delay = script.delay();
        let lambda = match script {
            Script::Kettle { .. } => KETTLE_LAMBDA,
            Script::Glory { .. } => GLORY_LAMBDA,
            _ => SCRIPT_LAMBDA,
        };
        let function = Function::new(FunctionKind::Void, lambda, Queued::Workshop(script));
        self.live
            .script_call(player, ScriptCall::Queue(function, delay, strength, false))
            .map(|_| ())
            .map_err(fail)
    }
    fn force_move(
        &mut self,
        player: &P,
        start: &Location,
        dest: &Location,
        direction: i32,
        anim: i32,
        arrival: Arrival,
    ) -> Result<()> {
        use crate::world::force_movement::Direction as D;
        let dir = match direction {
            0 => D::North,
            1 => D::East,
            2 => D::South,
            3 => D::West,
            4 => D::NorthEast,
            5 => D::SouthEast,
            6 => D::SouthWest,
            _ => D::NorthWest,
        };
        // ticksToCycles(1): 30 cycles.
        self.live
            .content_force_move(
                player,
                start.coordinates(),
                dest.coordinates(),
                0,
                30,
                dir,
                anim,
                super::items::agility::ForceThen::Workshop(arrival),
            )
            .map_err(|e| Error::Service(format!("{e:?}")))
    }
    fn register_seated(&mut self, player: &P) -> Result<()> {
        // A second registration (`registerTimer` of another StaySeated)
        // keeps one running pulse here.
        if self
            .live
            .inner
            .houses
            .seated
            .iter()
            .any(|(_, p)| p == player)
        {
            return Ok(());
        }
        let handle = Shared::new(pulses::Pulse::new(
            1,
            None,
            pulses::Class::Other,
            SEATED_PULSE.into(),
        ));
        self.live
            .driver
            .pulser()
            .submit(Some(handle.clone()))
            .map_err(fail)?;
        self.live.inner.houses.seated.push((handle, player.clone()));
        Ok(())
    }
    fn remove_seated(&mut self, player: &P) -> Result<bool> {
        let seated = &mut self.live.inner.houses.seated;
        let Some(at) = seated.iter().position(|(_, p)| p == player) else {
            return Ok(false);
        };
        let (handle, _) = seated.remove(at);
        handle.write().running = false;
        Ok(true)
    }
    fn reset_animator(&mut self, player: &P) -> Result<()> {
        // Animation(-1, Priority.VERY_HIGH).
        self.live
            .entity_visualize(
                player,
                Some(Animation::with(
                    -1,
                    0,
                    Some(crate::world::animation::Priority::VeryHigh),
                )),
                None,
            )
            .map_err(fail)?;
        Ok(())
    }
    fn hostile_near(&mut self, player: &P) -> Result<bool> {
        let at = self.location(player)?.ok_or(Error::Null)?;
        let npcs = self
            .live
            .local(at, 5, crate::world::entity_regions::Select::Npcs)
            .map_err(fail)?;
        for npc in npcs {
            let victim = crate::world::npc_behaviour::Host::combat_victim(self.live, &P(npc))
                .map_err(fail)?;
            if victim.as_ref() == Some(player) {
                return Ok(true);
            }
        }
        Ok(false)
    }
    fn current_animation(&mut self, player: &P) -> Result<Option<i32>> {
        let animator = self.live.inner.canonical(player).animator.clone();
        Ok(animator.animation().map(|a| a.id()))
    }
    fn animation_finished(&mut self, player: &P) -> Result<bool> {
        // clocks[ANIMATION_END] < GameWorld.ticks.
        let end = self.live.script_clock(player, 1).map_err(fail)?;
        Ok(end < self.live.inner.ticks)
    }
    fn visualize(&mut self, player: &P, anim: i32, id: i32, height: i32, delay: i32) -> Result<()> {
        let graphics = crate::world::animation::Graphics::new(id, height, delay);
        self.live
            .entity_visualize(player, Some(Animation::new(anim)), Some(graphics))
            .map_err(fail)
    }
    fn global_audio(&mut self, location: &Location, id: i32) -> Result<()> {
        self.live
            .global_audio_full(location.clone(), id, 0, 1, 8)
            .map_err(fail)
    }
}

impl Live {
    /// WorkbenchListeners' and FlatpackListener's `defineListeners` and
    /// WorkbenchListeners' `defineInterfaceListeners`, each if the scan
    /// names it.
    pub fn install_workshop(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.contentInterfaces");
        if scanned.contains(&WORKBENCH_CLASS) {
            fn err(e: impl std::fmt::Debug) -> String {
                format!("{WORKBENCH_CLASS}: {e:?}")
            }
            let casing = super::global::RootCasing;
            for (option, lambda, which) in [
                ("work-at", WORK_AT_LAMBDA, WorkbenchOption::WorkAt),
                ("upgrade", UPGRADE_LAMBDA, WorkbenchOption::Upgrade),
            ] {
                self.item_actions
                    .listeners
                    .clone()
                    .add_ids(
                        &casing,
                        &workshop::WORKBENCHES,
                        listeners::Kind::Scenery.ordinal(),
                        &[option.encode_utf16().collect()],
                        Function::new(FunctionKind::On, lambda, which),
                    )
                    .map_err(err)?;
            }
            let interfaces = self.listeners.clone();
            interfaces
                .add(
                    workshop::WORKBENCH_INTERFACE,
                    None,
                    Callback::button(WorkbenchInterface::Buttons),
                )
                .map_err(err)?;
            interfaces
                .add_close(
                    workshop::WORKBENCH_INTERFACE,
                    Callback::open(WorkbenchInterface::CloseWorkbench),
                )
                .map_err(err)?;
            interfaces
                .add_close(
                    crate::world::construction::furnish::BUILD_INTERFACE,
                    Callback::open(WorkbenchInterface::CloseBuild),
                )
                .map_err(err)?;
        }
        if scanned.contains(&FLATPACK_CLASS) {
            // One onUseWith(SCENERY, flatpacks, hotspot) per hotspot.
            let flatpacks = workshop::flatpacks();
            for hotspot in workshop::hotspot_objects() {
                self.item_actions
                    .listeners
                    .clone()
                    .add_use_arrays(
                        listeners::Kind::Scenery.ordinal(),
                        &flatpacks,
                        &[hotspot],
                        Function::new(FunctionKind::UseWith, FLATPACK_LAMBDA, FlatpackUse),
                    )
                    .map_err(|e| format!("{FLATPACK_CLASS}: {e:?}"))?;
            }
        }
        Ok(())
    }

    /// "work-at" or "upgrade".
    pub fn workbench_on(
        &mut self,
        which: WorkbenchOption,
        player: &super::items::Node,
        node: &super::items::Node,
    ) -> std::result::Result<bool, String> {
        let (super::items::Node::Player(handle), super::items::Node::Scenery(object)) =
            (player, node)
        else {
            return Err("ClassCastException: the workbench's nodes".into());
        };
        let p = P(handle.clone());
        let mut visitor = Visitor { live: self };
        let out = match which {
            WorkbenchOption::WorkAt => workshop::work_at(&mut visitor, &p, object),
            WorkbenchOption::Upgrade => workshop::upgrade(&mut visitor, &p, object),
        };
        self.inner.drain(&p);
        let out = out.and_then(|v| self.house_changed(&p).map(|()| v));
        out.map_err(|e| format!("WorkbenchListeners: {e:?}"))
    }

    /// FlatpackListener's lambda.
    pub fn flatpack_use(
        &mut self,
        player: &super::items::Node,
        used: &super::items::Node,
        with: &super::items::Node,
    ) -> Result<bool> {
        let (
            super::items::Node::Player(handle),
            super::items::Node::Item(item),
            super::items::Node::Scenery(object),
        ) = (player, used, with)
        else {
            return Err(Error::Cast);
        };
        let p = P(handle.clone());
        let id = item.read().id();
        let out = workshop::use_flatpack(&mut Visitor { live: self }, &p, id, object);
        self.inner.drain(&p);
        let out = out?;
        self.house_changed(&p)?;
        Ok(out)
    }

    /// WorkbenchListeners' on(397).
    pub fn workbench_button(&mut self, p: &P, button: Button) -> Result<bool> {
        let out = workshop::category_button(&mut Visitor { live: self }, p, button.button);
        self.inner.drain(p);
        out
    }

    /// A queued script of the workshop at `stage`.
    pub fn workshop_queued(
        &mut self,
        p: &P,
        script: &Script,
        stage: i32,
    ) -> crate::scripts::Result<bool> {
        use super::scripts::ScriptCall;
        let next = workshop::script(&mut Visitor { live: self }, p, script, stage);
        self.inner.drain(p);
        let bind =
            |e: Error| crate::scripts::Error::Binding(format!("the workshop's script: {e:?}"));
        let next = next.map_err(bind)?;
        self.house_changed(p).map_err(bind)?;
        match next {
            Next::Stop => self.script_call(p, ScriptCall::Stop),
            Next::Delay(ticks) => self.script_call(p, ScriptCall::Delay(ticks)),
        }
    }

    /// A seating or standing forceMove's callback.
    pub fn workshop_arrived(&mut self, p: &P, arrival: Arrival) -> Result<()> {
        let out = workshop::arrived(&mut Visitor { live: self }, p, arrival);
        self.inner.drain(p);
        out
    }

    /// StaySeated's timer at a tick, if `pulse` is one: its `run`, and
    /// `onRemoval` when it ends.
    pub fn seated_pulse_body(
        &mut self,
        pulse: &pulses::Handle,
    ) -> Option<std::result::Result<bool, String>> {
        let seated = &self.inner.houses.seated;
        let (_, p) = seated.iter().find(|(h, _)| h.same(pulse))?.clone();
        if !self.inner.players.contains_key(&p.node()) {
            self.inner.houses.seated.retain(|(h, _)| !h.same(pulse));
            return Some(Ok(true));
        }
        let mut visitor = Visitor { live: self };
        let result = workshop::seated_tick(&mut visitor, &p).and_then(|keep| {
            if !keep {
                // TimerManager: a run answering false removes the timer.
                workshop::remove_timer(&mut visitor, &p)?;
            }
            Ok(!keep)
        });
        self.inner.drain(&p);
        Some(result.map_err(|e| format!("StaySeated: {e:?}")))
    }

    /// StaySeated.unseat for the house zone (the Visit host's `unseat`).
    pub fn stay_seated_unseat(&mut self, p: &P, forced: bool) -> Result<()> {
        let out = workshop::unseat(&mut Visitor { live: self }, p, forced);
        self.inner.drain(p);
        out
    }

    /// `removeTimer(player, "con:stay-seated")` with its `onRemoval`.
    pub fn stay_seated_remove(&mut self, p: &P) -> Result<()> {
        let out = workshop::remove_timer(&mut Visitor { live: self }, p);
        self.inner.drain(p);
        out
    }
}

impl super::inner::Inner {
    /// WorkbenchListeners' onClose(397) or onClose(396), if the callback is
    /// one: the three attributes cleared (397: unless in flatpack mode).
    pub fn workbench_close_listener(&mut self, callback: &Callback, p: &P) -> Option<bool> {
        let which = *callback.value::<WorkbenchInterface>()?;
        let attributes = self.canonical(p).player.attributes();
        let flatpack = attributes
            .boolean(
                crate::world::construction::furnish::ATTRIBUTE_FLATPACK_MODE,
                false,
            )
            .unwrap_or(false);
        if which == WorkbenchInterface::CloseBuild || !flatpack {
            for key in [
                crate::world::construction::furnish::ATTRIBUTE_FLATPACK_MODE,
                workshop::ATTRIBUTE_WORKBENCH_SELECTION,
                workshop::ATTRIBUTE_WORKBENCH_ID,
            ] {
                attributes.remove(key);
            }
        }
        Some(true)
    }
}

/// Whether a component object is WorkbenchListeners' on(397).
pub fn is_workbench_interface(callback: &Callback) -> bool {
    callback
        .value::<WorkbenchInterface>()
        .is_some_and(|w| *w == WorkbenchInterface::Buttons)
}
