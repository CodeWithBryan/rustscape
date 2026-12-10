//! `CapeMerchantDialogue` (content/region/wilderness/dialogue/CapeMerchantDialogue.java).
//! The ten team cape merchants (1778-1787): their capes explained in two
//! pages, or the shop (`npc.openShop(player)`).
//!
//! Checked against fixtures/cape-merchant-dialogue
//! (oracle/cape-merchant-dialogue); docs/cape-merchant-dialogue.md has the
//! scope. Its one outside call, `npc.openShop`, is the shared
//! `content::Services::open_shop`.
use crate::world::{
    content::{
        self,
        java_plugin::{lines, npc_arg},
    },
    dialogue::{self as d, Arg, NodeHandle, Plugin, PluginBody, Result},
};

/// An NPC id of getIds.
pub const NPC_1778: i32 = 1778;
/// An NPC id of getIds.
pub const NPC_1779: i32 = 1779;
/// An NPC id of getIds.
pub const NPC_1780: i32 = 1780;
/// An NPC id of getIds.
pub const NPC_1781: i32 = 1781;
/// An NPC id of getIds.
pub const NPC_1782: i32 = 1782;
/// An NPC id of getIds.
pub const NPC_1783: i32 = 1783;
/// An NPC id of getIds.
pub const NPC_1784: i32 = 1784;
/// An NPC id of getIds.
pub const NPC_1785: i32 = 1785;
/// An NPC id of getIds.
pub const NPC_1786: i32 = 1786;
/// An NPC id of getIds.
pub const NPC_1787: i32 = 1787;

// `npc.openShop(player)` is already a shared service: `content::Services::open_shop`.

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.wilderness.dialogue.CapeMerchantDialogue",
    topic: "cape-merchant-dialogue",
    live: true,
};

/// `CapeMerchantDialogue`, the registered prototype (ClassScanner: `CapeMerchantDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(CapeMerchantDialogue)
}

/// `CapeMerchantDialogue`.
pub struct CapeMerchantDialogue;
impl<H: content::Host> PluginBody<H> for CapeMerchantDialogue {
    fn class_name(&self) -> &str {
        "CapeMerchantDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![
            NPC_1778, NPC_1779, NPC_1780, NPC_1781, NPC_1782, NPC_1783, NPC_1784, NPC_1785,
            NPC_1786, NPC_1787,
        ])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, CapeMerchantDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        npc_arg(this, args)?;
        let l = [
            "Hello there, are you interested in buying one of my",
            "special capes?",
        ];
        this.npc_lines(host, &lines(&l))?;
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        match this.stage() {
            0 => {
                let o = [
                    "What's so special about your capes?",
                    "Yes please!",
                    "No thanks.",
                ];
                this.options(host, &lines(&o))?;
                this.increment();
            }
            1 => {
                let (line, next) = match button {
                    1 => ("What's so special about your capes?", 10),
                    2 => ("Yes please!", 20),
                    3 => ("No thanks.", 30),
                    _ => return Ok(true),
                };
                this.player_lines(host, &lines(&[line]))?;
                this.set_stage(next);
            }
            10 => {
                let l = [
                    "Ahh well they make it less likely that you'll accidently",
                    "attack anyone wearing the same cape as you and easier",
                    "to attack everyone else. They also make it easier to",
                    "distinguish people who're wearing the same cape as you",
                ];
                this.npc_lines(host, &lines(&l))?;
                this.increment();
            }
            11 => {
                let l = [
                    "from everyone else. They're very useful when out in",
                    "the wilderness with friends or anyone else you don't",
                    "want to harm.",
                ];
                this.npc_lines(host, &lines(&l))?;
                this.increment();
            }
            12 | 30 => this.end(host)?,
            20 => {
                // `end(); npc.openShop(player);`
                this.end(host)?;
                let npc = this.npc().ok_or(d::Error::Null)?;
                let player = this.player().ok_or(d::Error::Null)?;
                host.open_shop(&npc, &player)?;
            }
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
