//! `LumbridgeShopKeeperDialogue` (content/region/misthalin/lumbridge/dialogue/LumbridgeShopKeeperDialogue.java).
//! The Lumbridge general store's shopkeeper (520) and shop assistant (521):
//! "Can I help you at all?", then three options: the shop, how to use it, or
//! no thanks.
//!
//! Checked against fixtures/lumbridge-shop-keeper-dialogue
//! (oracle/lumbridge-shop-keeper-dialogue); docs/lumbridge-shop-keeper-dialogue.md
//! has the scope. Its one call outside the dialogue library,
//! `npc.openShop(player)`, is the shared `content::Services::open_shop`, so it
//! has no `Host` of its own.
use crate::world::{
    content::{self, java_plugin as j},
    dialogue::{self as d, Arg, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result},
};

/// `getIds()`: the shopkeeper.
pub const SHOPKEEPER: i32 = 520;
/// `getIds()`: the shop assistant.
pub const SHOP_ASSISTANT: i32 = 521;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.lumbridge.dialogue.LumbridgeShopKeeperDialogue",
    topic: "lumbridge-shop-keeper-dialogue",
    live: true,
};

/// `LumbridgeShopKeeperDialogue`, the registered prototype (ClassScanner: `LumbridgeShopKeeperDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(LumbridgeShopKeeperDialogue)
}

/// `LumbridgeShopKeeperDialogue`.
pub struct LumbridgeShopKeeperDialogue;
impl<H: content::Host> PluginBody<H> for LumbridgeShopKeeperDialogue {
    fn class_name(&self) -> &str {
        "LumbridgeShopKeeperDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![SHOPKEEPER, SHOP_ASSISTANT])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, LumbridgeShopKeeperDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        j::npc_arg(this, args)?;
        let l = j::lines(&["Can I help you at all?"]);
        j::npc(host, this, Some(F::Happy), &l)?;
        this.set_stage(0);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        match this.stage() {
            0 => {
                let options = [
                    "Yes, please. What are you selling?",
                    "How should I use your shop?",
                    "No, thanks.",
                ];
                j::options(host, this, "Select an Option", &options)?;
                this.set_stage(1);
            }
            1 => match button {
                1 => {
                    // end(), then npc.openShop(player): the plugin's fields,
                    // read after end(); openShop's answer is not read.
                    this.end(host)?;
                    let npc = this.npc().ok_or(d::Error::Null)?;
                    let player = this.player().ok_or(d::Error::Null)?;
                    host.open_shop(&npc, &player)?;
                }
                2 => {
                    let l = j::lines(&[
                        "I'm glad you ask! You can buy as many of the items",
                        "stocked as you wish. You can also sell most items to the",
                        "shop.",
                    ]);
                    j::npc(host, this, Some(F::Happy), &l)?;
                    this.set_stage(20);
                }
                3 => this.end(host)?,
                _ => {}
            },
            20 => this.end(host)?,
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
