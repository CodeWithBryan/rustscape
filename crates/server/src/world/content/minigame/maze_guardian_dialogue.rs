//! `MazeGuardianDialogue` (content/minigame/mta/MazeGuardianDialogue.java).
//! The Maze Guardian (3102), released from the statue of a solved
//! Telekinetic Theatre maze: another maze (he leaves, the theatre sets up
//! the next one) or not.
//!
//! Checked against fixtures/maze-guardian-dialogue
//! (oracle/maze-guardian-dialogue); docs/mta-dialogues.md has the scope.
//! Its calls outside the dialogue library are [`mta_dialogues::Host`]'s.
//! `open` stores `args[0]` as the plugin's `npc`.
//!
//! [`mta_dialogues::Host`]: super::mta_dialogues::Host
use super::mta_dialogues::{npc, player, player_of};
use crate::world::{
    content,
    dialogue::{Arg, Error, NodeHandle, Plugin, PluginBody, Result},
};

/// An NPC id of getIds.
pub const NPC_3102: i32 = 3102;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.minigame.mta.MazeGuardianDialogue",
    topic: "maze-guardian-dialogue",
    live: false,
};
/// MageTrainingArenaPlugin's `newInstance` defines it (`ClassScanner.definePlugins`).
pub const DEFINED_BY: &str = "content.minigame.mta.MageTrainingArenaPlugin";

/// `MazeGuardianDialogue`, the registered prototype (ClassScanner: `MazeGuardianDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(MazeGuardianDialogue)
}

/// `MazeGuardianDialogue`.
pub struct MazeGuardianDialogue;
impl<H: content::Host> PluginBody<H> for MazeGuardianDialogue {
    fn class_name(&self) -> &str {
        "MazeGuardianDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![NPC_3102])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, MazeGuardianDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        content::java_plugin::npc_arg(this, args)?;
        player(host, this, &["Hi!"])?;
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let next = match this.stage() {
            0 => {
                let l = [
                    "Well done on releasing me. Would you like to try",
                    "another maze?",
                ];
                npc(host, this, &l)?;
                1
            }
            1 => {
                let l = content::java_plugin::lines(&["Yes please!", "No thanks."]);
                this.options(host, &l)?;
                2
            }
            2 => match button {
                1 => {
                    player(host, this, &["Yes please!"])?;
                    5
                }
                2 => {
                    player(host, this, &["No thanks."])?;
                    3
                }
                _ => return Ok(true),
            },
            3 => {
                let l = [
                    "Very well. Talk to me if you want to move onto the",
                    "next maze, or you can return to the entrance hall",
                    "through the portal.",
                ];
                npc(host, this, &l)?;
                4
            }
            4 => {
                this.end(host)?;
                return Ok(true);
            }
            5 => {
                npc(host, this, &["Very well, I shall teleport you."])?;
                6
            }
            6 => {
                let guardian = this.npc().ok_or(Error::Null)?;
                host.npc_clear(&guardian)?;
                let p = player_of(this)?;
                host.mta_telekinetic_zone(&p)?;
                host.mta_telekinetic_set_up(&p)?;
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
