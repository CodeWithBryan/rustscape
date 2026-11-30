//! `LumbridgeSwampArcher` (content/region/misthalin/lumbridge/dialogue/LumbridgeSwampArcher.java).
//! The archer of the swamp group by the Lost City entrance: the player asks
//! why they are standing there, the archer objects to "guys", the player
//! apologises and asks again, and the archer says it is none of their
//! business. It gives nothing.
//!
//! Checked against fixtures/lumbridge-swamp-archer (oracle/lumbridge-swamp-archer);
//! docs/lumbridge-swamp-archer.md has the scope. The class calls nothing outside the
//! dialogue library.
use crate::world::{
    content::{self, java_plugin as j},
    dialogue::{Arg, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result},
};

/// The one id of getIds.
pub const ARCHER: i32 = 649;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.lumbridge.dialogue.LumbridgeSwampArcher",
    topic: "lumbridge-swamp-archer",
    live: true,
};

/// `LumbridgeSwampArcher`, the registered prototype (ClassScanner: `LumbridgeSwampArcher()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(LumbridgeSwampArcher)
}

/// `LumbridgeSwampArcher`.
pub struct LumbridgeSwampArcher;
impl<H: content::Host> PluginBody<H> for LumbridgeSwampArcher {
    fn class_name(&self) -> &str {
        "LumbridgeSwampArcher"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        // `new int[] { 649 }`.
        Ok(vec![ARCHER])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, LumbridgeSwampArcher).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        j::npc_arg(this, args)?;
        let l = j::lines(&["Why are you guys hanging around here?"]);
        j::player(host, this, Some(F::HalfGuilty), &l)?;
        this.set_stage(0);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        // The button is never read.
        match this.stage() {
            0 => {
                let l = j::lines(&["(ahem)...'Guys'?"]);
                j::npc(host, this, Some(F::HalfGuilty), &l)?;
                this.set_stage(1);
            }
            1 => {
                let l = j::lines(&[
                    "Uh... yeah, sorry about that. Why are you all standing",
                    "around out here?",
                ]);
                j::player(host, this, Some(F::HalfGuilty), &l)?;
                this.set_stage(2);
            }
            2 => {
                let l = j::lines(&["Well, that's really none of your business."]);
                j::npc(host, this, Some(F::HalfGuilty), &l)?;
                this.set_stage(3);
            }
            // `end(); break;`: the stage stays 3.
            3 => this.end(host)?,
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
