//! `GraveyardGuardianDialogue` (content/minigame/mta/GraveyardGuardianDialogue.java).
//! The Graveyard Guardian (3101) in the Mage Training Arena's Creature Graveyard: what the room is, its rewards and its tips.
//!
//! Checked against fixtures/graveyard-guardian-dialogue (oracle/graveyard-guardian-dialogue); docs/mta-dialogues.md has
//! the scope. It calls nothing outside the dialogue library, so it has no
//! `Host` of its own. `open` does not read its arguments: the plugin's `npc`
//! stays null and every `npc(...)` line is spoken by `getIds()[0]`.
use crate::world::{
    content,
    dialogue::{Arg, NodeHandle, Plugin, PluginBody, Result},
};

/// An NPC id of getIds.
pub const NPC_3101: i32 = 3101;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.minigame.mta.GraveyardGuardianDialogue",
    topic: "graveyard-guardian-dialogue",
    live: true,
};
/// MageTrainingArenaPlugin's `newInstance` defines it (`ClassScanner.definePlugins`).
pub const DEFINED_BY: &str = "content.minigame.mta.MageTrainingArenaPlugin";

/// `GraveyardGuardianDialogue`, the registered prototype (ClassScanner: `GraveyardGuardianDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(GraveyardGuardianDialogue)
}

fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, lines: &[&str]) -> Result<()> {
    this.npc_lines(host, &content::java_plugin::lines(lines))
        .map(drop)
}
fn player<H: content::Host>(host: &mut H, this: &Plugin<H>, lines: &[&str]) -> Result<()> {
    this.player_lines(host, &content::java_plugin::lines(lines))
        .map(drop)
}

/// `GraveyardGuardianDialogue`.
pub struct GraveyardGuardianDialogue;
impl<H: content::Host> PluginBody<H> for GraveyardGuardianDialogue {
    fn class_name(&self) -> &str {
        "GraveyardGuardianDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![NPC_3101])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, GraveyardGuardianDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, _: &[Arg<H>]) -> Result<bool> {
        player(host, this, &["Hello."])?;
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
                        "Have you noticed all the bones around the room? These",
                        "are teleported here from all over Gielinor to help",
                        "clean up the landscape of countless bones left behind",
                        "from combat. What better use for these bones than to",
                    ],
                )?;
                11
            }
            11 => {
                npc(
                    host,
                    this,
                    &[
                        "convert them to nutritious fruit to be eaten by you",
                        "mortals? You have to use your Bones to Bannas spell",
                        "to convert the bones and then  place them in the holes",
                        "on the walls to earn Graveyard Pizazz Points.",
                    ],
                )?;
                12
            }
            12 => {
                npc(
                    host,
                    this,
                    &[
                        "Unluckily for you, your health will constantly decrease",
                        "from getting hit by these dropping bones so you will",
                        "probably want to eat some of the bananas yourself to",
                        "increase your stay here.",
                    ],
                )?;
                0
            }
            20 => {
                npc(
                    host,
                    this,
                    &[
                        "You will get experience from casting your bones to",
                        "bananas spell and you will get Graveyard Pizazz Points",
                        "when you put the bananas though the wall.",
                        "Occasionally you will also be credited with a runestone",
                    ],
                )?;
                21
            }
            21 => {
                npc(host, this, &["to help you in your future spell casting."])?;
                0
            }
            30 => {
                npc(
                    host,
                    this,
                    &[
                        "Different bones will provide you with different numbers",
                        "of bananas, so try to find the best type. Collect enough",
                        "points and you will be able to buy a 'Bones to Peaches'",
                        "spell from my fellow guardian above the entrance hall.",
                    ],
                )?;
                31
            }
            31 => {
                npc(
                    host,
                    this,
                    &[
                        "This spell can be used here just like the bones to",
                        "bananas spell, except this spell will give you even more",
                        "experience and the peaches will restore more health!",
                    ],
                )?;
                32
            }
            32 => {
                player(host, this, &["I see."])?;
                33
            }
            33 => {
                npc(
                    host,
                    this,
                    &[
                        "Oh, and a word of warning: should you decide to leave",
                        "this room by a method other than the exit portals, you",
                        "will be teleported to the entrance and have any items",
                        "that you picked up in the room removed.",
                    ],
                )?;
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
