//! `JunglePotion` (content/region/karamja/quest/junglepotion/JunglePotion.kt): Trufitus Shakaya of Tai Bwo Wannai
//! needs five jungle herbs. The stages run 1 to 11 (each herb to find, then to give), 100 complete; `updateVarps`
//! writes varp 175 from the stage (12 from stage 12 up) and, once complete, the ten villagers' varbits (902); `reset`
//! clears them.
//!
//! Replayed against the quests corpus (fixtures/quests), which compiles the unchanged class over the framework's
//! recording adapters. docs/jungle-potion.md has the scope.
use crate::world::quests::{
    self, Definition, Host as QuestHost, Player, Quest, Result, api, quest, repository,
};
use std::sync::Arc;

/// The class name.
pub const CLASS: &str = "content.region.karamja.quest.junglepotion.JunglePotion";
/// `Quests.JUNGLE_POTION`.
pub const JUNGLE_POTION: &str = "JUNGLE_POTION";
/// `JPOT_STAGE_VARP`.
pub const JPOT_STAGE_VARP: i32 = 175;
/// `TBW_VILLAGERS_VB` and the value that shows the ten villagers (each of their varbits 2).
pub const TBW_VILLAGERS_VB: i32 = 902;
pub const VILLAGERS_SHOWN: i32 = 306783378;
/// `Skills.HERBLORE`.
pub const HERBLORE: i32 = 15;
/// `Items.CLEAN_VOLENCIA_MOSS_1532`.
pub const CLEAN_VOLENCIA_MOSS: i32 = 1532;

/// The quest object: `Quest(Quests.JUNGLE_POTION, 81, 80, 1, JPOT_STAGE_VARP, 0, 1, 12)`; `newInstance` answers
/// itself.
pub struct JunglePotion {
    definition: Definition,
}

impl Default for JunglePotion {
    fn default() -> Self {
        Self {
            definition: Definition {
                quest: quests::quest_ordinal(JUNGLE_POTION).expect("a Quests constant"),
                index: 81,
                button: 80,
                points: 1,
                configs: vec![JPOT_STAGE_VARP, 0, 1, 12],
            },
        }
    }
}

/// The journal's per-stage lines: (the lines struck, the line to do), from the highest stage down.
const STEPS: [(i32, &[&str], &str); 10] = [
    (
        10,
        &["I picked some fresh Rogues Purse for Trufitus."],
        "I need to give the !!Rogues Purse?? to !!Trufitus??.",
    ),
    (
        9,
        &[
            "I've given Snakeweed, Ardrigal, Sito Foil and",
            "Valencia Moss to Trufitus.",
        ],
        "I need to pick some fresh !!Rogues Purse?? for !!Trufitus??.",
    ),
    (
        8,
        &["I picked some fresh Volencia Moss for Trufitus."],
        "I need to give the !!Volencia Moss?? to !!Trufitus??.",
    ),
    (
        7,
        &[
            "I've given Snakeweed, Ardrigal and Sito Foil",
            "to Trufitus.",
        ],
        "I need to pick some fresh !!Volencia Moss?? for !!Trufitus??.",
    ),
    (
        6,
        &["I picked some fresh Sito Foil for Trufitus."],
        "I need to give the !!Sito Foil?? to !!Trufitus??.",
    ),
    (
        5,
        &["I've given Snakeweed and Ardrigal to Trufitus."],
        "I need to pick some fresh !!Sito Foil?? for !!Trufitus??.",
    ),
    (
        4,
        &["I picked some fresh Ardrigal for Trufitus."],
        "I need to give the !!Ardrigal?? to !!Trufitus??.",
    ),
    (
        3,
        &["I've given Snakeweed to Trufitus."],
        "I need to pick some fresh !!Ardrigal?? for !!Trufitus??.",
    ),
    (
        2,
        &["I picked some fresh Snakeweed for Trufitus."],
        "I need to give the !!Snake Weed?? to !!Trufitus??.",
    ),
    (
        1,
        &[],
        "I need to pick some fresh !!Snakeweed?? for !!Trufitus??.",
    ),
];

impl Quest for JunglePotion {
    fn class(&self) -> &str {
        CLASS
    }
    fn definition(&self) -> &Definition {
        &self.definition
    }

    /// `drawJournal(player, stage)`: the base body, then from line 12 by `getStage(player)` (the argument is
    /// shadowed) and whether `getQuestStage` is above 0.
    fn draw_journal(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        quest::draw_journal(h, &self.definition, player, stage)?;
        let mut ln: i32 = 12;
        let stage = quest::get_stage(h, &self.definition, player)?;
        let started = api::get_quest_stage(h, player, self.definition.quest)? > 0;
        let mut put = |h: &mut dyn QuestHost, text: Option<&str>, crossed: bool| -> Result<()> {
            let at = ln;
            ln = ln.wrapping_add(1);
            match text {
                Some(text) => quest::line_crossed(h, player, text, at, crossed),
                None => Ok(()),
            }
        };
        if !started {
            put(
                h,
                Some("I can start this quest by speaking to !!Trufitus Shakaya??"),
                false,
            )?;
            put(
                h,
                Some("who lives in the main hut in !!Tai Bwo Wannai??."),
                false,
            )?;
            put(h, Some("village on the island of !!Karamja??."), false)?;
        } else if stage <= 11 {
            put(
                h,
                Some("I spoke to Trufitus, he needs to commune with the"),
                true,
            )?;
            put(
                h,
                Some("gods, he's asked me to help him by collecting herbs."),
                true,
            )?;
            if stage >= 11 {
                put(h, None, false)?;
                put(h, Some("I've given Snakeweed, Ardrigal, Sito Foil,"), true)?;
                put(h, Some("Valencia Moss and Rogues Purse to Trufitus."), true)?;
                put(h, None, false)?;
                put(h, Some("Trufitus needs to commune with the gods."), true)?;
                put(h, None, false)?;
                put(h, Some("I should speak to !!Trufitus??"), false)?;
            } else if let Some((_, struck, todo)) = STEPS.iter().find(|(s, _, _)| stage >= *s) {
                put(h, None, false)?;
                for text in *struck {
                    put(h, Some(text), true)?;
                }
                if !struck.is_empty() {
                    put(h, None, false)?;
                }
                put(h, Some(todo), false)?;
            }
        } else {
            for text in [
                Some("Trufitus Shakaya of the Tai Bwo Wannai village needed"),
                Some("some jungle herbs in order to make a potion which would"),
                Some("help him commune with the gods. I collected five lots"),
                Some("of jungle herbs for him and he was able to"),
                Some("commune with the gods."),
                None,
                Some("As a reward he showed me some herblore techniques."),
                None,
                Some("<col=FF0000>QUEST COMPLETE!</col>"),
            ] {
                put(h, text, false)?;
            }
        }
        Ok(())
    }

    /// `updateVarps(player)`: varp 175 (saved) from the stage, 12 from stage 12 up; once complete, the villagers'
    /// varbit (saved).
    fn update_varps(&self, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        let q = self.definition.quest;
        if api::get_quest_stage(h, player, q)? >= 12 {
            h.varp(player, JPOT_STAGE_VARP, 12, true)?;
        } else {
            let stage = api::get_quest_stage(h, player, q)?;
            h.varp(player, JPOT_STAGE_VARP, stage, true)?;
        }
        if quest::is_completed(h, &self.definition, player)? {
            h.varbit(player, TBW_VILLAGERS_VB, VILLAGERS_SHOWN, true)?;
        }
        Ok(())
    }

    /// `reset(player)`: the villagers' varbit saved at 0, then the tab synchronised.
    fn reset(&self, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        h.varbit(player, TBW_VILLAGERS_VB, 0, true)?;
        repository::syncronize_tab(h, player)
    }

    /// `finish(player)`: the base body, the title (277:4), the clean volencia moss's model, the two reward lines
    /// (children 10 and 11) and 775 Herblore experience (`rewardXP`).
    fn finish(self: Arc<Self>, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        let ln = 10;
        quest::finish(h, self.clone(), player)?;
        h.send_string(
            player,
            "You have completed the Jungle Potion Quest!",
            277,
            4,
        )?;
        h.item_zoom(player, CLEAN_VOLENCIA_MOSS, 230, 277, 5)?;
        quest::draw_reward(h, player, "1 Quest Point", ln)?;
        quest::draw_reward(h, player, "775 Herblore XP", ln + 1)?;
        h.reward_xp(player, HERBLORE, 775.0)
    }
}
