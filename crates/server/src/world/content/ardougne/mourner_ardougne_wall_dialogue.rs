//! `MournerArdougneWallDialogue` (content/region/kandarin/ardougne/quest/plaguecity/dialogue/mourners/MournerArdougneWallDialogue.kt).
//! The mourner (719) patrolling by the Ardougne wall in East Ardougne: what
//! brought the plague and its symptoms. It reads no quest state.
//!
//! Checked against fixtures/mourner-ardougne-wall-dialogue (oracle/mourner-ardougne-wall-dialogue), which compiles the
//! class with the original PlagueCity under the quest kit's overlay;
//! docs/plague-city.md has the scope. Quest calls go through Rune Mysteries'
//! quest service; the rest is the dialogue library's and the shared services.
use super::pc::{self, npcl, player_of, playerl, show, topic};
use crate::world::{
    content,
    dialogue::{
        self as d, END_DIALOGUE, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result,
    },
};

/// `NPCs.MOURNER_719`.
pub const MOURNER: i32 = 719;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.kandarin.ardougne.quest.plaguecity.dialogue.mourners.MournerArdougneWallDialogue",
    topic: "mourner-ardougne-wall-dialogue",
    live: true,
};

/// `MournerArdougneWallDialogue`, the registered prototype (ClassScanner: `MournerArdougneWallDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(MournerArdougneWallDialogue)
}

/// `MournerArdougneWallDialogue`.
pub struct MournerArdougneWallDialogue;
impl<H: content::Host> PluginBody<H> for MournerArdougneWallDialogue {
    fn class_name(&self) -> &str {
        "MournerArdougneWallDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![MOURNER])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        pc::new_instance(host, player, MournerArdougneWallDialogue)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<bool> {
        let _ = args;
        playerl(host, this, F::Neutral, "Hi.", Some(0))?;
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let _ = button;
        let p = player_of(this)?;
        let end = Some(END_DIALOGUE);
        let _ = (&p, end);
        match this.stage() {
            0 => npcl(host, this, F::Neutral, " What are you up to?", None)?,
            1 => playerl(host, this, F::Neutral, " Just sight-seeing.", None)?,
            2 => npcl(
                host,
                this,
                F::Neutral,
                "This is no place for sight-seeing. Don't you know there's been a plague outbreak?",
                None,
            )?,
            3 => playerl(host, this, F::Neutral, " Yes, I had heard.", None)?,
            4 => npcl(
                host,
                this,
                F::Neutral,
                " Then I suggest you leave as soon as you can.",
                None,
            )?,
            20 => npcl(
                host,
                this,
                F::Neutral,
                " It's all down to King Tyras of West Ardougne. 'Rather than protecting his people he spends his time in the lands to the West. ",
                None,
            )?,
            21 => npcl(
                host,
                this,
                F::Neutral,
                "When he returned last he brought the plague with him then left before the problem became serious.",
                None,
            )?,
            22 => playerl(
                host,
                this,
                F::Asking,
                " Does he know how bad the situation is now?",
                None,
            )?,
            23 => npcl(
                host,
                this,
                F::Angry,
                " If he did he wouldn't care. I believe he wants his people to suffer, he's an evil man.",
                None,
            )?,
            24 => playerl(
                host,
                this,
                F::ExtremelyShocked,
                " Isn't that treason?",
                None,
            )?,
            25 => npcl(host, this, F::DisgustedHeadShake, " He's not my king.", end)?,
            40 => npcl(
                host,
                this,
                F::Neutral,
                "The first signs are typical flu symptoms. These tend to be followed by severe nightmares, horrifying hallucinations which drive many to madness.",
                None,
            )?,
            41 => playerl(host, this, F::Disgusted, "Sounds nasty.", None)?,
            42 => npcl(
                host,
                this,
                F::Neutral,
                " It gets worse. Next the victim's blood changes into a thick black tar-like liquid, at this point they're past help.",
                None,
            )?,
            43 => npcl(
                host,
                this,
                F::Neutral,
                "Their skin is cold to the touch, the victim is now brain dead. Their body however lives on driven by the virus, roaming like a zombie, spreading itself further wherever possible.",
                None,
            )?,
            44 => playerl(
                host,
                this,
                F::DisgustedHeadShake,
                " I think I've heard enough.",
                end,
            )?,
            5 => {
                let topics = [
                    topic("What brought the plague to Ardougne?", 20, false),
                    topic("What are the symptoms of the plague?", 40, false),
                    topic("Thanks for the advice.", END_DIALOGUE, false),
                ];
                show(host, this, &topics)?;
            }
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
