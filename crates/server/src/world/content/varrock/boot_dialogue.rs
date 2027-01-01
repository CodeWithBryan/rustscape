//! `BootDialogue` (content/region/misthalin/varrock/quest/familycrest/BootDialogue.kt). Boot (665), the dwarf
//! expert on gold: at stage 14 the way to the perfect gold (the Witchaven dungeon: stage 15); otherwise his name's
//! story.
//!
//! Checked against fixtures/boot-dialogue (oracle/boot-dialogue), which compiles the class with the original
//! FamilyCrest, Quest and QuestRepository under the quest kit's overlay; docs/family-crest.md has the scope.
use super::fc::{self, me, npc, npcx, options, player};
use crate::world::{
    content,
    dialogue::{self as d, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result},
};

/// `getIds()`: Boot.
pub const BOOT: i32 = 665;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.varrock.quest.familycrest.BootDialogue",
    topic: "boot-dialogue",
    live: true,
};

/// `BootDialogue`, the registered prototype (ClassScanner: `BootDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(BootDialogue)
}

const SHORT: &str = "Hello short person.";
const WHY: &str = "Why are you called Boot?";
const BOOT_STORY: [&str; 2] = [
    "I'm called Boot, because when I was very young, ",
    "I used to sleep, in a large boot.",
];

/// `BootDialogue`.
pub struct BootDialogue;
impl<H: content::Host> PluginBody<H> for BootDialogue {
    fn class_name(&self) -> &str {
        "BootDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![BOOT])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, BootDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<bool> {
        content::java_plugin::npc_arg(this, args)?;
        let p = me(this)?;
        let stage = fc::repository_stage(host, &p)?;
        npcx(host, this, F::OldNormal, &["Hello tall person."])?;
        this.set_stage(if stage != 14 { 1 } else { 2 });
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let to = |stage: i32| this.set_stage(stage);
        match this.stage() {
            1 => {
                options(host, this, &[SHORT, WHY])?;
                to(10);
            }
            2 => {
                options(
                    host,
                    this,
                    &[
                        "Hello. I'm in search of very high quality gold.",
                        SHORT,
                        WHY,
                    ],
                )?;
                to(20);
            }
            10 => match button {
                1 => {
                    player(host, this, &[SHORT])?;
                    to(1000);
                }
                2 => {
                    npcx(host, this, F::OldAngry1, &BOOT_STORY)?;
                    to(11);
                }
                _ => {}
            },
            11 => {
                player(host, this, &["Yeah, great, I didn't want your life story."])?;
                to(1000);
            }
            20 => match button {
                1 => {
                    npcx(
                        host,
                        this,
                        F::OldDefault,
                        &[
                            "High quality gold eh? Hmmm... ",
                            "Well, the very best quality gold that I know of ",
                            "can be found in an underground ruin near Witchaven.",
                        ],
                    )?;
                    to(21);
                }
                2 => {
                    player(host, this, &[SHORT])?;
                    to(1000);
                }
                3 => {
                    npcx(host, this, F::OldAngry1, &BOOT_STORY)?;
                    to(11);
                }
                _ => {}
            },
            21 => {
                npc(
                    host,
                    this,
                    &["I don't believe it's exactly easy to get to though..."],
                )?;
                to(1000);
                let p = me(this)?;
                fc::set_stage(host, &p, 15)?;
            }
            1000 => this.end(host)?,
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
