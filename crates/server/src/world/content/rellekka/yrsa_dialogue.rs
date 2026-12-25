//! `YrsaDialogue` (content/region/fremennik/rellekka/quest/thefremenniktrials/YrsaDialogue.kt). Yrsa (1301), the
//! Rellekka clothes shop, a link of Sigmund's trade chain in The Fremennik Trials: her sturdy boots (3700) for
//! Brundt's fiscal statement (3708); after the quest, her shop.
//!
//! Checked against fixtures/yrsa-dialogue (oracle/yrsa-dialogue compiles it unchanged under the quest kit's overlay;
//! docs/fremennik-trials.md). Quest calls are the quest framework's (`rune_mysteries::quest_value`);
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
pub const YRSA: i32 = 1301;
/// Brundt's fiscal statement and the sturdy boots.
pub const STATEMENT: i32 = 3708;
pub const BOOTS: i32 = 3700;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.fremennik.rellekka.quest.thefremenniktrials.YrsaDialogue",
    topic: "yrsa-dialogue",
    live: true,
};

/// `YrsaDialogue`, the registered prototype (ClassScanner: `YrsaDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(YrsaDialogue)
}

/// `YrsaDialogue`: no state of its own.
pub struct YrsaDialogue;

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

impl<H: content::Host> PluginBody<H> for YrsaDialogue {
    fn class_name(&self) -> &str {
        "YrsaDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![YRSA])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, YrsaDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        // `npc = args[0] as NPC`.
        content::java_plugin::npc_arg(this, args)?;
        let p = player_of(this)?;
        let inv = Container::Inventory;
        if content::Services::container_contains(host, &p, inv, STATEMENT, 1)? {
            let l = "Hello. Can I have those boots now? Here is a written statement from Brundt outlining future tax burdens upon Fremennik merchants and shopkeepers for the year.";
            playerl(host, this, F::Happy, l)?;
            this.set_stage(15);
        } else if content::Services::container_contains(host, &p, inv, BOOTS, 1)? {
            let l = "Hey, these shoes look pretty comfy. Think you could make me a pair like them?";
            playerl(host, this, F::Asking, l)?;
            this.set_stage(20);
        } else if attr_true(host, &p, "sigmundreturning")? {
            let l = "I have this trade item but I can't remember who it's for.";
            playerl(host, this, F::Asking, l)?;
            this.set_stage(25);
        } else if attr_is(host, &p, "sigmund-steps", 4)? {
            let l = "I don't suppose you have any idea where I could find a guarantee of a reduction on sales taxes, do you?";
            playerl(host, this, F::Asking, l)?;
            this.set_stage(10);
        } else if attr_is(host, &p, "sigmund-steps", 3)? {
            let l = "I don't suppose you have any idea where I could find some custom sturdy boots, do you?";
            playerl(host, this, F::Asking, l)?;
            this.set_stage(1);
        } else if quest_value(
            host,
            &p,
            "THE_FREMENNIK_TRIALS",
            QuestCall::RepositoryIsComplete,
        )? != 0
        {
            let l = "Welcome to my clothes shop. I can change your shoes, or I've got a fine selection of clothes for sale.";
            npcl(host, this, F::Happy, l)?;
            this.set_stage(30);
        } else {
            playerl(host, this, F::Happy, "Hello!")?;
            this.set_stage(35);
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let stage = this.stage();
        match stage {
            1..=5 => {
                let (x, l) = match stage {
                    1 => (
                        F::Thinking,
                        "Well, I don't usually have many shoes in stock here in my little clothes shop... I will be able to make you up a pair if you are really desperate though?",
                    ),
                    2 => (F::Neutral, "They're not for me... I need them for Olaf."),
                    3 => (
                        F::Angry,
                        "Oh, that foolish bard... Why didn't he just ask me to make him some? It is his stupid pride, I believe! I will tell you what I will do outlander.",
                    ),
                    4 => (
                        F::Asking,
                        "I know that you must have the ear of the chieftain for him to consider you as worthy of becoming a Fremennik by trial.",
                    ),
                    _ => (
                        F::Happy,
                        "I will make you a pair of sturdy boots for Olaf if you will persuade him to reduce the sales tax placed upon all Fremennik shopkeepers. It does nothing but hurt my business now.",
                    ),
                };
                if stage == 2 {
                    playerl(host, this, x, l)?;
                } else {
                    npcl(host, this, x, l)?;
                }
                this.set_stage(stage + 1);
            }
            6 => {
                playerl(host, this, F::Neutral, "Okay, I will see what I can do")?;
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
                    F::Neutral,
                    "Yes I do outerlander. Only the Chieftain may permit such a thing. Talk to him.",
                )?;
                this.set_stage(1000);
            }
            15 => {
                npcl(
                    host,
                    this,
                    F::Happy,
                    "Certainly! Let me have a look at what he has written here, just give me a moment...",
                )?;
                // `removeItem(...) && addItem(...)`: the stage moves on only when both succeed.
                let p = player_of(this)?;
                if content::Services::api_remove_item(
                    host,
                    &p,
                    ItemArg::Id(STATEMENT),
                    ApiContainer::Inventory,
                )? && content::Services::api_add_item(
                    host,
                    &p,
                    BOOTS,
                    1,
                    ApiContainer::Inventory,
                )? {
                    this.set_stage(16);
                }
            }
            16 => {
                npcl(
                    host,
                    this,
                    F::Happy,
                    "Yes, that all appears in order. Tell Olaf to come to me next time for shoes!",
                )?;
                this.set_stage(1000);
            }
            20 => {
                npcl(
                    host,
                    this,
                    F::Happy,
                    "Maybe if you pass your trial and become a full fledged member of the Fremennik...",
                )?;
                this.set_stage(1000);
            }
            25 => {
                npcl(host, this, F::Annoyed, "Not me, I'm afraid.")?;
                this.set_stage(1000);
            }
            30 => {
                let l = content::java_plugin::lines(&[
                    "I'd like to buy some clothes",
                    "Nothing, thanks.",
                ]);
                this.options(host, &l)?;
                this.set_stage(31);
            }
            31 => match button {
                1 => {
                    playerl(host, this, F::Happy, "I'd like to buy some clothes")?;
                    let npc = this.npc().ok_or(Error::Null)?;
                    let p = player_of(this)?;
                    host.open_shop(&npc, &p)?;
                    this.set_stage(1000);
                }
                2 => {
                    playerl(host, this, F::Happy, "Nothing, thanks.")?;
                    this.set_stage(32);
                }
                _ => {}
            },
            32 => {
                npcl(host, this, F::Happy, "As you wish.")?;
                this.set_stage(1000);
            }
            35 => {
                npcl(
                    host,
                    this,
                    F::Happy,
                    "I'm sorry outerlander, I cannot sell you any clothes. Our customs forbid it.",
                )?;
                this.set_stage(1000);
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
