//! HudonDialogueFile (`content/region/kandarin/quest/waterfall/HudonDialogueFile.kt`): Hudon (305) on the island
//! below Almera's raft. WaterfallListeners' talk-to (a live-only binding, world/live/waterfall_quest.rs) sends
//! "Hudon is refusing to leave the waterfall" and opens this DialogueLabeller file, whose first exec picks a label by
//! the quest stage (10, 20, 30, 100; any other ends it); at 10 he moves the quest to 20.
//!
//! Checked against fixtures/hudon-dialogue-file (oracle/hudon-dialogue-file: the file opened by the listener kit's
//! `openFile`, content::dialogue_files); docs/hudon-dialogue-file.md has the scope.
use super::waterfall_quest::WATERFALL_QUEST;
use crate::world::{
    content::{
        self,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::Result,
    dialogue_dsl::{
        ChatAnim,
        labeller::{Conversation, Dsl},
        texts,
    },
};

/// The class name.
pub const CLASS: &str = "content.region.kandarin.quest.waterfall.HudonDialogueFile";
/// `NPCs.HUDON_305`.
pub const HUDON: i32 = 305;

/// `HudonDialogueFile`.
pub struct HudonDialogueFile;

impl<H: content::Host> Conversation<H> for HudonDialogueFile {
    fn class_name(&self) -> &str {
        "HudonDialogueFile"
    }
    fn add_conversation(&self, host: &mut H, c: &Dsl<'_, H>) -> Result<()> {
        use crate::world::dialogue::FacialExpression::{ChildNormal, Neutral};
        let npc = |c: &Dsl<'_, H>, host: &mut H, l: &[&str]| {
            c.npc_lines(host, ChildNormal, &texts(l), false)
        };
        let player = |c: &Dsl<'_, H>, host: &mut H, l: &[&str]| {
            c.player_lines(host, Neutral, &texts(l), false)
        };
        let _: ChatAnim = Neutral;
        c.exec(host, |host, p, _| {
            let label = match quest_value(host, p, WATERFALL_QUEST, QuestCall::ApiStage)? {
                10 => "quest_stage_10",
                20 => "quest_stage_20",
                30 => "quest_stage_30",
                100 => "quest_complete",
                _ => return Ok(()),
            };
            c.load_label(p, label);
            Ok(())
        })?;

        c.label(&["quest_stage_10"]);
        player(c, host, &["Hello son, are you okay? You need help?"])?;
        npc(c, host, &["It looks like you need the help."])?;
        player(c, host, &["Your mum sent me to find you."])?;
        npc(
            c,
            host,
            &[
                "Don't play nice with me, I know you're looking for the",
                "treasure too.",
            ],
        )?;
        player(c, host, &["Where is this treasure you talk of?"])?;
        npc(
            c,
            host,
            &[
                "Just because I'm small doesn't mean I'm dumb! If I",
                "told you, you would take it all for yourself.",
            ],
        )?;
        player(c, host, &["Maybe I could help."])?;
        c.exec(host, |host, p, _| {
            quest_value(host, p, WATERFALL_QUEST, QuestCall::ApiSetStage(20)).map(|_| ())
        })?;
        npc(c, host, &["I'm fine alone."])?;

        c.label(&["quest_stage_20"]);
        player(c, host, &["So you're still here."])?;
        npc(
            c,
            host,
            &["I'll find that treasure soon, just you wait and see."],
        )?;

        c.label(&["quest_stage_30"]);
        player(c, host, &["Hello again."])?;
        npc(c, host, &["Not you still, why don't you give up?"])?;
        player(c, host, &["And miss all the fun!"])?;
        npc(
            c,
            host,
            &["You do understand that anything you find you have to share with me."],
        )?;
        player(c, host, &["Why's that?"])?;
        npc(c, host, &["Because I told you about the treasure."])?;
        player(c, host, &["Well, I wouldn't count on it."])?;
        npc(c, host, &["That's not fair."])?;
        player(c, host, &["Neither is life, kid."])?;

        c.label(&["quest_complete"]);
        player(c, host, &["Hello again."])?;
        npc(c, host, &["You stole my treasure. I saw you!"])?;
        player(c, host, &["I'll make sure it goes to a good cause."])?;
        npc(c, host, &["Hmmmm!"])?;
        Ok(())
    }
}
