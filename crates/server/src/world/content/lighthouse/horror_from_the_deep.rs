//! `HorrorFromTheDeep` (content/region/fremennik/lighthouse/quest/horror/HorrorFromTheDeep.kt): the
//! lighthouse north of the Barbarian Outpost. Larrissa starts it (stage 1), the bridge's two planks and
//! Gunnjorn's key take it to Larrissa again (2), the lighthouse door and Larrissa inside (3), the lamp's tar,
//! tinderbox and molten glass (4), the strange wall's six items (5), and the Dagannoth mother's death finishes it
//! (100). Its journal reads the quest's varbits of varp 351, its `updateVarps` writes varbit 34 from the stage,
//! `reset` clears varp 351 and the three attributes, `finish` shows the rusty casket and gives 4,662 Ranged,
//! Magic and Strength experience.
//!
//! Replayed against the quests corpus (fixtures/quests), which compiles the unchanged class over the
//! framework's recording adapters. docs/horror-from-the-deep.md has the scope.
use crate::world::quests::{
    self, Definition, Host as QuestHost, Player, Quest, Result, api, quest,
};
use std::sync::Arc;

/// The class name.
pub const CLASS: &str = "content.region.fremennik.lighthouse.quest.horror.HorrorFromTheDeep";
/// `Quests.HORROR_FROM_THE_DEEP`.
pub const HORROR_FROM_THE_DEEP: &str = "HORROR_FROM_THE_DEEP";
/// `Quests.HORROR_FROM_THE_DEEP.toString()`.
pub const QUEST_NAME: &str = "Horror from the Deep";

/// The companion's constants.
pub const HORROR_VARP: i32 = 351;
pub const HFTD_QUEST_VARBIT: i32 = 34;
pub const HFTD_DOOR: i32 = 35;
pub const HFTD_BRIDGE_W: i32 = 36;
pub const HFTD_BRIDGE_E: i32 = 37;
pub const HFTD_LIGHTHOUSE_KEY: i32 = 38;
pub const HFTD_LIGHTHOUSE_DOOR: i32 = 39;
pub const HFTD_WALL_FIRE: i32 = 40;
pub const HFTD_WALL_WATER: i32 = 41;
pub const HFTD_WALL_EARTH: i32 = 42;
pub const HFTD_WALL_AIR: i32 = 43;
pub const HFTD_WALL_SWORD: i32 = 44;
pub const HFTD_WALL_ARROW: i32 = 45;
pub const HFTD_LIGHT_TAR: i32 = 46;
pub const HFTD_LIGHT_LENS: i32 = 47;
pub const HFTD_LIGHT_LIT: i32 = 48;
pub const GOD_BOOKS_ACCESS: &str = "/save:god_books:access";
pub const HFTD_NEEDS_CASKET: &str = "/save:needs-casket";
pub const HFTD_COMBAT: &str = "dagFight";
pub const HFTD_TARGET: &str = "target";
pub const HFTD_BABY_DEAD: &str = "/save:hftd:babyDag";

/// `Items.RUSTY_CASKET_3849`, the reward screen's model.
pub const RUSTY_CASKET: i32 = 3849;
/// `Skills` slots.
pub const STRENGTH: i32 = 2;
pub const RANGE: i32 = 4;
pub const MAGIC: i32 = 6;
pub const AGILITY: i32 = 16;
/// The reward component.
const REWARD: i32 = 277;

/// The quest object: `Quest(Quests.HORROR_FROM_THE_DEEP, 77, 76, 2, HFTD_QUEST_VARBIT, 0, 1, 10)` (the varbit's
/// id passed as the tab's varp: the tab writes varp 34); `newInstance` answers itself.
pub struct HorrorFromTheDeep {
    definition: Definition,
}

impl Default for HorrorFromTheDeep {
    fn default() -> Self {
        Self {
            definition: Definition {
                quest: quests::quest_ordinal(HORROR_FROM_THE_DEEP).expect("a Quests constant"),
                index: 77,
                button: 76,
                points: 2,
                configs: vec![HFTD_QUEST_VARBIT, 0, 1, 10],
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
    /// `line++` on its own.
    fn skip(&mut self) {
        self.at = self.at.wrapping_add(1);
    }
    /// `line(player, text, line++)`.
    fn plain(&mut self, text: &str) -> Result<()> {
        let at = self.at;
        self.skip();
        quest::line(self.h, self.player, text, at)
    }
    /// `line(player, text, line++, crossed)`.
    fn crossed(&mut self, text: &str, crossed: bool) -> Result<()> {
        let at = self.at;
        self.skip();
        quest::line_crossed(self.h, self.player, text, at, crossed)
    }
}

/// `hasLevelStat(player, skill, level)`: the static level.
fn has_level_stat(h: &mut dyn QuestHost, player: Player, skill: i32, level: i32) -> Result<bool> {
    Ok(h.static_level(player, skill)? >= level)
}

/// `getVarbit(player, id) == 1`.
fn set(h: &mut dyn QuestHost, player: Player, varbit: i32) -> Result<bool> {
    Ok(h.api_get_varbit(player, varbit)? == 1)
}

impl Quest for HorrorFromTheDeep {
    fn class(&self) -> &str {
        CLASS
    }
    fn definition(&self) -> &Definition {
        &self.definition
    }

    /// `drawJournal(player, stage)`: the base body, the seven varbits read in the source's order, then the
    /// argument's stage's block.
    fn draw_journal(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        quest::draw_journal(h, &self.definition, player, stage)?;
        let key = set(h, player, HFTD_LIGHTHOUSE_KEY)?;
        let bridge_west = set(h, player, HFTD_BRIDGE_W)?;
        let bridge_east = set(h, player, HFTD_BRIDGE_E)?;
        let entered = set(h, player, HFTD_LIGHTHOUSE_DOOR)?;
        let tar = set(h, player, HFTD_LIGHT_TAR)?;
        let lit = set(h, player, HFTD_LIGHT_LIT)?;
        let lens = set(h, player, HFTD_LIGHT_LENS)?;
        let door = set(h, player, HFTD_DOOR)?;
        let mut j = Journal { h, player, at: 11 };
        match stage {
            0 => {
                j.plain("I can start this quest by speaking to !!Larrissa?? at the")?;
                j.plain("!!Lighthouse?? to the !!North?? of the !!Barbarian Outpost??.")?;
                j.plain("To complete this quest I need:")?;
                let at = j.at;
                j.skip();
                let agility = has_level_stat(j.h, player, AGILITY, 35)?;
                quest::line_crossed(j.h, player, "!!Level 35 agility??", at, agility)?;
                let at = j.at;
                j.skip();
                let magic = has_level_stat(j.h, player, MAGIC, 13)?;
                quest::line_crossed(
                    j.h,
                    player,
                    "!!Level 13 or higher magic will be an advantage??",
                    at,
                    magic,
                )?;
                j.plain("!!I must also be able to defeat strong level 100 enemies??")?;
                let at = j.at;
                quest::limit_scrolling(j.h, player, at, true)?;
            }
            1..=3 => {
                let done = stage >= 2;
                j.crossed(
                    "I travelled to an isolated !!Lighthouse?? north of the !!Barbarian outpost??, ",
                    done,
                )?;
                j.crossed(
                    "to find a !!Fremennik?? girl called !!Larrissa?? locked outside, ",
                    done,
                )?;
                j.crossed("and worried about her boyfriend !!Jossik??.", done)?;
                j.skip();
                if bridge_west && bridge_east {
                    j.crossed(
                        "I repaired the !!bridge?? to Rellekka with some planks.",
                        true,
                    )?;
                } else {
                    j.crossed(
                        "I need to !!repair the bridge?? leading to Rellekka.",
                        false,
                    )?;
                }
                if key {
                    j.crossed(
                        "I recovered a !!spare key?? from Larrissa's cousin !!Gunnjorn??",
                        true,
                    )?;
                } else {
                    j.crossed(
                        "I also need to get the lighthouse key from her cousin Gunnjorn.",
                        false,
                    )?;
                }
                j.skip();
                if stage == 1 && bridge_west && bridge_east && key {
                    j.crossed("I should talk to !!Larrissa??.", false)?;
                    j.skip();
                }
                if stage >= 2 {
                    j.crossed("I also need to use the key I got from Gunnjorn", entered)?;
                    j.crossed("to enter the lighthouse.", entered)?;
                    j.skip();
                    if entered && stage == 2 {
                        j.crossed("I should talk to !!Larrissa??.", false)?;
                        j.skip();
                    }
                }
                if stage >= 3 {
                    j.crossed(
                        "Now I need to find some way of fixing the lighthouse lamp.",
                        false,
                    )?;
                    j.crossed("I need to re-tar the lighthouse torch.", tar)?;
                    j.crossed("I need to light the lighthouse torch.", lit)?;
                    j.crossed("I need to fix the lighthouse lens.", lens)?;
                }
            }
            4..=5 => {
                j.crossed(
                    "I repaired the bridge leading to Rellekka and got a key from Gunnjorn",
                    true,
                )?;
                j.crossed("so I could enter the lighthouse.", true)?;
                j.crossed("I have re-tarred the lighthouse torch.", true)?;
                j.crossed("I have fixed the lighthouse lens.", true)?;
                j.crossed("I have relit the lighthouse torch.", true)?;
                j.skip();
                if stage == 4 && door {
                    j.crossed(
                        "After I entered the !!lighthouse??, and repaired the !!lighting mechanism??,",
                        false,
                    )?;
                    j.crossed(
                        "I discovered a !!strange wall?? that blocked the entrance to an",
                        false,
                    )?;
                    j.crossed("underground cavern.", false)?;
                    j.skip();
                }
                if stage == 5 {
                    j.crossed(
                        "I found Jossik in an underground cavern, behind a strange wall",
                        false,
                    )?;
                    j.crossed("where he had been attacked by some sea creatures.", false)?;
                    j.crossed("I must defeat these sea monsters to save him!", false)?;
                }
            }
            100 => {
                j.crossed("I travelled to an isolated Lighthouse north of the", true)?;
                j.crossed(
                    "Barbarian outpost, to find a Fremennik girl called Larrissa",
                    true,
                )?;
                j.crossed(
                    "locked outside, and worried about her boyfriend Jossik.",
                    true,
                )?;
                j.skip();
                j.crossed(
                    "I recovered a spare key from Larrissa's cousin Gunnjorn",
                    true,
                )?;
                j.crossed(
                    "and repaired the bridge to Rellekka with some planks.",
                    true,
                )?;
                j.skip();
                j.crossed(
                    "After I entered the lighthouse, and repaired the lighting",
                    true,
                )?;
                j.crossed(
                    "mechanism, I discovered a strange wall that blocked the",
                    true,
                )?;
                j.crossed("entrance to an underground cavern, where Jossik was.", true)?;
                j.crossed("", true)?;
                j.skip();
                j.crossed("After I killed some strange sea monsters, I managed", true)?;
                j.crossed("to get !!Jossik?? out of the cavern and back to the", true)?;
                j.crossed("lighthouse.", true)?;
                j.skip();
                let at = j.at;
                j.skip();
                let access = j.h.api_attribute_bool(player, GOD_BOOKS_ACCESS, false)?;
                quest::line_crossed(
                    j.h,
                    player,
                    "I found a !!strange casket?? on the dead body of the !!sea monster??, ",
                    at,
                    access,
                )?;
                let at = j.at;
                j.skip();
                let access = j.h.api_attribute_bool(player, GOD_BOOKS_ACCESS, false)?;
                quest::line_crossed(
                    j.h,
                    player,
                    "which !!Jossik?? said he could tell me about.",
                    at,
                    access,
                )?;
                j.skip();
                let at = j.at;
                quest::line_crossed(j.h, player, "<col=FF0000>QUEST COMPLETE!</col>", at, false)?;
                quest::limit_scrolling(j.h, player, at, false)?;
            }
            _ => {}
        }
        Ok(())
    }

    /// `finish(player)`: the base body, the title (the only quest whose title is not "You have completed"),
    /// the rusty casket's model at the default zoom 230, three reward lines from 10, 4,662 experience in each
    /// of Ranged, Magic and Strength, then the baby Dagannoth's attribute removed (the others stay).
    fn finish(self: Arc<Self>, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        quest::finish(h, self.clone(), player)?;
        h.send_string(
            player,
            &format!("You have survived the {QUEST_NAME}!"),
            REWARD,
            4,
        )?;
        h.item_zoom(player, RUSTY_CASKET, 230, REWARD, 5)?;
        for (ln, text) in (10..).zip([
            "2 Quest Points",
            "4662 XP in each of: Ranged,",
            "Magic, Strength",
        ]) {
            quest::draw_reward(h, player, text, ln)?;
        }
        h.reward_xp(player, RANGE, 4662.0)?;
        h.reward_xp(player, MAGIC, 4662.0)?;
        h.reward_xp(player, STRENGTH, 4662.0)?;
        h.api_remove_attribute(player, HFTD_BABY_DEAD)
    }

    /// `reset(player)`: the three attributes removed, then varp 351 (every varbit of the quest) saved at 0.
    fn reset(&self, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        for a in [HFTD_NEEDS_CASKET, GOD_BOOKS_ACCESS, HFTD_BABY_DEAD] {
            h.api_remove_attribute(player, a)?;
        }
        h.varp(player, HORROR_VARP, 0, true)
    }

    /// `updateVarps(player)`: varbit 34 saved at the stage (10 from stage 10 on).
    fn update_varps(&self, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        let stage = api::get_quest_stage(h, player, self.definition.quest)?;
        let value = if stage >= 10 { 10 } else { stage };
        h.varbit(player, HFTD_QUEST_VARBIT, value, true)
    }
}
