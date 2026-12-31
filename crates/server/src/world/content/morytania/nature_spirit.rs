//! `NatureSpiritQuest` (content/region/morytania/quest/naturespirit/NatureSpiritQuest.kt) and the members of
//! `NSUtils` (NSUtils.kt) the quest's content shares: Drezel in the temple starts it (5, then 10), Filliman
//! Tarlock's spirit is found (15), spoken to through the amulet of ghostspeak (20), shown the mirror (25), given
//! his journal (30), helped with the bloom spell (35), Drezel's blessing (40, 45), the fungus (50), the three
//! stones (55), the grotto's transformation (60), the silver sickle (65, 70), the druid pouch (75) and three
//! ghasts killed finish it (100). Its journal reads The Restless Ghost and Priest in Peril, the Crafting level, the
//! fungus held and the two stones' attributes; `finish` shows the blessed sickle and gives 3,000 Crafting and
//! 2,000 Hitpoints and Defence experience, then clears the stones' attributes.
//!
//! Replayed against the quests corpus (fixtures/quests), which compiles the unchanged class over the framework's
//! recording adapters (with NSUtils' three members it calls as original text). docs/nature-spirit.md has the scope.
use crate::world::quests::{
    self, Definition, Host as QuestHost, Player, Quest, Result, api, quest,
};
use std::sync::Arc;

/// The class name.
pub const CLASS: &str = "content.region.morytania.quest.naturespirit.NatureSpiritQuest";
/// `Quests.NATURE_SPIRIT`.
pub const NATURE_SPIRIT: &str = "NATURE_SPIRIT";

/// NSUtils' attributes (written with `/save:`, read without).
pub const FUNGUS_PLACED: &str = "ns:fungus_placed";
pub const CARD_PLACED: &str = "ns:card_placed";
pub const FUNGUS_PLACED_SAVE: &str = "/save:ns:fungus_placed";
pub const CARD_PLACED_SAVE: &str = "/save:ns:card_placed";
pub const GHASTS_KILLED: &str = "ns:ghasts_killed";
pub const GHASTS_KILLED_SAVE: &str = "/save:ns:ghasts_killed";
/// `NSUtils.onStone`: the faith stone's tile.
pub const FAITH_STONE_TILE: [i32; 3] = [3440, 3335, 0];

/// `Items.MORT_MYRE_FUNGUS_2970`.
pub const MORT_MYRE_FUNGUS: i32 = 2970;
/// `NPCs.FILLIMAN_TARLOCK_1050`.
pub const FILLIMAN_TARLOCK: i32 = 1050;
/// `Items.SILVER_SICKLEB_2963`, the reward screen's model.
pub const SILVER_SICKLE_B: i32 = 2963;
/// `Skills` slots.
pub const DEFENCE: i32 = 1;
pub const HITPOINTS: i32 = 3;
pub const CRAFTING: i32 = 12;
/// The reward component.
const REWARD: i32 = 277;

/// The quest object: `Quest(Quests.NATURE_SPIRIT, 95, 94, 2, 307, 0, 1, 110)`; `newInstance` answers itself.
pub struct NatureSpiritQuest {
    definition: Definition,
}

impl Default for NatureSpiritQuest {
    fn default() -> Self {
        Self {
            definition: Definition {
                quest: quests::quest_ordinal(NATURE_SPIRIT).expect("a Quests constant"),
                index: 95,
                button: 94,
                points: 2,
                configs: vec![307, 0, 1, 110],
            },
        }
    }
}

/// The journal's line counter (`var line = 12`).
struct Journal<'a> {
    h: &'a mut dyn QuestHost,
    player: Player,
    at: i32,
}

impl Journal<'_> {
    /// `line++`.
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
    /// `isQuestComplete(player, quest)`.
    fn complete(&mut self, quest: &str) -> Result<bool> {
        let ordinal = quests::quest_ordinal(quest).expect("a Quests constant");
        api::is_quest_complete(self.h, self.player, ordinal)
    }
    /// `getStatLevel(player, Skills.CRAFTING) >= 18`.
    fn crafting(&mut self) -> Result<bool> {
        Ok(self.h.stat_level(self.player, CRAFTING)? >= 18)
    }
}

/// `NSUtils.hasPlacedFungus(player)`: ContentAPI `getAttribute(player, "ns:fungus_placed", false)`.
pub fn has_placed_fungus(h: &mut dyn QuestHost, player: Player) -> Result<bool> {
    h.api_attribute_bool(player, FUNGUS_PLACED, false)
}

/// `NSUtils.hasPlacedCard(player)`.
pub fn has_placed_card(h: &mut dyn QuestHost, player: Player) -> Result<bool> {
    h.api_attribute_bool(player, CARD_PLACED, false)
}

/// `NSUtils.cleanupAttributes(player)`: `player.removeAttribute` of both stones' keys.
pub fn cleanup_attributes(h: &mut dyn QuestHost, player: Player) -> Result<()> {
    h.remove_attribute(player, FUNGUS_PLACED)?;
    h.remove_attribute(player, CARD_PLACED)
}

const RG: &str = "THE_RESTLESS_GHOST";
const PIP: &str = "PRIEST_IN_PERIL";

impl Quest for NatureSpiritQuest {
    fn class(&self) -> &str {
        CLASS
    }
    fn definition(&self) -> &Definition {
        &self.definition
    }

    /// `drawJournal(player, stage)`: the base body, then the argument's stage's lines from line 12.
    fn draw_journal(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        quest::draw_journal(h, &self.definition, player, stage)?;
        let mut j = Journal { h, player, at: 12 };
        if stage == 0 {
            j.plain("I can start this quest by speaking to !!Drezel?? in the temple.")?;
            j.plain("to !!Saradomin?? at the mouth of the river !!Salve??.")?;
            j.plain("I first need to complete :")?;
            let at = j.next();
            let ghost = j.complete(RG)?;
            quest::line_crossed(j.h, player, "!!The Restless Ghost.??", at, ghost)?;
            let at = j.next();
            let pip = j.complete(PIP)?;
            quest::line_crossed(j.h, player, "!!Priest in Peril.??", at, pip)?;
            if j.complete(RG)? && j.complete(PIP)? {
                j.plain("I've completed all the quest requirements.")?;
            }
            let at = j.next();
            let craft = j.crafting()?;
            quest::line_crossed(
                j.h,
                player,
                "In order to complete this quest !!level 18 crafting?? would be",
                at,
                craft,
            )?;
            let at = j.next();
            let craft = j.crafting()?;
            quest::line_crossed(j.h, player, "an advantage.", at, craft)?;
            if j.crafting()? {
                j.plain("I have a suitable crafting level for this quest.")?;
            }
            if j.complete(RG)? && j.complete(PIP)? && j.crafting()? {
                j.plain("I have all the requirements for this quest.")?;
            }
        } else if stage < 100 {
            j.crossed(
                "After talking to Drezel in the temple of Saradomin I've",
                true,
            )?;
            j.crossed("agreed to look for a Druid called Filliman Tarlock.", true)?;
            if stage >= 15 {
                j.crossed(
                    "I've found a spirit in the swamp which I think might be",
                    true,
                )?;
                j.crossed("Filliman Tarlock.", true)?;
            } else if stage >= 10 {
                j.plain("I need to look for !!Filliman Tarlock?? in the !!Swamps?? of Mort")?;
                j.plain("Myre. I should be wary of !!Ghasts??.")?;
            }
            if stage >= 20 {
                j.crossed("I've communicated with Fillman using the amulet of", true)?;
                j.crossed("ghostspeak.", true)?;
            } else if stage >= 15 {
                j.plain("I located a !!spirit?? in the swamp. I believe he's")?;
                j.plain("!!Filliman Tarlock?? but I can't understand him.")?;
            }
            if stage >= 25 {
                j.crossed("I managed to convince Fillman that he's a ghost.", true)?;
            } else if stage >= 20 {
                j.plain("I think I need to convince this poor fellow !!Tarlock?? that he's")?;
                j.plain("actually !!dead??!")?;
            }
            if stage >= 30 {
                j.crossed(
                    "Fillman is looking for his journal to help him plan what his",
                    true,
                )?;
                j.crossed("next step is.", true)?;
                j.crossed(
                    "I've given Filliman his journal. I wonder what he plans to do",
                    true,
                )?;
                j.crossed("now?", true)?;
            } else if stage >= 25 {
                j.crossed(
                    "Fillman is looking for his !!journal?? to help him plan what his",
                    true,
                )?;
                j.crossed("next step is.", true)?;
            }
            if stage >= 35 {
                j.crossed("I've agreed to help Fillman become a nature spirit.", true)?;
                j.crossed(
                    "I need to find 'something from nature', 'something of",
                    true,
                )?;
                j.crossed("faith' and 'something of the spirit-to-become freely", true)?;
                j.crossed("given'.", true)?;
            } else if stage >= 30 {
                j.plain("!!Filliman?? might need !!my help?? with his !!plan??.")?;
            }
            if stage >= 40 {
                j.crossed(
                    "Filliman gave me a 'bloom' spell to cast in the swamp.",
                    true,
                )?;
                j.crossed(
                    "With the bloom spell I can collect 'Something of nature.'",
                    true,
                )?;
                j.crossed("I've been blessed at the temple by Drezel.", true)?;
            } else if stage >= 35 {
                j.plain(
                    "!!Filliman?? gave me a '!!bloom??' spell but I need to be !!blessed?? at",
                )?;
                j.plain("the !!temple?? before I can cast it. I am supposed to collect")?;
                j.plain("'!!something from nature??'.")?;
            }
            if stage >= 45 {
                // Disappears.
            } else if stage >= 40 {
                j.plain("I should return to !!Filliman?? to see what I need to do.")?;
            }
            if (45..55).contains(&stage) {
                if has_placed_fungus(j.h, player)? {
                    j.crossed("I've cast the bloom spell in the swamp.", true)?;
                    j.crossed("I collected a Mort Myre Fungi.", true)?;
                    j.crossed("I think I have collected 'something of nature'.", true)?;
                } else if j.h.api_in_inventory(player, MORT_MYRE_FUNGUS, 1)? {
                    j.crossed("I've cast the bloom spell in the swamp.", true)?;
                    j.crossed("I collected a Mort Myre Fungi.", true)?;
                    j.plain("I have a !!Mort Myre Fungi??, I hope this is what !!Fillman??")?;
                    j.plain("wanted.")?;
                } else {
                    j.plain("I need to collect '!!something of nature??'.")?;
                }
                j.crossed("I need to find '!!something with faith??'.", false)?;
                if has_placed_card(j.h, player)? {
                    j.crossed(
                        "The spell scroll was absorbed into the spirit stone I think I",
                        true,
                    )?;
                    j.crossed("have collected 'something of spirit-to-become freely", true)?;
                    j.crossed("given.'", true)?;
                } else {
                    j.plain("I need to find :")?;
                    j.plain("'!!something of the spirit-to-be freely given??.'")?;
                }
            }
            if stage >= 55 {
                j.crossed(
                    "I managed to get all the required items that Fillman asked.",
                    true,
                )?;
                j.crossed(
                    "for. He says that he can cast the spell now which will",
                    true,
                )?;
                j.crossed("transform him into a Nature Spirit.", true)?;
            }
            if stage >= 60 {
                j.crossed("I entered Fillimans grotto as he asked me to.", true)?;
                j.crossed("Filliman has turned into a nature spirit, it was an", true)?;
                j.crossed("impressive transformation!", true)?;
                j.crossed("Filliman says he can help me to defeat the ghasts.", true)?;
            } else if stage >= 55 {
                j.plain("!!Filliman?? has asked me to enter his !!grotto??.")?;
            }
            if stage >= 70 {
                j.crossed("Filliman has blessed the silver sickle for me.", true)?;
                j.crossed("I cast the bloom spell in the swamp.", true)?;
                j.crossed("I collected some bloomed items from the swamp an put", true)?;
                j.crossed("them into a druid pouch.", true)?;
            } else if stage >= 60 {
                j.plain("I need to bring a silver sickle for !!Filliman?? to bless.")?;
            }
            if stage >= 75 {
                j.crossed("!!Filliman?? asked me to kill !!three Ghasts??.", false)?;
            }
        } else {
            j.crossed(
                "Drezel, a priest of Saradomin, asked me to look for the",
                true,
            )?;
            j.crossed(
                "druid Filliman Tarlock in the swamps of Mort Myre. However",
                true,
            )?;
            j.crossed(
                "Filliman had been slain and appeared as a ghost. After",
                true,
            )?;
            j.crossed(
                "persuading Filliman that he was in fact dead I helped him to",
                true,
            )?;
            j.crossed("make a transformation into a Nature Spirit.", true)?;
            j.next();
            j.crossed(
                "In return for this help Filliman blessed a silver sickle and",
                true,
            )?;
            j.crossed("showed me how to defeat the ghasts of Mort Myre.", true)?;
            j.crossed("He also gave me some kill experience in crafting,", true)?;
            j.crossed("hitpoints and defence.", true)?;
            j.plain("%%QUEST COMPLETE!&&")?;
        }
        Ok(())
    }

    /// `finish(player)`: the base body, the blessed sickle's model at zoom 230, four reward lines from 10, the
    /// three skills' experience, then `NSUtils.cleanupAttributes`.
    fn finish(self: Arc<Self>, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        quest::finish(h, self.clone(), player)?;
        h.item_zoom(player, SILVER_SICKLE_B, 230, REWARD, 5)?;
        for (ln, text) in (10..).zip([
            "2 Quest Points",
            "3,000 Crafting XP",
            "2,000 Hitpoints XP",
            "2,000 Defence XP",
        ]) {
            quest::draw_reward(h, player, text, ln)?;
        }
        h.reward_xp(player, CRAFTING, 3000.0)?;
        h.reward_xp(player, HITPOINTS, 2000.0)?;
        h.reward_xp(player, DEFENCE, 2000.0)?;
        cleanup_attributes(h, player)
    }
}

/// The pulses Nature Spirit's dialogues submit. The corpora record their construction and submission; the live world
/// runs their ticks (world/live/nature_spirit.rs).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NsPulse<N> {
    /// NatureSpiritDialogue's `SickleBlessPulse(player, spirit)`, `submitWorldPulse`d (its constructor reads the
    /// player's surrounding tiles).
    SickleBless { spirit: N },
    /// NSDrezelDialogue's `BlessingPulse(drezel, player)`, `submitIndividualPulse`d to the player.
    Blessing { drezel: N },
    /// NSTarlockDialogue's `object : Pulse(4)` after the three projectiles, `submitIndividualPulse`d to the player:
    /// the stage set to 55 and Filliman's line; its `stop` the graphics on him.
    TarlockSpell { filliman: N },
    /// FillimanCompletionDialogue's `CompleteSpellPulse(player)` (`Pulse(2)`), `submitWorldPulse`d.
    CompleteSpell,
}

/// The services Nature Spirit's dialogues call beyond the dialogue library, the quest calls and the shared ContentAPI
/// services.
pub trait Host: crate::world::content::Services {
    /// ContentAPI `lock(entity, duration)` of the player.
    fn ns_lock(
        &mut self,
        player: &crate::world::dialogue::NodeHandle,
        ticks: i32,
    ) -> crate::world::dialogue::Result<()>;
    /// `player.lock()` (Entity.lock(): no duration).
    fn ns_lock_all(
        &mut self,
        player: &crate::world::dialogue::NodeHandle,
    ) -> crate::world::dialogue::Result<()>;
    /// ContentAPI `spawnProjectile(source, dest, projectile, startHeight, endHeight, delay, speed, angle)` of two
    /// locations.
    fn ns_projectile_at(
        &mut self,
        from: [i32; 3],
        to: [i32; 3],
        args: [i32; 6],
    ) -> crate::world::dialogue::Result<()>;
    /// A pulse built and submitted (see [`NsPulse`]).
    fn ns_submit(
        &mut self,
        player: &crate::world::dialogue::NodeHandle,
        pulse: NsPulse<Self::Npc>,
    ) -> crate::world::dialogue::Result<()>;
}
