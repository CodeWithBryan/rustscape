//! The calls the Shield of Arrav dialogues (Straven, Katrine, the
//! Weaponsmaster, Charlie the Tramp, Jonny the Beard, Baraek) make on their
//! own fields, on the quest and on ShieldofArrav's statics, shared by those
//! ports. Each is the dialogue library's body or a shared service; nothing
//! here is a service of its own.
use super::shield_of_arrav as soa;
use crate::world::{
    content::{
        self, Attr, Container,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{self as d, Error, FacialExpression, NodeHandle, Plugin, Result},
};

pub use soa::SHIELD_OF_ARRAV;
/// `Quests.HEROES_QUEST`.
pub const HEROES_QUEST: &str = "HEROES_QUEST";

pub fn lines(l: &[&str]) -> d::Lines {
    content::java_plugin::lines(l)
}
pub fn player_of<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(Error::Null)
}
/// DialoguePlugin's `npc(messages...)`.
pub fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.npc_lines(host, &lines(l))?;
    Ok(())
}
/// DialoguePlugin's `player(messages...)`.
pub fn say<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.player_lines(host, &lines(l))?;
    Ok(())
}
/// DialoguePlugin's `options(options...)`.
pub fn options<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.options(host, &lines(l))?;
    Ok(())
}
/// `interpreter.sendDialogues(npc, expression, ...)`.
pub fn npc_x<H: content::Host>(
    host: &mut H,
    this: &Plugin<H>,
    x: FacialExpression,
    l: &[&str],
) -> Result<()> {
    content::java_plugin::npc(host, this, Some(x), &lines(l))
}
/// `interpreter.sendDialogues(player, expression, ...)`.
pub fn say_x<H: content::Host>(
    host: &mut H,
    this: &Plugin<H>,
    x: FacialExpression,
    l: &[&str],
) -> Result<()> {
    content::java_plugin::player(host, this, Some(x), &lines(l))
}
/// `interpreter.sendOptions("Select an Option", ...)`.
pub fn select<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    content::java_plugin::options(host, this, "Select an Option", l)
}
/// `interpreter.sendDialogue(String...)`.
pub fn message<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.send_dialogue(host, Some(&lines(l)))?;
    Ok(())
}
/// `interpreter.sendItemMessage(id, message)`.
pub fn item_message<H: content::Host>(
    host: &mut H,
    this: &Plugin<H>,
    id: i32,
    text: &str,
) -> Result<()> {
    content::java_plugin::item(host, this, id, text)
}
/// `player.getPacketDispatch().sendMessage(text)`.
pub fn dispatch_message<H: content::Host>(host: &mut H, p: &NodeHandle, text: &str) -> Result<()> {
    content::lumbridge::tutors::dispatch_message(host, p, text)
}

/// `quest.<call>` of `getQuest(Quests.SHIELD_OF_ARRAV)`.
pub fn quest<H: content::Host>(host: &mut H, p: &NodeHandle, call: QuestCall) -> Result<i32> {
    quest_value(host, p, SHIELD_OF_ARRAV, call)
}
/// `quest.getStage(player)`.
pub fn stage<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<i32> {
    quest(host, p, QuestCall::Stage)
}
/// `getQuest(Quests.HEROES_QUEST).getStage(player)`.
pub fn heroes_stage<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<i32> {
    quest_value(host, p, HEROES_QUEST, QuestCall::Get)?;
    quest_value(host, p, HEROES_QUEST, QuestCall::Stage)
}

/// `player.getAttribute(key, false)`, as ShieldofArrav's statics read it.
pub fn flag<H: content::Host>(host: &mut H, p: &NodeHandle, key: &str) -> Result<bool> {
    match content::Services::attribute(host, p, key)? {
        None => Ok(false),
        Some(Attr::Bool(v)) => Ok(v),
        Some(_) => Err(Error::Cast),
    }
}
/// `ShieldofArrav.isPhoenix(player)`.
pub fn is_phoenix<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<bool> {
    flag(host, p, soa::PHOENIX_GANG)
}
/// `ShieldofArrav.isBlackArm(player)`.
pub fn is_black_arm<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<bool> {
    flag(host, p, soa::BLACK_ARM_GANG)
}
/// `ShieldofArrav.isPhoenixMission(player)`.
pub fn is_phoenix_mission<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<bool> {
    flag(host, p, soa::PHOENIX_MISSION)
}
/// `ShieldofArrav.isBlackArmMission(player)`.
pub fn is_black_arm_mission<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<bool> {
    flag(host, p, soa::BLACKARM_MISSION)
}
/// `player.setAttribute("/save:" + key, true)` (ShieldofArrav's setters).
pub fn set_flag<H: content::Host>(host: &mut H, p: &NodeHandle, key: &str) -> Result<()> {
    content::Services::put_attribute(host, p, &format!("/save:{key}"), Attr::Bool(true))
}

/// A static `Item` constant (`ShieldofArrav.KEY`, ...).
pub fn constant<H: content::Host>(host: &mut H, id: i32, amount: i32) -> Result<H::Item> {
    content::lumbridge::tutors::Host::constant_item(host, id, amount)
}
/// `player.getInventory().containsItem(item)` of a constant.
pub fn holds<H: content::Host>(host: &mut H, p: &NodeHandle, id: i32, amount: i32) -> Result<bool> {
    let item = constant(host, id, amount)?;
    content::Services::container_contains_item(host, p, Container::Inventory, &item)
}
/// `player.getBank().containsItem(item)` of a constant.
pub fn banks<H: content::Host>(host: &mut H, p: &NodeHandle, id: i32, amount: i32) -> Result<bool> {
    let item = constant(host, id, amount)?;
    content::Services::container_contains_item(host, p, Container::Bank, &item)
}
/// `player.getInventory().remove(item)` of a constant.
pub fn remove<H: content::Host>(
    host: &mut H,
    p: &NodeHandle,
    id: i32,
    amount: i32,
) -> Result<bool> {
    let item = constant(host, id, amount)?;
    content::Services::container_remove(host, p, Container::Inventory, &item)
}
/// `player.getInventory().add(item)` of a constant.
pub fn add<H: content::Host>(host: &mut H, p: &NodeHandle, id: i32, amount: i32) -> Result<bool> {
    let item = constant(host, id, amount)?;
    content::Services::container_add(host, p, Container::Inventory, &item)
}
/// `if (!player.getInventory().add(item)) GroundItemManager.create(item,
/// player)` of a constant.
pub fn add_or_drop<H: content::Host>(
    host: &mut H,
    p: &NodeHandle,
    id: i32,
    amount: i32,
) -> Result<()> {
    let item = constant(host, id, amount)?;
    if !content::Services::container_add(host, p, Container::Inventory, &item)? {
        content::taverley::pikkupstix_dialogue::Host::ground_create_player(host, p, &item)?;
    }
    Ok(())
}
/// A second `quest.getStage(player)` of another quest's kept field.
pub fn quest_stage_again<H: content::Host>(host: &mut H, p: &NodeHandle, q: &str) -> Result<i32> {
    quest_value(host, p, q, QuestCall::Stage)
}
/// Kotlin's `npc = args[0] as NPC`: a null argument fails the cast.
pub fn kotlin_npc_arg<H: content::Host>(this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<()> {
    match args.first().ok_or(Error::Index)? {
        d::Arg::Npc(npc) => this.set_npc(Some(npc.clone())),
        d::Arg::Null => return Err(Error::Null),
        _ => return Err(Error::Cast),
    }
    Ok(())
}
