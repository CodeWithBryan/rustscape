//! `MorganDialogue` (content/region/misthalin/draynor/dialogue/MorganDialogue.java).
//! Morgan (755), in Draynor Village: he starts Vampire Slayer (0 to 10,
//! `quest.start` and the tab synchronised), asks after it from 10 to 30 and
//! thanks the player from 100.
//!
//! Checked against fixtures/morgan-dialogue (oracle/morgan-dialogue), which
//! compiles the class with VampireSlayer under the quest kit's overlay;
//! docs/vampire-slayer.md has the scope. Quest calls are Rune Mysteries'
//! shared service (`rune_mysteries::Host::rune_quest`).
use super::vampire_slayer::VAMPIRE_SLAYER;
use crate::world::{
    content::{
        self,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
        varrock::gc::{npc, say, select},
    },
    dialogue::{self as d, FacialExpression as F, Plugin, PluginBody, Result},
};

/// `getIds()`: Morgan.
pub const MORGAN: i32 = 755;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.draynor.dialogue.MorganDialogue",
    topic: "morgan-dialogue",
    live: true,
};

/// `MorganDialogue`, the registered prototype (ClassScanner: `MorganDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(MorganDialogue)
}

const HG: Option<F> = Some(F::HalfGuilty);

/// `quest.<call>` of the field `quest` (`getQuest(Quests.VAMPIRE_SLAYER)`).
fn quest<H: content::Host>(host: &mut H, this: &Plugin<H>, call: QuestCall) -> Result<i32> {
    let p = this.player().ok_or(d::Error::Null)?;
    quest_value(host, &p, VAMPIRE_SLAYER, call)
}

/// `MorganDialogue`.
pub struct MorganDialogue;
impl<H: content::Host> PluginBody<H> for MorganDialogue {
    fn class_name(&self) -> &str {
        "MorganDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![MORGAN])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<d::NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, MorganDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<bool> {
        // `quest = getQuest(...)` (twice, around `npc = (NPC) args[0]`).
        quest(host, this, QuestCall::Get)?;
        content::java_plugin::npc_arg(this, args)?;
        quest(host, this, QuestCall::Get)?;
        if quest(host, this, QuestCall::Stage)? == 0 {
            npc(host, this, HG, &["Please please help us, bold adventurer!"])?;
            this.set_stage(0);
        }
        match quest(host, this, QuestCall::Stage)? {
            10 | 20 | 30 => {
                npc(host, this, HG, &["How are you doing with the quest?"])?;
                this.set_stage(10);
            }
            100 => {
                say(host, this, HG, &["I have slain the foul creature!"])?;
                this.set_stage(101);
            }
            _ => {}
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let to = |stage: i32| this.set_stage(stage);
        match this.stage() {
            0 => {
                say(host, this, HG, &["What's the problem?"])?;
                to(1);
            }
            1 => {
                let l = [
                    "Our little village has been dreadfully ravaged by an evil",
                    "vampire! He lives in the basement of the manor to the",
                    "north, we need someone to get rid of him once and for",
                    "all!",
                ];
                npc(host, this, HG, &l)?;
                to(2);
            }
            2 => {
                let l = [
                    "No, vampires are scary!",
                    "Ok, I'm up for an adventure.",
                    "Have you got any tips on killing the vampire?",
                ];
                select(host, this, &l)?;
                to(7);
            }
            7 => match button {
                1 => {
                    say(host, this, HG, &["No, vampires are scary!"])?;
                    to(8);
                }
                2 => {
                    say(host, this, HG, &["Ok, I'm up for an adventure."])?;
                    to(3);
                }
                3 => {
                    let l = ["Have you got any tips on killing the vampire?"];
                    say(host, this, HG, &l)?;
                    to(3);
                }
                _ => {}
            },
            3 => {
                let l = [
                    "I think first you should seek help. I have a friend who",
                    "is a retired vampire hunter, his name is Dr. Harlow. He",
                    "may be able to give you some tips. He can normally be",
                    "found in the Blue Moon Inn in Varrock, he's a bit of",
                ];
                npc(host, this, HG, &l)?;
                to(4);
            }
            4 => {
                let l = [
                    "an old soak these days. Mention his old friend Morgan,",
                    "I'm sure he wouldn't want me killed by a vampire.",
                ];
                npc(host, this, HG, &l)?;
                to(5);
            }
            5 => {
                say(host, this, HG, &["I'll look him up then."])?;
                to(6);
            }
            6 => {
                quest(host, this, QuestCall::Start)?;
                quest(host, this, QuestCall::SyncTab)?;
                this.end(host)?;
            }
            8 | 12 | 102 => this.end(host)?,
            10 => {
                say(host, this, HG, &["I'm still working on it."])?;
                to(11);
            }
            11 => {
                let l = [
                    "Please hurry! Every day we live in fear that we",
                    "the vampire's next victim!",
                ];
                npc(host, this, HG, &l)?;
                to(12);
            }
            101 => {
                let l = [
                    "Thank you, thank you! You will always be a hero in",
                    "our village!",
                ];
                npc(host, this, HG, &l)?;
                to(102);
            }
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
