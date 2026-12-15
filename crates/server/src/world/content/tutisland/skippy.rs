//! `SkippyNPC` (2796, in the guide's house) and `SkipTutorialDialogue`:
//! talking to Skippy offers the one skip to stage 71 by the magic
//! instructor.
use super::{STAGE_SAVE, TeleportType, TutorialHost, stage};
use crate::world::{
    content::{self, Attr},
    dialogue::{self as d, Arg, FacialExpression, NodeHandle, Plugin, PluginBody, Result},
};

/// `NPCs.SKIPPY_2796`.
pub const SKIPPY: i32 = 2796;
/// `SkippyNPC`, the scanned AbstractNPC.
pub const NPC_CLASS: &str = "content.region.misc.tutisland.handlers.SkippyNPC";
/// `SkipTutorialDialogue`, the scanned dialogue plugin.
pub const DIALOGUE_CLASS: &str = "content.region.misc.tutisland.dialogue.SkipTutorialDialogue";
/// What Skippy says (`sendChat`).
pub const CHAT: &str = "You can skip the tutorial by talking to me!";
/// Where the skip sends the player (by Terrova).
pub const SKIP_TO: [i32; 3] = [3141, 3089, 0];

/// `SkippyNPC.tick()` (it replaces NPC.tick: no base tick runs):
/// `RandomFunction.random(100) < 15`, the chat to send.
pub fn tick<H: content::Services>(h: &mut H) -> Result<Option<&'static str>> {
    Ok((content::random_below(h, 100)? < 15).then_some(CHAT))
}

fn text(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

/// `SkipTutorialDialogue`.
pub struct SkipTutorialDialogue;

/// The registered prototype.
pub fn prototype<H: TutorialHost>() -> Plugin<H> {
    Plugin::prototype(SkipTutorialDialogue)
}

impl<H: TutorialHost> PluginBody<H> for SkipTutorialDialogue {
    fn class_name(&self) -> &str {
        "SkipTutorialDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![SKIPPY])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, SkipTutorialDialogue).map(Some)
    }
    /// `setUnclosable(player, npcl(FRIENDLY, ...))`.
    fn open(&self, host: &mut H, this: &Plugin<H>, _: &[Arg<H>]) -> Result<bool> {
        let message = text(
            "Hey, would you like to skip to the end? Choose wisely! This is the only time you get this choice.",
        );
        let c = this.npcl(host, Some(FacialExpression::Friendly), Some(&message))?;
        let p = this.player().ok_or(d::Error::Null)?;
        stage::unclosable(host, &p, c)?;
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        match this.stage() {
            0 => {
                let options = content::java_plugin::lines(&[
                    "Yes, I'd like to skip the tutorial.",
                    "No, thanks.",
                ]);
                this.options(host, &options)?;
                this.set_stage(this.stage() + 1);
            }
            1 => match button {
                1 => {
                    this.end(host)?;
                    let p = this.player().ok_or(d::Error::Null)?;
                    content::Services::api_set_attribute(host, &p, STAGE_SAVE, Attr::Int(71))?;
                    stage::load(host, &p, 71, false)?;
                    host.tutorial_teleport(&p, SKIP_TO, TeleportType::Instant)?;
                }
                2 => this.end(host)?,
                _ => {}
            },
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
