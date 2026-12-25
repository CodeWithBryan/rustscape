//! The live world's answer to `world::content::rellekka::peer_the_seer_dialogue::Host`
//! (content/region/fremennik/rellekka/quest/thefremenniktrials/PeerTheSeerDialogue.kt).
use super::super::host::Live;
use crate::world::{
    content::{Container, rellekka::peer_the_seer_dialogue},
    content_api::{self as api, Holder},
    dialogue::{NodeHandle, Result},
};

fn holder(c: Container) -> Holder {
    match c {
        Container::Inventory => Holder::Inventory,
        Container::Equipment => Holder::Equipment,
        Container::Bank => Holder::Bank,
        Container::BankPrimary => Holder::BankPrimary,
        Container::BankSecondary => Holder::BankSecondary,
    }
}

impl peer_the_seer_dialogue::Host for Live {
    /// The world's `Math.random()` generator.
    fn peer_math_random(&mut self) -> Result<f64> {
        Ok(self.inner.generators.math_random())
    }
    /// `Container.isEmpty()`: no slot holds an item.
    fn peer_container_is_empty(&mut self, p: &NodeHandle, c: Container) -> Result<bool> {
        self.content_container(p, c, |c, _, _| Ok(c.count() == 0))
    }
    /// `Container.itemCount()`: the slots that hold an item.
    fn peer_item_count(&mut self, p: &NodeHandle, c: Container) -> Result<i32> {
        self.content_container(p, c, |c, _, _| Ok(c.count()))
    }
    /// ContentAPI `dumpContainer` over the live binding.
    fn peer_dump_container(&mut self, p: &NodeHandle, c: Container) -> Result<i32> {
        self.content_api_call(p, |h, node| {
            let container = api::Host::container(h, node, holder(c));
            api::items::dump_container(h, node, &container)
        })
    }
    /// `player.bank.openDepositBox()`: ContentAPI's `openDepositBox(player)`, which also refuses an ultimate
    /// ironman; the original's call is reached only after `hasIronmanRestriction(player, ULTIMATE)` is false
    /// (stage 151), so the two agree.
    fn peer_open_deposit_box(&mut self, p: &NodeHandle) -> Result<()> {
        self.content_api_call(p, |h, node| api::services::open_deposit_box(h, node))
    }
    /// ContentAPI `hasIronmanRestriction(player, IronmanMode.ULTIMATE)`, over the player's IronmanManager
    /// (the bankers' check, `Live::has_ironman_restriction`).
    fn peer_ultimate_ironman(&mut self, p: &NodeHandle) -> Result<bool> {
        let player = self.talk_player(p)?;
        self.has_ironman_restriction(&player, crate::player::ironman::Mode::Ultimate)
            .map_err(|e| crate::world::dialogue::Error::Binding(format!("{e:?}")))
    }
}
