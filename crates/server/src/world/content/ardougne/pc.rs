//! The calls Plague City's Kotlin dialogues (Edmond, Alrena, Bravek, the
//! clerk, Jethick, the Rehnisons, the mourners, the kidnapped Elena) make on
//! the dialogue library, the quest and the shared ContentAPI services,
//! shared by those ports. Each is the dialogue library's body (DialoguePlugin's
//! `npcl`, `playerl`, `npc`, `player`, `options`, `showTopics`), ContentAPI's
//! original body over the dialogue interpreter (`sendItemDialogue`,
//! `sendDialogue`, `sendDialogueLines`, `inEquipmentOrInventory`) or a shared
//! service; nothing here is a service of its own.
use crate::world::{
    content::{
        self,
        ardougne::plague_city::PLAGUE_CITY,
        everyday::{ApiContainer, Attr, ItemArg},
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    content_api::ui::split_lines,
    dialogue::{
        self as d, FacialExpression as F, NodeHandle, Plugin, Result, Target, Topic, TopicData,
        text,
    },
};

/// `NPCs.BRAVEK_711`.
pub const BRAVEK: i32 = 711;

pub fn player_of<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(d::Error::Null)
}

/// `stage = to`, or `stage++` for `None`.
fn advance<H: content::Host>(this: &Plugin<H>, to: Option<i32>) {
    match to {
        Some(s) => this.set_stage(s),
        None => this.increment(),
    }
}

/// `npcl(expression, message).also { stage = to }` (`None`: `stage++`).
pub fn npcl<H: content::Host>(
    host: &mut H,
    this: &Plugin<H>,
    x: F,
    message: &str,
    to: Option<i32>,
) -> Result<()> {
    this.npcl(host, Some(x), Some(&text(message)))?;
    advance(this, to);
    Ok(())
}

/// `playerl(expression, message).also { stage = to }`.
pub fn playerl<H: content::Host>(
    host: &mut H,
    this: &Plugin<H>,
    x: F,
    message: &str,
    to: Option<i32>,
) -> Result<()> {
    this.playerl(host, Some(x), Some(&text(message)))?;
    advance(this, to);
    Ok(())
}

/// `npc(expression, lines...).also { stage = to }`.
pub fn npc<H: content::Host>(
    host: &mut H,
    this: &Plugin<H>,
    x: F,
    lines: &[&str],
    to: Option<i32>,
) -> Result<()> {
    this.npc_expr(host, Some(x), &content::java_plugin::lines(lines))?;
    advance(this, to);
    Ok(())
}

/// `player(expression, lines...).also { stage = to }`.
pub fn player<H: content::Host>(
    host: &mut H,
    this: &Plugin<H>,
    x: F,
    lines: &[&str],
    to: Option<i32>,
) -> Result<()> {
    this.player_expr(host, Some(x), &content::java_plugin::lines(lines))?;
    advance(this, to);
    Ok(())
}

/// `options(lines...).also { stage = to }`.
pub fn options<H: content::Host>(
    host: &mut H,
    this: &Plugin<H>,
    lines: &[&str],
    to: Option<i32>,
) -> Result<()> {
    this.options(host, &content::java_plugin::lines(lines))?;
    advance(this, to);
    Ok(())
}

/// `Topic(text, stage, skipPlayer)`: the forms without an expression use
/// ASKING. `IfTopic(text, stage, condition, skipPlayer)` is `shown`.
pub fn topic<H: d::Host>(message: &str, stage: i32, skip_player: bool) -> Topic<H> {
    Topic::new(TopicData {
        expr: F::Asking,
        text: text(message),
        to_stage: Target::Stage(stage),
        skip_player,
        show_condition: None,
    })
}

/// `IfTopic(text, stage, showCondition, skipPlayer)`.
pub fn if_topic<H: d::Host>(message: &str, stage: i32, shown: bool, skip_player: bool) -> Topic<H> {
    Topic::new(TopicData {
        expr: F::Asking,
        text: text(message),
        to_stage: Target::Stage(stage),
        skip_player,
        show_condition: Some(shown),
    })
}

/// `showTopics(topics...)`.
pub fn show<H: content::Host>(host: &mut H, this: &Plugin<H>, topics: &[Topic<H>]) -> Result<()> {
    this.show_topics(host, topics)?;
    Ok(())
}

/// ContentAPI `getQuestStage(player, Quests.PLAGUE_CITY)`.
pub fn stage<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<i32> {
    quest_value(host, p, PLAGUE_CITY, QuestCall::ApiStage)
}

/// `player.questRepository.getStage(Quests.PLAGUE_CITY)`.
pub fn repository_stage<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<i32> {
    quest_value(host, p, PLAGUE_CITY, QuestCall::RepositoryStage)
}

/// ContentAPI `setQuestStage(player, Quests.PLAGUE_CITY, stage)`.
pub fn set_stage<H: content::Host>(host: &mut H, p: &NodeHandle, to: i32) -> Result<()> {
    quest_value(host, p, PLAGUE_CITY, QuestCall::ApiSetStage(to))?;
    Ok(())
}

/// `player.questRepository.getQuest(Quests.PLAGUE_CITY).finish(player)`.
pub fn finish<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<()> {
    quest_value(host, p, PLAGUE_CITY, QuestCall::Finish)?;
    Ok(())
}

/// ContentAPI `inInventory(player, id)`.
pub fn in_inventory<H: content::Host>(host: &mut H, p: &NodeHandle, id: i32) -> Result<bool> {
    host.api_in_inventory(p, id, 1)
}

/// ContentAPI `inEquipment(player, id)`.
pub fn in_equipment<H: content::Host>(host: &mut H, p: &NodeHandle, id: i32) -> Result<bool> {
    host.api_in_equipment(p, id, 1)
}

/// ContentAPI `inEquipmentOrInventory(player, id)`: `inEquipment(player, id,
/// amount) || inInventory(player, id, amount)`.
pub fn in_equipment_or_inventory<H: content::Host>(
    host: &mut H,
    p: &NodeHandle,
    id: i32,
) -> Result<bool> {
    Ok(in_equipment(host, p, id)? || in_inventory(host, p, id)?)
}

/// ContentAPI `hasAnItem(player, id).exists()`.
pub fn has_an_item<H: content::Host>(host: &mut H, p: &NodeHandle, id: i32) -> Result<bool> {
    Ok(host.api_has_an_item(p, &[id], false, false)?.is_some())
}

/// ContentAPI `addItem(player, id)`.
pub fn add_item<H: content::Host>(host: &mut H, p: &NodeHandle, id: i32) -> Result<bool> {
    host.api_add_item(p, id, 1, ApiContainer::Inventory)
}

/// ContentAPI `removeItem(player, id)`.
pub fn remove_item<H: content::Host>(host: &mut H, p: &NodeHandle, id: i32) -> Result<bool> {
    host.api_remove_item(p, ItemArg::Id(id), ApiContainer::Inventory)
}

/// ContentAPI `getAttribute(player, key, default)` of an Int.
pub fn attribute_int<H: content::Host>(
    host: &mut H,
    p: &NodeHandle,
    key: &str,
    default: i32,
) -> Result<i32> {
    content::everyday::get_attribute_int(host, p, key, default)
}

/// ContentAPI `getAttribute(player, key, false)` of a Boolean.
pub fn attribute_bool<H: content::Host>(host: &mut H, p: &NodeHandle, key: &str) -> Result<bool> {
    content::everyday::get_attribute_bool(host, p, key, false)
}

/// `player.getAttribute(key, 0)` (the Player's member) read as an Int.
pub fn member_attribute_int<H: content::Host>(
    host: &mut H,
    p: &NodeHandle,
    key: &str,
    default: i32,
) -> Result<i32> {
    match host.attribute(p, key)? {
        None => Ok(default),
        Some(Attr::Int(v)) => Ok(v),
        Some(_) => Err(d::Error::Cast),
    }
}

/// `player.getAttribute(key, false) == true`.
pub fn member_attribute_true<H: content::Host>(
    host: &mut H,
    p: &NodeHandle,
    key: &str,
) -> Result<bool> {
    Ok(matches!(host.attribute(p, key)?, Some(Attr::Bool(true))))
}

/// `player.dialogueInterpreter` of the plugin's player (ContentAPI's
/// `player` argument).
fn interpreter<H: content::Host>(host: &mut H, this: &Plugin<H>) -> Result<d::Interpreter<H>> {
    let p = player_of(this)?;
    d::Host::interpreter(host, &p)?.ok_or(d::Error::Null)
}

fn split(message: &str) -> Result<d::Lines> {
    let parts = split_lines(message, 54).map_err(|e| d::Error::Binding(e.to_string()))?;
    let refs: Vec<&str> = parts.iter().map(String::as_str).collect();
    Ok(content::java_plugin::lines(&refs))
}

/// ContentAPI `sendItemDialogue(player, id, message)`:
/// `player.dialogueInterpreter.sendItemMessage(Item(id), *splitLines(message))`.
pub fn item_dialogue<H: content::Host>(
    host: &mut H,
    this: &Plugin<H>,
    id: i32,
    message: &str,
) -> Result<()> {
    let item = crate::world::dialogue_dsl::Host::new_item_amount(host, id, 1)?;
    interpreter(host, this)?.send_item_message(host, &item, &split(message)?)?;
    Ok(())
}

/// ContentAPI `sendDialogue(player, message)`:
/// `dialogueInterpreter.sendDialogue(*splitLines(message))`.
pub fn dialogue<H: content::Host>(host: &mut H, this: &Plugin<H>, message: &str) -> Result<()> {
    interpreter(host, this)?.send_dialogue(host, Some(&split(message)?))?;
    Ok(())
}

/// ContentAPI `sendDialogueLines(player, lines...)` (and the interpreter's
/// `sendDialogue(lines...)`).
pub fn dialogue_lines<H: content::Host>(
    host: &mut H,
    this: &Plugin<H>,
    lines: &[&str],
) -> Result<()> {
    interpreter(host, this)?.send_dialogue(host, Some(&content::java_plugin::lines(lines)))?;
    Ok(())
}

/// `newInstance(player)` of a Kotlin DialoguePlugin that does not override
/// it: DialoguePlugin's reflective one, which prints a failed construction
/// (InvocationTargetException) and answers null.
pub fn new_instance<H: content::Host>(
    host: &mut H,
    player: Option<NodeHandle>,
    body: impl d::PluginBody<H>,
) -> Result<Option<Plugin<H>>> {
    match Plugin::new(host, player, body) {
        Ok(plugin) => Ok(Some(plugin)),
        Err(_) => {
            let wrapped = d::Error::Binding(content::INVOCATION_TARGET.into());
            d::Host::stack_trace(host, &wrapped)?;
            Ok(None)
        }
    }
}

/// ContentAPI `setVarbit(player, id, value)` (`save` false).
pub fn set_varbit<H: content::Host>(
    host: &mut H,
    p: &NodeHandle,
    id: i32,
    value: i32,
) -> Result<()> {
    host.set_varbit(p, id, value, false)
}

/// ContentAPI `freeSlots(player)`.
pub fn free_slots<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<i32> {
    host.api_free_slots(p)
}
