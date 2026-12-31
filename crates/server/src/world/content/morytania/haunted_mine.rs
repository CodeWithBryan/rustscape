//! `HauntedMine` (content/region/morytania/quest/hauntedmine/HauntedMine.kt): the Saradominist zealot outside the
//! mines starts it (1); the mine entered (2), level 4 reached (3), the lift (4), level 6 without (5) and with (6) a
//! glowing fungus, Treus Dayth killed (7), the salve shard cut (8) and the finish (100). Its journal reads ContentAPI
//! `getQuestStage` (the argument shadowed) and, at stage 0, the Agility and Crafting static levels and Priest in
//! Peril; `reset` removes three attributes, sets varbit 382 (the quest's varp id, passed as a varbit id) to 0 and
//! removes Lair of Tarn's kill; `setStage` runs `updateVarps`, which writes varbit 382 once for each test the stage
//! passes (the `<=` tests all pass at low stages, in order); `finish` gives 22,000 Strength experience.
//!
//! Replayed against the quests corpus (fixtures/quests), which compiles the unchanged class (with LairOfTarn.kt for
//! its attribute) over the framework's recording adapters. docs/haunted-mine.md has the scope.
use crate::world::quests::{
    self, Definition, Host as QuestHost, Player, Quest, Result, api, quest,
};
use std::sync::Arc;

/// The class name.
pub const CLASS: &str = "content.region.morytania.quest.hauntedmine.HauntedMine";
/// `Quests.HAUNTED_MINE`.
pub const HAUNTED_MINE: &str = "HAUNTED_MINE";
/// `HAUNTED_MINE_VARP`.
pub const HAUNTED_MINE_VARP: i32 = 382;
/// The companion's attributes `reset` removes.
pub const ATTR_FUNGUS_PLACED: &str = "/save:quest:hauntedmine-fungusplaced";
pub const ATTR_CART_SENT_SUCCESS: &str = "/save:quest:hauntedmine-cartsent";
pub const ATTR_KEY_MENTIONED: &str = "/save:quest:hauntedmine-keymentioned";
/// `LairOfTarn.ATTR_KILLED_TARN`.
pub const ATTR_KILLED_TARN: &str = "/save:miniquest:lairoftarn-killedtarn";
/// `Items.SALVE_AMULET_4081`.
pub const SALVE_AMULET: i32 = 4081;
/// `Skills` slots.
pub const STRENGTH: i32 = 2;
pub const CRAFTING: i32 = 12;
pub const AGILITY: i32 = 16;
const REWARD: i32 = 277;

/// The quest object: `Quest(Quests.HAUNTED_MINE, 73, 72, 2, 382, 0, 1, 11)`; `newInstance` answers itself.
pub struct HauntedMine {
    definition: Definition,
}

impl Default for HauntedMine {
    fn default() -> Self {
        Self {
            definition: Definition {
                quest: quests::quest_ordinal(HAUNTED_MINE).expect("a Quests constant"),
                index: 73,
                button: 72,
                points: 2,
                configs: vec![HAUNTED_MINE_VARP, 0, 1, 11],
            },
        }
    }
}

/// ContentAPI `hasLevelStat`: `player.skills.getStaticLevel(skill) >= level`.
fn has_level_stat(h: &mut dyn QuestHost, player: Player, skill: i32, level: i32) -> Result<bool> {
    Ok(h.static_level(player, skill)? >= level)
}

/// `line++`.
fn take(line: &mut i32) -> i32 {
    let at = *line;
    *line = line.wrapping_add(1);
    at
}
/// `line(player, text, line++, crossed)`.
fn next(
    h: &mut dyn QuestHost,
    player: Player,
    line: &mut i32,
    text: &str,
    crossed: bool,
) -> Result<()> {
    let at = take(line);
    quest::line_crossed(h, player, text, at, crossed)
}

impl Quest for HauntedMine {
    fn class(&self) -> &str {
        CLASS
    }
    fn definition(&self) -> &Definition {
        &self.definition
    }

    /// `drawJournal(player, stage)`: the base body, then from line 12 by ContentAPI `getQuestStage`; stage 0 ends
    /// with `limitScrolling(line, true)` and every stage with `limitScrolling(line, false)`.
    fn draw_journal(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        quest::draw_journal(h, &self.definition, player, stage)?;
        let stage = api::get_quest_stage(h, player, self.definition.quest)?;
        let mut line = 12;
        if stage == 0 {
            next(
                h,
                player,
                &mut line,
                "I can start this quest by speaking to the !!Saradominist??",
                false,
            )?;
            next(
                h,
                player,
                &mut line,
                "!!Zealot?? outside the !!mines of Morytania??.",
                false,
            )?;
            next(
                h,
                player,
                &mut line,
                "To complete this quest I need:",
                false,
            )?;
            // `line++` is evaluated before the level is read.
            let at = take(&mut line);
            let met = has_level_stat(h, player, AGILITY, 15)?;
            quest::line_crossed(h, player, "Level 15 Agility.", at, met)?;
            let at = take(&mut line);
            let met = has_level_stat(h, player, CRAFTING, 35)?;
            quest::line_crossed(h, player, "Level 35 Crafting.", at, met)?;
            let at = take(&mut line);
            let pip = quests::quest_ordinal("PRIEST_IN_PERIL").expect("a Quests constant");
            let done = api::is_quest_complete(h, player, pip)?;
            quest::line_crossed(h, player, "Access to Morytania.", at, done)?;
            next(
                h,
                player,
                &mut line,
                "I must be able to !!defeat a level 95 enemy.??",
                false,
            )?;
            quest::limit_scrolling(h, player, line, true)?;
        }
        let bands: [(i32, &[&str]); 8] = [
            (
                1,
                &[
                    "I met a fanatic Saradominist just outside the Morytanian",
                    "mines. He told me that the mines had been sealed, but",
                    "contained within them !!crystals?? of a great power over evil.",
                ],
            ),
            (
                2,
                &[
                    "I managed to get into the mines via a thin tunnel high up in",
                    "the mountains.",
                ],
            ),
            (
                3,
                &[
                    "Now I must reach the !!lower levels?? where apparently the",
                    "!!crystals?? can be found.",
                ],
            ),
            (
                4,
                &[
                    "I managed to start the !!lift?? which allowed me to get to",
                    "the !!lower levels??.",
                    "Now I can continue my search for the !!crystals??.",
                ],
            ),
            (
                5,
                &["The !!lower levels?? of the mine were too !!dark?? to navigate."],
            ),
            (
                6,
                &[
                    "I had to use a !!glowing fungus?? from the upper levels",
                    "to !!Light?? the way.",
                ],
            ),
            (
                7,
                &[
                    "I found a !!key?? in the !!lower levels??. I had to fight a",
                    "powerful !!ghost?? who tried to prevent me taking it.",
                ],
            ),
            (
                8,
                &[
                    "I used this !!key?? to reach the legendary !!crystals??, from",
                    "which I cut a !!salve shard?? to aid in fighting the undead.",
                ],
            ),
        ];
        for (from, texts) in bands {
            if stage >= from {
                for text in texts {
                    next(h, player, &mut line, text, stage > from)?;
                }
            }
        }
        if stage >= 100 {
            take(&mut line);
            next(
                h,
                player,
                &mut line,
                "<col=FF0000>QUEST COMPLETE!</col>",
                false,
            )?;
        }
        quest::limit_scrolling(h, player, line, false)
    }

    /// `reset(player)`: ContentAPI `removeAttribute` of the three, `setVarbit(player, 382, 0, true)`, then Lair of
    /// Tarn's kill removed.
    fn reset(&self, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        h.api_remove_attribute(player, ATTR_FUNGUS_PLACED)?;
        h.api_remove_attribute(player, ATTR_CART_SENT_SUCCESS)?;
        h.api_remove_attribute(player, ATTR_KEY_MENTIONED)?;
        h.varbit(player, HAUNTED_MINE_VARP, 0, true)?;
        h.api_remove_attribute(player, ATTR_KILLED_TARN)
    }

    /// `finish(player)`: the base body, the title, the salve amulet's model at zoom 230, three reward lines from 10
    /// and 22,000 Strength experience.
    fn finish(self: Arc<Self>, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        quest::finish(h, self.clone(), player)?;
        h.send_string(
            player,
            "You have completed the Haunted Mine Quest!",
            REWARD,
            4,
        )?;
        h.item_zoom(player, SALVE_AMULET, 230, REWARD, 5)?;
        for (ln, text) in (10..).zip([
            "2 quest points",
            "22,000 Strength XP",
            "Access to Tarn's Lair",
        ]) {
            quest::draw_reward(h, player, text, ln)?;
        }
        h.reward_xp(player, STRENGTH, 22000.0)
    }

    /// `setStage(player, stage)`: the base body, then `updateVarps`.
    fn set_stage(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        quest::set_stage(h, &self.definition, player, stage)?;
        self.update_varps(h, player)
    }

    /// `updateVarps(player)`: eight tests, each reading ContentAPI `getQuestStage` again; varbit 382 (saved) is
    /// written for each that passes, in order.
    fn update_varps(&self, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        type Test = fn(i32) -> bool;
        let tests: [(Test, i32); 8] = [
            (|s| s == 0, 0),
            (|s| s <= 1, 1),
            (|s| s <= 2, 3),
            (|s| s <= 4, 4),
            (|s| s <= 5, 6),
            (|s| s <= 6, 7),
            (|s| s <= 7, 8),
            (|s| s >= 100, 11),
        ];
        for (test, value) in tests {
            if test(api::get_quest_stage(h, player, self.definition.quest)?) {
                h.varbit(player, HAUNTED_MINE_VARP, value, true)?;
            }
        }
        Ok(())
    }
}
