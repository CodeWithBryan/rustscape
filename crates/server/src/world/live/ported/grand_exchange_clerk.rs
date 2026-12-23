//! The live world's answers to `world::content::varrock::grand_exchange_clerk::Host`
//! (content/region/misthalin/varrock/dialogue/GrandExchangeClerk.java): each
//! Grand Exchange call goes to the live world's Grand Exchange entry points
//! (`Live::ge_open_stock_market`, `ge_open_collection_box`,
//! `ge_open_history_log`, `ge_open_item_sets`, world/live/ge.rs), which
//! refuse by name only in a world where the Grand Exchange did not start; a
//! refusal closes the (already ended) dialogue as every dead end does
//! (docs/live-world.md).
use super::super::{P, host::Live};
use crate::world::{
    content::varrock::grand_exchange_clerk,
    dialogue::{Error, NodeHandle, Result},
};

fn bind(e: impl std::fmt::Debug) -> Error {
    Error::Binding(format!("{e:?}"))
}

impl Live {
    /// A player of this world, or the ClassCastException of a node that is
    /// not one.
    fn clerk_player(&self, player: &NodeHandle) -> Result<P> {
        if self.inner.players.contains_key(&player.node) {
            Ok(P(player.clone()))
        } else {
            Err(Error::Cast)
        }
    }
}

impl grand_exchange_clerk::Host for Live {
    fn stock_market_open_for(&mut self, player: &NodeHandle) -> Result<()> {
        let p = self.clerk_player(player)?;
        self.ge_open_stock_market(&p).map_err(bind)
    }
    fn records_open_collection_box(&mut self, player: &NodeHandle) -> Result<()> {
        let p = self.clerk_player(player)?;
        self.ge_open_collection_box(&p).map_err(bind)
    }
    fn records_open_history_log(&mut self, player: &NodeHandle) -> Result<()> {
        let p = self.clerk_player(player)?;
        self.ge_open_history_log(&p).map_err(bind)
    }
    fn exchange_item_sets_open_for(&mut self, player: &NodeHandle) -> Result<()> {
        let p = self.clerk_player(player)?;
        self.ge_open_item_sets(&p).map_err(bind)
    }
}
