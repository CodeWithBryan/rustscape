//! `SkulgrimenDialogue` (content/region/fremennik/rellekka/quest/thefremenniktrials/SkulgrimenDialogue.kt).
//! Skulgrimen (1303), Rellekka's armour shop, a link of Sigmund's trade chain in The Fremennik Trials: his custom
//! bowstring (3702) for the fisherman's unusual fish (3703); after the quest, his shop.
//!
//! Checked against fixtures/skulgrimen-dialogue (oracle/skulgrimen-dialogue compiles it unchanged under the quest
//! kit's overlay; docs/fremennik-trials.md). Quest calls are the quest framework's (`rune_mysteries::quest_value`);
//! `incrementAttribute` is GameAttributes' (`priest_in_peril_option_plugin::Host`); the shop is
//! `content::Services::open_shop`.
use crate::world::{
    content::{
        self, ApiContainer, Attr, Container, ItemArg,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{
        self as d, Arg, Error, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result,
    },
};

/// `getIds()`.
pub const SKULGRIMEN: i32 = 1303;
/// The unusual fish and the custom bowstring.
pub const FISH: i32 = 3703;
pub const BOWSTRING: i32 = 3702;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.fremennik.rellekka.quest.thefremenniktrials.SkulgrimenDialogue",
    topic: "skulgrimen-dialogue",
    live: true,
};

/// `SkulgrimenDialogue`, the registered prototype (ClassScanner: `SkulgrimenDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(SkulgrimenDialogue)
}

/// `SkulgrimenDialogue`: no state of its own.
pub struct SkulgrimenDialogue;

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

impl<H: content::Host> PluginBody<H> for SkulgrimenDialogue {
    fn class_name(&self) -> &str {
        "SkulgrimenDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![SKULGRIMEN])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, SkulgrimenDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        // `npc = args[0] as NPC`.
        content::java_plugin::npc_arg(this, args)?;
        let p = player_of(this)?;
        let inv = Container::Inventory;
        if content::Services::container_contains(host, &p, inv, FISH, 1)? {
            let l = "Hi there. I got your fish, so can I have that bowstring for Sigli now?";
            playerl(host, this, F::Happy, l)?;
            this.set_stage(20);
        } else if content::Services::container_contains(host, &p, inv, BOWSTRING, 1)? {
            let l = "So about this bowstring... was it hard to make or something?";
            playerl(host, this, F::Asking, l)?;
            this.set_stage(25);
        } else if attr_true(host, &p, "sigmundreturning")? {
            playerl(host, this, F::Asking, "Is this trade item for you?")?;
            this.set_stage(26);
        } else if attr_is(host, &p, "sigmund-steps", 7)? {
            let l = "I don't suppose you have any idea where I could find an exotic and extremely odd fish, do you?";
            playerl(host, this, F::Asking, l)?;
            this.set_stage(15);
        } else if attr_is(host, &p, "sigmund-steps", 6)? {
            let l = "I don't suppose you have any idea where I could find a finely balanced custom bowstring, do you?";
            playerl(host, this, F::Asking, l)?;
            this.set_stage(1);
        } else if quest_value(
            host,
            &p,
            "THE_FREMENNIK_TRIALS",
            QuestCall::RepositoryIsComplete,
        )? != 0
        {
            let name = match content::Services::attribute(host, &p, "fremennikname")? {
                None => "ringo".to_string(),
                Some(Attr::Text(t)) => t,
                Some(_) => return Err(Error::Cast),
            };
            let l = format!("Hello again, {name}. Come to see what's for sale?");
            npcl(host, this, F::Happy, &l)?;
            this.set_stage(1001);
        } else {
            playerl(host, this, F::Happy, "Hello!")?;
            this.set_stage(100);
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let stage = this.stage();
        match stage {
            1..=10 => {
                let (x, l) = match stage {
                    1 => (
                        F::Thinking,
                        "Aye, I have a few in stock. What would an outerlander be wanting with equipment like that?",
                    ),
                    2 => (
                        F::Happy,
                        "It's for Sigli. It needs to be weighted precisely to suit his hunting bow.",
                    ),
                    3 => (
                        F::Happy,
                        "For Sigli eh? Well, I made his bow in the first place, so I'll be able to select the right string for you... just one small problem.",
                    ),
                    4 => (F::Thinking, "What's that?"),
                    5 => (
                        F::Thinking,
                        "This string you'll be wanting... Very special it is. Take a lot of time to recreate. Not sure you have the cash for it.",
                    ),
                    6 => (F::Thinking, "Then maybe you'll accept something else...?"),
                    7 => (
                        F::Happy,
                        "Heh. Good thinking outerlander. Well, it's true, there is more to life than just making money. Making weapons is good money, but it's not why I do it. I'll tell you what.",
                    ),
                    8 => (
                        F::Happy,
                        "I heard a rumour that one of the fishermen down by the docks caught some weird looking fish as they were fishing the other day. From what I hear this fish is unique.",
                    ),
                    9 => (
                        F::Happy,
                        "From what I hear this fish is unique. Nobody's ever seen its like before. This intrigues me. I'd like to have it for myself.",
                    ),
                    _ => (
                        F::Happy,
                        "Make a good trophy. You get me that fish, I give you the bowstring. What do you say? We got a deal?",
                    ),
                };
                if matches!(stage, 2 | 4 | 6) {
                    playerl(host, this, x, l)?;
                } else {
                    npcl(host, this, x, l)?;
                }
                this.set_stage(stage + 1);
            }
            11 => {
                playerl(host, this, F::Happy, "Sounds good to me.")?;
                // `player?.incrementAttribute("sigmund-steps", 1)`: the GameAttributes object's read and write.
                let p = player_of(this)?;
                let steps = host.pip_game_attribute_int(&p, "sigmund-steps", 0)?;
                host.pip_game_set_attribute_int(&p, "sigmund-steps", steps.wrapping_add(1))?;
                this.set_stage(1000);
            }
            15 => {
                npcl(
                    host,
                    this,
                    F::ExtremelyShocked,
                    "What? There's another one?",
                )?;
                this.set_stage(16);
            }
            16 => {
                playerl(
                    host,
                    this,
                    F::Annoyed,
                    "Er... no, it's the one for you that I'm looking for...",
                )?;
                this.set_stage(17);
            }
            17 => {
                npcl(
                    host,
                    this,
                    F::Annoyed,
                    "Ah. I see. I already told you. Some guy down by the docks was bragging. Best ask there, I reckon.",
                )?;
                this.set_stage(1000);
            }
            20 => {
                npcl(
                    host,
                    this,
                    F::Happy,
                    "Ohh... That's a nice fish. Very pleased. Here. Take the bowstring. You fulfilled agreement. Only fair I do same. Good work outerlander.",
                )?;
                // `removeItem(...) && addItem(...)`: the stage moves on only when both succeed.
                let p = player_of(this)?;
                if content::Services::api_remove_item(
                    host,
                    &p,
                    ItemArg::Id(FISH),
                    ApiContainer::Inventory,
                )? && content::Services::api_add_item(
                    host,
                    &p,
                    BOWSTRING,
                    1,
                    ApiContainer::Inventory,
                )? {
                    this.set_stage(21);
                }
            }
            21 => {
                playerl(host, this, F::Happy, "Thanks!")?;
                this.set_stage(1000);
            }
            25 => {
                npcl(
                    host,
                    this,
                    F::Happy,
                    "Not hard. Just a trick to it. Takes skill to learn, but when learnt, easy. Sigli will be happy. Finest bowstring on continent. Will suit his needs perfectly.",
                )?;
                this.set_stage(1000);
            }
            26 => {
                npcl(host, this, F::Annoyed, "Not for me, I'm afraid.")?;
                this.set_stage(1000);
            }
            100 => {
                npcl(
                    host,
                    this,
                    F::Happy,
                    "Sorry. I can't sell weapons to outerlanders. Wouldn't be right. Against our beliefs.",
                )?;
                this.set_stage(1000);
            }
            1000 => this.end(host)?,
            1001 => {
                this.end(host)?;
                let npc = this.npc().ok_or(Error::Null)?;
                let p = player_of(this)?;
                host.open_shop(&npc, &p)?;
            }
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
