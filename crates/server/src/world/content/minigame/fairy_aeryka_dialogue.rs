//! `FairyAerykaDialogue` (content/minigame/puropuro/FairyAerykaDialogue.java).
//! Fairy Aeryka (6072), by the crop circle outside Zanaris: her greeting
//! ("It's still here."), the crop circle talk and a four-way menu about
//! Puro-Puro, the implings and dragon equipment.
//!
//! Checked against fixtures/fairy-aeryka-dialogue
//! (oracle/fairy-aeryka-dialogue); docs/fairy-aeryka-dialogue.md has the
//! scope. It calls nothing outside the dialogue library, so it has no
//! `Host` of its own. `open` overrides the base without reading its
//! arguments: the plugin's `npc` stays null and every `npc(...)` line is
//! spoken by `getIds()[0]`.
use crate::world::{
    content,
    dialogue::{Arg, NodeHandle, Plugin, PluginBody, Result},
};

/// An NPC id of getIds.
pub const NPC_6072: i32 = 6072;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.minigame.puropuro.FairyAerykaDialogue",
    topic: "fairy-aeryka-dialogue",
    live: true,
};
/// PuroPuroPlugin's `newInstance` defines it (`ClassScanner.definePlugin`).
pub const DEFINED_BY: &str = "content.minigame.puropuro.PuroPuroPlugin";

/// `FairyAerykaDialogue`, the registered prototype (ClassScanner: `FairyAerykaDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(FairyAerykaDialogue)
}

fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, lines: &[&str]) -> Result<()> {
    this.npc_lines(host, &content::java_plugin::lines(lines))
        .map(drop)
}
fn player<H: content::Host>(host: &mut H, this: &Plugin<H>, lines: &[&str]) -> Result<()> {
    this.player_lines(host, &content::java_plugin::lines(lines))
        .map(drop)
}

/// `FairyAerykaDialogue`.
pub struct FairyAerykaDialogue;
impl<H: content::Host> PluginBody<H> for FairyAerykaDialogue {
    fn class_name(&self) -> &str {
        "FairyAerykaDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![NPC_6072])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, FairyAerykaDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, _: &[Arg<H>]) -> Result<bool> {
        npc(host, this, &["It's still here."])?;
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let next = match this.stage() {
            0 => {
                player(host, this, &["Pardon?"])?;
                1
            }
            1 => {
                npc(
                    host,
                    this,
                    &["It's still here. The crop circle is still here."],
                )?;
                2
            }
            2 => {
                let l = [
                    "Oh yes, thanks Aery. It didn't go anywhere in the",
                    "meantime, then?",
                ];
                player(host, this, &l)?;
                3
            }
            3 => {
                npc(host, this, &["Nope. It just sat there."])?;
                4
            }
            4 => {
                let l = [
                    "Jolly good. I can come back and visit Puro-Puro",
                    "whenever I want then. Brilliant!",
                ];
                player(host, this, &l)?;
                5
            }
            5 => {
                let l = content::java_plugin::lines(&[
                    "What's in Puro-Puro?",
                    "So what are these implings then?",
                    "I've heard I may find dragon equipment in Puro-Puro?",
                    "No, bye!",
                ]);
                this.options(host, &l)?;
                6
            }
            6 => match button {
                1 => {
                    player(host, this, &["What's in Puro-Puro?"])?;
                    10
                }
                2 => {
                    player(host, this, &["So what are these implings then?"])?;
                    20
                }
                3 => {
                    let l = ["I've heard I may find dragon equipment in Puro-Puro?"];
                    player(host, this, &l)?;
                    30
                }
                4 => {
                    player(host, this, &["No, bye!"])?;
                    40
                }
                _ => return Ok(true),
            },
            10 => {
                npc(host, this, &["Implings...and wheat."])?;
                99
            }
            20 => {
                let l = [
                    "Well, no-one know for sure. The mischievous little",
                    "creatures are probably related to imps. And they fly as",
                    "well.",
                ];
                npc(host, this, &l)?;
                21
            }
            21 => {
                let l = [
                    "Also, like imps, they love collecting things. I'm not sure",
                    "why, though. They also seem to like being chased.",
                ];
                npc(host, this, &l)?;
                22
            }
            22 => {
                let l = [
                    "So how would I get hold of what they are carrying,",
                    "then?",
                ];
                player(host, this, &l)?;
                23
            }
            23 => {
                let l = [
                    "Catch them, I suppose I don't know really. Why would",
                    "you want to?",
                ];
                npc(host, this, &l)?;
                24
            }
            30 => {
                let l = [
                    "Really? You humans like that stuff a lot, don't you? I",
                    "don't like really old stuff myself.",
                ];
                npc(host, this, &l)?;
                31
            }
            40 => {
                npc(host, this, &["See you around!"])?;
                99
            }
            24 | 31 | 99 => {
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
