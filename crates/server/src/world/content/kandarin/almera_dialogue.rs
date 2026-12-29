//! AlmeraDialogue and AlmeraDialogueFile (`content/region/kandarin/quest/waterfall/AlmeraDialogue.kt`): Almera (304)
//! in her house by the Baxtorian Falls, Waterfall Quest's start. Talk-to opens a DialogueLabeller conversation whose
//! first exec picks a label by the quest stage (0, 10, 20, 30, 100; any other stage ends it): at stage 0 she asks for
//! help and "How can I help?" starts the quest (startQuest: stage 10).
//!
//! Checked against fixtures/almera-dialogue (oracle/almera-dialogue, over the quest kit's overlay with WaterfallQuest
//! registered); docs/almera-dialogue.md has the scope.
use super::waterfall_quest::WATERFALL_QUEST;
use crate::world::{
    content::{
        self,
        listener::{self as l, Listener, ListenerHost, Node, On},
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{NodeHandle, Result},
    dialogue_dsl::{
        self, ChatAnim, Dialogue,
        labeller::{self, Conversation, DialogueOption, Dsl},
        texts,
    },
};
use std::sync::Arc;

/// The scanned class name.
pub const CLASS: &str = "content.region.kandarin.quest.waterfall.AlmeraDialogue";

pub const LISTENER: l::Port = l::Port {
    class: CLASS,
    topic: "almera-dialogue",
    live: true,
};

/// `NPCs.ALMERA_304`.
pub const ALMERA: i32 = 304;

pub fn listener<H: ListenerHost>() -> Listener<H> {
    Listener {
        define_listeners: define_listeners::<H>,
        define_destination_overrides: l::no_overrides::<H>,
    }
}

/// `defineListeners()`.
fn define_listeners<H: ListenerHost>(host: &mut H) -> Result<()> {
    l::on(
        host,
        CLASS,
        ALMERA,
        l::NPC,
        &["talk-to"],
        On::new("defineListeners$1", talk::<H>),
    )?;
    Ok(())
}

/// `DialogueLabeller.open(player, AlmeraDialogueFile(), node as NPC)`, then true.
fn talk<H: ListenerHost>(host: &mut H, player: &NodeHandle, node: &Node<H>) -> Result<bool> {
    let file = labeller::file(AlmeraDialogueFile);
    let npc = node.as_npc()?.clone();
    labeller::open(host, player, &Dialogue::File(file), &npc)?;
    Ok(true)
}

/// `DialogueOption(goto, option, expression = NEUTRAL)`.
fn neutral<H: dialogue_dsl::Host>(goto: &str, option: &str) -> Arc<DialogueOption<H>> {
    Arc::new(DialogueOption::new(goto, option).expression(ChatAnim::Neutral))
}

/// `AlmeraDialogueFile`.
pub struct AlmeraDialogueFile;

impl<H: content::Host> Conversation<H> for AlmeraDialogueFile {
    fn class_name(&self) -> &str {
        "AlmeraDialogueFile"
    }
    fn add_conversation(&self, host: &mut H, c: &Dsl<'_, H>) -> Result<()> {
        use crate::world::dialogue::FacialExpression::{HalfGuilty, Happy, Neutral, Thinking};
        let npc = |c: &Dsl<'_, H>, host: &mut H, x: ChatAnim, l: &[&str]| {
            c.npc_lines(host, x, &texts(l), false)
        };
        let player = |c: &Dsl<'_, H>, host: &mut H, x: ChatAnim, l: &[&str]| {
            c.player_lines(host, x, &texts(l), false)
        };
        c.exec(host, |host, p, _| {
            let label = match quest_value(host, p, WATERFALL_QUEST, QuestCall::ApiStage)? {
                0 => "quest_not_started",
                10 => "quest_stage_10",
                20 => "quest_stage_20",
                30 => "quest_stage_30",
                100 => "quest_complete",
                _ => return Ok(()),
            };
            c.load_label(p, label);
            Ok(())
        })?;

        c.label(&["quest_not_started"]);
        player(c, host, Neutral, &["Hello."])?;
        npc(
            c,
            host,
            Neutral,
            &[
                "Ah, hello there. Nice to see an outsider for a change,",
                "are you busy? I have a problem.",
            ],
        )?;
        let options = [
            neutral("rush", "I'm afraid I'm in a rush."),
            neutral("help", "How can I help?"),
        ];
        c.options(host, &options, "Select an Option", false)?;

        c.label(&["rush"]);
        npc(c, host, HalfGuilty, &["Oh okay, never mind."])?;

        c.label(&["help"]);
        npc(
            c,
            host,
            Thinking,
            &[
                "It's my son Hudon, he's always getting into trouble, the",
                "boy's convinced there's hidden treasure in the river and",
                "I'm a bit worried about his safety, the poor lad can't",
                "even swim.",
            ],
        )?;
        player(
            c,
            host,
            Thinking,
            &["I could go and take a look for you if you like?"],
        )?;
        c.exec(host, |host, p, _| {
            quest_value(host, p, WATERFALL_QUEST, QuestCall::ApiStart).map(|_| ())
        })?;
        npc(
            c,
            host,
            Happy,
            &[
                "Would you? You are kind. You can use the small raft",
                "out back if you wish, do be careful, the current down",
                "stream is very strong.",
            ],
        )?;

        c.label(&["quest_stage_10"]);
        npc(
            c,
            host,
            Neutral,
            &["Hello brave adventurer, have you seen my boy yet?"],
        )?;
        player(
            c,
            host,
            Neutral,
            &["I'm afraid not, but I'm sure he hasn't gone far."],
        )?;
        npc(
            c,
            host,
            Neutral,
            &["I do hope so, you can't be too careful these days."],
        )?;

        c.label(&["quest_stage_20"]);
        player(c, host, Neutral, &["Hello again."])?;
        npc(c, host, Neutral, &["Well hello, you're still around then."])?;
        player(
            c,
            host,
            Neutral,
            &[
                "I saw Hudon by the river but he refused to come back",
                "with me.",
            ],
        )?;
        npc(
            c,
            host,
            Neutral,
            &[
                "Yes he told me, the foolish lad came in drenched to the",
                "bone, he had fallen into the waterfall, lucky he wasn't",
                "killed! Now he can spend the rest of the summer in his",
                "room.",
            ],
        )?;
        player(
            c,
            host,
            Neutral,
            &["Any ideas on what I could do while I'm here?"],
        )?;
        npc(
            c,
            host,
            Neutral,
            &[
                "Why don't you visit the tourist centre south of the",
                "waterfall?",
            ],
        )?;

        c.label(&["quest_stage_30"]);
        player(c, host, Neutral, &["Hello Almera."])?;
        npc(
            c,
            host,
            Neutral,
            &["Hello adventurer, how's your treasure hunt going?"],
        )?;
        player(c, host, Neutral, &["Oh, I'm just sight seeing."])?;
        npc(
            c,
            host,
            Neutral,
            &[
                "No adventurer stays this long just to sight see. But",
                "your business is yours alone, if you need to use the",
                "raft go ahead. But please try not to crash it this time!",
            ],
        )?;
        player(c, host, Neutral, &["Thanks Almera."])?;

        c.label(&["quest_complete"]);
        player(c, host, Neutral, &["Hello Almera."])?;
        player(
            c,
            host,
            Neutral,
            &["I did it, I found the treasure under the waterfall!"],
        )?;
        npc(
            c,
            host,
            Neutral,
            &[
                "Ah, very well done, adventurer!",
                "My boy Hudon was searching for that treasure too.",
            ],
        )?;
        npc(
            c,
            host,
            Neutral,
            &["Maybe you could share it with him, he's just a boy."],
        )?;
        player(
            c,
            host,
            Neutral,
            &["On second thought, I really have to go."],
        )?;
        Ok(())
    }
}
