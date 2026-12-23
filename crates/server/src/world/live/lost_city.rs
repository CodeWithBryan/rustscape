//! Lost City in the live world (world::content::lumbridge::lost_city,
//! docs/lost-city.md): the login listener and `DramenTreeHook`.
use super::{P, host::Live};

impl Live {
    /// LostCity's `login(player)` (`GameWorld.loginListeners`): the
    /// Dramen tree hook at stage 20 or below.
    pub fn lost_city_login(&mut self, p: &P) -> Result<(), String> {
        use crate::world::content::lumbridge::lost_city::{self, LostCity};
        let result = self
            .inner
            .quest_call(p, |h, me| lost_city::login(&LostCity::default(), h, me));
        self.inner.drain(p);
        result.map_err(|e| format!("LostCity.login: {e:?}"))
    }

    /// `DramenTreeHook.process(player, event)` for an interaction whose
    /// target and option pass its first test.
    pub fn dramen_tree_hook(&mut self, _p: &P) -> Result<(), String> {
        Err(format!(
            "{}DramenTreeHook (the Tree Spirit)",
            crate::world::content::REFUSED
        ))
    }
}
