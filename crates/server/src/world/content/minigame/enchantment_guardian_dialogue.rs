//! `EnchantmentGuardianDialogue` (content/minigame/mta/EnchantmentGuardianDialogue.java).
//! The Enchantment Guardian (3100) in the Mage Training Arena's Enchanting Chamber: what the room is, its rewards and its tips.
//!
//! Checked against fixtures/enchantment-guardian-dialogue (oracle/enchantment-guardian-dialogue); docs/mta-dialogues.md has
//! the scope. It calls nothing outside the dialogue library, so it has no
//! `Host` of its own. `open` does not read its arguments: the plugin's `npc`
//! stays null and every `npc(...)` line is spoken by `getIds()[0]`.
use crate::world::{
    content,
    dialogue::{Arg, NodeHandle, Plugin, PluginBody, Result},
};

/// An NPC id of getIds.
pub const NPC_3100: i32 = 3100;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.minigame.mta.EnchantmentGuardianDialogue",
    topic: "enchantment-guardian-dialogue",
    live: true,
};
/// MageTrainingArenaPlugin's `newInstance` defines it (`ClassScanner.definePlugins`).
pub const DEFINED_BY: &str = "content.minigame.mta.MageTrainingArenaPlugin";

/// `EnchantmentGuardianDialogue`, the registered prototype (ClassScanner: `EnchantmentGuardianDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(EnchantmentGuardianDialogue)
}

fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, lines: &[&str]) -> Result<()> {
    this.npc_lines(host, &content::java_plugin::lines(lines))
        .map(drop)
}
fn player<H: content::Host>(host: &mut H, this: &Plugin<H>, lines: &[&str]) -> Result<()> {
    this.player_lines(host, &content::java_plugin::lines(lines))
        .map(drop)
}

/// `EnchantmentGuardianDialogue`.
pub struct EnchantmentGuardianDialogue;
impl<H: content::Host> PluginBody<H> for EnchantmentGuardianDialogue {
    fn class_name(&self) -> &str {
        "EnchantmentGuardianDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![NPC_3100])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, EnchantmentGuardianDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, _: &[Arg<H>]) -> Result<bool> {
        npc(
            host,
            this,
            &["Greetings young one. How can I enlighten you?"],
        )?;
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
                        "In this chamber you will see various piles of shapes. You",
                        "can pick up these shapes and enchant them using the",
                        "enchant jewelry spells. By enchanting these shapes,",
                        "you'll be converting them into orbs which you can be",
                    ],
                )?;
                11
            }
            11 => {
                npc(
                    host,
                    this,
                    &[
                        "placed in the hole in the centre. You will get",
                        "Enchantment Pizazz Points for every ten shapes that",
                        "you convert and the points you get depends on the",
                        "level of enchantment spell you cast. You will get a",
                    ],
                )?;
                12
            }
            12 => {
                npc(
                    host,
                    this,
                    &[
                        "bonus Pizazz Point for enchanting a certain shape at a",
                        "certain time, which I will periodically shout out. You will",
                        "also be rewarded with an item for every so many orbs",
                        "you deposit into the hole.",
                    ],
                )?;
                0
            }
            20 => {
                npc(
                    host,
                    this,
                    &[
                        "As well as the magic experience from casting your",
                        "enchantment spells, you will get Enchantment Pizazz",
                        "Points for converting so many shapes, plus a bonus",
                        "point for converting shape of the correct type. You",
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
                        "Try to guess or keep track of the time between the",
                        "change of the best shape to enchant. This means you",
                        "can be ready to run to a different shape when you",
                        "know it is about to change. Look out for the dragon",
                    ],
                )?;
                31
            }
            31 => {
                npc(
                    host,
                    this,
                    &["gems, as these will get you more Pizazz Points!"],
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
