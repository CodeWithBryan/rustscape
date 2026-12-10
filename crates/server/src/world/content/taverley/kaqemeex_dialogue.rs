//! `KaqemeexDialogue` (content/region/asgarnia/taverley/dialogue/KaqemeexDialogue.java).
//! Kaqemeex (455), the druid at the stone circle north of Taverley, and the
//! Druidic Ritual stages he drives: the start (stage 0 to 10), the reminder
//! (10), the finish (99 to 100) and, opened with a second argument (the
//! quest's close event), the Herblore lesson; the topics and the Herblore
//! skillcape after the quest.
//!
//! Checked against fixtures/kaqemeex-dialogue (oracle/kaqemeex-dialogue),
//! which compiles the class with the original Quest, QuestRepository and
//! DruidicRitual under the quest kit's overlay; docs/druidic-ritual.md has
//! the scope. Quest calls are Rune Mysteries' shared service
//! (`rune_mysteries::Host::rune_quest`), the skillcape the tutors'.
use crate::world::{
    content::{
        self,
        lumbridge::rune_mysteries::{self as rm, QuestCall, quest_value},
        taverley::druidic_ritual::{DRUIDIC_RITUAL, HERBLORE},
    },
    dialogue::{
        self as d, Entity, Error, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result,
    },
};

/// `getIds()`: Kaqemeex.
pub const KAQEMEEX: i32 = 455;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.asgarnia.taverley.dialogue.KaqemeexDialogue",
    topic: "kaqemeex-dialogue",
    live: true,
};

/// `KaqemeexDialogue`, the registered prototype (ClassScanner: `KaqemeexDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(KaqemeexDialogue)
}

fn lines(l: &[&str]) -> d::Lines {
    content::java_plugin::lines(l)
}
/// `interpreter.sendDialogues(npc, expression, ...)` (the plugin's `npc`
/// field, null when the open did not set it).
fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, x: Option<F>, l: &[&str]) -> Result<()> {
    let entity = this.npc().map(Entity::Npc);
    let interpreter = this.interpreter().ok_or(Error::Null)?;
    interpreter.send_dialogues_for(host, entity.as_ref(), F::or_unset(x), &lines(l))?;
    Ok(())
}
/// `interpreter.sendDialogues(player, expression, ...)`.
fn say<H: content::Host>(host: &mut H, this: &Plugin<H>, x: Option<F>, l: &[&str]) -> Result<()> {
    this.player_expr(host, x, &lines(l))?;
    Ok(())
}
/// `interpreter.sendOptions("Select an Option", ...)` and DialoguePlugin's
/// `options(...)`, the same call.
fn options<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.options(host, &lines(l))?;
    Ok(())
}
fn player_of<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(Error::Null)
}
/// `player.getQuestRepository().getQuest(Quests.DRUIDIC_RITUAL).<call>`.
fn quest<H: content::Host>(host: &mut H, p: &NodeHandle, call: QuestCall) -> Result<i32> {
    quest_value(host, p, DRUIDIC_RITUAL, call)
}

const GOODBYE: &[&str] = &["Goodbye adventurer. I feel we shall meet again."];
const ON_MY_WAY: &[&str] = &["Well, I'll be on my way now."];

/// The Herblore lesson, stages 1000 to 1012: the NPC's lines (no
/// expression) and the next stage.
const LESSON: [&[&str]; 13] = [
    &[
        "Herblore is the skill of working with herbs and other",
        "ingredients, to make useful potions and poison.",
    ],
    &[
        "First you will need a vial, which can be found or made",
        "with the crafting skill.",
    ],
    &[
        "Then you must gather the herbs needed to make the",
        "potion you want.",
    ],
    &[
        "Refer to the Council's instructions in the Skills section",
        "of the website for the items needed to make a particular",
        "kind of potion.",
    ],
    &[
        "You must fill your vial with water and add the",
        "ingredients you need. There are normally 2 ingredients",
        "to each type of potion.",
    ],
    &[
        "Bear in mind you must first identify each herb, to see",
        "what it is.",
    ],
    &[
        "You may also have to grind some herbs before you can",
        "use them. You will need a pestle and mortar in order",
        "to do this.",
    ],
    &[
        "Herbs can be found on the ground, and are also",
        "dropped by some monsters when you kill them.",
    ],
    &[
        "Mix these in your water-filled vial, and you will produce",
        "an Attack potion.",
    ],
    &["Drink this poition to increase your Attack level."],
    &[
        "Different potions also require different Herblore levels",
        "before you can make them.",
    ],
    &[
        "Once again, check the instructions found on the",
        "Council's website for the levels needed to make a",
        "particulur potion.",
    ],
    &[
        "Good luck with your Herblore practices, Good day",
        "Adventurer.",
    ],
];

/// `KaqemeexDialogue`.
pub struct KaqemeexDialogue;

impl KaqemeexDialogue {
    fn first<H: content::Host>(
        &self,
        host: &mut H,
        this: &Plugin<H>,
        p: &NodeHandle,
    ) -> Result<()> {
        if quest_value(host, p, DRUIDIC_RITUAL, QuestCall::RepositoryIsComplete)? != 0 {
            npc(
                host,
                this,
                None,
                &["Hello again. How is the Herblore going?"],
            )?;
            this.set_stage(600);
            return Ok(());
        }
        if quest(host, p, QuestCall::Stage)? == 10 {
            npc(host, this, Some(F::Friendly), &["Hello again."])?;
            this.set_stage(40);
            return Ok(());
        }
        if quest(host, p, QuestCall::Stage)? == 99 {
            let l = [
                "I have word from Sanfew that you have been very",
                "helpful in assisting him with his preparations for the",
                "purification ritual. As promised I will now teach you the",
                "ancient arts of Herblore.",
            ];
            npc(host, this, Some(F::Friendly), &l)?;
            this.set_stage(200);
            return Ok(());
        }
        npc(
            host,
            this,
            Some(F::Friendly),
            &["What brings you to our holy monument?"],
        )?;
        this.set_stage(1);
        Ok(())
    }

    /// The options of stage 601 and of stage 1 once started.
    fn topics<H: content::Host>(
        &self,
        host: &mut H,
        this: &Plugin<H>,
        p: &NodeHandle,
        master_stage: i32,
    ) -> Result<()> {
        if rm::Host::skillcape_master(host, p, HERBLORE)? {
            let l = [
                "Can I buy a Skillcape of Herblore?",
                "Who are you?",
                "Did you build this?",
            ];
            options(host, this, &l)?;
            this.set_stage(master_stage);
        } else {
            options(host, this, &["Who are you?", "Did you build this?"])?;
            this.set_stage(500);
        }
        Ok(())
    }
}

impl<H: content::Host> PluginBody<H> for KaqemeexDialogue {
    fn class_name(&self) -> &str {
        "KaqemeexDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![KAQEMEEX])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, KaqemeexDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<bool> {
        content::java_plugin::npc_arg(this, args)?;
        if args.len() >= 2 {
            npc(
                host,
                this,
                None,
                &["I will now explain the fundamentals of Herblore:"],
            )?;
            this.set_stage(1000);
            return Ok(true);
        }
        say(host, this, Some(F::Friendly), &["Hello there."])?;
        this.set_stage(0);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let p = player_of(this)?;
        let at = this.stage();
        match at {
            0 => self.first(host, this, &p)?,
            1 => {
                if quest(host, &p, QuestCall::IsStarted)? != 0 {
                    self.topics(host, this, &p, 800)?;
                } else {
                    let l = [
                        "Who are you?",
                        "I'm in search of a quest.",
                        "Did you build this?",
                    ];
                    options(host, this, &l)?;
                    this.set_stage(2);
                }
            }
            2 => match button {
                1 => {
                    say(host, this, Some(F::Asking), &["Who are you?"])?;
                    this.set_stage(10);
                }
                2 => {
                    say(
                        host,
                        this,
                        Some(F::Friendly),
                        &["I'm in search of a quest."],
                    )?;
                    this.set_stage(20);
                }
                3 => {
                    say(host, this, Some(F::Asking), &["Did you build this?"])?;
                    this.set_stage(30);
                }
                _ => {}
            },
            10 => {
                let l = [
                    "We are the druids of Guthix. We worship our god at",
                    "our famous stone circles. You will find them located",
                    "throughout these lands.",
                ];
                npc(host, this, Some(F::HalfGuilty), &l)?;
                this.set_stage(11);
            }
            11 => {
                say(host, this, Some(F::Neutral), ON_MY_WAY)?;
                this.set_stage(12);
            }
            12 => {
                npc(host, this, Some(F::Friendly), GOODBYE)?;
                this.set_stage(13);
            }
            13 | 28 | 41 | 804 | 1014 => this.end(host)?,
            30 => {
                let l = [
                    "What, personally? No, ofcourse I didn't. However, our",
                    "four fathers did. The first Druids of Guthix built many",
                    "stone circles across these lands over eight hundred",
                    "years ago.",
                ];
                npc(host, this, Some(F::Friendly), &l)?;
                this.set_stage(31);
            }
            31 => {
                let l = [
                    "Unfortunately we only know of two remaining and of",
                    "those only one is usable by us anymore.",
                ];
                npc(host, this, Some(F::HalfGuilty), &l)?;
                this.set_stage(32);
            }
            32 => {
                say(host, this, Some(F::Neutral), ON_MY_WAY)?;
                this.set_stage(12);
            }
            20 => {
                let l = [
                    "Hmm. I think I may have a worthwhile quest for you",
                    "actually. I don't know if you are familiar with the stone",
                    "circle south of Varrock or not, but...",
                ];
                npc(host, this, Some(F::Happy), &l)?;
                this.set_stage(21);
            }
            21 => {
                let l = [
                    "That used to be our stone circle. Unfortunately,",
                    "many years ago, dark wizards cast a wicked spell",
                    "upon it so that they could corrupt its power for their",
                    "own evil ends.",
                ];
                npc(host, this, Some(F::HalfGuilty), &l)?;
                this.set_stage(22);
            }
            22 => {
                let l = [
                    "When they cursed the rocks for their rituals, they made",
                    "them useless to us and our magics. We require a brave",
                    "adventurer to go on a quest for us to help purify the",
                    "circle of Varrock.",
                ];
                npc(host, this, Some(F::HalfGuilty), &l)?;
                this.set_stage(23);
            }
            23 => {
                let l = [
                    "Ok, I will try and help.",
                    "No, that doesn't sound very interesting.",
                ];
                options(host, this, &l)?;
                this.set_stage(24);
            }
            24 => match button {
                1 => {
                    say(
                        host,
                        this,
                        Some(F::HalfGuilty),
                        &["Ok, I will try and help."],
                    )?;
                    this.set_stage(26);
                }
                2 => {
                    let l = ["No, that doesn't sound very interesting."];
                    say(host, this, Some(F::HalfGuilty), &l)?;
                    this.set_stage(25);
                }
                _ => {}
            },
            25 => {
                let l = [
                    "I will not try and change your mind adventurer. Some",
                    "day when you have matured you may reconsider your",
                    "position. We will wait until then.",
                ];
                npc(host, this, Some(F::HalfGuilty), &l)?;
                this.set_stage(13);
            }
            26 => {
                quest(host, &p, QuestCall::Start)?;
                let l = [
                    "Excellent. Go to the village south of this place and speak",
                    "to my fellow Sanfew who is working on the purification",
                    "ritual. He knows better than I what is required to",
                    "complete it.",
                ];
                npc(host, this, Some(F::Happy), &l)?;
                this.set_stage(27);
            }
            27 => {
                say(host, this, Some(F::Happy), &["Will do."])?;
                this.set_stage(28);
            }
            40 => {
                let l = [
                    "You will need to speak to my fellow druid Sanfew in",
                    "the village south of here to continue in your quest",
                    "adventurer.",
                ];
                npc(host, this, Some(F::HalfGuilty), &l)?;
                this.set_stage(41);
            }
            200 => {
                this.end(host)?;
                quest(host, &p, QuestCall::Finish)?;
            }
            500 => match button {
                1 => {
                    say(host, this, Some(F::HalfAsking), &["Who are you?"])?;
                    this.set_stage(10);
                }
                2 => {
                    say(host, this, Some(F::HalfAsking), &["Did you build this?"])?;
                    this.set_stage(30);
                }
                _ => {}
            },
            501 => match button {
                1 => {
                    let l = ["Can I buy a Skillcape of Herblore?"];
                    say(host, this, Some(F::Happy), &l)?;
                    this.set_stage(800);
                }
                2 => {
                    say(host, this, Some(F::Asking), &["Who are you?"])?;
                    this.set_stage(10);
                }
                3 => {
                    say(host, this, Some(F::HalfAsking), &["Did you build this?"])?;
                    this.set_stage(30);
                }
                _ => {}
            },
            600 => {
                say(host, this, None, &["Good good!"])?;
                this.set_stage(601);
            }
            601 => self.topics(host, this, &p, 501)?,
            1000..=1012 => {
                npc(host, this, None, LESSON[(at - 1000) as usize])?;
                this.set_stage(at + 1);
            }
            1013 => {
                say(host, this, None, &["Thanks for your help."])?;
                this.set_stage(1014);
            }
            800 => {
                this.npc_lines(
                    host,
                    &lines(&["Certainly! Right when you give me 99000 coins."]),
                )?;
                this.set_stage(801);
            }
            801 => {
                options(host, this, &["Yes, here you go,", "No, thanks."])?;
                this.set_stage(802);
            }
            802 => match button {
                1 => {
                    this.player_lines(host, &lines(&["Yes, here you go."]))?;
                    this.set_stage(803);
                }
                2 => this.end(host)?,
                _ => {}
            },
            803 => {
                if content::lumbridge::tutors::Host::skillcape_purchase(host, &p, HERBLORE)? {
                    this.npc_lines(host, &lines(&["There you go! Enjoy."]))?;
                }
                this.set_stage(804);
            }
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
