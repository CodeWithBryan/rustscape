//! `MissSchismDialogue` (content/region/misthalin/draynor/dialogue/MissSchismDialogue.java).
//! Miss Schism (2634), Draynor Village's gossip: the news (the vampire, the
//! bank robbery), who she is and the manor museum, and the horrible woman.
//! Vampire Slayer complete (`questRepository.isComplete`) changes the vampire
//! news and adds the museum lines.
//!
//! Checked against fixtures/miss-schism-dialogue (oracle/miss-schism-dialogue),
//! which compiles the class with VampireSlayer under the quest kit's overlay;
//! docs/vampire-slayer.md has the scope. The completion check is Rune
//! Mysteries' shared quest service (`rune_mysteries::Host::rune_quest`).
use super::vampire_slayer::VAMPIRE_SLAYER;
use crate::world::{
    content::{
        self,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
        varrock::gc::{npc, say, select},
    },
    dialogue::{self as d, FacialExpression as F, Plugin, PluginBody, Result},
};

/// `getIds()`: Miss Schism.
pub const MISS_SCHISM: i32 = 2634;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.draynor.dialogue.MissSchismDialogue",
    topic: "miss-schism-dialogue",
    live: true,
};

/// `MissSchismDialogue`, the registered prototype (ClassScanner: `MissSchismDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(MissSchismDialogue)
}

const HG: Option<F> = Some(F::HalfGuilty);

/// `player.getQuestRepository().isComplete(Quests.VAMPIRE_SLAYER)`.
fn complete<H: content::Host>(host: &mut H, this: &Plugin<H>) -> Result<bool> {
    let p = this.player().ok_or(d::Error::Null)?;
    Ok(quest_value(host, &p, VAMPIRE_SLAYER, QuestCall::RepositoryIsComplete)? != 0)
}

/// `MissSchismDialogue`.
pub struct MissSchismDialogue;
impl<H: content::Host> PluginBody<H> for MissSchismDialogue {
    fn class_name(&self) -> &str {
        "MissSchismDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![MISS_SCHISM])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<d::NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, MissSchismDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<bool> {
        content::java_plugin::npc_arg(this, args)?;
        npc(host, this, HG, &["Oooh, my dear, have you heard the news?"])?;
        this.set_stage(0);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let to = |stage: i32| this.set_stage(stage);
        match this.stage() {
            0 => {
                let l = [
                    "Ok, tell me about the news.",
                    "Who are you?",
                    "I'm not talking to you, you horrible woman.",
                ];
                content::java_plugin::options(host, this, "What would you like to say?", &l)?;
                to(1);
            }
            1 => match button {
                1 => {
                    say(host, this, HG, &["Ok, tell me about the news."])?;
                    to(10);
                }
                2 => {
                    say(host, this, HG, &["Who are you?"])?;
                    to(20);
                }
                3 => {
                    let l = ["I'm not talking to you, you horrible woman."];
                    say(host, this, HG, &l)?;
                    to(30);
                }
                _ => {}
            },
            10 => {
                let l = [
                    "Well, there's just to much to tell at once! What would",
                    "you like to hear first: the vampire or the bank?",
                ];
                npc(host, this, HG, &l)?;
                to(11);
            }
            11 => {
                select(
                    host,
                    this,
                    &["Tell me about the vampire.", "Tell me about the bank."],
                )?;
                to(12);
            }
            12 => match button {
                1 => {
                    say(host, this, HG, &["Tell me about the vampire."])?;
                    to(110);
                }
                2 => {
                    say(host, this, HG, &["What about the bank?"])?;
                    to(210);
                }
                _ => {}
            },
            110 => {
                if complete(host, this)? {
                    let l = ["Well, there's nothing to tell NOW. You killed it."];
                    npc(host, this, HG, &l)?;
                    to(111);
                } else {
                    let l = content::java_plugin::lines(&[
                        "There is an evil Vampire terrorizing the city!",
                    ]);
                    this.npc_lines(host, &l)?;
                    to(119);
                }
            }
            111 => {
                say(host, this, HG, &["You could sound a little grateful."])?;
                to(112);
            }
            112 => {
                let l = [
                    "I'm sure I could, but I don't see why. The vampire wasn't",
                    "bothering me.",
                ];
                npc(host, this, HG, &l)?;
                to(113);
            }
            113 => {
                say(host, this, HG, &["..."])?;
                to(114);
            }
            119 => {
                let l = content::java_plugin::lines(&["Oh, that's not good."]);
                this.player_lines(host, &l)?;
                to(120);
            }
            210 => {
                let l = ["It's terrible, absolutely terrible! Those poor people!"];
                npc(host, this, HG, &l)?;
                to(211);
            }
            211 => {
                say(host, this, HG, &["Ok, yeah."])?;
                to(212);
            }
            212 => {
                let l = [
                    "And who'd have ever thought such a sweet old gentleman",
                    "would do such a thing?",
                ];
                npc(host, this, HG, &l)?;
                to(213);
            }
            213 => {
                say(host, this, HG, &["Are we talking about the bank robbery?"])?;
                to(214);
            }
            214 => {
                npc(
                    host,
                    this,
                    HG,
                    &["Oh yes, my dear. It was terrible! TERRIBLE!"],
                )?;
                to(215);
            }
            20 => {
                let l = [
                    "I, my dear, am a concerned citizen of Draynor Village.",
                    "Ever since the Council allowed those farmers to set up",
                    "their stalls here, we've had a constant flow of thieves and",
                    "murderers through our fair village, and I decided that",
                ];
                npc(host, this, HG, &l)?;
                to(21);
            }
            21 => {
                let l = [
                    "someone HAD to stand up and",
                    "keep an eye on the situation.",
                ];
                npc(host, this, HG, &l)?;
                to(22);
            }
            22 => {
                let l = [
                    "I also do voluntary work for the Draynor Manor",
                    "Restoration Fund. We're campaigning to have",
                    "Draynor manor turned into a museum before the wet-rot",
                    "destroys it completely.",
                ];
                npc(host, this, HG, &l)?;
                to(23);
            }
            23 => {
                if complete(host, this)? {
                    let l = [
                        "Well, now that I've cleared the vampire out of the manor,",
                        "I guess you won't have too much trouble turning it into a",
                        "museum.",
                    ];
                    say(host, this, HG, &l)?;
                    to(24);
                } else {
                    this.end(host)?;
                }
            }
            24 => {
                let l = [
                    "That's all very well dear, but no vampire was ever going to",
                    "stop me making it a museum.",
                ];
                npc(host, this, HG, &l)?;
                to(25);
            }
            30 => {
                npc(host, this, HG, &["Oooh."])?;
                to(31);
            }
            114 | 120 | 215 | 25 | 31 => this.end(host)?,
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
