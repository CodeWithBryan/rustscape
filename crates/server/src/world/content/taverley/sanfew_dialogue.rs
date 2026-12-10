//! `SanfewDialogue` (content/region/asgarnia/taverley/dialogue/SanfewDialogue.java).
//! Sanfew (454), the druid in Taverley who prepares the purification ritual,
//! and the Druidic Ritual stages he drives: the ritual explained (stage 10 to
//! 20) and the four enchanted meats handed over (20 to 99).
//!
//! Checked against fixtures/sanfew-dialogue (oracle/sanfew-dialogue), which
//! compiles the class with the original Quest, QuestRepository and
//! DruidicRitual under the quest kit's overlay; docs/druidic-ritual.md has
//! the scope. Quest calls are Rune Mysteries' shared service
//! (`rune_mysteries::Host::rune_quest`); `Container.remove(Item...)` is its
//! original body over Mathias's `remove(item, false)` and `update()`
//! (`pisc::mathias_flaconry_dialogue::Host`).
use crate::world::{
    content::{
        self, Container,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
        pisc::mathias_flaconry_dialogue::Host as Removal,
        taverley::druidic_ritual::DRUIDIC_RITUAL,
    },
    dialogue::{
        self as d, Entity, Error, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result,
    },
};

/// `getIds()`: Sanfew.
pub const SANFEW: i32 = 454;
/// The enchanted beef, rat meat, bear meat and chicken.
pub const MEATS: [i32; 4] = [522, 523, 524, 525];

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.asgarnia.taverley.dialogue.SanfewDialogue",
    topic: "sanfew-dialogue",
    live: true,
};

/// `SanfewDialogue`, the registered prototype (ClassScanner: `SanfewDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(SanfewDialogue)
}

fn lines(l: &[&str]) -> d::Lines {
    content::java_plugin::lines(l)
}
/// `interpreter.sendDialogues(npc, expression, ...)`.
fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, x: Option<F>, l: &[&str]) -> Result<()> {
    let entity = this.npc().map(Entity::Npc);
    let interpreter = this.interpreter().ok_or(Error::Null)?;
    interpreter.send_dialogues_for(host, entity.as_ref(), F::or_unset(x), &lines(l))?;
    Ok(())
}
/// `interpreter.sendDialogues(player, expression, ...)`.
fn say<H: content::Host>(host: &mut H, this: &Plugin<H>, x: Option<F>, l: &[&str]) -> Result<()> {
    this.player_expr(host, x, &lines(l))?;
    Ok(())
}
fn player_of<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(Error::Null)
}
/// `player.getQuestRepository().getQuest(Quests.DRUIDIC_RITUAL).<call>`.
fn quest<H: content::Host>(host: &mut H, p: &NodeHandle, call: QuestCall) -> Result<i32> {
    quest_value(host, p, DRUIDIC_RITUAL, call)
}
/// `Container.containItems(ids...)`: `contains(id, 1)` of each until one
/// is missing.
fn contain_items<H: content::Host>(host: &mut H, p: &NodeHandle, ids: &[i32]) -> Result<bool> {
    for &id in ids {
        if !content::Services::container_contains(host, p, Container::Inventory, id, 1)? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// `SanfewDialogue`.
pub struct SanfewDialogue;

impl<H: content::Host> PluginBody<H> for SanfewDialogue {
    fn class_name(&self) -> &str {
        "SanfewDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![SANFEW])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, SanfewDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<bool> {
        content::java_plugin::npc_arg(this, args)?;
        npc(
            host,
            this,
            Some(F::HalfGuilty),
            &["What can I do for you young 'un?"],
        )?;
        this.set_stage(0);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let p = player_of(this)?;
        match this.stage() {
            0 => {
                if quest(host, &p, QuestCall::Stage)? == 20 {
                    let l = [
                        "Did you bring me the required ingredients for the",
                        "potion?",
                    ];
                    npc(host, this, Some(F::HalfAsking), &l)?;
                    this.set_stage(100);
                } else if quest(host, &p, QuestCall::Stage)? == 10 {
                    let l = [
                        "I've been sent to help purify the Varrock stone circle.",
                        "Actually, I don't need to speak to you.",
                    ];
                    this.options(host, &lines(&l))?;
                    this.set_stage(2);
                } else {
                    let l = ["Nothing... I'll just be on my way now."];
                    say(host, this, Some(F::HalfGuilty), &l)?;
                    this.set_stage(1);
                }
            }
            1 | 4 | 9 | 104 | 203 => this.end(host)?,
            2 => match button {
                1 => {
                    let l = [
                        "I've been sent to assist you with the ritual to purify the",
                        "Varrockian stone circle.",
                    ];
                    say(host, this, Some(F::HalfGuilty), &l)?;
                    this.set_stage(5);
                }
                2 => {
                    let l = ["Actually, I don't need to speak to you."];
                    say(host, this, Some(F::Neutral), &l)?;
                    this.set_stage(3);
                }
                _ => {}
            },
            3 => {
                let l = ["Well, we all make mistakes sometimes."];
                npc(host, this, Some(F::Friendly), &l)?;
                this.set_stage(4);
            }
            5 => {
                let l = [
                    "Well, what I'm struggling with right now is the meats",
                    "needed for the potion to honour Guthix. I need the raw",
                    "meat of four different animals for it, but not just any",
                    "old meats will do.",
                ];
                npc(host, this, Some(F::HalfGuilty), &l)?;
                this.set_stage(6);
            }
            6 => {
                let l = [
                    "Each meat has to be dipped individually into the",
                    "Cauldron of Thunder for it to work correctly.",
                ];
                npc(host, this, Some(F::HalfGuilty), &l)?;
                this.set_stage(7);
            }
            7 => {
                let l = ["Where can I find this cauldron?"];
                say(host, this, Some(F::Asking), &l)?;
                this.set_stage(8);
            }
            8 => {
                let l = [
                    "It is located somewhere in the mysterious underground",
                    "halls which are located somewhere in the woods just",
                    "South of here. They are too dangerous for me to go",
                    "myself however.",
                ];
                npc(host, this, Some(F::HalfGuilty), &l)?;
                quest(host, &p, QuestCall::SetStage(20))?;
                this.set_stage(9);
            }
            100 => {
                if contain_items(host, &p, &MEATS)? {
                    say(host, this, None, &["Yes, I have all four now!"])?;
                    this.set_stage(200);
                } else {
                    say(host, this, Some(F::HalfGuilty), &["No, not yet..."])?;
                    this.set_stage(101);
                }
            }
            101 => {
                let l = ["Well let me know when you do young 'un."];
                npc(host, this, Some(F::HalfGuilty), &l)?;
                this.set_stage(102);
            }
            102 => {
                say(host, this, Some(F::HalfGuilty), &["I'll get on with it."])?;
                this.set_stage(103);
            }
            103 => {
                npc(host, this, Some(F::HalfGuilty), &["Good, good."])?;
                this.set_stage(104);
            }
            200 => {
                let who = if d::Host::is_male(host, &p)? {
                    "lad"
                } else {
                    "lass"
                };
                let l = format!("Well hand 'em over then {who}!");
                npc(host, this, None, &[&l])?;
                this.set_stage(201);
            }
            201 => {
                let l = [
                    "Thank you so much adventurer! These meats will allow",
                    "our potion to honour Guthix to be completed, and bring",
                    "one step closer to reclaiming our stone circle!",
                ];
                npc(host, this, None, &l)?;
                this.set_stage(202);
            }
            202 => {
                // remove(new Item(522, 1), ...): the four items built in
                // order, then the original body of remove(Item...).
                let mut items = Vec::with_capacity(MEATS.len());
                for id in MEATS {
                    items.push(host.new_item_amount(id, 1)?);
                }
                for item in &items {
                    Removal::container_remove_fire(host, &p, Container::Inventory, item, false)?;
                }
                Removal::container_update(host, &p, Container::Inventory)?;
                quest(host, &p, QuestCall::SetStage(99))?;
                quest(host, &p, QuestCall::SyncTab)?;
                let l = [
                    "Now go and talk to Kaqemeex and he will introduce",
                    "you to the wonderful world of herblore and potion",
                    "making!",
                ];
                npc(host, this, None, &l)?;
                this.set_stage(203);
            }
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
