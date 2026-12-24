//! `SailorDialogue` (content/region/fremennik/rellekka/quest/thefremenniktrials/FremennikSailorDialogue.kt). The
//! Fremennik sailor (1385) in Rellekka, a link of Sigmund's trade chain in The Fremennik Trials: his flower from
//! across the sea (3698) for a love ballad (3699) by Olaf.
//!
//! Checked against fixtures/sailor-dialogue (oracle/sailor-dialogue compiles it unchanged under the quest kit's
//! overlay; docs/fremennik-trials.md). `incrementAttribute` is GameAttributes' read and write
//! (`priest_in_peril_option_plugin::Host`). The dialogue reads no quest.
use crate::world::{
    content::{self, ApiContainer, Attr, Container, ItemArg},
    dialogue::{
        self as d, Arg, Error, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result,
    },
};

/// `getIds()`.
pub const SAILOR: i32 = 1385;
/// Olaf's love ballad and the sailor's flower.
pub const BALLAD: i32 = 3699;
pub const FLOWER: i32 = 3698;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.fremennik.rellekka.quest.thefremenniktrials.SailorDialogue",
    topic: "sailor-dialogue",
    live: true,
};

/// `SailorDialogue`, the registered prototype (ClassScanner: `SailorDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(SailorDialogue)
}

/// `SailorDialogue`: no state of its own.
pub struct SailorDialogue;

fn player_of<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(Error::Null)
}
fn npcl<H: content::Host>(host: &mut H, this: &Plugin<H>, x: F, msg: &str) -> Result<()> {
    this.npcl(host, Some(x), Some(&d::text(msg))).map(drop)
}
fn playerl<H: content::Host>(host: &mut H, this: &Plugin<H>, x: F, msg: &str) -> Result<()> {
    this.playerl(host, Some(x), Some(&d::text(msg))).map(drop)
}
/// `player?.getAttribute(key, default)` compared with an Int (another type is unequal, not a failure).
fn attr_int<H: content::Host>(host: &mut H, p: &NodeHandle, key: &str) -> Result<Option<i32>> {
    Ok(match content::Services::attribute(host, p, key)? {
        None => Some(0),
        Some(Attr::Int(n)) => Some(n),
        Some(_) => None,
    })
}
/// `player?.getAttribute(key, false)` as a Boolean (`== true`, or `!!` on a stored Boolean).
fn attr_bool<H: content::Host>(
    host: &mut H,
    p: &NodeHandle,
    key: &str,
    cast: bool,
) -> Result<bool> {
    match content::Services::attribute(host, p, key)? {
        None => Ok(false),
        Some(Attr::Bool(b)) => Ok(b),
        Some(_) if cast => Err(Error::Cast),
        Some(_) => Ok(false),
    }
}

impl<H: content::Host> PluginBody<H> for SailorDialogue {
    fn class_name(&self) -> &str {
        "SailorDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![SAILOR])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, SailorDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, _: &[Arg<H>]) -> Result<bool> {
        let p = player_of(this)?;
        let inv = Container::Inventory;
        if content::Services::container_contains(host, &p, inv, BALLAD, 1)? {
            let l = "You'll be glad to know I have had a love song written just for you by Olaf. So can I have that flower of yours now?";
            playerl(host, this, F::Happy, l)?;
            this.set_stage(15);
        } else if content::Services::container_contains(host, &p, inv, FLOWER, 1)? {
            let l = "So tell me... who is this woman that you are trying to impress anyway?";
            playerl(host, this, F::Asking, l)?;
            this.set_stage(20);
        } else if attr_bool(host, &p, "sigmundreturning", false)? {
            playerl(host, this, F::Asking, "I've got an item to trade.")?;
            this.set_stage(25);
        } else if attr_int(host, &p, "sigmund-steps")? == Some(2) {
            let l = "I don't suppose you have any idea where I could find a love ballad, do you?";
            playerl(host, this, F::Asking, l)?;
            this.set_stage(10);
        } else if attr_bool(host, &p, "sigmund-started", true)? {
            let l = "I don't suppose you have any idea where I could find a unique flower from across the sea, do you?";
            playerl(host, this, F::Asking, l)?;
            this.set_stage(1);
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let stage = this.stage();
        match stage {
            1..=7 => {
                let (x, l) = match stage {
                    1 => (
                        F::Happy,
                        "Ah! Even the outerlanders have heard of my mysterious flower! I found it in a country far far away from here!",
                    ),
                    2 => (F::Asking, "Can I buy it from you?"),
                    3 => (
                        F::Neutral,
                        "I'm afraid not, outerlander. There is a woman in this village whose heart I seek to capture, and I think giving her this strange flower might be my best bet with her.",
                    ),
                    4 => (
                        F::Thinking,
                        "Maybe you could let me have the flower and do something else to impress her?",
                    ),
                    5 => (
                        F::Happy,
                        "Hmm... that is not a totally stupid idea outerlander. I know she is a lover of music, and a romantic ballad might be just the thing with which to woo her.",
                    ),
                    6 => (
                        F::Thinking,
                        "Unfortunately I don't have a musical bone in my entire body, so someone else will have to write it for me.",
                    ),
                    _ => (
                        F::Asking,
                        "So if I can find someone to write you a romantic ballad, you will give me your flower?",
                    ),
                };
                if matches!(stage, 2 | 4 | 7) {
                    playerl(host, this, x, l)?;
                } else {
                    npcl(host, this, x, l)?;
                }
                this.set_stage(stage + 1);
            }
            8 => {
                npcl(
                    host,
                    this,
                    F::Happy,
                    "That sounds like a fair deal to me, outerlander.",
                )?;
                // `player.incrementAttribute("sigmund-steps", 1)`: the GameAttributes object's read and write.
                let p = player_of(this)?;
                let steps = host.pip_game_attribute_int(&p, "sigmund-steps", 0)?;
                host.pip_game_set_attribute_int(&p, "sigmund-steps", steps.wrapping_add(1))?;
                this.set_stage(1000);
            }
            10 => {
                npcl(
                    host,
                    this,
                    F::Neutral,
                    "Well, the only musician I know of in these parts would be that terrible bard Olaf... Ask him.",
                )?;
                this.set_stage(1000);
            }
            15 => {
                npcl(
                    host,
                    this,
                    F::Happy,
                    "Oh. It's by Olaf? Hmm. Well, a deal's a deal. I just hope it's better than the usual rubbish he comes up with, or my chances are worse than ever.",
                )?;
                let p = player_of(this)?;
                content::Services::api_remove_item(
                    host,
                    &p,
                    ItemArg::Id(BALLAD),
                    ApiContainer::Inventory,
                )?;
                content::Services::api_add_item(host, &p, FLOWER, 1, ApiContainer::Inventory)?;
                this.set_stage(1000);
            }
            20 => {
                npcl(
                    host,
                    this,
                    F::Happy,
                    "It's Thora, the longhall barkeep. Please don't tell her though. She's not like the rest of the Fremennik girls, she has a secret desire to see the world.",
                )?;
                this.set_stage(21);
            }
            21 => {
                npcl(
                    host,
                    this,
                    F::Happy,
                    "Being a sailor, I can really relate to that.",
                )?;
                this.set_stage(1000);
            }
            // The stage is not moved on: each Continue shows the line again, as in the original.
            25 => npcl(
                host,
                this,
                F::Happy,
                "Remember, it's not for me unless it's a love ballad.",
            )?,
            1000 => this.end(host)?,
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
