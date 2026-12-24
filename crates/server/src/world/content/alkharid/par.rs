//! The calls Prince Ali Rescue's Java dialogues (Hassan, the border guard,
//! Lady Keli, Leela, Joe, Prince Ali, Aggie) make on their own fields and
//! on the quest, shared by those ports. Each is the dialogue library's
//! body or a shared service; nothing here is a service of its own.
use crate::world::{
    content::{
        self, Container,
        alkharid::prince_ali_rescue::PRINCE_ALI_RESCUE,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
        taverley::pikkupstix_dialogue::Host as Ground,
    },
    dialogue::{self as d, Error, FacialExpression as F, NodeHandle, Plugin, Result},
};

pub fn lines(l: &[&str]) -> d::Lines {
    content::java_plugin::lines(l)
}
/// `interpreter.sendDialogues(npc, expression, ...)`.
pub fn npc<H: content::Host>(
    host: &mut H,
    this: &Plugin<H>,
    x: Option<F>,
    l: &[&str],
) -> Result<()> {
    content::java_plugin::npc(host, this, x, &lines(l))
}
/// `interpreter.sendDialogues(player, expression, ...)`.
pub fn say<H: content::Host>(
    host: &mut H,
    this: &Plugin<H>,
    x: Option<F>,
    l: &[&str],
) -> Result<()> {
    content::java_plugin::player(host, this, x, &lines(l))
}
/// DialoguePlugin's `npc(String...)`.
pub fn npc_plain<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.npc_lines(host, &lines(l))?;
    Ok(())
}
/// DialoguePlugin's `player(String...)`.
pub fn say_plain<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.player_lines(host, &lines(l))?;
    Ok(())
}
/// DialoguePlugin's `options(String...)`.
pub fn options<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.options(host, &lines(l))?;
    Ok(())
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
pub fn player_of<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(Error::Null)
}
/// `quest.<call>` of `getQuest(Quests.PRINCE_ALI_RESCUE)` (a null quest
/// fails the call).
pub fn quest<H: content::Host>(host: &mut H, p: &NodeHandle, call: QuestCall) -> Result<i32> {
    quest_value(host, p, PRINCE_ALI_RESCUE, call)
}
/// `quest.getStage(player)`.
pub fn stage<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<i32> {
    quest(host, p, QuestCall::Stage)
}
/// A static `Item` field of the class.
pub fn item<H: content::Host>(host: &mut H, id: i32, amount: i32) -> Result<H::Item> {
    host.constant_item(id, amount)
}
/// `container.containsItem(item)` of a static item.
pub fn holds<H: content::Host>(
    host: &mut H,
    p: &NodeHandle,
    c: Container,
    id: i32,
    amount: i32,
) -> Result<bool> {
    let item = item(host, id, amount)?;
    content::Services::container_contains_item(host, p, c, &item)
}
/// `player.getInventory().contains(id, amount)`.
pub fn contains<H: content::Host>(
    host: &mut H,
    p: &NodeHandle,
    id: i32,
    amount: i32,
) -> Result<bool> {
    content::Services::container_contains(host, p, Container::Inventory, id, amount)
}
/// `player.getInventory().remove(item)` of an item.
pub fn remove<H: content::Host>(host: &mut H, p: &NodeHandle, item: &H::Item) -> Result<bool> {
    content::Services::container_remove(host, p, Container::Inventory, item)
}
/// `player.getInventory().add(item)` of an item.
pub fn add<H: content::Host>(host: &mut H, p: &NodeHandle, item: &H::Item) -> Result<bool> {
    content::Services::container_add(host, p, Container::Inventory, item)
}
/// `if (!player.getInventory().add(item)) GroundItemManager.create(item,
/// player)`.
pub fn give<H: content::Host>(host: &mut H, p: &NodeHandle, item: &H::Item) -> Result<()> {
    if !add(host, p, item)? {
        Ground::ground_create_player(host, p, item)?;
    }
    Ok(())
}
/// `player.getPacketDispatch().sendMessage(text)`.
pub fn dispatch_message<H: content::Host>(host: &mut H, p: &NodeHandle, text: &str) -> Result<()> {
    content::lumbridge::tutors::dispatch_message(host, p, text)
}
/// `new Item(id, amount)` in a method body (recorded `newItem`).
pub fn new_item<H: content::Host>(host: &mut H, id: i32, amount: i32) -> Result<H::Item> {
    crate::world::dialogue_dsl::Host::new_item_amount(host, id, amount)
}
/// `player.getAttribute(key, default)` with a Boolean default (another
/// stored type fails at its unboxing).
pub fn attr_bool<H: content::Host>(
    host: &mut H,
    p: &NodeHandle,
    key: &str,
    default: bool,
) -> Result<bool> {
    match content::Services::attribute(host, p, key)? {
        None => Ok(default),
        Some(content::Attr::Bool(v)) => Ok(v),
        Some(_) => Err(Error::Cast),
    }
}
/// `player.getAttribute(key, default)` with an Integer default.
pub fn attr_int<H: content::Host>(
    host: &mut H,
    p: &NodeHandle,
    key: &str,
    default: i32,
) -> Result<i32> {
    match content::Services::attribute(host, p, key)? {
        None => Ok(default),
        Some(content::Attr::Int(v)) => Ok(v),
        Some(_) => Err(Error::Cast),
    }
}
