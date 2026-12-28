//! `SheepShearer` (content/region/misthalin/lumbridge/quest/sheepshearer/SheepShearer.kt):
//! Fred the Farmer's twenty balls of wool. Fred starts it and takes the
//! wool (`fred_the_farmer_dialogue`, stages 10, 90 and the finish); the
//! shearing is SheepBehavior's (`world::creatures::sheep`, which also marks
//! the penguin sheep) and the spinning the spinning wheel's.
//!
//! Replayed against the quests corpus (fixtures/quests), which compiles the
//! unchanged class over the framework's recording adapters, and run by the
//! fred-the-farmer-dialogue corpus under the quest kit's overlay.
//! docs/sheep-shearer.md has the scope.
use crate::world::quests::{self, Definition, Host as QuestHost, Player, Quest, Result, quest};
use std::sync::Arc;

/// The class name.
pub const CLASS: &str = "content.region.misthalin.lumbridge.quest.sheepshearer.SheepShearer";
/// `Quests.SHEEP_SHEARER`.
pub const SHEEP_SHEARER: &str = "SHEEP_SHEARER";
/// `Skills.CRAFTING`.
pub const CRAFTING: i32 = 12;
/// `Items.SHEARS_1735`.
pub const SHEARS: i32 = 1735;
/// `Items.BALL_OF_WOOL_1759`.
pub const BALL_OF_WOOL: i32 = 1759;
/// `Items.WOOL_1737`.
pub const WOOL: i32 = 1737;
/// `Items.COINS_995`.
pub const COINS: i32 = 995;
/// `ATTR_NUM_BALLS_OF_WOOL_DELIVERED`.
pub const ATTR_DELIVERED: &str = "/save:sheep-shearer:num-balls-of-wool-delivered";
/// `ATTR_IS_PENGUIN_SHEEP_SHEARED`.
pub const ATTR_PENGUIN: &str = "/save:sheep-shearer:is-penguin-sheep-sheared";

/// The quest object: `Quest(Quests.SHEEP_SHEARER, 28, 27, 1, 179, 0, 20,
/// 21)`; `newInstance` answers itself.
pub struct SheepShearer {
    definition: Definition,
}

impl Default for SheepShearer {
    fn default() -> Self {
        Self {
            definition: Definition {
                quest: quests::quest_ordinal(SHEEP_SHEARER).expect("a Quests constant"),
                index: 28,
                button: 27,
                points: 1,
                configs: vec![179, 0, 20, 21],
            },
        }
    }
}

/// The companion's counts over the quest host (the journal's): the
/// ContentAPI `getAttribute` and `amountInInventory`.
impl SheepShearer {
    /// `getBallsOfWoolDelivered(player)`.
    pub fn delivered(h: &mut dyn QuestHost, player: Player) -> Result<i32> {
        h.api_attribute_int(player, ATTR_DELIVERED, 0)
    }
    /// `getBallsOfWoolRequired(player)`: `20 - delivered`.
    pub fn required(h: &mut dyn QuestHost, player: Player) -> Result<i32> {
        Ok(20i32.wrapping_sub(Self::delivered(h, player)?))
    }
    /// `getBallsOfWoolToRemove(player)`: `min(required, amountInInventory)`.
    pub fn to_remove(h: &mut dyn QuestHost, player: Player) -> Result<i32> {
        let required = Self::required(h, player)?;
        Ok(required.min(h.api_amount_in_inventory(player, BALL_OF_WOOL)?))
    }
    /// `getBallsOfWoolToCollect(player)`: `required - toRemove` (each read
    /// again).
    pub fn to_collect(h: &mut dyn QuestHost, player: Player) -> Result<i32> {
        let required = Self::required(h, player)?;
        Ok(required.wrapping_sub(Self::to_remove(h, player)?))
    }
}

/// The journal's line counter (`var ln = 11`).
struct Journal<'a> {
    h: &'a mut dyn QuestHost,
    player: Player,
    at: i32,
}

impl Journal<'_> {
    fn skip(&mut self) {
        self.at = self.at.wrapping_add(1);
    }
    /// `line(player, text, ln++)`.
    fn line(&mut self, text: &str) -> Result<()> {
        let at = self.at;
        self.skip();
        quest::line(self.h, self.player, text, at)
    }
    /// `line(player, text, ln++, true)`.
    fn crossed(&mut self, text: &str) -> Result<()> {
        let at = self.at;
        self.skip();
        quest::line_crossed(self.h, self.player, text, at, true)
    }
}

impl Quest for SheepShearer {
    fn class(&self) -> &str {
        CLASS
    }
    fn definition(&self) -> &Definition {
        &self.definition
    }

    /// `drawJournal(player, stage)`: the base body, then the argument's
    /// stage: 0, 10 or 90 (the wool still to collect, from the saved count
    /// and the inventory), 100; any other draws nothing more.
    fn draw_journal(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        quest::draw_journal(h, &self.definition, player, stage)?;
        let mut j = Journal { h, player, at: 11 };
        if stage == 0 {
            j.line("I can start this quest by speaking to !!Farmer Fred?? at his")?;
            j.line("!!farm?? just a little way !!North West of Lumbridge??")?;
        } else if stage == 10 || stage == 90 {
            j.crossed("<col=000000>I asked Farmer Fred, near Lumbridge, for a quest. Fred</col>")?;
            j.crossed("<col=000000>said he'd pay me for shearing his sheep for him!</col>")?;
            j.skip();
            let to_collect = SheepShearer::to_collect(j.h, player)?;
            if to_collect == 0 {
                j.line("I have enough !!balls of wool?? to give !!Fred?? and get my !!reward??")?;
                j.line("!!money!??")?;
            } else {
                j.line(&format!(
                    "I need to collect {to_collect} more !!balls of wool.??"
                ))?;
            }
        } else if stage == 100 {
            j.crossed(
                "<col=000000>I brought Farmer Fred 20 balls of wool, and he paid me for</col>",
            )?;
            j.crossed("<col=000000>it!</col>")?;
            j.skip();
            j.line("<col=FF0000>QUEST COMPLETE!</col>")?;
        }
        Ok(())
    }

    /// `finish(player)`: the base body, the shears' model at zoom 240, the
    /// three reward lines from line 10, 150 Crafting experience
    /// (`rewardXP`), 60 coins (`addItemOrDrop`) and the two saved
    /// attributes removed.
    fn finish(self: Arc<Self>, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        quest::finish(h, self.clone(), player)?;
        h.item_zoom(player, SHEARS, 240, 277, 5)?;
        for (ln, text) in (10..).zip(["1 Quest Point", "150 Crafting XP", "60 coins"]) {
            quest::draw_reward(h, player, text, ln)?;
        }
        h.reward_xp(player, CRAFTING, 150.0)?;
        h.api_add_item_or_drop(player, COINS, 60)?;
        h.api_remove_attribute(player, ATTR_DELIVERED)?;
        h.api_remove_attribute(player, ATTR_PENGUIN)?;
        Ok(())
    }
}
