//! `ToolLeprechaunOnVacationDialogue` (content/global/skill/farming/ToolLeprechaunDialogue.kt).
//! Leprechaun Larry on vacation (4965), up a mountain: the tool store
//! (`openInterface(player, 125)`), why he sunbathes there, and his shop
//! (`npc.openShop(player)`); he takes nobody to Winkin's Farm.
//!
//! Checked against fixtures/tool-leprechaun-on-vacation-dialogue
//! (oracle/tool-leprechaun-on-vacation-dialogue); docs/farming.md has the
//! scope. It calls nothing outside the dialogue library and the shared
//! services.
use super::tool_leprechaun_dialogue::{increment, npc, npcl, open_store, playerl, topic};
use crate::world::{
    content,
    dialogue::{
        self as d, END_DIALOGUE, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result,
    },
};

/// `NPCs.TOOL_LEPRECHAUN_4965`.
pub const VACATION_LEPRECHAUN: i32 = 4965;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.global.skill.farming.ToolLeprechaunOnVacationDialogue",
    topic: "tool-leprechaun-on-vacation-dialogue",
    live: true,
};

/// `ToolLeprechaunOnVacationDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(OnVacation)
}

/// `ToolLeprechaunOnVacationDialogue`.
pub struct OnVacation;
impl<H: content::Host> PluginBody<H> for OnVacation {
    fn class_name(&self) -> &str {
        "ToolLeprechaunOnVacationDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![VACATION_LEPRECHAUN])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, OnVacation).map(Some)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let (happy, a, n) = (F::OldHappy, F::Asking, F::Neutral);
        match this.stage() {
            0 => {
                npc(
                    host,
                    this,
                    happy,
                    &[
                        "Aye, top o' th' mornin' to ya!",
                        "Are ye wantin' help with th' tool store?",
                    ],
                )?;
                this.set_stage(2);
            }
            2 => {
                let topics = [
                    topic(n, "Yes please.", 10, false),
                    topic(
                        F::Thinking,
                        "Why are you sunbathing up a mountain?",
                        3,
                        false,
                    ),
                    topic(n, "No thanks, I'll keep hold of my stuff.", 20, false),
                    topic(a, "Would you like to trade?", 12, false),
                ];
                this.show_topics(host, &topics)?;
            }
            3 => {
                npcl(
                    host,
                    this,
                    happy,
                    "We tool leprechauns work hard, that we do. An'nary a penny do we get in return. So ye cannae begrudge me mah holiday an' a wee drink or twelve!",
                )?;
                increment(this);
            }
            4 => {
                playerl(
                    host,
                    this,
                    F::Thinking,
                    "Yes, very nice, but why are you sunbathing up a mountain? Surely a beach would be more appropriate?",
                )?;
                increment(this);
            }
            5 => {
                npcl(
                    host,
                    this,
                    happy,
                    "Ahh, but I likes th' ruggedy mountain, ye see. Also, I ha' a terrible allergy to sand.",
                )?;
                increment(this);
            }
            6 => {
                playerl(host, this, n, "Fair enough, I suppose.")?;
                increment(this);
            }
            7 => {
                npcl(
                    host,
                    this,
                    happy,
                    "So were ye wantin' help with th' tool store?",
                )?;
                increment(this);
            }
            8 => {
                let topics = [
                    topic(n, "Yes, please.", 10, false),
                    topic(n, "No thanks, I'll keep hold of my stuff.", 20, false),
                ];
                this.show_topics(host, &topics)?;
            }
            10 => open_store(host, this)?,
            12 => {
                npcl(host, this, happy, "Sure, have a look.")?;
                increment(this);
            }
            13 => {
                // `end().also { npc.openShop(player) }`.
                this.end(host)?;
                let npc = this.npc().ok_or(d::Error::Null)?;
                let player = this.player().ok_or(d::Error::Null)?;
                host.open_shop(&npc, &player)?;
            }
            20 => {
                npcl(
                    host,
                    this,
                    F::OldNormal,
                    "Ye must be dafter than ye look if ye likes luggin' yer tools everywhere ye goes!",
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
