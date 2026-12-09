//! The Dig Site workmen's "steal-from" option (the pinned
//! `content/region/misthalin/digsite/quest/thedigsite/TheDigSiteListeners.kt`:
//! its `on(DIGSITE_WORKMAN_613, 4564, 4565, NPC, "steal-from")` lambda, its
//! two queued scripts and the two workman tables of its companion). The rest
//! of the class (the quest's digging, panning, winches, certificates and
//! searches) is not ported.
//!
//! The lambda calls `ThievingListeners.pickpocketRoll` twice (in the quest's
//! stage 3 and outside it): that is `thieving_pickpocket::pickpocket_roll`,
//! with the two tables named [`WORKMAN`] and [`POST_QUEST`] after the
//! eighteen `Pickpockets` constants. The bodies are functions over [`Host`];
//! every call outside the class is a required method with no default.
use super::{
    drop_tables::WeightedItem,
    thieving_pickpocket::{self as pick, NPC_ANIM, Result},
};

pub const CLASS: &str = "content.region.misthalin.digsite.quest.thedigsite.TheDigSiteListeners";
/// The lambda: the fourth of `defineListeners` (after the three
/// certificates' "look-at").
pub const LAMBDA: &str =
    "content.region.misthalin.digsite.quest.thedigsite.TheDigSiteListeners$defineListeners$4";
pub const WORKMEN: [i32; 3] = [613, 4564, 4565];
pub const OPTION: &str = "steal-from";
/// `Skills.THIEVING`.
pub const THIEVING: i32 = 17;
/// `getStatLevel(player, Skills.THIEVING) < 25`.
pub const LEVEL: i32 = 25;
/// `pickpocketRoll(player, 84.0, 240.0, ...)`.
pub const LOW: f64 = 84.0;
pub const HIGH: f64 = 240.0;
/// The quest stage whose table is the workman's.
pub const QUEST_STAGE: i32 = 3;
pub const ANIMAL_SKULL: i32 = 671;
/// `stun(player, 3)`.
pub const STUN_TICKS: i32 = 3;

/// `workmanPickpocketingTable` and `workmanPostQuestPickpocketingTable`,
/// named as `thieving_pickpocket::Host` names a table: after the
/// `Pickpockets` constants.
pub const WORKMAN: usize = pick::PICKPOCKETS.len();
pub const POST_QUEST: usize = WORKMAN + 1;

const fn e(id: i32, min: i32, max: i32, weight: f64) -> WeightedItem {
    WeightedItem::new(id, min, max, weight, false)
}
/// `workmanPickpocketingTable`'s `create` arguments, in order.
pub const WORKMAN_TABLE: [WeightedItem; 7] = [
    e(670, 1, 1, 3.0),
    e(671, 1, 1, 3.0),
    e(995, 10, 10, 1.0),
    e(954, 1, 1, 1.0),
    e(1925, 1, 1, 1.0),
    e(1059, 1, 1, 1.0),
    e(952, 1, 1, 1.0),
];
/// `workmanPostQuestPickpocketingTable`'s `create` arguments, in order.
pub const POST_QUEST_TABLE: [WeightedItem; 6] = [
    e(670, 1, 1, 3.0),
    e(995, 10, 10, 4.0),
    e(954, 1, 1, 1.0),
    e(1925, 1, 1, 1.0),
    e(1059, 1, 1, 1.0),
    e(952, 1, 1, 1.0),
];

/// The entries of the table [`WORKMAN`] or [`POST_QUEST`] names.
pub fn table(n: usize) -> Option<&'static [WeightedItem]> {
    match n {
        WORKMAN => Some(&WORKMAN_TABLE),
        POST_QUEST => Some(&POST_QUEST_TABLE),
        _ => None,
    }
}

/// What the lambda asks beyond `thieving_pickpocket::Host` (whose
/// `can_roll`, `roll`, `animate_player`, `message`, `npc_face_player`,
/// `npc_face_nothing`, `play_hurt_audio`, `stun`, `manual_hit` and the
/// pickpocketRoll queries it shares).
pub trait Host: pick::Host {
    /// `getStatLevel(player, Skills.THIEVING)`.
    fn static_level(&mut self) -> Result<i32>;
    /// `getQuestStage(player, Quests.THE_DIG_SITE)`.
    fn quest_stage(&mut self) -> Result<i32>;
    /// `sendMessage(player, message)` (ContentAPI's, as against
    /// `player.sendMessage`, which is [`pick::Host::message`]).
    fn send_message(&mut self, message: &str) -> Result<()>;
    /// `ThievingListeners.PICKPOCKET_ANIM.duration`.
    fn pickpocket_duration(&mut self) -> Result<i32>;
    /// `queueScript(player, delay, QueueStrength.NORMAL) { ... }` over the
    /// rolled loot: the script [`script`] runs.
    fn queue_script(&mut self, delay: i32, loot: Vec<(i32, i32)>) -> Result<()>;
    /// `node.asNpc().animator.animate(NPC_ANIM)`.
    fn npc_animator(&mut self, id: i32) -> Result<()>;
    /// `sendChat(node.asNpc(), message)` (`npc`) or `sendChat(player,
    /// message)`.
    fn send_chat(&mut self, npc: bool, message: &str) -> Result<()>;
}

/// The lambda, for one of the workmen.
pub fn steal_from<H: Host>(h: &mut H) -> Result<bool> {
    if h.static_level()? < LEVEL {
        h.message("You need a Thieving level of 25 to do that.")?;
        return Ok(true);
    }
    if !h.can_roll(WORKMAN)? {
        h.message("You don't have enough inventory space to do that.")?;
        return Ok(true);
    }
    h.send_message("You attempt to pick the workman's pocket...")?;
    // The quest's stage 3 rolls the workman's table and the workman says
    // the line; any other stage the post-quest table, and the player says
    // it.
    let in_quest = h.quest_stage()? == QUEST_STAGE;
    let table = if in_quest { WORKMAN } else { POST_QUEST };
    h.animate_player()?;
    match pick::pickpocket_roll(h, LOW, HIGH, table, false)? {
        Some(loot) => {
            let delay = h.pickpocket_duration()?;
            h.queue_script(delay, loot)?;
        }
        None => {
            h.npc_face_player()?;
            h.npc_animator(NPC_ANIM)?;
            h.send_message("You fail to pick the workman's pocket.")?;
            h.send_chat(in_quest, "What do you think you're doing???")?;
            h.send_message("You have been stunned.")?;
            h.play_hurt_audio(20)?;
            h.stun(STUN_TICKS)?;
            h.manual_hit(1)?;
            h.npc_face_nothing()?;
        }
    }
    Ok(true)
}

/// The queued script's calls.
pub trait ScriptHost {
    /// `addItemOrDrop(player, id)` (amount 1).
    fn add_item_or_drop(&mut self, id: i32) -> Result<()>;
    /// `sendItemDialogue(player, id, message)`.
    fn item_dialogue(&mut self, id: i32, message: &str) -> Result<()>;
    /// `sendMessage(player, message)`.
    fn send_message(&mut self, message: &str) -> Result<()>;
    /// `stopExecuting(player)`: its answer.
    fn stop_executing(&mut self) -> Result<bool>;
}

/// Either branch's queued script at `stage`: the first rolled item only,
/// one of it, then the script ends.
pub fn script<H: ScriptHost>(h: &mut H, loot: &[(i32, i32)], stage: i32) -> Result<bool> {
    if stage == 0 {
        match loot.first() {
            Some(&(id, _)) => {
                h.add_item_or_drop(id)?;
                if id == ANIMAL_SKULL {
                    h.item_dialogue(ANIMAL_SKULL, "You steal an animal skull.")?;
                } else {
                    h.send_message("You steal something.")?;
                }
            }
            None => h.send_message("You couldn't steal anything.")?,
        }
    }
    h.stop_executing()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tables_follow_the_pickpockets() {
        assert_eq!(WORKMAN, 18);
        assert_eq!(table(POST_QUEST).unwrap()[1].id, 995);
        assert!(table(0).is_none());
    }
}
