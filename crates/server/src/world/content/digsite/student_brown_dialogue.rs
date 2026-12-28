//! `StudentBrownDialogue` and the file it opens, `StudentBrownDialogueFile`
//! (content/region/misthalin/digsite/quest/thedigsite/StudentsDialogue.kt).
//! The brown student (616): the exam 1 special cup errand, then the exam 2 and 3 answers.
//!
//! Checked against fixtures/student-brown-dialogue (oracle/student-brown-dialogue), which compiles the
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
pub const STUDENT: [i32; 1] = [616];
/// `Items.SPECIAL_CUP_672`.
pub const SPECIAL_CUP: i32 = 672;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.digsite.quest.thedigsite.StudentBrownDialogue",
    topic: "student-brown-dialogue",
    live: true,
};

/// `StudentBrownDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(StudentBrownDialogue)
}

/// `StudentBrownDialogue`.
pub struct StudentBrownDialogue;
impl<H: content::Host> PluginBody<H> for StudentBrownDialogue {
    fn class_name(&self) -> &str {
        "StudentBrownDialogue"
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
        Plugin::new(host, player, StudentBrownDialogue).map(Some)
    }
    /// `openDialogue(player, StudentBrownDialogueFile(), npc)`, then true.
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let file = file::<H>()?;
        dt::open_file(host, this, file)?;
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// `StudentBrownDialogueFile()`: `create(DialogueBuilder(this))`.
pub fn file<H: content::Host>() -> Result<File<H>> {
    builder::file("StudentBrownDialogueFile", |b: &mut Builder<H>| {
        ds::on_stages(b, &[5])
            .plx(F::Friendly, "Hello there.")?
            .nlx(F::Friendly, "How's it going?")?
            .plx(F::Friendly, "There are more exam questions I'm stuck on.")?
            .nlx(F::Friendly, "Hey, I'll tell you what I've learned. That may help.")?
            .nlx(F::Friendly, "The proper technique for handling bones is: Handle bones carefully and keep them away from other samples.")?
            .plx(F::Friendly, "Thanks for the information.")?
            .end_with(|host, _, p| ds::set_true(host, p, q::BROWN_EXAM3_ANSWER))?;

        ds::on_stages(b, &[4])
            .plx(F::Friendly, "Hello there.")?
            .nlx(F::Friendly, "How's it going?")?
            .plx(F::Friendly, "There are more exam questions I'm stuck on.")?
            .nlx(F::Friendly, "Hey, I'll tell you what I've learned. That may help.")?
            .nlx(F::Friendly, "Correct sample transportation: Samples taken in rough form; kept only in sealed containers.")?
            .plx(F::Friendly, "Thanks for the information.")?
            .end_with(|host, _, p| ds::set_true(host, p, q::BROWN_EXAM2_ANSWER))?;

        ds::on_stage_with(b, 3, q::BROWN_EXAM1_ANSWER)
            .plx(F::Friendly, "Hello there.")?
            .nlx(F::Friendly, "How's it going?")?
            .plx(F::Friendly, "There are more exam questions I'm stuck on.")?
            .nlx(F::Friendly, "Hey, I'll tell you what I've learned. That may help.")?
            .nlx(F::Friendly, "Correct sample transportation: Samples taken in rough form; kept only in sealed containers.")?
            .plx(F::Friendly, "Thanks for the information.")?
            .end_with(|host, _, p| ds::set_true(host, p, q::BROWN_EXAM1_ANSWER))?;

        let branch = ds::on_stage_with(b, 3, q::BROWN_EXAM1_TALKED)
            .plx(F::Friendly, "Hello there. How's the study going?")?
            .nlx(
                F::Friendly,
                "I'm getting there. Have you found my special cup yet?",
            )?
            .branch(|host, p| {
                if ds::held(host, p, SPECIAL_CUP)? {
                    ds::take(host, p, SPECIAL_CUP)?;
                    Ok(1)
                } else {
                    Ok(0)
                }
            })?;
        branch
            .on_value(0)?
            .plx(F::Friendly, "No, sorry, not yet.")?
            .nlx(
                F::Friendly,
                "Oh dear, I hope it didn't fall into the river. I might never find it again.",
            )?
            .end()?;
        branch
            .on_value(1)?
            .nl("Oh wow! You've found it! Thank you so much. I'll be glad to tell you what I know about the exam. The study of Earth Sciences is: The study of the earth, its contents and history.")?
            .end_with(|host, _, p| ds::set_true(host, p, q::BROWN_EXAM1_ANSWER))?;

        ds::on_stages(b, &[3])
            .plx(
                F::Friendly,
                "Hello there. Can you help me with the Earth Sciences exams at all?",
            )?
            .nlx(
                F::Friendly,
                "I can't do anything unless I find my special cup.",
            )?
            .plx(F::Friendly, "Your what?")?
            .nlx(
                F::Friendly,
                "My special cup. I won it for a particularly good find last month.",
            )?
            .plx(F::Friendly, "Oh, right. So if I find it, you'll help me?")?
            .nlx(F::Friendly, "I sure will!")?
            .plx(F::Friendly, "Any ideas where it may be?")?
            .nlx(
                F::Friendly,
                "All I remember is that I was working near the panning area when I lost it.",
            )?
            .plx(F::Friendly, "Okay, I'll see what I can do.")?
            .nlx(
                F::Friendly,
                "Yeah, maybe the panning guide saw it? I hope I didn't lose it in the water!",
            )?
            .end_with(|host, _, p| ds::set_true(host, p, q::BROWN_EXAM1_TALKED))?;

        b.on_predicate(|_, _| Ok(true))
            .plx(F::Friendly, "Hello there.")?
            .nlx(F::Friendly, "Hello there. As you can see, I am a student.")?
            .plx(F::Friendly, "What are you doing here?")?
            .nlx(F::Friendly, "I'm studying for the Earth Sciences exam.")?
            .plx(
                F::Friendly,
                "Interesting... Perhaps I should study for it as well.",
            )?;

        Ok(())
    })
}
