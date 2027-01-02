//! `TrollStronghold` (content/region/asgarnia/burthorpe/quest/trollstronghold/TrollStronghold.kt): Denulth sends
//! the player after Godric, taken by the trolls of the stronghold; Dad the troll champion beaten in the arena, the
//! prison key from a troll general, the two cell keys from the guards Twig and Berry, Godric and Mad Eadgar freed,
//! and Dunstan rewards his son's rescuer. Its journal (the requirements before it starts, the climbing boots, the
//! champion, the stronghold, the prison, the prisoners and Dunstan) and its reward screen (two lamps).
//!
//! Replayed against the quests corpus (fixtures/quests), which compiles the unchanged class over the framework's
//! recording adapters, and run by the dialogue corpora under the quest kit's overlay. docs/troll-stronghold.md has
//! the scope.
use crate::world::quests::{
    self, Definition, Host as QuestHost, Player, Quest, Result, api, quest,
};
use std::sync::Arc;

/// The class name.
pub const CLASS: &str = "content.region.asgarnia.burthorpe.quest.trollstronghold.TrollStronghold";
/// `Quests.TROLL_STRONGHOLD`.
pub const TROLL_STRONGHOLD: &str = "TROLL_STRONGHOLD";
/// `Items.CLIMBING_BOOTS_3105`, `MYSTERIOUS_LAMP_13227` (the reward's model and the lamps).
pub const CLIMBING_BOOTS: i32 = 3105;
pub const MYSTERIOUS_LAMP: i32 = 13227;
/// `Skills.AGILITY`, `Skills.THIEVING`.
const AGILITY: i32 = 16;
const THIEVING: i32 = 17;
/// The reward component.
const REWARD: i32 = 277;

fn ordinal(name: &str) -> Result<i32> {
    quests::quest_ordinal(name).ok_or(quests::Error::Null)
}

/// `hasLevelStat(player, skill, level)`.
fn has_level_stat(h: &mut dyn QuestHost, player: Player, skill: i32, level: i32) -> Result<bool> {
    Ok(h.static_level(player, skill)? >= level)
}

/// The quest object: `Quest(Quests.TROLL_STRONGHOLD, 128, 127, 1, 317, 0, 1, 50)`; `newInstance` answers itself.
pub struct TrollStronghold {
    definition: Definition,
}

impl Default for TrollStronghold {
    fn default() -> Self {
        Self {
            definition: Definition {
                quest: quests::quest_ordinal(TROLL_STRONGHOLD).expect("a Quests constant"),
                index: 128,
                button: 127,
                points: 1,
                configs: vec![317, 0, 1, 50],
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
}

impl Quest for TrollStronghold {
    fn class(&self) -> &str {
        CLASS
    }
    fn definition(&self) -> &Definition {
        &self.definition
    }

    /// `drawJournal(player, stage)`: the base body; then `var stage = getStage(player)` shadows the argument, and
    /// `getQuestStage(player, Quests.TROLL_STRONGHOLD) > 0` chooses between the requirements and the stages' lines.
    fn draw_journal(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        quest::draw_journal(h, &self.definition, player, stage)?;
        let stage = quest::get_stage(h, &self.definition, player)?;
        let started = api::get_quest_stage(h, player, self.definition.quest)? > 0;
        let mut j = Journal { h, player, at: 12 };
        if !started {
            j.plain("I can start this quest by speaking to !!Denulth?? in his tent at")?;
            j.plain("the !!Imperial Guard camp?? in !!Burthorpe?? after completing the")?;
            let done = api::is_quest_complete(j.h, player, ordinal("DEATH_PLATEAU")?)?;
            j.crossed("!!Death Plateau Quest??", done)?;
            j.skip();
            j.plain("To complete this quest I need:")?;
            let agility = has_level_stat(j.h, player, AGILITY, 15)?;
            j.crossed("Level 15 Agility.", agility)?;
            j.plain("I also need to be able to defeat a !!level 113 Troll??.")?;
            let thieving = has_level_stat(j.h, player, THIEVING, 30)?;
            j.crossed("Level 30 Thieving might be useful.", thieving)?;
            if api::is_quest_complete(j.h, player, ordinal("DEATH_PLATEAU")?)?
                && has_level_stat(j.h, player, AGILITY, 15)?
                && has_level_stat(j.h, player, THIEVING, 30)?
            {
                j.plain("I have all the requirements to start this quest.")?;
            }
        } else {
            j.crossed(
                "I promised !!Denulth?? that I would rescue !!Godric?? from the !!Troll??",
                stage == 100,
            )?;
            j.crossed("!!Stronghold??", stage == 100)?;
            j.skip();
            // `stage >= 5 || inBank || inInventory || inEquipment` (`||` stops at the first that holds).
            let booted = stage >= 5
                || j.h.api_in_bank(player, CLIMBING_BOOTS, 1)?
                || j.h.api_in_inventory(player, CLIMBING_BOOTS, 1)?
                || j.h.api_in_equipment(player, CLIMBING_BOOTS, 1)?;
            if booted {
                j.crossed("I got some !!climbing boots?? from !!Tenzing??", true)?;
            } else {
                j.plain("I have to get some !!climbing boots?? from !!Tenzing??")?;
            }
            j.skip();
            if stage >= 5 {
                j.crossed("I have defeated the !!Troll Champion??", true)?;
            } else if stage >= 3 {
                j.plain("I have accepted the !!Troll Champion's?? challenge.")?;
            }
            j.skip();
            if stage >= 7 {
                j.crossed("I found my way into the Troll Stronghold", true)?;
            } else if stage >= 5 {
                j.plain("I have to find a way to get into the !!Troll Stronghold??")?;
            }
            j.skip();
            if stage >= 8 {
                j.crossed("I found my way into the !!Prison??", true)?;
            } else if stage >= 5 {
                j.plain("I have to find a way to get into the !!prison??")?;
            }
            j.skip();
            if stage >= 11 {
                j.crossed("I've rescued !!Godric?? and !!Mad Eadgar??", true)?;
            } else if stage >= 8 {
                j.plain("I have to rescue !!Godric?? and !!Mad Eadgar??")?;
            }
            if stage >= 100 {
                j.skip();
                j.crossed("I talked to Dunstan and he rewarded me.", true)?;
            } else if stage >= 11 {
                j.plain("I should return and tell !!Dunstan?? his son is safe.")?;
            }
            if stage >= 100 {
                j.skip();
                let at = j.at;
                quest::line(j.h, player, "<col=FF0000>QUEST COMPLETE!</col>", at)?;
            }
        }
        Ok(())
    }

    /// `finish(player)`: the base body, the line at 277:4, the lamp's model (zoom 240), three reward lines from 10
    /// and two lamps (`addItemOrDrop`).
    fn finish(self: Arc<Self>, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        quest::finish(h, self.clone(), player)?;
        h.send_string(
            player,
            "You have completed the Troll Stronghold quest!",
            REWARD,
            4,
        )?;
        h.item_zoom(player, MYSTERIOUS_LAMP, 240, REWARD, 5)?;
        for (at, text) in (10..).zip(["1 Quest Point", "2 Reward lamps giving 10,000", "XP each"]) {
            quest::draw_reward(h, player, text, at)?;
        }
        h.api_add_item_or_drop(player, MYSTERIOUS_LAMP, 2)
    }
}
