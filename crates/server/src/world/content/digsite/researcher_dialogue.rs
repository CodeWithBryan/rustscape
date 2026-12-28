//! `ResearcherDialogue`
//! (content/region/misthalin/digsite/dialogue/ResearcherDialogue.kt). The
//! researcher at the Exam Centre (4568): one greeting, whose two branches
//! (The Dig Site complete or not, `isQuestComplete` read first) say the same.
//!
//! Checked against fixtures/researcher-dialogue (oracle/researcher-dialogue);
//! docs/the-dig-site.md has the scope.
use crate::world::{
    content::{
        self,
        digsite::the_dig_site as q,
        global::tool_leprechaun_dialogue::{increment, npcl, playerl},
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{
        self as d, END_DIALOGUE, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result,
    },
};

/// `NPCs.RESEARCHER_4568`.
pub const RESEARCHER: i32 = 4568;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.digsite.dialogue.ResearcherDialogue",
    topic: "researcher-dialogue",
    live: true,
};

/// `ResearcherDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(ResearcherDialogue)
}

/// `ResearcherDialogue`.
pub struct ResearcherDialogue;
impl<H: content::Host> PluginBody<H> for ResearcherDialogue {
    fn class_name(&self) -> &str {
        "ResearcherDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![RESEARCHER])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, ResearcherDialogue).map(Some)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let p = this.player().ok_or(d::Error::Null)?;
        // Both branches are the same three pages.
        quest_value(host, &p, q::THE_DIG_SITE, QuestCall::ApiIsComplete)?;
        match this.stage() {
            0 => {
                npcl(
                    host,
                    this,
                    F::Friendly,
                    "Hello there. What are you doing here?",
                )?;
                increment(this);
            }
            1 => {
                playerl(
                    host,
                    this,
                    F::Friendly,
                    "Just looking around at the moment.",
                )?;
                increment(this);
            }
            2 => {
                npcl(
                    host,
                    this,
                    F::Friendly,
                    "Well, feel free to talk to me should you come across anything you can't figure out.",
                )?;
                this.set_stage(END_DIALOGUE);
            }
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
