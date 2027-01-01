//! `HazeelCult` (content/region/kandarin/ardougne/quest/hazeelcult/HazeelCult.kt): Ceril Carnillean's stolen armour.
//! Ceril starts it (1); Clivet at the cult's hideout offers the choice (2: the Carnillean side or the Mahjarrat
//! side, saved as two attributes); the Mahjarrat side poisons the Carnilleans' food (3); Alomone is fought or asks
//! for the scroll (4); the armour is returned or the scroll found (5); the butler exposed or Hazeel raised (100).
//! The journal draws the side's lines from the two attributes (`carnilleanArc`, `mahjarratArc`).
//!
//! Replayed against the quests corpus (fixtures/quests), which compiles the unchanged class over the framework's
//! recording adapters. docs/hazeel-cult.md has the scope.
use crate::world::quests::{self, Definition, Host as QuestHost, Player, Quest, Result, quest};
use std::sync::Arc;

/// The journal's line writer: one call per line, `None` for the blank line.
type Put<'a> = dyn FnMut(&mut dyn QuestHost, Option<(&str, bool)>) -> Result<()> + 'a;

/// The class name.
pub const CLASS: &str = "content.region.kandarin.ardougne.quest.hazeelcult.HazeelCult";
/// `Quests.HAZEEL_CULT`.
pub const HAZEEL_CULT: &str = "HAZEEL_CULT";
/// HazeelCultListeners' companion: the varp and the attributes.
pub const HAZEEL_CULT_VARP: i32 = 223;
pub const ATTR_SEWER_1R: &str = "quest:hazeelcult-sewer1";
pub const ATTR_SEWER_2R: &str = "quest:hazeelcult-sewer2";
pub const ATTR_SEWER_3L: &str = "quest:hazeelcult-sewer3";
pub const ATTR_SEWER_4R: &str = "quest:hazeelcult-sewer4";
pub const ATTR_SEWER_5R: &str = "quest:hazeelcult-sewer5";
pub const ATTR_HAZEEL: &str = "/save:quest:hazeelcult-hazeel";
pub const ATTR_CARNILLEAN: &str = "/save:quest:hazeelcult-carnillean";
/// `Items.COINS_995`, `Skills.THIEVING`.
pub const COINS: i32 = 995;
pub const THIEVING: i32 = 17;

/// The quest object: `Quest(Quests.HAZEEL_CULT, 74, 73, 1, HAZEEL_CULT_VARP, 0, 1, 9)`; `newInstance` answers
/// itself.
pub struct HazeelCult {
    definition: Definition,
}

impl Default for HazeelCult {
    fn default() -> Self {
        Self {
            definition: Definition {
                quest: quests::quest_ordinal(HAZEEL_CULT).expect("a Quests constant"),
                index: 74,
                button: 73,
                points: 1,
                configs: vec![HAZEEL_CULT_VARP, 0, 1, 9],
            },
        }
    }
}

/// The companion's `carnilleanArc(player)`: not the Hazeel attribute and the Carnillean one (ContentAPI
/// `getAttribute`, short-circuited as the original's `&&`).
pub fn carnillean_arc(h: &mut dyn QuestHost, player: Player) -> Result<bool> {
    Ok(!h.api_attribute_bool(player, ATTR_HAZEEL, false)?
        && h.api_attribute_bool(player, ATTR_CARNILLEAN, false)?)
}

/// The companion's `mahjarratArc(player)`: the Hazeel attribute and not the Carnillean one.
pub fn mahjarrat_arc(h: &mut dyn QuestHost, player: Player) -> Result<bool> {
    Ok(h.api_attribute_bool(player, ATTR_HAZEEL, false)?
        && !h.api_attribute_bool(player, ATTR_CARNILLEAN, false)?)
}

impl Quest for HazeelCult {
    fn class(&self) -> &str {
        CLASS
    }
    fn definition(&self) -> &Definition {
        &self.definition
    }

    /// `drawJournal(player, stage)`: the base body, the two arcs, then from line 11 by the argument: the start, Ceril,
    /// Clivet, the side's lines and QUEST COMPLETE! at 100.
    fn draw_journal(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        quest::draw_journal(h, &self.definition, player, stage)?;
        let mut line: i32 = 11;
        let mahjarrat = mahjarrat_arc(h, player)?;
        let carnillean = carnillean_arc(h, player)?;
        let mut put = |h: &mut dyn QuestHost, text: Option<(&str, bool)>| -> Result<()> {
            let at = line;
            line = line.wrapping_add(1);
            match text {
                Some((text, crossed)) => quest::line_crossed(h, player, text, at, crossed),
                None => Ok(()),
            }
        };
        let block = |h: &mut dyn QuestHost,
                     put: &mut Put<'_>,
                     texts: &[&str],
                     crossed: bool|
         -> Result<()> {
            for text in texts {
                put(h, Some((text, crossed)))?;
            }
            put(h, None)
        };
        if stage >= 0 {
            block(
                h,
                &mut put,
                &[
                    "I can start the quest by talking to !!Sir Ceril Carnillean?? at",
                    "the house due !!West?? of !!Ardougne Zoo??.",
                ],
                stage >= 1,
            )?;
        }
        if stage >= 1 {
            block(
                h,
                &mut put,
                &[
                    "I spoke to !!Sir Ceril Carnillean?? at his house and agreed to",
                    "help him !!investigate?? the theft of a !!family heirloom??.",
                ],
                stage >= 2,
            )?;
        }
        if stage >= 2 {
            block(
                h,
                &mut put,
                &[
                    "I found a !!member of the cult?? called !!Clivet?? at the entrance",
                    "to the !!cult's hideout??, south of !!Ardougne??.",
                ],
                stage >= 3,
            )?;
        }
        // HAZEEL SIDE
        let hazeel_side = mahjarrat && !carnillean;
        if stage >= 3 && hazeel_side {
            block(
                h,
                &mut put,
                &[
                    "Having decided to assist the cult in their mission to revive !!Hazeel??,",
                    "I tried to !!poison?? the !!Carnilleans?? but instead",
                    "only managed to kill their pet dog.",
                ],
                stage >= 4,
            )?;
        }
        if stage >= 4 && hazeel_side {
            block(
                h,
                &mut put,
                &[
                    "I spoke to !!Clivet?? and he told me that I had failed,",
                    "but he gave me an !!amulet?? anyway.",
                    "Then I managed to take the sewer rafts to the cult hideout.",
                ],
                stage >= 5,
            )?;
        }
        if stage >= 5 && hazeel_side {
            block(
                h,
                &mut put,
                &[
                    "I found the scroll needed to revive !!Hazeel?? in a",
                    "secret compartment upstairs at the !!Carnillean Mansion??.",
                ],
                stage >= 100,
            )?;
        }
        if stage == 100 && hazeel_side {
            block(
                h,
                &mut put,
                &[
                    "I gave !!Alomone?? the scroll from the !!Carnillean Mansion?? and",
                    "helped perform the revivification of !!Hazeel??.",
                    "I was rewarded for all of my help",
                    "in returning !!Hazeel?? to his followers.",
                ],
                true,
            )?;
        }
        // CARNILLEAN SIDE
        let carnillean_side = carnillean && !mahjarrat;
        if stage >= 2 && carnillean_side {
            block(
                h,
                &mut put,
                &[
                    "He told me a pack of lies about the !!Carnilleans??,",
                    "then asked me to join the !!cult??. Obviously, I refused.",
                    "I was still no closer to recovering the !!missing armour??.",
                    "After speaking to him, he jumped onto a !!raft?? and headed",
                    "into the !!sewer system??. I need to find a way to follow",
                ],
                stage >= 4,
            )?;
        }
        if stage >= 4 && carnillean_side {
            block(
                h,
                &mut put,
                &[
                    "I managed to enter !!the hideout??, kill the !!cult leader?? and",
                    "retrieve !!the armour??. I discovered that !!Jones the Butler??",
                    "was secretly a !!member of the cult?? and a !!traitor??.",
                ],
                stage >= 5,
            )?;
        }
        if stage >= 5 && carnillean_side {
            block(
                h,
                &mut put,
                &[
                    "I returned !!the armour??, but !!Ceril?? didn't believe !!Jones was involved??",
                    "with the cult and was responsible for the theft.",
                ],
                stage >= 100,
            )?;
        }
        if stage == 100 && carnillean_side {
            block(
                h,
                &mut put,
                &[
                    "I found undeniable evidence that the !!Butler?? was",
                    "involved with the cult and gave it to !!Ceril??.",
                    "My name was cleared and",
                    "I graciously accepted the reward for all of my help.",
                ],
                true,
            )?;
        }
        if stage == 100 {
            let at = line;
            quest::line_crossed(h, player, "<col=FF0000>QUEST COMPLETE!</col>", at, false)?;
        }
        Ok(())
    }

    /// `finish(player)`: the base body, the coins' model, the three reward lines (children 10 to 12), 1,500 Thieving
    /// experience and 2,000 coins added or dropped.
    fn finish(self: Arc<Self>, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        let ln = 10;
        quest::finish(h, self.clone(), player)?;
        h.item_zoom(player, COINS, 230, 277, 5)?;
        quest::draw_reward(h, player, "1 Quest Point", ln)?;
        quest::draw_reward(h, player, "2,000 Coins", ln + 1)?;
        quest::draw_reward(h, player, "1,500 Thieving XP", ln + 2)?;
        h.reward_xp(player, THIEVING, 1500.0)?;
        h.api_add_item_or_drop(player, COINS, 2000)
    }

    /// `reset(player)`: the seven attributes removed (ContentAPI `removeAttribute`).
    fn reset(&self, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        for key in [
            ATTR_SEWER_1R,
            ATTR_SEWER_2R,
            ATTR_SEWER_3L,
            ATTR_SEWER_4R,
            ATTR_SEWER_5R,
            ATTR_HAZEEL,
            ATTR_CARNILLEAN,
        ] {
            h.api_remove_attribute(player, key)?;
        }
        Ok(())
    }
}
