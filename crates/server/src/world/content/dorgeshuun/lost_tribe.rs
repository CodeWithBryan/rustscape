//! `LostTribe` (content/region/misthalin/dorgeshuun/quest/thelosttribe/LostTribe.kt):
//! the quest that makes peace with the Dorgeshuun cave goblins under
//! Lumbridge. Its journal, its reward screen and its quest-tab config (varp
//! 465, which also shows the cellar's hole once `tlt-hole-cleared` is set).
//! Sigmund starts it (`lumbridge::lumbridge_sigmund_dialogue`), the Cook,
//! Duke Horacio's file, Reldo, the book, the goblin generals and Mistag move
//! it on, and the cutscene finishes it (`dorgeshuun::lost_tribe_listeners`).
//!
//! Replayed against the quests corpus (fixtures/quests), which compiles the
//! unchanged class over the framework's recording adapters, and run by the
//! dialogue corpora under the quest kit's overlay. docs/lost-tribe.md has
//! the scope.
use crate::world::quests::{self, Definition, Host as QuestHost, Player, Quest, Result, quest};
use std::sync::Arc;

/// The class name.
pub const CLASS: &str = "content.region.misthalin.dorgeshuun.quest.thelosttribe.LostTribe";
/// `Quests.THE_LOST_TRIBE`.
pub const THE_LOST_TRIBE: &str = "THE_LOST_TRIBE";
/// `Quests.RUNE_MYSTERIES`.
pub const RUNE_MYSTERIES: &str = "RUNE_MYSTERIES";
/// `Quests.GOBLIN_DIPLOMACY`.
pub const GOBLIN_DIPLOMACY: &str = "GOBLIN_DIPLOMACY";
/// `Skills` slots.
pub const MINING: i32 = 14;
pub const AGILITY: i32 = 16;
pub const THIEVING: i32 = 17;
/// `Items.BROOCH_5008`, the reward screen's model.
pub const BROOCH: i32 = 5008;
/// `Items.RING_OF_LIFE_2570`, the reward.
pub const RING_OF_LIFE: i32 = 2570;
/// The quest's varp (`getConfig`'s and `finish`'s).
pub const VARP: i32 = 465;
/// The attribute the pickaxe on the rubble saves (`/save:tlt-hole-cleared`).
pub const HOLE_CLEARED: &str = "tlt-hole-cleared";

/// The quest object: `Quest(Quests.THE_LOST_TRIBE, 84, 83, 1)` (no configs:
/// `getConfig` is overridden); `newInstance` answers itself.
pub struct LostTribe {
    definition: Definition,
}

impl Default for LostTribe {
    fn default() -> Self {
        Self {
            definition: Definition {
                quest: quests::quest_ordinal(THE_LOST_TRIBE).expect("a Quests constant"),
                index: 84,
                button: 83,
                points: 1,
                configs: vec![],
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
    fn next(&mut self) -> i32 {
        let at = self.at;
        self.at = self.at.wrapping_add(1);
        at
    }
    /// `line(player, text, line++)`.
    fn plain(&mut self, text: &str) -> Result<()> {
        let at = self.next();
        quest::line(self.h, self.player, text, at)
    }
    /// `line(player, text, line++, crossed)`.
    fn crossed(&mut self, text: &str, crossed: bool) -> Result<()> {
        let at = self.next();
        quest::line_crossed(self.h, self.player, text, at, crossed)
    }
    /// `line(player, name, line++, questRepository.isComplete(quest) == true)`.
    fn quest(&mut self, text: &str, constant: &str) -> Result<()> {
        let at = self.next();
        let ordinal = quests::quest_ordinal(constant).expect("a Quests constant");
        let done = quests::repository::is_complete(self.h, self.player, ordinal)?;
        quest::line_crossed(self.h, self.player, text, at, done)
    }
    /// `line(player, text, line++, skills.getLevel(skill) >= level)`.
    fn level(&mut self, text: &str, skill: i32, level: i32) -> Result<()> {
        let at = self.next();
        let met = self.h.skill_level(self.player, skill)? >= level;
        quest::line_crossed(self.h, self.player, text, at, met)
    }
}

impl Quest for LostTribe {
    fn class(&self) -> &str {
        CLASS
    }
    fn definition(&self) -> &Definition {
        &self.definition
    }

    /// `drawJournal(player, stage)`: the base body, then the requirements
    /// before the quest starts (stage 0), or each stage band's lines, each
    /// struck through once the next band is reached.
    fn draw_journal(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        quest::draw_journal(h, &self.definition, player, stage)?;
        let mut j = Journal { h, player, at: 11 };
        if stage == 0 {
            j.plain("I can start this quest by speaking to !!Sigmund?? in !!Lumbridge??")?;
            j.plain("!!Castle.??")?;
            j.plain("I must have completed:")?;
            j.quest("Rune Mysteries", RUNE_MYSTERIES)?;
            j.quest("Goblin Diplomacy", GOBLIN_DIPLOMACY)?;
            j.plain("and have:")?;
            j.level("Level 17 mining", MINING, 17)?;
            j.level("Level 13 agility", AGILITY, 13)?;
            j.level("Level 13 thieving", THIEVING, 13)?;
            return Ok(());
        }
        // Each band: (from, its lines, the stage that strikes them).
        let bands: [(i32, &[&str], i32); 13] = [
            (
                10,
                &[
                    "!!Sigmund?? said I should ask around town and see",
                    "if anyone had seen what happened in the !!cellar??.",
                ],
                20,
            ),
            (
                20,
                &[
                    "I found out that someone had seen a !!goblin-like?? creature in the cellar.",
                    "I should go speak to !!The Duke?? about this.",
                ],
                30,
            ),
            (
                30,
                &[
                    "The Duke gave me permission to investigate !!the tunnel??.",
                    "I should get down into the !!cellar?? and try to unblock the !!tunnel??.",
                ],
                40,
            ),
            (
                40,
                &[
                    "The Duke asked me to speak with the !!librarian?? in !!Varrock??",
                    "and see if he can identify the brooch.",
                ],
                43,
            ),
            (
                43,
                &[
                    "I should go speak with some !!goblins?? who might be able",
                    "to teach me more about the !!Dorgeshuun??. Perhaps the",
                    "!!generals in Goblin Village?? can help.",
                ],
                44,
            ),
            (
                44,
                &["I should return to !!Duke Horacio?? with my findings."],
                45,
            ),
            (
                45,
                &["I should try to make contact with the !!Dorgeshuun??."],
                46,
            ),
            (
                46,
                &[
                    "I need to return to !!Duke Horacio?? and ask him to stop",
                    "the war!",
                ],
                47,
            ),
            (
                47,
                &[
                    "Duke Horacio said the goblins stole some !!silverware??.",
                    "I need to find it if I want to stop the war.",
                ],
                49,
            ),
            (
                48,
                &[
                    "I found !!H.A.M. robes?? in !!Sigmund??'s chest. Perhaps",
                    "I should check the !!H.A.M. hideout?? behind the castle",
                    "for the missing !!silverware??.",
                ],
                49,
            ),
            (
                49,
                &[
                    "I found the !!silverware?? in the !!H.A.M. hideout??.",
                    "I should go inform !!Duke Horacio?? immediately!",
                ],
                50,
            ),
            (
                50,
                &[
                    "!!The Duke?? gave me a !!peace treaty?? to take to",
                    "the cave goblins. I should do so at once!",
                ],
                51,
            ),
            (100, &[], 0),
        ];
        for (from, lines, strike) in bands {
            if stage < from {
                continue;
            }
            if from == 100 {
                j.plain("%%QUEST COMPLETE!&&")?;
                continue;
            }
            for text in lines {
                j.crossed(text, stage >= strike)?;
            }
        }
        Ok(())
    }

    /// `finish(player)`: the base body, the brooch's model at zoom 230, the
    /// five reward lines from 10, 3,000 Mining experience, the Ring of Life
    /// (`inventory.add(item)`, or `GroundItemManager.create(item, player)`)
    /// and varp 465 set to 11 (`setVarp`, not saved).
    fn finish(self: Arc<Self>, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        quest::finish(h, self.clone(), player)?;
        h.item_zoom(player, BROOCH, 230, 277, 5)?;
        let rewards = [
            "1 Quest Point",
            "3000 Mining XP",
            "A Ring of Life",
            "Freedom of the",
            "Dorgeshuun mines.",
        ];
        for (ln, text) in (10..).zip(rewards) {
            quest::draw_reward(h, player, text, ln)?;
        }
        h.add_experience(player, MINING, 3000.0)?;
        if !h.inventory_add_item(player, RING_OF_LIFE, 1)? {
            h.ground_create(player, RING_OF_LIFE, 1)?;
        }
        h.varp(player, VARP, 11, false)
    }

    /// `getConfig(player, stage)`: varp 465 by stage band; 4 at 30 to 43
    /// once the hole is cleared (the attribute is read only there).
    fn get_config(
        &self,
        h: &mut dyn QuestHost,
        player: Player,
        stage: i32,
    ) -> Result<Option<Vec<i32>>> {
        let value = if (50..=99).contains(&stage) {
            9
        } else if (46..=49).contains(&stage) {
            8
        } else if (44..=45).contains(&stage) {
            7
        } else if (30..=43).contains(&stage) && h.attribute_bool(player, HOLE_CLEARED, false)? {
            4
        } else if stage >= 100 {
            11
        } else if stage > 0 {
            1
        } else {
            0
        };
        Ok(Some(vec![VARP, value]))
    }
}
