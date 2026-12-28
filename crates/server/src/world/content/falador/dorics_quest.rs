//! `DoricsQuest` (content/region/asgarnia/falador/quest/doricsquest/DoricsQuest.kt):
//! Doric's clay and ores north of Falador. Doric starts it, hands over a
//! bronze pickaxe and takes the six clay, four copper ore and two iron ore
//! (`doric_dialogue`, which finishes it); completing it lets the player use
//! Doric's anvils (SmithingPlugin's check, `world::smithing`).
//!
//! Replayed against the quests corpus (fixtures/quests), which compiles the
//! unchanged class over the framework's recording adapters, and run by the
//! doric-dialogue corpus under the quest kit's overlay.
//! docs/dorics-quest.md has the scope.
use crate::world::quests::{self, Definition, Host as QuestHost, Player, Quest, Result, quest};
use std::sync::Arc;

/// The class name.
pub const CLASS: &str = "content.region.asgarnia.falador.quest.doricsquest.DoricsQuest";
/// `Quests.DORICS_QUEST`.
pub const DORICS_QUEST: &str = "DORICS_QUEST";
/// `Skills.MINING`.
pub const MINING: i32 = 14;
/// `Items.CLAY_434`.
pub const CLAY: i32 = 434;
/// `Items.COPPER_ORE_436`.
pub const COPPER_ORE: i32 = 436;
/// `Items.IRON_ORE_440`.
pub const IRON_ORE: i32 = 440;
/// `Items.STEEL_PICKAXE_1269`.
pub const STEEL_PICKAXE: i32 = 1269;
/// `Items.BRONZE_PICKAXE_1265`.
pub const BRONZE_PICKAXE: i32 = 1265;
/// `Items.COINS_995`.
pub const COINS: i32 = 995;

/// The quest object: `Quest(Quests.DORICS_QUEST, 17, 16, 1, 31, 0, 1, 100)`;
/// `newInstance` answers itself.
pub struct DoricsQuest {
    definition: Definition,
}

impl Default for DoricsQuest {
    fn default() -> Self {
        Self {
            definition: Definition {
                quest: quests::quest_ordinal(DORICS_QUEST).expect("a Quests constant"),
                index: 17,
                button: 16,
                points: 1,
                configs: vec![31, 0, 1, 100],
            },
        }
    }
}

/// The journal's line counter (`var line = 12`).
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
    fn line_if(&mut self, text: &str, crossed: bool) -> Result<()> {
        let at = self.at;
        self.skip();
        quest::line_crossed(self.h, self.player, text, at, crossed)
    }
    /// `line(player, text, line++)`.
    fn line(&mut self, text: &str) -> Result<()> {
        let at = self.at;
        self.skip();
        quest::line(self.h, self.player, text, at)
    }
    /// The material's line, crossed when `inInventory(player, id, amount)`.
    fn material(&mut self, text: &str, id: i32, amount: i32) -> Result<()> {
        let held = self.h.api_in_inventory(self.player, id, amount)?;
        self.line_if(text, held)
    }
}

impl Quest for DoricsQuest {
    fn class(&self) -> &str {
        CLASS
    }
    fn definition(&self) -> &Definition {
        &self.definition
    }

    /// `drawJournal(player, stage)`: the base body, then the argument's
    /// stage: 0; 1 to 99 (each material crossed when held); 100.
    fn draw_journal(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        quest::draw_journal(h, &self.definition, player, stage)?;
        let mut j = Journal { h, player, at: 12 };
        if stage == 0 {
            j.line("I can start this quest by speaking to !!Doric?? who is !!North of??")?;
            j.line("!!Falador??.")?;
            j.skip();
            j.line("There aren't any requirements but !!Level 15 Mining?? will help.")?;
            return Ok(());
        }
        if (1..=99).contains(&stage) {
            j.line_if(
                "I have spoken to Doric. He agreed to let me use his anvils",
                true,
            )?;
            j.line_if("if I bring him some materials.", true)?;
            j.skip();
            j.line("I need to collect the following materials and bring them all")?;
            j.line("to !!Doric??:")?;
            j.material("!!6 Clay.??", CLAY, 6)?;
            j.material("!!4 Copper Ore.??", COPPER_ORE, 4)?;
            j.material("!!2 Iron Ore.??", IRON_ORE, 2)?;
        }
        if stage == 100 {
            j.line_if("I have spoken to !!Doric??.", true)?;
            j.line_if(
                "I have collected some Clay, Copper Ore, and Iron Ore.",
                true,
            )?;
            j.line_if("Doric rewarded me for all my hard work.", true)?;
            j.line_if("I can now use Doric's Anvils whenever I want.", true)?;
            j.skip();
            j.line("%%QUEST COMPLETE!&&")?;
        }
        Ok(())
    }

    /// `finish(player)`: the base body, the steel pickaxe's model
    /// (ContentAPI `sendItemZoomOnInterface`, zoom 230), the four reward
    /// lines from line 10, 1300 Mining experience, 180 coins
    /// (`addItemOrDrop`) and `doric-angy-count` removed (not the
    /// dialogue's `pre-dq:doric-angy-count`).
    fn finish(self: Arc<Self>, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        quest::finish(h, self.clone(), player)?;
        h.item_zoom(player, STEEL_PICKAXE, 230, 277, 5)?;
        let lines = [
            "1 Quest Point",
            "1300 Mining XP",
            "180 Coins",
            "Use of Doric's Anvils",
        ];
        for (ln, text) in (10..).zip(lines) {
            quest::draw_reward(h, player, text, ln)?;
        }
        h.reward_xp(player, MINING, 1300.0)?;
        h.api_add_item_or_drop(player, COINS, 180)?;
        h.api_remove_attribute(player, "doric-angy-count")
    }
}
