//! `NedDialogue` (content/region/misthalin/varrock/quest/dragonslayer/NedDialogue.kt) with the DialogueFiles its
//! topics load: `NedDSDialogue` (Dragon Slayer: Ned hired as the Lady Lumbridge's captain, the map handed over,
//! stage 30) and Prince Ali Rescue's `NedPARDialogue`
//! (content/region/desert/alkharid/quest/princealirescue/NedPARDialogue.kt: the wig from three balls of wool).
//! Ned (743) in Draynor sells rope for 15 coins or makes it from four balls of wool. The Lumbridge diary's
//! `NedDiaryDialogue` (the last topic) is a service of this port's own [`Host`]: the achievement diaries' rewards are
//! not ported, so live it is a named refusal.
//!
//! Checked against fixtures/ned-dialogue (oracle/ned-dialogue), the classes compiled with the original Quest,
//! QuestRepository and DragonSlayer under the quest kit's overlay; docs/dragon-slayer.md has the scope. Quest calls
//! are Rune Mysteries' shared service, the saved quest data world::content::varrock::ds_data's.
//!
//! A quirk kept: NedDSDialogue picks its branch from the saved "ned" attribute at every Continue, and hiring Ned sets
//! it at stage 7 of the unhired branch, so the next Continue runs the hired branch at stage 8, which has no case:
//! nothing more is said (the player talks to Ned again).
use crate::world::{
    content::{
        self, Container,
        java_plugin::lines,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
        taverley::pikkupstix_dialogue,
        varrock::{
            dragon_slayer::{CRANDOR_MAP, DRAGON_SLAYER},
            ds_data,
        },
    },
    dialogue::{
        self as d, Arg, END_DIALOGUE, Error, FacialExpression as F, File, FileBody, NodeHandle,
        Plugin, PluginBody, Result, START_DIALOGUE, Target, Topic, TopicData, text,
    },
};

/// `getIds()`: Ned.
pub const NED: i32 = 743;
/// `Quests.PRINCE_ALI_RESCUE`.
pub const PRINCE_ALI_RESCUE: &str = "PRINCE_ALI_RESCUE";
/// The companion object's `COINS` (15), `ROPE` and `WOOL` (4).
pub const COINS: (i32, i32) = (995, 15);
pub const ROPE: i32 = 954;
pub const WOOL: (i32, i32) = (1759, 4);
/// NedPARDialogue's `WIG_WOOL` (3 balls) and `WIG`.
pub const WIG_WOOL: (i32, i32) = (1759, 3);
pub const WIG: i32 = 2421;
/// NedDSDialogue's `SHIP_DIALOGUE`.
const SHIP_DIALOGUE: i32 = 2000;

/// The call Ned makes that no shared service answers.
pub trait Host: content::Services {
    /// `NedDiaryDialogue.handle(componentID, buttonID)` (the Lumbridge diary's DialogueFile: the achievement
    /// diaries' rewards are not ported).
    fn ned_diary_handle(&mut self, player: &NodeHandle, component: i32, button: i32) -> Result<()>;
}

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.varrock.quest.dragonslayer.NedDialogue",
    topic: "ned-dialogue",
    live: true,
};
/// The scanned class whose `newInstance` registers [`PORT`]'s class
/// (ClassScanner.definePlugin): DragonSlayer's `definePlugins(...)`.
pub const DEFINED_BY: &str = "content.region.misthalin.varrock.quest.dragonslayer.DragonSlayer";

/// `NedDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(NedDialogue)
}

fn player_of<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(Error::Null)
}
fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.npc_lines(host, &lines(l))?;
    Ok(())
}
fn say<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.player_lines(host, &lines(l))?;
    Ok(())
}
fn message<H: content::Host>(host: &mut H, p: &NodeHandle, m: &str) -> Result<()> {
    let dispatch = d::Host::dispatch(host, p)?;
    crate::world::dialogue_dsl::Host::dispatch_message(host, dispatch, m.encode_utf16().collect())
}
fn add_or_drop<H: content::Host>(host: &mut H, p: &NodeHandle, item: &H::Item) -> Result<()> {
    if !content::Services::container_add(host, p, Container::Inventory, item)? {
        pikkupstix_dialogue::Host::ground_create_player(host, p, item)?;
    }
    Ok(())
}
fn constant<H: content::Host>(host: &mut H, (id, amount): (i32, i32)) -> Result<H::Item> {
    content::lumbridge::tutors::Host::constant_item(host, id, amount)
}
fn topic<H: content::Host>(message: &str, to: Target<H>, show: Option<bool>) -> Topic<H> {
    Topic::new(TopicData {
        expr: F::Asking,
        text: text(message),
        to_stage: to,
        skip_player: false,
        show_condition: show,
    })
}

/// `NedDialogue`.
pub struct NedDialogue;

impl<H: content::Host> PluginBody<H> for NedDialogue {
    fn class_name(&self) -> &str {
        "NedDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![NED])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, NedDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        // `npc = args[0] as NPC`: a null argument fails the Kotlin cast.
        match args.first().ok_or(Error::Index)? {
            Arg::Npc(npc) => this.set_npc(Some(npc.clone())),
            Arg::Null => return Err(Error::Null),
            _ => return Err(Error::Cast),
        }
        let l = [
            "Why, hello there, lad. Me friends call me Ned. I was a",
            "man of the sea, but it's past me now. Could I be",
            "making or selling you some rope?",
        ];
        npc(host, this, &l)?;
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let next = |s: i32| this.set_stage(s);
        match this.stage() {
            0 => {
                let p = player_of(this)?;
                let ds = quest_value(host, &p, DRAGON_SLAYER, QuestCall::RepositoryStage)?;
                let par = quest_value(host, &p, PRINCE_ALI_RESCUE, QuestCall::RepositoryStage)?;
                // NedPARDialogue's properties, made with the file.
                let wig_wool = crate::world::dialogue_dsl::Host::new_item_amount(
                    host, WIG_WOOL.0, WIG_WOOL.1,
                )?;
                let wig = crate::world::dialogue_dsl::Host::new_item_amount(host, WIG, 1)?;
                let topics = [
                    topic(
                        "I'd like to talk about Dragon Slayer.",
                        Target::File(File::new(NedDSDialogue { quest_stage: ds })),
                        Some(ds == 20 || ds == 30),
                    ),
                    topic(
                        "I'd like to talk about Prince Ali Rescue.",
                        Target::File(File::new(NedPARDialogue::<H> {
                            _quest_stage: par,
                            wig_wool,
                            wig,
                        })),
                        Some(matches!(par, 20 | 30 | 40 | 50)),
                    ),
                    topic("Yes, I would like some rope.", Target::Stage(10), None),
                    topic(
                        "No thanks Ned, I don't need any.",
                        Target::Stage(END_DIALOGUE),
                        None,
                    ),
                    topic(
                        "I'd like to ask about my Achievement Diary.",
                        Target::File(File::new(NedDiaryDialogue)),
                        None,
                    ),
                ];
                this.show_topics(host, &topics)?;
            }
            10 => {
                let l = [
                    "Well, I can sell you some rope for 15 coins. Or I can",
                    "be making you some if you gets me 4 balls of wool. I",
                    "strands them together I does, makes em strong.",
                ];
                npc(host, this, &l)?;
                next(11);
            }
            11 => {
                say(host, this, &["You make rope from wool?"])?;
                next(12);
            }
            12 => {
                npc(host, this, &["Of course you can!"])?;
                next(13);
            }
            13 => {
                say(host, this, &["I thought you needed hemp or jute."])?;
                next(14);
            }
            14 => {
                npc(host, this, &["Do you want some rope or not?"])?;
                next(15);
            }
            15 => {
                let p = player_of(this)?;
                let wool = constant(host, WOOL)?;
                if !content::Services::container_contains_item(
                    host,
                    &p,
                    Container::Inventory,
                    &wool,
                )? {
                    let o = [
                        "Okay, please sell me some rope.",
                        "That's a little more than I want to pay.",
                        "I will go and get some wool.",
                    ];
                    this.options(host, &lines(&o))?;
                    next(16);
                } else {
                    let o = [
                        "Okay, please sell me some rope.",
                        "I have some balls of wool. Could you make me some rope?",
                        "That's a little more than I want to pay.",
                    ];
                    this.options(host, &lines(&o))?;
                    next(17);
                }
            }
            17 => match button {
                1 => {
                    say(host, this, &["Okay, please sell me some rope."])?;
                    next(100);
                }
                2 => {
                    let l = ["I have some balls of wool.", "Could you make me some rope?"];
                    say(host, this, &l)?;
                    next(120);
                }
                3 => {
                    say(host, this, &["That's a little more than I want to pay."])?;
                    next(200);
                }
                _ => {}
            },
            16 => match button {
                1 => {
                    say(host, this, &["Okay, please sell me some rope."])?;
                    next(100);
                }
                2 => {
                    say(host, this, &["That's a little more than I want to pay."])?;
                    next(200);
                }
                3 => {
                    say(host, this, &["I will go and get some wool."])?;
                    next(300);
                }
                _ => {}
            },
            40 => match button {
                1 => {
                    say(host, this, &["Ned could you make other things from wool?"])?;
                    next(41);
                }
                2 => {
                    say(host, this, &["Yes, I would like some rope."])?;
                    next(10);
                }
                3 => {
                    say(host, this, &["No thanks Ned, I don't need any."])?;
                    next(20);
                }
                _ => {}
            },
            100 => {
                // `settings!!.name`.
                let name = host.settings_name()?.ok_or(Error::Null)?;
                let mut line = text("There you go, finest rope in ");
                line.extend(name);
                line.extend(text("."));
                this.npc_lines(host, &d::Lines::new(vec![Some(line)]))?;
                next(101);
            }
            101 => {
                let interpreter = this.interpreter().ok_or(Error::Null)?;
                let l = ["You hand Ned 15 coins. Ned gives you a coil of rope."];
                interpreter.send_dialogue(host, Some(&lines(&l)))?;
                next(102);
            }
            102 => {
                let p = player_of(this)?;
                let coins = constant(host, COINS)?;
                if content::Services::container_remove(host, &p, Container::Inventory, &coins)? {
                    let rope = constant(host, (ROPE, 1))?;
                    add_or_drop(host, &p, &rope)?;
                } else {
                    message(host, &p, "You don't have enough coins to pay for rope.")?;
                }
                this.end(host)?;
            }
            120 => {
                content::java_plugin::npc(host, this, None, &lines(&["Sure I can."]))?;
                next(121);
            }
            121 => {
                let interpreter = this.interpreter().ok_or(Error::Null)?;
                let l = ["You hand over 4 balls of wool. Ned gives you a coil of rope."];
                interpreter.send_dialogue(host, Some(&lines(&l)))?;
                next(122);
            }
            122 => {
                let p = player_of(this)?;
                let wool = constant(host, WOOL)?;
                if content::Services::container_remove(host, &p, Container::Inventory, &wool)? {
                    let rope = constant(host, (ROPE, 1))?;
                    content::Services::container_add(host, &p, Container::Inventory, &rope)?;
                }
                this.end(host)?;
            }
            200 => {
                let l = [
                    "Well, if you ever need rope that's the price. Sorry.",
                    "An old sailor needs money for a little drop o' rum.",
                ];
                npc(host, this, &l)?;
                next(201);
            }
            300 => {
                let l = [
                    "Aye, you do that. Remember, it takes 4 balls of wool to",
                    "make strong rope.",
                ];
                npc(host, this, &l)?;
                next(301);
            }
            20 => {
                let l = [
                    "Well, old Neddy is always here if you do. Tell your",
                    "friends. I can always be using the business.",
                ];
                npc(host, this, &l)?;
                next(21);
            }
            201 | 301 | 21 => this.end(host)?,
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// `stage++` on a file.
fn file_next<H: content::Host>(host: &mut H, this: &File<H>) -> Result<()> {
    let stage = this.stage(host)?;
    this.set_stage(host, stage + 1)
}
fn file_npc<H: content::Host>(host: &mut H, this: &File<H>, l: &[&str]) -> Result<()> {
    this.npc_lines(host, &lines(l))?;
    Ok(())
}
fn file_say<H: content::Host>(host: &mut H, this: &File<H>, l: &[&str]) -> Result<()> {
    this.player_lines(host, &lines(l))?;
    Ok(())
}
fn file_plain<H: content::Host>(host: &mut H, this: &File<H>, l: &[&str]) -> Result<()> {
    let interpreter = this.interpreter().ok_or(Error::Null)?;
    interpreter.send_dialogue(host, Some(&lines(l)))?;
    Ok(())
}

/// `NedDSDialogue(questStage)`.
pub struct NedDSDialogue {
    pub quest_stage: i32,
}

impl NedDSDialogue {
    fn ship<H: content::Host>(&self, host: &mut H, this: &File<H>, p: &NodeHandle) -> Result<()> {
        match this.stage(host)? {
            SHIP_DIALOGUE => {
                if ds_data::Host::ds_attribute(host, p, "ship")? {
                    file_say(host, this, &["It's the Lady Lumbridge, in Port Sarim."])?;
                    file_next(host, this)?;
                } else {
                    file_say(host, this, &["I'm still looking..."])?;
                    this.set_stage(host, END_DIALOGUE)?;
                }
            }
            2001 => {
                let l = [
                    "That old pile of junk? Last I heard, she wasn't",
                    "seaworthy.",
                ];
                file_npc(host, this, &l)?;
                file_next(host, this)?;
            }
            2002 => {
                if ds_data::Host::ds_attribute(host, p, "repaired")? {
                    file_say(host, this, &["I fixed her up!"])?;
                    let stage = this.stage(host)?;
                    this.set_stage(host, stage + 1)?;
                } else {
                    file_say(host, this, &["Oh, I better go inspect her."])?;
                    this.set_stage(host, END_DIALOGUE)?;
                }
            }
            2003 => {
                file_npc(host, this, &["You did? Excellent!"])?;
                file_next(host, this)?;
            }
            2004 => {
                file_npc(
                    host,
                    this,
                    &["Just show me the map and we can get ready to go!"],
                )?;
                file_next(host, this)?;
            }
            2005 => {
                let map = constant(host, (CRANDOR_MAP, 1))?;
                if content::Services::container_contains_item(host, p, Container::Inventory, &map)?
                {
                    file_say(host, this, &["Here you go."])?;
                    file_next(host, this)?;
                } else {
                    message(host, p, "You don't have the map to Crandor.")?;
                    this.set_stage(host, END_DIALOGUE)?;
                }
            }
            2006 => {
                let map = constant(host, (CRANDOR_MAP, 1))?;
                if content::Services::container_remove(host, p, Container::Inventory, &map)? {
                    let interpreter = this.interpreter().ok_or(Error::Null)?;
                    let l = ["You hand the map to Ned."];
                    interpreter.send_item_message_id(host, CRANDOR_MAP, &lines(&l))?;
                    quest_value(host, p, DRAGON_SLAYER, QuestCall::SetStage(30))?;
                    file_next(host, this)?;
                } else {
                    this.set_stage(host, END_DIALOGUE)?;
                }
            }
            2007 => {
                file_npc(host, this, &["Excellent! I'll meet you at the ship, then."])?;
                this.set_stage(host, END_DIALOGUE)?;
            }
            _ => {}
        }
        Ok(())
    }
}

impl<H: content::Host> FileBody<H> for NedDSDialogue {
    fn class_name(&self) -> &str {
        "NedDSDialogue"
    }
    fn handle(&self, host: &mut H, this: &File<H>, _: i32, _: i32) -> Result<()> {
        let p = this.player().ok_or(Error::Null)?;
        if this.stage(host)? >= SHIP_DIALOGUE {
            return self.ship(host, this, &p);
        }
        let hired = self.quest_stage == 20 && ds_data::Host::ds_attribute(host, &p, "ned")?;
        if hired {
            match this.stage(host)? {
                START_DIALOGUE => {
                    file_say(host, this, &["Will you take me to Crandor now, then?"])?;
                    file_next(host, this)?;
                }
                1 => {
                    let l = ["I Said I would and old Ned is a man of his word!"];
                    file_npc(host, this, &l)?;
                    file_next(host, this)?;
                }
                2 => {
                    file_npc(host, this, &["So, where's your ship?"])?;
                    this.set_stage(host, SHIP_DIALOGUE)?;
                }
                _ => {}
            }
        } else if self.quest_stage == 20 {
            let lines_at = |s: i32| -> Option<(bool, &'static [&'static str])> {
                Some(match s {
                    START_DIALOGUE => (false, &["You're a sailor? Could you take me to Crandor?"]),
                    1 => (
                        true,
                        &[
                            "Well, I was a sailor. I've not been able to get work at",
                            "sea these days, though. They say I'm too old.",
                        ],
                    ),
                    2 => (true, &["Sorry, where was it you said you wanted to go?"]),
                    3 => (false, &["To the island of Crandor."]),
                    4 => (true, &["Crandor? You've got to be out of your mind!"]),
                    5 => (
                        true,
                        &[
                            "But... It would be a chance to sail a ship once more.",
                            "I'd sail anywhere if it was a chance to sail again.",
                        ],
                    ),
                    6 => (
                        true,
                        &[
                            "Then again, no captain in his right mind would sail to",
                            "that island...",
                        ],
                    ),
                    _ => return None,
                })
            };
            match this.stage(host)? {
                7 => {
                    file_npc(host, this, &["Ah, you only live once! I'll do it!"])?;
                    ds_data::Host::set_ds_attribute(host, &p, "ned", true)?;
                    file_next(host, this)?;
                }
                8 => {
                    file_npc(host, this, &["So, where's your ship?"])?;
                    this.set_stage(host, SHIP_DIALOGUE)?;
                }
                s => {
                    if let Some((by_ned, l)) = lines_at(s) {
                        if by_ned {
                            file_npc(host, this, l)?;
                        } else {
                            file_say(host, this, l)?;
                        }
                        file_next(host, this)?;
                    }
                }
            }
        } else if self.quest_stage == 30 {
            match this.stage(host)? {
                START_DIALOGUE => {
                    file_say(host, this, &["So will you take me to Crandor now then?"])?;
                    file_next(host, this)?;
                }
                1 => {
                    let l = [
                        "I Said I would and old Ned is a man of his word! I'll",
                        "meet you on board the Lady Lumbridge in Port Sarim.",
                    ];
                    file_npc(host, this, &l)?;
                    this.set_stage(host, END_DIALOGUE)?;
                }
                _ => {}
            }
        }
        Ok(())
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

const STAGE_KNIT_SWEATER: i32 = 10;
const STAGE_KNIT_WIG: i32 = 20;
const STAGE_REPAIR_HOLES: i32 = 30;

/// `NedPARDialogue(questStage)` with its `WIG_WOOL` and `WIG` properties.
pub struct NedPARDialogue<H: content::Host> {
    pub _quest_stage: i32,
    pub wig_wool: H::Item,
    pub wig: H::Item,
}

impl<H: content::Host> FileBody<H> for NedPARDialogue<H> {
    fn class_name(&self) -> &str {
        "NedPARDialogue"
    }
    fn handle(&self, host: &mut H, this: &File<H>, _: i32, button: i32) -> Result<()> {
        let end = |host: &mut H| this.set_stage(host, END_DIALOGUE);
        match this.stage(host)? {
            START_DIALOGUE => {
                let o = [
                    "Ned, could you make other things from wool?",
                    "Yes, I would like some rope.",
                    "No thanks, Ned, I don't need any.",
                ];
                this.options(host, &lines(&o), None)?;
                file_next(host, this)?;
            }
            1 => match button {
                1 => {
                    file_say(host, this, &["Ned could you make other things from wool?"])?;
                    file_next(host, this)?;
                }
                2 => {
                    file_say(host, this, &["Yes, I would like some rope."])?;
                    this.return_at_stage(10)?;
                }
                3 => {
                    file_say(host, this, &["No thanks Ned, I don't need any."])?;
                    end(host)?;
                }
                _ => {}
            },
            2 => {
                file_npc(host, this, &["I am sure I can. What are you thinking of?"])?;
                file_next(host, this)?;
            }
            3 => {
                let o = [
                    "Could you knit me a sweater?",
                    "How about some sort of wig?",
                    "Could you repair the arrow holes in the back of my shirt?",
                ];
                this.options(host, &lines(&o), None)?;
                file_next(host, this)?;
            }
            4 => match button {
                1 => {
                    file_say(host, this, &["Could you knit me a sweater?"])?;
                    this.set_stage(host, STAGE_KNIT_SWEATER)?;
                }
                2 => {
                    file_say(host, this, &["How about some sort of wig?"])?;
                    this.set_stage(host, STAGE_KNIT_WIG)?;
                }
                3 => {
                    let l = [
                        "Could you repair the arrow holes in the",
                        "back of my shirt?",
                    ];
                    file_say(host, this, &l)?;
                    this.set_stage(host, STAGE_REPAIR_HOLES)?;
                }
                _ => {}
            },
            STAGE_KNIT_SWEATER => {
                let l = [
                    "Do I look like a member of a sewing circle?",
                    "Be off wi' you. I have fought monsters.",
                    "that would turn your hair blue.",
                ];
                file_npc(host, this, &l)?;
                file_next(host, this)?;
            }
            11 => {
                let l = [
                    "I dont't need to be laughted at just 'cos I am getting",
                    "a bit old.",
                ];
                file_npc(host, this, &l)?;
                end(host)?;
            }
            STAGE_KNIT_WIG => {
                let l = [
                    "Well... That's an interesting thought. Yes, I think I",
                    "could do something. Give me 3 balls of wool and I",
                    "might be able to do it.",
                ];
                file_npc(host, this, &l)?;
                file_next(host, this)?;
            }
            21 => {
                let o = [
                    "I have that now. Please, make me a wig.",
                    "I will come back when I need you to make me one.",
                ];
                this.options(host, &lines(&o), None)?;
                file_next(host, this)?;
            }
            22 => match button {
                1 => {
                    file_say(host, this, &["I have that now. Please, make me a wig."])?;
                    file_next(host, this)?;
                }
                2 => {
                    let l = ["I will come back when I need you to make me one."];
                    file_say(host, this, &l)?;
                    end(host)?;
                }
                _ => {}
            },
            23 => {
                let p = this.player().ok_or(Error::Null)?;
                let inv = Container::Inventory;
                if !content::Services::container_contains_item(host, &p, inv, &self.wig_wool)? {
                    file_say(host, this, &["Oh, I seem to have forgotten my wool."])?;
                    end(host)?;
                } else {
                    file_npc(host, this, &["Okay, I will have a go."])?;
                    file_next(host, this)?;
                }
            }
            24 => {
                let l = [
                    "You hand Ned 3 balls of wool. Ned works with the wool",
                    "His hands move with a speed you couldn't imagine.",
                ];
                file_plain(host, this, &l)?;
                file_next(host, this)?;
            }
            25 => {
                let p = this.player().ok_or(Error::Null)?;
                let inv = Container::Inventory;
                if content::Services::container_remove(host, &p, inv, &self.wig_wool)? {
                    add_or_drop(host, &p, &self.wig)?;
                }
                let l = [
                    "Here you go, how's that for a quick effort?",
                    "Not bad I think!",
                ];
                file_npc(host, this, &l)?;
                file_next(host, this)?;
            }
            26 => {
                file_plain(host, this, &["Ned gives you a pretty good wig."])?;
                file_next(host, this)?;
            }
            27 => {
                let l = ["Thanks Ned, there's more to you than meets the eye."];
                file_say(host, this, &l)?;
                end(host)?;
            }
            STAGE_REPAIR_HOLES => {
                file_plain(
                    host,
                    this,
                    &["Ned pulls out a nettle and attacks your shirt."],
                )?;
                file_next(host, this)?;
            }
            31 => {
                file_npc(host, this, &["There you go, good as new."])?;
                end(host)?;
            }
            _ => {}
        }
        Ok(())
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// `NedDiaryDialogue()` (content/region/misthalin/lumbridge/diary/NedDiaryDialogue.kt): its handle is this port's
/// [`Host::ned_diary_handle`].
pub struct NedDiaryDialogue;

impl<H: content::Host> FileBody<H> for NedDiaryDialogue {
    fn class_name(&self) -> &str {
        "NedDiaryDialogue"
    }
    fn handle(&self, host: &mut H, this: &File<H>, component: i32, button: i32) -> Result<()> {
        let p = this.player().ok_or(Error::Null)?;
        Host::ned_diary_handle(host, &p, component, button)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
