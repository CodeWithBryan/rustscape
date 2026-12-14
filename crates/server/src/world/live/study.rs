//! The study in the live world (`world::construction::study`): LecternPlugin
//! ("study" on the seven lecterns, its 2-tick world pulse opening the
//! tablet interface 400), TeleTabInterface (onOpen(400)'s varps and
//! on(400)'s tablet buttons with the making pulse on the player's pulse
//! manager) and TelescopePlugin ("observe" on the three telescopes).
//!
//! [`super::house::Visitor`] is the library's `Study` host. Not ported,
//! answered by name: the Varrock
//! diary task of a Varrock tablet made on a mahogany lectern (a named skip).
use super::{
    P,
    host::Live,
    house::{Visitor, fail},
};
use crate::{
    definitions::{item::Shared, option_handler, property::Property},
    player::attributes::AttributeValue,
    pulses,
    world::{
        action_locks,
        construction::{
            Error, Result,
            chapel::Chapel,
            study::{self, Study, StudyPulse, TabletPulse, TelescopePulse},
        },
        doors::Handle as Scenery,
        interface_listeners::{Button, Callback},
    },
};

/// The classes the scans name.
pub const LECTERN_CLASS: &str = "content.global.skill.construction.decoration.study.LecternPlugin";
pub const TELESCOPE_CLASS: &str =
    "content.global.skill.construction.decoration.study.TelescopePlugin";
pub const INTERFACE_CLASS: &str =
    "content.global.skill.construction.decoration.study.LecternPlugin$TeleTabInterface";
const STUDY_PULSE: &str =
    "content.global.skill.construction.decoration.study.LecternPlugin$handle$1";
const TABLET_PULSE: &str = "content.global.skill.construction.decoration.study.LecternPlugin$TeleTabInterface$defineInterfaceListeners$2$1";
const TELESCOPE_PULSE: &str =
    "content.global.skill.construction.decoration.study.TelescopePlugin$handle$1$1";

/// LecternPlugin's and TelescopePlugin's handler object on the definitions.
#[derive(Clone, Copy, Debug)]
pub struct StudyPlugin;
impl option_handler::NativeOptionHandler for StudyPlugin {}

/// TeleTabInterface's on(400) and onOpen(400).
pub struct TabletButtons;
impl crate::world::component_objects::NativeObject for TabletButtons {}
pub struct TabletOpen;
impl crate::world::component_objects::NativeObject for TabletOpen {}

/// A running pulse of the study.
pub enum StudyTask {
    Study(StudyPulse),
    Tablets(TabletPulse),
    Telescope(TelescopePulse),
}

fn refuse<T>(what: &str) -> Result<T> {
    Err(Error::Service(format!(
        "not ported in the live world: {what}"
    )))
}

impl Visitor<'_> {
    fn study_submit(
        &mut self,
        player: &P,
        delay: i32,
        class: &str,
        task: StudyTask,
        standard: bool,
    ) -> Result<()> {
        let checks = (delay == 2 || standard).then(|| Shared::new(vec![Some(player.node())]));
        let handle = Shared::new(pulses::Pulse::new(
            delay,
            checks,
            pulses::Class::Other,
            class.into(),
        ));
        if standard {
            let submitted = self
                .live
                .run_standard_pulse(player, handle.clone())
                .map_err(Error::Service)?;
            if !submitted {
                return Ok(());
            }
            self.live.walk.stopping_pulses.push(handle.clone());
        } else {
            self.live
                .driver
                .pulser()
                .submit(Some(handle.clone()))
                .map_err(fail)?;
        }
        self.live
            .inner
            .houses
            .study
            .push((handle, player.clone(), task));
        Ok(())
    }
}

impl Study for Visitor<'_> {
    fn set_lectern(&mut self, player: &P, id: i32) -> Result<()> {
        let attributes = self.live.inner.canonical(player).player.attributes();
        attributes.set_integer(study::LECTERN_ATTRIBUTE, id);
        Ok(())
    }
    fn lectern(&mut self, player: &P) -> Result<Option<i32>> {
        let attributes = self.live.inner.canonical(player).player.attributes();
        match attributes.get(study::LECTERN_ATTRIBUTE) {
            None => Ok(None),
            Some(AttributeValue::Int(id)) => Ok(Some(id)),
            Some(_) => Err(Error::Cast),
        }
    }
    fn spellbook(&mut self, player: &P) -> Result<i32> {
        self.live
            .inner
            .with_profile(player, |profile| profile.spell_book)
            .map_err(fail)
    }
    fn bones_to_peaches(&mut self, player: &P) -> Result<bool> {
        self.live
            .inner
            .with_profile(player, |profile| profile.saved.activity.bones_to_peaches)
            .map_err(fail)
    }
    fn ardougne_unlocked(&mut self, player: &P) -> Result<bool> {
        let attributes = self.live.inner.canonical(player).player.attributes();
        attributes
            .boolean(
                crate::world::global_items::tablets::ARDOUGNE_TELE_ATTRIBUTE,
                false,
            )
            .map_err(|_| Error::Cast)
    }
    fn equipment_has_any(&mut self, player: &P, ids: &[i32]) -> Result<bool> {
        let equipment = self.live.inner.canonical(player).player.equipment();
        Ok(ids.iter().any(|&id| equipment.contains(id, 1)))
    }
    fn lock_forever(&mut self, player: &P) -> Result<()> {
        let state = &mut self.live.inner.state;
        let locks = state.locks(&player.0).map_err(fail)?;
        locks
            .lock_forever(state, &mut action_locks::Clock)
            .map_err(fail)
    }
    fn submit_study(&mut self, player: &P, pulse: StudyPulse) -> Result<()> {
        // GameWorld.Pulser.submit(new Pulse() {...}): delay 1, no checks.
        self.study_submit(player, 1, STUDY_PULSE, StudyTask::Study(pulse), false)
    }
    fn run_tablets(&mut self, player: &P, pulse: TabletPulse) -> Result<()> {
        self.study_submit(player, 1, TABLET_PULSE, StudyTask::Tablets(pulse), true)
    }
    fn varrock_diary(&mut self, _: &P) -> Result<()> {
        self.live
            .inner
            .not_ported
            .skip("AchievementDiaryManager.finishTask (the Varrock tablet on a mahogany lectern)");
        Ok(())
    }
    fn star_ticks(&mut self) -> Result<i32> {
        // ShootingStarPlugin.getStar().ticks (super::items::shooting_star).
        match self.live.shooting_star_ticks() {
            Some(ticks) => Ok(ticks),
            None => refuse("ShootingStarPlugin.getStar (the plugin is not installed)"),
        }
    }
    fn study_random(&mut self, min: i32, max: i32) -> Result<i32> {
        Chapel::random_between(self, min, max)
    }
    fn submit_telescope(&mut self, player: &P, pulse: TelescopePulse) -> Result<()> {
        self.study_submit(
            player,
            2,
            TELESCOPE_PULSE,
            StudyTask::Telescope(pulse),
            false,
        )
    }
    fn telescope_dialogue(&mut self, player: &P, lines: &[&str]) -> Result<()> {
        Chapel::send_dialogue(self, player, lines)
    }
}

impl Live {
    /// LecternPlugin's and TelescopePlugin's `newInstance`, and
    /// TeleTabInterface's listeners, each if its scan names it.
    pub fn install_study(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.initializable");
        for (class, ids, option) in [
            (
                LECTERN_CLASS,
                study::LECTERNS.collect::<Vec<_>>(),
                "option:study",
            ),
            (
                TELESCOPE_CLASS,
                study::TELESCOPES.to_vec(),
                "option:observe",
            ),
        ] {
            if !scanned.contains(&class) {
                continue;
            }
            let plugin = option_handler::Handler::new(class, StudyPlugin);
            for id in ids {
                let definition = self.walk.scene.definitions.for_id(id);
                let handlers = definition.read().handlers.clone();
                handlers
                    .write()
                    .insert(option.into(), Property::OptionHandler(plugin.clone()));
            }
        }
        let interfaces = crate::startup::scan::section("scan.contentInterfaces");
        if interfaces.contains(&INTERFACE_CLASS) {
            let listeners = self.listeners.clone();
            listeners
                .add_open(study::TABLET_INTERFACE, Callback::open(TabletOpen))
                .map_err(|e| format!("{INTERFACE_CLASS}: {e:?}"))?;
            listeners
                .add(
                    study::TABLET_INTERFACE,
                    None,
                    Callback::button(TabletButtons),
                )
                .map_err(|e| format!("{INTERFACE_CLASS}: {e:?}"))?;
        }
        Ok(())
    }

    /// LecternPlugin.handle or TelescopePlugin.handle.
    pub fn study_handle(&mut self, p: &P, object: &Scenery, option: &str) -> Result<bool> {
        let id = object.read().id;
        let mut visitor = Visitor { live: self };
        let handled = match option {
            "study" => study::study(&mut visitor, p, id),
            "observe" => study::observe(&mut visitor, p, object),
            _ => Ok(false),
        };
        self.inner.drain(p);
        handled
    }

    /// TeleTabInterface's on(400).
    pub fn study_button(&mut self, p: &P, button: Button) -> Result<bool> {
        let handled = study::button(&mut Visitor { live: self }, p, button.button);
        self.inner.drain(p);
        handled
    }

    /// The body of a study pulse, if `pulse` is one.
    pub fn study_pulse_body(
        &mut self,
        pulse: &pulses::Handle,
    ) -> Option<std::result::Result<bool, String>> {
        let pulses = &mut self.inner.houses.study;
        let at = pulses.iter().position(|(h, ..)| h.same(pulse))?;
        let (handle, p, mut task) = pulses.remove(at);
        if !self.inner.players.contains_key(&p.node()) {
            return Some(Ok(true));
        }
        let mut visitor = Visitor { live: self };
        let result = match &mut task {
            StudyTask::Study(t) => t.pulse(&mut visitor, &p),
            StudyTask::Tablets(t) => t.pulse(&mut visitor, &p),
            StudyTask::Telescope(t) => t.pulse(&mut visitor, &p),
        };
        self.inner.drain(&p);
        if matches!(result, Ok(false)) {
            self.inner.houses.study.push((handle, p, task));
        }
        Some(result.map_err(|e| format!("the study's pulse: {e:?}")))
    }

    /// A study pulse a pulse manager stopped (Pulse.stop: nothing more).
    pub fn study_stopped(&mut self, pulse: &pulses::Handle) -> bool {
        let pulses = &mut self.inner.houses.study;
        let before = pulses.len();
        pulses.retain(|(h, ..)| !h.same(pulse));
        pulses.len() != before
    }
}

impl super::inner::Inner {
    /// TeleTabInterface's onOpen(400): varps 261 and 262 by the lectern.
    pub fn study_open_listener(
        &mut self,
        callback: &Callback,
        p: &P,
    ) -> Option<crate::world::interfaces::Result<()>> {
        callback.value::<TabletOpen>()?;
        let id = match self
            .canonical(p)
            .player
            .attributes()
            .get(study::LECTERN_ATTRIBUTE)
        {
            Some(AttributeValue::Int(id)) => id,
            _ => 0,
        };
        let (a, b) = study::lectern_varps(id);
        let result = self.variables(p, |ctx, owner| {
            crate::player::variables::set_varp(ctx, Some(owner), 261, a, false)?;
            crate::player::variables::set_varp(ctx, Some(owner), 262, b, false)
        });
        Some(result.map_err(|e| crate::world::interfaces::Error::Binding(format!("{e:?}"))))
    }
}

/// Whether a component object is TeleTabInterface's on(400).
pub fn is_tablet_interface(callback: &Callback) -> bool {
    callback.value::<TabletButtons>().is_some()
}
