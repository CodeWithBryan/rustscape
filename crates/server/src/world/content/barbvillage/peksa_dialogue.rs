//! `PeksaDialogue` (content/region/misthalin/barbvillage/dialogue/PeksaDialogue.kt) and the Scorpion Catcher file it
//! opens, `SCPeksaDialogue` (content/region/kandarin/quest/scorpioncatcher/SCPeksaDialogue.kt). Peksa (538), the
//! helmet seller of Barbarian Village: his shop, or, while Scorpion Catcher is at stage 30, the second scorpion's
//! whereabouts (his brother Ivor at the Barbarian Outpost) and the quest's stage 40.
//!
//! Checked against fixtures/peksa-dialogue (oracle/peksa-dialogue, over the dialogue kit with the quest kit's overlay
//! and ScorpionCatcher registered); docs/scorpion-catcher.md has the scope. Every call is a shared service.
use crate::world::content::kandarin::scorpion_catcher::{
    QUEST_STATE_OTHER_SCORPIONS, QUEST_STATE_PEKSA_HELP, SCORPION_CATCHER,
};
use crate::world::{
    content::{
        self,
        burthorpe::files as f,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{
        self as d, Arg, END_DIALOGUE, Error, FacialExpression as F, File, FileBody, NodeHandle,
        Plugin, PluginBody, Result, START_DIALOGUE, Target, Topic, TopicData, text,
    },
    dialogue_dsl::{Dialogue, api},
};

/// `NPCs.PEKSA_538`.
pub const PEKSA: i32 = 538;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.barbvillage.dialogue.PeksaDialogue",
    topic: "peksa-dialogue",
    live: true,
};

/// `PeksaDialogue`, the registered prototype (ClassScanner: `PeksaDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(PeksaDialogue)
}

const GO_SHOPPING: i32 = 10;
const LEAVE: i32 = 20;
const DIALOGUE_SCORPION_CATCHER: i32 = 30;

/// `Topic(text, stage[, skipPlayer])` (ASKING) or, with a condition, `IfTopic(text, stage, condition)`.
fn topic<H: d::Host>(message: &str, stage: i32, skip: bool, show: Option<bool>) -> Topic<H> {
    Topic::new(TopicData {
        expr: F::Asking,
        text: text(message),
        to_stage: Target::Stage(stage),
        skip_player: skip,
        show_condition: show,
    })
}

/// `getQuestStage(player, Quests.SCORPION_CATCHER)`.
fn quest_stage<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<i32> {
    quest_value(host, p, SCORPION_CATCHER, QuestCall::ApiStage)
}

/// `PeksaDialogue`.
pub struct PeksaDialogue;
impl<H: content::Host> PluginBody<H> for PeksaDialogue {
    fn class_name(&self) -> &str {
        "PeksaDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![PEKSA])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        // No override: DialoguePlugin's reflective newInstance.
        content::ardougne::pc::new_instance(host, player, PeksaDialogue)
    }
    /// `npc = args[0] as NPC`, the greeting, stage START_DIALOGUE.
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        match args.first().ok_or(Error::Index)? {
            Arg::Npc(npc) => this.set_npc(Some(npc.clone())),
            Arg::Null => return Err(Error::Null),
            _ => return Err(Error::Cast),
        }
        let m = text("Are you interested in buying or selling a helmet?");
        this.npcl(host, Some(F::HalfGuilty), Some(&m))?;
        this.set_stage(START_DIALOGUE);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        match this.stage() {
            START_DIALOGUE => {
                let p = this.player().ok_or(Error::Null)?;
                let show = quest_stage(host, &p)? == QUEST_STATE_OTHER_SCORPIONS;
                let t = [
                    topic("I could be, yes.", GO_SHOPPING, false, None),
                    topic("No, I'll pass on that.", LEAVE, false, None),
                    topic(
                        "I've heard you have a small scorpion in your possession.",
                        DIALOGUE_SCORPION_CATCHER,
                        false,
                        Some(show),
                    ),
                ];
                this.show_topics(host, &t)?;
            }
            GO_SHOPPING => {
                this.end(host)?;
                let npc = this.npc().ok_or(Error::Null)?;
                let p = this.player().ok_or(Error::Null)?;
                host.open_shop(&npc, &p)?;
            }
            LEAVE => {
                let m = text("Well, come back if you change your mind.");
                this.npcl(host, Some(F::HalfGuilty), Some(&m))?;
                this.set_stage(END_DIALOGUE);
            }
            DIALOGUE_SCORPION_CATCHER => {
                let p = this.player().ok_or(Error::Null)?;
                let file = File::new(SCPeksaDialogue {
                    quest_stage: quest_stage(host, &p)?,
                });
                let npc = this.npc().map_or(Arg::Null, Arg::Npc);
                api::open_dialogue(host, &p, &Dialogue::File(file), &[npc])?;
            }
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// `SCPeksaDialogue(questStage)`: the stage is kept and never read.
pub struct SCPeksaDialogue {
    pub quest_stage: i32,
}

const ASK_FOR_HELP: i32 = 20;
const THANK_YOU: i32 = 30;

impl<H: content::Host> FileBody<H> for SCPeksaDialogue {
    fn class_name(&self) -> &str {
        "SCPeksaDialogue"
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn handle(&self, host: &mut H, this: &File<H>, _: i32, _: i32) -> Result<()> {
        let nl = |host: &mut H, m: &str| -> Result<()> {
            this.npcl_plain(host, Some(&text(m)))?;
            Ok(())
        };
        match this.stage(host)? {
            START_DIALOGUE => {
                let l = content::java_plugin::lines(&[
                    "Now how could you know about that, I wonder?",
                    "Mind you, I don't have it anymore.",
                ]);
                this.npc_lines(host, &l)?;
                f::next(host, this)?;
            }
            1 => {
                nl(
                    host,
                    " I gave it as a present to my brother Ivor when I visited our outpost in the west.",
                )?;
                f::next(host, this)?;
            }
            2 => {
                nl(
                    host,
                    "Well, actually I hid it in his bed so it would nip him. It was a bit of a surprise gift.",
                )?;
                f::next(host, this)?;
            }
            3 => f::topics(
                host,
                this,
                &[
                    topic("So where is this outpost?", ASK_FOR_HELP, false, None),
                    topic("Thanks for the information", THANK_YOU, true, None),
                ],
            )?,
            ASK_FOR_HELP => {
                nl(
                    host,
                    "Its a fair old trek to the west, across the White Wolf Mountains. Then head west, north-west until you see the axes and horned helmets.",
                )?;
                f::goto(host, this, THANK_YOU)?;
            }
            THANK_YOU => {
                this.playerl_plain(host, Some(&text("Thanks for the information")))?;
                f::next(host, this)?;
                let p = f::player_of(this)?;
                quest_value(
                    host,
                    &p,
                    SCORPION_CATCHER,
                    QuestCall::ApiSetStage(QUEST_STATE_PEKSA_HELP),
                )?;
            }
            31 => {
                nl(host, "No problems! Tell Ivor I said hi!")?;
                f::goto(host, this, END_DIALOGUE)?;
            }
            _ => {}
        }
        Ok(())
    }
}
