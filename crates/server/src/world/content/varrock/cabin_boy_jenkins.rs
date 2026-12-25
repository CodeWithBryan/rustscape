//! `CabinBoyJenkins` (content/region/misthalin/varrock/quest/dragonslayer/CabinBoyJenkins.java).
//! Jenkins (6085), the Lady Lumbridge's cabin boy: at Dragon Slayer's stage
//! 20 he points the player to Ned in Draynor; at 30 and 40 Ned (918) calls
//! "Splice the mainsail!" and Jenkins answers; at any other stage nothing is
//! sent.
//!
//! Checked against fixtures/cabin-boy-jenkins (oracle/cabin-boy-jenkins),
//! the class compiled with the original Quest, QuestRepository and
//! DragonSlayer under the quest kit's overlay; docs/dragon-slayer.md has the
//! scope. `getQuestStage` is Rune Mysteries' shared quest service.
use crate::world::{
    content::{
        self,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
        varrock::dragon_slayer::DRAGON_SLAYER,
    },
    dialogue::{self as d, Arg, Error, FacialExpression, Plugin, PluginBody, Result},
};

/// `getIds()`: Jenkins.
pub const JENKINS: i32 = 6085;
/// The NPC whose head speaks "Splice the mainsail!": Ned on the ship.
pub const SHIP_NED: i32 = 918;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.varrock.quest.dragonslayer.CabinBoyJenkins",
    topic: "cabin-boy-jenkins",
    live: true,
};

/// `CabinBoyJenkins`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(CabinBoyJenkins)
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
/// `getQuestStage(player, Quests.DRAGON_SLAYER)`.
fn stage<H: content::Host>(host: &mut H, this: &Plugin<H>) -> Result<i32> {
    let p = this.player().ok_or(Error::Null)?;
    quest_value(host, &p, DRAGON_SLAYER, QuestCall::ApiStage)
}

/// `CabinBoyJenkins`.
pub struct CabinBoyJenkins;

impl<H: content::Host> PluginBody<H> for CabinBoyJenkins {
    fn class_name(&self) -> &str {
        "CabinBoyJenkins"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![JENKINS])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<d::NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, CabinBoyJenkins).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        content::java_plugin::npc_arg(this, args)?;
        match stage(host, this)? {
            20 => {
                npc(host, this, &["Ahoy! Whay d'ye think of yer ship then?"])?;
                this.set_stage(0);
            }
            30 | 40 => {
                let interpreter = this.interpreter().ok_or(Error::Null)?;
                let expression = FacialExpression::or_unset(None);
                interpreter.send_dialogues(
                    host,
                    SHIP_NED,
                    expression,
                    false,
                    &lines(&["Splice the mainsail!"]),
                )?;
                this.set_stage(0);
            }
            _ => {}
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let next = |s: i32| this.set_stage(s);
        match stage(host, this)? {
            30 | 40 => match this.stage() {
                0 => {
                    npc(host, this, &["Aye aye, cap'n!"])?;
                    next(1);
                }
                1 => this.end(host)?,
                _ => {}
            },
            20 => match this.stage() {
                0 => {
                    say(host, this, &["Can you sail this ship to Crandor?"])?;
                    next(1);
                }
                1 => {
                    let l = [
                        "Not me, sir! I'm just an 'umble cabin boy. You'll need",
                        "a proper cap'n.",
                    ];
                    npc(host, this, &l)?;
                    next(2);
                }
                2 => {
                    say(host, this, &["Where can I find a captain?"])?;
                    next(3);
                }
                3 => {
                    let l = [
                        "The cap'ns round 'ere seem to be a mite scared of",
                        "Crandor. I ask 'em why and they just say it was afore",
                        "my time,",
                    ];
                    npc(host, this, &l)?;
                    next(4);
                }
                4 => {
                    this.end(host)?;
                    let l = [
                        "but there is one cap'n I reckon might 'elp. I 'eard",
                        "there's a retired 'un who lives in Draynor Village who's",
                        "so desperate to sail again 'ed' take any job.",
                    ];
                    npc(host, this, &l)?;
                    next(5);
                }
                5 => {
                    let l = [
                        "I can't remember 'is name, but 'e lives in Draynor",
                        "Village an' makes rope.",
                    ];
                    npc(host, this, &l)?;
                    next(6);
                }
                6 => this.end(host)?,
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
