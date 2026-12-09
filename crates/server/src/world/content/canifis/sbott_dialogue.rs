//! `SbottDialogue` (content/region/morytania/canifis/dialogue/SbottDialogue.kt).
//! Sbott (1041), the Canifis tanner: his greeting and prices, the hide
//! check and the offer to tan (which opens the tanning interface through
//! `TanningProduct.open`); without hides the player declines.
//!
//! Checked against fixtures/sbott-dialogue (oracle/sbott-dialogue);
//! docs/tanner-dialogues.md has the scope and the services. The hide check
//! and the trade are global::tanners' (shared with EllisDialogue and
//! TannerDialogue), whose [`Host`] (`TanningProduct.open`) is its one call
//! outside the shared services.
//!
//! [`Host`]: crate::world::content::global::tanners::Host
use crate::world::{
    content::{self, global::tanners, java_plugin::lines},
    dialogue::{Arg, END_DIALOGUE, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result},
};

/// `NPCs.SBOTT_1041`.
pub const SBOTT: i32 = 1041;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.morytania.canifis.dialogue.SbottDialogue",
    topic: "sbott-dialogue",
    live: true,
};

/// `SbottDialogue`, the registered prototype (ClassScanner: `SbottDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(SbottDialogue)
}

/// `SbottDialogue`.
pub struct SbottDialogue;
impl<H: content::Host> PluginBody<H> for SbottDialogue {
    fn class_name(&self) -> &str {
        "SbottDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![SBOTT])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, SbottDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        tanners::npc_arg(this, args)?;
        let l = "Hello stranger. Would you like to me to tan any hides for you?";
        tanners::npcl(host, this, F::Happy, l)?;
        this.set_stage(0);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        match this.stage() {
            0 => {
                let l = [
                    "Soft leather - 1 gp per hide",
                    "Hard leather - 3 gp per hide",
                    "Snakeskins - 20 gp per hide",
                    "Dragon leather - 20 gp per hide.",
                ];
                this.npc_expr(host, Some(F::Happy), &lines(&l))?;
                this.set_stage(1);
            }
            1 => tanners::after_check(host, this, |host, this| {
                let l = "No thanks, I haven't any hides.";
                tanners::playerl(host, this, F::HalfGuilty, l)?;
                this.set_stage(END_DIALOGUE);
                Ok(())
            })?,
            _ => {
                tanners::trade_stage(host, this, button, SBOTT)?;
            }
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
