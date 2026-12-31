//! `ScorpionCatcher` (content/region/kandarin/quest/scorpioncatcher/ScorpionCatcher.kt): Thormac's three lost Kharid
//! scorpions. Thormac starts it (10), a Seer points to the first (20) and, once it is caught, to the other two
//! (30); Peksa sends to his brother for the second (40); the three scorpions returned to Thormac finish it (100).
//!
//! Replayed against the quests corpus (fixtures/quests), which compiles the unchanged class over the framework's
//! recording adapters. docs/scorpion-catcher.md has the scope.
use crate::world::quests::{self, Definition, Host as QuestHost, Player, Quest, Result, quest};
use std::sync::Arc;

/// The class name.
pub const CLASS: &str = "content.region.kandarin.quest.scorpioncatcher.ScorpionCatcher";
/// `Quests.SCORPION_CATCHER`.
pub const SCORPION_CATCHER: &str = "SCORPION_CATCHER";
/// The companion's stages.
pub const QUEST_STATE_NOT_STARTED: i32 = 0;
pub const QUEST_STATE_TALK_SEERS: i32 = 10;
pub const QUEST_STATE_DARK_PLACE: i32 = 20;
pub const QUEST_STATE_OTHER_SCORPIONS: i32 = 30;
pub const QUEST_STATE_PEKSA_HELP: i32 = 40;
pub const QUEST_STATE_DONE: i32 = 100;
/// The companion's attributes.
pub const ATTRIBUTE_TAVERLEY: &str = "scorpion_catcher:caught_taverly";
pub const ATTRIBUTE_BARB: &str = "scorpion_catcher:caught_barb";
pub const ATTRIBUTE_MONK: &str = "scorpion_catcher:caught_monk";
/// `Skills.PRAYER`, `Skills.STRENGTH`.
pub const PRAYER: i32 = 5;
pub const STRENGTH: i32 = 2;
/// `Items.SCORPION_CAGE_463`.
pub const SCORPION_CAGE: i32 = 463;

/// The quest object: `Quest(Quests.SCORPION_CATCHER, 108, 107, 1, 76, 0, 1, 6)`; `newInstance` answers itself.
pub struct ScorpionCatcher {
    definition: Definition,
}

impl Default for ScorpionCatcher {
    fn default() -> Self {
        Self {
            definition: Definition {
                quest: quests::quest_ordinal(SCORPION_CATCHER).expect("a Quests constant"),
                index: 108,
                button: 107,
                points: 1,
                configs: vec![76, 0, 1, 6],
            },
        }
    }
}

impl Quest for ScorpionCatcher {
    fn class(&self) -> &str {
        CLASS
    }
    fn definition(&self) -> &Definition {
        &self.definition
    }

    /// `drawJournal(player, stage)`: the base body, the three caught attributes (`player!!.getAttribute`), then
    /// from line 12 by the argument.
    fn draw_journal(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        quest::draw_journal(h, &self.definition, player, stage)?;
        let mut ln: i32 = 12;
        let caught_taverly = h.attribute_bool(player, ATTRIBUTE_TAVERLEY, false)?;
        let caught_barb = h.attribute_bool(player, ATTRIBUTE_BARB, false)?;
        let caught_monk = h.attribute_bool(player, ATTRIBUTE_MONK, false)?;
        // `line(player, text, ln++)` and `line(player, text, ln++, crossed)`.
        fn put(
            h: &mut dyn QuestHost,
            player: Player,
            ln: &mut i32,
            text: &str,
            crossed: Option<bool>,
        ) -> Result<()> {
            let at = *ln;
            *ln = ln.wrapping_add(1);
            match crossed {
                None => quest::line(h, player, text, at),
                Some(c) => quest::line_crossed(h, player, text, at, c),
            }
        }
        let skip = |ln: &mut i32| *ln = ln.wrapping_add(1);
        if stage == QUEST_STATE_NOT_STARTED {
            put(
                h,
                player,
                &mut ln,
                "I can start this quest by speaking to !!Thormac?? who is in the",
                None,
            )?;
            put(
                h,
                player,
                &mut ln,
                "!!Sorcerer's Tower?? south-west of !!Catherby??",
                None,
            )?;
            skip(&mut ln);
            put(h, player, &mut ln, "Requirements:", None)?;
            let prayer = h.static_levels(player)?[PRAYER as usize];
            quest::line_crossed(h, player, "Level 31 Prayer", ln, prayer >= 31)?;
            return Ok(());
        }
        put(
            h,
            player,
            &mut ln,
            "I've spoken to Thormac in the Sorcerer's Tower south-west",
            Some(true),
        )?;
        put(
            h,
            player,
            &mut ln,
            "of Catherby. He's lost his pet Kharid Scorpions and needs",
            Some(true),
        )?;
        put(h, player, &mut ln, "my help to find them.", Some(true))?;

        // 10 -> 20
        if stage >= QUEST_STATE_DARK_PLACE {
            skip(&mut ln);
            put(
                h,
                player,
                &mut ln,
                "I've spoken to a Seer and been given the location of one",
                Some(true),
            )?;
            put(h, player, &mut ln, "of the Kharid Scorpions.", Some(true))?;
        } else if stage >= QUEST_STATE_TALK_SEERS {
            skip(&mut ln);
            put(
                h,
                player,
                &mut ln,
                "I need to go to the !!Seers' Village?? and talk to the !!Seer??",
                None,
            )?;
            put(
                h,
                player,
                &mut ln,
                "about the lost !!Kharid Scorpions??.",
                None,
            )?;
        }

        // 20 -> 20 + 1st Scorpion
        if stage >= QUEST_STATE_DARK_PLACE && caught_taverly || stage >= QUEST_STATE_OTHER_SCORPIONS
        {
            skip(&mut ln);
            put(
                h,
                player,
                &mut ln,
                "The first Kharid Scorpion is in a secret room near some",
                Some(true),
            )?;
            put(
                h,
                player,
                &mut ln,
                "nasty spiders with two coffins nearby.",
                Some(true),
            )?;
        } else if stage >= QUEST_STATE_DARK_PLACE {
            skip(&mut ln);
            put(
                h,
                player,
                &mut ln,
                "The first !!Kharid Scorpion?? is in a secret room near some",
                None,
            )?;
            put(
                h,
                player,
                &mut ln,
                "!!nasty spiders?? with two !!coffins?? nearby.",
                None,
            )?;
            skip(&mut ln);
            put(
                h,
                player,
                &mut ln,
                "I'll need to talk to a !!Seer?? again one I've caught the first",
                None,
            )?;
            put(h, player, &mut ln, "!!Kharid Scorpion??.", None)?;
        }

        // 20 + 1st Scorpion -> 30
        if stage >= QUEST_STATE_OTHER_SCORPIONS {
            // The line disappears once the Seer is asked again.
        } else if stage >= QUEST_STATE_DARK_PLACE && caught_taverly {
            skip(&mut ln);
            put(
                h,
                player,
                &mut ln,
                "I should go back to the Seer and ask about the other",
                None,
            )?;
            put(h, player, &mut ln, "scorpions.", None)?;
        }

        // 30 -> 40
        if stage >= QUEST_STATE_OTHER_SCORPIONS {
            skip(&mut ln);
            let barb_strike = caught_barb || stage == QUEST_STATE_PEKSA_HELP;
            let barb = barb_strike || stage == QUEST_STATE_DONE;
            put(
                h,
                player,
                &mut ln,
                "The second !!Kharid Scorpion?? has been in a !!village of??",
                Some(barb),
            )?;
            put(
                h,
                player,
                &mut ln,
                "!!uncivilised-looking warriors in the east??. It's been picked up",
                Some(barb),
            )?;
            put(
                h,
                player,
                &mut ln,
                "by some sort of !!merchant??.",
                Some(barb),
            )?;
            if stage == QUEST_STATE_PEKSA_HELP {
                skip(&mut ln);
                put(
                    h,
                    player,
                    &mut ln,
                    "I spoke with !!Peksa?? who said he sent it to his brother",
                    Some(caught_barb),
                )?;
                put(
                    h,
                    player,
                    &mut ln,
                    "at the !!Barbarian outpost.??",
                    Some(caught_barb),
                )?;
            }
            skip(&mut ln);
            let monk = caught_monk || stage == QUEST_STATE_DONE;
            put(
                h,
                player,
                &mut ln,
                "The third !!Kharid Scorpion?? is in some sort of !!upstairs room??",
                Some(monk),
            )?;
            put(
                h,
                player,
                &mut ln,
                "with !!brown clothing on a table??.",
                Some(monk),
            )?;
        }

        // 40 -> 100
        if stage == QUEST_STATE_DONE {
            // The line disappears once the quest is complete.
        } else if caught_barb
            && caught_taverly
            && caught_monk
            && stage >= QUEST_STATE_OTHER_SCORPIONS
        {
            skip(&mut ln);
            quest::line(
                h,
                player,
                "I need to take the !!Kharid Scorpions?? to !!Thormac??.",
                ln,
            )?;
        }

        // 100
        if stage == QUEST_STATE_DONE {
            skip(&mut ln);
            put(
                h,
                player,
                &mut ln,
                "I've spoken to Thormac and he thanked me for finding his",
                Some(true),
            )?;
            put(h, player, &mut ln, "pet Kharid Scorpions.", Some(true))?;
            skip(&mut ln);
            skip(&mut ln);
            quest::line(h, player, "<col=FF0000>QUEST COMPLETE!</col>", ln)?;
        }
        Ok(())
    }

    /// `finish(player)`: the base body, the title (277:4), the cage's model, the two reward lines (children 10 and
    /// 11) and 6625 Strength experience.
    fn finish(self: Arc<Self>, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        let ln = 10;
        quest::finish(h, self.clone(), player)?;
        h.send_string(
            player,
            "You have completed the Scorpion Catcher Quest!",
            277,
            4,
        )?;
        h.item_zoom(player, SCORPION_CAGE, 240, 277, 5)?;
        quest::draw_reward(h, player, "1 Quest Point", ln)?;
        quest::draw_reward(h, player, "6625 Strength XP", ln + 1)?;
        h.add_experience(player, STRENGTH, 6625.0)
    }
}
