//! `HassanDialogue` (content/region/desert/alkharid/dialogue/HassanDialogue.java).
//! Hassan (923), the Emir's chancellor in the Al Kharid palace: he starts
//! Prince Ali Rescue (stage 0 to 10), sends the player to Osman (10 to 50),
//! pays the reward (60: `finish`) and thanks a friend of Al Kharid (100);
//! before the quest, the heat (a jug of water) and the warriors.
//!
//! Checked against fixtures/hassan-dialogue (oracle/hassan-dialogue), which
//! compiles the class under the quest kit's overlay; docs/prince-ali-rescue.md
//! has the scope. Quest calls are Rune Mysteries' shared service
//! (`rune_mysteries::Host::rune_quest`), the dropped jug Pikkupstix's
//! (`ground_create_player`).
use super::par::{self, item, message, npc, player_of, say, select, stage};
use crate::world::{
    content::{self, lumbridge::rune_mysteries::QuestCall},
    dialogue::{self as d, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result},
};

/// `getIds()`: Hassan.
pub const HASSAN: i32 = 923;
/// `JUG_OF_WATER`.
pub const JUG_OF_WATER: i32 = 1937;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.desert.alkharid.dialogue.HassanDialogue",
    topic: "hassan-dialogue",
    live: true,
};

/// `HassanDialogue`, the registered prototype (ClassScanner: `HassanDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(HassanDialogue)
}

const HG: Option<F> = Some(F::HalfGuilty);

/// `HassanDialogue`.
pub struct HassanDialogue;
impl<H: content::Host> PluginBody<H> for HassanDialogue {
    fn class_name(&self) -> &str {
        "HassanDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![HASSAN])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, HassanDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<bool> {
        content::java_plugin::npc_arg(this, args)?;
        let p = player_of(this)?;
        match stage(host, &p)? {
            100 => {
                let l = [
                    "You are a friend of the town of Al-Kharid. If we have",
                    "more tasks to complete, we will ask you. Please, keep in",
                    "contact. Good employees are not easy to find.",
                ];
                npc(host, this, None, &l)?;
            }
            60 => {
                let l = [
                    "You have the eternal gratitude of the Emir for",
                    "rescuing his son. I am authorised to pay you 700",
                    "coins.",
                ];
                npc(host, this, None, &l)?;
            }
            40 | 50 | 20 | 30 => {
                let l = [
                    "I understand the Spymaster has hired you. I will pay",
                    "the reward only when the Prince is rescued.",
                ];
                npc(host, this, HG, &l)?;
            }
            10 => {
                let l = [
                    "Have you found the spymaster, Osman, yet? You",
                    "cannot proceed in your task without reporting to him.",
                ];
                npc(host, this, HG, &l)?;
            }
            _ => {
                let l = [
                    "Greetings I am Hassan, Chancellor to the Emir of Al-",
                    "Kharid.",
                ];
                npc(host, this, HG, &l)?;
            }
        }
        this.set_stage(0);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let p = player_of(this)?;
        match stage(host, &p)? {
            100 | 30 | 40 | 50 | 20 | 10 => this.end(host)?,
            60 => {
                this.end(host)?;
                par::quest(host, &p, QuestCall::Finish)?;
            }
            0 => match this.stage() {
                0 => {
                    let l = [
                        "Can I help you? You must need some help here in the desert.",
                        "It's just too hot here. How can you stand it?",
                        "Do you mind if I just kill your warriors?",
                    ];
                    select(host, this, &l)?;
                    this.set_stage(1);
                }
                1 => match button {
                    1 => {
                        let l = [
                            "Can I help you? You must need some help here in the",
                            "desert.",
                        ];
                        say(host, this, HG, &l)?;
                        this.set_stage(10);
                    }
                    2 => {
                        let l = ["It's just too hot here. How can you stand it?"];
                        say(host, this, HG, &l)?;
                        this.set_stage(20);
                    }
                    3 => {
                        say(
                            host,
                            this,
                            HG,
                            &["Do you mind if I just kill your warriors?"],
                        )?;
                        this.set_stage(30);
                    }
                    _ => {}
                },
                10 => {
                    par::quest(host, &p, QuestCall::Start)?;
                    let l = [
                        "I need the services of someone yes. If you are",
                        "interested, see the spymaster, Osman. I manage the",
                        "finances here. Come to me when you need payment.",
                    ];
                    npc(host, this, HG, &l)?;
                    this.set_stage(11);
                }
                11 | 31 => this.end(host)?,
                20 => {
                    let l = [
                        "We manage, in our humble way. We are a wealthy",
                        "town and we have water. It cures many thirsts.",
                    ];
                    npc(host, this, HG, &l)?;
                    this.set_stage(21);
                }
                21 => {
                    message(host, this, &["The chancellor hands you some water."])?;
                    this.set_stage(22);
                }
                22 => {
                    let jug = item(host, JUG_OF_WATER, 1)?;
                    par::give(host, &p, &jug)?;
                    this.end(host)?;
                }
                30 => {
                    let l = [
                        "You are welcome. They are not expensive. We have",
                        "them here to stop the elite guard being bothered. They",
                        "are a little harder to kill.",
                    ];
                    npc(host, this, HG, &l)?;
                    this.set_stage(31);
                }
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
