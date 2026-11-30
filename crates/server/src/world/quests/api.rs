//! ContentAPI's quest functions (core/api/ContentAPI.kt): getQuestPoints,
//! getQuestStage, setQuestStage, isQuestInProgress, isQuestStarted,
//! isQuestComplete, getQuest, startQuest, finishQuest, both hasRequirement
//! overloads and requireQuest. A quest is named by its `Quests` ordinal.
use super::requirements::{self, Requirement};
use super::{Error, Host, Player, Quest, Result, quest_name, repository, table};
use std::sync::Arc;

/// `getQuestPoints(player)`.
pub fn get_quest_points(h: &mut dyn Host, player: Player) -> Result<i32> {
    repository::points(h, player)
}

/// `getQuestStage(player, quest)`: 0 for an unregistered quest.
pub fn get_quest_stage(h: &mut dyn Host, player: Player, quest: i32) -> Result<i32> {
    repository::stage_of(h, player, quest)
}

/// `setQuestStage(player, quest, stage)`: `QUESTS[quest]!!` (an
/// unregistered quest throws), the monotonic setStage, then the tab.
pub fn set_quest_stage(h: &mut dyn Host, player: Player, quest: i32, stage: i32) -> Result<()> {
    let object = repository::get_quest(h, quest).ok_or(Error::Null)?;
    repository::set_stage(h, player, object.definition(), stage)?;
    repository::syncronize_tab(h, player)
}

/// `isQuestInProgress(player, quest, startStage, endStage)`: inclusive.
pub fn is_quest_in_progress(
    h: &mut dyn Host,
    player: Player,
    quest: i32,
    start: i32,
    end: i32,
) -> Result<bool> {
    let stage = repository::stage_of(h, player, quest)?;
    Ok((start..=end).contains(&stage))
}

/// `isQuestStarted(player, quest)`.
pub fn is_quest_started(h: &mut dyn Host, player: Player, quest: i32) -> Result<bool> {
    Ok(get_quest_stage(h, player, quest)? > 0)
}

/// `isQuestComplete(player, quest)`: the stage equal to 100 (not `>=`).
pub fn is_quest_complete(h: &mut dyn Host, player: Player, quest: i32) -> Result<bool> {
    Ok(repository::stage_of(h, player, quest)? == 100)
}

/// `getQuest(player, quest)`: the registered object; Kotlin's non-null
/// return type fails on an unregistered quest.
pub fn get_quest(h: &mut dyn Host, _player: Player, quest: i32) -> Result<Arc<dyn Quest>> {
    repository::get_quest(h, quest).ok_or(Error::Null)
}

/// `startQuest(player, quest)`: `hasRequirements`, then `start`.
pub fn start_quest(h: &mut dyn Host, player: Player, quest: i32) -> Result<bool> {
    let object = repository::get_quest(h, quest).ok_or(Error::Null)?;
    if !object.has_requirements(h, player)? {
        return Ok(false);
    }
    object.start(h, player)?;
    Ok(true)
}

/// `finishQuest(player, quest)`.
pub fn finish_quest(h: &mut dyn Host, player: Player, quest: i32) -> Result<()> {
    let object = repository::get_quest(h, quest).ok_or(Error::Null)?;
    object.finish(h, player)
}

/// `hasRequirement(player, req: QuestReq, message)`: the requirement, then
/// the quest points its unmet requirements add up to (capped at what the
/// registry offers), then the messages.
pub fn has_requirement_req(
    h: &mut dyn Host,
    player: Player,
    req: &Requirement,
    message: bool,
) -> Result<bool> {
    let Requirement::Quest { requirement, .. } = *req else {
        return Err(Error::Cast);
    };
    let (mut is_met, unmet) = requirements::evaluate(h, player, req)?;
    let mut messages = Vec::new();
    let (mut soft, mut hard) = (0i32, 0i32);
    for unmet in &unmet {
        match *unmet {
            Requirement::QpCumulative(amount) => soft = soft.wrapping_add(amount),
            Requirement::Qp(amount) if amount > hard => hard = amount,
            _ => {}
        }
    }
    let needed = soft.max(hard).min(repository::available_points(h));
    is_met = is_met && needed <= repository::points(h, player)?;
    if is_met {
        return Ok(true);
    }
    match unmet.first() {
        Some(Requirement::Quest {
            requirement: first, ..
        }) if unmet.len() == 2 => {
            messages.push(format!(
                "This requires completion of {} to access.",
                name_of(*first)
            ));
        }
        _ => {
            messages.push(format!(
                "You need the pre-reqs for {} to access this.",
                name_of(requirement)
            ));
            messages.push("Please check the page in your quest journal for more info.".into());
        }
    }
    if message {
        for text in &messages {
            h.api_message(player, text)?;
        }
    }
    Ok(false)
}

fn name_of(requirement: usize) -> &'static str {
    let constant = requirements::row(requirement).1;
    quest_name(super::quest_ordinal(constant).expect("Quests constant"))
}

/// `hasRequirement(player, quest: Quests, message)`: the first
/// `QuestRequirements` entry for the quest; none answers false.
pub fn has_requirement(
    h: &mut dyn Host,
    player: Player,
    quest: i32,
    message: bool,
) -> Result<bool> {
    let constant = table::QUESTS[quest as usize].0;
    let Some(row) = table::REQUIREMENTS
        .iter()
        .position(|(_, q, _)| *q == constant)
    else {
        return Ok(false);
    };
    has_requirement_req(h, player, &requirements::quest_req(row), message)
}

/// `requireQuest(player, quest, message)`.
pub fn require_quest(h: &mut dyn Host, player: Player, quest: i32, message: &str) -> Result<bool> {
    if !is_quest_complete(h, player, quest)? {
        h.api_message(
            player,
            &format!(
                "You must have completed the {} quest {message}",
                quest_name(quest)
            ),
        )?;
        return Ok(false);
    }
    Ok(true)
}
