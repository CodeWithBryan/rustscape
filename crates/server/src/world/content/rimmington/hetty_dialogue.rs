//! `HettyDialogue` (content/region/asgarnia/rimmington/dialogue/HettyDialogue.kt)
//! and the Witch's Potion file it opens, `HettyWitchsPotionDialogue`
//! (content/region/asgarnia/rimmington/quest/witchpotion/HettyWitchsPotionDialogue.kt).
//! Hetty (307), in her house in Rimmington: she starts Witch's Potion
//! (`startQuest`, then stage 20), takes the onion, the rat's tail, the burnt
//! meat and the eye of newt (stage 40) and, until the cauldron is drunk
//! from (`witchs_potion_listener`), asks whether it will be.
//!
//! Checked against fixtures/hetty-dialogue (oracle/hetty-dialogue), which
//! compiles both classes with the original WitchsPotion, Quest and
//! QuestRepository under the quest kit's overlay; docs/witchs-potion.md has
//! the scope. Quest calls are Rune Mysteries' shared service; everything
//! else is a shared service.
use super::witchs_potion::{BURNT_MEAT, EYE_OF_NEWT, ONION, RATS_TAIL, WITCHS_POTION};
use crate::world::{
    content::{
        self,
        burthorpe::files as f,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{
        Arg, END_DIALOGUE, Error, FacialExpression as F, File, FileBody, NodeHandle, Plugin,
        PluginBody, Result, text,
    },
    dialogue_dsl::{Dialogue, api},
};

/// `NPCs.HETTY_307`.
pub const HETTY: i32 = 307;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.asgarnia.rimmington.dialogue.HettyDialogue",
    topic: "hetty-dialogue",
    live: true,
};

/// `HettyDialogue`, the registered prototype (ClassScanner: `HettyDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(HettyDialogue)
}

/// `getQuestStage(player, Quests.WITCHS_POTION)`.
fn stage_of<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<i32> {
    quest_value(host, p, WITCHS_POTION, QuestCall::ApiStage)
}

/// `openDialogue(player, HettyWitchsPotionDialogue(d_stage), npc)`.
fn open_file<H: content::Host>(host: &mut H, this: &Plugin<H>, d_stage: i32) -> Result<()> {
    let p = this.player().ok_or(Error::Null)?;
    let npc = this.npc().ok_or(Error::Null)?;
    let file = File::new(HettyWitchsPotionDialogue { d_stage });
    api::open_dialogue(host, &p, &Dialogue::File(file), &[Arg::Npc(npc)])?;
    Ok(())
}

/// `npcl(expr, msg)` of the plugin.
fn npcl<H: content::Host>(host: &mut H, this: &Plugin<H>, x: F, m: &str) -> Result<()> {
    this.npcl(host, Some(x), Some(&text(m)))?;
    Ok(())
}
/// `playerl(expr, msg)` of the plugin.
fn playerl<H: content::Host>(host: &mut H, this: &Plugin<H>, x: F, m: &str) -> Result<()> {
    this.playerl(host, Some(x), Some(&text(m)))?;
    Ok(())
}
/// `options(...)` of the plugin.
fn options<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.options(host, &content::java_plugin::lines(l))?;
    Ok(())
}
/// `sendDialogue(message)` of the plugin.
fn send_dialogue<H: content::Host>(host: &mut H, this: &Plugin<H>, m: &str) -> Result<()> {
    this.send_dialogue(host, Some(&content::java_plugin::lines(&[m])))?;
    Ok(())
}

/// `HettyDialogue`.
pub struct HettyDialogue;
impl<H: content::Host> PluginBody<H> for HettyDialogue {
    fn class_name(&self) -> &str {
        "HettyDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![HETTY])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, HettyDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        // `npc = args[0] as NPC`: a null argument fails the Kotlin cast.
        match args.first().ok_or(Error::Index)? {
            Arg::Npc(npc) => this.set_npc(Some(npc.clone())),
            Arg::Null => return Err(Error::Null),
            _ => return Err(Error::Cast),
        }
        let p = this.player().ok_or(Error::Null)?;
        let quest_stage = stage_of(host, &p)?;
        if quest_stage == 0 {
            npcl(
                host,
                this,
                F::Neutral,
                "What could you want with an old woman like me?",
            )?;
            this.set_stage(0);
        } else if (1..=99).contains(&quest_stage) {
            open_file(host, this, quest_stage)?;
        } else {
            npcl(host, this, F::Asking, "How's your magic coming along?")?;
            this.set_stage(30);
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        // `x.also { stage = n }`: the line, then the stage.
        let npc = |host: &mut H, x: F, m: &str, to: i32| -> Result<()> {
            npcl(host, this, x, m)?;
            this.set_stage(to);
            Ok(())
        };
        let player = |host: &mut H, x: F, m: &str, to: i32| -> Result<()> {
            playerl(host, this, x, m)?;
            this.set_stage(to);
            Ok(())
        };
        let stage = this.stage();
        match stage {
            0 => {
                options(
                    host,
                    this,
                    &[
                        "I am in search of a quest.",
                        "I've heard that you are a witch.",
                    ],
                )?;
                this.set_stage(stage.wrapping_add(1));
            }
            1 => match button {
                1 => player(host, F::Neutral, "I am in search of a quest.", 10)?,
                2 => player(host, F::Neutral, "I've heard that you are a witch.", 20)?,
                _ => {}
            },
            10 => npc(
                host,
                F::Happy,
                "Hmmm... Maybe I can think of something for you.",
                11,
            )?,
            11 => npc(
                host,
                F::Happy,
                "Would you like to become more proficient in the dark arts?",
                12,
            )?,
            12 => {
                let l = [
                    "Yes help me become one with my darker side.",
                    "No I have my principles and honour.",
                    "What, you mean improve my magic?",
                ];
                options(host, this, &l)?;
                this.set_stage(13);
            }
            13 => match button {
                1 => player(
                    host,
                    F::Happy,
                    "Yes help me become one with my darker side.",
                    14,
                )?,
                2 => player(host, F::Neutral, "No I have my principles and honour.", 15)?,
                3 => player(host, F::Asking, "What, you mean improve my magic?", 40)?,
                _ => {}
            },
            14 => open_file(host, this, 0)?,
            15 => npc(
                host,
                F::HalfGuilty,
                "Suit yourself, but you're missing out.",
                END_DIALOGUE,
            )?,
            20 => npc(
                host,
                F::HalfGuilty,
                "Yes it does seem to be getting fairly common knowledge",
                21,
            )?,
            21 => npc(
                host,
                F::HalfGuilty,
                "I fear I may get a visit from the witch hunter of Falador before long.",
                END_DIALOGUE,
            )?,
            30 => player(
                host,
                F::HalfGuilty,
                "I'm practicing and slowly getting better.",
                31,
            )?,
            31 => npc(host, F::HalfGuilty, "Good, good.", END_DIALOGUE)?,
            40 => {
                send_dialogue(host, this, "The witch sighs.")?;
                this.set_stage(41);
            }
            41 => npc(host, F::Annoyed, "Yes, improve your magic...", 42)?,
            42 => npc(host, F::Asking, "Do you have no sense of drama?", 43)?,
            43 => {
                let l = [
                    "Yes I'd like to improve my magic.",
                    "No I'm not interested.",
                    "Show me the mysteries of the dark arts...",
                ];
                options(host, this, &l)?;
                this.set_stage(44);
            }
            44 => match button {
                1 => player(host, F::Neutral, "Yes I'd like to improve my magic.", 14)?,
                2 => player(host, F::Neutral, "No I'm not interested.", 15)?,
                3 => player(
                    host,
                    F::Neutral,
                    "Show me the mysteries of the dark arts...",
                    45,
                )?,
                _ => {}
            },
            45 => {
                send_dialogue(host, this, "The witch smiles mysteriously.")?;
                this.set_stage(14);
            }
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// `HettyWitchsPotionDialogue(dStage)`.
pub struct HettyWitchsPotionDialogue {
    pub d_stage: i32,
}

impl<H: content::Host> FileBody<H> for HettyWitchsPotionDialogue {
    fn class_name(&self) -> &str {
        "HettyWitchsPotionDialogue"
    }
    fn handle(&self, host: &mut H, this: &File<H>, _: i32, _: i32) -> Result<()> {
        let npc = |host: &mut H, x: F, m: &str, to: i32| -> Result<()> {
            f::npcl(host, this, x, m)?;
            f::goto(host, this, to)
        };
        let player = |host: &mut H, x: F, m: &str, to: i32| -> Result<()> {
            f::playerl(host, this, x, m)?;
            f::goto(host, this, to)
        };
        match self.d_stage {
            0 => {
                // `handleQuestStartDialogue(player)`: `player ?: return`.
                let Some(p) = this.player() else {
                    return Ok(());
                };
                match this.stage(host)? {
                    0 => npc(
                        host,
                        F::Happy,
                        "Ok I'm going to make a potion to help bring out your darker self.",
                        1,
                    )?,
                    1 => npc(host, F::Neutral, "You will need certain ingredients.", 2)?,
                    2 => player(host, F::Neutral, "What do I need?", 3)?,
                    3 => npc(
                        host,
                        F::Neutral,
                        "You need an eye of newt, a rat's tail, an onion... Oh and a piece of burnt meat.",
                        4,
                    )?,
                    4 => {
                        f::playerl(host, this, F::Happy, "Great, I'll go and get them.")?;
                        quest_value(host, &p, WITCHS_POTION, QuestCall::ApiStart)?;
                        quest_value(host, &p, WITCHS_POTION, QuestCall::ApiSetStage(20))?;
                        f::goto(host, this, END_DIALOGUE)?;
                    }
                    _ => {}
                }
            }
            20 => {
                // `handleGiveItemsDialogue(player)`: `player ?: return`.
                let Some(p) = this.player() else {
                    return Ok(());
                };
                match this.stage(host)? {
                    0 => npc(
                        host,
                        F::Happy,
                        "So have you found the things for the potion?",
                        1,
                    )?,
                    1 => {
                        let all = f::held(host, &p, ONION, 1)?
                            && f::held(host, &p, RATS_TAIL, 1)?
                            && f::held(host, &p, BURNT_MEAT, 1)?
                            && f::held(host, &p, EYE_OF_NEWT, 1)?;
                        if all {
                            player(host, F::Happy, "Yes I have everything!", 20)?;
                        } else {
                            let l = "I'm afraid I don't have all of them yet.";
                            player(host, F::HalfGuilty, l, 10)?;
                        }
                    }
                    10 => npc(
                        host,
                        F::Annoyed,
                        "Well I can't make the potion without them! Remember...",
                        11,
                    )?,
                    11 => npc(
                        host,
                        F::Neutral,
                        "You need an eye of newt, a rat's tail, an onion, and a piece of burnt meat.",
                        12,
                    )?,
                    12 => npc(host, F::Friendly, "Off you go dear!", END_DIALOGUE)?,
                    20 => npc(host, F::Happy, "Excellent, can I have them then?", 21)?,
                    21 => {
                        let m = "You pass the ingredients to Hetty and she puts them all into her \
                                 cauldron. Hetty closes her eyes and begins to chant. The cauldron \
                                 bubbles mysteriously.";
                        f::send_dialogue(host, &p, m)?;
                        f::goto(host, this, 22)?;
                    }
                    22 => player(host, F::Neutral, "Well, is it ready?", 23)?,
                    23 => {
                        // Removing the items at this stage is authentic
                        // behavior; a failed removal leaves the stage.
                        let removed = f::take(host, &p, ONION, Some(1))?
                            && f::take(host, &p, RATS_TAIL, Some(1))?
                            && f::take(host, &p, BURNT_MEAT, Some(1))?
                            && f::take(host, &p, EYE_OF_NEWT, Some(1))?;
                        if removed {
                            f::npcl(host, this, F::Happy, "Ok, now drink from the cauldron.")?;
                            quest_value(host, &p, WITCHS_POTION, QuestCall::ApiSetStage(40))?;
                            f::goto(host, this, END_DIALOGUE)?;
                        }
                    }
                    _ => {}
                }
            }
            40 => npc(
                host,
                F::Annoyed,
                "Well are you going to drink the potion or not?",
                END_DIALOGUE,
            )?,
            _ => {}
        }
        Ok(())
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
