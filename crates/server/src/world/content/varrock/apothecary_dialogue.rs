//! `ApothecaryDialogue` (content/region/misthalin/varrock/dialogue/ApothecaryDialogue.java).
//! The Apothecary (638) in Varrock: the strength potion (a red spiders'
//! eggs, a limpwurt root and 5 coins: the potion and the Varrock diary's
//! task), the other topics, and Romeo & Juliet's Cadava potion (stage 40:
//! the berries asked for, 50; the berries handed over at 50 or 60: the
//! potion, 60).
//!
//! Checked against fixtures/apothecary-dialogue (oracle/apothecary-dialogue),
//! which compiles the class with RomeoJuliet under the quest kit's overlay;
//! docs/romeo-juliet.md has the scope. Quest calls are Rune Mysteries'
//! shared service (with its `GroundItemManager.create`), the removal of the
//! ingredients Mathias's `remove(Item...)`, the diary the Lumbridge Guide's
//! `finishTask`.
use super::romeo_juliet::ROMEO_JULIET;
use crate::world::{
    content::{
        self, Container,
        global::estate_agent_dialogue::varrock_diary,
        lumbridge::{
            lumbridge_guide_dialogue::Host as Guide,
            rune_mysteries::{Host as Rm, QuestCall, quest_value},
            tutors::Host as Tutors,
        },
        pisc::mathias_flaconry_dialogue::Host as Remove,
    },
    dialogue::{self as d, Error, NodeHandle, Plugin, PluginBody, Result, text},
    dialogue_dsl as dsl,
};

/// `getIds()`: the Apothecary.
pub const APOTHECARY: i32 = 638;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.varrock.dialogue.ApothecaryDialogue",
    topic: "apothecary-dialogue",
    live: true,
};

/// `POTION_ITEMS`: the red spiders' eggs, the limpwurt root and 5 coins.
const POTION_ITEMS: [(i32, i32); 3] = [(223, 1), (225, 1), (995, 5)];
/// `POTION` (a strength potion), `UNKNOWN_POTION`, `CADAVA_BERRIES`, `CADAVA_POTION`.
const POTION: i32 = 115;
const UNKNOWN_POTION: i32 = 195;
pub const CADAVA_BERRIES: i32 = 753;
pub const CADAVA_POTION: i32 = 756;

/// `ApothecaryDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(ApothecaryDialogue)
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
/// `interpreter.sendDialogues(npc, null, ...)`.
fn npc_null<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    content::java_plugin::npc(host, this, None, &lines(l))
}
/// `interpreter.sendDialogues(player, null, ...)`.
fn player_null<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    content::java_plugin::player(host, this, None, &lines(l))
}
fn me<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(Error::Null)
}
/// `player.getQuestRepository().getQuest(Quests.ROMEO_JULIET).<call>`.
fn quest<H: content::Host>(host: &mut H, p: &NodeHandle, call: QuestCall) -> Result<i32> {
    quest_value(host, p, ROMEO_JULIET, call)
}
fn has<H: content::Host>(host: &mut H, p: &NodeHandle, c: Container, id: i32) -> Result<bool> {
    content::Services::container_contains(host, p, c, id, 1)
}
fn item<H: content::Host>(host: &mut H, this: &Plugin<H>, id: i32, m: &str) -> Result<()> {
    content::java_plugin::item(host, this, id, m)
}

/// `ApothecaryDialogue`.
pub struct ApothecaryDialogue;
impl<H: content::Host> PluginBody<H> for ApothecaryDialogue {
    fn class_name(&self) -> &str {
        "ApothecaryDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![APOTHECARY])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, ApothecaryDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<bool> {
        content::java_plugin::npc_arg(this, args)?;
        let p = me(this)?;
        const SEARCH: [&str; 2] = [
            "Keep searching for those Cadava berries. They're needed",
            "for the potion.",
        ];
        const BREW: [&str; 2] = [
            "I am the Apothecary. I brew potions.",
            "Do you need anything specific?",
        ];
        if quest(host, &p, QuestCall::Stage)? == 40 {
            player_null(host, this, &["Apothecary. Father Lawrence sent me."])?;
            this.set_stage(500);
            return Ok(true);
        }
        if quest(host, &p, QuestCall::Stage)? == 50 {
            if !has(host, &p, Container::Inventory, CADAVA_BERRIES)? {
                npc(host, this, &SEARCH)?;
                this.set_stage(507);
            } else {
                npc(host, this, &["Well done. You have the berries."])?;
                this.set_stage(637);
            }
            return Ok(true);
        }
        if quest(host, &p, QuestCall::Stage)? == 60 {
            if !has(host, &p, Container::Inventory, CADAVA_POTION)?
                && !has(host, &p, Container::Bank, CADAVA_POTION)?
            {
                if has(host, &p, Container::Inventory, CADAVA_BERRIES)? {
                    npc(host, this, &["Well done. You have the berries."])?;
                    this.set_stage(637);
                } else {
                    npc(host, this, &SEARCH)?;
                    this.set_stage(507);
                }
                return Ok(true);
            }
            // The potion held or banked: the greeting, sent twice.
            npc(host, this, &BREW)?;
        }
        npc(host, this, &BREW)?;
        this.set_stage(1);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let to = |stage: i32| this.set_stage(stage);
        let p = me(this)?;
        match this.stage() {
            1 => {
                let l = [
                    "Can you make a strength potion?",
                    "Do you know a potion to make hair fall out?",
                    "Have you got any good potions to give away?",
                    "Can you make a potion that makes it seem like I'm dead?",
                ];
                this.options(host, &lines(&l))?;
                to(2);
            }
            2 => match button {
                1 => {
                    player(host, this, &["Can you make a strength potion?"])?;
                    to(10);
                }
                2 => {
                    player(host, this, &["Do you know a potion to make hair fall out?"])?;
                    to(20);
                }
                3 => {
                    player(host, this, &["Have you got any good potions to give away?"])?;
                    to(140);
                }
                4 => {
                    player(
                        host,
                        this,
                        &["Can you make a potion that makes it seems like I'm dead?"],
                    )?;
                    to(40);
                }
                _ => {}
            },
            10 => {
                // `containItems(223, 225)`: each `contains(id, 1)` until one is missing.
                if has(host, &p, Container::Inventory, 223)?
                    && has(host, &p, Container::Inventory, 225)?
                {
                    npc(
                        host,
                        this,
                        &["Certainly, just hand over the ingredients and 5 coins."],
                    )?;
                    to(50);
                    return Ok(true);
                }
                let l = [
                    "Yes, but the ingredients are a little hard to find. If you",
                    "ever get them I will make it for you, for a fee.",
                ];
                npc(host, this, &l)?;
                to(11);
            }
            50 => {
                if !content::Services::container_contains(host, &p, Container::Inventory, 995, 5)? {
                    this.end(host)?;
                    let dispatch = d::Host::dispatch(host, &p)?;
                    dsl::Host::dispatch_message(
                        host,
                        dispatch,
                        text("You need 5 gold coins to do that."),
                    )?;
                    return Ok(true);
                }
                let l = lines(&["You hand over the ingredients and money."]);
                this.interpreter()
                    .ok_or(Error::Null)?
                    .send_dialogue(host, Some(&l))?;
                to(51);
            }
            51 => {
                // `remove(Item...)`: each removed without the listener, then `update()`.
                let mut all = true;
                for (id, amount) in POTION_ITEMS {
                    let i = Tutors::constant_item(host, id, amount)?;
                    if !Remove::container_remove_fire(host, &p, Container::Inventory, &i, false)? {
                        all = false;
                    }
                }
                Remove::container_update(host, &p, Container::Inventory)?;
                if all {
                    let potion = Tutors::constant_item(host, POTION, 1)?;
                    content::Services::container_add(host, &p, Container::Inventory, &potion)?;
                    this.end(host)?;
                    Guide::finish_diary_task(host, &p, varrock_diary(), 1, 0)?;
                }
            }
            11 => {
                player(host, this, &["So what are the ingredients?"])?;
                to(12);
            }
            12 => {
                let l = [
                    "You'll need to find the eggs of the deadly red spider and a",
                    "limpwurt root.",
                ];
                npc(host, this, &l)?;
                to(13);
            }
            13 => {
                npc(host, this, &["Oh and you'll have to pay me 5 coins."])?;
                to(14);
            }
            14 => {
                player(host, this, &["Ok, I'll look out for them."])?;
                to(15);
            }
            15 | 21 | 31 | 43 | 141 | 507 => this.end(host)?,
            20 => {
                let l = [
                    "I do indeed. I gave it to my mother. That's why I now live",
                    "alone.",
                ];
                npc(host, this, &l)?;
                to(21);
            }
            30 => {
                npc(host, this, &["Ok then. Try this potion."])?;
                let potion = Tutors::constant_item(host, UNKNOWN_POTION, 1)?;
                content::Services::container_add(host, &p, Container::Inventory, &potion)?;
                to(31);
            }
            40 => {
                let l = [
                    "What a strange and morbid request! I can as it happens.",
                    "The berry of the cadava bush, prepared properly, will",
                    "induce a coma so deep that you will seem to be dead. It's",
                    "very dangerous.",
                ];
                npc(host, this, &l)?;
                to(41);
            }
            41 => {
                let l = [
                    "I have the other ingredients, but I'll need you to bring me",
                    "one bunch of cadava berries.",
                ];
                npc(host, this, &l)?;
                to(42);
            }
            42 => {
                player(host, this, &["I'll bear that in mind."])?;
                to(43);
            }
            140 => {
                npc(host, this, &["Sorry, charity is not my strong point."])?;
                to(141);
            }
            500 => {
                player_null(
                    host,
                    this,
                    &["I need a Cadava potion to help Romeo and Juliet."],
                )?;
                to(501);
            }
            501 => {
                npc_null(
                    host,
                    this,
                    &["Cadava potion. It's pretty nasty. And hard to make."],
                )?;
                to(502);
            }
            502 => {
                npc_null(
                    host,
                    this,
                    &[
                        "Wing of rat, tail of frog.",
                        "Ear of snake and horn of dog.",
                    ],
                )?;
                to(503);
            }
            503 => {
                npc_null(
                    host,
                    this,
                    &["I have all that, but I need some Cadava berries."],
                )?;
                to(504);
            }
            504 => {
                npc_null(
                    host,
                    this,
                    &["You will have to find them while I get the rest ready."],
                )?;
                to(505);
            }
            505 => {
                let l = [
                    "Bring them here when you have them. But be careful.",
                    "They are nasty.",
                ];
                npc_null(host, this, &l)?;
                to(506);
            }
            506 => {
                quest(host, &p, QuestCall::SetStage(50))?;
                player_null(host, this, &["Ok, thanks."])?;
                to(507);
            }
            637 => {
                item(host, this, CADAVA_BERRIES, "You hand over the berries.")?;
                to(638);
            }
            638 => {
                let berries = Tutors::constant_item(host, CADAVA_BERRIES, 1)?;
                if content::Services::container_remove(host, &p, Container::Inventory, &berries)? {
                    npc(host, this, &["Phew! Here is what you need."])?;
                }
                to(639);
            }
            639 => {
                let potion = Tutors::constant_item(host, CADAVA_POTION, 1)?;
                if !content::Services::container_add(host, &p, Container::Inventory, &potion)? {
                    let at = dsl::Host::location(host, &p)?.ok_or(Error::Null)?;
                    Rm::ground_create(host, &p, &potion, &at)?;
                }
                item(
                    host,
                    this,
                    CADAVA_POTION,
                    "The Apothecary gives you a Cadava potion.",
                )?;
                to(640);
            }
            640 => {
                quest(host, &p, QuestCall::SetStage(60))?;
                this.end(host)?;
            }
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
