//! The bedroom's furniture and the combat rings in the live world
//! (`world::construction::bedroom`): ClockPlugin's "read",
//! ShavingStandHandler's "preen", WardrobeHandler's "change-clothes" and
//! CombatRing's "climb-over", each installed when the class scan names it.
//!
//! The clock reads the minute of the system clock in UTC (the original
//! formats the JVM's default time zone; the two agree in every zone whose
//! offset is whole hours). The hairdresser and clothes interfaces open as
//! components, but their ComponentPlugins (HairDresserInterface,
//! ThessaliaInterface: the set-up and the buttons) are not ported: each
//! open is logged as skipped by name.
use super::{
    P,
    host::Live,
    house::{Visitor, fail},
};
use crate::{
    definitions::{option_handler, property::Property},
    world::{
        construction::{
            Result,
            bedroom::{self, Bedroom},
        },
        doors::Handle as Scenery,
    },
};

/// The four plugins' handler object on the definitions.
#[derive(Clone, Copy, Debug)]
pub struct BedroomPlugin;
impl option_handler::NativeOptionHandler for BedroomPlugin {}

impl Bedroom for Visitor<'_> {
    fn minute(&mut self) -> Result<i32> {
        let seconds = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        Ok(((seconds / 60) % 60) as i32)
    }
    fn item_message(&mut self, player: &P, item: i32, text: &str) -> Result<()> {
        let interpreter = self.live.interpreter_of(player);
        let lines = crate::world::dialogue::Lines::new(vec![Some(text.encode_utf16().collect())]);
        let sent = interpreter.send_item_message_id(self.live, item, &lines);
        self.live.inner.drain(player);
        sent.map(|_| ()).map_err(fail)
    }
    fn appearance_male(&mut self, player: &P) -> Result<bool> {
        Ok(self
            .live
            .inner
            .canonical(player)
            .player
            .appearance()
            .is_male())
    }
}

impl Live {
    /// The four plugins' `newInstance`, each if the class scan names it.
    pub fn install_bedroom(&mut self) -> std::result::Result<(), String> {
        let scanned = crate::startup::scan::section("scan.initializable");
        for (class, id, option) in bedroom::registrations() {
            if !scanned.contains(&class) {
                continue;
            }
            let plugin = option_handler::Handler::new(class, BedroomPlugin);
            let definition = self.walk.scene.definitions.for_id(id);
            let handlers = definition.read().handlers.clone();
            handlers.write().insert(
                format!("option:{option}"),
                Property::OptionHandler(plugin.clone()),
            );
        }
        Ok(())
    }

    /// The four plugins' `handle`.
    pub fn bedroom_handle(&mut self, p: &P, object: &Scenery, option: &str) -> Result<bool> {
        let handled = bedroom::handle(&mut Visitor { live: self }, p, object, option);
        self.inner.drain(p);
        // The opened interface's ComponentPlugin (its set-up and buttons).
        match option {
            "preen" => self
                .inner
                .not_ported
                .skip("HairDresserInterface (the hairdresser interface's ComponentPlugin)"),
            "change-clothes" => self
                .inner
                .not_ported
                .skip("ThessaliaInterface (the clothes interface's ComponentPlugin)"),
            _ => {}
        }
        handled
    }
}
