//! What The Dig Site's Kotlin dialogues (the examiner, the students, Doug
//! Deeping, the workmen, the panning guide, the expert's item file) share:
//! their ContentAPI quest calls, attribute reads and item calls over the
//! shared services. Nothing here is a service of its own; the builder's
//! Kotlin defaults are Desert Treasure's [`Chain`](crate::world::content::desert::dt::Chain).
use crate::world::{
    content::{
        self,
        digsite::the_dig_site::THE_DIG_SITE,
        everyday::Attr,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{self as d, NodeHandle, Result},
    dialogue_dsl::builder::Builder,
};

/// `Items.TROWEL_676`.
pub const TROWEL: i32 = 676;

/// ContentAPI `getQuestStage(player, Quests.THE_DIG_SITE)`.
pub fn stage<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<i32> {
    quest_value(host, p, THE_DIG_SITE, QuestCall::ApiStage)
}

/// ContentAPI `setQuestStage(player, Quests.THE_DIG_SITE, stage)`.
pub fn set_stage<H: content::Host>(host: &mut H, p: &NodeHandle, to: i32) -> Result<()> {
    quest_value(host, p, THE_DIG_SITE, QuestCall::ApiSetStage(to))?;
    Ok(())
}

/// `if (getQuestStage(player, THE_DIG_SITE) == from) setQuestStage(player, THE_DIG_SITE, to)`.
pub fn advance<H: content::Host>(host: &mut H, p: &NodeHandle, from: i32, to: i32) -> Result<()> {
    if stage(host, p)? == from {
        set_stage(host, p, to)?;
    }
    Ok(())
}

/// ContentAPI `finishQuest(player, Quests.THE_DIG_SITE)`.
pub fn finish<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<()> {
    quest_value(host, p, THE_DIG_SITE, QuestCall::ApiFinish)?;
    Ok(())
}

/// ContentAPI `getAttribute(player, key, false)`.
pub fn attr<H: content::Host>(host: &mut H, p: &NodeHandle, key: &str) -> Result<bool> {
    match host.api_get_attribute(p, key, Some(Attr::Bool(false)))? {
        Some(Attr::Bool(v)) => Ok(v),
        Some(_) => Err(d::Error::Cast),
        None => Err(d::Error::Null),
    }
}

/// ContentAPI `getAttribute(player, key, default)` with an Integer default.
pub fn attr_int<H: content::Host>(
    host: &mut H,
    p: &NodeHandle,
    key: &str,
    default: i32,
) -> Result<i32> {
    match host.api_get_attribute(p, key, Some(Attr::Int(default)))? {
        Some(Attr::Int(v)) => Ok(v),
        Some(_) => Err(d::Error::Cast),
        None => Err(d::Error::Null),
    }
}

/// ContentAPI `setAttribute(player, key, true)`.
pub fn set_true<H: content::Host>(host: &mut H, p: &NodeHandle, key: &str) -> Result<()> {
    host.api_set_attribute(p, key, Attr::Bool(true))
}

/// ContentAPI `inInventory(player, id)`.
pub fn held<H: content::Host>(host: &mut H, p: &NodeHandle, id: i32) -> Result<bool> {
    content::Services::api_in_inventory(host, p, id, 1)
}

/// ContentAPI `addItemOrDrop(player, id)`.
pub fn give<H: content::Host>(host: &mut H, p: &NodeHandle, id: i32) -> Result<()> {
    content::Services::api_add_item_or_drop(host, p, id, 1)
}

/// ContentAPI `removeItem(player, id)` from the inventory.
pub fn take<H: content::Host>(host: &mut H, p: &NodeHandle, id: i32) -> Result<bool> {
    content::Services::api_remove_item(
        host,
        p,
        content::ItemArg::Id(id),
        content::ApiContainer::Inventory,
    )
}

/// `openInterface(player, id)` then `setInterfaceText(player, player.username, id, 5)`: a certificate (the
/// ContentAPI's `sendString` on the player's dispatch).
pub fn certificate<H: content::Host>(host: &mut H, p: &NodeHandle, id: i32) -> Result<()> {
    content::Services::api_open_interface(host, p, id)?;
    let name = d::Host::username(host, p)?.ok_or(d::Error::Null)?;
    let dispatch = d::Host::dispatch(host, p)?;
    d::Host::send_string(host, dispatch, Some(name), id, 5)
}

/// `b.onQuestStages(Quests.THE_DIG_SITE, *stages)`: DialogueBuilder's
/// `onPredicate { player.questRepository.getStage(name) in stages }`, the
/// repository read going through the quest service.
pub fn on_stages<H: content::Host>(b: &mut Builder<H>, stages: &'static [i32]) -> Builder<H> {
    b.on_predicate(move |host, player| {
        let stage = quest_value(host, player, THE_DIG_SITE, QuestCall::RepositoryStage)?;
        Ok(stages.contains(&stage))
    })
}

/// `b.onPredicate { getQuestStage(player, THE_DIG_SITE) == stage && getAttribute(player, key, false) }`.
pub fn on_stage_with<H: content::Host>(
    b: &mut Builder<H>,
    stage_is: i32,
    key: &'static str,
) -> Builder<H> {
    b.on_predicate(move |host, p| Ok(stage(host, p)? == stage_is && attr(host, p, key)?))
}
