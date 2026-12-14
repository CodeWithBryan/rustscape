//! `ProgressHatDialogue` (content/minigame/mta/ProgressHatDialogue.java).
//! The Pizazz Progress Hat (talked to as 3096): the player's four Pizazz
//! Point totals, and its destroy prompt.
//!
//! Checked against fixtures/progress-hat-dialogue
//! (oracle/progress-hat-dialogue); docs/mta-dialogues.md has the scope. Its
//! calls outside the dialogue library are [`mta_dialogues::Host`]'s and the
//! shared container services. `open` with more than one argument is the
//! destroy option's (`open(3096, hat, true, true)`): `args[0]` is the hat.
//!
//! [`mta_dialogues::Host`]: super::mta_dialogues::Host
use super::mta_dialogues::{npc, player, player_of};
use crate::world::{
    content::{self, Container},
    dialogue::{self as d, Arg, Lines, NodeHandle, Plugin, PluginBody, Result, text},
};
use std::sync::Mutex;

/// An NPC id of getIds.
pub const NPC_3096: i32 = 3096;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.minigame.mta.ProgressHatDialogue",
    topic: "progress-hat-dialogue",
    live: false,
};
/// MageTrainingArenaPlugin's `newInstance` defines it (`ClassScanner.definePlugins`).
pub const DEFINED_BY: &str = "content.minigame.mta.MageTrainingArenaPlugin";

/// `ProgressHatDialogue`, the registered prototype (ClassScanner: `ProgressHatDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(ProgressHatDialogue::<H::Item>::default())
}

/// `ProgressHatDialogue`, with its instance field `progressHat`.
pub struct ProgressHatDialogue<I> {
    hat: Mutex<Option<I>>,
}
impl<I> Default for ProgressHatDialogue<I> {
    fn default() -> Self {
        Self {
            hat: Mutex::new(None),
        }
    }
}

/// `getPoints(index)`: `player.getSavedData().getActivityData().getPizazzPoints(index)`.
fn points<H: content::Host>(host: &mut H, this: &Plugin<H>, index: i32) -> Result<i32> {
    let p = player_of(this)?;
    host.mta_pizazz_points(&p, index)
}

impl<H: content::Host> PluginBody<H> for ProgressHatDialogue<H::Item> {
    fn class_name(&self) -> &str {
        "ProgressHatDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![NPC_3096])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, ProgressHatDialogue::<H::Item>::default()).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        if args.len() > 1 {
            *self.hat.lock().unwrap() = content::java_plugin::item_arg(args, 0)?;
            let l = [
                "How dare you destroy me? You'll lose your Pizazz",
                "Points!",
            ];
            npc(host, this, &l)?;
            this.set_stage(50);
            return Ok(true);
        }
        player(host, this, &["Mr Progress Hat... sir?"])?;
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let next = match this.stage() {
            0 => {
                npc(host, this, &["Can't you see I'm busy?"])?;
                1
            }
            1 => {
                let l = [
                    "But you're just a hat? Can you tell me my Pizazz",
                    "Point totals?",
                ];
                player(host, this, &l)?;
                2
            }
            2 => {
                let telekinetic = points(host, this, 0)?;
                let alchemist = points(host, this, 1)?;
                let second = format!("{telekinetic} Telekinetic, {alchemist} Alchemist,");
                let enchantment = points(host, this, 2)?;
                let graveyard = points(host, this, 3)?;
                let third =
                    format!("{enchantment} Enchantment, and {graveyard} Graveyard Pizazz Points.");
                let l = Lines::new(vec![
                    Some(text("Ok, I suppose it's my job. You have:")),
                    Some(text(&second)),
                    Some(text(&third)),
                ]);
                this.npc_lines(host, &l)?;
                3
            }
            3 => {
                player(host, this, &["Thank you!"])?;
                4
            }
            4 => {
                this.end(host)?;
                return Ok(true);
            }
            50 => {
                content::java_plugin::options(host, this, "Destroy Hat?", &["Yes", "No"])?;
                51
            }
            51 => match button {
                1 => {
                    let hat = self.hat.lock().unwrap().clone();
                    let Some(hat) = hat else {
                        this.end(host)?;
                        return Ok(true);
                    };
                    let p = player_of(this)?;
                    if !host.container_contains_item(&p, Container::Inventory, &hat)? {
                        this.end(host)?;
                        return Ok(true);
                    }
                    let p = player_of(this)?;
                    host.container_remove(&p, Container::Inventory, &hat)?;
                    let interpreter = this.interpreter().ok_or(d::Error::Null)?;
                    let l = content::java_plugin::lines(&[
                        "The hat whispers as you destroy it. You can get another from the",
                        "Entrance Guardian.",
                    ]);
                    interpreter.send_dialogue(host, Some(&l))?;
                    4
                }
                2 => {
                    npc(host, this, &["I think so too!"])?;
                    4
                }
                _ => return Ok(true),
            },
            _ => return Ok(true),
        };
        this.set_stage(next);
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
