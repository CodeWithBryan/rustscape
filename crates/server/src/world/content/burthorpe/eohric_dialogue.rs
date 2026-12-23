//! `EohricDialogue` (content/region/asgarnia/burthorpe/dialogue/EohricDialogue.kt)
//! and the file it opens, `EohricDialogueFile`
//! (content/region/asgarnia/burthorpe/quest/deathplateau/EohricDialogueFile.kt).
//! Eohric (1080), Prince Anlaf's servant in Burthorpe Castle: from Death
//! Plateau stage 5 on he names Harold (stage 10, Harold's state reset), and
//! at stage 11 tells the player to buy Harold a drink (stage 12).
//!
//! Checked against fixtures/eohric-dialogue (oracle/eohric-dialogue), which
//! compiles both classes with the original DeathPlateau, Quest and
//! QuestRepository under the quest kit's overlay; docs/death-plateau.md has
//! the scope.
use super::files::{
    self as f, next, npc, npcl, player, player_of, playerl, set_stage_of, stage_of, topic,
};
use crate::world::{
    content,
    dialogue::{
        self as d, Arg, END_DIALOGUE, FacialExpression as F, File, FileBody, NodeHandle, Plugin,
        PluginBody, Result, START_DIALOGUE, text,
    },
    dialogue_dsl::{Dialogue, api},
};

/// `NPCs.EOHRIC_1080`.
pub const EOHRIC: i32 = 1080;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.asgarnia.burthorpe.dialogue.EohricDialogue",
    topic: "eohric-dialogue",
    live: true,
};

/// `EohricDialogue`, the registered prototype (ClassScanner: `EohricDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(EohricDialogue)
}

fn pnpc<H: content::Host>(host: &mut H, this: &Plugin<H>, x: F, l: &[&str]) -> Result<()> {
    this.npc_expr(host, Some(x), &content::java_plugin::lines(l))?;
    Ok(())
}
fn pplayer<H: content::Host>(host: &mut H, this: &Plugin<H>, x: F, l: &[&str]) -> Result<()> {
    this.player_expr(host, Some(x), &content::java_plugin::lines(l))?;
    Ok(())
}
fn pnpcl<H: content::Host>(host: &mut H, this: &Plugin<H>, x: F, m: &str) -> Result<()> {
    this.npcl(host, Some(x), Some(&text(m)))?;
    Ok(())
}
fn options<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.options(host, &content::java_plugin::lines(l))?;
    Ok(())
}
fn increment<H: content::Host>(this: &Plugin<H>) {
    this.set_stage(this.stage().wrapping_add(1));
}

/// `EohricDialogue`.
pub struct EohricDialogue;
impl<H: content::Host> PluginBody<H> for EohricDialogue {
    fn class_name(&self) -> &str {
        "EohricDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![EOHRIC])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, EohricDialogue).map(Some)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let p = this.player().ok_or(d::Error::Null)?;
        if stage_of(host, &p)? >= 5 {
            // `openDialogue(player!!, EohricDialogueFile(), npc)`: a null
            // NPC fails the call site's null check.
            let npc = this.npc().ok_or(d::Error::Null)?;
            let file = File::new(EohricDialogueFile);
            api::open_dialogue(host, &p, &Dialogue::File(file), &[Arg::Npc(npc)])?;
            return Ok(true);
        }
        match this.stage() {
            START_DIALOGUE => {
                this.playerl(host, Some(F::HalfGuilty), Some(&text("Hi!")))?;
                increment(this);
            }
            1 => {
                pnpc(host, this, F::Asking, &["Hello. Can I help?"])?;
                increment(this);
            }
            2 => {
                let l = ["What is this place?", "That's quite an outfit.", "Goodbye."];
                options(host, this, &l)?;
                increment(this);
            }
            3 => match button {
                1 => {
                    let m = "This is Burthorpe Castle, home to His Royal Highness Prince Anlaf, heir to the throne of Asgarnia.";
                    pnpcl(host, this, F::Friendly, m)?;
                    this.set_stage(10);
                }
                2 => {
                    let m = "Why, thank you. I designed it myself. I've always found purple such a cheerful colour!";
                    pnpcl(host, this, F::Happy, m)?;
                    this.set_stage(2);
                }
                3 => {
                    pplayer(host, this, F::Friendly, &["Goodbye."])?;
                    this.set_stage(END_DIALOGUE);
                }
                _ => {}
            },
            10 => {
                pnpc(host, this, F::Friendly, &["No doubt you're impressed."])?;
                increment(this);
            }
            11 => {
                options(host, this, &["Where is the prince?", "Goodbye."])?;
                increment(this);
            }
            12 => match button {
                1 => {
                    let m = "I cannot disclose the prince's exact whereabouts for fear of compromising his personal safety.";
                    pnpcl(host, this, F::Suspicious, m)?;
                    this.set_stage(20);
                }
                2 => {
                    pplayer(host, this, F::Friendly, &["Goodbye."])?;
                    this.set_stage(END_DIALOGUE);
                }
                _ => {}
            },
            20 => {
                let m = "But rest assured that he is working tirelessly to maintain the safety and wellbeing of Burthorpe's people.";
                pnpcl(host, this, F::Friendly, m)?;
                this.set_stage(2);
            }
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

const NORTH_EAST: &str =
    "No, sorry. I wouldn't want to go north-east from here, it's very rocky and barren.";

/// `EohricDialogueFile`.
pub struct EohricDialogueFile;
impl<H: content::Host> FileBody<H> for EohricDialogueFile {
    fn class_name(&self) -> &str {
        "EohricDialogueFile"
    }
    fn handle(&self, host: &mut H, this: &File<H>, _: i32, _: i32) -> Result<()> {
        let p = player_of(this)?;
        let quest = stage_of(host, &p)?;
        if !matches!(quest, 5..=12) {
            return Ok(());
        }
        let stage = this.stage(host)?;
        match quest {
            5..=9 => match stage {
                START_DIALOGUE => {
                    player(host, this, F::Friendly, &["Hi!"])?;
                    next(host, this)?;
                }
                1 => {
                    npc(host, this, F::Friendly, &["Hi, can I help?"])?;
                    next(host, this)?;
                }
                2 => f::topics(
                    host,
                    this,
                    &[
                        topic(
                            F::Thinking,
                            "I'm looking for the guard that was on the last night.",
                            10,
                        ),
                        topic(
                            F::Friendly,
                            "Do you know of another way up Death Plateau?",
                            20,
                        ),
                        topic(F::Friendly, "No, I'm just looking around.", END_DIALOGUE),
                    ],
                )?,
                10 => {
                    let m = "There was only one guard on last night. Harold. He's a nice lad, if a little dim.";
                    npcl(host, this, F::Friendly, m)?;
                    next(host, this)?;
                }
                11 => {
                    player(
                        host,
                        this,
                        F::Friendly,
                        &["Do you know where he is staying?"],
                    )?;
                    next(host, this)?;
                }
                12 => {
                    let l = ["Harold is staying at the Toad and Chicken."];
                    npc(host, this, F::Friendly, &l)?;
                    next(host, this)?;
                }
                13 => {
                    player(host, this, F::Friendly, &["Thanks!"])?;
                    set_stage_of(host, &p, 10)?;
                    f::reset_harold(host, &p)?;
                    this.set_stage(host, END_DIALOGUE)?;
                }
                20 => {
                    npcl(host, this, F::Friendly, NORTH_EAST)?;
                    this.set_stage(host, END_DIALOGUE)?;
                }
                _ => {}
            },
            10 => match stage {
                START_DIALOGUE => {
                    player(host, this, F::Friendly, &["Hi!"])?;
                    next(host, this)?;
                }
                1 => {
                    npc(host, this, F::Friendly, &["Hi, can I help?"])?;
                    next(host, this)?;
                }
                2 => f::topics(
                    host,
                    this,
                    &[
                        topic(
                            F::Thinking,
                            "Where is the guard that was on last night staying?",
                            10,
                        ),
                        topic(
                            F::Friendly,
                            "Do you know of another way up Death Plateau?",
                            20,
                        ),
                        topic(F::Friendly, "No, I'm just looking around.", END_DIALOGUE),
                    ],
                )?,
                10 => {
                    let l = ["Harold is staying at the Toad and Chicken."];
                    npc(host, this, F::Friendly, &l)?;
                    this.set_stage(host, END_DIALOGUE)?;
                }
                20 => {
                    npcl(host, this, F::Friendly, NORTH_EAST)?;
                    this.set_stage(host, END_DIALOGUE)?;
                }
                _ => {}
            },
            11 => match stage {
                START_DIALOGUE => {
                    player(host, this, F::Friendly, &["Hi!"])?;
                    next(host, this)?;
                }
                1 => {
                    npc(host, this, F::Friendly, &["Hi, can I help?"])?;
                    next(host, this)?;
                }
                2 => {
                    let m = "I found Harold but he won't talk to me!.";
                    playerl(host, this, F::HalfGuilty, m)?;
                    next(host, this)?;
                }
                3 => {
                    let m = "Hmm. Harold has got in trouble a few over his drinking and gambling. Perhaps he'd open up after a drink?";
                    npcl(host, this, F::Thinking, m)?;
                    next(host, this)?;
                }
                4 => {
                    playerl(host, this, F::Friendly, "Thanks, I'll try that!")?;
                    set_stage_of(host, &p, 12)?;
                    this.set_stage(host, END_DIALOGUE)?;
                }
                _ => {}
            },
            12 => match stage {
                START_DIALOGUE => {
                    player(host, this, F::Friendly, &["Hi!"])?;
                    next(host, this)?;
                }
                1 => {
                    npc(host, this, F::Friendly, &["Hi, can I help?"])?;
                    next(host, this)?;
                }
                2 => {
                    playerl(host, this, F::Asking, "You said Harold had a weakness?")?;
                    next(host, this)?;
                }
                3 => {
                    let m = "Yes, if you buy Harold a beer he might talk to you. I also know he has a weakness for gambling. Hope that helps!";
                    npcl(host, this, F::Thinking, m)?;
                    next(host, this)?;
                }
                4 => {
                    playerl(host, this, F::Friendly, "Thanks for the help!")?;
                    this.set_stage(host, END_DIALOGUE)?;
                }
                _ => {}
            },
            _ => {}
        }
        Ok(())
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
