//! `WitchsPotion` (content/region/asgarnia/rimmington/quest/witchpotion/WitchsPotion.kt):
//! Hetty's potion in Rimmington. Hetty starts it and takes the four
//! ingredients (`hetty_dialogue`, stages 20 and 40); drinking from her
//! cauldron finishes it (`witchs_potion_listener`). The rat's tail is
//! RatNPC's drop while the quest is started (`world::npc_classes`).
//!
//! Replayed against the quests corpus (fixtures/quests), which compiles the
//! unchanged class over the framework's recording adapters, and run by the
//! hetty-dialogue corpus under the quest kit's overlay.
//! docs/witchs-potion.md has the scope.
use crate::world::quests::{self, Definition, Host as QuestHost, Player, Quest, Result, quest};
use std::sync::Arc;

/// The class name.
pub const CLASS: &str = "content.region.asgarnia.rimmington.quest.witchpotion.WitchsPotion";
/// `Quests.WITCHS_POTION`.
pub const WITCHS_POTION: &str = "WITCHS_POTION";
/// `Skills.MAGIC`.
pub const MAGIC: i32 = 6;
/// `Items.ONION_1957`.
pub const ONION: i32 = 1957;
/// `Items.RATS_TAIL_300`.
pub const RATS_TAIL: i32 = 300;
/// `Items.BURNT_MEAT_2146`.
pub const BURNT_MEAT: i32 = 2146;
/// `Items.EYE_OF_NEWT_221`.
pub const EYE_OF_NEWT: i32 = 221;

/// The quest object: `Quest(Quests.WITCHS_POTION, 31, 30, 1, 67, 0, 1, 3)`;
/// `newInstance` answers itself.
pub struct WitchsPotion {
    definition: Definition,
}

impl Default for WitchsPotion {
    fn default() -> Self {
        Self {
            definition: Definition {
                quest: quests::quest_ordinal(WITCHS_POTION).expect("a Quests constant"),
                index: 31,
                button: 30,
                points: 1,
                configs: vec![67, 0, 1, 3],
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
    fn skip(&mut self) {
        self.at = self.at.wrapping_add(1);
    }
    /// `line(player, text, line++)`.
    fn line(&mut self, text: &str) -> Result<()> {
        let at = self.at;
        self.skip();
        quest::line(self.h, self.player, text, at)
    }
    /// `line(player, text, line++, true)`.
    fn crossed(&mut self, text: &str) -> Result<()> {
        let at = self.at;
        self.skip();
        quest::line_crossed(self.h, self.player, text, at, true)
    }
    /// The ingredient's line: crossed when `inInventory(player, id, 1)`.
    fn ingredient(&mut self, id: i32, held: &str, needed: &str) -> Result<()> {
        if self.h.api_in_inventory(self.player, id, 1)? {
            self.crossed(held)
        } else {
            self.line(needed)
        }
    }
}

impl Quest for WitchsPotion {
    fn class(&self) -> &str {
        CLASS
    }
    fn definition(&self) -> &Definition {
        &self.definition
    }

    /// `drawJournal(player, stage)`: the base body, then the argument's
    /// stage: 0; 1 to 39 (each ingredient held or needed); 40 to 99; 100;
    /// any other draws nothing more.
    fn draw_journal(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        quest::draw_journal(h, &self.definition, player, stage)?;
        let mut j = Journal { h, player, at: 11 };
        if stage == 0 {
            j.line("I can start this quest by speaking to !!Hetty?? who in her house in")?;
            j.line("!!Rimmington??, West of !!Port Sarim??.")?;
        } else if (1..=39).contains(&stage) {
            j.crossed("I spoke to !!Hetty?? in her house at Rimmington. Hetty told me")?;
            j.crossed("she could increase my magic power if I can bring her")?;
            j.crossed("certain ingredients for a potion.")?;
            j.skip();
            j.line("Hetty needs me to bring her the following:")?;
            j.ingredient(ONION, "I have an onion with me", "!!An onion??")?;
            j.ingredient(RATS_TAIL, "I have a rat's tail with me", "!!A rat's tail??")?;
            j.ingredient(
                BURNT_MEAT,
                "I have a piece of burnt meat with me",
                "!!A piece of burnt meat??",
            )?;
            j.ingredient(
                EYE_OF_NEWT,
                "I have an eye of newt with me",
                "!!An eye of newt??",
            )?;
        } else if (40..=99).contains(&stage) {
            j.crossed("I spoke to !!Hetty?? in her house at Rimmington. Hetty told me.")?;
            j.crossed("she could increase my magic power if I can bring her")?;
            j.crossed("certain ingredients for a potion.")?;
            j.crossed("I brought her an onion, a rat's tail, a piece of burnt meat")?;
            j.crossed("and an eye of newt which she used to make a potion.")?;
            j.line("I should drink from the !!cauldron?? and improve my magic!")?;
        } else if stage == 100 {
            j.crossed("I have spoken to !!Hetty??.")?;
            j.crossed("I spoke to !!Hetty?? in her house at Rimmington. Hetty told me.")?;
            j.crossed("she could increase my magic power if I can bring her")?;
            j.crossed("certain ingredients for a potion.")?;
            j.crossed("I brought her an onion, a rat's tail, a piece of burnt meat")?;
            j.crossed("and an eye of newt which she used to make a potion.")?;
            j.crossed("I drank from the cauldron and my magic power increased!")?;
            j.skip();
            j.line("%%QUEST COMPLETE!&&")?;
        }
        Ok(())
    }

    /// `finish(player)`: the base body, the eye of newt's model
    /// (ContentAPI `sendItemZoomOnInterface`, zoom 230), the two reward
    /// lines from line 10 and 325 Magic experience (`rewardXP`).
    fn finish(self: Arc<Self>, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        quest::finish(h, self.clone(), player)?;
        h.item_zoom(player, EYE_OF_NEWT, 230, 277, 5)?;
        for (ln, text) in (10..).zip(["1 Quest Point", "325 Magic XP"]) {
            quest::draw_reward(h, player, text, ln)?;
        }
        h.reward_xp(player, MAGIC, 325.0)
    }
}
