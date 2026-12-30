//! `TreeGnomeVillage` (content/region/kandarin/quest/tree/TreeGnomeVillage.kt): King Bolren's village behind the
//! maze. The quest class only: the journal by the argument's stage (10 the stolen orb, 20 the logs, 25, 30 the
//! trackers with their `treegnome:tracker<n>` attributes, 31 the ballista's hole, 40 the warlord, 99 the orbs
//! returned, 100), the orbs held (`inInventory`), and the finish.
//!
//! Replayed against the quests corpus (fixtures/quests), which compiles the unchanged class over the framework's
//! recording adapters. The quest's dialogues and listeners are not ported yet (docs/quests.md).
use crate::world::quests::{
    self, Definition, Host as QuestHost, Player, Quest, Result, quest, repository,
};
use std::sync::Arc;

/// The class name.
pub const CLASS: &str = "content.region.kandarin.quest.tree.TreeGnomeVillage";
/// `Quests.TREE_GNOME_VILLAGE`.
pub const TREE_GNOME_VILLAGE: &str = "TREE_GNOME_VILLAGE";
/// `Items.GNOME_AMULET_589`, `ORB_OF_PROTECTION_587`, `ORBS_OF_PROTECTION_588`.
pub const GNOME_AMULET: i32 = 589;
pub const ORB_OF_PROTECTION: i32 = 587;
pub const ORBS_OF_PROTECTION: i32 = 588;
/// `Skills.ATTACK`.
pub const ATTACK: i32 = 0;
/// The reward component.
const REWARD: i32 = 277;

/// The quest object: `Quest(Quests.TREE_GNOME_VILLAGE, 125, 124, 2, 111, 0, 1, 9)`; `newInstance` answers itself.
pub struct TreeGnomeVillage {
    definition: Definition,
}

impl Default for TreeGnomeVillage {
    fn default() -> Self {
        Self {
            definition: Definition {
                quest: quests::quest_ordinal(TREE_GNOME_VILLAGE).expect("a Quests constant"),
                index: 125,
                button: 124,
                points: 2,
                configs: vec![111, 0, 1, 9],
            },
        }
    }
}

impl Quest for TreeGnomeVillage {
    fn class(&self) -> &str {
        CLASS
    }
    fn definition(&self) -> &Definition {
        &self.definition
    }

    /// `drawJournal(player, stage)`: the base body, then from line 12 by the argument's stage (`line++` alone skips a
    /// line).
    fn draw_journal(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        quest::draw_journal(h, &self.definition, player, stage)?;
        let ln = &mut 12i32;
        let next = |ln: &mut i32| {
            let at = *ln;
            *ln = ln.wrapping_add(1);
            at
        };
        let cross =
            |h: &mut dyn QuestHost, ln: &mut i32, text: &str, crossed: bool| -> Result<()> {
                let at = next(ln);
                quest::line_crossed(h, player, text, at, crossed)
            };
        let plain = |h: &mut dyn QuestHost, ln: &mut i32, text: &str| -> Result<()> {
            let at = next(ln);
            quest::line(h, player, text, at)
        };
        if stage == 0 {
            cross(
                h,
                ln,
                "You can start this quest by speaking to !!King Bolren?? in the",
                stage > 0,
            )?;
            cross(h, ln, "!!Tree Gnome Village??", stage > 0)?;
            next(ln);
        }
        if stage >= 10 {
            cross(
                h,
                ln,
                "King Bolren said that one of their orbs of",
                stage > 10,
            )?;
            cross(
                h,
                ln,
                "protection has been stolen by Khazard troops.",
                stage > 10,
            )?;
            cross(
                h,
                ln,
                "Commander Montai, North !!of the maze, can help you get?? it",
                stage > 10,
            )?;
            next(ln);
        }
        if stage >= 20 {
            cross(
                h,
                ln,
                "Commander Montai has asked you to gather !!6 normal logs??",
                stage > 20,
            )?;
            cross(h, ln, "to make more battlements.", stage > 20)?;
            next(ln);
        }
        if stage == 25 {
            plain(
                h,
                ln,
                "You should ask Commander Montai for further instruction.",
            )?;
            next(ln);
        }
        if stage >= 30 {
            cross(
                h,
                ln,
                "Commander Montai needs help locating his !!tracker gnomes?? to",
                stage > 30,
            )?;
            cross(
                h,
                ln,
                "gather the coordinates to strike the Khazard stronghold",
                stage > 30,
            )?;
            cross(h, ln, "You must speak with:", stage > 30)?;
            for (n, key) in [
                (1, "treegnome:tracker1"),
                (2, "treegnome:tracker2"),
                (3, "treegnome:tracker3"),
            ] {
                let at = next(ln);
                let found = h.attribute_bool(player, key, false)?;
                quest::line_crossed(h, player, &format!("Tracker Gnome {n}"), at, found)?;
            }
            next(ln);
        }
        if stage >= 31 {
            cross(
                h,
                ln,
                "The ballista opened a hole in the !!Khazard stronghold??.",
                stage > 31,
            )?;
            cross(
                h,
                ln,
                "Commander Montai says the !!Orb of Protection?? should be in there",
                stage > 31,
            )?;
            next(ln);
        }
        if h.api_in_inventory(player, ORB_OF_PROTECTION, 1)? {
            plain(
                h,
                ln,
                "You've retrieved the orb! You should return it to !!King Bolren??",
            )?;
        }
        if stage >= 40 {
            cross(
                h,
                ln,
                "Khazard troops took the other !!Orbs of Protection?? ",
                stage > 40,
            )?;
            cross(
                h,
                ln,
                "They were headed north of the stronghold.",
                stage > 40,
            )?;
            cross(h, ln, "A warlord carries the orbs.", stage > 40)?;
            next(ln);
        }
        if h.api_in_inventory(player, ORBS_OF_PROTECTION, 1)? {
            plain(h, ln, "You've retrieved the orbs!")?;
            plain(h, ln, "You should return them it to !!King Bolren??")?;
        }
        if stage >= 99 {
            cross(h, ln, "You have returned the orbs!", stage > 99)?;
            cross(h, ln, "Speak with King Bolren for a reward!", stage > 99)?;
            next(ln);
        }
        if stage == 100 {
            quest::line_crossed(h, player, "%%QUEST COMPLETE!&&", *ln, stage > 99)?;
        }
        Ok(())
    }

    /// `finish(player)`: the base body, the amulet's model (zoom 230), three reward lines from 10, 11,450 Attack
    /// experience (`skills.addExperience`), the amulet (`addItemOrDrop`), then the tab synchronised.
    fn finish(self: Arc<Self>, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        quest::finish(h, self.clone(), player)?;
        h.item_zoom(player, GNOME_AMULET, 230, REWARD, 5)?;
        quest::draw_reward(h, player, "2 Quest Points", 10)?;
        quest::draw_reward(h, player, "11,450 Attack XP", 11)?;
        quest::draw_reward(h, player, "Gnome Amulet of Protection", 12)?;
        h.add_experience(player, ATTACK, 11450.0)?;
        h.api_add_item_or_drop(player, GNOME_AMULET, 1)?;
        repository::syncronize_tab(h, player)
    }
}
