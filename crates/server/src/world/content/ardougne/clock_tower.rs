//! `ClockTower` (content/region/kandarin/ardougne/quest/clocktower/ClockTower.kt): Brother Kojo's clock tower south
//! of Ardougne. Kojo starts it (stage 1); each cog placed on its spindle (ClockTowerListener) adds one to the stage
//! and sets its `/save:quest:clocktower-<colour>cogplaced` attribute; with all four placed (5) Kojo finishes it.
//!
//! Replayed against the quests corpus (fixtures/quests), which compiles the unchanged class over the framework's
//! recording adapters. docs/clock-tower.md has the scope.
use crate::world::quests::{self, Definition, Host as QuestHost, Player, Quest, Result, quest};
use std::sync::Arc;

/// The class name.
pub const CLASS: &str = "content.region.kandarin.ardougne.quest.clocktower.ClockTower";
/// `Quests.CLOCK_TOWER`.
pub const CLOCK_TOWER: &str = "CLOCK_TOWER";
/// `Items.COINS_995`.
pub const COINS: i32 = 995;
/// The companion's attributes.
pub const BLUE_COG: &str = "/save:quest:clocktower-bluecogplaced";
pub const BLACK_COG: &str = "/save:quest:clocktower-blackcogplaced";
pub const WHITE_COG: &str = "/save:quest:clocktower-whitecogplaced";
pub const RED_COG: &str = "/save:quest:clocktower-redcogplaced";
pub const BLACK_COG_COOLED: &str = "/save:quest:clocktower-blackcogcooled";
pub const RATS_POISONED: &str = "/save:quest:clocktower-poisonplaced";
pub const ASK_KOJO_ABOUT_RATS: &str = "quest:clocktower-askkojoaboutrats";
/// The reward component.
const REWARD: i32 = 277;

/// The quest object: `Quest(Quests.CLOCK_TOWER, 38, 37, 1, 10, 0, 1, 8)`; `newInstance` answers itself.
pub struct ClockTower {
    definition: Definition,
}

impl Default for ClockTower {
    fn default() -> Self {
        Self {
            definition: Definition {
                quest: quests::quest_ordinal(CLOCK_TOWER).expect("a Quests constant"),
                index: 38,
                button: 37,
                points: 1,
                configs: vec![10, 0, 1, 8],
            },
        }
    }
}

impl Quest for ClockTower {
    fn class(&self) -> &str {
        CLASS
    }
    fn definition(&self) -> &Definition {
        &self.definition
    }

    /// `drawJournal(player, stage)`: the base body, then from line 12 by the player's own stage (`getStage(player)`
    /// shadows the argument), each cog's line by its attribute (`getAttribute`, struck through when placed).
    fn draw_journal(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        quest::draw_journal(h, &self.definition, player, stage)?;
        let mut ln: i32 = 12;
        let stage = quest::get_stage(h, &self.definition, player)?;
        let mut put = |h: &mut dyn QuestHost, text: &str, crossed: Option<bool>| -> Result<()> {
            let at = ln;
            ln = ln.wrapping_add(1);
            match crossed {
                None => quest::line(h, player, text, at),
                Some(c) => quest::line_crossed(h, player, text, at, c),
            }
        };
        match stage {
            0 => {
                put(
                    h,
                    "I can start this quest by speaking to !!Brother Kojo?? at the",
                    None,
                )?;
                put(
                    h,
                    "!!Clock Tower?? which is located !!South?? of !!Ardougne??",
                    None,
                )?;
            }
            1..=10 => {
                put(
                    h,
                    "I spoke to Brother Kojo at the Clock Tower South of",
                    Some(true),
                )?;
                put(
                    h,
                    "Ardougne and agreed to help him repair the clock.",
                    Some(true),
                )?;
                put(
                    h,
                    "To repair the clock I need to find the four coloured cogs",
                    Some(false),
                )?;
                put(
                    h,
                    "and place them on the four correctly coloured spindles.",
                    Some(false),
                )?;
                for (key, colour) in [
                    (BLUE_COG, "Blue"),
                    (BLACK_COG, "Black"),
                    (WHITE_COG, "White"),
                    (RED_COG, "Red"),
                ] {
                    let placed = h.api_attribute_bool(player, key, false)?;
                    let text = if placed {
                        format!("I placed the !!{colour} Cog?? on it's !!spindle??.")
                    } else {
                        format!("I haven't placed the !!{colour} Cog?? on it's !!spindle?? yet.")
                    };
                    let crossed = h.api_attribute_bool(player, key, false)?;
                    put(h, &text, Some(crossed))?;
                }
            }
            100 => {
                put(
                    h,
                    "I spoke to Brother Kojo at the Clock Tower South of",
                    Some(true),
                )?;
                put(
                    h,
                    "I have placed all four cogs successfully on the spindles.",
                    Some(true),
                )?;
                put(
                    h,
                    "Brother Kojo was grateful for all my help and rewarded me.",
                    Some(true),
                )?;
                ln = ln.wrapping_add(1);
                quest::line(h, player, "<col=FF0000>QUEST COMPLETE!</col>", ln)?;
            }
            _ => {}
        }
        Ok(())
    }

    /// `finish(player)`: the base body, the title (277, 4), the coins' model (zoom 240), two reward lines from 10,
    /// then 500 coins (`addItemOrDrop`).
    fn finish(self: Arc<Self>, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        quest::finish(h, self.clone(), player)?;
        h.send_string(
            player,
            "You have completed the Clock Tower Quest!",
            REWARD,
            4,
        )?;
        h.item_zoom(player, COINS, 240, REWARD, 5)?;
        for (ln, text) in (10..).zip(["1 Quest Point", "500 coins"]) {
            quest::draw_reward(h, player, text, ln)?;
        }
        h.api_add_item_or_drop(player, COINS, 500)
    }
}
