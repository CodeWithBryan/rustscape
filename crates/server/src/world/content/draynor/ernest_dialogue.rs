//! `ErnestDialogue` (content/region/misthalin/draynor/quest/ernest/ErnestDialogue.java).
//! Ernest (287), turned back from a chicken by Professor Oddenstein's
//! machine (the NPC the professor's pulse makes): his thanks, then the
//! dialogue's close clears him and finishes Ernest the Chicken (unless it is
//! complete).
//!
//! Checked against fixtures/ernest-the-chicken (oracle/ernest-the-chicken);
//! docs/ernest-the-chicken.md has the scope. Quest calls are Rune Mysteries'
//! shared service; `npc.clear()` is the Mage Training Arena's
//! (`mta_dialogues::Host::npc_clear`).
use super::ernest_the_chicken::ERNEST_THE_CHICKEN;
use crate::world::{
    content::{
        self,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
        minigame::mta_dialogues::Host as Mta,
        varrock::gc::{npc, say},
    },
    dialogue::{self as d, FacialExpression as F, Plugin, PluginBody, Result},
};

/// `getIds()`: Ernest.
pub const ERNEST: i32 = 287;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.draynor.quest.ernest.ErnestDialogue",
    topic: "ernest-the-chicken",
    live: true,
};

/// `ErnestDialogue`, the registered prototype (ClassScanner: `ErnestDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(ErnestDialogue)
}

const HG: Option<F> = Some(F::HalfGuilty);

/// `npc.clear()` of the dialogue's NPC (a null NPC fails).
fn clear<H: content::Host>(host: &mut H, this: &Plugin<H>) -> Result<()> {
    let n = this.npc().ok_or(d::Error::Null)?;
    Mta::npc_clear(host, &n)
}

/// `finish()`: the NPC cleared, then the quest finished unless complete.
fn finish<H: content::Host>(host: &mut H, this: &Plugin<H>) -> Result<()> {
    let p = this.player().ok_or(d::Error::Null)?;
    if quest_value(
        host,
        &p,
        ERNEST_THE_CHICKEN,
        QuestCall::RepositoryIsComplete,
    )? != 0
    {
        clear(host, this)?;
        return Ok(());
    }
    clear(host, this)?;
    quest_value(host, &p, ERNEST_THE_CHICKEN, QuestCall::Finish)?;
    Ok(())
}

/// `ErnestDialogue`.
pub struct ErnestDialogue;
impl<H: content::Host> PluginBody<H> for ErnestDialogue {
    fn class_name(&self) -> &str {
        "ErnestDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![ERNEST])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<d::NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, ErnestDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<bool> {
        content::java_plugin::npc_arg(this, args)?;
        let l = [
            "Thank you sir. It was dreadfully irritating being a",
            "chicken. How can I ever thank you?",
        ];
        npc(host, this, HG, &l)?;
        this.set_stage(1);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        match this.stage() {
            1 => {
                say(host, this, HG, &["Well a cash reward is always nice..."])?;
                this.set_stage(2);
            }
            2 => {
                npc(host, this, HG, &["Of course, of course."])?;
                this.set_stage(3);
            }
            3 => {
                clear(host, this)?;
                this.end(host)?;
            }
            _ => {}
        }
        Ok(true)
    }
    fn close(&self, host: &mut H, this: &Plugin<H>) -> Result<bool> {
        finish(host, this)?;
        this.base_close(host)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
