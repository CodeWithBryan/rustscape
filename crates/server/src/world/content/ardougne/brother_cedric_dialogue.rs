//! BrotherCedricListener (`content/region/kandarin/ardougne/quest/monksfriend/BrotherCedricNPC.kt`), a listener
//! port (docs/content-porting.md, "The listener kit"): Brother Cedric's (280) talk-to opens BrotherCedricDialogue
//! with `NPC(280)`. By Monk's Friend's stage (ContentAPI `getQuestStage`): below 30 the drunk lines; at 30 found
//! (40); at 40 a jug of water (1937) handed over (41); at 41 the cart and the wood asked for (42); at 42 the logs
//! (1511) handed over (50); at 50 and 100 one line each.
//!
//! Checked against fixtures/brother-cedric-dialogue (docs/brother-cedric-dialogue.md, docs/monks-friend.md).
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

/// `NPCs.BROTHER_CEDRIC_280`.
pub const BROTHER_CEDRIC: i32 = 280;
/// `Items.JUG_OF_WATER_1937`.
pub const JUG_OF_WATER: i32 = 1937;
/// `Items.LOGS_1511`.
pub const LOGS: i32 = 1511;

/// The scanned class name.
pub const CLASS: &str = "content.region.kandarin.ardougne.quest.monksfriend.BrotherCedricListener";

pub const LISTENER: l::Port = l::Port {
    class: CLASS,
    topic: "brother-cedric-dialogue",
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
        BROTHER_CEDRIC,
        l::NPC,
        &["talk-to"],
        On::new("defineListeners$1", handler_1::<H>),
    )?;
    Ok(())
}

/// The `defineListeners$1` lambda:
/// `player.dialogueInterpreter.open(BrotherCedricDialogue(), NPC(NPCs.BROTHER_CEDRIC_280))`, then true.
fn handler_1<H: ListenerHost>(host: &mut H, player: &NodeHandle, _node: &Node<H>) -> Result<bool> {
    mf::open_file(host, player, BrotherCedricDialogue, BROTHER_CEDRIC)?;
    Ok(true)
}

/// `BrotherCedricDialogue`.
pub struct BrotherCedricDialogue;

impl<H: content::Host> FileBody<H> for BrotherCedricDialogue {
    fn class_name(&self) -> &str {
        "BrotherCedricDialogue"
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
        let set_quest = |host: &mut H, to: i32| {
            quest_value(host, &p, MONKS_FRIEND, QuestCall::ApiSetStage(to)).map(|_| ())
        };
        if quest_stage < 30 {
            match stage {
                0 => {
                    pl(host, F::Happy, "Hello.")?;
                    next(host)?;
                }
                1 => {
                    nl(host, F::Drunk, "Honey, money, woman and wine!")?;
                    next(host)?;
                }
                2 => {
                    pl(host, F::HalfAsking, "Are you ok?")?;
                    next(host)?;
                }
                3 => {
                    nl(host, F::Drunk, "Yesshh...hic up...beautiful!")?;
                    next(host)?;
                }
                4 => {
                    pl(host, F::Neutral, "Take care old monk.")?;
                    next(host)?;
                }
                5 => {
                    nl(host, F::Drunk, "La..di..da..hic..up!")?;
                    goto(host, END_DIALOGUE)?;
                }
                _ => {}
            }
        } else if quest_stage == 30 {
            match stage {
                0 => {
                    pl(host, F::Happy, "Brother Cedric are you okay?")?;
                    next(host)?;
                }
                1 => {
                    nl(host, F::Drunk, "Yeesshhh, I'm very, very drunk..hic..up..")?;
                    next(host)?;
                }
                2 => {
                    pl(
                        host,
                        F::Neutral,
                        "Brother Omad needs the wine for the party.",
                    )?;
                    next(host)?;
                }
                3 => {
                    nl(
                        host,
                        F::Sad,
                        "Oh dear, oh dear, I knew I had to do something!",
                    )?;
                    goto(host, END_DIALOGUE)?;
                    set_quest(host, 40)?;
                }
                _ => {}
            }
        } else if quest_stage == 40 {
            match stage {
                0 => {
                    pl(host, F::Happy, "Are you okay?")?;
                    next(host)?;
                }
                1 => {
                    nl(host, F::Drunk, "Hic up! Oh my head! I need a jug of water.")?;
                    next(host)?;
                }
                2 => {
                    if contain_item(host, &p, JUG_OF_WATER)? {
                        pl(host, F::Friendly, "Cedric! Here, drink! I have some water.")?;
                        goto(host, 10)?;
                    } else {
                        pl(host, F::Neutral, "I'll see if I can get some.")?;
                        goto(host, 3)?;
                    }
                }
                3 => {
                    nl(host, F::Drunk, "Thanks! *hic*")?;
                    goto(host, END_DIALOGUE)?;
                }
                10 => {
                    nl(host, F::Drunk, "Good stuff, my head's spinning!")?;
                    next(host)?;
                }
                11 => {
                    f::send_item_dialogue(
                        host,
                        &p,
                        JUG_OF_WATER,
                        "You hand the monk a jug of water.",
                    )?;
                    goto(host, 0)?;
                    remove(host, &p, JUG_OF_WATER)?;
                    set_quest(host, 41)?;
                }
                _ => {}
            }
        } else if quest_stage == 41 {
            match stage {
                0 => {
                    nl(host, F::Happy, "Aah! That's better!")?;
                    next(host)?;
                }
                1 => {
                    nl(
                        host,
                        F::Happy,
                        "Now I just need to fix this cart and we can go party.",
                    )?;
                    next(host)?;
                }
                2 => {
                    nl(host, F::Neutral, "Could you help?")?;
                    next(host)?;
                }
                3 => {
                    let l = content::java_plugin::lines(&[
                        "No, I've helped enough monks today!",
                        "Yes, I'd be happy to!",
                    ]);
                    this.options(host, &l, None)?;
                    next(host)?;
                }
                4 => match button {
                    1 => {
                        pl(host, F::Angry, "No, I've helped enough monks today!")?;
                        next(host)?;
                    }
                    2 => {
                        pl(host, F::Friendly, "Yes, I'd be happy to!")?;
                        goto(host, 10)?;
                    }
                    _ => {}
                },
                5 => {
                    nl(
                        host,
                        F::Happy,
                        "In that case I'd better drink more wine! It helps me think.",
                    )?;
                    goto(host, END_DIALOGUE)?;
                }
                10 => {
                    nl(host, F::Happy, "Excellent, I just need some wood.")?;
                    next(host)?;
                }
                11 => {
                    pl(host, F::Neutral, "Ok, I'll see what I can find.")?;
                    goto(host, END_DIALOGUE)?;
                    set_quest(host, 42)?;
                }
                _ => {}
            }
        } else if quest_stage == 42 {
            match stage {
                0 => {
                    nl(host, F::HalfAsking, "Did you manage to get some wood?")?;
                    next(host)?;
                }
                1 => {
                    if contain_item(host, &p, LOGS)? {
                        f::send_item_dialogue(host, &p, LOGS, "You hand Cedric some logs.")?;
                        goto(host, 2)?;
                    } else {
                        pl(host, F::Sad, "Not yet, I'm afraid.")?;
                        goto(host, END_DIALOGUE)?;
                    }
                }
                2 => {
                    pl(host, F::Happy, "Here you go!")?;
                    next(host)?;
                }
                3 => {
                    nl(
                        host,
                        F::Happy,
                        "Well done! Now I'll fix this cart. You head back to Brother Omad and tell him I'll be there soon.",
                    )?;
                    next(host)?;
                }
                4 => {
                    pl(host, F::Happy, "Ok! I'll see you later!")?;
                    goto(host, END_DIALOGUE)?;
                    remove(host, &p, LOGS)?;
                    set_quest(host, 50)?;
                }
                _ => {}
            }
        } else if quest_stage == 50 {
            match stage {
                0 => {
                    pl(host, F::Happy, "Hello Cedric.")?;
                    next(host)?;
                }
                1 => {
                    nl(
                        host,
                        F::Neutral,
                        "Hi, I'm almost done here. Could you tell Omad that I'll be back soon?",
                    )?;
                    goto(host, END_DIALOGUE)?;
                }
                _ => {}
            }
        } else if quest_stage == 100 && stage == 0 {
            nl(
                host,
                F::Neutral,
                "Brother Omad sends you his thanks! He won't be in a fit state to thank you in person.",
            )?;
            goto(host, END_DIALOGUE)?;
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
