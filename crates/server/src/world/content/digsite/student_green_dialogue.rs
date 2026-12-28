//! `StudentGreenDialogue` and the file it opens, `StudentGreenDialogueFile`
//! (content/region/misthalin/digsite/quest/thedigsite/StudentsDialogue.kt).
//! The green student (615): the exam 1 animal skull errand, then the exam 2 and 3 answers.
//!
//! Checked against fixtures/student-green-dialogue (oracle/student-green-dialogue), which compiles the
//! class with the original Quest and QuestRepository under the Dig Site's
//! overlay of the quest kit; docs/the-dig-site.md has the scope.
use crate::world::{
    content::{
        self,
        desert::dt::{self, Chain},
        digsite::{ds, the_dig_site as q},
    },
    dialogue::{FacialExpression as F, File, NodeHandle, Plugin, PluginBody, Result},
    dialogue_dsl::builder::{self, Builder},
};

/// The NPC ids `getIds()` answers.
pub const STUDENT: [i32; 1] = [615];
/// `Items.ANIMAL_SKULL_671`.
pub const ANIMAL_SKULL: i32 = 671;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.digsite.quest.thedigsite.StudentGreenDialogue",
    topic: "student-green-dialogue",
    live: true,
};

/// `StudentGreenDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(StudentGreenDialogue)
}

/// `StudentGreenDialogue`.
pub struct StudentGreenDialogue;
impl<H: content::Host> PluginBody<H> for StudentGreenDialogue {
    fn class_name(&self) -> &str {
        "StudentGreenDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(STUDENT.to_vec())
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, StudentGreenDialogue).map(Some)
    }
    /// `openDialogue(player, StudentGreenDialogueFile(), npc)`, then true.
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let file = file::<H>()?;
        dt::open_file(host, this, file)?;
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// `StudentGreenDialogueFile()`: `create(DialogueBuilder(this))`.
pub fn file<H: content::Host>() -> Result<File<H>> {
    builder::file("StudentGreenDialogueFile", |b: &mut Builder<H>| {
        ds::on_stages(b, &[6, 7, 8, 9, 10, 11, 12, 13, 100])
            .nlx(F::Friendly, " Oh, hi again. News of your find has spread fast; you are quite famous around here now.")?;

        ds::on_stages(b, &[5])
            .plx(F::Friendly, "Hello there.")?
            .nlx(F::Friendly, "How's it going?")?
            .plx(F::Friendly, "I need more help with the exam.")?
            .nlx(
                F::Friendly,
                "Well, okay, this is what I have learned since I last spoke to you...",
            )?
            .nlx(
                F::Friendly,
                "Specimen brush use: Brush carefully and slowly using short strokes.",
            )?
            .plx(
                F::Friendly,
                "Okay, I'll remember that. Thanks for all your help.",
            )?
            .end_with(|host, _, p| ds::set_true(host, p, q::GREEN_EXAM3_ANSWER))?;

        ds::on_stages(b, &[4])
            .plx(F::Friendly, "Hello there.")?
            .nlx(F::Friendly, "How's it going?")?
            .plx(F::Friendly, "I need more help with the exam.")?
            .nlx(F::Friendly, "Well, okay, this is what I have learned since I last spoke to you...")?
            .nlx(F::Friendly, "Correct rock pick usage: Always handle with care; strike the rock cleanly on its cleaving point.")?
            .plx(F::Friendly, "Okay, I'll remember that.")?
            .end_with(|host, _, p| ds::set_true(host, p, q::GREEN_EXAM2_ANSWER))?;

        ds::on_stage_with(b, 3, q::GREEN_EXAM1_ANSWER)
            .plx(F::Friendly, "Hello there.")?
            .nlx(F::Friendly, "How's it going?")?
            .plx(F::Friendly, "I need more help with the exam.")?
            .nlx(
                F::Friendly,
                "Well, okay, this is what I have learned since I last spoke to you...",
            )?
            .nlx(
                F::Friendly,
                "The study of Earth Sciences is: The study of the earth, its contents and history.",
            )?
            .plx(F::Friendly, "Okay, I'll remember that.")?
            .end_with(|host, _, p| ds::set_true(host, p, q::GREEN_EXAM1_ANSWER))?;

        let branch = ds::on_stage_with(b, 3, q::GREEN_EXAM1_TALKED).branch(|host, p| {
            Ok(if ds::held(host, p, ANIMAL_SKULL)? {
                1
            } else {
                0
            })
        })?;
        branch
            .on_value(0)?
            .plx(F::Friendly, "Hello there. How's the study going?")?
            .nlx(F::Friendly, "Very well, thanks. Have you found my animal skull yet?")?
            .plx(F::Friendly, "No, sorry, not yet.")?
            .nlx(F::Friendly, "Oh well, I am sure it's been picked up. Couldn't you try looking through some pockets?")?
            .end()?;
        branch
            .on_value(1)?
            .plx(F::Friendly, "Hello there. How's the study going?")?
            .nlx(F::Friendly, "Very well, thanks. Have you found my animal skull yet?")?
            .between_stage(|host, _, p, _, _| {
                if ds::held(host, p, ANIMAL_SKULL)? {
                    ds::take(host, p, ANIMAL_SKULL)?;
                }
                Ok(())
            })?
            .nl("Oh wow! You've found it! Thank you so much. I'll be glad to tell you what I know about the exam. The study of Earth Sciences is: The study of the earth, its contents and history.")?
            .end_with(|host, _, p| ds::set_true(host, p, q::GREEN_EXAM1_ANSWER))?;

        ds::on_stages(b, &[3])
            .plx(F::Friendly, "Hello there. Can you help me with the Earth Sciences exams at all?")?
            .nlx(F::Friendly, "Well... Maybe I will if you help me with something.")?
            .plx(F::Friendly, "What's that?")?
            .nlx(F::Friendly, "I have lost my recent good find.")?
            .plx(F::Friendly, "What does it look like?")?
            .nlx(F::Friendly, "Err... Like an animal skull!")?
            .plx(F::Friendly, "Well, that's not too helpful, there are lots of those around here. Can you remember where you last had it?")?
            .nlx(F::Friendly, "It was around here for sure. Maybe one of the workmen picked it up?")?
            .plx(F::Friendly, "Okay, I'll have a look for you.")?
            .end_with(|host, _, p| ds::set_true(host, p, q::GREEN_EXAM1_TALKED))?;

        b.on_predicate(|_, _| Ok(true))
            .plx(F::Friendly, "Hello there.")?
            .nlx(F::Friendly, "Oh, hi. I'm studying hard for an exam.")?
            .plx(F::Friendly, "What exam is that?")?
            .nlx(F::Friendly, "It's the Earth Sciences exam.")?
            .plx(F::Friendly, "Interesting....")?
            .end()?;

        Ok(())
    })
}
