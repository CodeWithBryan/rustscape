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
