//! `PlagueCity` (content/region/kandarin/ardougne/quest/plaguecity/PlagueCity.kt):
//! the quest that opens West Ardougne. Its journal and its reward screen.
//! The dialogues that drive it are Edmond's (the start, stages 2 and the
//! finish), Alrena's (the gas mask), Jethick's, the Rehnisons', the
//! mourners', the clerk's, Bravek's and the kidnapped Elena's
//! (`world::content::ardougne`); the digging, the sewer grill, the doors
//! and the scroll are PlagueCityListeners (`world::plague_city`).
//!
//! Replayed against the quests corpus (fixtures/quests), which compiles the
//! unchanged class over the framework's recording adapters, and run by the
//! dialogue corpora under the quest kit's overlay. docs/plague-city.md has
//! the scope.
use crate::world::quests::{self, Definition, Host as QuestHost, Player, Quest, Result, quest};
use std::sync::Arc;

/// The class name.
pub const CLASS: &str = "content.region.kandarin.ardougne.quest.plaguecity.PlagueCity";
/// `Quests.PLAGUE_CITY`.
pub const PLAGUE_CITY: &str = "PLAGUE_CITY";
/// `Skills.MINING`.
pub const MINING: i32 = 14;
/// `Items.GAS_MASK_1506`.
pub const GAS_MASK: i32 = 1506;
/// `Items.A_MAGIC_SCROLL_1505`: the Ardougne teleport scroll.
pub const MAGIC_SCROLL: i32 = 1505;
/// The saved attributes `finish` removes (`removeAttributes`, each key
/// without its `/save:` prefix).
pub const DIG_ATTRIBUTE: &str = "/save:elena:dig";
/// `PlagueCityListeners.BUCKET_USES_ATTRIBUTE`.
pub const BUCKET_ATTRIBUTE: &str = "/save:elena:bucket";

/// The quest object: `Quest(Quests.PLAGUE_CITY, 98, 97, 1, 165, 0, 1, 29)`;
/// `newInstance` answers itself.
pub struct PlagueCity {
    definition: Definition,
}

impl Default for PlagueCity {
    fn default() -> Self {
        Self {
            definition: Definition {
                quest: quests::quest_ordinal(PLAGUE_CITY).expect("a Quests constant"),
                index: 98,
                button: 97,
                points: 1,
                configs: vec![165, 0, 1, 29],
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
    /// `line(player, text, line++, crossed)`.
    fn line(&mut self, text: &str, crossed: bool) -> Result<()> {
        let at = self.at;
        self.at = self.at.wrapping_add(1);
        quest::line_crossed(self.h, self.player, text, at, crossed)
    }
}

impl Quest for PlagueCity {
    fn class(&self) -> &str {
        CLASS
    }
    fn definition(&self) -> &Definition {
        &self.definition
    }

    /// `drawJournal(player, stage)`: the base body, then each block whose
    /// band the `stage` argument reaches (the argument, not the stage read
    /// again); each line struck once the next step is done.
    fn draw_journal(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        quest::draw_journal(h, &self.definition, player, stage)?;
        let mut j = Journal { h, player, at: 11 };
        if stage == 0 {
            j.skip();
            j.line(
                "I can start this quest by speaking to !!Edmond?? who is in !!East??",
                false,
            )?;
            j.line("!!Ardougne??", false)?;
            j.skip();
            j.line("There aren't any requirements for this quest.", false)?;
        }
        if stage >= 1 {
            j.skip();
            j.line("I've spoken to Edmond, he's asked me to", stage >= 2)?;
            j.line("help find his daughter Elena.", stage >= 2)?;
            j.skip();
        }
        if stage >= 2 {
            j.skip();
            j.line("Alrena has given me a gas mask to protect me", stage >= 3)?;
            j.line("from the plague while in West Ardougne.", stage >= 3)?;
            j.skip();
        }
        if stage >= 3 {
            j.skip();
            j.line(
                "She's making a spare which will be in the wardrobe.",
                stage >= 4,
            )?;
            j.line(
                "I've spoken to Edmond about getting into West Ardougne.",
                stage >= 4,
            )?;
        }
        if stage >= 4 {
            j.skip();
            j.line(
                "I've softened the ground in Edmond's garden enough to dig.",
                stage >= 5,
            )?;
        }
        if stage >= 5 {
            j.skip();
            j.line("I've dug a tunnel into the sewers.", stage >= 6)?;
        }
        if stage >= 6 {
            j.skip();
            j.line(
                "I've managed to clear the way into West Ardougne.",
                stage >= 7,
            )?;
        }
        if stage >= 9 {
            j.skip();
            j.line(
                "I've spoken to Jethick, he thinks Elena was staying with the",
                stage >= 11,
            )?;
            j.line(
                "Rehnison Family, in a timber house to the north of the city.",
                stage >= 11,
            )?;
        }
        if stage >= 11 {
            j.skip();
            j.line("I've spoken to Milli about Elena,", stage >= 12)?;
            j.line(
                "she says Elena was taken into one of the Plague Houses.",
                stage >= 12,
            )?;
        }
        if stage >= 15 {
            j.skip();
            j.line(
                "Bravek might give me clearance if I make his Hangover Cure.",
                stage >= 16,
            )?;
        }
        if stage >= 16 {
            j.skip();
            j.line(
                "I've given Bravek the Hangover Cure and he has",
                stage >= 17,
            )?;
            j.line("given me a warrant to enter the plague House.", stage >= 17)?;
        }
        if stage >= 99 {
            j.skip();
            j.line("I've freed Elena from the Plague House.", stage == 100)?;
        }
        if stage == 100 {
            j.skip();
            j.line("I've spoken to Edmond and he thanked me", true)?;
            j.line("for rescuing his daughter Elena.", true)?;
            j.skip();
            // `line(player, "<col=FF0000>QUEST COMPLETE!</col>", line, false)`:
            // the counter is not bumped.
            quest::line_crossed(
                j.h,
                player,
                "<col=FF0000>QUEST COMPLETE!</col>",
                j.at,
                false,
            )?;
        }
        Ok(())
    }

    /// `finish(player)`: the base body, the gas mask's model at zoom 230,
    /// the three reward lines from line 10, 2,425 Mining experience
    /// (`rewardXP`), the scroll (`addItemOrDrop`: `inventory.add(item)`, or
    /// `GroundItemManager.create(item, player)`) and the two saved
    /// attributes removed.
    fn finish(self: Arc<Self>, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        quest::finish(h, self.clone(), player)?;
        h.item_zoom(player, GAS_MASK, 230, 277, 5)?;
        let rewards = [
            "1 Quest Point",
            "2,425 Mining XP",
            "An Ardougne Teleport Scroll",
        ];
        for (ln, text) in (10..).zip(rewards) {
            quest::draw_reward(h, player, text, ln)?;
        }
        h.reward_xp(player, MINING, 2425.0)?;
        if !h.inventory_add_item(player, MAGIC_SCROLL, 1)? {
            h.ground_create(player, MAGIC_SCROLL, 1)?;
        }
        for key in [DIG_ATTRIBUTE, BUCKET_ATTRIBUTE] {
            h.remove_attribute(player, &key.replace("/save:", ""))?;
        }
        Ok(())
    }
}
