//! `PanningGuideDialogue` and the file it opens, `PanningGuideDialogueFile`
//! (content/region/misthalin/digsite/quest/thedigsite/PanningGuideDialogue.kt).
//! The panning guide (620): the cup of tea that lets a player pan, then his
//! tools lecture. The same source's `PanningGuideCannotPanDialogueFile`,
//! opened by TheDigSiteListeners' panning point, is [`cannot_pan_file`].
//!
//! Checked against fixtures/panning-guide-dialogue
//! (oracle/panning-guide-dialogue); the cannot-pan file has no corpus
//! (docs/the-dig-site.md).
use crate::world::{
    content::{
        self,
        desert::dt::{self, Chain},
        digsite::{ds, the_dig_site as q},
    },
    dialogue::{FacialExpression as F, File, NodeHandle, Plugin, PluginBody, Result},
    dialogue_dsl::builder::{self, Builder},
};
/// `Items.CUP_OF_TEA_712`.
pub const CUP_OF_TEA: i32 = 712;
/// The NPC ids `getIds()` answers.
pub const PANNING_GUIDE: [i32; 1] = [620];

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.digsite.quest.thedigsite.PanningGuideDialogue",
    topic: "panning-guide-dialogue",
    live: true,
};

/// `PanningGuideDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(PanningGuideDialogue)
}

/// `PanningGuideDialogue`.
pub struct PanningGuideDialogue;
impl<H: content::Host> PluginBody<H> for PanningGuideDialogue {
    fn class_name(&self) -> &str {
        "PanningGuideDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(PANNING_GUIDE.to_vec())
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, PanningGuideDialogue).map(Some)
    }
    /// `openDialogue(player, PanningGuideDialogueFile(), npc)`, then true.
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let file = file::<H>()?;
        dt::open_file(host, this, file)?;
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// `PanningGuideDialogueFile()`: `create(DialogueBuilder(this))`.
pub fn file<H: content::Host>() -> Result<File<H>> {
    builder::file("PanningGuideDialogueFile", |b: &mut Builder<H>| {
        let menu = b
            .on_predicate(|host, p| ds::attr(host, p, q::PANNING_GUIDE_TEA))
            .plx(F::Friendly, "Hello, who are you?")?
            .nlx(F::Friendly, "Hello, I am the panning guide. I'm here to teach you how to pan for gold.")?
            .plx(F::Friendly, "Excellent!")?
            .nlx(F::Friendly, "Let me explain how panning works. First, you need a panning tray. Use the tray in the panning points in the water and then search your tray.")?
            .nl("If you find any gold, take it to the archaeological expert up in the museum storage facility. He will calculate its value for you.")?
            .options()?;
        menu.option_playerl("Can you tell me more about the tools an archaeologist uses?")?
            .nlx(F::Friendly, "Of course! Let's see now... Rock picks are for splitting rocks or scraping away soil; you can get one from a cupboard in the Exam Centre.")?
            .plx(F::Friendly, "What about sample jars?")?
            .nlx(F::Friendly, "I think you'll find them scattered about pretty much everywhere, but I know you can get one from a cupboard somewhere in the Exam Centre, just like the rock pick!")?
            .plx(F::Friendly, "Okay, what about a specimen brush?")?
            .nlx(F::Friendly, "We have a bit of a shortage of those at the moment. You could try borrowing one from a workman on the site... but I don't think they'd give it willingly.")?
            .plx(F::Friendly, "Sounds like I'll need to be sneaky to get one of those, then... Okay - trowel?")?
            .nlx(F::Friendly, "Ahh... that you must earn by passing your exams! The examiner holds those.")?
            .plx(F::Friendly, "Anything else?")?
            .nlx(F::Friendly, "If you need something identified or are not sure about something, give it to the archaeological expert in the Exam Centre.")?
            .plx(F::Friendly, "Ahh, ok thanks.")?
            .end()?;
        menu.option_playerl("Thank you!")?.end()?;

        let branch = b
            .on_predicate(|_, _| Ok(true))
            .plx(F::Friendly, "Hello, who are you?")?
            .nlx(F::Friendly, "Hello, I am the panning guide. I teach students how to pan in these waters. They're not permitted to do so until after they've had training and, of course, they must be invited to pan here too.")?
            .plx(F::Friendly, "So, how do I become invited?")?
            .nlx(F::Friendly, "I'm not supposed to let people pan here unless they have permission. Mind you, I could let you have a go if you're willing to do me a favour...")?
            .plx(F::Friendly, "What's that?")?
            .nlx(F::Friendly, "Well, to be honest, what I would really like is a nice cup of tea!")?
            .branch(|host, p| Ok(if ds::held(host, p, CUP_OF_TEA)? { 1 } else { 0 }))?;
        tea_refused(branch.on_value(0)?)?;
        branch
            .on_value(1)?
            .plx(F::Friendly, "I've some here that you can have.")?
            .nlx(
                F::Friendly,
                "Ah! Lovely! You can't beat a good cuppa! You're free to pan all you want.",
            )?
            .end_with(|host, _, p| give_tea(host, p))?;

        Ok(())
    })
}

/// Both files' "Tea?" branch (value 0).
fn tea_refused<H: content::Host>(chain: Builder<H>) -> Result<()> {
    chain
        .plx(F::Friendly, "Tea?")?
        .nlx(F::Friendly, "Absolutely, I'm parched!")?
        .nlx(F::Friendly, "If you could bring me one of those, I would be more than willing to let you pan here. I usually get some from the main campus building, but I'm busy at the moment.")?
        .end()
}

/// `if (removeItem(player, Items.CUP_OF_TEA_712)) setAttribute(player, attributePanningGuideTea, true)`.
fn give_tea<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<()> {
    if ds::take(host, p, CUP_OF_TEA)? {
        ds::set_true(host, p, q::PANNING_GUIDE_TEA)?;
    }
    Ok(())
}

/// `PanningGuideCannotPanDialogueFile()`: the guide stopping an uninvited
/// player at a panning point.
pub fn cannot_pan_file<H: content::Host>() -> Result<File<H>> {
    builder::file("PanningGuideCannotPanDialogueFile", |b: &mut Builder<H>| {
        let menu = b
            .on_predicate(|_, _| Ok(true))
            .nlx(F::Annoyed, "Hey! You can't pan yet!")?
            .plx(F::Thinking, "Why not?")?
            .nl("We do not allow the uninvited to pan here.")?
            .options()?;
        menu.option_playerl("OK, forget it.")?.end()?;
        let branch = menu
            .option_playerl("So how do I become invited then?")?
            .nlx(F::Friendly, "I'm not supposed to let people pan here unless they have permission. Mind you, I could let you have a go if you're willing to do me a favour.")?
            .plx(F::Friendly, "What's that?")?
            .nlx(F::Friendly, "Well, to be honest, what I would really like is a nice cup of tea!")?
            .branch(|host, p| Ok(if ds::held(host, p, CUP_OF_TEA)? { 1 } else { 0 }))?;
        tea_refused(branch.on_value(0)?)?;
        branch
            .on_value(1)?
            .plx(F::Friendly, "I've some here that you can have.")?
            .between_stage(|host, _, p, _, _| give_tea(host, p))?
            .nlx(
                F::Friendly,
                "Ah! Lovely! You can't beat a good cuppa! You're free to pan all you want.",
            )?
            .end()?;
        Ok(())
    })
}
