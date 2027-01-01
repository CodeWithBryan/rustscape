//! Troll Stronghold's two files for the Burthorpe dialogues:
//! `DenulthDialogueFile` and `DunstanDialogueFile`
//! (content/region/asgarnia/burthorpe/quest/trollstronghold/), opened by
//! `DenulthDialogue` and `DunstanDialogue` while the quest is at stages 1 to
//! 99. Denulth asks after Godric (the climbing boots owned or not at stages 1
//! to 7, the prison at 8 to 10, Godric freed at 11); Dunstan asks the same at
//! stages 1 to 10 (his anvil, the boots spiked for an iron bar) and finishes
//! the quest at 11.
//!
//! Checked against fixtures/denulth-dialogue and fixtures/dunstan-dialogue,
//! whose corpora compile these files with the original TrollStronghold class;
//! docs/troll-stronghold.md has the scope.
use super::death_plateau::TROLL_STRONGHOLD;
use super::dunstan_dialogue::{CLIMBING_BOOTS, IRON_BAR, SPIKED_BOOTS};
use super::files::{
    self as f, Line::N, Line::P, give, held, next, player_of, say, send_double_item_dialogue,
    send_item_dialogue, take, topic,
};
use crate::world::{
    content::{
        self,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{
        self as d, END_DIALOGUE, FacialExpression as F, File, FileBody, NodeHandle, Result,
        START_DIALOGUE, Target, Topic, TopicData, text,
    },
};

/// `getQuestStage(player, Quests.TROLL_STRONGHOLD)`.
fn quest_stage<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<i32> {
    quest_value(host, p, TROLL_STRONGHOLD, QuestCall::ApiStage)
}

/// Troll Stronghold's `DenulthDialogueFile`.
pub struct DenulthDialogueFile;
impl<H: content::Host> FileBody<H> for DenulthDialogueFile {
    fn class_name(&self) -> &str {
        "DenulthDialogueFile"
    }
    fn handle(&self, host: &mut H, this: &File<H>, _: i32, _: i32) -> Result<()> {
        let p = player_of(this)?;
        let quest = quest_stage(host, &p)?;
        let stage = this.stage(host)?;
        match (quest, stage) {
            (1..=7, START_DIALOGUE) => {
                let m = "How are you getting on with rescuing Godric?";
                say(host, this, N(F::Friendly, m))?;
                next(host, this)?;
            }
            (1..=7, 1) => {
                // `hasAnItem(player, CLIMBING_BOOTS).exists()`.
                let p = player_of(this)?;
                if host
                    .api_has_an_item(&p, &[CLIMBING_BOOTS], false, false)?
                    .is_some()
                {
                    say(host, this, P(F::Friendly, " I've got some climbing boots."))?;
                    f::goto(host, this, 2)?;
                } else {
                    let m = "I haven't found a way to climb up yet.";
                    say(host, this, P(F::Friendly, m))?;
                    f::goto(host, this, 3)?;
                }
            }
            (1..=7, 2) => {
                let m = "Then hurry, friend! What are you still doing here?";
                say(host, this, N(F::Friendly, m))?;
                f::goto(host, this, END_DIALOGUE)?;
            }
            (1..=7, 3) => {
                let m = "Hurry, friend! Who knows what they'll do with Godric?";
                say(host, this, N(F::Friendly, m))?;
                f::goto(host, this, END_DIALOGUE)?;
            }
            (8..=10, 0..=5) => {
                let line = [
                    P(F::Friendly, "Hello!"),
                    N(F::Friendly, "Welcome back friend!"),
                    P(F::Friendly, "I've found my way into the prison."),
                    N(F::Friendly, "...and?"),
                    P(F::Friendly, "That's all."),
                    N(F::Friendly, "Hurry, friend. Find a way to free Godric!"),
                ][stage as usize];
                say(host, this, line)?;
                if stage == 5 {
                    f::goto(host, this, END_DIALOGUE)?;
                } else {
                    next(host, this)?;
                }
            }
            (11, 0..=3) => {
                let line = [
                    P(F::Friendly, "Hello!"),
                    N(F::Friendly, "Welcome back friend!"),
                    P(F::Friendly, "I have freed Godric!"),
                    N(
                        F::Friendly,
                        "Oh, what great news! You should hurry to tell Dunstan, he will be overjoyed!",
                    ),
                ][stage as usize];
                say(host, this, line)?;
                if stage == 3 {
                    f::goto(host, this, END_DIALOGUE)?;
                } else {
                    next(host, this)?;
                }
            }
            _ => {}
        }
        Ok(())
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

const GIVE_BOOTS: &str = "You give Dunstan an Iron bar and the climbing boots.";
const SPIKED: &str = "Dunstan has given you the spiked boots.";
const ICELANDS: [&str; 4] = [
    "Do you realise that you can only use the Climbing",
    "boots right now? The Spiked boots can only be used in",
    "the Icelands but no ones been able to get there for",
    "years!",
];
const HEIRLOOMS: &str = "I have very little to offer you by way of thanks, but perhaps you will accept these family heirlooms. They were found by my great-great-grandfather, but we still don't have any idea what they do.";

/// `Topic(expression, text, stage, skipPlayer = true)`.
fn skipping<H: d::Host>(expr: F, message: &str, stage: i32) -> Topic<H> {
    Topic::new(TopicData {
        expr,
        text: text(message),
        to_stage: Target::Stage(stage),
        skip_player: true,
        show_condition: None,
    })
}

/// Troll Stronghold's `DunstanDialogueFile`.
pub struct DunstanDialogueFile;
impl DunstanDialogueFile {
    /// Stages 1 to 10.
    fn under_way<H: content::Host>(&self, host: &mut H, this: &File<H>, stage: i32) -> Result<()> {
        match stage {
            START_DIALOGUE => {
                let m = "Have you managed to rescue Godric yet?";
                say(host, this, N(F::Friendly, m))?;
                next(host, this)?;
            }
            1 => {
                say(host, this, P(F::Friendly, "Not yet."))?;
                next(host, this)?;
            }
            2 => {
                let m = "Please hurry! Who knows what they will do to him? Is there anything I can do in the meantime?";
                say(host, this, N(F::Friendly, m))?;
                next(host, this)?;
            }
            3 => f::topics(
                host,
                this,
                &[
                    topic(
                        F::Thinking,
                        "Can you put some spikes on my Climbing boots?",
                        30,
                    ),
                    topic(F::Thinking, "Is it OK if I use your anvil?", 10),
                    topic(F::Neutral, "Nothing, thanks.", 20),
                ],
            )?,
            10..=14 => {
                let line = [
                    N(F::Friendly, "So you're a smithy are you?"),
                    P(F::Friendly, "I dabble."),
                    N(F::Friendly, "A fellow smith is welcome to use my anvil!"),
                    P(F::Friendly, "Thanks!"),
                    N(F::Friendly, "Anything else before I get on with my work?"),
                ][(stage - 10) as usize];
                say(host, this, line)?;
                if stage == 14 {
                    f::goto(host, this, 3)?;
                } else {
                    next(host, this)?;
                }
            }
            20 => {
                say(
                    host,
                    this,
                    N(F::Neutral, "All right. Speak to you later then."),
                )?;
                f::goto(host, this, END_DIALOGUE)?;
            }
            30 => {
                let m = text("Can you put some spikes on my Climbing boots?");
                this.playerl_plain(host, Some(&m))?;
                next(host, this)?;
            }
            31 => {
                this.npcl_plain(host, Some(&text("For you, no problem.")))?;
                next(host, this)?;
            }
            32 => {
                this.npc_lines(host, &content::java_plugin::lines(&ICELANDS))?;
                next(host, this)?;
            }
            33 => f::topics(
                host,
                this,
                &[
                    skipping(F::Neutral, "Yes, but I still want them.", 40),
                    topic(F::Neutral, "Oh OK, I'll leave them thanks.", 43),
                ],
            )?,
            40 => {
                let p = player_of(this)?;
                if held(host, &p, CLIMBING_BOOTS, 1)? && held(host, &p, IRON_BAR, 1)? {
                    send_double_item_dialogue(host, &p, IRON_BAR, CLIMBING_BOOTS, GIVE_BOOTS)?;
                    content::Services::api_send_message(host, &p, GIVE_BOOTS)?;
                    if take(host, &p, CLIMBING_BOOTS, None)? && take(host, &p, IRON_BAR, None)? {
                        give(host, &p, SPIKED_BOOTS, 1)?;
                        next(host, this)?;
                    } else {
                        f::goto(host, this, END_DIALOGUE)?;
                    }
                } else if held(host, &p, CLIMBING_BOOTS, 1)? {
                    let m = text("Sorry, I'll need an iron bar to make the spikes.");
                    this.npcl_plain(host, Some(&m))?;
                    f::goto(host, this, 3)?;
                } else {
                    this.playerl_plain(host, Some(&text("I don't have them on me.")))?;
                    f::goto(host, this, 3)?;
                }
            }
            41 => {
                let p = player_of(this)?;
                send_item_dialogue(host, &p, SPIKED_BOOTS, SPIKED)?;
                next(host, this)?;
                content::Services::api_send_message(host, &p, SPIKED)?;
            }
            43 => {
                let m = "Anything else before I get on with my work?";
                say(host, this, N(F::Friendly, m))?;
                f::goto(host, this, 3)?;
            }
            _ => {}
        }
        Ok(())
    }
}
impl<H: content::Host> FileBody<H> for DunstanDialogueFile {
    fn class_name(&self) -> &str {
        "DunstanDialogueFile"
    }
    fn handle(&self, host: &mut H, this: &File<H>, _: i32, _: i32) -> Result<()> {
        let p = player_of(this)?;
        let quest = quest_stage(host, &p)?;
        let stage = this.stage(host)?;
        match (quest, stage) {
            (1..=10, _) => self.under_way(host, this, stage)?,
            (11, 0..=3) => {
                let line = [
                    P(F::Friendly, "Has Godric returned home?"),
                    N(
                        F::Friendly,
                        "He is safe and sound, thanks to you my friend!",
                    ),
                    P(F::Friendly, "I'm glad to hear it."),
                    N(F::Friendly, HEIRLOOMS),
                ][stage as usize];
                say(host, this, line)?;
                next(host, this)?;
            }
            (11, 4) => {
                f::goto(host, this, END_DIALOGUE)?;
                let p = player_of(this)?;
                quest_value(host, &p, TROLL_STRONGHOLD, QuestCall::Finish)?;
            }
            _ => {}
        }
        Ok(())
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
