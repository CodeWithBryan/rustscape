//! `AskeladdenDialogue` (content/region/fremennik/rellekka/quest/thefremenniktrials/AskeladdenDialogue.kt).
//! Askeladden (2439), the Fremennik boy outside the longhall, in The Fremennik Trials: the pet rock (3695) for
//! Lalli's trial, his written promise (the promissory note 3709) for 5,000 coins in Sigmund's trade chain, and his
//! new name after the quest.
//!
//! Checked against fixtures/askeladden-dialogue (oracle/askeladden-dialogue compiles it unchanged under the quest
//! kit's overlay; docs/fremennik-trials.md). Quest calls are the quest framework's (`rune_mysteries::quest_value`);
//! `incrementAttribute` is GameAttributes' (`priest_in_peril_option_plugin::Host`).
use crate::world::{
    content::{
        self, Attr, Container,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{
        self as d, Arg, Error, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result,
    },
};

/// `getIds()`.
pub const ASKELADDEN: i32 = 2439;
/// The promissory note, the pet rock and the coins.
pub const PROMISSORY_NOTE: i32 = 3709;
pub const PET_ROCK: i32 = 3695;
pub const COINS: i32 = 995;
pub const PRICE: i32 = 5000;
const TRIALS: &str = "THE_FREMENNIK_TRIALS";

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.fremennik.rellekka.quest.thefremenniktrials.AskeladdenDialogue",
    topic: "askeladden-dialogue",
    live: true,
};

/// `AskeladdenDialogue`, the registered prototype (ClassScanner: `AskeladdenDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(AskeladdenDialogue)
}

/// `AskeladdenDialogue`: no state of its own.
pub struct AskeladdenDialogue;

fn player_of<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(Error::Null)
}
fn npcl<H: content::Host>(host: &mut H, this: &Plugin<H>, x: F, msg: &str) -> Result<()> {
    this.npcl(host, Some(x), Some(&d::text(msg))).map(drop)
}
fn playerl<H: content::Host>(host: &mut H, this: &Plugin<H>, x: F, msg: &str) -> Result<()> {
    this.playerl(host, Some(x), Some(&d::text(msg))).map(drop)
}
/// `npc(expression, lines...)`.
fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, x: F, l: &[&str]) -> Result<()> {
    this.npc_expr(host, Some(x), &content::java_plugin::lines(l))
        .map(drop)
}
/// `player(expression, lines...)`; `None` is `player(String...)`.
fn player<H: content::Host>(
    host: &mut H,
    this: &Plugin<H>,
    x: Option<F>,
    l: &[&str],
) -> Result<()> {
    this.player_expr(host, x, &content::java_plugin::lines(l))
        .map(drop)
}
/// `getAttribute(key, 0) == n` (another stored type is unequal).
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
/// `player.inventory.add(Item(id))`: its answer is not read.
fn give<H: content::Host>(host: &mut H, p: &NodeHandle, id: i32) -> Result<()> {
    let item = host.new_item_amount(id, 1)?;
    content::Services::container_add(host, p, Container::Inventory, &item).map(drop)
}

impl<H: content::Host> PluginBody<H> for AskeladdenDialogue {
    fn class_name(&self) -> &str {
        "AskeladdenDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![ASKELADDEN])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, AskeladdenDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, _: &[Arg<H>]) -> Result<bool> {
        // `player?.let { ... }`: nothing without a player.
        let Some(p) = this.player() else {
            return Ok(true);
        };
        if content::Services::container_contains(
            host,
            &p,
            Container::Inventory,
            PROMISSORY_NOTE,
            1,
        )? {
            playerl(
                host,
                this,
                F::Asking,
                "I thought you really liked the long hall?",
            )?;
            this.set_stage(27);
        } else if attr_is(host, &p, "sigmund-steps", 13)? {
            let l = "I don't suppose you have any idea where I could find a written promise from Askeladden to stay out of the Longhall?";
            playerl(host, this, F::Asking, l)?;
            this.set_stage(15);
        } else if attr_true(host, &p, "sigmundreturning")? {
            playerl(
                host,
                this,
                F::Asking,
                "I've lost one of the items I was supposed to be trading.",
            )?;
            this.set_stage(35);
        } else if quest_value(host, &p, TRIALS, QuestCall::RepositoryIsComplete)? != 0 {
            playerl(host, this, F::Happy, "Hello again Askeladden.")?;
            this.set_stage(40);
        } else if quest_value(host, &p, TRIALS, QuestCall::RepositoryStage)? > 0 {
            player(host, this, None, &["Hello there."])?;
            this.set_stage(0);
        } else if match content::Services::attribute(host, &p, "fremtrials:lalli-talkedto")? {
            // `getAttribute(key, false)!!`: a stored non-Boolean fails the cast.
            None => false,
            Some(Attr::Bool(b)) => b,
            Some(_) => return Err(Error::Cast),
        } {
            let l = [
                "Hello there. I understand you managed to get some",
                "golden wool from Lalli?",
            ];
            player(host, this, None, &l)?;
            this.set_stage(0);
        } else {
            playerl(host, this, F::Happy, "Hello there.")?;
            this.set_stage(55);
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let stage = this.stage();
        let next = || this.set_stage(stage + 1);
        match stage {
            0 => {
                npc(
                    host,
                    this,
                    F::ChildLoudlyLaughing,
                    &["HAHAHA! Yeah, that Lalli... what a maroon!"],
                )?;
                next();
            }
            1 => {
                player(
                    host,
                    this,
                    None,
                    &["So how did you manage to get the wool?"],
                )?;
                next();
            }
            2 => {
                let l = [
                    "Well, as you know, I am doing the same trials that you",
                    "are as part of my test of manhood, and that troll is the",
                    "only one who can get that wool.",
                ];
                npc(host, this, F::ChildFriendly, &l)?;
                next();
            }
            3 => {
                let l = [
                    "You might have noticed he's kind of... messed in the",
                    "head buddy! He's real paranoid about people stealing his",
                    "golden apples, isn't he?",
                ];
                npc(host, this, F::ChildNormal, &l)?;
                next();
            }
            4 => {
                let l = [
                    "Indeed he is. So how did you manage to get some",
                    "golden wool from him?",
                ];
                player(host, this, Some(F::HalfAsking), &l)?;
                next();
            }
            5 => {
                let l = [
                    "It was easy buddy! I persuaded him he needed a pet to",
                    "help him guard his apples. A pet that would never sleep!",
                    "A pet that would never need food or exercise!",
                ];
                npc(host, this, F::ChildNormal, &l)?;
                next();
            }
            6 => {
                let l = [
                    "A pet that would never need him to clean up its... well,",
                    "you know, buddy. A pet that would always be loyal to",
                    "him! A faithful companion for life!",
                ];
                npc(host, this, F::ChildNormal, &l)?;
                next();
            }
            7 => {
                player(host, this, Some(F::HalfAsking), &["What pet is this then?"])?;
                next();
            }
            8 => {
                npc(host, this, F::ChildLoudlyLaughing, &["A pet ROCK!"])?;
                next();
            }
            9 => {
                let l = [
                    "Man, can you believe that stupid troll traded me some",
                    "of his golden wool for a worthless ROCK?",
                ];
                npc(host, this, F::ChildNormal, &l)?;
                next();
            }
            10 => {
                let l = [
                    "Buddy, I hafta say: if brains were explosives, that troll",
                    "wouldn't have enough to blow his nose!",
                ];
                npc(host, this, F::ChildFriendly, &l)?;
                next();
            }
            11 => {
                player(
                    host,
                    this,
                    Some(F::HalfAsking),
                    &["Do you have any spare rocks then?"],
                )?;
                next();
            }
            12 => {
                let l = [
                    "Sure thing buddy, although I have to say, I doubt even",
                    "that troll is stupid enough to fall for the SAME trick",
                    "TWICE in a row! You can try anyways though!",
                ];
                npc(host, this, F::ChildNeutral, &l)?;
                let p = player_of(this)?;
                give(host, &p, PET_ROCK)?;
                content::Services::put_attribute(
                    host,
                    &p,
                    "/save:fremtrials:askeladden-talkedto",
                    Attr::Bool(true),
                )?;
                this.set_stage(1000);
            }
            15..=19 => {
                let (x, l) = match stage {
                    15 => (
                        F::ChildLoudlyLaughing,
                        "What? I can't believe she asked you to get a written promise from me to stay out!",
                    ),
                    16 => (F::Neutral, "Yup, she really did."),
                    17 => (
                        F::ChildFriendly,
                        "Awwwwwww.... but the longhall is just SO MUCH FUN! I'd live there if I could! I suppose you really need that promise to help become a Fremennik, huh?",
                    ),
                    18 => (F::Neutral, "Yeah, I really do..."),
                    _ => (
                        F::ChildFriendly,
                        "Well I'll tell you what buddy; As it's you, I'll give you that written promise. All I ask in return for it is a measly 5000 gold. What do you say?",
                    ),
                };
                if matches!(stage, 16 | 18) {
                    playerl(host, this, x, l)?;
                } else {
                    npcl(host, this, x, l)?;
                }
                next();
            }
            20 => {
                this.options(host, &content::java_plugin::lines(&["Yes", "No"]))?;
                next();
            }
            21 => match button {
                1 => {
                    let p = player_of(this)?;
                    let inv = Container::Inventory;
                    // `contains(995, 5000)!! && !inventory.isFull` (isFull: `freeSlots() < 1`).
                    if content::Services::container_contains(host, &p, inv, COINS, PRICE)?
                        && content::Services::container_free_slots(host, &p, inv)? >= 1
                    {
                        playerl(
                            host,
                            this,
                            F::Happy,
                            "That's all you want in return? Sure thing. Here you go.",
                        )?;
                        this.set_stage(22);
                    } else {
                        this.set_stage(25);
                    }
                }
                2 => this.set_stage(25),
                _ => {}
            },
            22 => {
                npcl(
                    host,
                    this,
                    F::ChildFriendly,
                    "Done, and done. Let me know if you got any more cash burning a hole in your pocket I can relieve you of, buddy.",
                )?;
                let p = player_of(this)?;
                let coins = host.new_item_amount(COINS, PRICE)?;
                content::Services::container_remove(host, &p, Container::Inventory, &coins)?;
                give(host, &p, PROMISSORY_NOTE)?;
                // `player?.incrementAttribute("sigmund-steps", 1)`: the GameAttributes object's read and write.
                let steps = host.pip_game_attribute_int(&p, "sigmund-steps", 0)?;
                host.pip_game_set_attribute_int(&p, "sigmund-steps", steps.wrapping_add(1))?;
                this.set_stage(1000);
            }
            25 => {
                playerl(
                    host,
                    this,
                    F::Sad,
                    "I don't think so... That's really quite a lot of money...",
                )?;
                next();
            }
            26 => {
                npcl(
                    host,
                    this,
                    F::ChildLoudlyLaughing,
                    "Hey, suit yourself buddy. You change your mind, the bank of Askeladden is open for deposits 24 hours a day! Eh-heh- heh-heh-heh.",
                )?;
                this.set_stage(1000);
            }
            27..=33 => {
                let (x, l) = match stage {
                    27 => (F::ChildFriendly, "I do!"),
                    28 => (
                        F::Asking,
                        "Then why did you sign this guarantee that you will never enter it again?",
                    ),
                    29 => (
                        F::ChildFriendly,
                        "Aha! It is because I am cunning! That guarantee says that Askeladden will never enter the longhall again!",
                    ),
                    30 => (
                        F::ChildFriendly,
                        "But when I have completed my Fremennik trials, and passed my trial of manhood,",
                    ),
                    31 => (
                        F::ChildLoudlyLaughing,
                        "I will be given a new name, as is our custom, and will therefore not be Askeladden anymore!",
                    ),
                    32 => (
                        F::ChildLoudlyLaughing,
                        "That guarantee isn't worth the paper it's written on!! You didn't think I would give up going to the longhall for only 5000 did you?",
                    ),
                    _ => (F::Annoyed, "Knowing you, I guess I didn't."),
                };
                if matches!(stage, 28 | 33) {
                    playerl(host, this, x, l)?;
                } else {
                    npcl(host, this, x, l)?;
                }
                if stage == 33 {
                    this.set_stage(1000)
                } else {
                    next()
                }
            }
            35 => {
                npcl(
                    host,
                    this,
                    F::ChildNormal,
                    "That's a shame. You should speak to the merchant.",
                )?;
                this.set_stage(1000);
            }
            40 => {
                npcl(
                    host,
                    this,
                    F::ChildFriendly,
                    "Hey buddy! That ain't my name no more! My new Fremennik name is Larravak! What's yours?",
                )?;
                next();
            }
            41 => {
                let p = player_of(this)?;
                let name = match content::Services::attribute(host, &p, "fremennikname")? {
                    None => "lebron james".to_string(),
                    Some(Attr::Text(t)) => t,
                    Some(_) => return Err(Error::Cast),
                };
                playerl(
                    host,
                    this,
                    F::Happy,
                    &format!("My Fremennik name is {name}."),
                )?;
                next();
            }
            42 => {
                npcl(
                    host,
                    this,
                    F::ChildLoudlyLaughing,
                    "Ha! Ain't as good as my name buddy! So what can I do ya for?",
                )?;
                next();
            }
            43 => {
                this.options(
                    host,
                    &content::java_plugin::lines(&[
                        "Ask about things to do",
                        "Ask for a new pet rock",
                    ]),
                )?;
                next();
            }
            44 => match button {
                1 => {
                    playerl(
                        host,
                        this,
                        F::Asking,
                        "So, Askeladd- sorry, Larravak; What is there to do around here now that we are both Fremenniks?",
                    )?;
                    next();
                }
                2 => {
                    playerl(
                        host,
                        this,
                        F::Asking,
                        "Can I have another pet rock? I lost mine...",
                    )?;
                    this.set_stage(50);
                }
                _ => {}
            },
            45 => {
                npcl(
                    host,
                    this,
                    F::ChildThinking,
                    "I guess you could do a bit of shopping. We got fresh fish at the docks, and some armour and weapons at Skulgrimen's place.",
                )?;
                next();
            }
            46 => {
                playerl(host, this, F::Happy, "Okay, thanks.")?;
                this.set_stage(1000);
            }
            50 => {
                npcl(
                    host,
                    this,
                    F::ChildFriendly,
                    "Sure thing buddy! I'd say take better care of this one, but it's just a rock! I have hundreds of them! Go wild!",
                )?;
                let p = player_of(this)?;
                give(host, &p, PET_ROCK)?;
                this.set_stage(1000);
            }
            55..=63 => {
                let (x, l) = match stage {
                    55 => (
                        F::ChildFriendly,
                        "Hey there, buddy. You're an outerlander, huh? I'm not really supposed to talk to you.",
                    ),
                    56 => (F::Asking, "Why not?"),
                    57 => (
                        F::ChildThinking,
                        "I dunno buddy. Some stupid tradition or other. We're always told not to talk to outerlanders unless the Chieftain has allowed it.",
                    ),
                    58 => (F::Asking, "The Chieftain? Who is that?"),
                    59 => (
                        F::ChildFriendly,
                        "His names Brundt, buddy. He's a real boring guy. You can find him in the long hall there.",
                    ),
                    60 => (F::Asking, "Can you take me to see him?"),
                    61 => (
                        F::ChildFriendly,
                        "Sorry buddy, I'm not allowed into the long hall. Don't worry, he's easy to spot. He's the one in the fancy helmet. Oh, and he only has one eye.",
                    ),
                    62 => (F::Asking, "He's a cyclops?"),
                    _ => (
                        F::ChildNormal,
                        "Nah, nah, nah... He just wears an eyepatch! Well, see ya around buddy!",
                    ),
                };
                if matches!(stage, 56 | 58 | 60 | 62) {
                    playerl(host, this, x, l)?;
                } else {
                    npcl(host, this, x, l)?;
                }
                if stage == 63 {
                    this.set_stage(1000)
                } else {
                    next()
                }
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
