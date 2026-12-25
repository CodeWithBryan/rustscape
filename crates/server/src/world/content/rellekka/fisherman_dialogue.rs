//! `FishermanDialogue` (content/region/fremennik/rellekka/quest/thefremenniktrials/FishermanDialogue.kt). The
//! Rellekka fisherman (1302) on the pier, a link of Sigmund's trade chain in The Fremennik Trials: his unusual fish
//! (3703) for Swensen's map of fishing spots (3704); otherwise a greeting by The Fremennik Trials' completion.
//!
//! Checked against fixtures/fisherman-dialogue (oracle/fisherman-dialogue compiles it unchanged under the quest
//! kit's overlay; docs/fremennik-trials.md). Quest calls are the quest framework's (`rune_mysteries::quest_value`);
//! `incrementAttribute` is GameAttributes' (`priest_in_peril_option_plugin::Host`).
use crate::world::{
    content::{
        self, ApiContainer, Attr, Container, ItemArg,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{
        self as d, Arg, END_DIALOGUE, Error, FacialExpression as F, NodeHandle, Plugin, PluginBody,
        Result,
    },
};

/// `getIds()`.
pub const FISHERMAN: i32 = 1302;
/// Swensen's map of fishing spots and the unusual fish.
pub const MAP: i32 = 3704;
pub const FISH: i32 = 3703;
const TRIALS: &str = "THE_FREMENNIK_TRIALS";

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.fremennik.rellekka.quest.thefremenniktrials.FishermanDialogue",
    topic: "fisherman-dialogue",
    live: true,
};

/// `FishermanDialogue`, the registered prototype (ClassScanner: `FishermanDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(FishermanDialogue)
}

/// `FishermanDialogue`: no state of its own.
pub struct FishermanDialogue;

fn player_of<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(Error::Null)
}
fn npcl<H: content::Host>(host: &mut H, this: &Plugin<H>, x: F, msg: &str) -> Result<()> {
    this.npcl(host, Some(x), Some(&d::text(msg))).map(drop)
}
fn playerl<H: content::Host>(host: &mut H, this: &Plugin<H>, x: F, msg: &str) -> Result<()> {
    this.playerl(host, Some(x), Some(&d::text(msg))).map(drop)
}
/// `player?.getAttribute(key, 0) == n` (another stored type is unequal).
fn attr_is<H: content::Host>(host: &mut H, p: &NodeHandle, key: &str, n: i32) -> Result<bool> {
    Ok(match content::Services::attribute(host, p, key)? {
        None => n == 0,
        Some(Attr::Int(v)) => v == n,
        Some(_) => false,
    })
}
fn attr_true<H: content::Host>(host: &mut H, p: &NodeHandle, key: &str) -> Result<bool> {
    Ok(matches!(
        content::Services::attribute(host, p, key)?,
        Some(Attr::Bool(true))
    ))
}
fn complete<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<bool> {
    Ok(quest_value(host, p, TRIALS, QuestCall::ApiIsComplete)? != 0)
}

impl<H: content::Host> PluginBody<H> for FishermanDialogue {
    fn class_name(&self) -> &str {
        "FishermanDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![FISHERMAN])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, FishermanDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, _: &[Arg<H>]) -> Result<bool> {
        let p = player_of(this)?;
        let inv = Container::Inventory;
        if content::Services::container_contains(host, &p, inv, MAP, 1)? {
            playerl(host, this, F::Happy, "Here. I got you your map.")?;
            this.set_stage(15);
        } else if content::Services::container_contains(host, &p, inv, FISH, 1)? {
            let l = "I don't see what's so special about this so called exotic fish.";
            playerl(host, this, F::Asking, l)?;
            this.set_stage(16);
        } else if attr_true(host, &p, "sigmundreturning")? {
            playerl(host, this, F::Asking, "Is this trade item for you?")?;
            this.set_stage(17);
        } else if attr_is(host, &p, "sigmund-steps", 8)? {
            let l = "I don't suppose you have any idea where I could find a map of deep sea fishing spots do you?";
            playerl(host, this, F::Asking, l)?;
            this.set_stage(10);
        } else if attr_is(host, &p, "sigmund-steps", 7)? {
            let l = "I don't suppose you have any idea where I could find an exotic and extremely odd fish, do you?";
            playerl(host, this, F::Asking, l)?;
            this.set_stage(1);
        } else if complete(host, &p)? {
            this.player_expr(
                host,
                Some(F::Friendly),
                &content::java_plugin::lines(&["Hello there."]),
            )?;
            this.set_stage(100);
        } else if !complete(host, &p)? {
            this.player_expr(
                host,
                Some(F::Friendly),
                &content::java_plugin::lines(&["Hello there."]),
            )?;
            this.set_stage(200);
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let stage = this.stage();
        match stage {
            1..=6 => {
                let (x, l) = match stage {
                    1 => (
                        F::Amazed,
                        "Ah, so even outerlanders have heard of my amazing catch the other day!",
                    ),
                    2 => (
                        F::Thinking,
                        "You have it? Can I trade you something for it?",
                    ),
                    3 => (
                        F::Happy,
                        "As exotic looking as it is, it is bad eating. I will happily trade it if you can find me the secret map of the best fishing spots that the navigator has hidden away.",
                    ),
                    4 => (F::Amazed, "Is that all?"),
                    5 => (
                        F::Happy,
                        "Indeed it is, outerlander. The only reason I sit out here in the cold all day long is so I don't have to pay his outrageous prices.",
                    ),
                    _ => (
                        F::Happy,
                        "By getting me his copy of that map, I will finally be self sufficient. I might even make a profit!",
                    ),
                };
                if matches!(stage, 2 | 4) {
                    playerl(host, this, x, l)?;
                } else {
                    npcl(host, this, x, l)?;
                }
                this.set_stage(stage + 1);
            }
            7 => {
                playerl(host, this, F::Thinking, "I'll see what I can do.")?;
                // `player?.incrementAttribute("sigmund-steps", 1)`: the GameAttributes object's read and write.
                let p = player_of(this)?;
                let steps = host.pip_game_attribute_int(&p, "sigmund-steps", 0)?;
                host.pip_game_set_attribute_int(&p, "sigmund-steps", steps.wrapping_add(1))?;
                this.set_stage(1000);
            }
            10 => {
                npcl(
                    host,
                    this,
                    F::Annoyed,
                    "You should pay attention when I speak! I already told you, that rip off navigator has it, and I want it!",
                )?;
                this.set_stage(1000);
            }
            15 => {
                npcl(
                    host,
                    this,
                    F::Happy,
                    "Great work outerlander! With this, I can finally catch enough fish to make an honest living from it! Here, have the stupid fish.",
                )?;
                let p = player_of(this)?;
                content::Services::api_remove_item(
                    host,
                    &p,
                    ItemArg::Id(MAP),
                    ApiContainer::Inventory,
                )?;
                content::Services::api_add_item(host, &p, FISH, 1, ApiContainer::Inventory)?;
                this.set_stage(1000);
            }
            16 => {
                npcl(
                    host,
                    this,
                    F::Annoyed,
                    "Me neither, outerlander. That is why I gave it to you.",
                )?;
                this.set_stage(1000);
            }
            17 => {
                npcl(host, this, F::Annoyed, "I don't think so.")?;
                this.set_stage(1000);
            }
            100 => {
                let p = player_of(this)?;
                let form = if d::Host::is_male(host, &p)? {
                    "brother "
                } else {
                    "sister "
                };
                let name = match content::Services::attribute(host, &p, "fremennikname")? {
                    None => "fremmyname".to_string(),
                    Some(Attr::Text(t)) => t,
                    Some(_) => return Err(Error::Cast),
                };
                let l = format!(
                    "Welcome back, {form}{name}. It has been too long since last we spoke! The fish are really biting today!"
                );
                npcl(host, this, F::Friendly, &l)?;
                this.set_stage(END_DIALOGUE);
            }
            200 => {
                npcl(
                    host,
                    this,
                    F::Annoyed,
                    "Don't talk to me outerlander. Anything you have to say to me, you can say to the Chieftain. Goodbye.",
                )?;
                this.set_stage(END_DIALOGUE);
            }
            1000 => this.end(host)?,
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
