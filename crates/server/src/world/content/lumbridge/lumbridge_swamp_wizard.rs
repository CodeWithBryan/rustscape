//! `LumbridgeSwampWizard` (content/region/misthalin/lumbridge/dialogue/LumbridgeSwampWizard.java).
//! The wizard of the swamp group by the Lost City entrance: the player asks
//! why they are standing there, the wizard mocks them and the player has the
//! last word. It gives nothing.
//!
//! Checked against fixtures/lumbridge-swamp-wizard (oracle/lumbridge-swamp-wizard);
//! docs/lumbridge-swamp-wizard.md has the scope. The class calls nothing outside the
//! dialogue library.
use crate::world::{
    content::{self, java_plugin as j},
    dialogue::{Arg, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result},
};

/// The one id of getIds.
pub const WIZARD: i32 = 652;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.lumbridge.dialogue.LumbridgeSwampWizard",
    topic: "lumbridge-swamp-wizard",
    live: true,
};

/// `LumbridgeSwampWizard`, the registered prototype (ClassScanner: `LumbridgeSwampWizard()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(LumbridgeSwampWizard)
}

/// `LumbridgeSwampWizard`.
pub struct LumbridgeSwampWizard;
impl<H: content::Host> PluginBody<H> for LumbridgeSwampWizard {
    fn class_name(&self) -> &str {
        "LumbridgeSwampWizard"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        // `new int[] { 652 }`.
        Ok(vec![WIZARD])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, LumbridgeSwampWizard).map(Some)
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
                let l = j::lines(&[
                    "Hahaha you dare talk to a mighty wizard such as",
                    "myself? I bet you can't even cast windstrike yet",
                    "amateur!",
                ]);
                j::npc(host, this, Some(F::HalfGuilty), &l)?;
                this.set_stage(1);
            }
            1 => {
                let l = j::lines(&["...You're an idiot."]);
                j::player(host, this, Some(F::HalfGuilty), &l)?;
                this.set_stage(2);
            }
            // `end(); break;`: the stage stays 2.
            2 => this.end(host)?,
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
