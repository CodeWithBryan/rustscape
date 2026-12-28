//! `LuthasDialogue` (content/region/karamja/dialogue/LuthasDialogue.java).
//! Luthas (379) runs Karamja's banana plantation: he gives the banana crate
//! task (`globalData.luthasTask`), pays 30 coins once ten bananas are in the
//! crate (KaramjaBananaCrateListener fills it) and, when rum was stashed in
//! the crate, marks it shipped to Wydin's back room (`/save:wydin-rum`,
//! Pirate's Treasure's way off the island).
//!
//! Checked against fixtures/luthas-dialogue (oracle/luthas-dialogue);
//! docs/pirates-treasure.md has the scope. The saved GlobalData fields are
//! this module's [`Host`] (shared with WydinDialogue); the coins dropped when
//! the pack is full are Rune Mysteries' `GroundItemManager.create(new
//! GroundItem(item, location, player))`.
use crate::world::{
    content::{self, Container},
    dialogue::{self as d, Error, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result},
    dialogue_dsl as dsl,
};

/// `getIds()`: Luthas.
pub const LUTHAS: i32 = 379;
/// `COINS`: 30 coins.
pub const COINS: (i32, i32) = (995, 30);

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.karamja.dialogue.LuthasDialogue",
    topic: "luthas-dialogue",
    live: true,
};

/// The GlobalData members the Karamja and Port Sarim dialogues read and
/// write (`player.getSavedData().getGlobalData()`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Global {
    /// `isLuthasTask` / `setLuthasTask` (0 or 1).
    LuthasTask,
    /// `getKaramjaBananas` / `setKaramjaBannanas`.
    KaramjaBananas,
    /// `isWydinEmployee` / `setWydinEmployee` (0 or 1).
    WydinEmployee,
}

/// The calls no shared service answers.
pub trait Host: content::Services {
    /// The getter of `field` (a boolean as 0 or 1).
    fn global_get(&mut self, player: &NodeHandle, field: Global) -> Result<i32>;
    /// The setter of `field`.
    fn global_set(&mut self, player: &NodeHandle, field: Global, value: i32) -> Result<()>;
}

/// `LuthasDialogue`, the registered prototype (ClassScanner: `LuthasDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(LuthasDialogue)
}

fn me<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(Error::Null)
}
/// `interpreter.sendDialogues(npc, expression, lines...)`.
fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, e: F, l: &[&str]) -> Result<()> {
    content::java_plugin::npc(host, this, Some(e), &content::java_plugin::lines(l))
}
/// `interpreter.sendDialogues(player, expression, lines...)`.
fn player<H: content::Host>(host: &mut H, this: &Plugin<H>, e: F, l: &[&str]) -> Result<()> {
    content::java_plugin::player(host, this, Some(e), &content::java_plugin::lines(l))
}

/// `LuthasDialogue`.
pub struct LuthasDialogue;
impl<H: content::Host> PluginBody<H> for LuthasDialogue {
    fn class_name(&self) -> &str {
        "LuthasDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![LUTHAS])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, LuthasDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<bool> {
        content::java_plugin::npc_arg(this, args)?;
        let p = me(this)?;
        if Host::global_get(host, &p, Global::LuthasTask)? != 0 {
            let current = Host::global_get(host, &p, Global::KaramjaBananas)?;
            if current >= 10 {
                player(
                    host,
                    this,
                    F::Friendly,
                    &["I've filled a crate with bananas."],
                )?;
                this.set_stage(905);
                return Ok(true);
            }
            npc(
                host,
                this,
                F::HalfAsking,
                &["Have you completed your task yet?"],
            )?;
            this.set_stage(900);
            return Ok(true);
        }
        let l = ["Hello I'm Luthas, I run the banana plantation here."];
        npc(host, this, F::Happy, &l)?;
        this.set_stage(0);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let to = |stage: i32| this.set_stage(stage);
        match this.stage() {
            0 => {
                let l = [
                    "Could you offer me employment on your plantation?",
                    "That customs officer is annoying isn't he?",
                ];
                content::java_plugin::options(host, this, "Select an Option", &l)?;
                to(1);
            }
            1 => match button {
                1 => {
                    let l = ["Could you offer me employment on your plantation?"];
                    player(host, this, F::Asking, &l)?;
                    to(10);
                }
                2 => {
                    let l = ["That customs officer is annoying isn't she?"];
                    player(host, this, F::Suspicious, &l)?;
                    to(20);
                }
                _ => {}
            },
            10 => {
                let l = [
                    "Yes, I can sort something out. There's a crate ready to",
                    "be loaded onto the ship.",
                ];
                npc(host, this, F::Happy, &l)?;
                to(11);
            }
            11 => {
                let l = [
                    "You wouldn't believe the demand for bananas from",
                    "Wydin's shop over in Port Sarim. I think this is the",
                    "third crate I've shipped him this month..",
                ];
                npc(host, this, F::Neutral, &l)?;
                to(12);
            }
            12 => {
                let l = [
                    "If you could go fill it up with bananas, I'll pay you 30",
                    "gold.",
                ];
                npc(host, this, F::Happy, &l)?;
                to(13);
                Host::global_set(host, &me(this)?, Global::LuthasTask, 1)?;
            }
            13 | 24 => this.end(host)?,
            20 => {
                let l = [
                    "Well I know her pretty well. She doesn't cause me any",
                    "trouble any more",
                ];
                npc(host, this, F::Neutral, &l)?;
                to(21);
            }
            21 => {
                let l = [
                    "She doesn't even search my export crates anymore.",
                    "She knows they only contain bananas.",
                ];
                npc(host, this, F::Neutral, &l)?;
                to(22);
            }
            22 => {
                let l = [
                    "Really? How interesting. Whereabouts do you send",
                    "those to?",
                ];
                player(host, this, F::Suspicious, &l)?;
                to(23);
            }
            23 => {
                let l = [
                    "There is a little shop over in Port Sarim that buys",
                    "them up by the crate. I believe it is run by a man",
                    "called Wydin.",
                ];
                npc(host, this, F::Neutral, &l)?;
                to(24);
            }
            900 => {
                // `amt >= 30`: an empty branch (the stage stays 900).
                if Host::global_get(host, &me(this)?, Global::KaramjaBananas)? < 30 {
                    let l = ["No, the crate isn't full yet."];
                    player(host, this, F::HalfGuilty, &l)?;
                    to(901);
                }
            }
            901 => {
                npc(host, this, F::Neutral, &["Well come back when it is."])?;
                // The original goes on to the customs officer's lines.
                to(21);
            }
            905 => {
                npc(host, this, F::Happy, &["Well done, here's your payment."])?;
                to(906);
            }
            906 => {
                this.end(host)?;
                let p = me(this)?;
                content::lumbridge::tutors::dispatch_message(
                    host,
                    &p,
                    "Luthas hands you 30 coins.",
                )?;
                Host::global_set(host, &p, Global::KaramjaBananas, 0)?;
                Host::global_set(host, &p, Global::LuthasTask, 0)?;
                if dsl::Host::attribute_bool(host, &p, "stashed-rum", false)? {
                    content::Services::remove_attribute_key(host, &p, "stashed-rum")?;
                    content::Services::put_attribute(
                        host,
                        &p,
                        "/save:wydin-rum",
                        content::Attr::Bool(true),
                    )?;
                }
                let coins =
                    content::lumbridge::tutors::Host::constant_item(host, COINS.0, COINS.1)?;
                if !content::Services::container_add(host, &p, Container::Inventory, &coins)? {
                    // `new GroundItem(COINS, player.getLocation(), player)`.
                    let at = dsl::Host::location(host, &p)?.ok_or(Error::Null)?;
                    content::lumbridge::rune_mysteries::Host::ground_create(host, &p, &coins, &at)?;
                }
            }
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
