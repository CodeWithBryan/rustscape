//! The live world's answers to `world::content::minigame::mta_dialogues::Host`
//! (the Mage Training Arena dialogues, docs/mta-dialogues.md): the saved
//! ActivityData's `startedMta` and Pizazz Points, `NPC.clear()` and the
//! arena's shop and Telekinetic Theatre (super::super::items::mta); without
//! the arena installed those refuse by name.
use super::super::{P, host::Live};
use crate::world::{
    content::{self, minigame::mta_dialogues},
    dialogue::{Error, NodeHandle, Result},
};

fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

impl mta_dialogues::Host for Live {
    fn mta_started(&mut self, player: &NodeHandle) -> Result<bool> {
        let p = self.content_player(player)?;
        self.inner
            .with_profile(&p, |profile| profile.saved.activity.started_mta)
            .map_err(bind)
    }
    fn mta_set_started(&mut self, player: &NodeHandle, value: bool) -> Result<()> {
        let p = self.content_player(player)?;
        self.inner
            .with_profile(&p, |profile| profile.saved.activity.started_mta = value)
            .map_err(bind)
    }
    fn mta_pizazz_points(&mut self, player: &NodeHandle, index: i32) -> Result<i32> {
        let p = self.content_player(player)?;
        let points = self
            .inner
            .with_profile(&p, |profile| profile.saved.activity.pizazz_points.clone())
            .map_err(bind)?;
        // `pizazzPoints[index]`: out of range is an ArrayIndexOutOfBoundsException.
        usize::try_from(index)
            .ok()
            .and_then(|i| points.get(i).copied())
            .ok_or(Error::Index)
    }
    fn mta_shop_open(&mut self, player: &NodeHandle) -> Result<()> {
        if !self.round.mta.installed {
            return Err(content::refused(
                "MTAShop.open (MageTrainingArenaPlugin is not installed)",
            ));
        }
        let p = self.content_player(player)?;
        self.mta_shop_open(&p).map_err(bind)
    }
    fn mta_telekinetic_zone(&mut self, player: &NodeHandle) -> Result<()> {
        // TelekineticZone.getZone(player): a new zone when the player has
        // none (super::super::items::mta).
        if !self.round.mta.installed {
            return Err(content::refused(
                "TelekineticZone.getZone (MageTrainingArenaPlugin is not installed)",
            ));
        }
        let p = self.content_player(player)?;
        self.mta_theatre_zone(&p).map_err(bind)
    }
    fn mta_telekinetic_set_up(&mut self, player: &NodeHandle) -> Result<()> {
        // getZone(player).setUp(): the next random maze.
        if !self.round.mta.installed {
            return Err(content::refused(
                "TelekineticZone.setUp (MageTrainingArenaPlugin is not installed)",
            ));
        }
        let p = self.content_player(player)?;
        self.mta_theatre_set_up(&p).map_err(bind)
    }
    fn npc_clear(&mut self, npc: &P) -> Result<()> {
        Live::npc_clear(self, &npc.0).map_err(bind)
    }
}
