//! `KidnappedElenaDialogue` (content/region/kandarin/ardougne/quest/plaguecity/dialogue/KidnappedElenaDialogue.kt).
//! Elena (715) in the plague house cell: from Plague City stage 16 the
//! player frees her, which sets the quest to 99, the rescue varbit to 1 and
//! the Edmond tunnels varbit to 0.
//!
//! Checked against fixtures/kidnapped-elena-dialogue (oracle/kidnapped-elena-dialogue),
//! which compiles the class with the original PlagueCity under the quest
//! kit's overlay; docs/plague-city.md has the scope. Quest calls go through
//! Rune Mysteries' quest service; the rest is the dialogue library's and the
//! shared services.
use super::pc::{self, npcl, player_of, playerl};
use crate::world::{
    content,
    dialogue::{
        self as d, END_DIALOGUE, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result,
    },
};

/// `NPCs.KIDNAPPED_ELENA_715`.
pub const KIDNAPPED_ELENA: i32 = 715;
/// `Vars.VARBIT_QUEST_PLAGUE_CITY_EDMOND_TUNNELS`.
pub const VARBIT_EDMOND_TUNNELS: i32 = 1783;
/// `Vars.VARBIT_QUEST_PLAGUE_CITY_RESCUE_ELENA`.
pub const VARBIT_RESCUE_ELENA: i32 = 1784;

const GO_SEE_FATHER: &str = "Go and see my father, I'll make sure he adequately rewards you. Now I'd better leave while I still can.";

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.kandarin.ardougne.quest.plaguecity.dialogue.KidnappedElenaDialogue",
    topic: "kidnapped-elena-dialogue",
    live: true,
};

/// `KidnappedElenaDialogue`, the registered prototype (ClassScanner: `KidnappedElenaDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(KidnappedElenaDialogue)
}

/// `KidnappedElenaDialogue`.
pub struct KidnappedElenaDialogue;
impl<H: content::Host> PluginBody<H> for KidnappedElenaDialogue {
    fn class_name(&self) -> &str {
        "KidnappedElenaDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![KIDNAPPED_ELENA])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        pc::new_instance(host, player, KidnappedElenaDialogue)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<bool> {
        content::java_plugin::npc_arg(this, args)?;
        let p = player_of(this)?;
        if pc::repository_stage(host, &p)? >= 16 {
            let l = "Hi, you're free to go! Your kidnappers don't seem to be about right now.";
            playerl(host, this, F::Friendly, l, Some(1))?;
        } else {
            npcl(host, this, F::Friendly, GO_SEE_FATHER, Some(END_DIALOGUE))?;
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        match this.stage() {
            1 => npcl(
                host,
                this,
                F::Friendly,
                "Thank you, being kidnapped was so inconvenient. I was on my way back to East Ardougne with some samples, I want to see if I can diagnose a cure for this plague.",
                None,
            )?,
            2 => playerl(
                host,
                this,
                F::Friendly,
                "Well you can leave via the manhole near the gate.",
                None,
            )?,
            3 => npcl(host, this, F::Friendly, GO_SEE_FATHER, None)?,
            4 => {
                this.end(host)?;
                let p = player_of(this)?;
                pc::set_stage(host, &p, 99)?;
                pc::set_varbit(host, &p, VARBIT_RESCUE_ELENA, 1)?;
                pc::set_varbit(host, &p, VARBIT_EDMOND_TUNNELS, 0)?;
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
