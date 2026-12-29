//! `VeronicaDialogue` (content/region/misthalin/draynor/dialogue/VeronicaDialogue.java).
//! Veronica (285), outside Draynor Manor: she starts Ernest the Chicken (0 to
//! 10, `quest.start` and the tab synchronised), asks after her fiancé at 10
//! and 20 and says where he went at 100.
//!
//! Checked against fixtures/veronica-dialogue (oracle/veronica-dialogue),
//! which compiles the class with ErnestTheChicken under the quest kit's
//! overlay; docs/ernest-the-chicken.md has the scope. Quest calls are Rune
//! Mysteries' shared service (`rune_mysteries::Host::rune_quest`).
use super::ernest_the_chicken::ERNEST_THE_CHICKEN;
use crate::world::{
    content::{
        self,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
        varrock::gc::{npc, say, select},
    },
    dialogue::{self as d, FacialExpression as F, Plugin, PluginBody, Result},
};

/// `getIds()`: Veronica.
pub const VERONICA: i32 = 285;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.draynor.dialogue.VeronicaDialogue",
    topic: "veronica-dialogue",
    live: true,
};

/// `VeronicaDialogue`, the registered prototype (ClassScanner: `VeronicaDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(VeronicaDialogue)
}

const HG: Option<F> = Some(F::HalfGuilty);

/// `quest.<call>` of `getQuest(Quests.ERNEST_THE_CHICKEN)`.
fn quest<H: content::Host>(host: &mut H, this: &Plugin<H>, call: QuestCall) -> Result<i32> {
    let p = this.player().ok_or(d::Error::Null)?;
    quest_value(host, &p, ERNEST_THE_CHICKEN, call)
}

/// `VeronicaDialogue`.
pub struct VeronicaDialogue;
impl<H: content::Host> PluginBody<H> for VeronicaDialogue {
    fn class_name(&self) -> &str {
        "VeronicaDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![VERONICA])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<d::NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, VeronicaDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<bool> {
        content::java_plugin::npc_arg(this, args)?;
        quest(host, this, QuestCall::Get)?;
        match quest(host, this, QuestCall::Stage)? {
            0 => {
                let l = [
                    "Can you please help me? I'm in a terrible spot of",
                    "trouble.",
                ];
                npc(host, this, HG, &l)?;
                this.set_stage(0);
            }
            10 | 20 => {
                npc(host, this, None, &["Have you foudn my sweetheart yet?"])?;
                this.set_stage(0);
            }
            100 => {
                npc(host, this, None, &["Thank you for resucing Ernest."])?;
                this.set_stage(0);
            }
            _ => {}
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let to = |stage: i32| this.set_stage(stage);
        quest(host, this, QuestCall::Get)?;
        const HELP: &str = "Aha, sounds like a quest. I'll help.";
        const KILL: &str = "No, I'm looking for something to kill.";
        match quest(host, this, QuestCall::Stage)? {
            0 => match this.stage() {
                0 => {
                    select(host, this, &[HELP, KILL])?;
                    to(1);
                }
                1 => match button {
                    1 => {
                        say(host, this, None, &[HELP])?;
                        to(4);
                    }
                    2 => {
                        say(host, this, None, &[KILL])?;
                        to(2);
                    }
                    _ => {}
                },
                2 => {
                    npc(host, this, None, &["Oooh, you violent person you."])?;
                    to(3);
                }
                3 | 9 => this.end(host)?,
                4 => {
                    let l = [
                        "Yes yes, I suppose it is a quest. My fiance Ernest and",
                        "I came upon this house.",
                    ];
                    npc(host, this, None, &l)?;
                    to(5);
                }
                5 => {
                    let l = [
                        "Seeing as we were a little lost Ernest decided to go in",
                        "and ask for direction.",
                    ];
                    npc(host, this, None, &l)?;
                    to(6);
                }
                6 => {
                    let l = [
                        "That was an hour ago. That house looks spooky, can",
                        "you go and see if you can find him for me?",
                    ];
                    npc(host, this, None, &l)?;
                    to(7);
                }
                7 => {
                    say(host, this, None, &["Ok, I'll see what I can do."])?;
                    to(8);
                }
                8 => {
                    quest(host, this, QuestCall::Start)?;
                    quest(host, this, QuestCall::SyncTab)?;
                    npc(
                        host,
                        this,
                        None,
                        &["Thank you, thank you. I'm very grateful."],
                    )?;
                    to(9);
                }
                _ => {}
            },
            10 => match this.stage() {
                9 | 1 => this.end(host)?,
                0 => {
                    say(host, this, None, &["No, not yet."])?;
                    to(1);
                }
                _ => {}
            },
            20 => match this.stage() {
                0 => {
                    say(host, this, None, &["Yes, he's a chicken."])?;
                    to(1);
                }
                1 => {
                    let l = [
                        "I know he's not exactly brave but I think you're being",
                        "a bit harsh.",
                    ];
                    npc(host, this, None, &l)?;
                    to(2);
                }
                2 => {
                    let l = [
                        "No no, he's been turned into an actual chicken by a",
                        "mad scientist.",
                    ];
                    say(host, this, None, &l)?;
                    to(3);
                }
                3 => {
                    npc(host, this, None, &["Eeeeeek!"])?;
                    to(4);
                }
                4 => {
                    let l = ["My poor darling, why must these things happen to us."];
                    npc(host, this, None, &l)?;
                    to(5);
                }
                5 => {
                    say(
                        host,
                        this,
                        None,
                        &["Well I'm doing my best to turn him back."],
                    )?;
                    to(6);
                }
                6 => {
                    let l = [
                        "Well be quick, I'm sure being a chicken can't be good",
                        "for him.",
                    ];
                    npc(host, this, None, &l)?;
                    to(7);
                }
                7 => this.end(host)?,
                _ => {}
            },
            100 => match this.stage() {
                0 => {
                    say(host, this, None, &["Where is he now?"])?;
                    to(1);
                }
                1 => {
                    let l = [
                        "Oh he went off to talk to some green warty guy. I'm",
                        "sure he'll be back soon.",
                    ];
                    npc(host, this, None, &l)?;
                    to(2);
                }
                2 => this.end(host)?,
                _ => {}
            },
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
