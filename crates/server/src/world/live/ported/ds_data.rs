//! The live world's answer to `world::content::varrock::ds_data::Host`: the
//! player's saved quest data (player/saved_data's QuestData, saved with the
//! character as the original's "dragonSlayer" and "dragonSlayerPlanks").
use super::super::{P, host::Live};
use crate::{
    player::saved_data::QuestName,
    world::{
        content::varrock::ds_data,
        dialogue::{Error, NodeHandle, Result},
    },
};

fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

impl Live {
    fn ds_player(&self, player: &NodeHandle) -> Result<P> {
        if self.inner.players.contains_key(&player.node) {
            Ok(P(player.clone()))
        } else {
            Err(Error::Cast)
        }
    }
    fn ds_quest<T>(
        &mut self,
        player: &NodeHandle,
        f: impl FnOnce(&mut crate::player::saved_data::QuestData) -> T,
    ) -> Result<T> {
        let p = self.ds_player(player)?;
        self.inner
            .with_profile(&p, |profile| f(&mut profile.saved.quest))
            .map_err(bind)
    }
}

impl ds_data::Host for Live {
    fn ds_attribute(&mut self, player: &NodeHandle, name: &str) -> Result<bool> {
        self.ds_quest(player, |q| {
            q.dragon_slayer_attribute(QuestName::Literal(name))
        })
    }
    fn set_ds_attribute(&mut self, player: &NodeHandle, name: &str, value: bool) -> Result<()> {
        self.ds_quest(player, |q| {
            q.set_dragon_slayer_attribute(QuestName::Literal(name), value)
        })
    }
    fn ds_item(&mut self, player: &NodeHandle, name: &str) -> Result<bool> {
        self.ds_quest(player, |q| q.dragon_slayer_item(QuestName::Literal(name)))
    }
    fn ds_planks(&mut self, player: &NodeHandle) -> Result<i32> {
        self.ds_quest(player, |q| q.dragon_slayer_planks)
    }
    fn set_ds_planks(&mut self, player: &NodeHandle, value: i32) -> Result<()> {
        self.ds_quest(player, |q| q.dragon_slayer_planks = value)
    }
}
