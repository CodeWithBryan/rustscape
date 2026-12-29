//! BrotherOmadListener (`content/region/kandarin/ardougne/quest/monksfriend/BrotherOmadNPC.kt`), a listener port
//! (docs/content-porting.md, "The listener kit"): Brother Omad's (279) talk-to opens BrotherOmadDialogue with
//! `NPC(279)`, Monk's Friend's giver. By the quest stage (ContentAPI `getQuestStage`): at 0 the stolen blanket and
//! the quest started; at 10 the child's blanket (90) handed over (stage 20); at 20 the party and Brother Cedric (30);
//! at 30, 40, 41 and 42 the waiting lines; at 50 the law runes promised and the party with the quest finished; at 100
//! the party again (no line shown, `commenceMonkParty(false)`).
//!
//! `commenceMonkParty` reads Omad (279 near 2604, 3209) and a monk (281 near 2609, 3207) with
//! `RegionManager.getNpc` and submits the party's pulse: [`Host`]'s. The oracle records both ("getNpc", answered
//! null; "submitPulse", delay 1, never run); the live world runs the party (world/live/monks_friend.rs).
//!
//! Checked against fixtures/brother-omad-dialogue (docs/brother-omad-dialogue.md, docs/monks-friend.md).
use super::monks_friend::{self as mf, MONKS_FRIEND};
use crate::world::{
    content::{
        self, Container,
        burthorpe::files as f,
        listener::{self as l, Listener, ListenerHost, Node, On},
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{
        self as d, END_DIALOGUE, FacialExpression as F, File, FileBody, NodeHandle, Result,
    },
};

/// What BrotherOmadDialogue calls outside the dialogue library and the shared services.
pub trait Host: d::Host {
    /// `RegionManager.getNpc(location, id, distance)`.
    fn monks_friend_region_npc(
        &mut self,
        location: [i32; 3],
        id: i32,
        distance: i32,
    ) -> Result<Option<Self::Npc>>;
    /// `Pulser.submit(object : Pulse(1) { ... })`: the party (`count` from 0, one step a tick; Omad, the player and
    /// the monk chat and dance on the odd counts 1 to 23, and at 25 the quest finishes when `quest_complete`).
    fn monks_friend_party(
        &mut self,
        player: &NodeHandle,
        omad: Option<Self::Npc>,
        monk: Option<Self::Npc>,
        quest_complete: bool,
    ) -> Result<()>;
}

/// `NPCs.BROTHER_OMAD_279`.
pub const BROTHER_OMAD: i32 = 279;
/// `NPCs.MONK_281`.
pub const MONK: i32 = 281;
/// `Items.CHILDS_BLANKET_90`.
pub const CHILDS_BLANKET: i32 = 90;
/// Where `commenceMonkParty` looks for Omad and the monk (`distance` 6).
pub const OMAD_AT: [i32; 3] = [2604, 3209, 0];
pub const MONK_AT: [i32; 3] = [2609, 3207, 0];

/// The scanned class name.
pub const CLASS: &str = "content.region.kandarin.ardougne.quest.monksfriend.BrotherOmadListener";

pub const LISTENER: l::Port = l::Port {
    class: CLASS,
    topic: "brother-omad-dialogue",
    live: true,
};

pub fn listener<H: ListenerHost>() -> Listener<H> {
    Listener {
        define_listeners: define_listeners::<H>,
        define_destination_overrides: l::no_overrides::<H>,
    }
}

/// `defineListeners()`.
fn define_listeners<H: ListenerHost>(host: &mut H) -> Result<()> {
    l::on(
        host,
        CLASS,
        BROTHER_OMAD,
        l::NPC,
        &["talk-to"],
        On::new("defineListeners$1", handler_1::<H>),
    )?;
    Ok(())
}

/// The `defineListeners$1` lambda:
/// `player.dialogueInterpreter.open(BrotherOmadDialogue(), NPC(NPCs.BROTHER_OMAD_279))`, then true.
fn handler_1<H: ListenerHost>(host: &mut H, player: &NodeHandle, _node: &Node<H>) -> Result<bool> {
    mf::open_file(host, player, BrotherOmadDialogue, BROTHER_OMAD)?;
    Ok(true)
}

/// `BrotherOmadDialogue`.
pub struct BrotherOmadDialogue;

impl<H: content::Host> FileBody<H> for BrotherOmadDialogue {
    fn class_name(&self) -> &str {
        "BrotherOmadDialogue"
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn handle(&self, host: &mut H, this: &File<H>, _: i32, button: i32) -> Result<()> {
        let p = f::player_of(this)?;
        let quest_stage = quest_value(host, &p, MONKS_FRIEND, QuestCall::ApiStage)?;
        let stage = this.stage(host)?;
        let pl = |host: &mut H, x: F, m: &str| f::playerl(host, this, x, m);
        let nl = |host: &mut H, x: F, m: &str| f::npcl(host, this, x, m);
        let next = |host: &mut H| f::next(host, this);
        let goto = |host: &mut H, to: i32| f::goto(host, this, to);
        let options =
            |host: &mut H, l: &[&str]| this.options(host, &content::java_plugin::lines(l), None);
        match quest_stage {
            0 => match stage {
                0 => {
                    pl(host, F::Happy, "Hello there. What's wrong?")?;
                    next(host)?;
                }
                1 => {
                    nl(
                        host,
                        F::Sad,
                        "*yawn*...oh, hello...*yawn* I'm sorry! I'm just so tired! I haven't slept in a week!",
                    )?;
                    next(host)?;
                }
                2 => {
                    options(
                        host,
                        &[
                            "Why can't you sleep, what's wrong?",
                            "Sorry! I'm too busy to hear your problems!",
                        ],
                    )?;
                    next(host)?;
                }
                3 => match button {
                    1 => {
                        pl(host, F::HalfAsking, "Why can't you sleep, what's wrong?")?;
                        next(host)?;
                    }
                    2 => {
                        pl(
                            host,
                            F::Friendly,
                            "Sorry! I'm too busy to hear your problems!",
                        )?;
                        goto(host, END_DIALOGUE)?;
                    }
                    _ => {}
                },
                4 => {
                    nl(
                        host,
                        F::Sad,
                        "It's brother Androe's son! With his constant: Waaaaaah! Waaaaaaaaah! Androe said it's natural, but it's so annoying!",
                    )?;
                    next(host)?;
                }
                5 => {
                    pl(host, F::Neutral, "I suppose that's what kids do.")?;
                    next(host)?;
                }
                6 => {
                    nl(
                        host,
                        F::Sad,
                        "He was fine, up until last week! Thieves broke in! They stole his favourite sleeping blanket!",
                    )?;
                    next(host)?;
                }
                7 => {
                    nl(
                        host,
                        F::Sad,
                        "Now he won't rest until it's returned... ...and that, means neither can I!",
                    )?;
                    next(host)?;
                }
                8 => {
                    options(
                        host,
                        &[
                            "Can I help at all?",
                            "I'm sorry to hear that! I hope you find his blanket.",
                        ],
                    )?;
                    next(host)?;
                }
                9 => match button {
                    1 => {
                        pl(host, F::HalfAsking, "Can I help at all?")?;
                        next(host)?;
                    }
                    2 => {
                        pl(
                            host,
                            F::Friendly,
                            "I'm sorry to hear that! I hope you find his blanket.",
                        )?;
                        goto(host, END_DIALOGUE)?;
                    }
                    _ => {}
                },
                10 => {
                    nl(
                        host,
                        F::HalfWorried,
                        "Please do. We won't be able to help you as we are peaceful men but we would be grateful for your help!",
                    )?;
                    next(host)?;
                }
                11 => {
                    pl(host, F::HalfAsking, "Where are they?")?;
                    next(host)?;
                }
                12 => {
                    nl(
                        host,
                        F::Sad,
                        "They hide in a secret cave in the forest. It's hidden under a ring of stones. Please, bring back the blanket!",
                    )?;
                    goto(host, END_DIALOGUE)?;
                    quest_value(host, &p, MONKS_FRIEND, QuestCall::Start)?;
                    quest_value(host, &p, MONKS_FRIEND, QuestCall::SyncTab)?;
                }
                _ => {}
            },
            10 => match stage {
                0 => {
                    pl(host, F::Happy, "Hello.")?;
                    goto(host, 20)?;
                }
                20 => {
                    nl(host, F::Sad, "*yawn*...oh, hello again...*yawn*")?;
                    next(host)?;
                }
                21 => {
                    nl(host, F::Sad, "Please tell me you have the blanket.")?;
                    next(host)?;
                }
                22 => {
                    if contain_item(host, &p, CHILDS_BLANKET)? {
                        pl(
                            host,
                            F::Happy,
                            "Yes! I've recovered it from the clutches of the evil thieves!",
                        )?;
                        goto(host, 30)?;
                    } else {
                        pl(host, F::Sad, "I'm afraid not.")?;
                        next(host)?;
                    }
                }
                23 => {
                    nl(host, F::Sad, "I need some sleep!")?;
                    goto(host, END_DIALOGUE)?;
                }
                30 => {
                    f::send_item_dialogue(
                        host,
                        &p,
                        CHILDS_BLANKET,
                        "You hand the monk the childs blanket.",
                    )?;
                    goto(host, 31)?;
                }
                31 => {
                    nl(
                        host,
                        F::Happy,
                        "Really, that's excellent, well done! Maybe now I will be able to get some rest.",
                    )?;
                    next(host)?;
                }
                32 => {
                    nl(
                        host,
                        F::Sad,
                        "*yawn*..I'm off to bed! Farewell brave traveller!",
                    )?;
                    remove(host, &p, CHILDS_BLANKET)?;
                    quest_value(host, &p, MONKS_FRIEND, QuestCall::ApiSetStage(20))?;
                    goto(host, END_DIALOGUE)?;
                }
                _ => {}
            },
            20 => match stage {
                0 => {
                    pl(host, F::Happy, "Hello, how are you?")?;
                    goto(host, 30)?;
                }
                30 => {
                    nl(
                        host,
                        F::Happy,
                        "Much better now I'm sleeping well! Now I can organise the party.",
                    )?;
                    next(host)?;
                }
                31 => {
                    pl(host, F::Happy, "Ooh! What party?")?;
                    next(host)?;
                }
                32 => {
                    nl(
                        host,
                        F::Happy,
                        "The son of Brother Androe's birthday party. He's going to be one year old!",
                    )?;
                    next(host)?;
                }
                33 => {
                    pl(host, F::Happy, "That's sweet!")?;
                    next(host)?;
                }
                34 => {
                    nl(host, F::Happy, "It's also a great excuse for a drink!")?;
                    next(host)?;
                }
                35 => {
                    nl(
                        host,
                        F::Neutral,
                        "We just need Brother Cedric to return with the wine.",
                    )?;
                    next(host)?;
                }
                36 => {
                    options(
                        host,
                        &["Who's Brother Cedric?", "Enjoy it! I'll see you soon!"],
                    )?;
                    next(host)?;
                }
                37 => match button {
                    1 => {
                        pl(host, F::HalfAsking, "Who's Brother Cedric?")?;
                        next(host)?;
                    }
                    2 => {
                        pl(host, F::Friendly, "Enjoy it! I'll see you soon!")?;
                        goto(host, 998)?;
                    }
                    _ => {}
                },
                998 => {
                    nl(host, F::Neutral, "Take care traveller.")?;
                    goto(host, END_DIALOGUE)?;
                }
                38 => {
                    nl(
                        host,
                        F::Friendly,
                        "Cedric is a member of the order too. We sent him out three days ago to collect wine. But he didn't return!",
                    )?;
                    next(host)?;
                }
                39 => {
                    nl(
                        host,
                        F::Neutral,
                        "He most probably got drunk and lost in the forest!",
                    )?;
                    next(host)?;
                }
                40 => {
                    options(
                        host,
                        &[
                            "I've no time for that, sorry.",
                            "Where should I look?",
                            "Can I come to the party?",
                        ],
                    )?;
                    next(host)?;
                }
                41 => match button {
                    1 => {
                        pl(host, F::Neutral, "I've no time for that, sorry.")?;
                        goto(host, 996)?;
                    }
                    2 => {
                        pl(host, F::HalfAsking, "Where should I look?")?;
                        next(host)?;
                    }
                    3 => {
                        pl(host, F::HalfAsking, "Can I come to the party?")?;
                        goto(host, 997)?;
                    }
                    _ => {}
                },
                996 => {
                    nl(host, F::Neutral, "Okay traveller, take care.")?;
                    goto(host, END_DIALOGUE)?;
                }
                997 => {
                    nl(host, F::Neutral, "Of course, but we need the wine first.")?;
                    goto(host, END_DIALOGUE)?;
                }
                42 => {
                    nl(
                        host,
                        F::Friendly,
                        "Oh, he won't be far. Probably out in the forest.",
                    )?;
                    next(host)?;
                }
                43 => {
                    pl(host, F::Friendly, "Ok, I'll go and find him.")?;
                    goto(host, END_DIALOGUE)?;
                    quest_value(host, &p, MONKS_FRIEND, QuestCall::ApiSetStage(30))?;
                }
                _ => {}
            },
            30 => match stage {
                0 => {
                    pl(host, F::Happy, "Hello brother Omad.")?;
                    goto(host, 50)?;
                }
                50 => {
                    nl(
                        host,
                        F::Neutral,
                        "Hello adventurer, have you found Brother Cedric?",
                    )?;
                    next(host)?;
                }
                51 => {
                    pl(host, F::Sad, "Not yet.")?;
                    next(host)?;
                }
                52 => {
                    nl(host, F::Friendly, "Well, keep looking, we need that wine!")?;
                    goto(host, END_DIALOGUE)?;
                }
                _ => {}
            },
            40 => match stage {
                0 => {
                    nl(
                        host,
                        F::Happy,
                        "Hello adventurer, have you found Brother Cedric?",
                    )?;
                    goto(host, 60)?;
                }
                60 => {
                    pl(host, F::Neutral, "Yes I've seen him, he's a bit drunk!")?;
                    next(host)?;
                }
                61 => {
                    nl(
                        host,
                        F::Friendly,
                        "Well, try your best to get him back here!",
                    )?;
                    goto(host, END_DIALOGUE)?;
                }
                _ => {}
            },
            41 | 42 => match stage {
                0 => {
                    pl(host, F::Happy, "Hello again brother Omad.")?;
                    goto(host, 70)?;
                }
                70 => {
                    nl(
                        host,
                        F::Neutral,
                        "Hello adventurer, where's Brother Cedric?",
                    )?;
                    next(host)?;
                }
                71 => {
                    nl(
                        host,
                        F::Neutral,
                        "He's having a bit of trouble with his cart.",
                    )?;
                    next(host)?;
                }
                72 => {
                    nl(host, F::Neutral, "Hmmm! Maybe you could help?")?;
                    goto(host, END_DIALOGUE)?;
                }
                _ => {}
            },
            50 => match stage {
                0 => {
                    pl(host, F::Happy, "Hi Omad, Brother Cedric is on his way!")?;
                    goto(host, 80)?;
                }
                80 => {
                    nl(host, F::Happy, "Good! Good! Now we can party!")?;
                    next(host)?;
                }
                81 => {
                    nl(
                        host,
                        F::Happy,
                        "I have little to repay you with, but I'd like to offer you some rune stones. But first, let's party!",
                    )?;
                    next(host)?;
                }
                82 => {
                    f::send_dialogue(host, &p, "Brother Omad gives you 8 Law Runes")?;
                    next(host)?;
                }
                83 => {
                    pl(host, F::Happy, "Thanks Brother Omad!")?;
                    next(host)?;
                }
                84 => {
                    commence_monk_party(host, &p, true)?;
                    this.end(host)?;
                }
                _ => {}
            },
            100 => commence_monk_party(host, &p, false)?,
            _ => {}
        }
        Ok(())
    }
}

/// `player.inventory.containItems(id)`.
fn contain_item<H: content::Host>(host: &mut H, p: &NodeHandle, id: i32) -> Result<bool> {
    content::Services::container_contains(host, p, Container::Inventory, id, 1)
}

/// `player.inventory.remove(Item(id))`.
fn remove<H: content::Host>(host: &mut H, p: &NodeHandle, id: i32) -> Result<()> {
    let item = d::Host::new_item(host, id)?;
    content::lumbridge::tutors::Host::inventory_remove(host, p, &item)?;
    Ok(())
}

/// `commenceMonkParty(questComplete)`.
fn commence_monk_party<H: content::Host>(
    host: &mut H,
    p: &NodeHandle,
    quest_complete: bool,
) -> Result<()> {
    let omad = Host::monks_friend_region_npc(host, OMAD_AT, BROTHER_OMAD, 6)?;
    let monk = Host::monks_friend_region_npc(host, MONK_AT, MONK, 6)?;
    Host::monks_friend_party(host, p, omad, monk, quest_complete)
}
