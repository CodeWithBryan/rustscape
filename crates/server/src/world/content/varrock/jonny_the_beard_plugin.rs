//! `JonnytheBeardPlugin` (content/region/misthalin/varrock/quest/shieldofarrav/JonnytheBeardPlugin.java).
//! Jonny the Beard (645) in the Blue Moon Inn: a beer refused, or, on the
//! Phoenix mission, "not interested in talking". Defined by ShieldofArrav's
//! `newInstance`.
//!
//! Checked against fixtures/jonny-the-beard-plugin
//! (oracle/jonny-the-beard-plugin); docs/shield-of-arrav.md has the scope.
//! Every call is a shared service ([`super::arrav`]).
use super::arrav as a;
use crate::world::{
    content,
    dialogue::{Arg, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result},
};

/// `getIds()`: Jonny the Beard.
pub const JONNY_THE_BEARD: i32 = 645;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.varrock.quest.shieldofarrav.JonnytheBeardPlugin",
    topic: "jonny-the-beard-plugin",
    live: true,
};
/// The scanned class whose `newInstance` registers [`PORT`]'s class.
pub const DEFINED_BY: &str = super::shield_of_arrav::CLASS;

/// `JonnytheBeardPlugin`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(JonnytheBeardPlugin)
}

/// `JonnytheBeardPlugin`.
pub struct JonnytheBeardPlugin;
impl<H: content::Host> PluginBody<H> for JonnytheBeardPlugin {
    fn class_name(&self) -> &str {
        "JonnytheBeardPlugin"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![JONNY_THE_BEARD])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, JonnytheBeardPlugin).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        content::java_plugin::npc_arg(this, args)?;
        let p = a::player_of(this)?;
        if a::is_phoenix_mission(host, &p)? {
            a::dispatch_message(host, &p, "Johnny the beard is not interested in talking.")?;
            this.end(host)?;
            return Ok(true);
        }
        a::npc_x(host, this, F::HalfGuilty, &["Will you buy me a beer?"])?;
        this.set_stage(0);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        match this.stage() {
            0 => {
                a::say_x(host, this, F::HalfGuilty, &["No, I don't think I will."])?;
                this.set_stage(1);
            }
            1 => this.end(host)?,
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
