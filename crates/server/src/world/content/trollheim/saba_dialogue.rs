//! `SabaDialogue` (content/region/asgarnia/trollheim/dialogue/SabaDialogue.kt)
//! and the file it opens, `SabaDialogueFile`
//! (content/region/asgarnia/burthorpe/quest/deathplateau/SabaDialogueFile.kt).
//! Saba (1070), the hermit in the cave north of Burthorpe: from Death
//! Plateau stage 19 on he points the player at the Sherpa (stage 20).
//!
//! Checked against fixtures/saba-dialogue (oracle/saba-dialogue), which
//! compiles both classes with the original DeathPlateau, Quest and
//! QuestRepository under the quest kit's overlay; docs/death-plateau.md has
//! the scope.
use crate::world::{
    content::{
        self,
        burthorpe::files::{
            self as f, next, npc, npcl, player, player_of, playerl, set_stage_of, stage_of, topic,
        },
    },
    dialogue::{
        self as d, Arg, END_DIALOGUE, FacialExpression as F, File, FileBody, NodeHandle, Plugin,
        PluginBody, Result, START_DIALOGUE, text,
    },
    dialogue_dsl::{Dialogue, api},
};

/// `NPCs.SABA_1070`.
pub const SABA: i32 = 1070;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.asgarnia.trollheim.dialogue.SabaDialogue",
    topic: "saba-dialogue",
    live: true,
};

/// `SabaDialogue`, the registered prototype (ClassScanner: `SabaDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(SabaDialogue)
}

/// `SabaDialogue`.
pub struct SabaDialogue;
impl<H: content::Host> PluginBody<H> for SabaDialogue {
    fn class_name(&self) -> &str {
        "SabaDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![SABA])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, SabaDialogue).map(Some)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let p = this.player().ok_or(d::Error::Null)?;
        if stage_of(host, &p)? >= 19 {
            // `openDialogue(player!!, SabaDialogueFile(), npc)`: a null NPC
            // fails the call site's null check.
            let npc = this.npc().ok_or(d::Error::Null)?;
            let file = File::new(SabaDialogueFile);
            api::open_dialogue(host, &p, &Dialogue::File(file), &[Arg::Npc(npc)])?;
            return Ok(true);
        }
        match this.stage() {
            START_DIALOGUE => {
                this.playerl(host, Some(F::HalfGuilty), Some(&text("Hi!")))?;
                this.set_stage(this.stage().wrapping_add(1));
            }
            1 => {
                let m = text("Why won't people leave me alone?!");
                this.npcl(host, Some(F::Annoyed), Some(&m))?;
                this.set_stage(END_DIALOGUE);
            }
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// Stage 19's lines from 20 on, each followed by `stage++`.
const SHERPA: [(F, bool, &str); 11] = [
    (
        F::Annoyed,
        false,
        "Why would I want to go up there? I just want to be left in peace!",
    ),
    (
        F::Annoyed,
        false,
        "It used to be just humans trampling past my cave and making a racket. Now there's those blasted trolls too! Not only do they stink and argue with each other loudly but they are always fighting the humans.",
    ),
    (F::Annoyed, false, "I just want to be left in peace!"),
    (F::Friendly, true, "Ah... I might be able to help you."),
    (F::Annoyed, false, "How?!"),
    (
        F::HalfThinking,
        true,
        "I'm trying to help the...er...humans to reclaim back Death Plateau. If you help me then at least you'd be rid of the trolls.",
    ),
    (F::Annoyed, false, "Hmph."),
    (F::Annoyed, false, "Let me see..."),
    (
        F::HalfGuilty,
        false,
        "I've only been up Death Plateau once to complain about the noise but those pesky trolls started throwing rocks at me!",
    ),
    (
        F::HalfGuilty,
        false,
        "Before the trolls came there used to be a nettlesome Sherpa that took humans exploring or something equally stupid. Perhaps he'd know another way.",
    ),
    (F::Friendly, true, "Where does this Sherpa live?"),
];

/// `SabaDialogueFile`.
pub struct SabaDialogueFile;
impl<H: content::Host> FileBody<H> for SabaDialogueFile {
    fn class_name(&self) -> &str {
        "SabaDialogueFile"
    }
    fn handle(&self, host: &mut H, this: &File<H>, _: i32, _: i32) -> Result<()> {
        let p = player_of(this)?;
        let quest = stage_of(host, &p)?;
        if !matches!(quest, 19..=26) {
            return Ok(());
        }
        let stage = this.stage(host)?;
        match (quest, stage) {
            (19, 0) => {
                player(host, this, F::Friendly, &["Hello!"])?;
                next(host, this)?;
            }
            (19, 1) => {
                npc(host, this, F::Annoyed, &["What?!"])?;
                next(host, this)?;
            }
            (19, 2) => f::topics(
                host,
                this,
                &[
                    topic(
                        F::Thinking,
                        "I'm looking for the guard that was on the last night.",
                        10,
                    ),
                    topic(
                        F::Thinking,
                        "Do you know of another way up Death Plateau?",
                        20,
                    ),
                    topic(F::HalfGuilty, "Nothing, sorry!", END_DIALOGUE),
                ],
            )?,
            (19, 10) => {
                npcl(host, this, F::Annoyed, "Who?!")?;
                next(host, this)?;
            }
            (19, 11) => {
                npcl(host, this, F::Annoyed, "Buzz off!")?;
                this.set_stage(host, END_DIALOGUE)?;
            }
            (19, 20..=30) => {
                let (x, said_by_player, m) = SHERPA[(stage - 20) as usize];
                if said_by_player {
                    playerl(host, this, x, m)?;
                } else {
                    npcl(host, this, x, m)?;
                }
                next(host, this)?;
            }
            (19, 31) => {
                let m = "I don't know but it can't be far as he used to be around all the time!";
                npcl(host, this, F::Annoyed, m)?;
                set_stage_of(host, &p, 20)?;
                this.set_stage(host, END_DIALOGUE)?;
            }
            (20, 0) | (21..=26, 0) => {
                playerl(host, this, F::Friendly, "Hello.")?;
                next(host, this)?;
            }
            (20, 1) | (21..=26, 1) => {
                let x = if quest == 20 { F::Annoyed } else { F::Friendly };
                npcl(host, this, x, "Have you got rid of those pesky trolls yet?")?;
                next(host, this)?;
            }
            (20, 2) => {
                playerl(
                    host,
                    this,
                    F::Friendly,
                    "Where did you say this Sherpa was?",
                )?;
                next(host, this)?;
            }
            (20, 3) => {
                let m = "I dunno but he must live around here somewhere!";
                npcl(host, this, F::Annoyed, m)?;
                this.set_stage(host, END_DIALOGUE)?;
            }
            (21..=26, 2) => {
                playerl(host, this, F::Friendly, "I'm working on it!")?;
                next(host, this)?;
            }
            (21..=26, 3) => {
                npcl(host, this, F::Friendly, "Grr!")?;
                this.set_stage(host, END_DIALOGUE)?;
            }
            _ => {}
        }
        Ok(())
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
