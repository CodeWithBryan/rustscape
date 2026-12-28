//! What Desert Treasure's Kotlin dialogues (the Archaeologist, Terry
//! Balando, the bartender, Eblis, Malak, Ruantun, the trolls, Rasolo,
//! Azzanadra, ...) share: the quest calls they make through ContentAPI, the
//! `DesertTreasure` companion functions over the shared services, and a
//! terser way to write their DialogueBuilder chains. Nothing here is a
//! service of its own.
use crate::world::{
    content::{
        self,
        desert::desert_treasure::{self as q, DESERT_TREASURE},
        everyday::Attr,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{self as d, FacialExpression as F, NodeHandle, Result},
    dialogue_dsl::{builder::Builder, texts},
};

/// ContentAPI `getQuestStage(player, Quests.DESERT_TREASURE)`.
pub fn stage<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<i32> {
    quest_value(host, p, DESERT_TREASURE, QuestCall::ApiStage)
}

/// ContentAPI `setQuestStage(player, Quests.DESERT_TREASURE, stage)`.
pub fn set_stage<H: content::Host>(host: &mut H, p: &NodeHandle, to: i32) -> Result<()> {
    quest_value(host, p, DESERT_TREASURE, QuestCall::ApiSetStage(to))?;
    Ok(())
}

/// `if (getQuestStage(player, questName) == from) setQuestStage(player, questName, to)`.
pub fn advance<H: content::Host>(host: &mut H, p: &NodeHandle, from: i32, to: i32) -> Result<()> {
    if stage(host, p)? == from {
        set_stage(host, p, to)?;
    }
    Ok(())
}

/// ContentAPI `finishQuest(player, Quests.DESERT_TREASURE)`.
pub fn finish<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<()> {
    quest_value(host, p, DESERT_TREASURE, QuestCall::ApiFinish)?;
    Ok(())
}

/// `DesertTreasure.getSubStage(player, attributeName)`:
/// `getAttribute(player, attributeName, 0)`.
pub fn sub_stage<H: content::Host>(host: &mut H, p: &NodeHandle, attribute: &str) -> Result<i32> {
    match host.api_get_attribute(p, attribute, Some(Attr::Int(0)))? {
        Some(Attr::Int(v)) => Ok(v),
        // The original's unchecked cast of a stored value of another type.
        Some(_) => Err(d::Error::Cast),
        None => Err(d::Error::Null),
    }
}

/// `DesertTreasure.setSubStage(player, attributeName, value)`.
pub fn set_sub_stage<H: content::Host>(
    host: &mut H,
    p: &NodeHandle,
    attribute: &str,
    value: i32,
) -> Result<()> {
    host.api_set_attribute(p, attribute, Attr::Int(value))
}

/// ContentAPI `getAttribute(player, key, default)` with a Boolean default.
pub fn attr_bool<H: content::Host>(
    host: &mut H,
    p: &NodeHandle,
    key: &str,
    default: bool,
) -> Result<bool> {
    match host.api_get_attribute(p, key, Some(Attr::Bool(default)))? {
        Some(Attr::Bool(v)) => Ok(v),
        Some(_) => Err(d::Error::Cast),
        None => Err(d::Error::Null),
    }
}

/// `DesertTreasure.completedAllSubstages(player)`: blood, smoke, ice, then
/// shadow, each at 100 (`&&` stops at the first that is not).
pub fn completed_all_substages<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<bool> {
    for attribute in [
        q::ATTR_BLOOD_STAGE,
        q::ATTR_SMOKE_STAGE,
        q::ATTR_ICE_STAGE,
        q::ATTR_SHADOW_STAGE,
    ] {
        if sub_stage(host, p, attribute)? != 100 {
            return Ok(false);
        }
    }
    Ok(true)
}

/// `DesertTreasure.hasRequirements(player)`: every element of the array is
/// evaluated (the four static levels, then the six quests), then `all`.
pub fn has_requirements<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<bool> {
    let mut all = true;
    for (_, skill, level) in q::REQUIRED_SKILLS {
        // `hasLevelStat`: `player.skills.getStaticLevel(skill) >= level`.
        all &= host.static_level(p, skill)? >= level;
    }
    for (_, quest) in q::REQUIRED_QUESTS {
        all &= quest_value(host, p, quest, QuestCall::ApiIsComplete)? != 0;
    }
    Ok(all)
}

/// `b.onQuestStages(Quests.DESERT_TREASURE, *stages)`: DialogueBuilder's
/// `onPredicate { player.questRepository.getStage(name) in stages }`, the
/// repository read going through the quest service (as every other quest
/// call here does) rather than the dialogue library's own quest read.
pub fn on_stages<H: content::Host>(b: &mut Builder<H>, stages: &'static [i32]) -> Builder<H> {
    b.on_predicate(move |host, player| {
        let stage = quest_value(host, player, DESERT_TREASURE, QuestCall::RepositoryStage)?;
        Ok(stages.contains(&stage))
    })
}

/// DialogueBuilder's calls with their Kotlin defaults (`FacialExpression.NEUTRAL`).
pub trait Chain: Sized {
    /// `playerl(value)`.
    fn pl(self, value: &str) -> Result<Self>;
    /// `playerl(expression, value)`.
    fn plx(self, x: F, value: &str) -> Result<Self>;
    /// `npcl(value)`.
    fn nl(self, value: &str) -> Result<Self>;
    /// `npcl(expression, value)`.
    fn nlx(self, x: F, value: &str) -> Result<Self>;
    /// `player(vararg values)`.
    fn p(self, values: &[&str]) -> Result<Self>;
    /// `player(expression, vararg values)`.
    fn px(self, x: F, values: &[&str]) -> Result<Self>;
    /// `npc(vararg values)`.
    fn n(self, values: &[&str]) -> Result<Self>;
    /// `npc(expression, vararg values)`.
    fn nx(self, x: F, values: &[&str]) -> Result<Self>;
    /// `line(vararg values)`.
    fn l(self, values: &[&str]) -> Result<Self>;
}

impl<H: content::Host> Chain for Builder<H> {
    fn pl(self, value: &str) -> Result<Self> {
        self.playerl(F::Neutral, value)
    }
    fn plx(self, x: F, value: &str) -> Result<Self> {
        self.playerl(x, value)
    }
    fn nl(self, value: &str) -> Result<Self> {
        self.npcl(F::Neutral, value)
    }
    fn nlx(self, x: F, value: &str) -> Result<Self> {
        self.npcl(x, value)
    }
    fn p(self, values: &[&str]) -> Result<Self> {
        self.player(F::Neutral, &texts(values))
    }
    fn px(self, x: F, values: &[&str]) -> Result<Self> {
        self.player(x, &texts(values))
    }
    fn n(self, values: &[&str]) -> Result<Self> {
        self.npc(F::Neutral, &texts(values))
    }
    fn nx(self, x: F, values: &[&str]) -> Result<Self> {
        self.npc(x, &texts(values))
    }
    fn l(self, values: &[&str]) -> Result<Self> {
        self.line(&texts(values))
    }
}

/// `openDialogue(player!!, file, npc)` from a DialoguePlugin's `handle`,
/// the file already constructed: a null NPC fails the call site's null
/// check (the Java field passed as Kotlin's non-null `Any`).
pub fn open_file<H: content::Host>(
    host: &mut H,
    this: &d::Plugin<H>,
    file: d::File<H>,
) -> Result<()> {
    use crate::world::dialogue_dsl::{Dialogue, api};
    let p = this.player().ok_or(d::Error::Null)?;
    let npc = this.npc().ok_or(d::Error::Null)?;
    api::open_dialogue(host, &p, &Dialogue::File(file), &[d::Arg::Npc(npc)])?;
    Ok(())
}
