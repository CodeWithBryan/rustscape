//! `CharmedWarriorDialogue` (content/minigame/mta/CharmedWarriorDialogue.java).
//! The four charmed warriors of the Mage Training Arena (3104-3107): a
//! greeting by type, then two to four lines each.
//!
//! Checked against fixtures/charmed-warrior-dialogue
//! (oracle/charmed-warrior-dialogue); docs/mta-dialogues.md has
//! the scope. It calls nothing outside the dialogue library, so it has no
//! `Host` of its own. `open` stores `args[0]` as the plugin's `npc` and both
//! `open` and every `handle` switch on that NPC's id (a null NPC fails the
//! read, as `npc.getId()` does).
use crate::world::{
    content,
    dialogue::{Arg, Error, NodeHandle, Plugin, PluginBody, Result},
};

/// The NPC ids of getIds, in its order.
pub const NPCS: [i32; 4] = [3106, 3107, 3104, 3105];

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.minigame.mta.CharmedWarriorDialogue",
    topic: "charmed-warrior-dialogue",
    live: true,
};
/// MageTrainingArenaPlugin's `newInstance` defines it (`ClassScanner.definePlugins`).
pub const DEFINED_BY: &str = "content.minigame.mta.MageTrainingArenaPlugin";

/// `CharmedWarriorDialogue`, the registered prototype (ClassScanner: `CharmedWarriorDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(CharmedWarriorDialogue)
}

fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, lines: &[&str]) -> Result<()> {
    this.npc_lines(host, &content::java_plugin::lines(lines))
        .map(drop)
}
fn player<H: content::Host>(host: &mut H, this: &Plugin<H>, lines: &[&str]) -> Result<()> {
    this.player_lines(host, &content::java_plugin::lines(lines))
        .map(drop)
}

/// `npc.getId()` on the plugin's field: null is a NullPointerException.
fn npc_id<H: content::Host>(host: &mut H, this: &Plugin<H>) -> Result<i32> {
    let npc = this.npc().ok_or(Error::Null)?;
    host.npc_id(&npc)
}

/// `CharmedWarriorDialogue`.
pub struct CharmedWarriorDialogue;
impl<H: content::Host> PluginBody<H> for CharmedWarriorDialogue {
    fn class_name(&self) -> &str {
        "CharmedWarriorDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(NPCS.to_vec())
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, CharmedWarriorDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        content::java_plugin::npc_arg(this, args)?;
        match npc_id(host, this)? {
            3105 | 3104 => player(host, this, &["Is there anybody there?"])?,
            _ => player(host, this, &["Hello?"])?,
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let stage = this.stage();
        let next = match (npc_id(host, this)?, stage) {
            (3107, 0) => {
                npc(host, this, &["Can't you see I'm busy?"])?;
                1
            }
            (3107, 1) => {
                player(host, this, &["Well, I can't really see YOU."])?;
                2
            }
            (3106, 0) => {
                let l = [
                    "Hey! You haven't paid for your Magic Training Arena",
                    "Membership money!",
                ];
                npc(host, this, &l)?;
                1
            }
            (3106, 1) => {
                player(host, this, &["You're lying. I can see right through you!"])?;
                2
            }
            (3106, 2) => {
                npc(host, this, &["Oh, HA HA, very funny."])?;
                3
            }
            (3105, 0) => {
                npc(
                    host,
                    this,
                    &["Wooo wooo! Be afraid for I'm a scary ghost. Wooo!"],
                )?;
                1
            }
            (3105, 1) => {
                player(host, this, &["Er, whatever."])?;
                2
            }
            (3104, 0) => {
                npc(host, this, &["What do you think?"])?;
                1
            }
            (3107, 2) | (3106, 3) | (3105, 2) | (3104, 1) => {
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
