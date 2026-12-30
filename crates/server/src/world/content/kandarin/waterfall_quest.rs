//! `WaterfallQuest` (content/region/kandarin/quest/waterfall/WaterfallQuest.kt): Almera's son Hudon by the
//! Baxtorian Falls. Almera starts it (stage 10), Hudon on the island moves it to 20, the Book on Baxtorian from
//! the tourist centre's bookcase to 30 (BaxtorianBook), and Glarial's urn poured into the Chalice of Eternity
//! finishes it (100). Its journal reads the repository's stage (not the argument), the pebble and amulet held and
//! whether the player stands in either of Baxtorian's chambers; `setStage` runs `updateVarps`, which writes varp
//! 65 as the stage divided by ten.
//!
//! Replayed against the quests corpus (fixtures/quests), which compiles the unchanged class over the framework's
//! recording adapters. docs/waterfall-quest.md has the scope.
use crate::world::quests::{
    self, Definition, Host as QuestHost, Player, Quest, Result, api, quest,
};
use std::sync::Arc;

/// The class name.
pub const CLASS: &str = "content.region.kandarin.quest.waterfall.WaterfallQuest";
/// `Quests.WATERFALL_QUEST`.
pub const WATERFALL_QUEST: &str = "WATERFALL_QUEST";
/// `questVarp`.
pub const QUEST_VARP: i32 = 65;

/// `Items` the quest reads or gives.
pub const BOOK_ON_BAXTORIAN: i32 = 292;
pub const A_KEY: i32 = 293;
pub const GLARIALS_PEBBLE: i32 = 294;
pub const GLARIALS_AMULET: i32 = 295;
pub const GLARIALS_URN: i32 = 296;
pub const GLARIALS_URN_EMPTY: i32 = 297;
pub const A_KEY_CAVE: i32 = 298;
pub const MITHRIL_SEEDS: i32 = 299;
pub const DIAMOND: i32 = 1601;
pub const GOLD_BAR: i32 = 2357;
/// `Skills` slots.
pub const ATTACK: i32 = 0;
pub const STRENGTH: i32 = 2;
/// The reward component.
const REWARD: i32 = 277;

/// The quest object: `Quest(Quests.WATERFALL_QUEST, 65, 64, 1, 65, 0, 1, 10)`; `newInstance` answers itself.
pub struct WaterfallQuest {
    definition: Definition,
}

impl Default for WaterfallQuest {
    fn default() -> Self {
        Self {
            definition: Definition {
                quest: quests::quest_ordinal(WATERFALL_QUEST).expect("a Quests constant"),
                index: 65,
                button: 64,
                points: 1,
                configs: vec![QUEST_VARP, 0, 1, 10],
            },
        }
    }
}

/// The journal's line counter (`var ln = 11`).
struct Journal<'a> {
    h: &'a mut dyn QuestHost,
    player: Player,
    at: i32,
}

impl Journal<'_> {
    /// `ln++` on its own.
    fn skip(&mut self) {
        self.at = self.at.wrapping_add(1);
    }
    /// `line(player, text, ln++)`.
    fn plain(&mut self, text: &str) -> Result<()> {
        let at = self.at;
        self.skip();
        quest::line(self.h, self.player, text, at)
    }
    /// `line(player, text, ln++, crossed)`.
    fn crossed(&mut self, text: &str, crossed: bool) -> Result<()> {
        let at = self.at;
        self.skip();
        quest::line_crossed(self.h, self.player, text, at, crossed)
    }
}

/// `inChamber`: each `player.location` read as the source reads it (one `getLocation()` per `.x` or `.y`, the
/// `&&` and `||` short-circuiting).
fn in_chamber(h: &mut dyn QuestHost, player: Player) -> Result<bool> {
    if (2561..=2570).contains(&h.location(player)?[0])
        && (9902..=9917).contains(&h.location(player)?[1])
    {
        return Ok(true);
    }
    Ok((2599..=2608).contains(&h.location(player)?[0])
        && (9901..=9916).contains(&h.location(player)?[1]))
}

impl Quest for WaterfallQuest {
    fn class(&self) -> &str {
        CLASS
    }
    fn definition(&self) -> &Definition {
        &self.definition
    }

    /// `drawJournal(player, stage)`: the base body, then the repository's stage (`getStage(player)`, shadowing
    /// the argument), whether started (ContentAPI `getQuestStage > 0`), the pebble held, the amulet held or worn,
    /// the chamber; the lines from 11.
    fn draw_journal(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        quest::draw_journal(h, &self.definition, player, stage)?;
        let stage = quest::get_stage(h, &self.definition, player)?;
        let started = api::get_quest_stage(h, player, self.definition.quest)? > 0;
        let has_pebble = h.api_in_inventory(player, GLARIALS_PEBBLE, 1)?;
        let has_amulet = h.api_in_inventory(player, GLARIALS_AMULET, 1)?
            || h.api_in_equipment(player, GLARIALS_AMULET, 1)?;
        let in_chamber = in_chamber(h, player)?;
        let mut j = Journal { h, player, at: 11 };
        if !started {
            j.plain("I can start this quest by speaking to !!Almera?? in her house")?;
            j.plain("next to the !!Baxtorian Falls.")?;
            j.plain("")?;
            j.plain("I need to be able to fight !!Level 84 Giants.")?;
            let at = j.at.wrapping_add(6);
            return quest::limit_scrolling(j.h, player, at, true);
        }
        if stage >= 10 {
            let done = stage >= 20;
            j.crossed(
                "I spoke to !!Almera?? in a house close to the Baxtorian",
                done,
            )?;
            j.crossed(
                "waterfall. Her son was missing so I offered to help find",
                done,
            )?;
            j.crossed(
                "him. The boy, !!Hudon's?? looking for treasure in the waterfall.",
                done,
            )?;
            j.skip();
        }
        if stage >= 20 {
            let done = stage >= 30;
            j.crossed(
                "I found Hudon a short raft ride down the river. He is",
                done,
            )?;
            j.crossed("convinced there is treasure here somewhere. Maybe I", done)?;
            j.crossed("need to do a little research.", done)?;
            j.skip();
        }
        let complete = stage == 100;
        if stage >= 30 {
            j.crossed(
                "I found a book in the tourist office about Baxtorian. The",
                true,
            )?;
            j.crossed(
                "book tells of a sad love story about 2 elf lovers. It ends",
                true,
            )?;
            j.crossed(
                "with Baxtorian withdrawing to his home under the waterfall",
                true,
            )?;
            j.crossed(
                "after his wife dies. It is told that only Glarial could enter",
                true,
            )?;
            j.crossed("their home.", true)?;
            j.skip();
            let tomb = complete || has_amulet || in_chamber;
            let pebble = complete || has_pebble || has_amulet || in_chamber;
            j.crossed(
                "The book also mentions !!Glarial's tomb?? and a pebble, it",
                tomb,
            )?;
            j.crossed("appears that the pebble is used to enter the tomb.", tomb)?;
            j.crossed(
                "From what I understand Glarial's pebble was hidden in a",
                pebble,
            )?;
            j.crossed(
                "cave under the Tree Gnome Village by Golrie's ancestors.",
                pebble,
            )?;
            j.skip();
        }
        if stage >= 30 && (complete || has_amulet || in_chamber) {
            j.crossed(
                "Inside the tomb I found Glarial's amulet and ashes.",
                complete || in_chamber,
            )?;
            j.skip();
        }
        if stage >= 30 && (complete || in_chamber) {
            j.crossed(
                "I finally got access to the derelict home of Baxtorian. The",
                true,
            )?;
            j.crossed("door must have been keyed to Glarial's amulet.", true)?;
            j.plain("")?;
            j.crossed(
                "I have found a room containing the !!Chalice of Eternity.?? The",
                complete,
            )?;
            j.crossed(
                "chalice is suspended in midair just out of reach.",
                complete,
            )?;
            j.skip();
        }
        if complete {
            j.crossed(
                "Using Glarial's ashes as a counterweight, I was able to",
                true,
            )?;
            j.crossed(
                "remove the treasure that had been left in the chalice.",
                true,
            )?;
            j.skip();
            j.plain("!!QUEST COMPLETE!")?;
        }
        let at = j.at;
        quest::limit_scrolling(j.h, player, at, false)
    }

    /// `finish(player)`: the base body, the title (ContentAPI `setInterfaceText`), the diamond's model (ContentAPI
    /// `sendItemZoomOnInterface`, zoom 230), six reward lines from 10, 13,750 Strength and Attack experience
    /// (`rewardXP`), then two diamonds, two gold bars and 40 mithril seeds (`addItemOrDrop`).
    fn finish(self: Arc<Self>, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        quest::finish(h, self.clone(), player)?;
        h.interface_text(player, "You have completed the Waterfall Quest!", REWARD, 4)?;
        h.item_zoom(player, DIAMOND, 230, REWARD, 5)?;
        for (ln, text) in (10..).zip([
            "1 Quest Point",
            "13,750 Strength XP",
            "13,750 Attack XP",
            "2 diamonds",
            "2 gold bars",
            "40 Mithril seeds",
        ]) {
            quest::draw_reward(h, player, text, ln)?;
        }
        h.reward_xp(player, STRENGTH, 13750.0)?;
        h.reward_xp(player, ATTACK, 13750.0)?;
        h.api_add_item_or_drop(player, DIAMOND, 2)?;
        h.api_add_item_or_drop(player, GOLD_BAR, 2)?;
        h.api_add_item_or_drop(player, MITHRIL_SEEDS, 40)
    }

    /// `setStage(player, stage)`: the base body, then `updateVarps`.
    fn set_stage(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        quest::set_stage(h, &self.definition, player, stage)?;
        self.update_varps(h, player)
    }

    /// `updateVarps(player)`: varp 65 saved at the stage divided by ten (ContentAPI `getQuestStage`).
    fn update_varps(&self, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        let stage = api::get_quest_stage(h, player, self.definition.quest)?;
        h.varp(player, QUEST_VARP, stage / 10, true)
    }
}
