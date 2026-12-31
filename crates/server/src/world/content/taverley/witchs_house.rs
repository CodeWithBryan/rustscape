//! `WitchsHouse` (content/region/asgarnia/taverley/quest/witchshouse/WitchsHouse.java): the boy's ball in Nora T.
//! Hagg's garden north of Taverley. The boy starts it (stage 10, `boy_dialogue_plugin`); the stage stays 10 until
//! he has his ball back and finishes it (100). The house's doors, the mouse, the fountain's key, the shed and the
//! shapeshifter are the live binding (world/live/witchs_house.rs).
//!
//! Replayed against the quests corpus (fixtures/quests), which compiles the unchanged class over the framework's
//! recording adapters. docs/witchs-house.md has the scope.
use crate::world::quests::{self, Definition, Host as QuestHost, Player, Quest, Result, quest};
use std::sync::Arc;

/// The class name.
pub const CLASS: &str = "content.region.asgarnia.taverley.quest.witchshouse.WitchsHouse";
/// `Quests.WITCHS_HOUSE`.
pub const WITCHS_HOUSE: &str = "WITCHS_HOUSE";
/// `Skills.HITPOINTS`.
pub const HITPOINTS: i32 = 3;
/// The ball (`new Item(2407)`).
pub const BALL: i32 = 2407;

/// The quest object: `Quest(Quests.WITCHS_HOUSE, 124, 123, 4, 226, 0, 1, 7)`; `newInstance` answers itself.
pub struct WitchsHouse {
    definition: Definition,
}

impl Default for WitchsHouse {
    fn default() -> Self {
        Self {
            definition: Definition {
                quest: quests::quest_ordinal(WITCHS_HOUSE).expect("a Quests constant"),
                index: 124,
                button: 123,
                points: 4,
                configs: vec![226, 0, 1, 7],
            },
        }
    }
}

impl Quest for WitchsHouse {
    fn class(&self) -> &str {
        CLASS
    }
    fn definition(&self) -> &Definition {
        &self.definition
    }

    /// `drawJournal(player, stage)`: the base body, then from line 12 by the argument: 0 the start; any other the
    /// two struck lines, 10 the garden line, 100 or more the struck ending and QUEST COMPLETE after a blank line.
    fn draw_journal(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        quest::draw_journal(h, &self.definition, player, stage)?;
        let mut ln: i32 = 12;
        let mut put = |h: &mut dyn QuestHost, text: &str, crossed: bool| -> Result<()> {
            let at = ln;
            ln = ln.wrapping_add(1);
            if crossed {
                quest::line_crossed(h, player, text, at, true)
            } else {
                quest::line(h, player, text, at)
            }
        };
        if stage == 0 {
            put(
                h,
                "I can start this quest by speaking to the !!little boy??",
                false,
            )?;
            put(
                h,
                "standing by the long garden just !!north of Taverly??.",
                false,
            )?;
            put(h, "I must be able to defeat a !!level 53 enemy??.", false)?;
            return Ok(());
        }
        put(
            h,
            "A small boy kicked his ball over the fence into the nearby",
            true,
        )?;
        put(h, "garden, and I have agreed to retrieve it for him.", true)?;
        if stage == 10 {
            put(
                h,
                "I should find a way into the !!garden?? where the !!ball?? is.",
                false,
            )?;
        }
        if stage >= 100 {
            put(
                h,
                "After puzzling through the strangely elaborate security",
                true,
            )?;
            put(
                h,
                "system, and defeating a very strange monster, I returned",
                true,
            )?;
            put(
                h,
                "the child's ball to him, and he thanked me for my help.",
                true,
            )?;
            drop(put);
            ln = ln.wrapping_add(1);
            quest::line(h, player, "<col=FF0000>QUEST COMPLETE!</col>", ln)?;
        }
        Ok(())
    }

    /// `finish(player)`: the base body, the two reward lines (children 10 and 11), 6325 Hitpoints experience, the
    /// chatbox closed and the ball's model.
    fn finish(self: Arc<Self>, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        quest::finish(h, self.clone(), player)?;
        h.send_string(player, "4 Quest Points", 277, 10)?;
        h.send_string(player, "6325 Hitpoints XP", 277, 11)?;
        h.add_experience(player, HITPOINTS, 6325.0)?;
        h.close_chatbox(player)?;
        h.item_zoom(player, BALL, 240, 277, 5)
    }
}
