//! `LumbridgeSwampMonk` (content/region/misthalin/lumbridge/dialogue/LumbridgeSwampMonk.java).
//! The monk of the swamp group by the Lost City entrance: the player asks
//! why they are standing there and the monk tells them to get lost. It
//! gives nothing.
//!
//! Checked against fixtures/lumbridge-swamp-monk (oracle/lumbridge-swamp-monk);
//! docs/lumbridge-swamp-monk.md has the scope. The class calls nothing outside the
//! dialogue library.
use crate::world::{
    content::{self, java_plugin as j},
    dialogue::{Arg, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result},
};

/// The one id of getIds.
pub const MONK: i32 = 651;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.lumbridge.dialogue.LumbridgeSwampMonk",
    topic: "lumbridge-swamp-monk",
    live: true,
};

/// `LumbridgeSwampMonk`, the registered prototype (ClassScanner: `LumbridgeSwampMonk()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(LumbridgeSwampMonk)
}

/// `LumbridgeSwampMonk`.
pub struct LumbridgeSwampMonk;
impl<H: content::Host> PluginBody<H> for LumbridgeSwampMonk {
    fn class_name(&self) -> &str {
        "LumbridgeSwampMonk"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        // `new int[] { 651 }`.
        Ok(vec![MONK])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, LumbridgeSwampMonk).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        j::npc_arg(this, args)?;
        let l = j::lines(&["Why are all of you standing around here?"]);
        j::player(host, this, Some(F::HalfGuilty), &l)?;
        this.set_stage(0);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        // The button is never read.
        match this.stage() {
            0 => {
                let l = j::lines(&["None of your business. Get lost."]);
                j::npc(host, this, Some(F::HalfGuilty), &l)?;
                this.set_stage(1);
            }
            // `end(); break;`: the stage stays 1.
            1 => this.end(host)?,
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
