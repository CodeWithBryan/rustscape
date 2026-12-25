//! What the Fremennik Trials councillors' dialogue ports share (no port of its own): the original's line senders,
//! its attribute reads and the quest calls, each as the original Kotlin spells them (docs/fremennik-trials.md).
use crate::world::{
    content::{
        self, Attr,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{self as d, Error, FacialExpression as F, NodeHandle, Plugin, Result},
};

/// The quest's `Quests` constant.
pub const TRIALS: &str = "THE_FREMENNIK_TRIALS";

pub fn player_of<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(Error::Null)
}
/// `npcl(expression, message)`.
pub fn npcl<H: content::Host>(host: &mut H, this: &Plugin<H>, x: F, msg: &str) -> Result<()> {
    this.npcl(host, Some(x), Some(&d::text(msg))).map(drop)
}
/// `playerl(expression, message)`.
pub fn playerl<H: content::Host>(host: &mut H, this: &Plugin<H>, x: F, msg: &str) -> Result<()> {
    this.playerl(host, Some(x), Some(&d::text(msg))).map(drop)
}
/// `npc(String... messages)`.
pub fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.npc_lines(host, &content::java_plugin::lines(l))
        .map(drop)
}
/// `npc(expression, String... messages)`.
pub fn npc_x<H: content::Host>(host: &mut H, this: &Plugin<H>, x: F, l: &[&str]) -> Result<()> {
    this.npc_expr(host, Some(x), &content::java_plugin::lines(l))
        .map(drop)
}
/// `player(String... messages)`.
pub fn player<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.player_lines(host, &content::java_plugin::lines(l))
        .map(drop)
}
/// `player(expression, String... messages)`.
pub fn player_x<H: content::Host>(host: &mut H, this: &Plugin<H>, x: F, l: &[&str]) -> Result<()> {
    this.player_expr(host, Some(x), &content::java_plugin::lines(l))
        .map(drop)
}
/// `options(String... options)`.
pub fn options<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.options(host, &content::java_plugin::lines(l))
        .map(drop)
}
/// `sendDialogue(String... messages)` (the plugin's own).
pub fn dialogue<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.send_dialogue(host, Some(&content::java_plugin::lines(l)))
        .map(drop)
}

/// `getAttribute(key, 0) == n`: the read is cast to Int, so another stored type fails.
pub fn attr_is<H: content::Host>(host: &mut H, p: &NodeHandle, key: &str, n: i32) -> Result<bool> {
    Ok(attr_int(host, p, key)? == n)
}
/// `getAttribute(key, false) == true`: another stored type is unequal.
pub fn attr_true<H: content::Host>(host: &mut H, p: &NodeHandle, key: &str) -> Result<bool> {
    Ok(matches!(
        content::Services::attribute(host, p, key)?,
        Some(Attr::Bool(true))
    ))
}
/// `getAttribute(key, false)!!` (or a Boolean context): a stored non-Boolean fails the cast.
pub fn attr_bool<H: content::Host>(host: &mut H, p: &NodeHandle, key: &str) -> Result<bool> {
    match content::Services::attribute(host, p, key)? {
        None => Ok(false),
        Some(Attr::Bool(b)) => Ok(b),
        Some(_) => Err(Error::Cast),
    }
}
/// `getAttribute(key, default)` read as a String in a template: a stored non-String fails the cast.
pub fn attr_text<H: content::Host>(
    host: &mut H,
    p: &NodeHandle,
    key: &str,
    default: &str,
) -> Result<String> {
    match content::Services::attribute(host, p, key)? {
        None => Ok(default.to_string()),
        Some(Attr::Text(t)) => Ok(t),
        Some(_) => Err(Error::Cast),
    }
}
/// `getAttribute(key, 0)` read as an Int: a stored non-Int fails the cast.
pub fn attr_int<H: content::Host>(host: &mut H, p: &NodeHandle, key: &str) -> Result<i32> {
    match content::Services::attribute(host, p, key)? {
        None => Ok(0),
        Some(Attr::Int(n)) => Ok(n),
        Some(_) => Err(Error::Cast),
    }
}
/// `setAttribute(key, true)` (a `/save:` key as written).
pub fn set_true<H: content::Host>(host: &mut H, p: &NodeHandle, key: &str) -> Result<()> {
    content::Services::put_attribute(host, p, key, Attr::Bool(true))
}
/// `player.removeAttribute(key)`.
pub fn remove<H: content::Host>(host: &mut H, p: &NodeHandle, key: &str) -> Result<()> {
    content::Services::remove_attribute_key(host, p, key)
}
/// `setAttribute("/save:fremtrials:<who>-vote", true)` then
/// `setAttribute("/save:fremtrials:votes", getAttribute("fremtrials:votes", 0) + 1)`, in that order.
pub fn give_vote<H: content::Host>(host: &mut H, p: &NodeHandle, vote: &str) -> Result<()> {
    set_true(host, p, vote)?;
    count_vote(host, p)
}
/// `setAttribute("/save:fremtrials:votes", getAttribute("fremtrials:votes", 0) + 1)`.
pub fn count_vote<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<()> {
    let votes = attr_int(host, p, "fremtrials:votes")?;
    content::Services::put_attribute(
        host,
        p,
        "/save:fremtrials:votes",
        Attr::Int(votes.wrapping_add(1)),
    )
}
/// `player?.incrementAttribute(key, 1)`: the GameAttributes object's read and write.
pub fn increment<H: content::Host>(host: &mut H, p: &NodeHandle, key: &str) -> Result<()> {
    let steps = host.pip_game_attribute_int(p, key, 0)?;
    host.pip_game_set_attribute_int(p, key, steps.wrapping_add(1))
}
/// ContentAPI `getQuestStage(player, THE_FREMENNIK_TRIALS)`.
pub fn api_stage<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<i32> {
    quest_value(host, p, TRIALS, QuestCall::ApiStage)
}
/// `questRepository.getStage(THE_FREMENNIK_TRIALS)`.
pub fn repo_stage<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<i32> {
    quest_value(host, p, TRIALS, QuestCall::RepositoryStage)
}
/// `questRepository.isComplete(THE_FREMENNIK_TRIALS)`.
pub fn complete<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<bool> {
    Ok(quest_value(host, p, TRIALS, QuestCall::RepositoryIsComplete)? != 0)
}
/// `inventory.contains(id, 1)`.
pub fn holds<H: content::Host>(host: &mut H, p: &NodeHandle, id: i32) -> Result<bool> {
    content::Services::container_contains(host, p, content::Container::Inventory, id, 1)
}
/// ContentAPI `removeItem(player, id)` (the inventory).
pub fn api_remove<H: content::Host>(host: &mut H, p: &NodeHandle, id: i32) -> Result<bool> {
    content::Services::api_remove_item(
        host,
        p,
        content::ItemArg::Id(id),
        content::ApiContainer::Inventory,
    )
}
/// ContentAPI `addItem(player, id)` (one, the inventory).
pub fn api_add<H: content::Host>(host: &mut H, p: &NodeHandle, id: i32) -> Result<bool> {
    content::Services::api_add_item(host, p, id, 1, content::ApiContainer::Inventory)
}
/// `inventory.add(Item(id))`.
pub fn inv_add<H: content::Host>(host: &mut H, p: &NodeHandle, id: i32) -> Result<bool> {
    let item = d::Host::new_item(host, id)?;
    content::Services::container_add(host, p, content::Container::Inventory, &item)
}
/// `inventory.remove(Item(id))`.
pub fn inv_remove<H: content::Host>(host: &mut H, p: &NodeHandle, id: i32) -> Result<bool> {
    let item = d::Host::new_item(host, id)?;
    content::Services::container_remove(host, p, content::Container::Inventory, &item)
}
/// `"${getAttribute(key, default)}"` read straight into a string template: no cast, the stored value's
/// `toString()`.
pub fn attr_show<H: content::Host>(
    host: &mut H,
    p: &NodeHandle,
    key: &str,
    default: &str,
) -> Result<String> {
    Ok(match content::Services::attribute(host, p, key)? {
        None => default.to_string(),
        Some(Attr::Text(t)) => t,
        Some(Attr::Int(n)) => n.to_string(),
        Some(Attr::Long(n)) => n.to_string(),
        Some(Attr::Bool(b)) => b.to_string(),
    })
}

/// One line of the original's script: `npc(...)`, `player(...)`, `npcl(x, ...)` or `playerl(x, ...)`.
pub enum Say {
    N(&'static [&'static str]),
    Nx(F, &'static [&'static str]),
    P(&'static [&'static str]),
    Px(F, &'static [&'static str]),
    Nl(F, &'static str),
    Pl(F, &'static str),
}

/// Sends one scripted line.
pub fn say<H: content::Host>(host: &mut H, this: &Plugin<H>, line: &Say) -> Result<()> {
    match line {
        Say::N(l) => npc(host, this, l),
        Say::Nx(x, l) => npc_x(host, this, *x, l),
        Say::P(l) => player(host, this, l),
        Say::Px(x, l) => player_x(host, this, *x, l),
        Say::Nl(x, l) => npcl(host, this, *x, l),
        Say::Pl(x, l) => playerl(host, this, *x, l),
    }
}

/// A run of scripted stages: `stage -> line.also { stage = next }`. Answers whether `stage` is in the script.
pub fn script<H: content::Host>(
    host: &mut H,
    this: &Plugin<H>,
    stage: i32,
    lines: &[(i32, Say, i32)],
) -> Result<bool> {
    match lines.iter().find(|(s, _, _)| *s == stage) {
        Some((_, line, next)) => {
            say(host, this, line)?;
            this.set_stage(*next);
            Ok(true)
        }
        None => Ok(false),
    }
}
