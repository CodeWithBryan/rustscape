//! `GemTraderDialogue` (content/region/desert/alkharid/dialogue/GemTraderDialogue.kt). The Al Kharid gem trader
//! (540): his greeting and shop and, at Family Crest's stage 12, Avan's whereabouts (stage 13).
//!
//! Checked against fixtures/gem-trader-dialogue (oracle/gem-trader-dialogue), which compiles the class with the
//! original FamilyCrest, Quest and QuestRepository under the quest kit's overlay; docs/family-crest.md has the scope.
//! The shop is the shared `npc.openShop(player)` service.
use crate::world::{
    content::{
        self,
        lumbridge::rune_mysteries::QuestCall,
        varrock::fc::{self, me, npc, options, player},
    },
    dialogue::{self as d, NodeHandle, Plugin, PluginBody, Result},
};

/// `NPCs.GEM_TRADER_540`.
pub const GEM_TRADER: i32 = 540;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.desert.alkharid.dialogue.GemTraderDialogue",
    topic: "gem-trader-dialogue",
    live: true,
};

/// `GemTraderDialogue`, the registered prototype (ClassScanner: `GemTraderDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(GemTraderDialogue)
}

const YES: &str = "Yes, please.";
const NO: &str = "No, thank you.";

/// `npc.openShop(player)`, its answer not read.
fn open_shop<H: content::Host>(host: &mut H, this: &Plugin<H>) -> Result<()> {
    let n = this.npc().ok_or(d::Error::Null)?;
    let p = me(this)?;
    host.open_shop(&n, &p)?;
    Ok(())
}

/// `GemTraderDialogue`.
pub struct GemTraderDialogue;
impl<H: content::Host> PluginBody<H> for GemTraderDialogue {
    fn class_name(&self) -> &str {
        "GemTraderDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![GEM_TRADER])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, GemTraderDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<bool> {
        content::java_plugin::npc_arg(this, args)?;
        let l = [
            "Good day to you, traveller.",
            "Would you be interested in buying some gems?",
        ];
        npc(host, this, &l)?;
        let p = me(this)?;
        let stage = fc::quest(host, &p, QuestCall::ApiStage)?;
        this.set_stage(if stage == 12 { 1 } else { 2 });
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let to = |stage: i32| this.set_stage(stage);
        match this.stage() {
            1 => {
                let l = [YES, NO, "I'm in search of a man named Avan Fitzharmon"];
                options(host, this, &l)?;
                to(10);
            }
            2 => {
                options(host, this, &[YES, NO])?;
                to(20);
            }
            10 | 20 => match button {
                1 => {
                    open_shop(host, this)?;
                    to(1000);
                }
                2 => {
                    player(host, this, &[NO])?;
                    to(1000);
                }
                3 if this.stage() == 10 => {
                    let l = [
                        "Fitzharmon, eh? Hmmm... If I'm not mistaken, ",
                        "that's the family name of a member ",
                        "of the Varrockian nobility.",
                    ];
                    npc(host, this, &l)?;
                    to(100);
                }
                _ => {}
            },
            100 => {
                let l = [
                    "You know, I HAVE seen someone of that",
                    " persuasion around here recently... ",
                    "wearing a 'poncey' yellow cape, he was.",
                ];
                npc(host, this, &l)?;
                fc::inc(this);
            }
            101 => {
                let l = [
                    "Came in here all la-di-dah, high and mighty,",
                    "asking for jewellery made from 'perfect gold' - ",
                    "whatever that is - like 'normal' gold just isn't ",
                    "good enough for 'little lord fancy pants' there!",
                ];
                npc(host, this, &l)?;
                fc::inc(this);
            }
            102 => {
                let l = [
                    "I told him to head to the desert 'cos ",
                    "I know there's gold out there, in them there sand dunes. ",
                    "And if it's not up to his lordship's ",
                    "high standards of 'gold perfection', then...",
                ];
                npc(host, this, &l)?;
                fc::inc(this);
            }
            103 => {
                let l = [
                    "Well, maybe we'll all get lucky ",
                    "and the scorpions will deal with him.",
                ];
                npc(host, this, &l)?;
                to(1000);
                let p = me(this)?;
                fc::quest(host, &p, QuestCall::ApiSetStage(13))?;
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
