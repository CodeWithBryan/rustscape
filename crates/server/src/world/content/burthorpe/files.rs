//! The Kotlin `DialogueFile` calls the Death Plateau files share (no
//! content of their own): `player`/`npc`/`playerl`/`npcl` with an
//! expression, `stage++` and `Topic(expression, text, stage)`, plus the
//! quest stage reads and writes of ContentAPI (`getQuestStage`,
//! `setQuestStage`) through Rune Mysteries' shared quest service.
use super::death_plateau::DEATH_PLATEAU;
use crate::world::{
    content::{
        self,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{
        self as d, Error, FacialExpression as F, File, NodeHandle, Result, Target, Topic,
        TopicData, text,
    },
};

/// The file's `player!!`.
pub fn player_of<H: content::Host>(this: &File<H>) -> Result<NodeHandle> {
    this.player().ok_or(Error::Null)
}
/// `getQuestStage(player, Quests.DEATH_PLATEAU)`.
pub fn stage_of<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<i32> {
    quest_value(host, p, DEATH_PLATEAU, QuestCall::ApiStage)
}
/// `setQuestStage(player, Quests.DEATH_PLATEAU, stage)`.
pub fn set_stage_of<H: content::Host>(host: &mut H, p: &NodeHandle, stage: i32) -> Result<()> {
    quest_value(host, p, DEATH_PLATEAU, QuestCall::ApiSetStage(stage)).map(|_| ())
}
/// `stage++` (the file's virtual stage property, read then written).
pub fn next<H: content::Host>(host: &mut H, this: &File<H>) -> Result<()> {
    let stage = this.stage(host)?;
    this.set_stage(host, stage.wrapping_add(1))
}
/// `stage = value`.
pub fn goto<H: content::Host>(host: &mut H, this: &File<H>, stage: i32) -> Result<()> {
    this.set_stage(host, stage)
}
/// `player(expression, lines...)`.
pub fn player<H: content::Host>(host: &mut H, this: &File<H>, x: F, l: &[&str]) -> Result<()> {
    this.player_expr(host, Some(x), &content::java_plugin::lines(l))?;
    Ok(())
}
/// `npc(expression, lines...)`.
pub fn npc<H: content::Host>(host: &mut H, this: &File<H>, x: F, l: &[&str]) -> Result<()> {
    this.npc_expr(host, Some(x), &content::java_plugin::lines(l))?;
    Ok(())
}
/// `playerl(expression, message)`.
pub fn playerl<H: content::Host>(host: &mut H, this: &File<H>, x: F, m: &str) -> Result<()> {
    this.playerl(host, Some(x), Some(&text(m)))?;
    Ok(())
}
/// `npcl(expression, message)`.
pub fn npcl<H: content::Host>(host: &mut H, this: &File<H>, x: F, m: &str) -> Result<()> {
    this.npcl(host, Some(x), Some(&text(m)))?;
    Ok(())
}
/// `Topic(expression, text, stage)`.
pub fn topic<H: d::Host>(expr: F, message: &str, stage: i32) -> Topic<H> {
    Topic::new(TopicData {
        expr,
        text: text(message),
        to_stage: Target::Stage(stage),
        skip_player: false,
        show_condition: None,
    })
}
/// `showTopics(topics...)`.
pub fn topics<H: content::Host>(host: &mut H, this: &File<H>, t: &[Topic<H>]) -> Result<()> {
    this.show_topics(host, t, None)?;
    Ok(())
}

/// `HaroldDialogueFile.ATTRIBUTE_JUMPSTAGE`.
pub const JUMP_STAGE: &str = "deathplateau:jumpStage";
/// `HaroldDialogueFile.ATTRIBUTE_HAROLD_MONEY`.
pub const HAROLD_MONEY: &str = "/save:deathplateau:haroldMoney";
/// `HaroldDialogueFile.resetNpc(player)`: no jump stage, 200 coins on
/// Harold.
pub fn reset_harold<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<()> {
    content::Services::api_set_attribute(host, p, JUMP_STAGE, content::Attr::Int(0))?;
    content::Services::api_set_attribute(host, p, HAROLD_MONEY, content::Attr::Int(200))
}

fn interpreter_of<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<d::Interpreter<H>> {
    d::Host::interpreter(host, p)?.ok_or(Error::Null)
}
fn split(message: &str) -> Result<d::Lines> {
    crate::world::dialogue_dsl::split(&text(message))
}
/// ContentAPI `sendItemDialogue(player, id, message)`: `Item(id)`, then
/// `sendItemMessage(item, *splitLines(message))`.
pub fn send_item_dialogue<H: content::Host>(
    host: &mut H,
    p: &NodeHandle,
    id: i32,
    message: &str,
) -> Result<()> {
    let item = d::Host::new_item(host, id)?;
    let interpreter = interpreter_of(host, p)?;
    interpreter.send_item_message(host, &item, &split(message)?)?;
    Ok(())
}
/// ContentAPI `sendDoubleItemDialogue(player, id1, id2, message)` with ids.
pub fn send_double_item_dialogue<H: content::Host>(
    host: &mut H,
    p: &NodeHandle,
    first: i32,
    second: i32,
    message: &str,
) -> Result<()> {
    let lines = split(message)?;
    interpreter_of(host, p)?.send_double_item_message_ids(host, first, second, &lines)?;
    Ok(())
}
/// ContentAPI `sendDialogue(player, message)`.
pub fn send_dialogue<H: content::Host>(host: &mut H, p: &NodeHandle, message: &str) -> Result<()> {
    let lines = split(message)?;
    interpreter_of(host, p)?.send_dialogue(host, Some(&lines))?;
    Ok(())
}
/// ContentAPI `sendPlayerDialogue(player, msg)` (NEUTRAL, not hidden):
/// `dialogueInterpreter.sendDialogues(player, expr, hide, *splitLines(msg))`,
/// the Entity overload with `hide`, which shows `entity.getId()` as an NPC
/// chathead (the original's quirk, kept).
pub fn send_player_dialogue<H: content::Host>(
    host: &mut H,
    p: &NodeHandle,
    message: &str,
) -> Result<()> {
    let lines = split(message)?;
    let entity = d::Entity::Player(p.clone());
    let neutral = F::Neutral.animation_id();
    interpreter_of(host, p)?.send_dialogues_for_hidden(
        host,
        Some(&entity),
        neutral,
        false,
        &lines,
    )?;
    Ok(())
}
/// ContentAPI `inInventory(player, id, amount)`.
pub fn held<H: content::Host>(host: &mut H, p: &NodeHandle, id: i32, amount: i32) -> Result<bool> {
    content::Services::api_in_inventory(host, p, id, amount)
}
/// ContentAPI `addItemOrDrop(player, id, amount)`.
pub fn give<H: content::Host>(host: &mut H, p: &NodeHandle, id: i32, amount: i32) -> Result<()> {
    content::Services::api_add_item_or_drop(host, p, id, amount)
}
/// ContentAPI `removeItem(player, Item(id[, amount]))` from the inventory.
pub fn take<H: content::Host>(
    host: &mut H,
    p: &NodeHandle,
    id: i32,
    amount: Option<i32>,
) -> Result<bool> {
    let item = new_item(host, id, amount)?;
    content::Services::api_remove_item(
        host,
        p,
        content::ItemArg::Item(&item),
        content::ApiContainer::Inventory,
    )
}
/// `Item(id)` (`amount` 1) or `Item(id, amount)`, as the source writes it.
pub fn new_item<H: content::Host>(host: &mut H, id: i32, amount: Option<i32>) -> Result<H::Item> {
    match amount {
        None => d::Host::new_item(host, id),
        Some(amount) => crate::world::dialogue_dsl::Host::new_item_amount(host, id, amount),
    }
}

/// One `playerl(expression, message)` or `npcl(expression, message)` line.
#[derive(Clone, Copy)]
pub enum Line {
    P(F, &'static str),
    N(F, &'static str),
}
/// The line said in a DialogueFile.
pub fn say<H: content::Host>(host: &mut H, this: &File<H>, line: Line) -> Result<()> {
    match line {
        Line::P(x, m) => playerl(host, this, x, m),
        Line::N(x, m) => npcl(host, this, x, m),
    }
}
/// The line said in a Kotlin DialoguePlugin.
pub fn say_plugin<H: content::Host>(host: &mut H, this: &d::Plugin<H>, line: Line) -> Result<()> {
    match line {
        Line::P(x, m) => this.playerl(host, Some(x), Some(&text(m)))?,
        Line::N(x, m) => this.npcl(host, Some(x), Some(&text(m)))?,
    };
    Ok(())
}
/// `Topic(text, stage)`: the ASKING expression.
pub fn asking<H: d::Host>(message: &str, stage: i32) -> Topic<H> {
    topic(F::Asking, message, stage)
}
