//! `TedRehnisonDialogue` (content/region/kandarin/ardougne/quest/plaguecity/dialogue/TedRehnisonDialogue.kt).
//! Ted Rehnison (721): before Plague City stage 9 he sends the player
//! away; at 9 he tells of Elena's kidnapping; later he asks after Elena.
//!
//! Checked against fixtures/ted-rehnison-dialogue (oracle/ted-rehnison-dialogue), which compiles the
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

/// `NPCs.TED_REHNISON_721`.
pub const TED: i32 = 721;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.kandarin.ardougne.quest.plaguecity.dialogue.TedRehnisonDialogue",
    topic: "ted-rehnison-dialogue",
    live: true,
};

/// `TedRehnisonDialogue`, the registered prototype (ClassScanner: `TedRehnisonDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(TedRehnisonDialogue)
}

/// `TedRehnisonDialogue`.
pub struct TedRehnisonDialogue;
impl<H: content::Host> PluginBody<H> for TedRehnisonDialogue {
    fn class_name(&self) -> &str {
        "TedRehnisonDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![TED])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        pc::new_instance(host, player, TedRehnisonDialogue)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<bool> {
        content::java_plugin::npc_arg(this, args)?;
        let p = player_of(this)?;
        if pc::repository_stage(host, &p)? == 9 {
            let l = "Hi, I hear a woman called Elena is staying here.";
            playerl(host, this, F::Neutral, l, None)?;
        } else if pc::repository_stage(host, &p)? > 9 {
            npcl(host, this, F::Friendly, "Any luck finding Elena yet?", None)?;
        } else {
            let end = Some(END_DIALOGUE);
            npcl(host, this, F::Friendly, "Go away. We don't want any.", end)?;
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
                1 => npcl(
                    host,
                    this,
                    F::Friendly,
                    "Yes she was staying here, but slightly over a week ago she was getting ready to go back. However she never managed to leave. My daughter Milli was playing near the west wall when she saw some shadowy figures jump",
                    None,
                )?,
                2 => {
                    let l = [
                        "out and grab her. Milli is upstairs if you wish to speak",
                        "to her.",
                    ];
                    npc(host, this, F::Friendly, &l, end)?;
                }
                _ => {}
            },
            10..=98 => match this.stage() {
                1 => playerl(host, this, F::Friendly, "Not yet...", None)?,
                2 => npcl(
                    host,
                    this,
                    F::Friendly,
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
                    F::Friendly,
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
