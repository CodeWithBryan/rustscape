//! Lost City in the live world (world::content::lumbridge::lost_city,
//! docs/lost-city.md): the login listener, `DramenTreeHook`, and
//! ShamusTreeListener's static Shamus with his hiding pulse (each a
//! `GameWorld.Pulser` pulse, run at the start of the tick it is due:
//! [`Live::lost_city_pulses`]).
use super::{P, host::Live};
use crate::world::{
    content::lumbridge::{shamus_dialogue, shamus_tree_listener as stl},
    dialogue::{self as d, NodeHandle},
    doors::Location,
};

/// Lost City's static NPCs and pending pulses.
#[derive(Default)]
pub struct LostCityWorld {
    /// ShamusTreeListener's `SHAMUS` (made by the listener's init block at
    /// boot).
    pub shamus: Option<P>,
    /// The ticks Shamus's hiding pulses are due at.
    pub shamus_pulses: Vec<i32>,
}

type Result<T> = d::Result<T>;

fn bind<E: std::fmt::Debug>(e: E) -> d::Error {
    d::Error::Binding(format!("{e:?}"))
}

impl Live {
    /// LostCity's `login(player)` (`GameWorld.loginListeners`): the
    /// Dramen tree hook at stage 20 or below.
    pub fn lost_city_login(&mut self, p: &P) -> std::result::Result<(), String> {
        use crate::world::content::lumbridge::lost_city::{self, LostCity};
        let result = self
            .inner
            .quest_call(p, |h, me| lost_city::login(&LostCity::default(), h, me));
        self.inner.drain(p);
        result.map_err(|e| format!("LostCity.login: {e:?}"))
    }

    /// `DramenTreeHook.process(player, event)` for an interaction whose
    /// target and option pass its first test.
    pub fn dramen_tree_hook(&mut self, _p: &P) -> std::result::Result<(), String> {
        Err(format!(
            "{}DramenTreeHook (the Tree Spirit)",
            crate::world::content::REFUSED
        ))
    }

    /// Runs the Lost City pulses due this tick.
    pub fn lost_city_pulses(&mut self) {
        let now = self.inner.ticks;
        let pulses = &mut self.content.lost_city.shamus_pulses;
        let (due, later): (Vec<i32>, Vec<i32>) = std::mem::take(pulses)
            .into_iter()
            .partition(|at| *at <= now);
        self.content.lost_city.shamus_pulses = later;
        for _ in due {
            match stl::pulse(self) {
                Ok(true) => {}
                Ok(false) => self
                    .content
                    .lost_city
                    .shamus_pulses
                    .push(now + stl::PULSE_DELAY),
                Err(e) => self
                    .inner
                    .log_line(format!("ShamusTreeListener's pulse failed: {e:?}")),
            }
        }
    }

    fn shamus(&self) -> Result<P> {
        self.content.lost_city.shamus.clone().ok_or(d::Error::Null)
    }
}

impl stl::Host for Live {
    fn shamus_init(&mut self) -> Result<()> {
        // `NPC(SHAMUS_654, Location(3138, 3211, 0))` (the companion's
        // class initialiser, once), then `init()`.
        let npc = match self.content.lost_city.shamus.clone() {
            Some(npc) => npc,
            None => {
                let [x, y, z] = stl::SHAMUS_SPAWN;
                let npc = P(self
                    .npc_new(stl::SHAMUS, Some(Location::new(x, y, z)), None)
                    .map_err(bind)?);
                self.content.lost_city.shamus = Some(npc.clone());
                npc
            }
        };
        Live::npc_init(self, npc.node()).map_err(bind)
    }
    fn shamus_set_walks(&mut self, walks: bool) -> Result<()> {
        let npc = self.shamus()?;
        self.inner
            .npcs
            .rows
            .get(&npc.node())
            .ok_or(d::Error::Null)?
            .brain
            .fields
            .write()
            .walks = walks;
        Ok(())
    }
    fn shamus_invisible(&mut self) -> Result<bool> {
        let npc = self.shamus()?;
        Ok(self
            .inner
            .npcs
            .ai
            .get(&npc.node())
            .is_some_and(|ai| ai.invisible))
    }
    fn shamus_set_invisible(&mut self, invisible: bool) -> Result<()> {
        let npc = self.shamus()?;
        crate::world::zones::Host::set_invisible(self, &npc.0, invisible).map_err(bind)
    }
    fn shamus_teleport_to_spawn(&mut self) -> Result<()> {
        let npc = self.shamus()?;
        let [x, y, z] = stl::SHAMUS_SPAWN;
        self.inner
            .state
            .actor(npc.node())
            .map_err(bind)?
            .queue
            .state
            .write()
            .entity
            .teleport_location = Some(Location::new(x, y, z));
        Ok(())
    }
    fn shamus_dialogue_player_none(&mut self) -> Result<bool> {
        let npc = self.shamus()?;
        let row = self
            .inner
            .npcs
            .rows
            .get(&npc.node())
            .ok_or(d::Error::Null)?;
        Ok(row.brain.fields.read().dialogue.is_none())
    }
    fn shamus_hatchet(&mut self, player: &NodeHandle) -> Result<bool> {
        self.has_usable_hatchet(&P(player.clone())).map_err(bind)
    }
    fn shamus_submit_pulse(&mut self, delay: i32) -> Result<()> {
        let at = self.inner.ticks + delay;
        self.content.lost_city.shamus_pulses.push(at);
        Ok(())
    }
}

impl shamus_dialogue::Host for Live {
    fn disappear_shamus(&mut self) -> Result<()> {
        // `SHAMUS.isInvisible = true`.
        stl::Host::shamus_set_invisible(self, true)
    }
}
