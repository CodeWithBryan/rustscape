//! `GeeDialogue` (content/region/misthalin/lumbridge/dialogue/GeeDialogue.java).
//! Gee (2237), who wanders north-east of Lumbridge castle: a greeting, three
//! options ("What's up?", the quests question, "Can I buy your stick?") and
//! a short exchange for each. It gives nothing.
//!
//! Checked against fixtures/gee-dialogue (oracle/gee-dialogue);
//! docs/gee-dialogue.md has the scope. It calls nothing outside the
//! dialogue library, so it has no `Host` of its own.
use crate::world::{
    content::{self, java_plugin as j},
    dialogue::{Arg, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result},
};

/// `GeeDialogue.getIds()`: Gee.
pub const GEE: i32 = 2237;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.lumbridge.dialogue.GeeDialogue",
    topic: "gee-dialogue",
    live: true,
};

/// `GeeDialogue`, the registered prototype (ClassScanner: `GeeDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(GeeDialogue)
}

/// `GeeDialogue`.
pub struct GeeDialogue;
impl<H: content::Host> PluginBody<H> for GeeDialogue {
    fn class_name(&self) -> &str {
        "GeeDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![GEE])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, GeeDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        j::npc_arg(this, args)?;
        let l = j::lines(&["Hello there, can I help you?"]);
        j::npc(host, this, Some(F::HalfGuilty), &l)?;
        this.set_stage(0);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let g = Some(F::HalfGuilty);
        let next = match this.stage() {
            0 => {
                let options = [
                    "What's up?",
                    "Are there any quests I can do here?",
                    "Can I buy your stick?",
                ];
                j::options(host, this, "Select an Option", &options)?;
                1
            }
            1 => match button {
                1 => {
                    j::player(host, this, g, &j::lines(&["What's up?"]))?;
                    10
                }
                2 => {
                    let l = j::lines(&["Do you know of any quests I can do?"]);
                    j::player(host, this, g, &l)?;
                    20
                }
                3 => {
                    j::player(host, this, g, &j::lines(&["Can I buy your stick?"]))?;
                    30
                }
                _ => return Ok(true),
            },
            10 => {
                j::npc(host, this, g, &j::lines(&["I assume the sky is up.."]))?;
                11
            }
            11 => {
                j::player(host, this, g, &j::lines(&["You assume?"]))?;
                12
            }
            12 => {
                let l = j::lines(&["Yeah, unfortunately I don't seem to be able to look up."]);
                j::npc(host, this, g, &l)?;
                13
            }
            20 => {
                j::npc(host, this, g, &j::lines(&["Nope, sorry."]))?;
                21
            }
            30 => {
                let l = j::lines(&[
                    "It's not a stick! I'll have you know it's a very powerful",
                    "staff!",
                ]);
                j::npc(host, this, Some(F::Furious), &l)?;
                31
            }
            31 => {
                let l = j::lines(&["Really? Show me what it can do!"]);
                j::player(host, this, g, &l)?;
                32
            }
            32 => {
                let l = j::lines(&["Um..It's a bit low on power at the moment.."]);
                j::npc(host, this, g, &l)?;
                33
            }
            33 => {
                j::player(host, this, g, &j::lines(&["It's a stick isn't it?"]))?;
                34
            }
            34 => {
                let l = j::lines(&[
                    "...Ok it's a stick.. But only while I save up for a staff.",
                    "Zaff in Varrock square sells them in his shop.",
                ]);
                j::npc(host, this, g, &l)?;
                35
            }
            35 => {
                j::player(host, this, g, &j::lines(&["Well good luck with that."]))?;
                36
            }
            13 | 21 | 36 => {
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
