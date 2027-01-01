//! `FamilyCrest` (content/region/misthalin/varrock/quest/familycrest/FamilyCrest.kt): Dimintheis sends the player
//! after the three pieces of the Fitzharmon crest his sons took: Caleb's for five cooked fish, Avan's for a perfect
//! gold ruby ring and necklace (Boot the dwarf points at the Witchaven dungeon's gold), Johnathon's taken back from
//! the demon Chronozon once an antipoison has cured him. Its journal (the four skills it needs before it starts,
//! then each son), its requirements (40 Crafting, Smithing and Mining, 59 Magic) and its reward (the family
//! gauntlets, remembered by the `family-crest:gauntlets` attribute).
//!
//! Replayed against the quests corpus (fixtures/quests), which compiles the unchanged class over the framework's
//! recording adapters, and run by the dialogue corpora under the quest kit's overlay. docs/family-crest.md has the
//! scope.
use crate::world::quests::{
    self, Definition, Host as QuestHost, Level, Player, Quest, Result, quest,
};
use std::sync::Arc;

/// The class name.
pub const CLASS: &str = "content.region.misthalin.varrock.quest.familycrest.FamilyCrest";
/// `Quests.FAMILY_CREST`.
pub const FAMILY_CREST: &str = "FAMILY_CREST";
/// `Items.COOKING_GAUNTLETS_775` (the reward's model), `Items.FAMILY_GAUNTLETS_778` (the reward).
pub const COOKING_GAUNTLETS: i32 = 775;
pub const FAMILY_GAUNTLETS: i32 = 778;
/// The attribute naming the gauntlets held (what Dimintheis gives back, and whether a swap is free).
pub const GAUNTLETS_ATTR: &str = "/save:family-crest:gauntlets";
/// `Skills.MAGIC`, `CRAFTING`, `SMITHING`, `MINING`.
const MAGIC: i32 = 6;
const CRAFTING: i32 = 12;
const SMITHING: i32 = 13;
const MINING: i32 = 14;
/// The reward component.
const REWARD: i32 = 277;

/// The quest object: `Quest(Quests.FAMILY_CREST, 59, 58, 1, 148, 0, 1, 11)`; `newInstance` answers itself.
pub struct FamilyCrest {
    definition: Definition,
}

impl Default for FamilyCrest {
    fn default() -> Self {
        Self {
            definition: Definition {
                quest: quests::quest_ordinal(FAMILY_CREST).expect("a Quests constant"),
                index: 59,
                button: 58,
                points: 1,
                configs: vec![148, 0, 1, 11],
            },
        }
    }
}

/// The journal's `line` counter.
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
    /// `line(player, text, line++)`.
    fn plain(&mut self, text: &str) -> Result<()> {
        let at = self.at;
        self.skip();
        quest::line(self.h, self.player, text, at)
    }
    /// `line(player, text, line++, crossed)`.
    fn crossed(&mut self, text: &str, crossed: bool) -> Result<()> {
        let at = self.at;
        self.skip();
        quest::line_crossed(self.h, self.player, text, at, crossed)
    }
    /// `player.skills.getLevel(skill) >= level`.
    fn level(&mut self, skill: i32, level: i32) -> Result<bool> {
        Ok(self.h.skill_level(self.player, skill)? >= level)
    }
}

/// Each son's lines: from `stage >= from`, crossed once `stage > from`.
const SONS: [(i32, &[&str]); 10] = [
    (
        10,
        &[
            "I have agreed to restore !!Dimintheis'?? family crest to him.",
            "He has asked me to find his son Caleb for him",
        ],
    ),
    (
        11,
        &[
            "I found !!Caleb?? at his house?? in !!Catherby??",
            "and told him of my Quest for his father to restore his Family Crest.",
            "I gave !!Caleb?? the Swordfish, Bass, Tuna, Salmon and Shrimp he needed for his salad in return for his crest piece",
        ],
    ),
    (
        12,
        &[
            "!!Caleb?? has told me to speak to the !!Gem trader??",
            " in !!Al-Kharid?? to find his brother.",
        ],
    ),
    (
        13,
        &["I found !!Avan?? by some gold rocks North of !!Al Kharid??."],
    ),
    (
        14,
        &[
            "!!Avan?? has asked me to find the perfect gold, he has heard of a !!dwarf??",
            "who might know where to get some",
        ],
    ),
    (
        15,
        &[
            "I have spoken to !!Boot?? and he told me that ",
            "i can find perfect gold in the !!Witchaven dungeons??",
        ],
    ),
    (
        16,
        &[
            "!!Avan?? gave me his crest piece in return for a ruby ring ",
            "and ruby necklace made of high quality 'perfect gold'.",
        ],
    ),
    (
        17,
        &["I found !!Johnathon?? looking very ill at the !!Jolly Boar Inn??."],
    ),
    (
        18,
        &["He soon recovered when I used an antipoison potion on him."],
    ),
    (
        19,
        &["He has told me about the Demon !!Chronozon?? located in the !!Edgeville dungeon??"],
    ),
];

impl Quest for FamilyCrest {
    fn class(&self) -> &str {
        CLASS
    }
    fn definition(&self) -> &Definition {
        &self.definition
    }

    /// `drawJournal(player, stage)`: the base body, then from line 11 the requirements (stage 0), each son's lines
    /// and the reward (stage 100).
    fn draw_journal(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        quest::draw_journal(h, &self.definition, player, stage)?;
        let mut j = Journal { h, player, at: 11 };
        if stage == 0 {
            j.plain("I can start this quest by speaking to !!Dimintheis??")?;
            j.plain("in east Varrock")?;
            j.skip();
            j.plain("To start this quest I require:")?;
            for (text, skill, level) in [
                ("!!40 Crafting??", CRAFTING, 40),
                ("!!40 Smithing??", SMITHING, 40),
                ("!!40 Mining??", MINING, 40),
                ("!!59 Magic??", MAGIC, 59),
            ] {
                let done = j.level(skill, level)?;
                j.crossed(text, done)?;
            }
        }
        for (from, lines) in SONS {
            if stage >= from {
                for text in lines {
                    j.crossed(text, stage > from)?;
                }
            }
        }
        if stage >= 20 {
            j.crossed(
                "I defeated the Demon !!Chronozon?? and obtained !!Johnathon??'s crest piece",
                stage > 20,
            )?;
        }
        if stage == 100 {
            for text in [
                "I took all three pieces of the crest back to !!Dimintheis?? in !!Varrock??",
                "As a reward !!Dimintheis?? gave me some !!magical gauntlets?? ",
                "that could be enchanted by his sons",
                "to give them bonuses in specific skillss",
                "and would always return to !!Dimintheis??",
                "for me to reclaim if I ever lost them.",
            ] {
                j.plain(text)?;
            }
            j.skip();
            j.plain("%%QUEST COMPLETE!&&.")?;
        }
        Ok(())
    }

    /// `hasRequirements(player)`: 40 Crafting, Smithing and Mining and 59 Magic (current levels), each read until
    /// one falls short.
    fn has_requirements(&self, h: &mut dyn QuestHost, player: Player) -> Result<bool> {
        for (skill, level) in [(CRAFTING, 40), (SMITHING, 40), (MINING, 40), (MAGIC, 59)] {
            if h.skill_level(player, skill)? < level {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// `finish(player)`: the base body, the cooking gauntlets' model (zoom 230), four reward lines from 10, the
    /// family gauntlets (`addItem`; an error logged when the inventory refuses them) and the attribute naming them.
    fn finish(self: Arc<Self>, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        quest::finish(h, self.clone(), player)?;
        h.item_zoom(player, COOKING_GAUNTLETS, 230, REWARD, 5)?;
        for (at, text) in (10..).zip([
            "1 Quest Point",
            "Family Gauntlets",
            "A choice of special abilities for the gauntlets",
            "for the gauntlets",
        ]) {
            quest::draw_reward(h, player, text, at)?;
        }
        if !h.inventory_add_item(player, FAMILY_GAUNTLETS, 1)? {
            let name = h.username(player)?;
            let message = format!(
                "Failed to give gauntlets to {name} at end of quest, this should not occur due to crest item removal needed to finish quest."
            );
            h.log(CLASS, Level::Err, &message)?;
        }
        h.api_set_attribute_int(player, GAUNTLETS_ATTR, FAMILY_GAUNTLETS)
    }
}
