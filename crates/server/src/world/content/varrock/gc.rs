//! The calls Gertrude's Cat's Java dialogues (Gertrude, Shilop, Wilough)
//! make on their own fields and on the quest, shared by those ports. Each is
//! the dialogue library's body or a shared service; nothing here is a
//! service of its own.
use crate::world::{
    content::{
        self, Container,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{self as d, Error, FacialExpression, NodeHandle, Plugin, Result},
};

/// `Quests.GERTRUDES_CAT`.
pub const GERTRUDES_CAT: &str = "GERTRUDES_CAT";

pub fn lines(l: &[&str]) -> d::Lines {
    content::java_plugin::lines(l)
}
/// `interpreter.sendDialogues(npc, expression, ...)`, the plugin's `npc`
/// field speaking.
pub fn npc<H: content::Host>(
    host: &mut H,
    this: &Plugin<H>,
    x: Option<FacialExpression>,
    l: &[&str],
) -> Result<()> {
    content::java_plugin::npc(host, this, x, &lines(l))
}
/// `interpreter.sendDialogues(player, expression, ...)`.
pub fn say<H: content::Host>(
    host: &mut H,
    this: &Plugin<H>,
    x: Option<FacialExpression>,
    l: &[&str],
) -> Result<()> {
    content::java_plugin::player(host, this, x, &lines(l))
}
/// `interpreter.sendDialogues(int npcId, expression, ...)`: an NPC id
/// speaking (`sendDialogues(id, expression.getAnimationId(), false, ...)`).
pub fn npc_id<H: content::Host>(
    host: &mut H,
    this: &Plugin<H>,
    id: i32,
    x: Option<FacialExpression>,
    l: &[&str],
) -> Result<()> {
    let interpreter = this.interpreter().ok_or(Error::Null)?;
    let expression = FacialExpression::or_unset(x);
    interpreter.send_dialogues(host, id, expression, false, &lines(l))?;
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
/// `quest.<call>` of `getQuest(Quests.GERTRUDES_CAT)` (a null quest fails
/// the call).
pub fn quest<H: content::Host>(host: &mut H, p: &NodeHandle, call: QuestCall) -> Result<i32> {
    quest_value(host, p, GERTRUDES_CAT, call)
}
/// `quest.getStage(player)`.
pub fn stage<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<i32> {
    quest(host, p, QuestCall::Stage)
}
/// A static `Item` field of the class.
pub fn item<H: content::Host>(host: &mut H, id: i32, amount: i32) -> Result<H::Item> {
    host.constant_item(id, amount)
}
/// `player.getInventory().remove(item)` of an item.
pub fn remove<H: content::Host>(host: &mut H, p: &NodeHandle, item: &H::Item) -> Result<bool> {
    content::Services::container_remove(host, p, Container::Inventory, item)
}
/// `player.getInventory().add(item)` of an item.
pub fn add<H: content::Host>(host: &mut H, p: &NodeHandle, item: &H::Item) -> Result<bool> {
    content::Services::container_add(host, p, Container::Inventory, item)
}
/// `player.getPacketDispatch().sendMessage(text)`.
pub fn dispatch_message<H: content::Host>(host: &mut H, p: &NodeHandle, text: &str) -> Result<()> {
    content::lumbridge::tutors::dispatch_message(host, p, text)
}
/// `new Item(id)` in a method body (recorded `newItem`).
pub fn new_item<H: content::Host>(host: &mut H, id: i32) -> Result<H::Item> {
    crate::world::dialogue_dsl::Host::new_item_amount(host, id, 1)
}
/// `final Quest quest = player.getQuestRepository().getQuest(...)` kept for
/// later reads: a null quest is not an error until one of them.
pub fn quest_get<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<()> {
    content::lumbridge::rune_mysteries::Host::rune_quest(host, p, GERTRUDES_CAT, QuestCall::Get)?;
    Ok(())
}
