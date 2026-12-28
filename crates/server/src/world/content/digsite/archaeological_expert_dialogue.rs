//! `ArchaeologicalExpertDialogue` and the file it opens,
//! `ArchaeologicalExpertDialogueFile`
//! (content/region/misthalin/digsite/quest/thedigsite/ArchaeologicalExpertDialogue.kt).
//! Terry Balando (619), the Dig Site's archaeological expert: his talk about
//! the site and its tools, and Desert Treasure's translation (stage 1: the
//! etchings taken, stage 2; stage 2: the translation given, stage 3; a lost
//! translation replaced at stage 3).
//!
//! Checked against fixtures/archaeological-expert-dialogue
//! (oracle/archaeological-expert-dialogue), which compiles the class with the
//! original DesertTreasure, Quest and QuestRepository under the quest kit's
//! overlay; docs/desert-treasure.md has the scope.
use crate::world::{
    content::{
        self,
        burthorpe::files as f,
        desert::dt::{self, Chain},
    },
    dialogue::{FacialExpression as F, File, NodeHandle, Plugin, PluginBody, Result},
    dialogue_dsl::builder::{self, Builder},
};

/// `NPCs.ARCHAEOLOGICAL_EXPERT_619`.
pub const ARCHAEOLOGICAL_EXPERT: i32 = 619;
/// `Items.ETCHINGS_4654`.
pub const ETCHINGS: i32 = 4654;
/// `Items.TRANSLATION_4655`.
pub const TRANSLATION: i32 = 4655;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.digsite.quest.thedigsite.ArchaeologicalExpertDialogue",
    topic: "archaeological-expert-dialogue",
    live: true,
};

/// `ArchaeologicalExpertDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(ArchaeologicalExpertDialogue)
}

/// `ArchaeologicalExpertDialogue`.
pub struct ArchaeologicalExpertDialogue;
impl<H: content::Host> PluginBody<H> for ArchaeologicalExpertDialogue {
    fn class_name(&self) -> &str {
        "ArchaeologicalExpertDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![ARCHAEOLOGICAL_EXPERT])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, ArchaeologicalExpertDialogue).map(Some)
    }
    /// `openDialogue(player, ArchaeologicalExpertDialogueFile(), npc)`, then true.
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let file = file::<H>()?;
        dt::open_file(host, this, file)?;
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// `ArchaeologicalExpertDialogueFile()`: `create(DialogueBuilder(this))`.
pub fn file<H: content::Host>() -> Result<File<H>> {
    builder::file("ArchaeologicalExpertDialogueFile", |b: &mut Builder<H>| {
        dt::on_stages(b, &[4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 100])
            .n(&["Hello again.", "Was that translation any use to Asgarnia?"])?
            .pl("I think it was, thanks!")?
            .end()?;

        let branch = dt::on_stages(b, &[3])
            .branch(|host, player| Ok(i32::from(f::held(host, player, TRANSLATION, 1)?)))?;
        branch
            .on_value(1)?
            .n(&["Hello again.", "Was that translation any use to Asgarnia?"])?
            .plx(F::Suspicious, "I, uh, kind of didn't take it to him yet...")?
            .nx(
                F::Thinking,
                &[
                    "Whyever not?",
                    "You're the strangest delivery @g[boy,girl] I've ever met!",
                ],
            )?
            .end()?;
        branch
            .on_value(0)?
            .pl("I lost that translation you gave me...")?
            .nl("Oh, no matter, I mostly remember what it said anyway! Here you go!")?
            .end_with(|host, _, player| f::give(host, player, TRANSLATION, 1))?;

        dt::on_stages(b, &[2])
            .between_stage(|host, _, player, _, _| f::give(host, player, TRANSLATION, 1))?
            .nl("There you go, that book contains the sum of my translating ability. If you would be so kind as to take that back to Asgarnia, I think it will reassure him that he is on the")?
            .nl("right track for a find of great archaeological importance!")?
            .pl("Wow! You write really quickly don't you?")?
            .nl("What can I say? It's a skill I picked up through my many years of taking field notes!")?
            .end_with(|host, _, player| dt::advance(host, player, 2, 3))?;

        dt::on_stages(b, &[1])
            .pl("Hello, are you Terry Balando?")?
            .nl("That's right, who wants to know...?")?
            .nl("Ah yes, I recognise you! You're the fellow who found that strange artefact about Zaros for the museum, aren't you? What can I do for you now?")?
            .pl("That's right. I was in the desert down by the Bedabin Camp, and I found an archaeologist who asked me to deliver this to you.")?
            .nl("You spoke to the legendary Asgarnia Smith??? Quickly, let me see what he had to give you! He is always at the forefront of archaeological breakthroughs!")?
            .between_stage(|host, _, player, _, _| {
                content::Services::api_remove_item(
                    host,
                    player,
                    content::ItemArg::Id(ETCHINGS),
                    content::ApiContainer::Inventory,
                )?;
                Ok(())
            })?
            .pl("So what does the inscription say? Anything interesting?")?
            .nl("This... this is fascinating! These cuneiforms seem to predate even the settlement we are excavating here... Yes, yes, this is most interesting indeed!")?
            .pl("Can you translate it for me?")?
            .n(&["Well, I am not familiar with this particular language, but", "the similarities inherent in the pictographs seem to show", "a prevalent trend towards a syllabary consistent with", "the phonemes we have discovered in this excavation!"])?
            .pl("Um... So, can you translate it for me or not?")?
            .nl("Well, unfortunately this is the only example of this particular language I have ever seen, but I might be able to make a rough translation, of sorts...")?
            .nl("It might be slightly obscure on the finer details, but it should be good enough to understand the rough meaning of what was originally written. Please, just wait a moment, I will write up what I can")?
            .nl("translate into a journal for you. Then you can take it back to Asgarnia, I think he will be extremely interested in the translation!")?
            .end_with(|host, _, player| dt::advance(host, player, 1, 2))?;

        // Fallback dialogue.
        let menu = b
            .on_predicate(|_, _| Ok(true))
            .plx(F::Friendly, "Hello. Who are you?")?
            .nlx(F::Friendly, "Good day to you. My name is Terry Balando, I am an expert archaeologist. I am employed by Varrock Museum to oversee all finds at this site. Anything you find must be reported to me.")?
            .plx(F::Friendly, "Oh, okay. If I find anything of interest I will bring it here.")?
            .nlx(F::Friendly, "Can I help you at all?")?
            .options()?;
        menu.option_playerl("I have something I need checking out.")?
            .nlx(
                F::Friendly,
                "Okay, give it to me and I'll have a look for you.",
            )?
            .end()?;
        menu.option_playerl("No thanks.")?
            .nl("Good, let me know if you find anything unusual.")?
            .end()?;
        menu.option_playerl("Can you tell me anything about the digsite?")?
            .nl("Yes, indeed! I am studying the lives of the settlers. During the end of the Third Age, there used to be a great city at the site. Its inhabitants were humans, supporters of the god Saradomin. It's not recorded what happened to the community here. I suspect nobody has lived here for over a millennium!")?
            .end()?;
        menu.option_playerl("Can you tell me more about the tools an archaeologist uses?")?
            .nlx(F::Friendly, "Of course! Let's see now... Trowels are vital for fine digging work, so you can be careful to not damage or disturb any artefacts. Rock picks are for splitting rocks or scraping away soil.")?
            .plx(F::Friendly, "What about specimen jars and brushes?")?
            .nlx(F::Friendly, "Those are essential for carefully cleaning and storing smaller samples.")?
            .plx(F::Friendly, "Where can I get any of these things?")?
            .nlx(F::Friendly, "Well, we've come into a bit more funding of late, so there should be a stock of each of them in the Exam Centre's tools cupboard. We also hand out relevant tools as students complete each level of their Earth Sciences exams.")?
            .plx(F::Friendly, "Ah, okay, thanks.")?
            .end()?;
        Ok(())
    })
}
