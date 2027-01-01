//! Nature Spirit's dialogue files (content/region/morytania/quest/naturespirit): `NSDrezelDialogue` (NSDrezelDialogue.kt:
//! Drezel at the Paterdomus monument, opened by DrezelMonumentDialogue and by BlessingPulse's stop), and NSListeners.kt's
//! `NSJournalDialogue` (the journal's "read") and `FillimanCompletionDialogue` (the grotto altar's "search" at stage 55).
//! Drezel asks for Filliman (the food and the quest started), hears the sad news (15), blesses the player (35: the
//! lock and BlessingPulse) and sends them off (40 to 45); Filliman's completion locks the player and submits
//! CompleteSpellPulse.
//!
//! Checked against fixtures/nature-spirit-files (oracle/nature-spirit-files); docs/nature-spirit.md has the scope. The
//! pulses are `nature_spirit::Host::ns_submit` (their ticks run in world/live/nature_spirit.rs).
use super::nature_spirit::{self as ns, NATURE_SPIRIT, NsPulse};
use crate::world::{
    content::{
        self,
        burthorpe::files as f,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{self as d, END_DIALOGUE, Error, FacialExpression as F, File, FileBody, Result},
};

/// The package of the three classes.
pub const PACKAGE: &str = "content.region.morytania.quest.naturespirit.";
/// `Items.MEAT_PIE_2327`, `Items.APPLE_PIE_2323`.
pub const MEAT_PIE: i32 = 2327;
pub const APPLE_PIE: i32 = 2323;

/// The three files.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NsFile {
    Drezel,
    Journal,
    Completion,
}

impl NsFile {
    /// The simple class name.
    pub fn class(self) -> &'static str {
        match self {
            NsFile::Drezel => "NSDrezelDialogue",
            NsFile::Journal => "NSJournalDialogue",
            NsFile::Completion => "FillimanCompletionDialogue",
        }
    }
}

/// The file of this simple or full class name; `None` for another class.
pub fn file<H: content::Host>(class: &str) -> Option<File<H>> {
    let name = class.strip_prefix(PACKAGE).unwrap_or(class);
    [NsFile::Drezel, NsFile::Journal, NsFile::Completion]
        .into_iter()
        .find(|f| f.class() == name)
        .map(File::new)
}

/// `NSDrezelDialogue()`.
pub fn drezel<H: content::Host>() -> File<H> {
    File::new(NsFile::Drezel)
}

impl<H: content::Host> FileBody<H> for NsFile {
    fn class_name(&self) -> &str {
        self.class()
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn handle(&self, host: &mut H, this: &File<H>, _: i32, button: i32) -> Result<()> {
        match self {
            NsFile::Drezel => drezel_handle(host, this, button),
            NsFile::Journal => journal(host, this),
            NsFile::Completion => completion(host, this),
        }
    }
}

fn options<H: content::Host>(host: &mut H, this: &File<H>, l: &[&str]) -> Result<()> {
    this.options(host, &content::java_plugin::lines(l), None)
}

fn drezel_handle<H: content::Host>(host: &mut H, this: &File<H>, button: i32) -> Result<()> {
    let npc = |host: &mut H, x: F, m: &str, to: i32| -> Result<()> {
        f::npcl(host, this, x, m)?;
        f::goto(host, this, to)
    };
    let player = |host: &mut H, x: F, m: &str, to: i32| -> Result<()> {
        f::playerl(host, this, x, m)?;
        f::goto(host, this, to)
    };
    let npc_next = |host: &mut H, x: F, m: &str| -> Result<()> {
        f::npcl(host, this, x, m)?;
        f::next(host, this)
    };
    let player_next = |host: &mut H, x: F, m: &str| -> Result<()> {
        f::playerl(host, this, x, m)?;
        f::next(host, this)
    };
    // `questStage = player!!.questRepository.getStage(Quests.NATURE_SPIRIT)`, read at every handle.
    let p = f::player_of(this)?;
    let quest_stage = quest_value(host, &p, NATURE_SPIRIT, QuestCall::RepositoryStage)?;
    if quest_stage <= 5 {
        match this.stage(host)? {
            0 => {
                options(
                    host,
                    this,
                    &[
                        "Sorry, not interested...",
                        "Well, what is it, I may be able to help?",
                    ],
                )?;
                f::next(host, this)?;
            }
            1 => match button {
                1 => player(host, F::Neutral, "Sorry, not interested.", END_DIALOGUE)?,
                2 => player_next(
                    host,
                    F::Friendly,
                    "Well, what is it, I may be able to help?",
                )?,
                _ => {}
            },
            2 => npc_next(
                host,
                F::HalfThinking,
                "There's a man called Filliman who lives in Mort Myre, I wonder if you could look for him? The swamps of Mort Myre are dangerous though, they're infested with Ghasts!",
            )?,
            3 => {
                options(
                    host,
                    this,
                    &[
                        "Who is this Filliman?",
                        "Where's Mort Myre?",
                        "What's a Ghast?",
                        "Yes, I'll go and look for him.",
                        "Sorry, I don't think I can help.",
                    ],
                )?;
                f::next(host, this)?;
            }
            4 => match button {
                1 => {
                    f::npcl(
                        host,
                        this,
                        F::Neutral,
                        "Filliman Tarlock is his full name and he's a Druid. He lives in Mort Myre much like a hermit, but there's many a traveller who he's helped.",
                    )?;
                    // `stage--`.
                    let stage = this.stage(host)?;
                    this.set_stage(host, stage.wrapping_sub(1))?;
                }
                2 => npc(
                    host,
                    F::Neutral,
                    "Mort Myre is a decayed and dangerous swamp to the south. It was once a beautiful forest but has since become filled with vile emanations from within Morytania.",
                    6,
                )?,
                3 => npc(
                    host,
                    F::Neutral,
                    "A Ghast is a poor soul who died in Mort Myre. They're undead of a special class, they're untouchable as far as I'm aware!",
                    5,
                )?,
                4 => player(host, F::Friendly, "Yes, I'll go and look for him.", 10)?,
                5 => player(
                    host,
                    F::Neutral,
                    "Sorry, I don't think I can help.",
                    END_DIALOGUE,
                )?,
                _ => {}
            },
            5 => npc(
                host,
                F::Neutral,
                "Filliman knew how to tackle them, but I've not heard from him in a long time. Ghasts, when they attack, will devour any food you have. If you have no food, they'll draw their nourishment from you!",
                3,
            )?,
            6 => npc(
                host,
                F::Neutral,
                " We put a fence around it to stop unwary travellers going in. Anyone who dies in the swamp is forever cursed to haunt it as a Ghast. Ghasts attack travellers, turning food to rotten filth.",
                3,
            )?,
            10 => npc_next(
                host,
                F::Neutral,
                "That's great, but it is very dangerous. Are you sure you want to do this?",
            )?,
            11 => {
                options(
                    host,
                    this,
                    &["Yes, I'm sure.", "Sorry, I don't think I can help."],
                )?;
                f::next(host, this)?;
            }
            12 => match button {
                1 => player(host, F::Friendly, "Yes, I'm sure.", 20)?,
                2 => player(
                    host,
                    F::Neutral,
                    "Sorry, I don't think I can help.",
                    END_DIALOGUE,
                )?,
                _ => {}
            },
            20 => npc_next(
                host,
                F::Neutral,
                "That's great! Many thanks! Now then, please be aware of the Ghasts, you cannot attack them, only Filliman knew how to take them on.",
            )?,
            21 => npc_next(
                host,
                F::Neutral,
                "Just run from them if you can. If you start to get lost, try to make your way back to the temple.",
            )?,
            22 => {
                f::send_double_item_dialogue(
                    host,
                    &p,
                    MEAT_PIE,
                    APPLE_PIE,
                    "The cleric hands you some food.",
                )?;
                if quest_stage == 0 {
                    for _ in 0..3 {
                        content::Services::api_add_item_or_drop(host, &p, MEAT_PIE, 1)?;
                    }
                    for _ in 0..3 {
                        content::Services::api_add_item_or_drop(host, &p, APPLE_PIE, 1)?;
                    }
                    quest_value(host, &p, NATURE_SPIRIT, QuestCall::SetStage(5))?;
                }
                f::next(host, this)?;
            }
            23 => npc_next(
                host,
                F::Neutral,
                "Please take this food to Filliman, he'll probably appreciate a bit of cooked food. Now, he's never revealed where he lives in the swamps but I guess he'd be to the south, search for him won't you?",
            )?,
            24 => {
                player(
                    host,
                    F::Friendly,
                    "I'll do my very best, don't worry, if he's in there and he's still alive I'll definitely find him.",
                    END_DIALOGUE,
                )?;
                quest_value(host, &p, NATURE_SPIRIT, QuestCall::Start)?;
            }
            _ => {}
        }
    } else if quest_stage == 15 {
        match this.stage(host)? {
            0 => player_next(
                host,
                F::HalfGuilty,
                "I've found Filliman and you should prepare for some sad news.",
            )?,
            1 => npc_next(host, F::HalfGuilty, "You mean... he's dead?")?,
            2 => player_next(
                host,
                F::Neutral,
                "Well, er sort of. I got to his camp and I encountered a spirit of some kind. I don't think it was a Ghast, it tried to communicate with me, but made no sense, it was all 'ooooh' this and 'oooh' that.",
            )?,
            3 => npc_next(
                host,
                F::Neutral,
                "Hmmm, that's very interesting, I seem to remember Father Aereck in Lumbridge and his predecessor Father Urhney having a similar issue. Though this is probably not related to your problem.",
            )?,
            4 => npc(
                host,
                F::Neutral,
                " I will pray that it wasn't the spirit of my friend Filliman, but some lost soul who needs some help. Please do let me know how you get on with it.",
                END_DIALOGUE,
            )?,
            _ => {}
        }
    } else if quest_stage == 35 {
        match this.stage(host)? {
            0 => player_next(
                host,
                F::Friendly,
                "Hello again! I'm helping Filliman, he plans to become a nature spirit. I have a spell to cast but first I need to be blessed. Can you bless me?",
            )?,
            1 => npc_next(host, F::Neutral, "But you haven't sneezed!")?,
            2 => player_next(host, F::Friendly, "You're so funny! But can you bless me?")?,
            3 => npc_next(
                host,
                F::Neutral,
                "Very well my friend, prepare yourself for the blessings of Saradomin. Here we go!",
            )?,
            4 => {
                this.end(host)?;
                ns::Host::ns_lock_all(host, &p)?;
                // BlessingPulse(npc!!, player!!).
                let drezel = this.npc().ok_or(Error::Null)?;
                ns::Host::ns_submit(host, &p, NsPulse::Blessing { drezel })?;
            }
            _ => {}
        }
    } else if quest_stage == 40 {
        npc(
            host,
            F::Neutral,
            "There you go my friend, you're now blessed. It's funny, now I look at you, there seems to be something of the faith about you. Anyway, good luck with your quest!",
            END_DIALOGUE,
        )?;
        quest_value(host, &p, NATURE_SPIRIT, QuestCall::SetStage(45))?;
    } else {
        match this.stage(host)? {
            0 => npc_next(
                host,
                F::Neutral,
                "Hello, friend, how goes your quest with Filliman?",
            )?,
            1 => player_next(host, F::Neutral, "Still working at it.")?,
            2 => npc(
                host,
                F::Neutral,
                "Well enough! Do let me know when something develops!",
                END_DIALOGUE,
            )?,
            _ => {}
        }
    }
    Ok(())
}

/// `dialogue(*splitLines(message))`.
fn dialogue_split<H: content::Host>(host: &mut H, this: &File<H>, message: &str) -> Result<()> {
    let lines = crate::world::plain_dialogue::split_lines(&d::text(message), 54)
        .map_err(|e| Error::Binding(format!("splitLines: {e:?}")))?;
    let lines = d::Lines::new(lines.into_iter().map(Some).collect());
    this.dialogue(host, &lines)
}

fn journal<H: content::Host>(host: &mut H, this: &File<H>) -> Result<()> {
    match this.stage(host)? {
        0 => {
            dialogue_split(
                host,
                this,
                "Most of the writing is pretty uninteresting, but something inside refers to a nature spirit. The requirements for which are,",
            )?;
            f::next(host, this)
        }
        1 => {
            dialogue_split(
                host,
                this,
                "'Something from nature', 'something with faith' and 'something of the spirit-to-become freely given'. It's all pretty vague.",
            )?;
            f::goto(host, this, END_DIALOGUE)
        }
        _ => Ok(()),
    }
}

fn completion<H: content::Host>(host: &mut H, this: &File<H>) -> Result<()> {
    match this.stage(host)? {
        0 => {
            f::npcl(
                host,
                this,
                F::Neutral,
                "Well, hello there again. I was just enjoying the grotto. Many thanks for your help, I couldn't have become a Spirit of nature without you.",
            )?;
            f::next(host, this)
        }
        1 => {
            f::npcl(
                host,
                this,
                F::Neutral,
                "I must complete the transformation now. Just stand there and watch the show, apparently it's quite good!",
            )?;
            f::next(host, this)
        }
        2 => {
            this.end(host)?;
            let p = f::player_of(this)?;
            ns::Host::ns_lock(host, &p, 10)?;
            ns::Host::ns_submit(host, &p, NsPulse::CompleteSpell)
        }
        _ => Ok(()),
    }
}
