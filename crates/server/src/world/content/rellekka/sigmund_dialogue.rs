//! `SigmundDialogue` (content/region/fremennik/rellekka/quest/thefremenniktrials/SigmundDialogue.kt). Sigmund the
//! Merchant (1282), a councillor of The Fremennik Trials: his trial is the trade chain for the sailor's flower (3698)
//! and his vote; after the quest, his shop.
//!
//! Checked against fixtures/sigmund-dialogue (oracle/sigmund-dialogue compiles it unchanged under the quest kit's
//! overlay; docs/fremennik-trials.md). Quest calls are the quest framework's (`rune_mysteries::quest_value`); the
//! shop is `content::Services::open_shop`.
use crate::world::{
    content::{
        self, ApiContainer, Attr, Container, ItemArg,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{
        self as d, Arg, Error, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result,
    },
};
use std::sync::OnceLock;

/// `getIds()`.
pub const SIGMUND: i32 = 1282;
/// The sailor's flower and Sigmund's promissory note (the chain's first item, given again).
pub const FLOWER: i32 = 3698;
pub const PROMISSORY_NOTE: i32 = 3709;
/// `QUEST_ITEMS`: the trade chain's items, in the original's order.
pub const QUEST_ITEMS: [i32; 13] = [
    3709, 3707, 3706, 3710, 3705, 3704, 3703, 3702, 3701, 3708, 3700, 3699, 3698,
];
const TRIALS: &str = "THE_FREMENNIK_TRIALS";

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.fremennik.rellekka.quest.thefremenniktrials.SigmundDialogue",
    topic: "sigmund-dialogue",
    live: true,
};

/// `SigmundDialogue`, the registered prototype (ClassScanner: `SigmundDialogue()`, then `init()`): no player, so
/// "sister" and a null name.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    let body = SigmundDialogue::default();
    let _ = body.fields.set(("sister".into(), None));
    Plugin::prototype(body)
}

/// `SigmundDialogue`: its constructor fields, read once the base constructor has run.
#[derive(Default)]
pub struct SigmundDialogue {
    /// `gender` ("brother" or "sister") and `fName`.
    fields: OnceLock<(String, Option<String>)>,
}

fn player_of<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(Error::Null)
}
fn npcl<H: content::Host>(host: &mut H, this: &Plugin<H>, x: F, msg: &str) -> Result<()> {
    this.npcl(host, Some(x), Some(&d::text(msg))).map(drop)
}
fn playerl<H: content::Host>(host: &mut H, this: &Plugin<H>, x: F, msg: &str) -> Result<()> {
    this.playerl(host, Some(x), Some(&d::text(msg))).map(drop)
}
/// `getAttribute(key, false) == true`.
fn attr_true<H: content::Host>(host: &mut H, p: &NodeHandle, key: &str) -> Result<bool> {
    Ok(matches!(
        content::Services::attribute(host, p, key)?,
        Some(Attr::Bool(true))
    ))
}
/// `getAttribute(key, false)!!`: a stored non-Boolean fails the cast.
fn attr_bool<H: content::Host>(host: &mut H, p: &NodeHandle, key: &str) -> Result<bool> {
    match content::Services::attribute(host, p, key)? {
        None => Ok(false),
        Some(Attr::Bool(b)) => Ok(b),
        Some(_) => Err(Error::Cast),
    }
}
fn stage_of<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<i32> {
    quest_value(host, p, TRIALS, QuestCall::ApiStage)
}

impl SigmundDialogue {
    fn fields<H: content::Host>(this: &Plugin<H>) -> Result<(String, String)> {
        let body = this.body::<SigmundDialogue>().ok_or(Error::Null)?;
        let (gender, name) = body.fields.get().ok_or(Error::Null)?;
        // A null fName reads "null" in a string template.
        Ok((
            gender.clone(),
            name.clone().unwrap_or_else(|| "null".into()),
        ))
    }
}

impl<H: content::Host> PluginBody<H> for SigmundDialogue {
    fn class_name(&self) -> &str {
        "SigmundDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![SIGMUND])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        let plugin = Plugin::new(host, player.clone(), SigmundDialogue::default())?;
        let (gender, name) = match &player {
            Some(p) => {
                let gender = if d::Host::is_male(host, p)? {
                    "brother"
                } else {
                    "sister"
                };
                let name = match content::Services::attribute(host, p, "fremennikname")? {
                    None => "uhhh fucking uhhh geoff lol".to_string(),
                    Some(Attr::Text(t)) => t,
                    Some(_) => return Err(Error::Cast),
                };
                (gender.to_string(), Some(name))
            }
            None => ("sister".to_string(), None),
        };
        let body = plugin.body::<SigmundDialogue>().ok_or(Error::Null)?;
        let _ = body.fields.set((gender, name));
        Ok(Some(plugin))
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        // `npc = args[0] as NPC`.
        content::java_plugin::npc_arg(this, args)?;
        let p = player_of(this)?;
        if quest_value(host, &p, TRIALS, QuestCall::RepositoryIsComplete)? != 0 {
            playerl(host, this, F::Happy, "Hello there!")?;
            this.set_stage(50);
            return Ok(true);
        }
        if stage_of(host, &p)? <= 0 {
            playerl(host, this, F::Happy, "Hello there!")?;
            this.set_stage(60);
            return Ok(true);
        }
        if content::Services::container_contains(host, &p, Container::Inventory, FLOWER, 1)? {
            playerl(host, this, F::Happy, "Here's that flower you wanted.")?;
            this.set_stage(30);
            return Ok(true);
        }
        if attr_true(host, &p, "sigmundreturning")? && {
            // `inventory.containsAtLeastOneItem(QUEST_ITEMS)`: getAmount of each until one is held.
            let mut held = false;
            for id in QUEST_ITEMS {
                if content::Services::container_amount(host, &p, Container::Inventory, id)? > 0 {
                    held = true;
                    break;
                }
            }
            !held
        } {
            let l = "So... how goes it outerlander? Did you manage to obtain my flower for me yet? Or do you lack the necessary merchanting skills?";
            npcl(host, this, F::Asking, l)?;
            this.set_stage(35);
            return Ok(true);
        }
        if attr_bool(host, &p, "sigmund-started")? {
            playerl(host, this, F::Happy, "Hello there!")?;
            this.set_stage(25);
        } else if stage_of(host, &p)? > 0 && !attr_bool(host, &p, "fremtrials:sigmund-vote")? {
            playerl(host, this, F::Happy, "Hello there!")?;
            this.set_stage(1);
        } else if attr_true(host, &p, "fremtrials:sigmund-vote")? {
            playerl(host, this, F::Happy, "Hello there!")?;
            this.set_stage(40);
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let stage = this.stage();
        match stage {
            1..=12 => {
                let (x, l) = match stage {
                    1 => (F::Neutral, "Hello outlander."),
                    2 => (F::Neutral, "Are you a member of the council?"),
                    3 => (
                        F::Neutral,
                        "That I am outlander; it is a position that brings my family and I pride.",
                    ),
                    4 => (
                        F::Neutral,
                        "I was wondering if I can count on your vote at the council of elders?",
                    ),
                    5 => (
                        F::Thinking,
                        "You wish to become a Fremennik? I may be persuaded to swing my vote to your favor, but you will first need to do a little task for me.",
                    ),
                    6 => (
                        F::Annoyed,
                        "How did I know it wouldn't be that simple for your vote?",
                    ),
                    7 => (
                        F::Neutral,
                        "Calm yourself outerlander. It is but a small task really... I simply require a flower.",
                    ),
                    8 => (F::Asking, "A flower? What's the catch?"),
                    9 => (
                        F::Neutral,
                        "The catch? Well, it is not just any flower. Someone in this town has an extremely unique flower from a far off land that they picked up on their travels.",
                    ),
                    10 => (
                        F::Neutral,
                        "I would like you to demonstrate your merchanting skills to me by persuading them to part with it, and then give it to me for my vote.",
                    ),
                    11 => (F::Thinking, "Well... I guess that doesn't sound too hard."),
                    _ => (
                        F::Happy,
                        "Excellent! You will obtain this flower for me, then?",
                    ),
                };
                if matches!(stage, 2 | 4 | 6 | 8 | 11) {
                    playerl(host, this, x, l)?;
                } else {
                    npcl(host, this, x, l)?;
                }
                this.set_stage(stage + 1);
            }
            13 => {
                this.options(host, &content::java_plugin::lines(&["Yes", "No"]))?;
                this.set_stage(14);
            }
            14 => match button {
                1 => {
                    let l = "Okay. I don't think this will be too difficult. Any suggestions on where to start looking for this flower?";
                    playerl(host, this, F::Asking, l)?;
                    let p = player_of(this)?;
                    content::Services::put_attribute(
                        host,
                        &p,
                        "/save:sigmund-started",
                        Attr::Bool(true),
                    )?;
                    content::Services::put_attribute(
                        host,
                        &p,
                        "/save:sigmund-steps",
                        Attr::Int(1),
                    )?;
                    this.set_stage(15);
                }
                2 => {
                    let l = "You know what? No. This all sounds like a lot of hassle to me, and frankly I just can't be bothered with it right now. I'll go get someone else to vote for me.";
                    playerl(host, this, F::Annoyed, l)?;
                    this.set_stage(20);
                }
                _ => {}
            },
            15 => {
                npcl(
                    host,
                    this,
                    F::Thinking,
                    "Ah, well outerlander, if I knew where to start looking I would simply do it myself!",
                )?;
                this.set_stage(16);
            }
            16 => {
                playerl(host, this, F::Annoyed, "No help at ALL?")?;
                this.set_stage(17);
            }
            17 => {
                npcl(
                    host,
                    this,
                    F::Neutral,
                    "We are a very insular clan, so I would not expect you to have to leave this town to find whatever you need.",
                )?;
                this.set_stage(1000);
            }
            20 => {
                npcl(
                    host,
                    this,
                    F::Neutral,
                    "As you wish outlander. If you change your mind, come and see me again; I am very interested in getting my hands on that flower",
                )?;
                this.set_stage(1000);
            }
            25 => {
                npcl(
                    host,
                    this,
                    F::Asking,
                    "So... how goes it outerlander? Did you manage to obtain my flower for me yet? Or do you lack the necessary merchanting skills?",
                )?;
                this.set_stage(26);
            }
            26 | 35 => {
                playerl(
                    host,
                    this,
                    F::Asking,
                    "I'm still working on it... Do you have any suggestion where to start looking for it?",
                )?;
                this.set_stage(stage + 1);
            }
            27 => {
                npcl(
                    host,
                    this,
                    F::Thinking,
                    " I suggest you ask around the other Fremennik in the town. A good merchant will find exactly what their customer needs somewhere.",
                )?;
                this.set_stage(1000);
            }
            30 => {
                npcl(
                    host,
                    this,
                    F::Amazed,
                    "Incredible! Your merchanting skills might even match my own! I have no choice but to recommend you to the council of elders!",
                )?;
                let p = player_of(this)?;
                content::Services::api_remove_item(
                    host,
                    &p,
                    ItemArg::Id(FLOWER),
                    ApiContainer::Inventory,
                )?;
                for key in ["sigmund-steps", "sigmund-started", "sigmundreturning"] {
                    content::Services::remove_attribute_key(host, &p, key)?;
                }
                let votes = match content::Services::attribute(host, &p, "fremtrials:votes")? {
                    None => 0,
                    Some(Attr::Int(n)) => n,
                    Some(_) => return Err(Error::Cast),
                };
                let votes = Attr::Int(votes.wrapping_add(1));
                content::Services::put_attribute(host, &p, "/save:fremtrials:votes", votes)?;
                content::Services::put_attribute(
                    host,
                    &p,
                    "/save:fremtrials:sigmund-vote",
                    Attr::Bool(true),
                )?;
                this.set_stage(1000);
            }
            36 => {
                npcl(
                    host,
                    this,
                    F::Asking,
                    "I suggest you ask around the other Fremennik in the town. A good merchant will find exactly what their customer needs somewhere.",
                )?;
                this.set_stage(37);
            }
            37 => {
                playerl(
                    host,
                    this,
                    F::Asking,
                    "I was making some trades, but then I lost the goods...",
                )?;
                this.set_stage(38);
            }
            38 => {
                npcl(
                    host,
                    this,
                    F::Thinking,
                    "Hmmm... well try and start again at the beginning. And try to be more careful of your wares in future.",
                )?;
                let p = player_of(this)?;
                content::Services::api_add_item_or_drop(host, &p, PROMISSORY_NOTE, 1)?;
                this.set_stage(1000);
            }
            40 => {
                npcl(
                    host,
                    this,
                    F::Happy,
                    "Hello again outerlander! I am amazed once more at your apparent skill at merchanting!",
                )?;
                this.set_stage(41);
            }
            41 => {
                playerl(
                    host,
                    this,
                    F::Happy,
                    "So I can count on your vote at the council of elders?",
                )?;
                this.set_stage(42);
            }
            42 => {
                npcl(
                    host,
                    this,
                    F::Happy,
                    "Absolutely, outerlander. Your merchanting skills will be a real boon to the Fremennik.",
                )?;
                this.set_stage(1000);
            }
            50 => {
                let (gender, name) = Self::fields(this)?;
                npcl(
                    host,
                    this,
                    F::Happy,
                    &format!("Greetings again {gender} {name}! What can I do for you this day?"),
                )?;
                this.set_stage(51);
            }
            51 => {
                this.options(
                    host,
                    &content::java_plugin::lines(&["Can I see your wares?", "Nothing thanks"]),
                )?;
                this.set_stage(52);
            }
            52 => match button {
                1 => {
                    playerl(host, this, F::Happy, "Can I see your wares?")?;
                    this.set_stage(53);
                }
                2 => {
                    playerl(host, this, F::Happy, "Nothing thanks")?;
                    this.set_stage(55);
                }
                _ => {}
            },
            53 => {
                let (_, name) = Self::fields(this)?;
                npcl(host, this, F::Happy, &format!("Certainly, {name}."))?;
                let npc = this.npc().ok_or(Error::Null)?;
                let p = player_of(this)?;
                host.open_shop(&npc, &p)?;
                this.set_stage(1000);
            }
            55 => {
                let (_, name) = Self::fields(this)?;
                let l = format!(
                    "Well, feel free to stop by anytime you wish {name}. You are always welcome here!"
                );
                npcl(host, this, F::Happy, &l)?;
                this.set_stage(1000);
            }
            60 => {
                npcl(
                    host,
                    this,
                    F::Happy,
                    "Hello outerlander. By the laws of our tribe, I am afraid I may not speak to you without the express permission of the chieftain.",
                )?;
                this.set_stage(61);
            }
            61 => {
                playerl(host, this, F::Asking, "Where would I find him?")?;
                this.set_stage(62);
            }
            62 => {
                npcl(host, this, F::Happy, "In the longhall, outerlander.")?;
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
