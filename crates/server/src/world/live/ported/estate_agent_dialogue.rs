//! The live world's answers to `world::content::global::estate_agent_dialogue::Host`
//! (content/global/skill/construction/EstateAgentDialogue.kt): the player's
//! HouseManager of super::super::construction, each change written back to
//! the save view. The coins, levels, guidebook, diary and skillcape come
//! from the shared content services. The live binding has no corpus of its
//! own (the manager's behaviour is checked by oracle/construction).
use super::super::{P, host::Live};
use crate::world::{
    construction,
    content::global::estate_agent_dialogue,
    dialogue::{Error, NodeHandle, Result},
    doors::Location,
};

fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

/// A construction failure as the dialogue reports it.
fn house_error(e: construction::Error) -> Error {
    match e {
        construction::Error::Null => Error::Null,
        construction::Error::Index => Error::Index,
        construction::Error::Cast => Error::Cast,
        other => bind(other),
    }
}

impl Live {
    /// A player of this world, or the ClassCastException of a node that is
    /// not one.
    fn house_player(&self, player: &NodeHandle) -> Result<P> {
        if self.inner.players.contains_key(&player.node) {
            Ok(P(player.clone()))
        } else {
            Err(Error::Cast)
        }
    }
}

impl estate_agent_dialogue::Host for Live {
    fn house_has_house(&mut self, player: &NodeHandle) -> Result<bool> {
        let p = self.house_player(player)?;
        Ok(self.house_read(&p, |m| m.has_house()))
    }
    fn house_location(&mut self, player: &NodeHandle) -> Result<usize> {
        let p = self.house_player(player)?;
        Ok(self.house_read(&p, |m| m.location))
    }
    fn house_set_location(&mut self, player: &NodeHandle, location: usize) -> Result<()> {
        let p = self.house_player(player)?;
        self.house_run(&p, |m, _| {
            m.location = location;
            Ok(())
        })
        .map_err(house_error)
    }
    fn house_style(&mut self, player: &NodeHandle) -> Result<usize> {
        let p = self.house_player(player)?;
        Ok(self.house_read(&p, |m| m.style))
    }
    fn house_redecorate(&mut self, player: &NodeHandle, style: usize) -> Result<()> {
        let p = self.house_player(player)?;
        self.house_run(&p, |m, host| m.redecorate(host, style))
            .map_err(house_error)
    }
    fn house_create_new_house_at(&mut self, player: &NodeHandle, location: usize) -> Result<()> {
        let p = self.house_player(player)?;
        self.house_run(&p, |m, host| m.create_new_house_at(host, location))
            .map_err(house_error)
    }
    fn location_in_region(&mut self, location: &Location, region: i32) -> Result<bool> {
        let [x, y, _] = location.coordinates();
        Ok((x >> 6 << 8 | (y >> 6)) == region)
    }
}
