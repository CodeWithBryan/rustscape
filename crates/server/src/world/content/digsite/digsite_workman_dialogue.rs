//! `DigsiteWorkmanDialogue`
//! (content/region/misthalin/digsite/quest/thedigsite/DigsiteWorkmanDialogue.kt).
//! The Dig Site workmen (613, 4564, 4565): their small talk. The class is
//! also an InteractionListener (the invitation letter used on a workman,
//! opening [`letter_file`], `DigsiteWorkmanDialogueFile`: stage 7 to 8),
//! which the live binding registers (world/live/dig_site.rs); that file has
//! no corpus (docs/the-dig-site.md).
//!
//! Checked against fixtures/digsite-workman-dialogue
//! (oracle/digsite-workman-dialogue); docs/the-dig-site.md has the scope.
use crate::world::{
    content::{
        self,
        desert::dt::Chain,
        digsite::ds,
        global::tool_leprechaun_dialogue::{increment, npcl, playerl, topic},
    },
    dialogue::{
        self as d, END_DIALOGUE, FacialExpression as F, File, NodeHandle, Plugin, PluginBody,
        Result,
    },
    dialogue_dsl::builder::{self, Builder},
};

/// `NPCs.DIGSITE_WORKMAN_613`, `_4564`, `_4565`.
pub const WORKMEN: [i32; 3] = [613, 4564, 4565];
/// `Items.INVITATION_LETTER_696`.
pub const INVITATION_LETTER: i32 = 696;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.digsite.quest.thedigsite.DigsiteWorkmanDialogue",
    topic: "digsite-workman-dialogue",
    live: true,
};

/// `DigsiteWorkmanDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(DigsiteWorkmanDialogue)
}

/// `DigsiteWorkmanDialogue`.
pub struct DigsiteWorkmanDialogue;
impl<H: content::Host> PluginBody<H> for DigsiteWorkmanDialogue {
    fn class_name(&self) -> &str {
        "DigsiteWorkmanDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(WORKMEN.to_vec())
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, DigsiteWorkmanDialogue).map(Some)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        // `npc!!`.
        this.npc().ok_or(d::Error::Null)?;
        let n = |host: &mut H, m: &str, to: Option<i32>| -> Result<()> {
            npcl(host, this, F::Friendly, m)?;
            to.map_or_else(|| increment(this), |s| this.set_stage(s));
            Ok(())
        };
        let p = |host: &mut H, m: &str, to: Option<i32>| -> Result<()> {
            playerl(host, this, F::Friendly, m)?;
            to.map_or_else(|| increment(this), |s| this.set_stage(s));
            Ok(())
        };
        match this.stage() {
            0 => p(host, "Hello!", None)?,
            1 => n(host, "Why hello there! What can I do you for?", None)?,
            2 => {
                this.show_topics(
                    host,
                    &[
                        topic(F::Friendly, "What do you do here?", 3, false),
                        topic(F::Friendly, "I'm not sure.", 6, false),
                        topic(F::Friendly, "Can I dig around here?", 7, false),
                    ],
                )?;
            }
            3 => n(
                host,
                "Well, my job involved digging for finds, cleaning them and transporting them for identification.",
                None,
            )?,
            4 => p(host, "Sounds interesting.", None)?,
            5 => n(
                host,
                "I find it very interesting and very rewarding. So glad to see you're taking an interest in the digsite. Hope to see you out here digging sometime!",
                Some(END_DIALOGUE),
            )?,
            6 => n(
                host,
                "Well, let me know when you are and I'll do my very best to help you!",
                Some(END_DIALOGUE),
            )?,
            7 => n(
                host,
                "You can only use a site you have the appropriate exam level for.",
                None,
            )?,
            8 => p(host, "Appropriate exam level?", None)?,
            9 => n(
                host,
                "Oh yes, you need to have been trained in the various techniques before you can be allowed to dig for artefacts.",
                None,
            )?,
            10 => p(host, "Ah yes, I understand.", Some(END_DIALOGUE))?,
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// `DigsiteWorkmanDialogueFile()`: the invitation letter handed over.
pub fn letter_file<H: content::Host>() -> Result<File<H>> {
    builder::file("DigsiteWorkmanDialogueFile", |b: &mut Builder<H>| {
        b.on_predicate(|_, _| Ok(true))
            .plx(F::Friendly, "Here, have a look at this...")?
            .nx(
                F::Friendly,
                &[
                    "I give permission... blah de blah... err. Okay, that's all in",
                    "order, you may use the mineshaft now. I'll hang onto",
                    "this scroll, shall I?",
                ],
            )?
            .end_with(|host, _, p| {
                ds::take(host, p, INVITATION_LETTER)?;
                ds::advance(host, p, 7, 8)
            })?;
        Ok(())
    })
}
