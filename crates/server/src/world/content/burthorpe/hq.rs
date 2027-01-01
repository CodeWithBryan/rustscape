//! What Heroes' Quest's Kotlin dialogues (Achietties, Katrine's and Straven's files, Grubor, Garv, Grip, Trobert,
//! Alfonse, Charlie the cook and Gerrant) share: the quest calls they make through ContentAPI and the `HeroesQuest`
//! companion functions over the shared services. Nothing here is a service of its own.
use super::heroes_quest::{self as q, HEROES_QUEST};
use crate::world::{
    content::{
        self,
        burthorpe::files as f,
        everyday::{ApiContainer, ItemArg},
        lumbridge::rune_mysteries::{QuestCall, quest_value},
        varrock::arrav as a,
    },
    dialogue::{NodeHandle, Result},
    dialogue_dsl::builder::Builder,
};

/// ContentAPI `getQuestStage(player, Quests.HEROES_QUEST)`.
pub fn stage<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<i32> {
    quest_value(host, p, HEROES_QUEST, QuestCall::ApiStage)
}

/// `if (getQuestStage(player, HEROES_QUEST) == from) setQuestStage(player, HEROES_QUEST, to)`.
pub fn advance<H: content::Host>(host: &mut H, p: &NodeHandle, from: i32, to: i32) -> Result<()> {
    if stage(host, p)? == from {
        quest_value(host, p, HEROES_QUEST, QuestCall::ApiSetStage(to))?;
    }
    Ok(())
}

/// ContentAPI `finishQuest(player, Quests.HEROES_QUEST)`.
pub fn finish<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<()> {
    quest_value(host, p, HEROES_QUEST, QuestCall::ApiFinish)?;
    Ok(())
}

/// `HeroesQuest.isPhoenix(player)` (ShieldofArrav's `getAttribute("phoenix-gang", false)`).
pub fn is_phoenix<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<bool> {
    a::is_phoenix(host, p)
}

/// `HeroesQuest.isBlackArm(player)` (ShieldofArrav's `getAttribute("black-arm-gang", false)`).
pub fn is_black_arm<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<bool> {
    a::is_black_arm(host, p)
}

/// `HeroesQuest.hasRequirements(player)`: every element of the array is evaluated (the four levels, the four quests,
/// the points), then `all`.
pub fn has_requirements<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<bool> {
    let mut all = true;
    for (_, skill, level) in q::REQUIRED_SKILLS {
        all &= host.static_level(p, skill)? >= level;
    }
    for (_, quest) in q::REQUIRED_QUESTS {
        all &= quest_value(host, p, quest, QuestCall::ApiIsComplete)? != 0;
    }
    all &= quest_value(host, p, HEROES_QUEST, QuestCall::RepositoryPoints)? >= 55;
    Ok(all)
}

/// `HeroesQuest.allItemsInInventory(player)`: the feather, the eel, then the armband (`&&`).
pub fn all_items_in_inventory<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<bool> {
    for id in [q::FIRE_FEATHER, q::LAVA_EEL, q::THIEVES_ARMBAND] {
        if !f::held(host, p, id, 1)? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// ContentAPI `inInventory(player, id)` as a branch value (1 or 0).
pub fn holds<H: content::Host>(host: &mut H, p: &NodeHandle, id: i32) -> Result<i32> {
    Ok(i32::from(f::held(host, p, id, 1)?))
}

/// ContentAPI `removeItem(player, id)` from the inventory.
pub fn remove<H: content::Host>(host: &mut H, p: &NodeHandle, id: i32) -> Result<bool> {
    host.api_remove_item(p, ItemArg::Id(id), ApiContainer::Inventory)
}

/// ContentAPI `getAttribute(player, key, false)` (the key with its "/save:" prefix, as the source passes it).
pub fn attr<H: content::Host>(host: &mut H, p: &NodeHandle, key: &str) -> Result<bool> {
    crate::world::content::desert::dt::attr_bool(host, p, key, false)
}

/// ContentAPI `setAttribute(player, key, true)`.
pub fn set_attr<H: content::Host>(host: &mut H, p: &NodeHandle, key: &str) -> Result<()> {
    host.api_set_attribute(p, key, content::everyday::Attr::Bool(true))
}

/// `b.onQuestStages(Quests.HEROES_QUEST, *stages)`: DialogueBuilder's
/// `onPredicate { player.questRepository.getStage(name) in stages }`, through the quest service.
pub fn on_stages<H: content::Host>(b: &mut Builder<H>, stages: &'static [i32]) -> Builder<H> {
    b.on_predicate(move |host, player| {
        let stage = quest_value(host, player, HEROES_QUEST, QuestCall::RepositoryStage)?;
        Ok(stages.contains(&stage))
    })
}
