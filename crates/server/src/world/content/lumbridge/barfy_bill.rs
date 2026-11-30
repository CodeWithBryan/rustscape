//! `BarfyBill` (content/region/misthalin/lumbridge/dialogue/BarfyBill.java).
//! Ex Sea Captain Barfy Bill (3331), by the River Lum near the Lumbridge
//! canoe station: a greeting, two options (who he is, the canoe lesson) and
//! his story, which leads to a second Yes/No offer of the lesson. It gives
//! nothing.
//!
//! Checked against fixtures/barfy-bill (oracle/barfy-bill);
//! docs/barfy-bill.md has the scope. It calls nothing outside the dialogue
//! library, so it has no `Host` of its own.
use crate::world::{
    content::{self, java_plugin as j},
    dialogue::{Arg, NodeHandle, Plugin, PluginBody, Result},
};

/// `BarfyBill.getIds()`: Barfy Bill.
pub const BARFY_BILL: i32 = 3331;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.lumbridge.dialogue.BarfyBill",
    topic: "barfy-bill",
    live: true,
};

/// `BarfyBill`, the registered prototype (ClassScanner: `BarfyBill()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(BarfyBill)
}

/// `npc(String...)`: FRIENDLY (the id is below 8591).
fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, lines: &[&str]) -> Result<()> {
    this.npc_lines(host, &j::lines(lines)).map(drop)
}

/// `player(String...)`: a null expression.
fn player<H: content::Host>(host: &mut H, this: &Plugin<H>, lines: &[&str]) -> Result<()> {
    this.player_lines(host, &j::lines(lines)).map(drop)
}

/// The canoe lesson's first line (stages 2 and 560).
const LESSON: [&str; 2] = [
    "It's really quite simple. Just walk down to that tree on",
    "the water bank and chop it down.",
];

/// `BarfyBill`.
pub struct BarfyBill;
impl<H: content::Host> PluginBody<H> for BarfyBill {
    fn class_name(&self) -> &str {
        "BarfyBill"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![BARFY_BILL])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, BarfyBill).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        j::npc_arg(this, args)?;
        player(host, this, &["Hello there."])?;
        this.set_stage(0);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let next = match this.stage() {
            0 => {
                npc(host, this, &["Oh! Hello there."])?;
                1
            }
            1 => {
                let options = ["Who are you?", "Can you teach me about Canoeing?"];
                j::options(host, this, "Select an Option", &options)?;
                2
            }
            2 => match button {
                1 => {
                    player(host, this, &["Who are you?"])?;
                    1000
                }
                2 => {
                    npc(host, this, &LESSON)?;
                    24
                }
                _ => return Ok(true),
            },
            24 => {
                npc(
                    host,
                    this,
                    &["Then take your axe to it and shape it how you like!"],
                )?;
                26
            }
            26 => {
                let l = [
                    "You look like you know your way around a tree,",
                    "you can make a canoe.",
                ];
                npc(host, this, &l)?;
                27
            }
            27 => {
                this.end(host)?;
                return Ok(true);
            }
            1000 => {
                npc(host, this, &["My name is Ex Sea Captain Barfy Bill."])?;
                1001
            }
            1001 => {
                player(host, this, &["Ex sea captain?"])?;
                1002
            }
            1002 => {
                let l = [
                    "Yeah, I bought a lovely ship and was planning to make",
                    "a fortune running her as a merchant vessel.",
                ];
                npc(host, this, &l)?;
                1003
            }
            1003 => {
                player(host, this, &["Why are you not still sailing?"])?;
                1004
            }
            1004 => {
                let l = [
                    "Chronic sea sickness. My first, and only, voyage was",
                    "spent dry heaving over the rails.",
                ];
                npc(host, this, &l)?;
                1005
            }
            1005 => {
                let l = [
                    "If I had known about the sea sickness I could have",
                    "saved myself a lot of money.",
                ];
                npc(host, this, &l)?;
                1006
            }
            1006 => {
                player(host, this, &["What are you up to now then?"])?;
                1007
            }
            1007 => {
                let l = [
                    "Well my ship had a little fire related problem.",
                    "Fortunately it was well insured.",
                ];
                npc(host, this, &l)?;
                1008
            }
            1008 => {
                let l = [
                    "Anyways, I don't have to work anymore so I've taken to",
                    "canoeing on the river.",
                ];
                npc(host, this, &l)?;
                1009
            }
            1009 => {
                npc(host, this, &["I don't get river sick!"])?;
                69
            }
            69 => {
                npc(host, this, &["Would you like to know how to make a canoe?"])?;
                6000
            }
            6000 => {
                j::options(host, this, "Select an Option", &["Yes", "No"])?;
                504
            }
            504 => match button {
                1 => {
                    player(host, this, &["Could you teach me about canoes?"])?;
                    560
                }
                2 => {
                    this.end(host)?;
                    return Ok(true);
                }
                _ => return Ok(true),
            },
            560 => {
                npc(host, this, &LESSON)?;
                24
            }
            _ => return Ok(true),
        };
        this.set_stage(next);
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
