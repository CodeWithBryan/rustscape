//! `ErnestTheChicken` (content/region/misthalin/draynor/quest/ernest/ErnestTheChicken.java):
//! Veronica outside Draynor Manor has lost her fiancé Ernest inside it;
//! Professor Oddenstein turned him into a chicken and needs an oil can, a
//! pressure gauge and a rubber tube to turn him back.
//!
//! Replayed against the quests corpus (fixtures/quests), which compiles the
//! unchanged class over the framework's recording adapters (its nested
//! ErnestNPC and ErnestChickenNPC over a compile-only AbstractNPC).
//! docs/quests.md has the scope (the rest of the quest is not ported).
use crate::world::quests::{
    self, Definition, Host as QuestHost, Player, Quest, Result,
    quest::{self, BLUE, RED},
};
use std::sync::Arc;

/// The class name.
pub const CLASS: &str = "content.region.misthalin.draynor.quest.ernest.ErnestTheChicken";
/// `Quests.ERNEST_THE_CHICKEN`.
pub const ERNEST_THE_CHICKEN: &str = "ERNEST_THE_CHICKEN";
/// The AbstractNPCs `newInstance` defines (`definePlugins`, in order).
pub const ERNEST_NPC: &str =
    "content.region.misthalin.draynor.quest.ernest.ErnestTheChicken$ErnestNPC";
pub const ERNEST_CHICKEN_NPC: &str =
    "content.region.misthalin.draynor.quest.ernest.ErnestTheChicken$ErnestChickenNPC";
/// `OIL_CAN`, `PRESSURE_GAUGE`, `RUBBER_TUBE` and `COINS` (300).
pub const OIL_CAN: i32 = 277;
pub const PRESSURE_GAUGE: i32 = 271;
pub const RUBBER_TUBE: i32 = 276;
pub const COINS: i32 = 995;
pub const COINS_AMOUNT: i32 = 300;
/// `KILLERWATT_VARBIT`.
pub const KILLERWATT_VARBIT: i32 = 1766;

/// The quest object: `Quest(Quests.ERNEST_THE_CHICKEN, 19, 18, 4, 32, 0, 1,
/// 3)`; `newInstance` defines its two NPC classes and answers itself.
pub struct ErnestTheChicken {
    definition: Definition,
}

impl Default for ErnestTheChicken {
    fn default() -> Self {
        Self {
            definition: Definition {
                quest: quests::quest_ordinal(ERNEST_THE_CHICKEN).expect("a Quests constant"),
                index: 19,
                button: 18,
                points: 4,
                configs: vec![32, 0, 1, 3],
            },
        }
    }
}

impl Quest for ErnestTheChicken {
    fn class(&self) -> &str {
        CLASS
    }
    fn definition(&self) -> &Definition {
        &self.definition
    }

    /// `newInstance`: `ClassScanner.definePlugins(new ErnestNPC(), new
    /// ErnestChickenNPC())`.
    fn new_instance(&self, h: &mut dyn QuestHost) -> Result<()> {
        h.define_plugin(ERNEST_NPC)?;
        h.define_plugin(ERNEST_CHICKEN_NPC)
    }

    /// `drawJournal(player, stage)`: the base body; stage 0 is read from the
    /// repository (`getStage(player)`), the others from the argument; the
    /// stage-0 lines are PacketDispatch strings, the rest Quest's `line`.
    fn draw_journal(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        quest::draw_journal(h, &self.definition, player, stage)?;
        if quest::get_stage(h, &self.definition, player)? == 0 {
            let s = |h: &mut dyn QuestHost, text: &str, child: i32| {
                h.send_string(player, text, 275, child)
            };
            s(
                h,
                &format!("{BLUE}I can start this quest by speaking to {RED}Veronica {BLUE}who is"),
                4 + 7,
            )?;
            s(h, &format!("{BLUE}outside {RED}Draynor Manor"), 5 + 7)?;
            s(
                h,
                &format!("{BLUE}There aren't any requirements for this quest."),
                7 + 7,
            )?;
        } else if stage == 10 {
            quest::line(h, player, "<str>I have spoken to Veronica", 4 + 7)?;
            quest::line(
                h,
                player,
                &format!("{BLUE}I need to find {RED}Ernest"),
                6 + 7,
            )?;
            quest::line(
                h,
                player,
                &format!("{BLUE}He went into {RED}Draynor Manor {BLUE}and hasn't returned"),
                7 + 7,
            )?;
        } else if stage == 20 {
            quest::line(h, player, "<str>I have spoken to Veronica", 4 + 7)?;
            quest::line(
                h,
                player,
                "<str>I've spoken to Dr Oddenstein, and discovered Ernest is a",
                6 + 7,
            )?;
            quest::line(h, player, "<str>chicken", 7 + 7)?;
            quest::line(
                h,
                player,
                &format!("{BLUE}I need to bring {RED}Dr Oddenstein {BLUE}parts for his machine"),
                9 + 7,
            )?;
            for (id, name, child) in [
                (OIL_CAN, "1 Oil Can", 10),
                (PRESSURE_GAUGE, "1 Pressure Gauge", 11),
                (RUBBER_TUBE, "1 Rubber Tube", 12),
            ] {
                // getInventory().containsItem(ITEM): contains(id, 1).
                let text = if h.inventory_contains(player, id, 1)? {
                    format!("<str>{name}")
                } else {
                    format!("{RED}{name}")
                };
                quest::line(h, player, &text, child)?;
            }
        } else if stage == 100 {
            for (text, child) in [
                ("<str>I have spoken to Veronica", 4 + 7),
                ("<str>I have collected all the parts for the machine", 6 + 7),
                (
                    "<str>Dr Oddenstein thanked me for helping fix his machine",
                    8 + 7,
                ),
                (
                    "<str>We turned Ernest back to normal and he rewarded me",
                    9 + 7,
                ),
                ("<col=FF0000>QUEST COMPLETE!</col>", 10 + 7),
            ] {
                quest::line(h, player, text, child)?;
            }
        }
        Ok(())
    }

    /// `finish(player)`: unlocked, the message, the base body, the reward
    /// lines, both game attributes removed, the chicken's model, the 300
    /// coins added (or dropped where the player stands) and the Killerwatt
    /// varbit set (saved).
    fn finish(self: Arc<Self>, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        h.unlock(player)?;
        h.packet_message(player, "Ernest hands you 300 coins.")?;
        quest::finish(h, self.clone(), player)?;
        h.send_string(player, "4 Quest Points", 277, 8 + 2)?;
        h.send_string(player, "300 coins", 277, 9 + 2)?;
        h.send_string(
            player,
            "You have completed the Ernest The Chicken Quest!",
            277,
            2 + 2,
        )?;
        h.game_remove_attribute(player, "piranhas-killed")?;
        h.game_remove_attribute(player, "pressure-gauge")?;
        h.item_zoom(player, 314, 230, 277, 3 + 2)?;
        if !h.inventory_add_constant(player, COINS, COINS_AMOUNT)? {
            h.ground_create_here(player, COINS, COINS_AMOUNT, true)?;
        }
        h.varbit(player, KILLERWATT_VARBIT, 1, true)
    }

    /// `updateVarps(player)`: the Killerwatt varbit by completion (saved).
    fn update_varps(&self, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        let done = quest::is_completed(h, &self.definition, player)?;
        h.varbit(player, KILLERWATT_VARBIT, i32::from(done), true)
    }
}
