//! `ThuroDialogue` (content/region/asgarnia/dialogue/ThuroDialogue.java).
//! Thurgo (604), the Imcando dwarf south of Port Sarim: the Skillcape of
//! Smithing (a level-99 smith buys it for 99,000 coins) and The Knight's
//! Sword's middle stages (the redberry pie at 20: stage 30; the sword asked
//! for at 30: 40; the portrait at 50: 60; the blurite ore and two iron bars
//! made into the blurite sword at 60).
//!
//! Checked against fixtures/thuro-dialogue (oracle/thuro-dialogue), which
//! compiles the class with TheKnightsSword under the quest kit's overlay;
//! docs/the-knights-sword.md has the scope. Quest calls are Rune Mysteries'
//! shared service; the skill reads are the tutors'.
use crate::world::content::falador::the_knights_sword::{
    BLURITE_SWORD, PORTRAIT, THE_KNIGHTS_SWORD,
};
use crate::world::{
    content::{
        self, Attr, Container,
        lumbridge::{
            rune_mysteries::{QuestCall, quest_value},
            tutors::Host as Tutors,
        },
        varrock::gc,
    },
    dialogue::{self as d, Error, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result},
};

/// `getIds()`: Thurgo.
pub const THURGO: i32 = 604;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.asgarnia.dialogue.ThuroDialogue",
    topic: "thuro-dialogue",
    live: true,
};

/// `ITEMS`: the Skillcape of Smithing, trimmed, and its hood.
const ITEMS: [i32; 3] = [9795, 9796, 9797];
/// `COINS`: 99,000.
const COINS: (i32, i32) = (995, 99000);
/// `REDBERRY_PIE`.
pub const REDBERRY_PIE: i32 = 2325;
/// `BLURITE_ORE`.
pub const BLURITE_ORE: i32 = 668;
/// `IRON_BARS`: two.
pub const IRON_BARS: (i32, i32) = (2351, 2);
/// `Skills.SMITHING`.
const SMITHING: i32 = 13;
/// The attribute the cape's questions set.
const CAPE_TALK: &str = "thurgo:1";

/// `ThuroDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(ThuroDialogue)
}

fn lines(l: &[&str]) -> d::Lines {
    content::java_plugin::lines(l)
}
/// `interpreter.sendDialogues(player, HALF_GUILTY, ...)`.
fn say<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    content::java_plugin::player(host, this, Some(F::HalfGuilty), &lines(l))
}
/// `interpreter.sendDialogues(npc, OLD_NORMAL, ...)`.
fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    content::java_plugin::npc(host, this, Some(F::OldNormal), &lines(l))
}
/// `interpreter.sendDialogue(...)`.
fn plain<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.interpreter()
        .ok_or(Error::Null)?
        .send_dialogue(host, Some(&lines(l)))?;
    Ok(())
}
/// `interpreter.sendOptions("Select an Option", ...)`.
fn options<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    content::java_plugin::options(host, this, "Select an Option", l)
}
fn me<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(Error::Null)
}
fn quest<H: content::Host>(host: &mut H, this: &Plugin<H>, call: QuestCall) -> Result<i32> {
    quest_value(host, &me(this)?, THE_KNIGHTS_SWORD, call)
}
/// `player.getInventory().containsItem(<static Item>)`.
fn holds<H: content::Host>(host: &mut H, p: &NodeHandle, (id, amount): (i32, i32)) -> Result<bool> {
    let item = Tutors::constant_item(host, id, amount)?;
    content::Services::container_contains_item(host, p, Container::Inventory, &item)
}
/// `player.getInventory().remove(<static Item>)`.
fn take<H: content::Host>(host: &mut H, p: &NodeHandle, (id, amount): (i32, i32)) -> Result<bool> {
    let item = Tutors::constant_item(host, id, amount)?;
    content::Services::container_remove(host, p, Container::Inventory, &item)
}
/// `player.getInventory().add(<static Item>)`.
fn give<H: content::Host>(host: &mut H, p: &NodeHandle, id: i32) -> Result<bool> {
    let item = Tutors::constant_item(host, id, 1)?;
    content::Services::container_add(host, p, Container::Inventory, &item)
}

/// `ThuroDialogue`.
pub struct ThuroDialogue;
impl<H: content::Host> PluginBody<H> for ThuroDialogue {
    fn class_name(&self) -> &str {
        "ThuroDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![THURGO])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, ThuroDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<bool> {
        content::java_plugin::npc_arg(this, args)?;
        // `quest = getQuest(...)`: a null quest fails only at a read.
        content::lumbridge::rune_mysteries::Host::rune_quest(
            host,
            &me(this)?,
            THE_KNIGHTS_SWORD,
            QuestCall::Get,
        )?;
        content::Services::remove_attribute_key(host, &me(this)?, CAPE_TALK)?;
        // `switch (quest.getStage(player)) { default: ... }`.
        quest(host, this, QuestCall::Stage)?;
        let l = ["Skillcape of Smithing.", "Something else."];
        content::java_plugin::options(host, this, "Ask a Question", &l)?;
        this.set_stage(0);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let p = me(this)?;
        // `stage == 0 && buttonId == 1 || player.getAttribute("thurgo:1", false)`.
        let cape = this.stage() == 0 && button == 1
            || match content::Services::attribute(host, &p, CAPE_TALK)? {
                None => false,
                Some(Attr::Bool(b)) => b,
                Some(_) => return Err(Error::Cast),
            };
        if cape {
            skillcape(host, this, button, true)?;
            return Ok(true);
        }
        match quest(host, this, QuestCall::Stage)? {
            60 => sixty(host, this, &p)?,
            50 => fifty(host, this, &p)?,
            40 => match this.stage() {
                0 => {
                    say(host, this, &["About that sword..."])?;
                    this.set_stage(1);
                }
                1 => {
                    npc(
                        host,
                        this,
                        &["Have you got a picture of the sword for me yet?"],
                    )?;
                    this.set_stage(2);
                }
                2 => {
                    say(host, this, &["Sorry, not yet."])?;
                    this.set_stage(3);
                }
                3 => {
                    npc(host, this, &["Well, come back when you do."])?;
                    this.set_stage(4);
                }
                4 => this.end(host)?,
                _ => {}
            },
            30 => thirty(host, this)?,
            20 => twenty(host, this, &p, button)?,
            _ => skillcape(host, this, button, false)?,
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// The skillcape branch: `first` is the attribute's branch (with its
/// `containsItem(COINS)` check and the attribute set), else the quest
/// switch's `default`.
fn skillcape<H: content::Host>(
    host: &mut H,
    this: &Plugin<H>,
    button: i32,
    first: bool,
) -> Result<()> {
    let to = |stage: i32| this.set_stage(stage);
    let p = me(this)?;
    match this.stage() {
        0 => match button {
            1 => {
                let l = ["That's an unusual cape you're wearing, what is it?"];
                say(host, this, &l)?;
                to(10);
                if first {
                    content::Services::put_attribute(host, &p, CAPE_TALK, Attr::Bool(true))?;
                }
            }
            2 => {
                plain(
                    host,
                    this,
                    &["Thurgo doesn't appear to be interested in talking."],
                )?;
                to(9000);
            }
            _ => {}
        },
        10 => {
            let l = [
                "It's a Skillcape of Smithing. Shows that I am a master",
                "blacksmith, but of course that's only to be expected. I",
                "am an Imcando dwarf after all and everybody knows",
                "we're the best blacksmiths.",
            ];
            npc(host, this, &l)?;
            to(11);
        }
        9000 | 14 | 16 => this.end(host)?,
        11 => {
            if Tutors::skill_level(host, &p, SMITHING)? == 99 {
                let l = [
                    "Wow! An adventurer who is as skilled as me",
                    "would you like to purchase a Skillcape of",
                    "smithing for 99,000 coins?",
                ];
                npc(host, this, &l)?;
                to(12);
                return Ok(());
            }
            this.end(host)?;
        }
        12 => {
            options(host, this, &["Yes, please.", "No, thanks."])?;
            to(13);
        }
        13 => match button {
            1 => {
                say(host, this, &["Yes, please."])?;
                to(15);
            }
            2 => {
                say(host, this, &["No, thanks."])?;
                to(14);
            }
            _ => {}
        },
        15 => {
            if content::Services::container_free_slots(host, &p, Container::Inventory)? < 2 {
                say(
                    host,
                    this,
                    &["Sorry, I don't have enough room in my inventory."],
                )?;
                to(14);
                return Ok(());
            }
            if first && !holds(host, &p, COINS)? {
                this.end(host)?;
                return Ok(());
            }
            if !take(host, &p, COINS)? {
                say(host, this, &["Sorry, I don't seem to have enough coins."])?;
                to(14);
                return Ok(());
            }
            let cape = if Tutors::mastered_skills(host, &p)? > 1 {
                ITEMS[1]
            } else {
                ITEMS[0]
            };
            give(host, &p, cape)?;
            give(host, &p, ITEMS[2])?;
            npc(
                host,
                this,
                &["There you go! You're truley a master of Smithing."],
            )?;
            to(16);
        }
        _ => {}
    }
    Ok(())
}

/// Stage 60: the materials and the sword.
fn sixty<H: content::Host>(host: &mut H, this: &Plugin<H>, p: &NodeHandle) -> Result<()> {
    let to = |stage: i32| this.set_stage(stage);
    match this.stage() {
        0 => {
            say(host, this, &["About that sword..."])?;
            to(1);
        }
        1 => {
            let has = |host: &mut H, c: Container| {
                content::Services::container_contains(host, p, c, BLURITE_SWORD, 1)
            };
            if has(host, Container::Inventory)?
                || has(host, Container::Equipment)?
                || has(host, Container::Bank)?
            {
                say(
                    host,
                    this,
                    &["Thanks for all your help in getting it for me!"],
                )?;
                to(9);
            } else {
                npc(
                    host,
                    this,
                    &["How are you doing finding those sword materials?"],
                )?;
                to(2);
            }
        }
        2 => {
            if holds(host, p, (BLURITE_ORE, 1))? && holds(host, p, IRON_BARS)? {
                say(host, this, &["I have them right here."])?;
                to(5);
            } else if holds(host, p, (BLURITE_ORE, 1))? {
                say(host, this, &["I don't have enough iron bars..."])?;
                to(3);
            } else {
                say(host, this, &["I don't have any blurite ore yet..."])?;
                to(3);
            }
        }
        3 => {
            npc(host, this, &["Better go get some then, huh?"])?;
            to(4);
        }
        4 | 8 | 10 => this.end(host)?,
        5 => {
            let l = [
                "You give the blurite ore and two iron bars to Thurgo. Thurgo starts",
                "to make the sword. Thurgo hands you a sword.",
            ];
            plain(host, this, &l)?;
            to(6);
        }
        6 => {
            if take(host, p, (BLURITE_ORE, 1))? && take(host, p, IRON_BARS)? {
                say(host, this, &["Thank you very much!"])?;
                give(host, p, BLURITE_SWORD)?;
                to(7);
            }
        }
        7 => {
            npc(
                host,
                this,
                &["Just remember to call in with more pie some time!"],
            )?;
            to(8);
        }
        9 => {
            npc(host, this, &["No worries mate."])?;
            to(10);
        }
        _ => {}
    }
    Ok(())
}

/// Stage 50: the portrait (stage 4 has no case: the dialogue stays open).
fn fifty<H: content::Host>(host: &mut H, this: &Plugin<H>, p: &NodeHandle) -> Result<()> {
    let to = |stage: i32| this.set_stage(stage);
    match this.stage() {
        0 => {
            if content::Services::container_contains(host, p, Container::Inventory, PORTRAIT, 1)? {
                let l = [
                    "I have found a picture of the sword I would like you to",
                    "make.",
                ];
                say(host, this, &l)?;
                to(5);
            } else {
                say(host, this, &["About that sword..."])?;
                to(1);
            }
        }
        1 => {
            npc(
                host,
                this,
                &["Have you got a picture of the sword for me yet?"],
            )?;
            to(2);
        }
        2 => {
            say(host, this, &["Sorry, not yet."])?;
            to(3);
        }
        3 => {
            npc(host, this, &["Well, come back when you do."])?;
            to(4);
        }
        5 => {
            plain(
                host,
                this,
                &["You give the portrait to Thurgo. Thurgo studies the portrait."],
            )?;
            to(6);
        }
        6 => {
            let l = [
                "Ok. You'll need to get me some stuff in order for me",
                "to make this.",
            ];
            npc(host, this, &l)?;
            to(7);
        }
        7 => {
            let l = [
                "I'll need two iron bars to make the sword to start with.",
                "I'll also need an ore called blurite. It's useless for",
                "making actual weapons for fighting with except",
                "crossbows, but I'll need some as decoration for the hilt.",
            ];
            npc(host, this, &l)?;
            to(8);
        }
        8 => {
            let l = [
                "It is fairly rare sort of ore... The only place I know",
                "where to get it is under this cliff here...",
            ];
            npc(host, this, &l)?;
            to(9);
        }
        9 => {
            npc(
                host,
                this,
                &["But it is guarded by a very powerful ice giant."],
            )?;
            to(10);
        }
        10 => {
            let l = [
                "Most of the rocks in that cliff are pretty useless, and",
                "don't contain much of anything, but there's",
                "DEFINITELY some blurite in there.",
            ];
            npc(host, this, &l)?;
            to(11);
        }
        11 => {
            let l = [
                "You'll need a little bit of mining experience to be able to",
                "find it.",
            ];
            npc(host, this, &l)?;
            to(12);
        }
        12 => {
            say(host, this, &["Ok. I'll go and find them then."])?;
            to(13);
        }
        13 => {
            let portrait = gc::new_item(host, PORTRAIT)?;
            if content::Services::container_remove(host, p, Container::Inventory, &portrait)? {
                quest(host, this, QuestCall::SetStage(60))?;
                this.end(host)?;
            }
        }
        _ => {}
    }
    Ok(())
}

/// Stage 30: the sword asked for.
fn thirty<H: content::Host>(host: &mut H, this: &Plugin<H>) -> Result<()> {
    let to = |stage: i32| this.set_stage(stage);
    match this.stage() {
        0 => {
            say(host, this, &["Can you make me a special sword?"])?;
            to(1);
        }
        1 => {
            let l = [
                "Well, after bringing me my favorite food I guess I",
                "should give it a go. What sort of sword is it?",
            ];
            npc(host, this, &l)?;
            to(2);
        }
        2 => {
            let l = [
                "I need you to make a sword for one of Falador's",
                "knights. He had one which was passed down through five",
                "generations, but his squire has lost it. So we need an",
                "identical one to replace it.",
            ];
            say(host, this, &l)?;
            to(3);
        }
        3 => {
            let l = [
                "A Knight's sword eh? Well I'd need to know exactly",
                "how it looked before I could make a new one.",
            ];
            npc(host, this, &l)?;
            to(4);
        }
        4 => {
            let l = [
                "All the Faladian knights used to have swords with unique",
                "designs according to their position. Could you bring me",
                "a picture or something?",
            ];
            npc(host, this, &l)?;
            to(5);
        }
        5 => {
            say(
                host,
                this,
                &["I'll go and ask if his squire and see if I can find one."],
            )?;
            to(6);
        }
        6 => {
            quest(host, this, QuestCall::SetStage(40))?;
            this.end(host)?;
        }
        24 => this.end(host)?,
        _ => {}
    }
    Ok(())
}

/// Stage 20: the redberry pie.
fn twenty<H: content::Host>(
    host: &mut H,
    this: &Plugin<H>,
    p: &NodeHandle,
    button: i32,
) -> Result<()> {
    let to = |stage: i32| this.set_stage(stage);
    const DWARF: &str = "Hello. Are you an Imcando dwarf?";
    const PIE: &str = "Would you like some redberry pie?";
    const SWORD: &str = "Can you make me a special sword?";
    match this.stage() {
        0 => {
            if holds(host, p, (REDBERRY_PIE, 1))? {
                options(host, this, &[DWARF, PIE])?;
                to(1);
            } else {
                say(host, this, &[DWARF])?;
                to(10);
            }
        }
        1 => match button {
            1 => {
                say(host, this, &[DWARF])?;
                to(10);
            }
            2 => {
                say(host, this, &[PIE])?;
                to(20);
            }
            _ => {}
        },
        10 => {
            npc(host, this, &["Maybe. Who wants to know?"])?;
            to(11);
        }
        11 => {
            if holds(host, p, (REDBERRY_PIE, 1))? {
                options(host, this, &[PIE, SWORD])?;
                to(12);
            } else {
                this.end(host)?;
            }
        }
        12 => match button {
            1 => {
                say(host, this, &[PIE])?;
                to(20);
            }
            2 => {
                say(host, this, &[SWORD])?;
                to(13);
            }
            _ => {}
        },
        13 => {
            npc(
                host,
                this,
                &["No, I don't do that anymore. I'm getting old."],
            )?;
            to(14);
        }
        14 | 24 => this.end(host)?,
        20 => {
            plain(host, this, &["You see Thurgo's eyes light up."])?;
            to(21);
        }
        21 => {
            let l = [
                "I'd never say no to a redberry pie! They're GREAT",
                "stuff!",
            ];
            npc(host, this, &l)?;
            to(22);
        }
        22 => {
            let l = [
                "You hand over the pie. Thurgo eats the pie. Thurgo pats his",
                "stomach.",
            ];
            plain(host, this, &l)?;
            to(23);
        }
        23 if take(host, p, (REDBERRY_PIE, 1))? => {
            quest(host, this, QuestCall::SetStage(30))?;
            let l = [
                "By Guthix! THAT was good pie! Anyone who makes pie",
                "like THAT has got to be alright!",
            ];
            npc(host, this, &l)?;
            to(24);
        }
        _ => {}
    }
    Ok(())
}
