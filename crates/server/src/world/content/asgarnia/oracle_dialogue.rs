//! `OracleDialogue` (content/region/asgarnia/dialogue/OracleDialogue.java).
//! The Oracle (746) on Ice Mountain: at Dragon Slayer's stage 20 the riddle
//! of the four items the Dwarven Mine's magic door takes; otherwise her
//! saying about books.
//!
//! Checked against fixtures/oracle-dialogue (oracle/oracle-dialogue), the
//! class compiled with the original Quest, QuestRepository and DragonSlayer
//! under the quest kit's overlay; docs/dragon-slayer.md has the scope.
use crate::world::{
    content::{
        self,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
        varrock::dragon_slayer::DRAGON_SLAYER,
    },
    dialogue::{self as d, Arg, Error, Plugin, PluginBody, Result},
};

/// `getIds()`: the Oracle.
pub const ORACLE: i32 = 746;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.asgarnia.dialogue.OracleDialogue",
    topic: "oracle-dialogue",
    live: true,
};

/// `OracleDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(OracleDialogue)
}

fn lines(l: &[&str]) -> d::Lines {
    content::java_plugin::lines(l)
}
fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.npc_lines(host, &lines(l))?;
    Ok(())
}
fn say<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.player_lines(host, &lines(l))?;
    Ok(())
}
/// `quest.getStage(player)` on the `quest` field (`getQuest` in `open`; a
/// null quest is a NullPointerException at each read).
fn stage<H: content::Host>(host: &mut H, this: &Plugin<H>) -> Result<i32> {
    let p = this.player().ok_or(Error::Null)?;
    quest_value(host, &p, DRAGON_SLAYER, QuestCall::Stage)
}

/// `OracleDialogue`.
pub struct OracleDialogue;

impl<H: content::Host> PluginBody<H> for OracleDialogue {
    fn class_name(&self) -> &str {
        "OracleDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![ORACLE])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<d::NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, OracleDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        content::java_plugin::npc_arg(this, args)?;
        if stage(host, this)? == 20 {
            say(
                host,
                this,
                &["I seek a piece of the map to the island of Crandor."],
            )?;
        } else {
            say(
                host,
                this,
                &["Can you impart your wise knowledge on me, O Oracle?"],
            )?;
        }
        this.set_stage(0);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        if stage(host, this)? == 20 {
            match this.stage() {
                0 => {
                    let l = [
                        "The map's behind a door below,",
                        "but entering is rather tough.",
                        "This is that you need to know:",
                        "You must use the following stuff.",
                    ];
                    npc(host, this, &l)?;
                    this.set_stage(1);
                }
                1 => {
                    let l = [
                        "First, a drink used by a mage.",
                        "Next, some worm string, changed to sheet.",
                        "Then, a small crustacean cage.",
                        "Last, a bowl that's not seen heat.",
                    ];
                    npc(host, this, &l)?;
                    this.set_stage(2);
                }
                2 => this.end(host)?,
                _ => {}
            }
        } else {
            match this.stage() {
                0 => {
                    let l = [
                        "Don't judge a book by its cover - judge it on its'",
                        "grammar and punctuation.",
                    ];
                    npc(host, this, &l)?;
                    this.set_stage(1);
                }
                1 => this.end(host)?,
                _ => {}
            }
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
