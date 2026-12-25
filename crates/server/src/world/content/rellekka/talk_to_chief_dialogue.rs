//! `TalkToChiefDialogue` (content/region/fremennik/rellekka/dialogue/TalkToChiefDialogue.kt). Seven Rellekka
//! citizens (Borrokar, Freidir, Inga, Jennella, Lanzig, Pontak and Sassilik) who send an outerlander to Brundt until
//! The Fremennik Trials is complete.
//!
//! Checked against fixtures/talk-to-chief-dialogue (oracle/talk-to-chief-dialogue compiles it unchanged under the
//! quest kit's overlay; docs/fremennik-trials.md). The quest call is the quest framework's
//! (`rune_mysteries::quest_value`).
use crate::world::{
    content::{
        self,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{
        self as d, Arg, END_DIALOGUE, Error, FacialExpression as F, NodeHandle, Plugin, PluginBody,
        Result,
    },
};

/// `getIds()`: Borrokar, Freidir, Inga, Jennella, Lanzig, Pontak, Sassilik.
pub const CITIZENS: [i32; 7] = [1307, 1306, 1314, 1312, 1308, 1309, 1313];

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.fremennik.rellekka.dialogue.TalkToChiefDialogue",
    topic: "talk-to-chief-dialogue",
    live: true,
};

/// `TalkToChiefDialogue`, the registered prototype (ClassScanner: `TalkToChiefDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(TalkToChiefDialogue)
}

/// `TalkToChiefDialogue`: no state of its own.
pub struct TalkToChiefDialogue;

fn player_of<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(Error::Null)
}

impl<H: content::Host> PluginBody<H> for TalkToChiefDialogue {
    fn class_name(&self) -> &str {
        "TalkToChiefDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(CITIZENS.to_vec())
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, TalkToChiefDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        // `npc = args[0] as NPC`.
        content::java_plugin::npc_arg(this, args)?;
        let p = player_of(this)?;
        if quest_value(host, &p, "THE_FREMENNIK_TRIALS", QuestCall::ApiIsComplete)? == 0 {
            let l = d::text("I cannot speak to you outerlander! Talk to Brundt, the Chieftain!");
            this.npcl(host, Some(F::Annoyed), Some(&l))?;
            this.set_stage(END_DIALOGUE);
        } else {
            this.player_expr(
                host,
                Some(F::Friendly),
                &content::java_plugin::lines(&["Hello."]),
            )?;
            this.set_stage(0);
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        if this.stage() == 0 {
            this.npc_expr(
                host,
                Some(F::Friendly),
                &content::java_plugin::lines(&["Hello to you, too!"]),
            )?;
            this.set_stage(END_DIALOGUE);
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
