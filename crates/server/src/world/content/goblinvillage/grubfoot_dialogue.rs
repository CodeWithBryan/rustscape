//! `GrubfootDialogue` (content/region/asgarnia/goblinvillage/quest/goblindiplomacy/GrubfootDialogue.java).
//! Grubfoot (4495, and his orange, blue and brown forms 4497, 4498, 4496)
//! of the Goblin Village, by Goblin Diplomacy's stage: torn between the two
//! generals before the quest and at 10, unhappy in orange at 20 and in blue
//! at 30, lonely at 100; General Bentnoze (4493) tells him to shut up.
//!
//! Checked against fixtures/grubfoot-dialogue (oracle/grubfoot-dialogue),
//! which compiles the class under the quest kit's overlay with Goblin
//! Diplomacy base-only; docs/goblin-diplomacy.md has the scope. Quest calls
//! are Rune Mysteries' shared service. The class is not scanned:
//! GoblinDiplomacy's `newInstance` defines it ([`DEFINED_BY`]).
use super::goblin_diplomacy::GOBLIN_DIPLOMACY;
use crate::world::{
    content::{
        self,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{self as d, Error, NodeHandle, Plugin, PluginBody, Result},
};

/// `getIds()`: Grubfoot in his four armours.
pub const IDS: [i32; 4] = [4495, 4497, 4498, 4496];
/// General Bentnoze, who answers by id.
pub const BENTNOZE: i32 = 4493;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.asgarnia.goblinvillage.quest.goblindiplomacy.GrubfootDialogue",
    topic: "grubfoot-dialogue",
    live: true,
};

/// The scanned class whose `newInstance` registers [`PORT`]'s class:
/// GoblinDiplomacy's `definePlugins(..., new GrubfootDialogue())`.
pub const DEFINED_BY: &str = super::goblin_diplomacy::CLASS;

/// `GrubfootDialogue`, the registered prototype (`new GrubfootDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(GrubfootDialogue)
}

fn lines(l: &[&str]) -> d::Lines {
    content::java_plugin::lines(l)
}
/// DialoguePlugin's `npc(String...)`.
fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.npc_lines(host, &lines(l))?;
    Ok(())
}
/// DialoguePlugin's `player(String...)`.
fn player<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.player_lines(host, &lines(l))?;
    Ok(())
}
/// `interpreter.sendDialogues(4493, null, "Shut up Grubfoot!")`.
fn bentnoze<H: content::Host>(host: &mut H, this: &Plugin<H>) -> Result<()> {
    let interpreter = this.interpreter().ok_or(Error::Null)?;
    interpreter.send_dialogues(host, BENTNOZE, -1, false, &lines(&["Shut up Grubfoot!"]))?;
    Ok(())
}
/// `quest.getStage(player)` of the `quest` field `open` read.
fn stage_of<H: content::Host>(host: &mut H, this: &Plugin<H>) -> Result<i32> {
    let p: NodeHandle = this.player().ok_or(Error::Null)?;
    quest_value(host, &p, GOBLIN_DIPLOMACY, QuestCall::Stage)
}

/// `GrubfootDialogue`. Its `quest` field is the repository's quest object,
/// read again (`getStage`) by each call.
pub struct GrubfootDialogue;
impl<H: content::Host> PluginBody<H> for GrubfootDialogue {
    fn class_name(&self) -> &str {
        "GrubfootDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(IDS.to_vec())
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, GrubfootDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<bool> {
        content::java_plugin::npc_arg(this, args)?;
        let p = this.player().ok_or(Error::Null)?;
        quest_value(host, &p, GOBLIN_DIPLOMACY, QuestCall::Get)?;
        match stage_of(host, this)? {
            100 => npc(host, this, &["Me lonely."])?,
            30 => npc(host, this, &["Me not like this blue colour."])?,
            20 => npc(
                host,
                this,
                &[
                    "Me not like this orange armour. Make me look like that",
                    "thing.",
                ],
            )?,
            _ => npc(
                host,
                this,
                &["Grubfoot wear red armour! Grubfoot wear green", "armour!"],
            )?,
        }
        this.set_stage(0);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let to = |stage: i32| this.set_stage(stage);
        match (stage_of(host, this)?, this.stage()) {
            (100, 0) => {
                player(host, this, &["Why?"])?;
                to(1);
            }
            (100, 1) => {
                let l = [
                    "Other goblins in village follow either General Wartface",
                    "or General Bentnoze. Me try to follow both but then",
                    "me get left out of both groups.",
                ];
                npc(host, this, &l)?;
                to(2);
            }
            (100, 2) => {
                bentnoze(host, this)?;
                to(3);
            }
            (100, 3) => this.end(host)?,
            (30, 0) => {
                player(host, this, &["Why not?"])?;
                to(1);
            }
            (30, 1) => {
                npc(host, this, &["Me not know. It just make me feel..."])?;
                to(2);
            }
            (30, 2) => {
                player(host, this, &["Makes you feel blue?"])?;
                to(3);
            }
            (30, 3) => {
                npc(host, this, &["Makes me feel kinda of sad."])?;
                to(4);
            }
            (30, 4) | (20, 4) => {
                bentnoze(host, this)?;
                to(5);
            }
            (30, 5) | (20, 5) => this.end(host)?,
            (20, 0) => {
                player(host, this, &["Look like what thing?"])?;
                to(1);
            }
            (20, 1) => {
                npc(
                    host,
                    this,
                    &["That fruit thing. The one that orange. What it called?"],
                )?;
                to(2);
            }
            (20, 2) => {
                player(host, this, &["An orange?"])?;
                to(3);
            }
            (20, 3) => {
                let l = [
                    "That right. This armour make me look same colour as",
                    "orange-fruit.",
                ];
                npc(host, this, &l)?;
                to(4);
            }
            (100 | 30 | 20, _) => {}
            (_, 0) => {
                npc(host, this, &["Why they not make up their minds?"])?;
                to(1);
            }
            (_, 1) => {
                bentnoze(host, this)?;
                to(2);
            }
            (_, 2) => this.end(host)?,
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
