//! `ShilopDialogue` (content/region/misthalin/varrock/dialogue/ShilopDialogue.java).
//! Shilop (781), one of Gertrude's sons in Varrock square: once Gertrude's
//! Cat starts (stage 10) he and Wilough sell the location of their play
//! area for 100 coins (stage 20). [`Lad`] is the body of both classes
//! (WiloughDialogue is a copy that differs in a few lines: the other
//! brother's id, some text, and when the stage is set), with the
//! differences as [`Lad::wilough`] branches.
//!
//! Checked against fixtures/shilop-dialogue (oracle/shilop-dialogue), which
//! compiles the class under the quest kit's overlay; docs/gertrudes-cat.md
//! has the scope. Quest calls are Rune Mysteries' shared service; every
//! other call is the dialogue library's or a [`content::Services`] service.
use super::gc::{self, item, message, npc_id, player_of, quest, say, select};
use crate::world::{
    content::{self, Container, lumbridge::rune_mysteries::QuestCall},
    dialogue::{
        self as d, Arg, Error, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result,
    },
};
use std::sync::Mutex;

/// `getIds()`: Shilop.
pub const SHILOP: i32 = 781;
/// `getIds()` of WiloughDialogue: Wilough.
pub const WILOUGH: i32 = 783;
/// `COINS`: `new Item(995, 100)`.
pub const COINS: i32 = 995;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.varrock.dialogue.ShilopDialogue",
    topic: "shilop-dialogue",
    live: true,
};

/// `ShilopDialogue`, the registered prototype (ClassScanner: `ShilopDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(Lad::new(false))
}

/// ShilopDialogue or WiloughDialogue, with its `id` field.
pub struct Lad {
    /// WiloughDialogue rather than ShilopDialogue.
    pub wilough: bool,
    /// `private int id` (0 until `open` reads an NPC or Integer argument).
    id: Mutex<i32>,
}

impl Lad {
    pub fn new(wilough: bool) -> Self {
        Lad {
            wilough,
            id: Mutex::new(0),
        }
    }
    fn id(&self) -> i32 {
        *self.id.lock().unwrap()
    }
    /// Shilop's `id == 781 ? 783 : 781`; Wilough's `id == 783 ? 781 : 783`.
    fn brother(&self) -> i32 {
        let id = self.id();
        match self.wilough {
            false if id == SHILOP => WILOUGH,
            false => SHILOP,
            true if id == WILOUGH => SHILOP,
            true => WILOUGH,
        }
    }
    /// Shilop's `id == 781 ? 783 : 781`; Wilough's `id == 783 ? 783 : id`,
    /// which is `id`.
    fn later(&self) -> i32 {
        if self.wilough {
            self.id()
        } else {
            self.brother()
        }
    }
}

const NEUTRAL: Option<F> = Some(F::Neutral);
const THINKING: Option<F> = Some(F::Thinking);
const SIDE_EYE: Option<F> = Some(F::ChildSideEye);
const CHILD_NORMAL: Option<F> = Some(F::ChildNormal);

impl<H: content::Host> PluginBody<H> for Lad {
    fn class_name(&self) -> &str {
        if self.wilough {
            "WiloughDialogue"
        } else {
            "ShilopDialogue"
        }
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![if self.wilough { WILOUGH } else { SHILOP }])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, Lad::new(self.wilough)).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        match args.first().ok_or(Error::Index)? {
            Arg::Npc(n) => *self.id.lock().unwrap() = d::Host::npc_id(host, n)?,
            Arg::Int(v) => *self.id.lock().unwrap() = *v,
            _ => {}
        }
        let p = player_of(this)?;
        match quest(host, &p, QuestCall::Stage)? {
            10 => {
                say(
                    host,
                    this,
                    NEUTRAL,
                    &["Hello there, I've been looking for you."],
                )?;
                this.set_stage(100);
            }
            20 | 30 | 40 | 50 => {
                say(host, this, THINKING, &["Where did you say you saw Fluffs?"])?;
                this.set_stage(130);
            }
            _ => {
                say(host, this, NEUTRAL, &["Hello again."])?;
                this.set_stage(0);
            }
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let p = player_of(this)?;
        // `final Quest quest = player.getQuestRepository().getQuest(...)`.
        gc::quest_get(host, &p)?;
        let id = self.id();
        let next = |stage: i32| this.set_stage(stage);
        match this.stage() {
            0 => {
                let l = ["You think you're tough do you?"];
                npc_id(host, this, id, Some(F::ChildAngry), &l)?;
                next(1);
            }
            1 => {
                say(host, this, THINKING, &["Pardon?"])?;
                next(2);
            }
            2 => {
                npc_id(
                    host,
                    this,
                    id,
                    Some(F::ChildAngry),
                    &["I can beat anyone up!"],
                )?;
                next(3);
            }
            3 => {
                let other = if self.wilough { SHILOP } else { WILOUGH };
                npc_id(
                    host,
                    this,
                    other,
                    Some(F::ChildAngry),
                    &["He can you know!"],
                )?;
                next(4);
            }
            4 => {
                say(host, this, THINKING, &["Really?"])?;
                next(5);
            }
            5 => {
                let l = [
                    "The boy begins to jump around with his fists up.",
                    "You wonder what sort of desperado he'll grow up to be.",
                ];
                message(host, this, &l)?;
                next(6);
            }
            6 | 117 | 123 | 131 => this.end(host)?,
            100 => {
                let l = ["I didn't mean to take it! I just forgot to pay."];
                npc_id(host, this, id, Some(F::ChildSurprised), &l)?;
                next(101);
            }
            101 => {
                let l = ["What? I'm trying to help your mum find Fluffs."];
                say(host, this, THINKING, &l)?;
                next(102);
            }
            102 => {
                let l: &[&str] = if self.wilough {
                    &[
                        "Ohh...well, in that case I might be able to help. Fluffs",
                        "followed me to my super secret hideout, I haven't seen",
                        "her since. She's probably off eating small creatures",
                        "somewhere.",
                    ]
                } else {
                    &[
                        "I might be able to help. Fluffs followed me to our secret",
                        "play area and I haven't seen her since.",
                    ]
                };
                npc_id(host, this, self.brother(), SIDE_EYE, l)?;
                next(103);
            }
            103 => {
                let l: &[&str] = if self.wilough {
                    &[
                        "Where is this secret hideout? I really need to find that",
                        "cat for your mum.",
                    ]
                } else {
                    &["Where is this play area?"]
                };
                say(host, this, THINKING, l)?;
                next(104);
            }
            104 => {
                let l = ["If I told you that, it wouldn't be a secret."];
                npc_id(host, this, self.brother(), SIDE_EYE, &l)?;
                next(105);
            }
            105 => {
                say(host, this, NEUTRAL, &["What will make you tell me?"])?;
                next(106);
            }
            106 => {
                let l = ["Well...now you ask, I am a bit short on cash."];
                npc_id(host, this, self.brother(), Some(F::ChildSuspicious), &l)?;
                next(107);
            }
            107 => {
                say(host, this, NEUTRAL, &["How much?"])?;
                next(108);
            }
            108 => {
                npc_id(host, this, self.brother(), SIDE_EYE, &["10 coins."])?;
                next(109);
            }
            109 => {
                npc_id(
                    host,
                    this,
                    self.later(),
                    Some(F::ChildSurprised),
                    &["10 coins?!"],
                )?;
                next(110);
            }
            110 => {
                npc_id(
                    host,
                    this,
                    self.later(),
                    CHILD_NORMAL,
                    &["I'll handle this."],
                )?;
                next(111);
            }
            111 => {
                let l = ["100 coins should cover it."];
                npc_id(host, this, self.later(), Some(F::ChildFriendly), &l)?;
                next(112);
            }
            112 => {
                let l = ["100 coins! Why should I pay you?"];
                say(host, this, Some(F::Angry), &l)?;
                next(113);
            }
            113 => {
                let l = [
                    "You shouldn't, but we won't help otherwise. We never",
                    "liked that cat anyway, so what do you say?",
                ];
                npc_id(host, this, self.later(), CHILD_NORMAL, &l)?;
                next(114);
            }
            114 => {
                select(
                    host,
                    this,
                    &["I'm not paying you a penny.", "Okay then, I'll pay."],
                )?;
                next(115);
            }
            115 => match button {
                1 => {
                    say(host, this, Some(F::Angry), &["I'm not paying you a penny."])?;
                    next(116);
                }
                2 => {
                    say(host, this, NEUTRAL, &["Okay then, I'll pay."])?;
                    next(118);
                }
                _ => {}
            },
            116 => {
                let l = ["Okay then, I'll find another way to make money."];
                npc_id(host, this, self.later(), SIDE_EYE, &l)?;
                next(117);
            }
            118 => {
                let coins = item(host, COINS, 100)?;
                let sorry = ["Sorry, I don't seem to have enough coins."];
                let inventory = Container::Inventory;
                if !content::Services::container_contains_item(host, &p, inventory, &coins)? {
                    if self.wilough {
                        this.end(host)?;
                    } else {
                        say(host, this, None, &sorry)?;
                        next(117);
                    }
                    return Ok(true);
                }
                if gc::remove(host, &p, &coins)? {
                    let interpreter = this.interpreter().ok_or(Error::Null)?;
                    let l = gc::lines(&["You give the lad 100 coins."]);
                    interpreter.send_item_message(host, &coins, &l)?;
                    if self.wilough {
                        quest(host, &p, QuestCall::SetStage(20))?;
                    }
                    next(119);
                } else {
                    say(host, this, None, &sorry)?;
                    next(117);
                }
                if !self.wilough {
                    quest(host, &p, QuestCall::SetStage(20))?;
                }
            }
            119 => {
                let l = ["There you go, now where did you see Fluffs?"];
                say(host, this, NEUTRAL, &l)?;
                next(120);
            }
            120 => {
                let l = [
                    "We play at an abandoned lumber mill to the north east.",
                    "Just beyond the Jolly Boar Inn. I saw Fluffs running",
                    "around in there.",
                ];
                npc_id(host, this, self.later(), CHILD_NORMAL, &l)?;
                next(121);
            }
            121 => {
                say(host, this, NEUTRAL, &["Anything else?"])?;
                next(122);
            }
            122 => {
                let l = [
                    "Well, you'll have to find the broken fence to get in. I'm",
                    "sure you can manage that.",
                ];
                npc_id(host, this, self.later(), SIDE_EYE, &l)?;
                next(123);
            }
            130 => {
                let l = [
                    "Weren't you listening? I saw the flea bag in the old",
                    "lumber mill just north east of here. Just walk past the",
                    "Jolly Boar Inn and you should find it.",
                ];
                npc_id(host, this, id, SIDE_EYE, &l)?;
                next(131);
            }
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
