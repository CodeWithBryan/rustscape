//! `MiningtutorDialogue` (content/region/misthalin/lumbridge/dialogue/MiningtutorDialogue.java).
//! The Lumbridge mining tutor (4902): a menu of the basics, mining quests
//! and goodbye, each leading back to it. It gives no items.
//!
//! Checked against fixtures/miningtutor-dialogue (oracle/miningtutor-dialogue);
//! docs/lumbridge-tutors.md has the scope. It calls nothing outside the
//! dialogue library.
use crate::world::{
    content::{self, java_plugin as j},
    dialogue::{Arg, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result},
};

/// `NPCs.MINING_TUTOR_4902`.
pub const MINING_TUTOR: i32 = 4902;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.lumbridge.dialogue.MiningtutorDialogue",
    topic: "miningtutor-dialogue",
    live: true,
};

/// `MiningtutorDialogue`, the registered prototype (ClassScanner: `MiningtutorDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(MiningtutorDialogue)
}

const MENU: [&str; 3] = [
    "Can you teach me the basics of mining please?",
    "Are there any mining related quests?",
    "Goodbye.",
];

/// `MiningtutorDialogue`.
pub struct MiningtutorDialogue;
impl<H: content::Host> PluginBody<H> for MiningtutorDialogue {
    fn class_name(&self) -> &str {
        "MiningtutorDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![MINING_TUTOR])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, MiningtutorDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        j::npc_arg(this, args)?;
        j::options(host, this, "Select an Option", &MENU)?;
        this.set_stage(0);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let g = Some(F::HalfGuilty);
        let next = match this.stage() {
            0 => match button {
                1 => {
                    let l = j::lines(&["Can you teach me the basics of mining please?"]);
                    j::player(host, this, g, &l)?;
                    10
                }
                2 => {
                    // "are", not "any", as the original has it.
                    let l = j::lines(&["Are there are mining related quests?"]);
                    j::player(host, this, g, &l)?;
                    20
                }
                3 => {
                    j::player(host, this, g, &j::lines(&["Goodbye."]))?;
                    30
                }
                _ => return Ok(true),
            },
            10 => {
                let l = j::lines(&[
                    "If you want to know what ore's in a rock before you",
                    "mine it, right-click the rock and select prospect from the",
                    "menu, it will take a little time, but you'll find out what's",
                    "in the rock before you mine.",
                ]);
                j::npc(host, this, g, &l)?;
                11
            }
            11 => {
                let l = j::lines(&[
                    "You can also tell the ore you'll get from the colour of",
                    "the rock.",
                ]);
                j::npc(host, this, g, &l)?;
                12
            }
            12 => {
                let l = j::lines(&[
                    "To mine, simply click on the rock to mine it, but make",
                    "sue you have your pick with you.",
                ]);
                j::npc(host, this, g, &l)?;
                13
            }
            13 => {
                let l = j::lines(&[
                    "When you have a full inventory, take it to the bank,",
                    "you can find it on the roof of the castle in Lumbridge.",
                ]);
                j::npc(host, this, g, &l)?;
                14
            }
            14 | 21 => {
                j::options(host, this, "Select an Option", &MENU)?;
                0
            }
            20 => {
                let l = j::lines(&[
                    "Oh yes, if you haven't already, speak to Doric who can",
                    "be found around the anvils north of Falador. I'm sure",
                    "he can help you out.",
                ]);
                j::npc(host, this, g, &l)?;
                21
            }
            30 => {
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
