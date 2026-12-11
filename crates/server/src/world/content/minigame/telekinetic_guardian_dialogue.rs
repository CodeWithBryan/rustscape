//! `TelekineticGuardianDialogue` (content/minigame/mta/TelekineticGuardianDialogue.java).
//! The Telekinetic Guardian (3098) in the Mage Training Arena's Telekinetic Theatre: what the room is, its rewards and its tips.
//!
//! Checked against fixtures/telekinetic-guardian-dialogue (oracle/telekinetic-guardian-dialogue); docs/mta-dialogues.md has
//! the scope. It calls nothing outside the dialogue library, so it has no
//! `Host` of its own. `open` does not read its arguments: the plugin's `npc`
//! stays null and every `npc(...)` line is spoken by `getIds()[0]`.
use crate::world::{
    content,
    dialogue::{Arg, NodeHandle, Plugin, PluginBody, Result},
};

/// An NPC id of getIds.
pub const NPC_3098: i32 = 3098;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.minigame.mta.TelekineticGuardianDialogue",
    topic: "telekinetic-guardian-dialogue",
    live: false,
};
/// MageTrainingArenaPlugin's `newInstance` defines it (`ClassScanner.definePlugins`).
pub const DEFINED_BY: &str = "content.minigame.mta.MageTrainingArenaPlugin";

/// `TelekineticGuardianDialogue`, the registered prototype (ClassScanner: `TelekineticGuardianDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(TelekineticGuardianDialogue)
}

fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, lines: &[&str]) -> Result<()> {
    this.npc_lines(host, &content::java_plugin::lines(lines))
        .map(drop)
}
fn player<H: content::Host>(host: &mut H, this: &Plugin<H>, lines: &[&str]) -> Result<()> {
    this.player_lines(host, &content::java_plugin::lines(lines))
        .map(drop)
}

/// `TelekineticGuardianDialogue`.
pub struct TelekineticGuardianDialogue;
impl<H: content::Host> PluginBody<H> for TelekineticGuardianDialogue {
    fn class_name(&self) -> &str {
        "TelekineticGuardianDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![NPC_3098])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, TelekineticGuardianDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, _: &[Arg<H>]) -> Result<bool> {
        player(host, this, &["Hi."])?;
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let next = match this.stage() {
            0 => {
                this.options(
                    host,
                    &content::java_plugin::lines(&[
                        "What do I have to do in this room?",
                        "What are the rewards?",
                        "Got any tips that may help me?",
                        "Thanks, bye!",
                    ]),
                )?;
                1
            }
            1 => match button {
                1 => {
                    player(host, this, &["What do I have to do in this room?"])?;
                    10
                }
                2 => {
                    player(host, this, &["What are the rewards?"])?;
                    20
                }
                3 => {
                    player(host, this, &["Got any tips that may help me?"])?;
                    30
                }
                4 => {
                    player(host, this, &["Thanks, bye!"])?;
                    40
                }
                _ => return Ok(true),
            },
            10 => {
                npc(
                    host,
                    this,
                    &[
                        "In this room you will see a maze within which one of",
                        "my fellow Guardians has been turned to stone for the",
                        "purpose of this exercise. You must move the statue",
                        "using your telekinetic grab spell to the exit square at",
                    ],
                )?;
                11
            }
            11 => {
                npc(
                    host,
                    this,
                    &[
                        "the edge of the maze to bring the Guardian back to life.",
                        "Simply stand on the side that you wish for the statue to",
                        "travel towards and cast the spell on the statue. Once",
                        "you have solved the maze, the statue will change back",
                    ],
                )?;
                12
            }
            12 => {
                npc(
                    host,
                    this,
                    &[
                        "into the Guardian and he will award you with",
                        "Telekinetic Pizazz Points and teleport you to the next",
                        "maze. You can switch to a better view of the maze by",
                        "selecting the 'Observe' option on the statue and return",
                    ],
                )?;
                13
            }
            13 => {
                npc(
                    host,
                    this,
                    &[
                        "your view to normal by selecting the same option again.",
                        "There is also a 'Reset' option on the statue just in case",
                        "things aren't going too well.",
                    ],
                )?;
                0
            }
            20 => {
                npc(
                    host,
                    this,
                    &[
                        "As well as the experience in casting magic, you will get",
                        "Telekinetic Pizazz Points for each maze successfully",
                        "solved and bonus points for completing five mazes in a",
                        "row without returning to the entrance.",
                    ],
                )?;
                21
            }
            21 => {
                npc(
                    host,
                    this,
                    &[
                        "should also note that you will occasionally be rewarded",
                        "with items when you put one of the enchanted orbs in",
                        "the floor.",
                    ],
                )?;
                0
            }
            30 => {
                npc(
                    host,
                    this,
                    &[
                        "Have a good look at the maze before you try to solve it",
                        "because this can save you time and runes required to",
                        "navigate the maze. Although you will still be getting",
                        "magic experience for moving the statue incorrectly, you",
                    ],
                )?;
                31
            }
            31 => {
                npc(
                    host,
                    this,
                    &[
                        "won't be progressing towards collecting Telekinetic",
                        "Pizazz Points. Lastly, all the mazes can be solved in ten",
                        "moves or less.",
                    ],
                )?;
                32
            }
            32 => {
                player(host, this, &["I see."])?;
                0
            }
            34 => {
                this.end(host)?;
                return Ok(true);
            }
            40 => {
                this.end(host)?;
                return Ok(true);
            }
            _ => return Ok(true),
        };
        this.set_stage(next);
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
