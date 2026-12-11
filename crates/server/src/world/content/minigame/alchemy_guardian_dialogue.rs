//! `AlchemyGuardianDialogue` (content/minigame/mta/AlchemyGuardianDialogue.java).
//! The Alchemy Guardian (3099) in the Mage Training Arena's Alchemists' Playground: what the room is, its rewards and its tips.
//!
//! Checked against fixtures/alchemy-guardian-dialogue (oracle/alchemy-guardian-dialogue); docs/mta-dialogues.md has
//! the scope. It calls nothing outside the dialogue library, so it has no
//! `Host` of its own. `open` does not read its arguments: the plugin's `npc`
//! stays null and every `npc(...)` line is spoken by `getIds()[0]`.
use crate::world::{
    content,
    dialogue::{Arg, NodeHandle, Plugin, PluginBody, Result},
};

/// An NPC id of getIds.
pub const NPC_3099: i32 = 3099;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.minigame.mta.AlchemyGuardianDialogue",
    topic: "alchemy-guardian-dialogue",
    live: true,
};
/// MageTrainingArenaPlugin's `newInstance` defines it (`ClassScanner.definePlugins`).
pub const DEFINED_BY: &str = "content.minigame.mta.MageTrainingArenaPlugin";

/// `AlchemyGuardianDialogue`, the registered prototype (ClassScanner: `AlchemyGuardianDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(AlchemyGuardianDialogue)
}

fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, lines: &[&str]) -> Result<()> {
    this.npc_lines(host, &content::java_plugin::lines(lines))
        .map(drop)
}
fn player<H: content::Host>(host: &mut H, this: &Plugin<H>, lines: &[&str]) -> Result<()> {
    this.player_lines(host, &content::java_plugin::lines(lines))
        .map(drop)
}

/// `AlchemyGuardianDialogue`.
pub struct AlchemyGuardianDialogue;
impl<H: content::Host> PluginBody<H> for AlchemyGuardianDialogue {
    fn class_name(&self) -> &str {
        "AlchemyGuardianDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![NPC_3099])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, AlchemyGuardianDialogue).map(Some)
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
                        "In this room you will see various cupboards. It is your",
                        "task to search the cupboards to find items to turn into",
                        "gold using your low or high alchemy spells. You must",
                        "deposit the money in the receptacle at the end of the",
                    ],
                )?;
                11
            }
            11 => {
                npc(
                    host,
                    this,
                    &[
                        "hall in order to receive your Alchemist Pizazz Points,",
                        "otherwise the money will be taken from you as you",
                        "leave through the portal. This money is used for the",
                        "upkeep of the training arena as well as magic shops all",
                    ],
                )?;
                12
            }
            12 => {
                npc(
                    host,
                    this,
                    &[
                        "around Gielinor. Keep an eye on the cost of each",
                        "item as these will change from time-to-time, as will the",
                        "location of the items. Occasionally one of the items will",
                        "be indicated as costing no runestones to convert to",
                    ],
                )?;
                13
            }
            13 => {
                npc(host, this, &["money."])?;
                0
            }
            20 => {
                npc(
                    host,
                    this,
                    &[
                        "You will get experience from casting the alchemist",
                        "spells, as well as 1 Alchemist Pizazz Point for every 100",
                        "coins you deposit, and 10% of the coins you deposit will",
                        "be given to you as you leave. Keep in mind that you",
                    ],
                )?;
                21
            }
            21 => {
                npc(
                    host,
                    this,
                    &[
                        "will not be able to take more than 1000 coins back out",
                        "with you.",
                    ],
                )?;
                0
            }
            30 => {
                npc(
                    host,
                    this,
                    &[
                        "You must remember to keep ane eye on the various",
                        "costs of the itmes. If you watch the movements of the",
                        "other players, you might be able to guess which are the",
                        "best places to visit. You will get 1 Pizazz Point for",
                    ],
                )?;
                31
            }
            31 => {
                npc(
                    host,
                    this,
                    &[
                        "every 100 coins, so if you have 190 coins, why not get",
                        "an extra 10?",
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
