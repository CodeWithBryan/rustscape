//! `TheDigSite` (content/region/misthalin/digsite/quest/thedigsite/TheDigSite.kt): the Earth Sciences exams at
//! the Dig Site Exam Centre, the expert's invitation to the private dig shafts, the explosive compound and the
//! Zarosian stone tablet. Its journal (the requirements before it starts, then every stage's lines, the students'
//! errands read from the companion's attributes), `reset` (the companion's saved attributes) and its reward screen.
//!
//! The examiner starts it and moves it through the exams (`digsite::examiner_dialogue`, stages 0 to 6), the
//! Curator stamps the letter (`varrock::curator_haig_halen_dialogue`, 1 to 2), the expert takes the talisman and
//! the tablet (`digsite::archaeological_expert_listener`, 6 to 7, the finish at 11), a workman takes his letter
//! (`digsite::digsite_workman_dialogue`, 7 to 8) and the shafts' listeners do the rest (8 to 11). The quest never
//! sets stage 12: the expert finishes it from 11.
//!
//! Replayed against the quests corpus (fixtures/quests), which compiles the unchanged class over the framework's
//! recording adapters, and run by the dialogue corpora under the Dig Site's overlay. docs/the-dig-site.md has the
//! scope.
use crate::world::quests::{
    self, Definition, Host as QuestHost, Player, Quest, Result, api, quest,
};
use std::sync::Arc;

/// The class name.
pub const CLASS: &str = "content.region.misthalin.digsite.quest.thedigsite.TheDigSite";
/// `Quests.THE_DIG_SITE`.
pub const THE_DIG_SITE: &str = "THE_DIG_SITE";
/// `Skills` slots.
pub const HERBLORE: i32 = 15;
pub const AGILITY: i32 = 16;
pub const THIEVING: i32 = 17;
pub const MINING: i32 = 14;
/// `Items.GOLD_BAR_2357`, the reward.
pub const GOLD_BAR: i32 = 2357;
/// The reward screen's model (not an item).
pub const REWARD_MODEL: i32 = 17343;

/// The companion's attribute names (their `/save:` prefix kept, as the source spells them; "purplexam" is the
/// source's).
pub const GREEN_EXAM1_TALKED: &str = "/save:quest:thedigsite-studentgreenexam1talked";
pub const GREEN_EXAM1_ANSWER: &str = "/save:quest:thedigsite-studentgreenexam1obtainanswer";
pub const PURPLE_EXAM1_TALKED: &str = "/save:quest:thedigsite-studentpurpleexam1talked";
pub const PURPLE_EXAM1_ANSWER: &str = "/save:quest:thedigsite-studentpurplexam1obtainanswer";
pub const BROWN_EXAM1_TALKED: &str = "/save:quest:thedigsite-studentbrownexam1talked";
pub const BROWN_EXAM1_ANSWER: &str = "/save:quest:thedigsite-studentbrownexam1obtainanswer";
pub const PANNING_GUIDE_TEA: &str = "/save:quest:thedigsite-panningguidetea";
pub const GREEN_EXAM2_ANSWER: &str = "/save:quest:thedigsite-studentgreenexam2obtainanswer";
pub const PURPLE_EXAM2_ANSWER: &str = "/save:quest:thedigsite-studentpurplexam2obtainanswer";
pub const BROWN_EXAM2_ANSWER: &str = "/save:quest:thedigsite-studentbrownexam2obtainanswer";
pub const GREEN_EXAM3_ANSWER: &str = "/save:quest:thedigsite-studentgreenexam3obtainanswer";
pub const PURPLE_EXAM3_ANSWER: &str = "/save:quest:thedigsite-studentpurplexam3obtainanswer";
pub const PURPLE_EXAM3_TALKED: &str = "/save:quest:thedigsite-studentpurpleexam3talked";
pub const BROWN_EXAM3_ANSWER: &str = "/save:quest:thedigsite-studentbrownexam3obtainanswer";
pub const ROPE_NORTH_EAST_WINCH: &str = "/save:quest:thedigsite-ropenortheastwinch";
pub const ROPE_WEST_WINCH: &str = "/save:quest:thedigsite-ropewestwinch";
/// The examiner's recorded answers (not saved).
pub const FIRST_QUESTION: &str = "quest:thedigsite-firstquestion";
pub const SECOND_QUESTION: &str = "quest:thedigsite-secondquestion";
pub const THIRD_QUESTION: &str = "quest:thedigsite-thirdquestion";
/// `barrelVarbit`, `tabletVarbit`.
pub const BARREL_VARBIT: i32 = 2547;
pub const TABLET_VARBIT: i32 = 2548;

/// `reset(player)`'s attributes, in the source's order (purple's third-exam "talked" before its answer).
pub const RESET: [&str; 16] = [
    GREEN_EXAM1_TALKED,
    GREEN_EXAM1_ANSWER,
    PURPLE_EXAM1_TALKED,
    PURPLE_EXAM1_ANSWER,
    BROWN_EXAM1_TALKED,
    BROWN_EXAM1_ANSWER,
    PANNING_GUIDE_TEA,
    GREEN_EXAM2_ANSWER,
    PURPLE_EXAM2_ANSWER,
    BROWN_EXAM2_ANSWER,
    GREEN_EXAM3_ANSWER,
    PURPLE_EXAM3_TALKED,
    PURPLE_EXAM3_ANSWER,
    BROWN_EXAM3_ANSWER,
    ROPE_NORTH_EAST_WINCH,
    ROPE_WEST_WINCH,
];

/// The quest object: `Quest(Quests.THE_DIG_SITE, 47, 46, 2, 131, 0, 1, 9)` (varp 131: 0, 1 started, 9 done);
/// `newInstance` answers itself.
pub struct TheDigSite {
    definition: Definition,
}

impl Default for TheDigSite {
    fn default() -> Self {
        Self {
            definition: Definition {
                quest: quests::quest_ordinal(THE_DIG_SITE).expect("a Quests constant"),
                index: 47,
                button: 46,
                points: 2,
                configs: vec![131, 0, 1, 9],
            },
        }
    }
}

/// The journal's line counter (`var line = 11`).
struct Journal<'a> {
    h: &'a mut dyn QuestHost,
    player: Player,
    at: i32,
}

impl Journal<'_> {
    fn skip(&mut self) {
        self.at = self.at.wrapping_add(1);
    }
    /// `line(player, text, line++, crossed)`.
    fn line(&mut self, text: &str, crossed: bool) -> Result<()> {
        let at = self.at;
        self.skip();
        quest::line_crossed(self.h, self.player, text, at, crossed)
    }
    /// The same lines: struck (`line(player, text, line++, true)`) or not, which the source draws with the
    /// three-argument `line(player, text, line++)` (BLUE, then the four-argument form).
    fn lines(&mut self, texts: &[&str], crossed: bool) -> Result<()> {
        for text in texts {
            if crossed {
                self.line(text, true)?;
            } else {
                let at = self.at;
                self.skip();
                quest::line(self.h, self.player, text, at)?;
            }
        }
        Ok(())
    }
    /// ContentAPI `getAttribute(player, key, false)`.
    fn attr(&mut self, key: &str) -> Result<bool> {
        self.h.api_attribute_bool(self.player, key, false)
    }
    /// `hasLevelStat(player, skill, level)`.
    fn level(&mut self, skill: i32, level: i32) -> Result<bool> {
        Ok(self.h.static_level(self.player, skill)? >= level)
    }
    /// `if (stage >= done) { lines struck } else if (stage >= from) { lines }`.
    fn band(&mut self, stage: i32, from: i32, done: i32, texts: &[&str]) -> Result<()> {
        if stage >= done {
            self.lines(texts, true)
        } else if stage >= from {
            self.lines(texts, false)
        } else {
            Ok(())
        }
    }
    /// `if (stage >= done || getAttribute(key)) { struck } else if (stage >= from) { lines }`.
    fn band_or(
        &mut self,
        stage: i32,
        from: i32,
        done: i32,
        key: &str,
        texts: &[&str],
    ) -> Result<()> {
        if stage >= done || self.attr(key)? {
            self.lines(texts, true)
        } else if stage >= from {
            self.lines(texts, false)
        } else {
            Ok(())
        }
    }
    /// `if (stage >= done || getAttribute(struck)) { struck } else if (stage >= from && getAttribute(shown))
    /// { lines }`.
    fn errand(
        &mut self,
        stage: i32,
        from: i32,
        done: i32,
        struck: &str,
        shown: &str,
        texts: &[&str],
    ) -> Result<()> {
        if stage >= done || self.attr(struck)? {
            self.lines(texts, true)
        } else if stage >= from && self.attr(shown)? {
            self.lines(texts, false)
        } else {
            Ok(())
        }
    }
    /// `if (stage >= done) { struck } else if (stage >= from && getAttribute(shown)) { lines }`.
    fn after(
        &mut self,
        stage: i32,
        from: i32,
        done: i32,
        shown: &str,
        texts: &[&str],
    ) -> Result<()> {
        if stage >= done {
            self.lines(texts, true)
        } else if stage >= from && self.attr(shown)? {
            self.lines(texts, false)
        } else {
            Ok(())
        }
    }
    /// `if (stage >= done) { lines and the passed line struck } else if (stage >= from && every key, in order,
    /// short-circuit) { lines }`.
    fn exam(
        &mut self,
        stage: i32,
        from: i32,
        done: i32,
        keys: [&str; 3],
        texts: &[&str],
        passed: Option<&str>,
    ) -> Result<()> {
        if stage >= done {
            self.lines(texts, true)?;
            if let Some(passed) = passed {
                self.line(passed, true)?;
            }
            return Ok(());
        }
        if stage >= from {
            for key in keys {
                if !self.attr(key)? {
                    return Ok(());
                }
            }
            self.lines(texts, false)?;
        }
        Ok(())
    }
}

const ASK_EXAMINER: [&str; 3] = [
    "I should talk to an examiner to take my first exam. If I",
    "have forgotten anything, I can always ask the students",
    "again.",
];

impl Quest for TheDigSite {
    fn class(&self) -> &str {
        CLASS
    }
    fn definition(&self) -> &Definition {
        &self.definition
    }

    /// `drawJournal(player, stage)`: the base body, then (the stage argument shadowed by `getStage(player)`)
    /// the requirements while `getQuestStage` is 0, else every band, struck once the next is reached.
    fn draw_journal(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        quest::draw_journal(h, &self.definition, player, stage)?;
        let stage = quest::get_stage(h, &self.definition, player)?;
        let started = api::get_quest_stage(h, player, self.definition.quest)? > 0;
        let mut j = Journal { h, player, at: 11 };
        if !started {
            j.skip();
            j.line(
                "I can start this quest by speaking to the !!Examiner?? at the",
                false,
            )?;
            j.line("!!Digsite Exam Centre.??", false)?;
            j.line("I need the following skill levels:", false)?;
            let met = j.level(AGILITY, 10)?;
            j.line("Level 10 Agility", met)?;
            let met = j.level(HERBLORE, 10)?;
            j.line("Level 10 Herblore", met)?;
            let met = j.level(THIEVING, 25)?;
            j.line("Level 25 Thieving", met)?;
            let at = j.at;
            return quest::limit_scrolling(j.h, player, at, true);
        }
        j.lines(
            &[
                "I should speak to an examiner about taking Earth Science",
                "Exams.",
            ],
            true,
        )?;
        j.band(
            stage,
            1,
            2,
            &[
                "I should take the !!letter?? the !!Examiner?? has given me to the",
                "!!Curator?? of !!Varrock Museum??, for his approval.",
            ],
        )?;
        j.band(
            stage,
            2,
            3,
            &[
                "I need to return the !!letter of recommendation?? from the",
                "!!Curator?? of !!Varrock Museum?? to the !!Examiner?? at the !!Exam??",
                "!!Centre?? for inspection.",
            ],
        )?;
        j.band(
            stage,
            3,
            4,
            &[
                "I need to study for my first exam. Perhaps the students",
                "on the site can help?",
            ],
        )?;
        j.band_or(
            stage,
            3,
            4,
            GREEN_EXAM1_TALKED,
            &[
                "I need to speak to the student in the green top about the",
                "exams.",
            ],
        )?;
        j.band_or(
            stage,
            3,
            4,
            PURPLE_EXAM1_TALKED,
            &[
                "I need to speak to the student in the purple shirt about",
                "the exams.",
            ],
        )?;
        j.band_or(
            stage,
            3,
            4,
            BROWN_EXAM1_TALKED,
            &[
                "I need to speak to the student in the orange top about the",
                "exams.",
            ],
        )?;
        j.errand(
            stage,
            3,
            4,
            GREEN_EXAM1_ANSWER,
            GREEN_EXAM1_TALKED,
            &[
                "I have agreed to help the student in the green top.",
                "He has lost his !!Animal Skull?? and thinks he may have",
                "dropped it around the digsite. I need to find it and return it",
                "to him. Maybe one of the workmen has picked it up?",
            ],
        )?;
        j.after(
            stage,
            3,
            4,
            GREEN_EXAM1_ANSWER,
            &[
                "I should talk to him to see if he can help with my exams.",
                "He gave me an answer to one of the questions on the first",
                "exam.",
            ],
        )?;
        j.errand(
            stage,
            3,
            4,
            PURPLE_EXAM1_ANSWER,
            PURPLE_EXAM1_TALKED,
            &[
                "I have agreed to help the student in the purple skirt.",
                "She has lost her !!Lucky Mascot?? and thinks she may have",
                "dropped it around the large urns on the digsite. I need to",
                "find it and return it to her.",
            ],
        )?;
        j.after(
            stage,
            3,
            4,
            PURPLE_EXAM1_ANSWER,
            &[
                "I should talk to her to see if she can help with my exams.",
                "She gave me an answer to one of the questions on the",
                "first exam.",
            ],
        )?;
        j.errand(
            stage,
            3,
            4,
            BROWN_EXAM1_ANSWER,
            BROWN_EXAM1_TALKED,
            &[
                "I have agreed to help the student in the orange top.",
                "He has lost his !!Special Cup?? and thinks he may have",
                "dropped it around the tents near the panning site. I need",
                "to find it and return it.",
            ],
        )?;
        j.after(
            stage,
            3,
            4,
            BROWN_EXAM1_ANSWER,
            &[
                "I should talk to him to see if he can help with my exams.",
                "He gave me an answer to one of the questions on the first",
                "exam.",
            ],
        )?;
        j.exam(
            stage,
            3,
            4,
            [GREEN_EXAM1_ANSWER, PURPLE_EXAM1_ANSWER, BROWN_EXAM1_ANSWER],
            &ASK_EXAMINER,
            Some("I have passed my first Earth Science exam."),
        )?;

        j.band(
            stage,
            4,
            5,
            &[
                "I need to study for my second exam. Perhaps the three",
                "students on the digsite can help me again?",
            ],
        )?;
        j.band_or(
            stage,
            4,
            5,
            GREEN_EXAM2_ANSWER,
            &[
                "I need to speak to the student in the green top about the",
                "exams.",
            ],
        )?;
        j.band_or(
            stage,
            4,
            5,
            PURPLE_EXAM2_ANSWER,
            &[
                "I need to speak to the student in the purple skirt about",
                "the exams.",
            ],
        )?;
        j.band_or(
            stage,
            4,
            5,
            BROWN_EXAM2_ANSWER,
            &[
                "I need to speak to the student in the orange top about the",
                "exams.",
            ],
        )?;
        j.exam(
            stage,
            4,
            5,
            [GREEN_EXAM2_ANSWER, PURPLE_EXAM2_ANSWER, BROWN_EXAM2_ANSWER],
            &[
                "I should talk to an examiner to take my second exam. If I",
                "have forgotten anything, I can always ask the students",
                "again.",
            ],
            Some("I have passed my second Earth Science exam."),
        )?;

        j.band(
            stage,
            5,
            6,
            &[
                "I should research for my third exam. Perhaps the students",
                "can help me again?",
            ],
        )?;
        j.band_or(
            stage,
            5,
            6,
            GREEN_EXAM3_ANSWER,
            &[
                "I need to speak to the student in the green top about the",
                "exams.",
            ],
        )?;
        j.band_or(
            stage,
            5,
            6,
            PURPLE_EXAM3_TALKED,
            &[
                "I need to speak to the student in the purple skirt about",
                "the exams.",
            ],
        )?;
        j.errand(
            stage,
            5,
            6,
            PURPLE_EXAM3_ANSWER,
            PURPLE_EXAM3_TALKED,
            &["I need to bring her an Opal."],
        )?;
        j.band_or(
            stage,
            5,
            6,
            BROWN_EXAM3_ANSWER,
            &[
                "I need to speak to the student in the orange top about the",
                "exams.",
            ],
        )?;
        j.exam(
            stage,
            5,
            6,
            [PURPLE_EXAM3_ANSWER, GREEN_EXAM3_ANSWER, BROWN_EXAM3_ANSWER],
            &[
                "I should talk to an examiner to take my third exam. If I",
                "have forgotten anything, I can always ask the students",
                "again.",
            ],
            Some("I have passed my third and final Earth Science exam."),
        )?;

        j.band(
            stage,
            6,
            7,
            &["I need a find from the digsite to impress the Expert."],
        )?;
        j.band(
            stage,
            7,
            8,
            &["I need to take the letter to a workman near a winch."],
        )?;
        if stage >= 9 {
            j.lines(
                &[
                    "I need to investigate the dig shafts.",
                    "I found a secret passageway under the site.",
                ],
                true,
            )?;
        } else if stage >= 8 {
            j.lines(&["I need to !!investigate the dig shafts??."], false)?;
        }
        let rocks = [
            "I need to find a way to move the rocks blocking the way in",
            "the shaft. Perhaps someone can help me.",
        ];
        if stage >= 10 {
            j.lines(&rocks, true)?;
            j.lines(
                &[
                    "I covered the rocks in the cave with an explosive",
                    "compound.",
                ],
                true,
            )?;
        } else if stage >= 9 {
            j.lines(&rocks, false)?;
        }
        j.band(
            stage,
            10,
            11,
            &[
                "I need to ignite the explosive compound and blow up the",
                "rocks blocking the way.",
            ],
        )?;
        if stage >= 12 {
            j.lines(
                &[
                    "I should look for something interesting in the secret room I",
                    "found, and show it to the Expert at the Exam Centre.",
                    "The expert was impressed with the Zarosian tablet that I",
                    "found, and I also discovered an ancient altar!",
                    "I was rewarded for my findings.",
                    "My work here is done.",
                    "I should also talk to the expert about any other finds.",
                ],
                true,
            )?;
        } else if stage >= 11 {
            j.lines(
                &[
                    "I should look for something interesting in the secret room I",
                    "found, and show it to the !!Expert?? at the Exam Centre.",
                ],
                false,
            )?;
        }
        if stage >= 100 {
            j.skip();
            let at = j.at;
            quest::line(j.h, player, "<col=FF0000>QUEST COMPLETE!</col>", at)?;
        }
        let at = j.at;
        quest::limit_scrolling(j.h, player, at, false)
    }

    /// `reset(player)`: the companion's sixteen saved attributes removed (ContentAPI `removeAttribute`).
    fn reset(&self, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        for key in RESET {
            h.api_remove_attribute(player, key)?;
        }
        Ok(())
    }

    /// `finish(player)`: the base body, the title, model 17343 at 277:5 (`sendModelOnInterface(17343, 277, 5,
    /// 0)`) and its angle (`sendAngleOnInterface(277, 5, 1020, 0, 0)`), four reward lines from 10, 15,300 Mining
    /// and 2,000 Herblore experience, and two gold bars (`addItemOrDrop`).
    fn finish(self: Arc<Self>, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        quest::finish(h, self.clone(), player)?;
        h.send_string(player, "You have completed Digsite Quest!", 277, 4)?;
        h.model_on_interface(player, REWARD_MODEL, 277, 5, 0)?;
        h.angle_on_interface(player, 277, 5, 1020, 0, 0)?;
        for (ln, text) in (10..).zip([
            "2 Quest Points",
            "15,300 Mining XP",
            "2,000 Herblore XP",
            "2 Gold Bars",
        ]) {
            quest::draw_reward(h, player, text, ln)?;
        }
        h.reward_xp(player, MINING, 15300.0)?;
        h.reward_xp(player, HERBLORE, 2000.0)?;
        h.api_add_item_or_drop(player, GOLD_BAR, 2)
    }
}
