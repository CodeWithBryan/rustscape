//! `TearsOfGuthix` (content/region/misthalin/lumbridge/quest/tearsofguthix/TearsOfGuthix.kt): Juna the serpent, in
//! the chasm beneath the Lumbridge Swamp Caves, hears a story and asks for a bowl of the magic stone (1); the bowl
//! handed over finishes it (100). Its journal reads the repository's stage (`getStage`, the argument shadowed) and
//! ContentAPI `getQuestStage` for the start; at stage 0 the Firemaking, Crafting and Mining levels and the quest
//! points, then the two advantages; at 100 the minigame's wait by the companion's `daysLeft` (the time since the
//! saved date of the last visit, `System.currentTimeMillis()`), `xpLeft` (the total experience gained since) and
//! `questPointsLeft`. `reset` removes the three saved attributes; `finish` gives 1,000 Crafting experience.
//!
//! Replayed against the quests corpus (fixtures/quests), which compiles the unchanged class over the framework's
//! recording adapters (its companion's `System.currentTimeMillis()` redirected to the case's clock).
//! docs/tears-of-guthix.md has the scope.
use crate::world::quests::{
    self, Definition, Host as QuestHost, Player, Quest, Result, api, quest,
};
use std::sync::Arc;

/// The class name.
pub const CLASS: &str = "content.region.misthalin.lumbridge.quest.tearsofguthix.TearsOfGuthix";
/// `Quests.TEARS_OF_GUTHIX`.
pub const TEARS_OF_GUTHIX: &str = "TEARS_OF_GUTHIX";
/// The companion's saved attributes.
pub const ATTRIBUTE_PREVIOUS_DATE: &str = "/save:quest:tearsofguthix-previousdateofaccess";
pub const ATTRIBUTE_PREVIOUS_XP_AMOUNT: &str = "/save:quest:tearsofguthix-previousxpamount";
pub const ATTRIBUTE_PREVIOUS_QUEST_POINTS: &str = "/save:quest:tearsofguthix-previousquestpoints";
/// `Items.STONE_BOWL_4704`.
pub const STONE_BOWL: i32 = 4704;
/// `Skills` slots.
pub const CRAFTING: i32 = 12;
pub const SMITHING: i32 = 13;
pub const MINING: i32 = 14;
pub const FIREMAKING: i32 = 11;
const REWARD: i32 = 277;
const DAY_MILLIS: i64 = 86_400_000;

/// The quest object: `Quest(Quests.TEARS_OF_GUTHIX, 120, 119, 1, 449, 451, 0, 1, 2)`; `newInstance` answers itself.
pub struct TearsOfGuthix {
    definition: Definition,
}

impl Default for TearsOfGuthix {
    fn default() -> Self {
        Self {
            definition: Definition {
                quest: quests::quest_ordinal(TEARS_OF_GUTHIX).expect("a Quests constant"),
                index: 120,
                button: 119,
                points: 1,
                configs: vec![449, 451, 0, 1, 2],
            },
        }
    }
}

/// ContentAPI `hasLevelStat`: `player.skills.getStaticLevel(skill) >= level`.
fn has_level_stat(h: &mut dyn QuestHost, player: Player, skill: i32, level: i32) -> Result<bool> {
    Ok(h.static_level(player, skill)? >= level)
}

/// The companion's `daysLeft(player)`: `6 - ((System.currentTimeMillis() - previous date) / 86400000L).toInt()`.
pub fn days_left(h: &mut dyn QuestHost, player: Player) -> Result<i32> {
    let current = h.current_time_millis()?;
    let previous = h.api_attribute_long(player, ATTRIBUTE_PREVIOUS_DATE, 0)?;
    let days = current.wrapping_sub(previous) / DAY_MILLIS;
    Ok(6i32.wrapping_sub(days as i32))
}

/// The companion's `xpLeft(player)`: `100000 - (player.skills.totalXp - previous amount)`.
pub fn xp_left(h: &mut dyn QuestHost, player: Player) -> Result<i32> {
    let current = h.total_xp(player)?;
    let previous = h.api_attribute_int(player, ATTRIBUTE_PREVIOUS_XP_AMOUNT, 0)?;
    Ok(100_000i32.wrapping_sub(current.wrapping_sub(previous)))
}

/// The companion's `questPointsLeft(player)`: `1 - (getQuestPoints(player) - previous points)`.
pub fn quest_points_left(h: &mut dyn QuestHost, player: Player) -> Result<i32> {
    let current = api::get_quest_points(h, player)?;
    let previous = h.api_attribute_int(player, ATTRIBUTE_PREVIOUS_QUEST_POINTS, 0)?;
    Ok(1i32.wrapping_sub(current.wrapping_sub(previous)))
}

/// The companion's `hasRequirements(player)`: 43 quest points, Firemaking 49, Crafting 20 and Mining 20, every one
/// read (`arrayOf(...).all`).
pub fn has_requirements(h: &mut dyn QuestHost, player: Player) -> Result<bool> {
    let points = api::get_quest_points(h, player)? >= 43;
    let fire = has_level_stat(h, player, FIREMAKING, 49)?;
    let craft = has_level_stat(h, player, CRAFTING, 20)?;
    let mining = has_level_stat(h, player, MINING, 20)?;
    Ok(points && fire && craft && mining)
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
/// `line(player, text, line++, <level test>)`: `line++` is evaluated before the level is read.
fn level_line(
    h: &mut dyn QuestHost,
    player: Player,
    line: &mut i32,
    text: &str,
    skill: i32,
    level: i32,
) -> Result<()> {
    let at = take(line);
    let met = has_level_stat(h, player, skill, level)?;
    quest::line_crossed(h, player, text, at, met)
}

impl Quest for TearsOfGuthix {
    fn class(&self) -> &str {
        CLASS
    }
    fn definition(&self) -> &Definition {
        &self.definition
    }

    /// `drawJournal(player, stage)`: the base body, then from line 12 by the repository's stage.
    fn draw_journal(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        quest::draw_journal(h, &self.definition, player, stage)?;
        let mut line = 12;
        let stage = quest::get_stage(h, &self.definition, player)?;
        let started = api::get_quest_stage(h, player, self.definition.quest)? > 0;
        let l = &mut line;
        if !started {
            next(
                h,
                player,
                l,
                "I can start this quest by speaking to !!Juna the serpent?? who",
                false,
            )?;
            next(
                h,
                player,
                l,
                "lives deep in the !!Lumbridge Swamp Caves??.",
                false,
            )?;
            next(h, player, l, "I will need to have:", false)?;
            level_line(h, player, l, "Level 49 firemaking", FIREMAKING, 49)?;
            level_line(h, player, l, "!!Level 20 crafting??", CRAFTING, 20)?;
            level_line(h, player, l, "!!Level 20 mining??", MINING, 20)?;
            let at = take(l);
            let points = api::get_quest_points(h, player)? >= 43;
            quest::line_crossed(h, player, "!!43 quest points??", at, points)?;
            level_line(
                h,
                player,
                l,
                "!!Level 49 crafting would be an advantage??",
                CRAFTING,
                49,
            )?;
            level_line(
                h,
                player,
                l,
                "!!Level 49 smithing would be an advantage??",
                SMITHING,
                49,
            )?;
        } else if stage < 100 {
            next(
                h,
                player,
                l,
                "I met Juna the serpent in a deep chasm beneath the",
                true,
            )?;
            next(h, player, l, "Lumbridge Swamp Caves.", true)?;
            next(
                h,
                player,
                l,
                "I told her a story and she said she would let me into the",
                false,
            )?;
            next(
                h,
                player,
                l,
                "Tears of Guthix cave if I brought her a !!bowl?? made from the",
                false,
            )?;
            next(
                h,
                player,
                l,
                "stone in !!the cave on the South side of the chasm??.",
                false,
            )?;
        } else {
            next(
                h,
                player,
                l,
                "I met Juna the serpent in a deep chasm beneath the",
                true,
            )?;
            next(
                h,
                player,
                l,
                "Lumbridge Swamp Caves. I made a bowl out of magical",
                true,
            )?;
            next(
                h,
                player,
                l,
                "stone in order to catch the Tears of Guthix.",
                true,
            )?;
            take(l);
            let at = take(l);
            quest::line(h, player, "<col=FF0000>QUEST COMPLETE!</col>", at)?;
            take(l);
            next(
                h,
                player,
                l,
                "Now Juna will let me into the cave to collect the Tears if I",
                false,
            )?;
            next(
                h,
                player,
                l,
                "!!tell her stories?? of my adventures.",
                false,
            )?;
            // The minigame's wait: each `&&` test reads again.
            let first = days_left(h, player)? > 0
                && xp_left(h, player)? > 0
                && quest_points_left(h, player)? > 0;
            if first {
                let days = days_left(h, player)?;
                let text =
                    format!("I will be able to collect the Tears of Guthix !!in {days} days??, as");
                next(h, player, l, &text, false)?;
                let xp = xp_left(h, player)?;
                let text = format!("long as I gain either !!1 Quest Point?? or !!{xp} total XP??");
                next(h, player, l, &text, false)?;
            } else if xp_left(h, player)? > 0 && quest_points_left(h, player)? > 0 {
                next(
                    h,
                    player,
                    l,
                    "I will be able to collect the Tears of Guthix, as long as I",
                    false,
                )?;
                let xp = xp_left(h, player)?;
                let text = format!("gain either !!1 Quest Point?? or !!{xp} total XP??");
                next(h, player, l, &text, false)?;
            } else if days_left(h, player)? > 0 {
                let days = days_left(h, player)?;
                let text =
                    format!("I will be able to collect the Tears of Guthix !!in {days} days??.");
                next(h, player, l, &text, false)?;
            } else {
                next(
                    h,
                    player,
                    l,
                    "I have had enough adventures to tell Juna more stories,",
                    false,
                )?;
                next(
                    h,
                    player,
                    l,
                    "and a week has passed since I last collected the Tears. I",
                    false,
                )?;
                next(h, player, l, "can visit Juna again now.", false)?;
            }
        }
        Ok(())
    }

    /// `finish(player)`: the base body, the title, the stone bowl's model at zoom 230, four reward lines from 10 and
    /// 1,000 Crafting experience.
    fn finish(self: Arc<Self>, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        quest::finish(h, self.clone(), player)?;
        h.send_string(
            player,
            "You have completed the Tears of Guthix quest!",
            REWARD,
            4,
        )?;
        h.item_zoom(player, STONE_BOWL, 230, REWARD, 5)?;
        for (ln, text) in (10..).zip([
            "1 quest point",
            "1,000 Crafting XP",
            "Access to the Tears of Guthix",
            "cave",
        ]) {
            quest::draw_reward(h, player, text, ln)?;
        }
        h.reward_xp(player, CRAFTING, 1000.0)
    }

    /// `reset(player)`: ContentAPI `removeAttribute` of the three saved attributes.
    fn reset(&self, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        h.api_remove_attribute(player, ATTRIBUTE_PREVIOUS_DATE)?;
        h.api_remove_attribute(player, ATTRIBUTE_PREVIOUS_XP_AMOUNT)?;
        h.api_remove_attribute(player, ATTRIBUTE_PREVIOUS_QUEST_POINTS)
    }
}
