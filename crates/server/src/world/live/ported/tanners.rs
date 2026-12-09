//! The live world's answer to `world::content::global::tanners::Host` (the
//! tanners' dialogues: EllisDialogue, TannerDialogue, SbottDialogue):
//! `TanningProduct.open(player, npc)` is the same body the tanners' "trade"
//! runs through the shops (`shops::Host::tanning`, live/shopping.rs: the
//! tanning interface 324 opened on the player's interface manager, the npc
//! unread, as world::crafting_tanning::open).
use super::super::{host::Live, shopping::ShopHost};
use crate::world::{
    content::global::tanners,
    dialogue::{NodeHandle, Result},
    shops::Host as _,
};

impl tanners::Host for Live {
    fn tanning_product_open(&mut self, player: &NodeHandle, npc: i32) -> Result<()> {
        let mut host = ShopHost::new(&mut self.inner);
        host.tanning(player, npc).map_err(|e| {
            crate::world::dialogue::Error::Binding(format!("TanningProduct.open: {e:?}"))
        })
    }
}
