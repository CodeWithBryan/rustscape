//! `BrotherKojoDialogue` (content/region/kandarin/ardougne/dialogue/BrotherKojoDialogue.kt) and the file it opens,
//! `BrotherKojoDialogueFile` (content/region/kandarin/ardougne/quest/clocktower/BrotherKojoDialogueFile.kt). Brother
//! Kojo (223) at the clock tower south of Ardougne, Clock Tower's giver: the plugin opens the file with its NPC on
//! every handle. Asked about the rats (`quest:clocktower-askkojoaboutrats`) before the poison is placed he talks of
//! the rat poison; otherwise by the quest stage: 0 the clock and the quest started (stage 1); 1 the hints; 2, 3 and 4
//! the cogs counted; 5 to 10 the thanks and `finishQuest`; 100 the clock like new.
//!
//! Checked against fixtures/brother-kojo-dialogue (oracle/brother-kojo-dialogue, over the listener kit with the quest
//! kit's overlay and ClockTower registered); docs/brother-kojo-dialogue.md has the scope.
use super::clock_tower::{ASK_KOJO_ABOUT_RATS, CLOCK_TOWER, RATS_POISONED};
use crate::world::{
    content::{
        self,
        burthorpe::files::{self as f, player_of, topic},
        everyday::get_attribute_bool,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{
        self as d, Arg, END_DIALOGUE, FacialExpression as F, File, FileBody, NodeHandle, Plugin,
        PluginBody, Result, START_DIALOGUE,
    },
    dialogue_dsl::{Dialogue, api},
};

/// `NPCs.BROTHER_KOJO_223`.
pub const BROTHER_KOJO: i32 = 223;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.kandarin.ardougne.dialogue.BrotherKojoDialogue",
    topic: "brother-kojo-dialogue",
    live: true,
};

/// `BrotherKojoDialogue`, the registered prototype (ClassScanner: `BrotherKojoDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(BrotherKojoDialogue)
}

/// `BrotherKojoDialogue`.
pub struct BrotherKojoDialogue;
impl<H: content::Host> PluginBody<H> for BrotherKojoDialogue {
    fn class_name(&self) -> &str {
        "BrotherKojoDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![BROTHER_KOJO])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, BrotherKojoDialogue).map(Some)
    }
    /// `openDialogue(player!!, BrotherKojoDialogueFile(), npc)` (the plugin's `npc`, null passed as is), then true.
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let p = this.player().ok_or(d::Error::Null)?;
        let file = File::new(BrotherKojoDialogueFile);
        let npc = this.npc().map_or(Arg::Null, Arg::Npc);
        api::open_dialogue(host, &p, &Dialogue::File(file), &[npc])?;
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// `BrotherKojoDialogueFile`.
pub struct BrotherKojoDialogueFile;

impl<H: content::Host> FileBody<H> for BrotherKojoDialogueFile {
    fn class_name(&self) -> &str {
        "BrotherKojoDialogueFile"
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn handle(&self, host: &mut H, this: &File<H>, _: i32, _: i32) -> Result<()> {
        let p = player_of(this)?;
        let pl = |host: &mut H, x: F, m: &str| f::playerl(host, this, x, m);
        let nl = |host: &mut H, x: F, m: &str| f::npcl(host, this, x, m);
        let next = |host: &mut H| f::next(host, this);
        let goto = |host: &mut H, to: i32| f::goto(host, this, to);
        if get_attribute_bool(host, &p, ASK_KOJO_ABOUT_RATS, false)?
            && !get_attribute_bool(host, &p, RATS_POISONED, false)?
        {
            match this.stage(host)? {
                START_DIALOGUE => {
                    pl(
                        host,
                        F::Friendly,
                        "I've found the white cog! But it's locked behind a gate. There's rats everywhere!",
                    )?;
                    next(host)?;
                }
                1 => {
                    nl(host, F::Friendly, "Rats again?! Kill them! Kill them all!")?;
                    next(host)?;
                }
                2 => {
                    pl(
                        host,
                        F::Friendly,
                        "But how do I open the gate? Do you have a key?",
                    )?;
                    next(host)?;
                }
                3 => {
                    nl(
                        host,
                        F::Friendly,
                        "Get rid of the rats! I'm sure I left some rat poison down there!",
                    )?;
                    next(host)?;
                }
                4 => {
                    pl(
                        host,
                        F::Friendly,
                        "I guess I better go and deal with the rat problem...",
                    )?;
                    goto(host, END_DIALOGUE)?;
                }
                _ => {}
            }
            return Ok(());
        }
        let quest_stage = quest_value(host, &p, CLOCK_TOWER, QuestCall::ApiStage)?;
        let stage = this.stage(host)?;
        match quest_stage {
            0 => match stage {
                START_DIALOGUE => {
                    f::player(host, this, F::Friendly, &["Hello monk."])?;
                    next(host)?;
                }
                1 => {
                    nl(
                        host,
                        F::Friendly,
                        "Hello adventurer. My name is Brother Kojo. Do you happen to know the time?",
                    )?;
                    next(host)?;
                }
                2 => {
                    f::player(host, this, F::Sad, &["No, sorry, I don't."])?;
                    next(host)?;
                }
                3 => {
                    nl(
                        host,
                        F::Neutral,
                        "Exactly! This clock tower has recently broken down, and without it nobody can tell the correct time. I must fix it before the town people become too angry!",
                    )?;
                    next(host)?;
                }
                4 => {
                    nl(
                        host,
                        F::Asking,
                        "I don't suppose you could assist me in the repairs? I'll pay you for your help.",
                    )?;
                    next(host)?;
                }
                5 => f::topics(
                    host,
                    this,
                    &[
                        topic(F::Friendly, "Ok old monk, what can I do?", 30),
                        topic(F::Asking, "So... how much reward are we talking then?", 10),
                        topic(F::Friendly, "Not now old monk.", 20),
                    ],
                )?,
                10 => {
                    nl(
                        host,
                        F::Struggle,
                        "Well, I'm only a monk so I'm not exactly rich, but I assure you I will give you a fair reward for the time spent assisting me in repairing the clock.",
                    )?;
                    goto(host, 4)?;
                }
                20 => {
                    nl(
                        host,
                        F::Friendly,
                        "OK then. Come back and let me know if you change your mind.",
                    )?;
                    goto(host, END_DIALOGUE)?;
                }
                30 => {
                    let title = if d::Host::is_male(host, &p)? {
                        "sir"
                    } else {
                        "madam"
                    };
                    let first = format!("Oh, thank you kind {title}!");
                    f::npc(
                        host,
                        this,
                        F::Happy,
                        &[
                            &first,
                            "In the cellar below, you'll find four cogs.",
                            "They're too heavy for me, but you should be able to",
                            "carry them one at a time.",
                        ],
                    )?;
                    next(host)?;
                }
                31 => {
                    nl(
                        host,
                        F::Thinking,
                        "I know one goes on each floor... but I can't exactly remember which goes where specifically. Oh well, I'm sure you can figure it out fairly easily.",
                    )?;
                    next(host)?;
                }
                32 => {
                    f::player(host, this, F::Friendly, &["Well, I'll do my best."])?;
                    next(host)?;
                }
                33 => {
                    nl(
                        host,
                        F::Happy,
                        "Thank you again! And remember to be careful, the cellar is full of strange beasts!",
                    )?;
                    goto(host, END_DIALOGUE)?;
                    quest_value(host, &p, CLOCK_TOWER, QuestCall::ApiSetStage(1))?;
                }
                _ => {}
            },
            1 => match stage {
                START_DIALOGUE => {
                    nl(
                        host,
                        F::Asking,
                        "Oh hello, are you having trouble? The cogs are in four rooms below us. Place one cog on a pole on each of the four tower levels.",
                    )?;
                    next(host)?;
                }
                1 => f::topics(
                    host,
                    this,
                    &[
                        topic(F::Friendly, "Can I have a hint?", 2),
                        topic(F::Asking, "I'll carry on looking.", END_DIALOGUE),
                    ],
                )?,
                2 => f::topics(
                    host,
                    this,
                    &[
                        topic(
                            F::Friendly,
                            "Have you any idea where I might find the red cog?",
                            3,
                        ),
                        topic(
                            F::Friendly,
                            "Have you any idea where I might find the blue cog?",
                            3,
                        ),
                        topic(
                            F::Friendly,
                            "Have you any idea where I might find the black cog?",
                            3,
                        ),
                        topic(
                            F::Friendly,
                            "Have you any idea where I might find the white cog?",
                            3,
                        ),
                    ],
                )?,
                3 => {
                    nl(
                        host,
                        F::Friendly,
                        "If I knew, I wouldn't ask you to find it. It's in the basement somewhere.",
                    )?;
                    goto(host, 1)?;
                }
                _ => {}
            },
            2 => match stage {
                START_DIALOGUE => {
                    pl(host, F::Friendly, "I've placed a cog!")?;
                    next(host)?;
                }
                1 => {
                    nl(
                        host,
                        F::Friendly,
                        "That's great. Come see me when you've done the other three.",
                    )?;
                    goto(host, END_DIALOGUE)?;
                }
                _ => {}
            },
            3 => match stage {
                START_DIALOGUE => {
                    pl(host, F::Friendly, "Two down!")?;
                    next(host)?;
                }
                1 => {
                    nl(host, F::Friendly, "Two to go.")?;
                    goto(host, END_DIALOGUE)?;
                }
                _ => {}
            },
            4 => {
                if stage == START_DIALOGUE {
                    nl(host, F::Friendly, "One left.")?;
                    goto(host, END_DIALOGUE)?;
                }
            }
            5..=10 => match stage {
                START_DIALOGUE => {
                    pl(host, F::Friendly, "I have replaced all the cogs!")?;
                    next(host)?;
                }
                1 => {
                    nl(
                        host,
                        F::Friendly,
                        "Really..? Wait, listen! Well done, well done! Yes yes yes, you've done it! You ARE clever!",
                    )?;
                    next(host)?;
                }
                2 => {
                    nl(
                        host,
                        F::Friendly,
                        "The townsfolk will all be able to know the correct time now! Thank you so much for all of your help! And as promised, here is your reward!",
                    )?;
                    next(host)?;
                }
                3 => {
                    this.end(host)?;
                    quest_value(host, &p, CLOCK_TOWER, QuestCall::ApiFinish)?;
                }
                _ => {}
            },
            100 => {
                if stage == START_DIALOGUE {
                    nl(
                        host,
                        F::Friendly,
                        "Oh hello there traveller. You've done a grand job with the clock. It's just like new.",
                    )?;
                    goto(host, END_DIALOGUE)?;
                }
            }
            _ => {}
        }
        Ok(())
    }
}
