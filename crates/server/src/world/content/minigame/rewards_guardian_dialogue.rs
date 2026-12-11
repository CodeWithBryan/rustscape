//! `RewardsGuardianDialogue` (content/minigame/mta/RewardsGuardianDialogue.java).
//! The Rewards Guardian (3103) of the Mage Training Arena: before the
//! arena is started, a pointer to the Entrance Guardian; after, who he is
//! and the trade of Pizazz Points (the arena's shop).
//!
//! Checked against fixtures/rewards-guardian-dialogue
//! (oracle/rewards-guardian-dialogue); docs/mta-dialogues.md has the scope.
//! Its calls outside the dialogue library are [`mta_dialogues::Host`]'s.
//! `open` reads only how many arguments it has (more than one: the trade
//! option's `open(3103, plugin, true, true)`), so the plugin's `npc` stays
//! null and every `npc(...)` line is spoken by `getIds()[0]`.
//!
//! [`mta_dialogues::Host`]: super::mta_dialogues::Host
use super::mta_dialogues::{npc, player, player_of};
use crate::world::{
    content,
    dialogue::{Arg, NodeHandle, Plugin, PluginBody, Result},
};

/// An NPC id of getIds.
pub const NPC_3103: i32 = 3103;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.minigame.mta.RewardsGuardianDialogue",
    topic: "rewards-guardian-dialogue",
    live: true,
};
/// MageTrainingArenaPlugin's `newInstance` defines it (`ClassScanner.definePlugins`).
pub const DEFINED_BY: &str = "content.minigame.mta.MageTrainingArenaPlugin";

/// `RewardsGuardianDialogue`, the registered prototype (ClassScanner: `RewardsGuardianDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(RewardsGuardianDialogue)
}

/// `RewardsGuardianDialogue`.
pub struct RewardsGuardianDialogue;
impl<H: content::Host> PluginBody<H> for RewardsGuardianDialogue {
    fn class_name(&self) -> &str {
        "RewardsGuardianDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![NPC_3103])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, RewardsGuardianDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        if args.len() > 1 {
            npc(
                host,
                this,
                &["Have you spoken to my fellow guardian downstairs?"],
            )?;
            this.set_stage(4);
            return Ok(true);
        }
        player(host, this, &["Hi."])?;
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let started = host.mta_started(&player_of(this)?)?;
        let next = if !started {
            match this.stage() {
                0 => {
                    let l = [
                        "Greetings. Have you spoken to my fellow Guardian",
                        "downstairs?",
                    ];
                    npc(host, this, &l)?;
                    1
                }
                1 | 4 => {
                    player(host, this, &["Nope."])?;
                    this.stage() + 1
                }
                2 | 5 => {
                    npc(host, this, &["Well, you need to talk to him first."])?;
                    this.stage() + 1
                }
                3 | 6 => {
                    this.end(host)?;
                    return Ok(true);
                }
                _ => return Ok(true),
            }
        } else {
            match this.stage() {
                0 => {
                    npc(host, this, &["Greetings. What wisdom do you seek?"])?;
                    1
                }
                1 => {
                    let l = content::java_plugin::lines(&[
                        "Who are you?",
                        "Can I trade my Pizazz Points please?",
                        "Thanks, bye!",
                    ]);
                    this.options(host, &l)?;
                    2
                }
                2 => match button {
                    1 => {
                        player(host, this, &["Who are you?"])?;
                        10
                    }
                    2 => {
                        player(host, this, &["Can I trade my Pizazz Points please?"])?;
                        20
                    }
                    3 => {
                        this.end(host)?;
                        return Ok(true);
                    }
                    _ => return Ok(true),
                },
                10 => {
                    let l = [
                        "Me? I'm here to grant you rewards for any of the",
                        "Pizazz Points you may have earned in this training",
                        "arena. Like my fellow Guardians, I am part of the",
                        "arena and live to ensure its safe running.",
                    ];
                    npc(host, this, &l)?;
                    11
                }
                11 => {
                    player(host, this, &["I see."])?;
                    1
                }
                20 => {
                    npc(host, this, &["Why of course."])?;
                    21
                }
                21 => {
                    this.end(host)?;
                    let p = player_of(this)?;
                    host.mta_shop_open(&p)?;
                    return Ok(true);
                }
                30 => {
                    let l = [
                        "Well, we do stock a special book that you may be",
                        "interested in, which provides a comprehensive guide to",
                        "this training arena. It costs 200gp. Would like",
                        "one?",
                    ];
                    npc(host, this, &l)?;
                    31
                }
                _ => return Ok(true),
            }
        };
        this.set_stage(next);
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
