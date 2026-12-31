//! `ImpCatcher` (content/region/misthalin/wiztower/quest/ImpCatcher.java):
//! Wizard Mizgog's four beads, stolen by Grayzag's imps. Mizgog starts it
//! and finishes it (`wizard_mizgog_dialogue`); the beads are the imps'
//! drops.
//!
//! Replayed against the quests corpus (fixtures/quests), which compiles the
//! unchanged class over the framework's recording adapters, and run by the
//! wizard-mizgog-dialogue corpus under the quest kit's overlay.
//! docs/imp-catcher.md has the scope.
use crate::world::quests::{
    self, Definition, Host as QuestHost, Player, Quest, Result,
    quest::{self, BLUE, RED},
};
use std::sync::Arc;

/// The class name.
pub const CLASS: &str = "content.region.misthalin.wiztower.quest.ImpCatcher";
/// `Quests.IMP_CATCHER`.
pub const IMP_CATCHER: &str = "IMP_CATCHER";
/// `Skills.MAGIC`.
pub const MAGIC: i32 = 6;
/// The class's Item constants: the four beads and the amulet of accuracy.
pub const BLACK_BEAD: i32 = 1474;
pub const RED_BEAD: i32 = 1470;
pub const WHITE_BEAD: i32 = 1476;
pub const YELLOW_BEAD: i32 = 1472;
pub const AMULET: i32 = 1478;
/// Mizgog's table on the Wizards' Tower's top floor and the id `finish`
/// puts there for 80 ticks when it holds another.
pub const TABLE: [i32; 3] = [3102, 3163, 2];
pub const TABLE_ID: i32 = 16170;
pub const TABLE_TICKS: i32 = 80;

/// The quest object: `Quest(Quests.IMP_CATCHER, 21, 20, 1, 160, 0, 1, 2)`;
/// `newInstance` answers itself.
pub struct ImpCatcher {
    definition: Definition,
}

impl Default for ImpCatcher {
    fn default() -> Self {
        Self {
            definition: Definition {
                quest: quests::quest_ordinal(IMP_CATCHER).expect("a Quests constant"),
                index: 21,
                button: 20,
                points: 1,
                configs: vec![160, 0, 1, 2],
            },
        }
    }
}

/// `Container.containItems(ids...)`: `contains(id, 1)` of each in turn,
/// false at the first missing.
pub fn contain_items(h: &mut dyn QuestHost, player: Player, ids: &[i32]) -> Result<bool> {
    for &id in ids {
        if !h.inventory_contains(player, id, 1)? {
            return Ok(false);
        }
    }
    Ok(true)
}

impl Quest for ImpCatcher {
    fn class(&self) -> &str {
        CLASS
    }
    fn definition(&self) -> &Definition {
        &self.definition
    }

    /// `drawJournal(player, stage)`: the base body with the argument, then
    /// the lines of `getStage(player)`: 0 (three PacketDispatch strings), 10
    /// (the beads: all four held, or each crossed out when held) and any
    /// other stage the completed lines. Lines are `n + 7`.
    fn draw_journal(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        quest::draw_journal(h, &self.definition, player, stage)?;
        let line = |h: &mut dyn QuestHost, text: &str, n: i32| quest::line(h, player, text, n + 7);
        let current = quest::get_stage(h, &self.definition, player)?;
        if current == 0 {
            let s = format!(
                "{BLUE}I can start this quest by speaking to {RED}Wizard Mizgog {BLUE}who is"
            );
            h.send_string(player, &s, 275, 4 + 7)?;
            h.send_string(
                player,
                &format!("{BLUE}in the {RED}Wizard's Tower"),
                275,
                5 + 7,
            )?;
            let s = format!("{BLUE}There are no requirements for this quest.");
            h.send_string(player, &s, 275, 7 + 7)?;
        } else if quest::get_stage(h, &self.definition, player)? == 10 {
            line(h, "<str>I have spoken to Wizard Mizgog.", 4)?;
            line(
                h,
                &format!("{BLUE}I need to collect some items by killing {RED} Imps."),
                6,
            )?;
            if contain_items(h, player, &[BLACK_BEAD, RED_BEAD, YELLOW_BEAD, WHITE_BEAD])? {
                line(
                    h,
                    &format!("{BLUE}I have collected all the missing beads and need to return"),
                    6,
                )?;
                return line(h, &format!("{BLUE}them to {RED}Wizard Mizgog."), 7);
            }
            for (id, name, n) in [
                (BLACK_BEAD, "Black", 7),
                (RED_BEAD, "Red", 8),
                (WHITE_BEAD, "White", 9),
                (YELLOW_BEAD, "Yellow", 10),
            ] {
                if h.inventory_contains(player, id, 1)? {
                    line(h, &format!("<str>1 {name} Bead"), n)?;
                } else {
                    line(h, &format!("{RED}1 {name} Bead"), n)?;
                }
            }
        } else {
            line(h, "<str>I have spoken to Wizard Mizgog.", 4)?;
            line(h, "<str>I have collected all the beads.", 6)?;
            line(
                h,
                "<str>Wizard Mizgog thanked me for finding his beads and gave",
                8,
            )?;
            line(h, "<str>me and Amulet of Accuracy.", 9)?;
            line(h, "<col=FF0000>QUEST COMPLETE!", 10)?;
        }
        Ok(())
    }

    /// `finish(player)`: the base body, unlocked, the message, the reward
    /// lines and the amulet's model (PacketDispatch), 875 Magic experience,
    /// Mizgog's table (`RegionManager.getObject`; anything but 16170 is
    /// replaced by 16170 for 80 ticks; no scenery there fails), then the
    /// amulet added or dropped where the player stands.
    fn finish(self: Arc<Self>, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        quest::finish(h, self.clone(), player)?;
        h.unlock(player)?;
        h.packet_message(player, "The Wizard hands you an amulet.")?;
        h.send_string(player, "1 Quest Point", 277, 8 + 2)?;
        h.send_string(player, "875 Magic XP", 277, 9 + 2)?;
        h.send_string(player, "Amulet of Accuracy", 277, 10 + 2)?;
        h.send_string(
            player,
            "You have completed the Imp Catcher Quest!",
            277,
            2 + 2,
        )?;
        h.item_zoom(player, AMULET, 230, 277, 3 + 2)?;
        h.add_experience(player, MAGIC, 875.0)?;
        let table = h.scenery_at(TABLE)?.ok_or(quests::Error::Null)?;
        if table != TABLE_ID {
            h.scenery_replace(TABLE, table, TABLE_ID, TABLE_TICKS)?;
        }
        if !h.inventory_add_constant(player, AMULET, 1)? {
            h.ground_create_here(player, AMULET, 1, true)?;
        }
        Ok(())
    }
}
