//! `FredTheFarmerDialogue` (content/region/misthalin/lumbridge/dialogue/FredTheFarmerDialogue.kt)
//! and the Sheep Shearer file it opens, `SSFredTheFarmerDialogue`
//! (content/region/misthalin/lumbridge/quest/sheepshearer/SSFredTheFarmerDialogue.kt).
//! Fred the Farmer (758), north-west of Lumbridge: he starts Sheep Shearer
//! (`startQuest`, stage 10), takes the balls of wool a few at a time
//! (`SheepShearer.deliverBallsOfWool`, the saved count) and, once twenty
//! are in, sets stage 90 and finishes the quest (`finishQuest`). He tells
//! of The Thing, and a player who sheared the penguin sheep can tell him
//! what it is.
//!
//! Checked against fixtures/fred-the-farmer-dialogue
//! (oracle/fred-the-farmer-dialogue), which compiles both classes with the
//! original SheepShearer, Quest and QuestRepository under the quest kit's
//! overlay; docs/sheep-shearer.md has the scope. Quest calls are Rune
//! Mysteries' shared service; everything else is a shared service.
use super::rune_mysteries::{QuestCall, quest_value};
use super::sheep_shearer::{ATTR_DELIVERED, ATTR_PENGUIN, BALL_OF_WOOL, SHEARS, WOOL};
use crate::world::{
    content::{self, Attr, burthorpe::files as f, everyday},
    dialogue::{
        self as d, Arg, END_DIALOGUE, Error, FacialExpression as F, File, FileBody, NodeHandle,
        Plugin, PluginBody, Result, START_DIALOGUE, Target, Topic, TopicData, text,
    },
    dialogue_dsl::{Dialogue, api},
};

/// `getIds()`: Fred the Farmer.
pub const FRED: i32 = 758;
/// `Quests.SHEEP_SHEARER`.
pub const SHEEP_SHEARER: &str = "SHEEP_SHEARER";

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.lumbridge.dialogue.FredTheFarmerDialogue",
    topic: "fred-the-farmer-dialogue",
    live: true,
};

/// `FredTheFarmerDialogue`, the registered prototype (ClassScanner: `FredTheFarmerDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(FredTheFarmerDialogue)
}

/// `getQuestStage(player, Quests.SHEEP_SHEARER)`.
fn stage_of<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<i32> {
    quest_value(host, p, SHEEP_SHEARER, QuestCall::ApiStage)
}

/// `openDialogue(player, SSFredTheFarmerDialogue(getQuestStage(...)), npc)`.
fn open_file<H: content::Host>(host: &mut H, this: &Plugin<H>) -> Result<()> {
    let p = this.player().ok_or(Error::Null)?;
    let quest_stage = stage_of(host, &p)?;
    let npc = this.npc().ok_or(Error::Null)?;
    let file = File::new(SSFredTheFarmerDialogue { quest_stage });
    api::open_dialogue(host, &p, &Dialogue::File(file), &[Arg::Npc(npc)])?;
    Ok(())
}

/// `Topic(expression, text, stage)` or, with a condition, `IfTopic`.
fn topic<H: d::Host>(expr: F, message: &str, stage: i32, show: Option<bool>) -> Topic<H> {
    Topic::new(TopicData {
        expr,
        text: text(message),
        to_stage: Target::Stage(stage),
        skip_player: false,
        show_condition: show,
    })
}

/// `FredTheFarmerDialogue`.
pub struct FredTheFarmerDialogue;
impl<H: content::Host> PluginBody<H> for FredTheFarmerDialogue {
    fn class_name(&self) -> &str {
        "FredTheFarmerDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![FRED])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        // No override: DialoguePlugin's reflective newInstance.
        content::ardougne::pc::new_instance(host, player, FredTheFarmerDialogue)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        // `npc = args[0] as NPC`: a null argument fails the Kotlin cast.
        match args.first().ok_or(Error::Index)? {
            Arg::Npc(npc) => this.set_npc(Some(npc.clone())),
            Arg::Null => return Err(Error::Null),
            _ => return Err(Error::Cast),
        }
        let p = this.player().ok_or(Error::Null)?;
        if (1..=99).contains(&stage_of(host, &p)?) {
            open_file(host, this)?;
        } else {
            let l = content::java_plugin::lines(&[
                "What are you doing on my land? You're not the one",
                "who keeps leaving all my gates open and letting out all",
                "my sheep are you?",
            ]);
            this.npc_expr(host, Some(F::Angry), &l)?;
            this.set_stage(START_DIALOGUE);
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        match this.stage() {
            START_DIALOGUE => {
                let p = this.player().ok_or(Error::Null)?;
                let fresh = stage_of(host, &p)? == 0;
                let t = [
                    topic(F::Neutral, "I'm looking for a quest.", 1000, Some(fresh)),
                    topic(
                        F::HalfGuilty,
                        "I'm looking for something to kill.",
                        100,
                        None,
                    ),
                    topic(F::HalfGuilty, "I'm lost.", 200, None),
                ];
                this.show_topics(host, &t)?;
            }
            100 => {
                let l = content::java_plugin::lines(&[
                    "What, on my land? Leave my livestock alone you",
                    "scoundrel!",
                ]);
                this.npc_expr(host, Some(F::HalfGuilty), &l)?;
                this.set_stage(END_DIALOGUE);
            }
            200 => {
                let l = content::java_plugin::lines(&[
                    "How can you be lost? Just follow the road east and",
                    "south. You'll end up in Lumbridge fairly quickly.",
                ]);
                this.npc_expr(host, Some(F::HalfGuilty), &l)?;
                this.set_stage(END_DIALOGUE);
            }
            1000 => open_file(host, this)?,
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// `SheepShearer.getBallsOfWoolDelivered(player)`.
fn delivered<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<i32> {
    everyday::get_attribute_int(host, p, ATTR_DELIVERED, 0)
}
/// `SheepShearer.getBallsOfWoolRequired(player)`.
fn required<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<i32> {
    Ok(20i32.wrapping_sub(delivered(host, p)?))
}
/// `SheepShearer.deliverBallsOfWool(player)`: the balls held, up to the
/// number still required, removed and added to the saved count (read
/// again); 0 when the removal fails.
fn deliver<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<i32> {
    let required = required(host, p)?;
    let amount = required.min(content::Services::api_amount_in_inventory(
        host,
        p,
        BALL_OF_WOOL,
    )?);
    if f::take(host, p, BALL_OF_WOOL, Some(amount))? {
        let total = delivered(host, p)?.wrapping_add(amount);
        content::Services::api_set_attribute(host, p, ATTR_DELIVERED, Attr::Int(total))?;
        return Ok(amount);
    }
    Ok(0)
}

/// `options(...)` of the file.
fn options<H: content::Host>(host: &mut H, this: &File<H>, l: &[&str]) -> Result<()> {
    this.options(host, &content::java_plugin::lines(l), None)
}

/// `SSFredTheFarmerDialogue(questStage)`.
pub struct SSFredTheFarmerDialogue {
    pub quest_stage: i32,
}

/// The file's stage constants.
const BEGIN_QUEST: i32 = 1000;
const PENGUIN_SHEEP_SHEARED: i32 = 3000;
const CANT_SPIN_WOOL: i32 = 20000;
const CAN_SPIN_WOOL: i32 = 20100;
const DELIVER_BALLS_OF_WOOL: i32 = 30000;
const FINISH_QUEST: i32 = 30301;

impl<H: content::Host> FileBody<H> for SSFredTheFarmerDialogue {
    fn class_name(&self) -> &str {
        "SSFredTheFarmerDialogue"
    }
    fn handle(&self, host: &mut H, this: &File<H>, _: i32, button: i32) -> Result<()> {
        let p = f::player_of(this)?;
        // `x.also { stage = n }`: the line, then the stage.
        let npc = |host: &mut H, x: F, l: &[&str], to: i32| -> Result<()> {
            f::npc(host, this, x, l)?;
            f::goto(host, this, to)
        };
        let player = |host: &mut H, x: F, l: &[&str], to: i32| -> Result<()> {
            f::player(host, this, x, l)?;
            f::goto(host, this, to)
        };
        let stage = this.stage(host)?;
        match stage {
            START_DIALOGUE => {
                if self.quest_stage == 10 {
                    if everyday::get_attribute_bool(host, &p, ATTR_PENGUIN, false)? {
                        let l = ["What are you doing on my land?"];
                        npc(host, F::Angry, &l, PENGUIN_SHEEP_SHEARED)?;
                    } else {
                        let l = ["How are you doing getting those balls of wool?"];
                        npc(host, F::Neutral, &l, DELIVER_BALLS_OF_WOOL)?;
                    }
                } else if self.quest_stage == 90 {
                    npc(
                        host,
                        F::Sad,
                        &["I guess I'd better pay you then."],
                        FINISH_QUEST,
                    )?;
                } else {
                    let l = [
                        "You're after a quest, you say? Actually I could do with",
                        "a bit of help.",
                    ];
                    npc(host, F::Neutral, &l, BEGIN_QUEST)?;
                }
            }
            BEGIN_QUEST => {
                let l = [
                    "My sheep are getting mighty woolly. I'd be much",
                    "obliged if you could shear them. And while you're at it",
                    "spin the wool for me too.",
                ];
                f::npc(host, this, F::Neutral, &l)?;
                f::next(host, this)?;
            }
            1001 => {
                let l = [
                    "Yes, that's it. Bring me 20 balls of wool. And I'm sure",
                    "I could sort out some sort of payment. Of course,",
                    "there's the small matter of The Thing.",
                ];
                f::npc(host, this, F::Happy, &l)?;
                f::next(host, this)?;
            }
            1002 => {
                let l = [
                    "Yes okay. I can do that.",
                    "That doesn't sound a very exciting quest.",
                    "What do you mean, The Thing?",
                ];
                options(host, this, &l)?;
                f::next(host, this)?;
            }
            1003 => match button {
                1 => player(host, F::Happy, &["Yes okay. I can do that."], 2000)?,
                2 => {
                    let l = ["That doesn't sound a very exciting quest."];
                    player(host, F::HalfGuilty, &l, 1100)?;
                }
                3 => player(host, F::Asking, &["What do you mean, The Thing?"], 1200)?,
                _ => {}
            },
            1100 => {
                let l = [
                    "Well what do you expect if you ask a farmer for a",
                    "quest?",
                ];
                npc(host, F::HalfGuilty, &l, END_DIALOGUE)?;
            }
            1200 => {
                let l = [
                    "Well now, no one has ever seen The Thing.  That's",
                    "why we call it The Thing, 'cos we don't know what it is.",
                ];
                f::npc(host, this, F::Suspicious, &l)?;
                f::next(host, this)?;
            }
            1201 => {
                let l = [
                    "Some say it's a black hearted shapeshifter, hungering for",
                    "the souls of hard working decent folk like me.  Others",
                    "say it's just a sheep.",
                ];
                f::npc(host, this, F::Scared, &l)?;
                f::next(host, this)?;
            }
            1202 => {
                let l = [
                    "Well I don't have all day to stand around and gossip.",
                    "Are you going to shear my sheep or what!",
                ];
                f::npc(host, this, F::Angry, &l)?;
                f::next(host, this)?;
            }
            1203 => {
                let l = [
                    "Yes okay. I can do that.",
                    "Erm I'm a bit worried about this Thing.",
                ];
                options(host, this, &l)?;
                f::next(host, this)?;
            }
            1204 => match button {
                1 => player(host, F::Happy, &["Yes okay. I can do that."], 2000)?,
                2 => {
                    let l = ["Erm I'm a bit worried about this Thing."];
                    player(host, F::HalfGuilty, &l, 1300)?;
                }
                _ => {}
            },
            1300 => {
                let l = [
                    "I'm sure it's nothing to worry about. Just because",
                    "my last shearer was seen bolting out of the field",
                    "screaming for his life doesn't mean anything.",
                ];
                f::npc(host, this, F::HalfGuilty, &l)?;
                f::next(host, this)?;
            }
            1301 => player(host, F::HalfGuilty, &["I'm not convinced."], END_DIALOGUE)?,
            2000 => {
                quest_value(host, &p, SHEEP_SHEARER, QuestCall::ApiStart)?;
                let l = [
                    "Good! Now one more thing, do you actually know how",
                    "to shear a sheep?",
                ];
                f::npc(host, this, F::Neutral, &l)?;
                f::next(host, this)?;
            }
            2001 => {
                options(
                    host,
                    this,
                    &["Of course!", "Err. No, I don't know actually."],
                )?;
                f::next(host, this)?;
            }
            2002 => match button {
                1 => player(host, F::Happy, &["Of course!"], 2100)?,
                2 => {
                    let l = ["Err. No, I don't know actually."];
                    player(host, F::Neutral, &l, 2200)?;
                }
                _ => {}
            },
            2100 => {
                let l = ["And you know how to spin wool into balls?"];
                f::npc(host, this, F::Neutral, &l)?;
                f::next(host, this)?;
            }
            2101 => {
                let l = [
                    "I'm something of an expert actually!",
                    "I don't know how to spin wool, sorry.",
                ];
                options(host, this, &l)?;
                f::next(host, this)?;
            }
            2102 | 2304 | 2409 => {
                // 2102 lists the expert first; 2304 and 2409 the other way.
                let expert_first = stage == 2102;
                let expert = (button == 1) == expert_first;
                if button == 1 || button == 2 {
                    if expert {
                        let l = ["I'm something of an expert actually!"];
                        player(host, F::Happy, &l, CAN_SPIN_WOOL)?;
                    } else {
                        let l = ["I don't know how to spin wool, sorry."];
                        player(host, F::Neutral, &l, CANT_SPIN_WOOL)?;
                    }
                }
            }
            2200 => {
                if f::held(host, &p, SHEARS, 1)? {
                    let l = [
                        "Well, you're halfway there already! You have a set of",
                        "shears in your inventory. Just use those on a Sheep to",
                        "shear it.",
                    ];
                    npc(host, F::Happy, &l, 2300)?;
                } else {
                    let l = [
                        "Well, first things first, you need a pair of shears, there's",
                        "a pair in the house on the table.",
                    ];
                    npc(host, F::Neutral, &l, 2400)?;
                }
            }
            2300 => {
                f::player(host, this, F::Neutral, &["That's all I have to do?"])?;
                f::next(host, this)?;
            }
            2301 => {
                let l = [
                    "Well once you've collected some wool you'll need to spin",
                    "it into balls.",
                ];
                f::npc(host, this, F::Neutral, &l)?;
                f::next(host, this)?;
            }
            2302 => {
                f::npc(host, this, F::Asking, &["Do you know how to spin wool?"])?;
                f::next(host, this)?;
            }
            2303 | 2408 => {
                let l = [
                    "I don't know how to spin wool, sorry.",
                    "I'm something of an expert actually!",
                ];
                options(host, this, &l)?;
                f::next(host, this)?;
            }
            2400 => {
                let l = [
                    "Or you could buy your own pair from the General",
                    "Store in Lumbridge.",
                ];
                f::npc(host, this, F::Neutral, &l)?;
                f::next(host, this)?;
            }
            2401 => {
                let l = ["To get to Lumbridge travel east on the road outside."];
                f::npc(host, this, F::Neutral, &l)?;
                f::next(host, this)?;
            }
            2402 => {
                let l = [
                    "Once you get some shears use them on the sheep in",
                    "my field.",
                ];
                f::npc(host, this, F::Neutral, &l)?;
                f::next(host, this)?;
            }
            2403 => {
                f::player(host, this, F::Happy, &["Sounds easy!"])?;
                f::next(host, this)?;
            }
            2404 => {
                f::npc(host, this, F::Laugh, &["That's what they all say!"])?;
                f::next(host, this)?;
            }
            2405 => {
                let l = [
                    "Some of the sheep don't like it and will run away from",
                    "you.  Persistence is the key.",
                ];
                f::npc(host, this, F::Neutral, &l)?;
                f::next(host, this)?;
            }
            2406 => {
                let l = [
                    "Once you've collected some wool you can spin it into",
                    "balls.",
                ];
                f::npc(host, this, F::Neutral, &l)?;
                f::next(host, this)?;
            }
            2407 => {
                f::npc(host, this, F::Neutral, &["Do you know how to spin wool?"])?;
                f::next(host, this)?;
            }
            PENGUIN_SHEEP_SHEARED => {
                options(
                    host,
                    this,
                    &["I'm back!", "Fred! Fred! I've seen The Thing!"],
                )?;
                f::next(host, this)?;
            }
            3001 => match button {
                1 => player(host, F::Happy, &["I'm back!"], 3100)?,
                2 => {
                    let l = ["Fred! Fred! I've seen The Thing!"];
                    player(host, F::Amazed, &l, 3200)?;
                }
                _ => {}
            },
            3100 => {
                let l = ["How are you doing getting those balls of wool?"];
                npc(host, F::Neutral, &l, DELIVER_BALLS_OF_WOOL)?;
            }
            3200 => {
                f::npc(host, this, F::Scared, &["You ... you actually saw it?"])?;
                f::next(host, this)?;
            }
            3201 => {
                let name = d::Host::username(host, &p)?.ok_or(Error::Null)?;
                let first = format!(
                    "Run for the hills! {} grab as many chickens as",
                    String::from_utf16_lossy(&name)
                );
                let l = [first.as_str(), "you can!  We have to ..."];
                f::npc(host, this, F::Scared, &l)?;
                f::next(host, this)?;
            }
            3202 => {
                f::player(host, this, F::Amazed, &["Fred!"])?;
                f::next(host, this)?;
            }
            3203 => {
                let l = [
                    "... flee! Oh, woe is me! The shapeshifter is coming!",
                    "We're all ...",
                ];
                f::npc(host, this, F::Scared, &l)?;
                f::next(host, this)?;
            }
            3204 => {
                f::player(host, this, F::Angry, &["FRED!"])?;
                f::next(host, this)?;
            }
            3205 => {
                f::npc(host, this, F::HalfCrying, &["... doomed. What!"])?;
                f::next(host, this)?;
            }
            3206 => {
                let l = ["It's not a shapeshifter or any other kind of monster!"];
                f::player(host, this, F::Neutral, &l)?;
                f::next(host, this)?;
            }
            3207 => {
                f::npc(host, this, F::Asking, &["Well then what is it boy?"])?;
                f::next(host, this)?;
            }
            3208 => {
                let l = [
                    "Well ... it's just two Penguins; Penguins disguised as a",
                    "sheep.",
                ];
                f::player(host, this, F::Thinking, &l)?;
                f::next(host, this)?;
            }
            3209 => {
                f::npc(host, this, F::Thinking, &["..."])?;
                f::next(host, this)?;
            }
            3210 => {
                let l = ["Have you been out in the sun too long?"];
                npc(host, F::Amazed, &l, END_DIALOGUE)?;
            }
            CANT_SPIN_WOOL => {
                f::npc(host, this, F::Neutral, &["Don't worry, it's quite simple!"])?;
                f::next(host, this)?;
            }
            20001 => {
                let l = [
                    "The nearest Spinning Wheel can be found on the first",
                    "floor of Lumbridge Castle.",
                ];
                f::npc(host, this, F::Neutral, &l)?;
                f::next(host, this)?;
            }
            20002 => {
                let l = ["To get to Lumbridge Castle just follow the road east."];
                f::npc(host, this, F::Neutral, &l)?;
                f::next(host, this)?;
            }
            20003 => player(host, F::Happy, &["Thank you!"], END_DIALOGUE)?,
            CAN_SPIN_WOOL => {
                let l = ["Well you can stop grinning and get to work then."];
                f::npc(host, this, F::Neutral, &l)?;
                f::next(host, this)?;
            }
            20101 => npc(
                host,
                F::Angry,
                &["I'm not paying you by the hour!"],
                END_DIALOGUE,
            )?,
            DELIVER_BALLS_OF_WOOL => {
                if f::held(host, &p, BALL_OF_WOOL, 1)? {
                    player(host, F::Happy, &["I have some."], 30100)?;
                } else {
                    let l = ["How many more do I need to give you?"];
                    player(host, F::Asking, &l, 31000)?;
                }
            }
            30100 => {
                f::npc(host, this, F::Neutral, &["Give 'em here then."])?;
                f::next(host, this)?;
            }
            30101 => {
                let given = deliver(host, &p)?;
                if required(host, &p)? == 0 {
                    quest_value(host, &p, SHEEP_SHEARER, QuestCall::ApiSetStage(90))?;
                    player(host, F::Happy, &["That's the last of them."], 30300)?;
                } else {
                    let message = format!("You give Fred {given} balls of wool");
                    f::send_dialogue(host, &p, &message)?;
                    f::goto(host, this, 30200)?;
                }
            }
            30200 => {
                f::player(host, this, F::Neutral, &["That's all I've got so far."])?;
                f::next(host, this)?;
            }
            30201 => {
                let need = required(host, &p)?;
                let l = format!("I need {need} more before I can pay you.");
                f::npc(host, this, F::Neutral, &[l.as_str()])?;
                f::next(host, this)?;
            }
            30202 => player(host, F::Neutral, &["Ok I'll work on it."], END_DIALOGUE)?,
            30300 => {
                f::npc(host, this, F::Sad, &["I guess I'd better pay you then."])?;
                f::next(host, this)?;
            }
            FINISH_QUEST => {
                quest_value(host, &p, SHEEP_SHEARER, QuestCall::ApiFinish)?;
                f::goto(host, this, END_DIALOGUE)?;
            }
            31000 => {
                let need = required(host, &p)?;
                let l = format!("You need to collect {need} more balls of wool.");
                f::npc(host, this, F::Neutral, &[l.as_str()])?;
                f::next(host, this)?;
            }
            31001 => {
                if f::held(host, &p, WOOL, 1)? {
                    let l = [
                        "Well I've got some wool. I've not managed to make it",
                        "into a ball though.",
                    ];
                    player(host, F::Neutral, &l, 31100)?;
                } else {
                    let l = ["I haven't got any at the moment."];
                    player(host, F::HalfGuilty, &l, 31200)?;
                }
            }
            31100 => {
                let l = [
                    "Well go find a spinning wheel then. You can find one",
                    "on the first floor of Lumbridge Castle, just walk east on",
                    "the road outside my house and you'll find Lumbridge.",
                ];
                npc(host, F::Neutral, &l, END_DIALOGUE)?;
            }
            31200 => {
                let l = ["Ah well at least you haven't been eaten."];
                npc(host, F::HalfGuilty, &l, END_DIALOGUE)?;
            }
            _ => {}
        }
        Ok(())
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
