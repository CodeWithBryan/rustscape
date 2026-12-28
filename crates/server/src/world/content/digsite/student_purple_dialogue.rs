//! `StudentPurpleDialogue` and the file it opens, `StudentPurpleDialogueFile`
//! (content/region/misthalin/digsite/quest/thedigsite/StudentsDialogue.kt).
//! The purple student (617): the exam 1 teddy errand, the exam 3 opal, the exam 2 answer.
//!
//! Checked against fixtures/student-purple-dialogue (oracle/student-purple-dialogue), which compiles the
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
pub const STUDENT: [i32; 1] = [617];
/// `Items.TEDDY_673`, `OPAL_1609`, `UNCUT_OPAL_1625`.
pub const TEDDY: i32 = 673;
pub const OPAL: i32 = 1609;
pub const UNCUT_OPAL: i32 = 1625;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.digsite.quest.thedigsite.StudentPurpleDialogue",
    topic: "student-purple-dialogue",
    live: true,
};

/// `StudentPurpleDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(StudentPurpleDialogue)
}

/// `StudentPurpleDialogue`.
pub struct StudentPurpleDialogue;
impl<H: content::Host> PluginBody<H> for StudentPurpleDialogue {
    fn class_name(&self) -> &str {
        "StudentPurpleDialogue"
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
        Plugin::new(host, player, StudentPurpleDialogue).map(Some)
    }
    /// `openDialogue(player, StudentPurpleDialogueFile(), npc)`, then true.
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let file = file::<H>()?;
        dt::open_file(host, this, file)?;
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// `StudentPurpleDialogueFile()`: `create(DialogueBuilder(this))`.
pub fn file<H: content::Host>() -> Result<File<H>> {
    builder::file("StudentPurpleDialogueFile", |b: &mut Builder<H>| {
        ds::on_stage_with(b, 5, q::PURPLE_EXAM3_ANSWER)
            .plx(F::Friendly, "Hello there.")?
            .nlx(F::Friendly, "How's it going?")?
            .plx(F::Friendly, "I am stuck on some more exam questions.")?
            .nlx(F::Friendly, "Okay, I'll tell you my latest notes...")?
            .nlx(
                F::Friendly,
                "Sample preparation: Samples cleaned, and carried only in specimen jars.",
            )?
            .plx(F::Friendly, "Great, thanks for your advice.")?
            .end_with(|host, _, p| ds::set_true(host, p, q::PURPLE_EXAM3_ANSWER))?;

        let branch = ds::on_stage_with(b, 5, q::PURPLE_EXAM3_TALKED).branch(|host, p| {
            Ok(
                if ds::held(host, p, OPAL)? || ds::held(host, p, UNCUT_OPAL)? {
                    1
                } else {
                    0
                },
            )
        })?;
        branch
            .on_value(0)?
            .plx(F::Friendly, "Hello there.")?
            .nlx(F::Friendly, "Oh, hi again. Did you bring me the opal?")?
            .plx(F::Friendly, "I haven't found one yet.")?
            .nlx(F::Friendly, "Oh, well, tell me when you do. Remember that they can be found around the site; perhaps try panning the river.")?
            .end()?;
        branch
            .on_value(1)?
            .plx(F::Friendly, "Hello there.")?
            .nlx(F::Friendly, "Oh, hi again. Did you bring me the opal?")?
            .between_stage(|host, _, p, _, _| {
                if ds::held(host, p, UNCUT_OPAL)? {
                    ds::take(host, p, UNCUT_OPAL)?;
                    return Ok(());
                }
                if ds::held(host, p, OPAL)? {
                    ds::take(host, p, OPAL)?;
                }
                Ok(())
            })?
            .plx(F::Friendly, "Would an opal look like this by any chance?")?
            .nlx(F::Friendly, "Wow, great, you've found one. This will look beautiful set in my necklace. Thanks for that; now I'll tell you what I know... Sample preparation: Samples cleaned, and carried only in specimen jars.")?
            .plx(F::Friendly, "Great, thanks for your advice.")?
            .end_with(|host, _, p| ds::set_true(host, p, q::PURPLE_EXAM3_ANSWER))?;

        ds::on_stages(b, &[5])
            .plx(F::Friendly, "Hello there.")?
            .nlx(F::Friendly, "What, you want more help?")?
            .plx(F::Friendly, "Err... Yes please!")?
            .nlx(F::Friendly, "Well... it's going to cost you...")?
            .plx(F::Friendly, "Oh, well how much?")?
            .nlx(F::Friendly, "I'll tell you what I would like: a precious stone. I don't find many of them. My favorite are opals; they are beautiful. Just like me! Tee hee hee!")?
            .plx(F::Friendly, "Err... OK I'll see what I can do, but I'm not sure where I'd get one.")?
            .nlx(F::Friendly, "Well, I have seen people get them from panning occasionally.")?
            .plx(F::Friendly, "OK, I'll see what I can turn up for you.")?
            .end_with(|host, _, p| ds::set_true(host, p, q::PURPLE_EXAM3_TALKED))?;

        ds::on_stages(b, &[4])
            .plx(F::Friendly, "Hello there.")?
            .nlx(F::Friendly, "How's it going?")?
            .plx(F::Friendly, "I am stuck on some more exam questions.")?
            .nlx(F::Friendly, "Okay, I'll tell you my latest notes...")?
            .nlx(
                F::Friendly,
                "Finds handling: Finds must be carefully handled.",
            )?
            .plx(F::Friendly, "Great, thanks for your advice.")?
            .end_with(|host, _, p| ds::set_true(host, p, q::PURPLE_EXAM2_ANSWER))?;

        ds::on_stage_with(b, 3, q::PURPLE_EXAM1_ANSWER)
            .plx(F::Friendly, "Hello there.")?
            .nlx(F::Friendly, "How's it going?")?
            .plx(F::Friendly, "I am stuck on some more exam questions.")?
            .nlx(F::Friendly, "Okay, I'll tell you my latest notes...")?
            .nlx(F::Friendly, "The proper health and safety points are: Leather gloves and boots to be warn at all times; proper tools must be used.")?
            .plx(F::Friendly, "Great, thanks for your advice.")?
            .end_with(|host, _, p| ds::set_true(host, p, q::PURPLE_EXAM1_ANSWER))?;

        let branch = ds::on_stage_with(b, 3, q::PURPLE_EXAM1_TALKED)
            .branch(|host, p| Ok(if ds::held(host, p, TEDDY)? { 1 } else { 0 }))?;
        branch
            .on_value(0)?
            .nlx(
                F::Friendly,
                "Very well thanks. Have you found my lucky mascot yet?",
            )?
            .plx(F::Friendly, "No sorry, not yet.")?
            .nlx(
                F::Friendly,
                "I'm sure it's just outside the site somewhere...",
            )?
            .end()?;
        branch
            .on_value(1)?
            .plx(F::Friendly, "Hello there.")?
            .between_stage(|host, _, p, _, _| {
                if ds::held(host, p, TEDDY)? {
                    ds::take(host, p, TEDDY)?;
                }
                Ok(())
            })?
            .plx(F::Friendly, "Guess what I found.")?
            .nlx(F::Friendly, "Hey! My lucky mascot! Thanks ever so much. Let me help you with those questions now.")?
            .nlx(F::Friendly, "The proper health and safety points are: Leather gloves and boots to be warn at all times; proper tools must be used.")?
            .plx(F::Friendly, "Great, thanks for your advice.")?
            .end_with(|host, _, p| ds::set_true(host, p, q::PURPLE_EXAM1_ANSWER))?;

        ds::on_stages(b, &[3])
            .plx(F::Friendly, "Hello there. Can you help me with the Earth Sciences exams at all?")?
            .nlx(F::Friendly, "I can if you help me...")?
            .plx(F::Friendly, "How can I do that?")?
            .nlx(F::Friendly, "I have lost my teddy bear. He was my lucky mascot.")?
            .plx(F::Friendly, "Do you know where you dropped him?")?
            .nlx(F::Friendly, "Well, I was doing a lot of walking that day... Oh yes, that's right - a few of us were studying that funny looking relic in the centre of the campus. Maybe I lost my lucky mascot around there, perhaps in a bush?")?
            .plx(F::Friendly, "Leave it to me, I'll find it.")?
            .nlx(F::Friendly, "Oh, great! Thanks!")?
            .end_with(|host, _, p| ds::set_true(host, p, q::PURPLE_EXAM1_TALKED))?;

        b.on_predicate(|_, _| Ok(true))
            .pl("Hello there.")?
            .nl("Hi there. I'm studying for the Earth Sciences exam.")?
            .pl("Interesting... This exam seems to be a popular one!")?;

        Ok(())
    })
}
