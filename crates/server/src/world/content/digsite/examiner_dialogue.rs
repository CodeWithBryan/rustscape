//! `ExaminerDialogue` and the file it opens, `ExaminerDialogueFile`
//! (content/region/misthalin/digsite/dialogue/ExaminerDialogue.kt). The
//! Exam Centre's examiners (618, 4566, 4567): The Dig Site's start (the
//! unstamped letter, stage 0 to 1), the stamped letter back (2 to 3), the
//! three Earth Sciences exams (3 to 4 with a trowel and the level 1
//! certificate, 4 to 5, 5 to 6), the lost letter and trowel replaced, and
//! the greeting after the quest.
//!
//! Checked against fixtures/examiner-dialogue (oracle/examiner-dialogue),
//! which compiles the class with the original Quest and QuestRepository
//! under the quest kit's overlay; docs/the-dig-site.md has the scope.
use crate::world::{
    content::{
        self,
        desert::dt::{self, Chain},
        digsite::{
            ds::{self, TROWEL},
            the_dig_site as q,
        },
    },
    dialogue::{FacialExpression as F, File, NodeHandle, Plugin, PluginBody, Result},
    dialogue_dsl::builder::{self, Builder, OptionsBuilder},
};

/// `NPCs.EXAMINER_618`, `EXAMINER_4566`, `EXAMINER_4567`.
pub const EXAMINERS: [i32; 3] = [618, 4566, 4567];
/// `Items.UNSTAMPED_LETTER_682`, `SEALED_LETTER_683`.
pub const UNSTAMPED_LETTER: i32 = 682;
pub const SEALED_LETTER: i32 = 683;
/// `Items.LEVEL_1_CERTIFICATE_691` to `LEVEL_3_CERTIFICATE_693`.
pub const LEVEL_1_CERTIFICATE: i32 = 691;
pub const LEVEL_2_CERTIFICATE: i32 = 692;
pub const LEVEL_3_CERTIFICATE: i32 = 693;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.digsite.dialogue.ExaminerDialogue",
    topic: "examiner-dialogue",
    live: true,
};

/// `ExaminerDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(ExaminerDialogue)
}

/// `ExaminerDialogue`.
pub struct ExaminerDialogue;
impl<H: content::Host> PluginBody<H> for ExaminerDialogue {
    fn class_name(&self) -> &str {
        "ExaminerDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(EXAMINERS.to_vec())
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, ExaminerDialogue).map(Some)
    }
    /// `openDialogue(player, ExaminerDialogueFile(), npc)`, then true.
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let file = file::<H>()?;
        dt::open_file(host, this, file)?;
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// One exam question: `options().let { val continuePath = b.placeholder();
/// recordAttribute(key); ... continuePath.builder() }`. Each entry is its
/// text, and for an `optionIf` the student answer attribute and whether the
/// entry shows when it is set (`true`) or unset (`false`); an
/// `option_playerl` entry has none.
fn question<H: content::Host>(
    b: &Builder<H>,
    chain: Builder<H>,
    key: &str,
    entries: [(&'static str, Option<(&'static str, bool)>); 4],
) -> Result<Builder<H>> {
    let menu = chain.options()?;
    let next = b.placeholder()?;
    let menu = menu.record_attribute(key);
    for (text, condition) in entries {
        match condition {
            None => {
                menu.option_playerl(text)?.goto(&next)?;
            }
            Some((answer, when)) => {
                menu.option_if(text, move |host, p| Ok(ds::attr(host, p, answer)? == when))?
                    .pl(text)?
                    .goto(&next)?;
            }
        }
    }
    next.builder()
}

/// The marking: one point for each recorded answer at its index whose
/// student answer is held.
fn marks<H: content::Host>(
    chain: Builder<H>,
    keys: [(&'static str, i32, &'static str); 3],
) -> Result<builder::BranchBuilder<H>> {
    chain.branch(move |host, p| {
        let mut count = 0;
        for (key, index, answer) in keys {
            if ds::attr_int(host, p, key, -1)? == index && ds::attr(host, p, answer)? {
                count += 1;
            }
        }
        Ok(count)
    })
}

/// The "I have lost my trowel." entry of the stage 4 and 5 menus.
fn lost_trowel<H: content::Host>(menu: &OptionsBuilder<H>) -> Result<()> {
    let branch = menu
        .option_playerl("I have lost my trowel.")?
        .branch(|host, p| Ok(if ds::held(host, p, TROWEL)? { 0 } else { 1 }))?;
    branch
        .on_value(0)?
        .nl("Really? Look in your backpack and make sure first.")?
        .end()?;
    branch
        .on_value(1)?
        .nl(
            "Deary me. That was a good one as well. It's a good job I have another. Here you go...",
        )?
        .end_with(|host, _, p| ds::give(host, p, TROWEL))
}

/// `ExaminerDialogueFile()`: `create(DialogueBuilder(this))`.
pub fn file<H: content::Host>() -> Result<File<H>> {
    builder::file("ExaminerDialogueFile", |b: &mut Builder<H>| {
        // After the quest.
        let menu = ds::on_stages(b, &[100])
            .nlx(F::Happy, "Hello there! My colleague tells me you helped to uncover a hidden altar to the god Zaros.")?
            .nlx(F::Happy, "A great scholar and archaeologist indeed! Good health and prosperity to you.")?
            .options()?;
        menu.option("Thanks.")?.px(F::Happy, &["Thanks!"])?.end()?;
        menu.option_playerl("I have lost my trowel.")?
            .nl("Deary me... That was a good one as well. It's a good job I have another. Here you go...")?
            .end_with(|host, _, p| ds::give(host, p, TROWEL))?;

        // Digging.
        let branch = ds::on_stages(b, &[6, 7, 8, 9, 10, 11, 12])
            .branch(|host, p| Ok(if ds::held(host, p, TROWEL)? { 0 } else { 1 }))?;
        branch
            .on_value(0)?
            .nlx(F::Friendly, "Well, what are you doing here? Get digging!")?
            .end()?;
        branch
            .on_value(1)?
            .pl("I have lost my trowel.")?
            .nl("Deary me. That was a good one as well. It's a good job I have another. Here you go...")?
            .end_with(|host, _, p| ds::give(host, p, TROWEL))?;

        // The third exam.
        let menu = ds::on_stages(b, &[5])
            .plx(F::Friendly, "Hello.")?
            .nlx(F::Friendly, "Ah, hello again.")?
            .options()?;
        let next = b.placeholder()?;
        menu.option_playerl("I am ready for the last exam...")?
            .goto(&next)?;
        menu.option_playerl("I am stuck on a question.")?
            .nl("Well, well, have you not been doing any studies? I am not giving you the answers, talk to the other students and remember the answers.")?
            .end()?;
        menu.option_playerl("Sorry, I didn't mean to disturb you.")?
            .nl("Oh, no problem at all.")?
            .end()?;
        lost_trowel(&menu)?;
        let chain = next
            .builder()?
            .nlx(F::Neutral, "Attention, this is the final part of the Earth Sciences exam: Earth Sciences level 3 - Advanced.")?
            .nlx(F::Neutral, "Question 1 - Sample preparation. Can you tell me how we prepare samples?")?;
        let chain = question(b, chain, q::FIRST_QUESTION, [
            ("Samples may be mixed together safely.", Some((q::PURPLE_EXAM3_ANSWER, false))),
            ("Samples cleaned, and carried only in specimen jars.", Some((q::PURPLE_EXAM3_ANSWER, true))),
            ("Sample types catalogued and carried by hand only.", None),
            ("Samples to be spread thickly with mashed banana.", None),
        ])?
        .nl("Okay, next question...")?
        .nlx(F::Neutral, "Earth Sciences level 3, question 2 - Specimen brush use. What is the proper way to use a specimen brush?")?;
        let chain = question(b, chain, q::SECOND_QUESTION, [
            ("Brush quickly using a wet brush.", Some((q::GREEN_EXAM3_ANSWER, false))),
            ("Brush carefully and slowly using short strokes.", Some((q::GREEN_EXAM3_ANSWER, true))),
            ("Dipped in glue and stuck to a sheep's back.", None),
            ("Brush quickly and with force.", None),
        ])?
        .nl("Okay, next question...")?
        .nlx(F::Neutral, "Earth Sciences level 3, question 3 - Advanced techniques. Can you describe the technique for handling bones?")?;
        let chain = question(
            b,
            chain,
            q::THIRD_QUESTION,
            [
                (
                    "Bones must not be taken from the site.",
                    Some((q::BROWN_EXAM3_ANSWER, false)),
                ),
                ("Feed to hungry dogs.", None),
                ("Bones to be ground and tested for mineral content.", None),
                (
                    "Handle bones very carefully and keep them away from other samples.",
                    Some((q::BROWN_EXAM3_ANSWER, true)),
                ),
            ],
        )?
        .nl("Okay, that concludes the level 3 Earth Sciences exam.")?
        .nlx(F::Happy, "Let me add up the results...")?;
        let branch = marks(
            chain,
            [
                (q::FIRST_QUESTION, 0, q::PURPLE_EXAM3_ANSWER),
                (q::SECOND_QUESTION, 0, q::GREEN_EXAM3_ANSWER),
                (q::THIRD_QUESTION, 2, q::BROWN_EXAM3_ANSWER),
            ],
        )?;
        branch
            .on_value(0)?
            .nlx(F::Angry, "I cannot believe this! Absolutely none right at all. I doubt you did any research before you took this exam...")?
            .plx(F::Sad, "Ah... Yes... Erm.... I think I had better go and revise first!")?
            .end()?;
        branch
            .on_value(1)?
            .nlx(F::Friendly, "You got one question correct. Try harder!")?
            .plx(F::Friendly, "Oh bother!")?
            .end()?;
        branch
            .on_value(2)?
            .nlx(
                F::Friendly,
                "You got two questions correct. A little more study and you will pass it.",
            )?
            .plx(F::Friendly, "I'm nearly there...")?
            .end()?;
        branch
            .on_value(3)?
            .nlx(F::Friendly, "You got all the questions correct, well done!")?
            .plx(F::Friendly, "Hooray!")?
            .between_stage(|host, _, p, _, _| ds::give(host, p, LEVEL_3_CERTIFICATE))?
            .nlx(F::Friendly, "Congratulations! You have now passed the Earth Sciences level 3 exam. Here is your level 3 certificate.")?
            .plx(F::Friendly, "I can dig wherever I want now!")?
            .nlx(F::Friendly, "Perhaps you should use your newfound skills to find an artefact on the digsite that will impress the archaeological expert.")?
            .end_with(|host, _, p| {
                ds::advance(host, p, 5, 6)?;
                ds::certificate(host, p, 444)
            })?;

        // The second exam.
        let menu = ds::on_stages(b, &[4])
            .plx(F::Friendly, "Hello.")?
            .nlx(F::Friendly, "Hello again.")?
            .options()?;
        let next = b.placeholder()?;
        menu.option_playerl("I am ready for the next exam.")?
            .goto(&next)?;
        menu.option_playerl("I am stuck on a question.")?
            .nl("Well, well, have you not been doing any studies? I am not giving you the answers, talk to the other students and remember the answers.")?
            .end()?;
        menu.option_playerl("Sorry, I didn't mean to disturb you.")?
            .nl("Oh, no problem at all.")?
            .end()?;
        lost_trowel(&menu)?;
        let chain = next
            .builder()?
            .nlx(F::Neutral, "Okay, this is the next part of the Earth Sciences exam: Earth Sciences level 2 - Intermediate.")?
            .nlx(F::Neutral, "Question 1 - Sample transportation. Can you tell me how we transport samples?")?;
        let chain = question(b, chain, q::FIRST_QUESTION, [
            ("Samples cut and cleaned before transportation.", Some((q::BROWN_EXAM2_ANSWER, false))),
            ("Samples ground and suspended in an acid solution.", None),
            ("Samples to be given to the melon-collecting monkey. ", None),
            ("Samples taken in rough form; kept only in sealed containers.", Some((q::BROWN_EXAM2_ANSWER, true))),
        ])?
        .nl("Okay, next question...")?
        .nlx(F::Neutral, "Earth Sciences level 2, question 2 - Handling of finds. What is the proper way to handle finds?")?;
        let chain = question(b, chain, q::SECOND_QUESTION, [
            ("Finds must not be handled by anyone.", Some((q::PURPLE_EXAM2_ANSWER, false))),
            ("Finds must be carefully handled.", Some((q::PURPLE_EXAM2_ANSWER, true))),
            ("Finds to be given to the site workmen.", None),
            ("Drop them on the floor and jump on them.", None),
        ])?
        .nl("Okay, next question...")?
        .nlx(F::Neutral, "Earth Sciences level 2, question 3 - Rock pick usage. Can you tell me the proper use for a rock pick?")?;
        let chain = question(
            b,
            chain,
            q::THIRD_QUESTION,
            [
                (
                    "Strike rock repeatedly until powdered.",
                    Some((q::GREEN_EXAM2_ANSWER, false)),
                ),
                ("Rock pick must be used flat and with strong force.", None),
                (
                    "Always handle with care; strike cleanly on its cleaving point.",
                    Some((q::GREEN_EXAM2_ANSWER, true)),
                ),
                (
                    "Protective clothing to be worn; tools kept away from site.",
                    None,
                ),
            ],
        )?
        .nl("Okay, that covers the level 2 Earth Sciences exam.")?
        .nlx(F::Happy, "Let me add up your total...")?;
        let branch = marks(
            chain,
            [
                (q::FIRST_QUESTION, 2, q::BROWN_EXAM2_ANSWER),
                (q::SECOND_QUESTION, 0, q::PURPLE_EXAM2_ANSWER),
                (q::THIRD_QUESTION, 1, q::GREEN_EXAM2_ANSWER),
            ],
        )?;
        branch
            .on_value(0)?
            .nlx(
                F::Angry,
                "No, no, no! This will not do. They are all wrong. Start again!",
            )?
            .plx(F::Sad, "Oh no!")?
            .nl("More studying for you my @g[boy,girl].")?
            .end()?;
        branch
            .on_value(1)?
            .nlx(
                F::Friendly,
                "You got one question correct. At least it's a start.",
            )?
            .plx(F::Friendly, "Oh well..")?
            .nlx(
                F::Friendly,
                "Get out and explore the site, talk to people and learn!",
            )?
            .end()?;
        branch
            .on_value(2)?
            .nlx(
                F::Friendly,
                "You got two questions correct. Not too bad, but you can do better...",
            )?
            .plx(F::Friendly, "Nearly got it.")?
            .end()?;
        branch
            .on_value(3)?
            .nlx(F::Friendly, "You got all the questions correct, well done!")?
            .plx(F::Friendly, "Great, I'm getting good at this.")?
            .between_stage(|host, _, p, _, _| ds::give(host, p, LEVEL_2_CERTIFICATE))?
            .nlx(F::Friendly, "You have now passed the Earth Sciences level 2 intermediate exam. Here is your certificate. Of course, you'll want to get studying for your next exam now!")?
            .end_with(|host, _, p| {
                ds::advance(host, p, 4, 5)?;
                ds::certificate(host, p, 441)
            })?;

        // The letter and the first exam.
        let branch = ds::on_stages(b, &[1, 2, 3]).branch(|host, p| {
            if ds::stage(host, p)? == 2 && !ds::held(host, p, SEALED_LETTER)? {
                return Ok(1);
            }
            ds::stage(host, p)
        })?;
        let next = b.placeholder()?;
        let menu = branch
            .on_value(1)?
            .plx(F::Friendly, "Hello.")?
            .nlx(F::Friendly, "Hello again.")?
            .nlx(
                F::Friendly,
                "I am still waiting for your letter of recommendation.",
            )?
            .options()?;
        let lost = menu
            .option_playerl("I have lost the letter you gave me.")?
            .branch(|host, p| {
                if ds::held(host, p, UNSTAMPED_LETTER)? {
                    Ok(0)
                } else if content::Services::api_in_bank(host, p, UNSTAMPED_LETTER, 1)? {
                    Ok(1)
                } else {
                    Ok(2)
                }
            })?;
        lost.on_value(0)?
            .nl("Oh now come on. You have it with you!")?
            .end()?;
        lost.on_value(1)?
            .nl("You already have the letter in your bank.")?
            .end()?;
        lost.on_value(2)?
            .nl("That was foolish. Take this one and don't lose it!")?
            .end_with(|host, _, p| ds::give(host, p, UNSTAMPED_LETTER))?;
        menu.option_playerl("Alright I'll try and get it.")?
            .nl("I am sure you won't get any problems. Speak to the Curator of Varrock's museum.")?
            .end()?;
        branch
            .on_value(2)?
            .plx(F::Friendly, "Hello.")?
            .nlx(F::Friendly, "Hello again.")?
            .plx(F::Friendly, "Here is the stamped letter you asked for.")?
            .between_stage(|host, _, p, _, _| {
                if ds::held(host, p, SEALED_LETTER)? {
                    ds::take(host, p, SEALED_LETTER)?;
                }
                ds::advance(host, p, 2, 3)
            })?
            .nlx(F::Neutral, "Good, good. We will begin the exam...")?
            .goto(&next)?;
        let menu = branch
            .on_value(3)?
            .plx(F::Friendly, "Hello.")?
            .nlx(
                F::Friendly,
                "Hello again. Are you ready for another shot at the exam?",
            )?
            .options()?;
        let unused = b.placeholder()?;
        menu.option_playerl("Yes, I certainly am. ")?.goto(&next)?;
        menu.option_playerl("No, not at the moment.")?
            .nlx(F::Neutral, "Okay, take your time if you wish.")?
            .end()?;
        unused.builder()?;
        let chain = next
            .builder()?
            .nlx(
                F::Neutral,
                "Okay, we will start with the first exam: Earth Sciences level 1 - Beginner.",
            )?
            .nlx(
                F::Neutral,
                "Question 1 - Earth Sciences overview. Can you tell me what Earth Sciences is?",
            )?;
        let chain = question(b, chain, q::FIRST_QUESTION, [
            ("The study of gardening, planing and fruiting vegetation.", Some((q::GREEN_EXAM1_ANSWER, false))),
            ("The study of the earth, its contents and history.", Some((q::GREEN_EXAM1_ANSWER, true))),
            ("The study of planets and the history of worlds.", None),
            ("The combination of archaeology and vegetarianism.", None),
        ])?
        .nl("Okay, next question...")?
        .nlx(F::Neutral, "Earth Sciences level 1, question 2 - Eligibility. Can you tell me which people are allowed to use the digsite?")?;
        let chain = question(b, chain, q::SECOND_QUESTION, [
            ("Magic users, miners and their escorts.", Some((q::BROWN_EXAM1_ANSWER, false))),
            ("Professors, students and workmen only.", None),
            ("Local residents, contractors and small pink fish.", None),
            ("All that have passed the appropriate Earth Sciences exam.", Some((q::BROWN_EXAM1_ANSWER, true))),
        ])?
        .nl("Okay, next question...")?
        .nlx(F::Neutral, "Earth Sciences level 1, question 3 - Health and safety. Can you tell me the proper safety points when working on a digsite?")?;
        let chain = question(
            b,
            chain,
            q::THIRD_QUESTION,
            [
                (
                    "Heat-resistant clothing to be worn at all times.",
                    Some((q::PURPLE_EXAM1_ANSWER, false)),
                ),
                ("Rubber chickens to be worn on the head at all times.", None),
                (
                    "Gloves and boots to be warn at all times; proper tools must be used.",
                    Some((q::PURPLE_EXAM1_ANSWER, true)),
                ),
                (
                    "Protective clothing to be worn; tools kept away from site.",
                    None,
                ),
            ],
        )?
        .nl("Okay, that covers the level 1 Earth Sciences exam.")?
        .nlx(F::Happy, "Let's see how you did...")?;
        let branch = marks(
            chain,
            [
                (q::FIRST_QUESTION, 0, q::GREEN_EXAM1_ANSWER),
                (q::SECOND_QUESTION, 2, q::BROWN_EXAM1_ANSWER),
                (q::THIRD_QUESTION, 1, q::PURPLE_EXAM1_ANSWER),
            ],
        )?;
        branch
            .on_value(0)?
            .nlx(F::Angry, "Oh dear me! This is appalling, none correct at all! I suggest you go and study properly.")?
            .plx(F::Sad, "Oh dear...")?
            .nl("Why don't you use the resources here? There are books and the researchers... and you could even ask other students who are also studying for these exams.")?
            .end()?;
        branch
            .on_value(1)?
            .nlx(
                F::Friendly,
                "You got one question correct. Better luck next time.",
            )?
            .plx(F::Friendly, "Oh bother!")?
            .nlx(
                F::Friendly,
                "Do some more research. I'm sure other students could help you out.",
            )?
            .end()?;
        branch
            .on_value(2)?
            .nlx(
                F::Friendly,
                "You got two questions correct. Not bad, just a little more revision needed.",
            )?
            .plx(F::Friendly, "Oh well...")?
            .end()?;
        branch
            .on_value(3)?
            .nlx(F::Friendly, "You got all the questions correct. Well done!")?
            .plx(F::Friendly, "Hey! Excellent!")?
            .between_stage(|host, _, p, _, _| {
                ds::give(host, p, TROWEL)?;
                ds::give(host, p, LEVEL_1_CERTIFICATE)
            })?
            .nlx(F::Friendly, "You have now passed the Earth Sciences level 1 general exam. Here is your certificate to prove it. You also get a decent trowel to dig with. Of course, you'll want to get studying for your next exam now!")?
            .end_with(|host, _, p| {
                ds::advance(host, p, 3, 4)?;
                ds::certificate(host, p, 440)
            })?;

        // Fallback dialogue.
        let menu = b
            .on_predicate(|_, _| Ok(true))
            .plx(F::Friendly, "Hello.")?
            .nlx(F::Friendly, "Ah hello there! I am the resident lecturer on antiquities and artefacts. I also set the Earth Sciences exams.")?
            .plx(F::Friendly, "Earth Sciences?")?
            .nlx(F::Friendly, "That is right dear, the world of 2009Scape holds many wonders beneath its surface. Students come to me to take exams so that they may join in on the archaeological dig going on just north of here.")?
            .plx(F::Friendly, "So if they don't pass the exams they can't dig at all?")?
            .nlx(F::Friendly, "That's right! We have to make sure that students know enough to be able to dig safely and not damage the artefacts.")?
            .options()?;
        menu.option_playerl("Can I take an exam?")?
            .nlx(F::Friendly, "You can if you get this letter stamped by the Curator of Varrock's museum.")?
            .between_stage(|host, _, p, _, _| ds::give(host, p, UNSTAMPED_LETTER))?
            .plx(F::Friendly, "Why's that then?")?
            .nlx(F::Friendly, "Because he is a very knowledgeable man and employs our archaeological expert. I'm sure he knows a lot about your exploits and can judge whether you'd make a good archaeologist or not.")?
            .nlx(F::Friendly, "Besides, the museum contributes funds to the dig.")?
            .plx(F::Friendly, "But why are you writing the letter? Shouldn't he?")?
            .nlx(F::Friendly, "He's also a very busy man, so I write the letters and he justs stamps them if he approves.")?
            .plx(F::Friendly, "Oh, I see. I'll ask him if he'll approve me, and bring my stamped letter back here. Thanks.")?
            .end_with(|host, _, p| ds::advance(host, p, 0, 1))?;
        menu.option_playerl("Interesting...")?
            .nlx(
                F::Friendly,
                "You could gain much with an understanding of the world below.",
            )?
            .end()?;
        Ok(())
    })
}
