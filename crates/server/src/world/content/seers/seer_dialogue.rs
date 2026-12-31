//! `SeerDialogue` (content/region/kandarin/seers/dialogue/SeerDialogue.kt) and the Scorpion Catcher file it opens,
//! `SCSeerDialogue` (content/region/kandarin/quest/scorpioncatcher/SCSeerDialogue.kt). The Seer (388) of Seers'
//! Village: a greeting, then (Scorpion Catcher between stages 1 and 99) the quest topic: at stage 10 the first
//! scorpion's place (stage 20), at stage 20 with the first caught the other two (stage 30); otherwise two sayings. The
//! achievement diary topic opens `SeerDiaryDialogue`, which is not ported (see docs/scorpion-catcher.md).
//!
//! Checked against fixtures/seer-dialogue (oracle/seer-dialogue, over the dialogue kit with the quest kit's overlay,
//! ScorpionCatcher registered and an inert SeerDiaryDialogue stand-in); docs/scorpion-catcher.md has the scope. Every
//! call is a shared service.
use crate::world::content::kandarin::scorpion_catcher::{
    ATTRIBUTE_TAVERLEY, QUEST_STATE_DARK_PLACE, QUEST_STATE_OTHER_SCORPIONS,
    QUEST_STATE_TALK_SEERS, SCORPION_CATCHER,
};
use crate::world::{
    content::{
        self,
        burthorpe::files as f,
        everyday::get_attribute_bool,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{
        self as d, Arg, END_DIALOGUE, Error, FacialExpression as F, File, FileBody, NodeHandle,
        Plugin, PluginBody, Result, START_DIALOGUE, Target, Topic, TopicData, text,
    },
    dialogue_dsl::{Dialogue, api},
};

/// `NPCs.SEER_388`.
pub const SEER: i32 = 388;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.kandarin.seers.dialogue.SeerDialogue",
    topic: "seer-dialogue",
    live: true,
};

/// `SeerDialogue`, the registered prototype (ClassScanner: `SeerDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(SeerDialogue)
}

const OTHER_TOPIC: i32 = 10;
const DIARY: i32 = 20;
const SC_QUEST: i32 = 30;
/// `SeerDialogue.SC_QUEST_HELP`, `SC_QUEST_FRIEND`, `SC_QUEST_OTHER_SCORPIONS`: also SCSeerDialogue's entries.
pub const SC_QUEST_HELP: i32 = 40;
pub const SC_QUEST_FRIEND: i32 = 50;
pub const SC_QUEST_OTHER_SCORPIONS: i32 = 60;
const MANY_GREETINGS: i32 = 70;
const POWER: i32 = 80;

/// `Topic(text, stage[, skipPlayer])` (ASKING).
fn topic<H: d::Host>(message: &str, stage: i32, skip: bool) -> Topic<H> {
    Topic::new(TopicData {
        expr: F::Asking,
        text: text(message),
        to_stage: Target::Stage(stage),
        skip_player: skip,
        show_condition: None,
    })
}

/// `SeerDialogue`.
pub struct SeerDialogue;
impl<H: content::Host> PluginBody<H> for SeerDialogue {
    fn class_name(&self) -> &str {
        "SeerDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![SEER])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        // No override: DialoguePlugin's reflective newInstance.
        content::ardougne::pc::new_instance(host, player, SeerDialogue)
    }
    /// `npc = args[0] as NPC`, the dark force sensed, stage START_DIALOGUE.
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        match args.first().ok_or(Error::Index)? {
            Arg::Npc(npc) => this.set_npc(Some(npc.clone())),
            Arg::Null => return Err(Error::Null),
            _ => return Err(Error::Cast),
        }
        let m = text("Uh, what was that dark force? I've never sensed anything like it...");
        this.npcl(host, Some(F::Worried), Some(&m))?;
        this.set_stage(START_DIALOGUE);
        Ok(true)
    }
    /// The quest stage is read first on every handle.
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let p = this.player().ok_or(Error::Null)?;
        let quest_stage = quest_value(host, &p, SCORPION_CATCHER, QuestCall::ApiStage)?;
        let say = |host: &mut H, x: F, m: &str, to: i32| -> Result<()> {
            this.npcl(host, Some(x), Some(&text(m)))?;
            this.set_stage(to);
            Ok(())
        };
        let open = |host: &mut H, file: File<H>| -> Result<()> {
            let npc = this.npc().map_or(Arg::Null, Arg::Npc);
            api::open_dialogue(host, &p, &Dialogue::File(file), &[npc])?;
            Ok(())
        };
        let stage = this.stage();
        match stage {
            START_DIALOGUE => say(host, F::Neutral, "Anyway, sorry about that.", 1)?,
            1 => {
                // `isQuestInProgress(player, Quests.SCORPION_CATCHER, 1, 99)`: the repository's stage.
                let in_progress = (1..=99).contains(&quest_value(
                    host,
                    &p,
                    SCORPION_CATCHER,
                    QuestCall::RepositoryStage,
                )?);
                let t = if in_progress {
                    [
                        topic("Talk about Scorpion Catcher.", SC_QUEST, true),
                        topic("Talk about Achievement Diary.", DIARY, true),
                    ]
                } else {
                    [
                        topic("Talk about something else.", OTHER_TOPIC, true),
                        topic("Talk about achievement diary.", DIARY, true),
                    ]
                };
                this.show_topics(host, &t)?;
            }
            SC_QUEST => {
                if quest_stage == QUEST_STATE_TALK_SEERS {
                    let t = [
                        topic("I need to locate some scorpions.", SC_QUEST_HELP, false),
                        topic(
                            "Your friend Thormac sent me to speak to you.",
                            SC_QUEST_FRIEND,
                            false,
                        ),
                        topic("I seek knowledge and power!", POWER, false),
                    ];
                    this.show_topics(host, &t)?;
                } else {
                    // Kotlin's `and`: the attribute is read whatever the stage.
                    let dark = quest_stage == QUEST_STATE_DARK_PLACE;
                    let caught = get_attribute_bool(host, &p, ATTRIBUTE_TAVERLEY, false)?;
                    if dark && caught {
                        let m = text("Hi, I have retrieved the scorpion from near the spiders.");
                        this.playerl(host, Some(F::Neutral), Some(&m))?;
                        this.set_stage(SC_QUEST_OTHER_SCORPIONS);
                    } else {
                        say(
                            host,
                            F::Neutral,
                            "Good luck finding those scorpions.",
                            END_DIALOGUE,
                        )?;
                    }
                }
            }
            SC_QUEST_HELP | SC_QUEST_FRIEND | SC_QUEST_OTHER_SCORPIONS => {
                // The stage is the file's entry.
                open(
                    host,
                    File::new(SCSeerDialogue {
                        quest_stage,
                        dialogue_entry: stage,
                    }),
                )?;
            }
            OTHER_TOPIC => {
                let t = [
                    topic("Many greetings.", MANY_GREETINGS, false),
                    topic("I seek knowledge and power!", POWER, false),
                ];
                this.show_topics(host, &t)?;
            }
            DIARY => open(host, File::new(SeerDiaryDialogue))?,
            MANY_GREETINGS => say(
                host,
                F::Neutral,
                "Remember, whenever you set out to do something, something else must be done first.",
                END_DIALOGUE,
            )?,
            POWER => say(
                host,
                F::Neutral,
                "Knowledge comes from experience, power comes from battleaxes.",
                END_DIALOGUE,
            )?,
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// `SeerDiaryDialogue` (content/region/kandarin/seers/diary/SeerDiaryDialogue.kt) is not ported: as the oracle's
/// inert stand-in, its first handle ends the dialogue.
pub struct SeerDiaryDialogue;
impl<H: content::Host> FileBody<H> for SeerDiaryDialogue {
    fn class_name(&self) -> &str {
        "SeerDiaryDialogue"
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn handle(&self, host: &mut H, this: &File<H>, _: i32, _: i32) -> Result<()> {
        this.end(host)
    }
}

/// `SCSeerDialogue(questStage, dialogueEntry)`: the stage is kept and never read.
pub struct SCSeerDialogue {
    pub quest_stage: i32,
    pub dialogue_entry: i32,
}

const FIRST_SCORPION_HELP: i32 = 20;
const FIRST_SCORPION_THORMAC: i32 = 30;
const FIRST_SCORPION_GUIDE: i32 = 40;
const OTHER_SCORPIONS: i32 = 50;

impl<H: content::Host> FileBody<H> for SCSeerDialogue {
    fn class_name(&self) -> &str {
        "SCSeerDialogue"
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn handle(&self, host: &mut H, this: &File<H>, _: i32, _: i32) -> Result<()> {
        let p = f::player_of(this)?;
        let nl = |host: &mut H, m: &str| -> Result<()> {
            this.npcl_plain(host, Some(&text(m)))?;
            Ok(())
        };
        let next = |host: &mut H| f::next(host, this);
        let goto = |host: &mut H, to: i32| f::goto(host, this, to);
        let set_quest = |host: &mut H, to: i32| -> Result<()> {
            quest_value(host, &p, SCORPION_CATCHER, QuestCall::ApiSetStage(to))?;
            Ok(())
        };
        match this.stage(host)? {
            START_DIALOGUE => match self.dialogue_entry {
                SC_QUEST_HELP => {
                    nl(
                        host,
                        "Well you have come to the right place. I am a master of animal detection.",
                    )?;
                    goto(host, FIRST_SCORPION_HELP)?;
                }
                SC_QUEST_FRIEND => {
                    f::npcl(host, this, F::Neutral, "What does the old fellow want?")?;
                    goto(host, FIRST_SCORPION_THORMAC)?;
                }
                SC_QUEST_OTHER_SCORPIONS => {
                    f::npc(
                        host,
                        this,
                        F::Neutral,
                        &[
                            "Well, I've checked my looking glass. There seems to be",
                            "a kharid scorpion in a little village to the east,",
                            "surrounded by lots of uncivilized-looking warriors.",
                            "Some kind of merchant there seems to have picked it up.",
                        ],
                    )?;
                    goto(host, OTHER_SCORPIONS)?;
                }
                // `println("Invalid entry ...")` (standard output, not recorded), then `end()`.
                _ => this.end(host)?,
            },
            FIRST_SCORPION_THORMAC => {
                f::playerl(
                    host,
                    this,
                    F::Neutral,
                    "He's lost his valuable lesser Kharid scorpions.",
                )?;
                next(host)?;
            }
            31 => {
                f::npcl(
                    host,
                    this,
                    F::Happy,
                    "Well you have come to the right place. I am a master of animal detection.",
                )?;
                goto(host, FIRST_SCORPION_GUIDE)?;
            }
            FIRST_SCORPION_HELP => {
                nl(
                    host,
                    "Do you need to locate any particular scorpion? Scorpions are a creature somewhat in abundance.",
                )?;
                next(host)?;
            }
            21 => {
                this.playerl_plain(
                    host,
                    Some(&text(
                        "I'm looking for some lesser Kharid scorpions. They belong to Thormac the Sorcerer.",
                    )),
                )?;
                goto(host, FIRST_SCORPION_GUIDE)?;
            }
            FIRST_SCORPION_GUIDE => {
                f::npcl(host, this, F::Happy, "Let me look into my looking glass.")?;
                next(host)?;
            }
            41 => {
                f::send_dialogue(host, &p, "The Seer produces a small mirror.")?;
                next(host)?;
            }
            42 => {
                f::send_dialogue(host, &p, "The Seer gazes into the mirror.")?;
                next(host)?;
            }
            43 => {
                f::send_dialogue(host, &p, "The Seer smooths his hair with his hand.")?;
                next(host)?;
            }
            44 => {
                nl(
                    host,
                    "I can see a scorpion that you seek. It would appear to be near some nasty spiders. I can see two coffins there as well.",
                )?;
                next(host)?;
            }
            45 => {
                nl(
                    host,
                    "The scorpion seems to be going through some crack in the wall. Its gone into some sort of secret room.",
                )?;
                next(host)?;
            }
            46 => {
                nl(
                    host,
                    "Well see if you can find the scorpion then, and I'll try and get you some information on the others.",
                )?;
                set_quest(host, QUEST_STATE_DARK_PLACE)?;
                goto(host, END_DIALOGUE)?;
            }
            OTHER_SCORPIONS => {
                nl(host, "That's all I can tell about that scorpion.")?;
                next(host)?;
            }
            51 => {
                this.playerl_plain(host, Some(&text("Any more scorpions?")))?;
                next(host)?;
            }
            52 => {
                nl(
                    host,
                    "It's good that you should ask. I have information on the last scorpion for you.",
                )?;
                next(host)?;
            }
            53 => {
                nl(
                    host,
                    "It seems to be in some sort of upstairs room. There seems to be some sort of brown clothing lying on a table.",
                )?;
                set_quest(host, QUEST_STATE_OTHER_SCORPIONS)?;
                goto(host, END_DIALOGUE)?;
            }
            _ => {}
        }
        Ok(())
    }
}
