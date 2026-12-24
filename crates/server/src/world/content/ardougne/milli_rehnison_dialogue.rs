//! `MilliRehnisonDialogue` (content/region/kandarin/ardougne/quest/plaguecity/dialogue/MilliRehnisonDialogue.kt).
//! Milli Rehnison (724), who saw Elena taken: at Plague City stage 9 she
//! names the boarded-up house (stage 11); later she asks after Elena.
//!
//! Checked against fixtures/milli-rehnison-dialogue (oracle/milli-rehnison-dialogue), which compiles the
//! class with the original PlagueCity under the quest kit's overlay;
//! docs/plague-city.md has the scope. Quest calls go through Rune Mysteries'
//! quest service; the rest is the dialogue library's and the shared services.
use super::pc::{self, npc, npcl, player_of, playerl};
use crate::world::{
    content,
    dialogue::{
        self as d, END_DIALOGUE, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result,
    },
};

/// `NPCs.MILLI_REHNISON_724`.
pub const MILLI: i32 = 724;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.kandarin.ardougne.quest.plaguecity.dialogue.MilliRehnisonDialogue",
    topic: "milli-rehnison-dialogue",
    live: true,
};

/// `MilliRehnisonDialogue`, the registered prototype (ClassScanner: `MilliRehnisonDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(MilliRehnisonDialogue)
}

/// `MilliRehnisonDialogue`.
pub struct MilliRehnisonDialogue;
impl<H: content::Host> PluginBody<H> for MilliRehnisonDialogue {
    fn class_name(&self) -> &str {
        "MilliRehnisonDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![MILLI])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        pc::new_instance(host, player, MilliRehnisonDialogue)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<bool> {
        content::java_plugin::npc_arg(this, args)?;
        let p = player_of(this)?;
        if pc::repository_stage(host, &p)? == 9 {
            let l = "Hello. Your parents say you saw what happened to Elena...";
            playerl(host, this, F::Friendly, l, None)?;
        } else {
            npcl(
                host,
                this,
                F::ChildFriendly,
                "Any luck finding Elena yet?",
                None,
            )?;
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let _ = button;
        let p = player_of(this)?;
        let end = Some(END_DIALOGUE);
        let _ = (&p, end);
        match pc::stage(host, &p)? {
            9 => match this.stage() {
                1 => {
                    let l = [
                        "*sniff* Yes I was near the south east corner when I",
                        "saw Elena walking by. I was about to run to greet her",
                        "when some men jumped out. They shoved a sack over",
                        "her head and dragged her into a building.",
                    ];
                    npc(host, this, F::ChildSad, &l, None)?;
                }
                2 => playerl(host, this, F::Friendly, "Which building?", None)?,
                3 => {
                    npcl(
                        host,
                        this,
                        F::ChildNormal,
                        "It was the boarded up building with no windows in the south east corner of West Ardougne.",
                        end,
                    )?;
                    pc::set_stage(host, &p, 11)?;
                }
                _ => {}
            },
            10..=98 => match this.stage() {
                1 => playerl(host, this, F::Friendly, "Not yet...", None)?,
                2 => npcl(
                    host,
                    this,
                    F::ChildFriendly,
                    "I wish you luck, she did a lot for us.",
                    end,
                )?,
                _ => {}
            },
            99..=100 => match this.stage() {
                1 => playerl(
                    host,
                    this,
                    F::Friendly,
                    "Yes, she is safe at home now.",
                    None,
                )?,
                2 => npcl(
                    host,
                    this,
                    F::ChildFriendly,
                    "That's good to hear, she helped us a lot.",
                    end,
                )?,
                _ => {}
            },
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
