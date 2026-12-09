//! `WanderingImplingDialogue` (content/minigame/puropuro/WanderingImplingDialogue.java).
//! The wandering impling (6073) of Puro-Puro: the player's question and
//! nine pages about what implings want, then the end.
//!
//! Checked against fixtures/wandering-impling-dialogue
//! (oracle/wandering-impling-dialogue); docs/wandering-impling-dialogue.md has the
//! scope. It calls nothing outside the dialogue library, so it has no
//! `Host` of its own. `open` overrides the base without reading its
//! arguments: the plugin's `npc` stays null and every `npc(...)` line is
//! spoken by `getIds()[0]`.
use crate::world::{
    content,
    dialogue::{Arg, NodeHandle, Plugin, PluginBody, Result},
};

/// An NPC id of getIds.
pub const NPC_6073: i32 = 6073;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.minigame.puropuro.WanderingImplingDialogue",
    topic: "wandering-impling-dialogue",
    live: true,
};
/// PuroPuroPlugin's `newInstance` defines it (`ClassScanner.definePlugin`).
pub const DEFINED_BY: &str = "content.minigame.puropuro.PuroPuroPlugin";

/// `WanderingImplingDialogue`, the registered prototype (ClassScanner: `WanderingImplingDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(WanderingImplingDialogue)
}

fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, lines: &[&str]) -> Result<()> {
    this.npc_lines(host, &content::java_plugin::lines(lines))
        .map(drop)
}
fn player<H: content::Host>(host: &mut H, this: &Plugin<H>, lines: &[&str]) -> Result<()> {
    this.player_lines(host, &content::java_plugin::lines(lines))
        .map(drop)
}

/// The pages of stages 0 to 8: (the NPC speaks, the lines).
const PAGES: [(bool, &[&str]); 9] = [
    (
        true,
        &[
            "This is my home, mundane human! What do you have",
            "in your pockets? Something tasty?",
        ],
    ),
    (
        false,
        &[
            "Stay out of my pockets! I don't have anything that you",
            "want.",
        ],
    ),
    (true, &["Ah, but do you have anything that *you* want?"]),
    (false, &["Of course I do!"]),
    (true, &["Then you have something that implings want."]),
    (false, &["Eh?"]),
    (
        true,
        &[
            "We want things you people want. They are tasty to us!",
            "The more you want them, the tastier they are!",
        ],
    ),
    (
        false,
        &[
            "So, you collect things that humans want? Interesting...",
            "So, what would happen if I caught an impling in a",
            "butterfly net?",
        ],
    ),
    (
        true,
        &[
            "Don't do that! That would be cruel. But chase us, yes!",
            "That is good. Implings that are not easy to catch. Especially",
            "ones with tasty food.",
        ],
    ),
];

/// `WanderingImplingDialogue`.
pub struct WanderingImplingDialogue;
impl<H: content::Host> PluginBody<H> for WanderingImplingDialogue {
    fn class_name(&self) -> &str {
        "WanderingImplingDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![NPC_6073])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, WanderingImplingDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, _: &[Arg<H>]) -> Result<bool> {
        player(host, this, &["Hello. So, what is this place?"])?;
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let stage = this.stage();
        match stage {
            0..=8 => {
                let (by_npc, lines) = PAGES[stage as usize];
                if by_npc {
                    npc(host, this, lines)?;
                } else {
                    player(host, this, lines)?;
                }
                this.set_stage(stage + 1);
            }
            9 => this.end(host)?,
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
