//! `CreatureOfFenkenstrain` (content/region/morytania/quest/creatureoffenkenstrain/CreatureOfFenkenstrain.kt): the
//! signpost in Canifis starts it (1), Dr Fenkenstrain asks for body parts (2), they are given (3), the needle and
//! thread (4), the lightning conductor repaired (5), the creature spoken to (6, 7), the Ring of Charos stolen (8)
//! and the finish (100). Its journal reads the repository's stage (not the argument) and, before the start, the
//! Crafting and Thieving levels and Priest in Peril and The Restless Ghost; `hasRequirements` checks all four;
//! `reset` clears varp 399 and the eight attributes; `setStage` runs `updateVarps` (varp 399 at 3 for stage 4, at
//! 8 from stage 8); `finish` gives the Ring of Charos and 1,000 Thieving experience.
//!
//! Replayed against the quests corpus (fixtures/quests), which compiles the unchanged class over the framework's
//! recording adapters. docs/creature-of-fenkenstrain.md has the scope.
use crate::world::quests::{
    self, Definition, Host as QuestHost, Player, Quest, Result, api, quest,
};
use std::sync::Arc;

/// The class name.
pub const CLASS: &str =
    "content.region.morytania.quest.creatureoffenkenstrain.CreatureOfFenkenstrain";
/// `Quests.CREATURE_OF_FENKENSTRAIN`.
pub const CREATURE_OF_FENKENSTRAIN: &str = "CREATURE_OF_FENKENSTRAIN";

/// The companion's attributes.
pub const ATTRIBUTE_ARMS: &str = "/save:quest:creatureoffenkenstrain-arms";
pub const ATTRIBUTE_LEGS: &str = "/save:quest:creatureoffenkenstrain-legs";
pub const ATTRIBUTE_TORSO: &str = "/save:quest:creatureoffenkenstrain-torso";
pub const ATTRIBUTE_HEAD: &str = "/save:quest:creatureoffenkenstrain-decaphead";
pub const ATTRIBUTE_UNLOCKED_MEMORIAL: &str = "/save:quest:creatureoffenkenstrain-amuletonmemorial";
pub const ATTRIBUTE_UNLOCKED_SHED: &str = "/save:quest:creatureoffenkenstrain-keyonsheddoor";
pub const ATTRIBUTE_NEEDLE: &str = "/save:quest:creatureoffenkenstrain-needle";
pub const ATTRIBUTE_THREAD: &str = "/save:quest:creatureoffenkenstrain-thread";
/// `fenkenstrainVarp`.
pub const FENKENSTRAIN_VARP: i32 = 399;

/// `Skills` slots.
pub const CRAFTING: i32 = 12;
pub const THIEVING: i32 = 17;
/// `Items.RING_OF_CHAROS_4202`.
pub const RING_OF_CHAROS: i32 = 4202;
/// The reward component.
const REWARD: i32 = 277;

const PIP: &str = "PRIEST_IN_PERIL";
const RG: &str = "THE_RESTLESS_GHOST";

/// The quest object: `Quest(Quests.CREATURE_OF_FENKENSTRAIN, 41, 40, 2, 399, 0, 1, 9)`; `newInstance` answers itself.
pub struct CreatureOfFenkenstrain {
    definition: Definition,
}

impl Default for CreatureOfFenkenstrain {
    fn default() -> Self {
        Self {
            definition: Definition {
                quest: quests::quest_ordinal(CREATURE_OF_FENKENSTRAIN).expect("a Quests constant"),
                index: 41,
                button: 40,
                points: 2,
                configs: vec![FENKENSTRAIN_VARP, 0, 1, 9],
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
    /// `line(player, text, line++, crossed)`.
    fn crossed(&mut self, text: &str, crossed: bool) -> Result<()> {
        let at = self.next();
        quest::line_crossed(self.h, self.player, text, at, crossed)
    }
    /// `line(player, text, line++, hasLevelStat(player, skill, level))`: the level read after the line number.
    fn level(&mut self, text: &str, skill: i32, level: i32) -> Result<()> {
        let at = self.next();
        let met = has_level_stat(self.h, self.player, skill, level)?;
        quest::line_crossed(self.h, self.player, text, at, met)
    }
    /// `line(player, text, line++, isQuestComplete(player, quest))`.
    fn quest(&mut self, text: &str, quest: &str) -> Result<()> {
        let at = self.next();
        let done = complete(self.h, self.player, quest)?;
        quest::line_crossed(self.h, self.player, text, at, done)
    }
}

/// ContentAPI `hasLevelStat(player, skill, level)`: `player.skills.getStaticLevel(skill) >= level`.
fn has_level_stat(h: &mut dyn QuestHost, player: Player, skill: i32, level: i32) -> Result<bool> {
    Ok(h.static_level(player, skill)? >= level)
}

/// ContentAPI `isQuestComplete(player, quest)`.
fn complete(h: &mut dyn QuestHost, player: Player, quest: &str) -> Result<bool> {
    let ordinal = quests::quest_ordinal(quest).expect("a Quests constant");
    api::is_quest_complete(h, player, ordinal)
}

impl Quest for CreatureOfFenkenstrain {
    fn class(&self) -> &str {
        CLASS
    }
    fn definition(&self) -> &Definition {
        &self.definition
    }

    /// `drawJournal(player, stage)`: the base body, then the repository's stage (`getStage(player)`, the argument
    /// shadowed) and ContentAPI `getQuestStage` for the start, from line 12.
    fn draw_journal(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        quest::draw_journal(h, &self.definition, player, stage)?;
        let stage = quest::get_stage(h, &self.definition, player)?;
        let started = api::get_quest_stage(h, player, self.definition.quest)? > 0;
        let mut j = Journal { h, player, at: 12 };
        if !started {
            j.crossed(
                "I can start this quest by reading the signpost in the",
                false,
            )?;
            j.crossed("centre of !!Canifis??.", false)?;
            j.crossed(
                "I must be able to defeat a !!level 51 monster??, and need the",
                false,
            )?;
            j.crossed("following skill levels:", false)?;
            j.level("Level 20 Crafting", CRAFTING, 20)?;
            j.level("Level 25 Theiving", THIEVING, 25)?;
            j.crossed("I also need to have completed the following quests:", false)?;
            j.quest("Priest in Peril", PIP)?;
            j.quest("Restless Ghost", RG)?;
            let at = j.at;
            quest::limit_scrolling(j.h, player, at, true)?;
            return Ok(());
        }
        j.crossed(
            "I read the signpost in Canifis, which tells of a butler",
            true,
        )?;
        j.crossed(
            "position that is available at the castle to the northeast.",
            true,
        )?;
        if stage >= 2 {
            j.crossed(
                "I spoke to Fenkenstrain, who wanted me to find him some",
                true,
            )?;
            j.crossed("body parts so that he could build a creature.", true)?;
        } else if stage >= 1 {
            j.crossed(
                "I should go up to the castle and speak to !!Dr Fenkenstrain??",
                false,
            )?;
        }
        if stage >= 3 {
            j.crossed("I gave a torso, some arms and legs, and a head to", true)?;
            j.crossed("Fenkenstrain, who then wanted a needle and 5 lots of", true)?;
            j.crossed(
                "thread, so that he could sew the bodyparts together and",
                true,
            )?;
            j.crossed("create his creature.", true)?;
        } else if stage >= 2 {
            j.next();
            j.crossed(
                "I need to find these body parts for !!Fenkenstrain??:",
                false,
            )?;
            j.crossed("a pair of !!arms??", false)?;
            j.crossed("a pair legs !!legs??", false)?;
            j.crossed("a !!torso??", false)?;
            j.crossed("a !!head??", false)?;
            j.next();
            j.crossed(
                "Apparently the soil of !!Morytania?? has a unique quality",
                false,
            )?;
            j.crossed("which preserves the bodies of the dead better than", false)?;
            j.crossed(
                "elsewhere, so perhaps I should look at the graves in the",
                false,
            )?;
            j.crossed("local area", false)?;
        }
        if stage >= 4 {
            j.crossed("I brought Fenkenstrain a needle and 5 quantities of", true)?;
            j.crossed("thread.", true)?;
        } else if stage >= 3 {
            j.crossed(
                "I need to bring !!Fenkenstrain?? a !!needle?? and !!5 quantities??",
                false,
            )?;
            j.crossed("!!of thread??.", false)?;
        }
        if stage >= 5 {
            j.crossed("I repaired the lightning conductor, and Fenkenstrain", true)?;
            j.crossed("brought the Creature to life.", true)?;
        } else if stage >= 4 {
            j.crossed(
                "!!Fenkenstrain?? has ordered me to repair the lightning",
                false,
            )?;
            j.crossed("conductor.", false)?;
        }
        if stage == 5 {
            j.crossed("!!Fenkenstrain?? wants to talk to me.", false)?;
            j.next();
        }
        if stage >= 7 {
            j.crossed(
                "The Creature went on a rampage, and Fenkenstrain sent",
                true,
            )?;
            j.crossed("me up to the Tower to destroy it.", true)?;
            j.crossed("The Creature convinced me to stop Fenkenstrain's", true)?;
            j.crossed(
                "experiments once and for all, and has told me the true",
                true,
            )?;
            j.crossed("history of Fenkenstrain's treachery.", true)?;
        } else if stage >= 6 {
            j.crossed(
                "The !!Creature?? went on a rampage, and !!Fenkenstrain?? wants",
                false,
            )?;
            j.crossed("me to go up the !!Tower?? to destroy it.", false)?;
        }
        if stage >= 8 {
            j.crossed(
                "I stole Fenkenstrain's Ring of Charos, and he released",
                true,
            )?;
            j.crossed("me from his service.", true)?;
        } else if stage >= 7 {
            j.crossed(
                "I must find a way to stop Fenkenstrain's experiments.",
                false,
            )?;
        }
        if stage >= 100 {
            j.next();
            let at = j.at;
            quest::line(j.h, player, "<col=FF0000>QUEST COMPLETE!</col>", at)?;
        }
        let at = j.at;
        quest::limit_scrolling(j.h, player, at, false)
    }

    /// `hasRequirements(player)`: `arrayOf(...).all { it }`, every element evaluated first.
    fn has_requirements(&self, h: &mut dyn QuestHost, player: Player) -> Result<bool> {
        let checks = [
            has_level_stat(h, player, CRAFTING, 20)?,
            has_level_stat(h, player, THIEVING, 25)?,
            complete(h, player, PIP)?,
            complete(h, player, RG)?,
        ];
        Ok(checks.iter().all(|c| *c))
    }

    /// `reset(player)`: varp 399 to 0 (saved), then ContentAPI `removeAttribute` of the eight attributes.
    fn reset(&self, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        h.varp(player, FENKENSTRAIN_VARP, 0, true)?;
        for key in [
            ATTRIBUTE_ARMS,
            ATTRIBUTE_LEGS,
            ATTRIBUTE_TORSO,
            ATTRIBUTE_HEAD,
            ATTRIBUTE_UNLOCKED_MEMORIAL,
            ATTRIBUTE_UNLOCKED_SHED,
            ATTRIBUTE_NEEDLE,
            ATTRIBUTE_THREAD,
        ] {
            h.api_remove_attribute(player, key)?;
        }
        Ok(())
    }

    /// `finish(player)`: the base body, the title, the ring's model at zoom 230, three reward lines from 10, the ring
    /// added or dropped and 1,000 Thieving experience.
    fn finish(self: Arc<Self>, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        quest::finish(h, self.clone(), player)?;
        h.send_string(
            player,
            "You have completed Creature of Fenkenstrain!",
            REWARD,
            4,
        )?;
        h.item_zoom(player, RING_OF_CHAROS, 230, REWARD, 5)?;
        for (ln, text) in (10..).zip(["2 quest points", "Ring of Charos", "1,000 Theiving XP"]) {
            quest::draw_reward(h, player, text, ln)?;
        }
        h.api_add_item_or_drop(player, RING_OF_CHAROS, 1)?;
        h.reward_xp(player, THIEVING, 1000.0)
    }

    /// `setStage(player, stage)`: the base body, then `updateVarps`.
    fn set_stage(&self, h: &mut dyn QuestHost, player: Player, stage: i32) -> Result<()> {
        quest::set_stage(h, &self.definition, player, stage)?;
        self.update_varps(h, player)
    }

    /// `updateVarps(player)`: varp 399 at 3 (saved) at stage 4, at 8 from stage 8 (ContentAPI `getQuestStage`, read
    /// for each test).
    fn update_varps(&self, h: &mut dyn QuestHost, player: Player) -> Result<()> {
        if api::get_quest_stage(h, player, self.definition.quest)? == 4 {
            h.varp(player, FENKENSTRAIN_VARP, 3, true)?;
        }
        if api::get_quest_stage(h, player, self.definition.quest)? >= 8 {
            h.varp(player, FENKENSTRAIN_VARP, 8, true)?;
        }
        Ok(())
    }
}
