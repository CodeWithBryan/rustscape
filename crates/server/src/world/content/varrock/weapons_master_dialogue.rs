//! `WeaponsMasterDialogue` (content/region/misthalin/varrock/quest/shieldofarrav/WeaponsMasterDialogue.java).
//! The Phoenix Gang's weapons master (643): a Phoenix is let look around,
//! anyone else (or a thief caught at the crossbows, ShieldArravPlugin's
//! `open(643, master, true)`) is attacked. Defined by ShieldofArrav's
//! `newInstance`.
//!
//! Checked against fixtures/weapons-master-dialogue
//! (oracle/weapons-master-dialogue, with ShieldArravPlugin and
//! CertificatePlugin: [`super::shield_arrav_plugin`]); docs/shield-of-arrav.md
//! has the scope. The attack is the Black Knights' Fortress guards'
//! `fg_npc_attack`.
use super::arrav as a;
use crate::world::{
    content::{self, falador::fortress_guard_dialogue::Host as Guards},
    dialogue::{Arg, Error, NodeHandle, Plugin, PluginBody, Result},
};

/// `getIds()`: the weapons master.
pub const WEAPONS_MASTER: i32 = 643;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.varrock.quest.shieldofarrav.WeaponsMasterDialogue",
    topic: "weapons-master-dialogue",
    live: true,
};
/// The scanned class whose `newInstance` registers [`PORT`]'s class.
pub const DEFINED_BY: &str = super::shield_of_arrav::CLASS;

/// `WeaponsMasterDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(WeaponsMasterDialogue)
}

/// `npc.getProperties().getCombatPulse().attack(player)` after `end()`.
fn attack<H: content::Host>(host: &mut H, this: &Plugin<H>) -> Result<()> {
    this.end(host)?;
    let npc = this.npc().ok_or(Error::Null)?;
    let p: NodeHandle = a::player_of(this)?;
    Guards::fg_npc_attack(host, &npc, &p)
}

/// `WeaponsMasterDialogue`.
pub struct WeaponsMasterDialogue;
impl<H: content::Host> PluginBody<H> for WeaponsMasterDialogue {
    fn class_name(&self) -> &str {
        "WeaponsMasterDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![WEAPONS_MASTER])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, WeaponsMasterDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        content::java_plugin::npc_arg(this, args)?;
        let p = a::player_of(this)?;
        a::stage(host, &p)?;
        if args.len() > 1 {
            a::npc(host, this, &["Stop! Thief!"])?;
            this.set_stage(600);
            return Ok(true);
        }
        a::say(host, this, &["Hello."])?;
        this.set_stage(0);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let p = a::player_of(this)?;
        a::stage(host, &p)?;
        match this.stage() {
            600 | 50 => attack(host, this)?,
            0 => {
                if a::is_phoenix(host, &p)? {
                    a::npc(host, this, &["Hello fellow Phoenix! What are you after?"])?;
                    this.set_stage(1);
                } else {
                    let l = [
                        "Hey! Who are you? I'm gonna teach you not to stick",
                        "your nose where it don't belong!",
                    ];
                    a::npc(host, this, &l)?;
                    this.set_stage(50);
                }
            }
            1 => {
                a::options(
                    host,
                    this,
                    &["I'm after a weapon or two.", "I'm looking for treasure."],
                )?;
                this.set_stage(2);
            }
            2 => match button {
                1 => {
                    a::say(host, this, &["I'm after a weapon or two."])?;
                    this.set_stage(10);
                }
                2 => {
                    a::say(host, this, &["I'm looking for treasure."])?;
                    this.set_stage(20);
                }
                _ => {}
            },
            10 => {
                a::npc(host, this, &["No problem. Feel free to look around."])?;
                this.set_stage(11);
            }
            11 | 21 => this.end(host)?,
            20 => {
                let l = [
                    "Aren't we all? We've not got any up here. Go mug",
                    "someone somewhere if you want some treasure.",
                ];
                a::npc(host, this, &l)?;
                this.set_stage(21);
            }
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
