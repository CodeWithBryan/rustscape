//! `DemonSlayer.CaptainRovinDialogue` (an inner class of
//! content/region/misthalin/varrock/quest/demonslayer/DemonSlayer.java).
//! Captain Rovin (884), at the top of Varrock Palace: at any stage he asks
//! what the player is doing up there; at stage 20 "this is important" leads
//! to the demon and his key of Silverlight's three (the second key, 2400),
//! or to "check your pockets" when the key is in the inventory or the bank.
//! Defined by DemonSlayer's `newInstance`.
//!
//! Checked against fixtures/captain-rovin-dialogue
//! (oracle/captain-rovin-dialogue), which compiles the class with the
//! original DemonSlayer under the quest kit's overlay; docs/demon-slayer.md
//! has the scope.
use super::demon_slayer::{DEMON_SLAYER, SECOND_KEY};
use crate::world::{
    content::{
        self, Container,
        java_plugin::{self as j, lines},
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{self as d, Error, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result},
};

/// `getIds()`: Captain Rovin.
pub const ROVIN: i32 = 884;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.varrock.quest.demonslayer.DemonSlayer$CaptainRovinDialogue",
    topic: "captain-rovin-dialogue",
    live: true,
};
/// The scanned class whose `newInstance` registers [`PORT`]'s class.
pub const DEFINED_BY: &str = super::demon_slayer::CLASS;

/// `CaptainRovinDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(CaptainRovinDialogue)
}

fn player_of<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(Error::Null)
}
fn quest<H: content::Host>(host: &mut H, p: &NodeHandle, call: QuestCall) -> Result<i32> {
    quest_value(host, p, DEMON_SLAYER, call)
}
/// `interpreter.sendDialogues(npc, HALF_GUILTY, ...)`.
fn half_npc<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    j::npc(host, this, Some(F::HalfGuilty), &lines(l))
}
/// `interpreter.sendDialogues(player, HALF_GUILTY, ...)`.
fn half_player<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    j::player(host, this, Some(F::HalfGuilty), &lines(l))
}
/// DialoguePlugin's `npc(messages...)`.
fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.npc_lines(host, &lines(l))?;
    Ok(())
}
/// DialoguePlugin's `player(messages...)`.
fn say<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.player_lines(host, &lines(l))?;
    Ok(())
}
/// `container.containsItem(SECOND_KEY)`.
fn holds<H: content::Host>(host: &mut H, p: &NodeHandle, c: Container) -> Result<bool> {
    let item = content::lumbridge::tutors::Host::constant_item(host, SECOND_KEY, 1)?;
    content::Services::container_contains_item(host, p, c, &item)
}

/// `CaptainRovinDialogue`.
pub struct CaptainRovinDialogue;

impl<H: content::Host> PluginBody<H> for CaptainRovinDialogue {
    fn class_name(&self) -> &str {
        "CaptainRovinDialogue"
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![ROVIN])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, CaptainRovinDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<bool> {
        j::npc_arg(this, args)?;
        let p = player_of(this)?;
        quest(host, &p, QuestCall::Get)?;
        // switch (quest.getStage(player)) { default: ... }
        quest(host, &p, QuestCall::Stage)?;
        half_npc(
            host,
            this,
            &[
                "What are you doing up here? Only the palace guards",
                "are allowed up here.",
            ],
        )?;
        this.set_stage(0);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let p = player_of(this)?;
        quest(host, &p, QuestCall::Stage)?;
        default_dialogue(host, this, &p, button)?;
        Ok(true)
    }
}

/// `defaultDialogue(buttonId)`.
fn default_dialogue<H: content::Host>(
    host: &mut H,
    this: &Plugin<H>,
    p: &NodeHandle,
    button: i32,
) -> Result<()> {
    let to = |stage: i32| this.set_stage(stage);
    match this.stage() {
        0 => {
            j::options(
                host,
                this,
                "Select an Option",
                &[
                    "I am one of the palace guards.",
                    "What about the King?",
                    "Yes I know, but this is important.",
                ],
            )?;
            to(1);
        }
        1 => match button {
            1 => {
                half_player(host, this, &["I am one of the palace guards."])?;
                to(10);
            }
            2 => {
                half_player(
                    host,
                    this,
                    &["What about the King? Surely you'd let him up here."],
                )?;
                to(20);
            }
            3 => {
                half_player(host, this, &["Yes, I know but this is important."])?;
                to(30);
            }
            _ => {}
        },
        30 => {
            half_npc(
                host,
                this,
                &["Ok, I'm listening. Tell me what's so important."],
            )?;
            to(31);
        }
        31 => {
            if quest(host, p, QuestCall::Stage)? == 20 {
                say(
                    host,
                    this,
                    &["There's a demon who wants to invade the city."],
                )?;
                to(600);
                return Ok(());
            }
            half_player(host, this, &["Erm... I forgot."])?;
            to(32);
        }
        32 | 21 | 11 | 617 | 618 | 622 => this.end(host)?,
        20 => {
            half_npc(
                host,
                this,
                &[
                    "Well, yes I suppose we'd let him up, He doesn't",
                    "generally want to come up here, but if he did want to,",
                    "he could.",
                ],
            )?;
            to(21);
        }
        10 => {
            half_npc(
                host,
                this,
                &["No, you're not! I know all the palace guards."],
            )?;
            to(11);
        }
        600 => {
            if holds(host, p, Container::Inventory)? || holds(host, p, Container::Bank)? {
                npc(
                    host,
                    this,
                    &["Yes, you said before, haven't you killed it yet?"],
                )?;
                to(620);
                return Ok(());
            }
            npc(host, this, &["Is it a powerful demon?"])?;
            to(601);
        }
        601 => {
            say(host, this, &["Yes, very."])?;
            to(602);
        }
        602 => {
            npc(
                host,
                this,
                &[
                    "As good as the palace guards are, I don't know if",
                    "they're up to taking on a very powerful demon.",
                ],
            )?;
            to(603);
        }
        603 => {
            say(
                host,
                this,
                &["It's not them who are going to fight the demon, it's me."],
            )?;
            to(604);
        }
        604 => {
            npc(
                host,
                this,
                &["What, all by yourself? How are you going to do that?"],
            )?;
            to(605);
        }
        605 => {
            say(
                host,
                this,
                &[
                    "I'm going to use the powerful sword Silverlight, which I",
                    "believe you have one of the keys for?",
                ],
            )?;
            to(606);
        }
        606 => {
            npc(host, this, &["Yes, I do. But why should I give it to you?"])?;
            to(607);
        }
        607 => {
            say(host, this, &["Sir Prysin said you would give me the key."])?;
            to(608);
        }
        608 => {
            npc(
                host,
                this,
                &[
                    "Oh, he did, did he? Well I don't report to Sir Prysin, I",
                    "report directly to the king!",
                ],
            )?;
            to(609);
        }
        609 => {
            npc(
                host,
                this,
                &[
                    "I didn't work my way up through the ranks of the",
                    "palace guards so I could take orders from an ill-bred",
                    "moron who only has his job because his great-",
                    "grandfather was a hero with a silly name!",
                ],
            )?;
            to(610);
        }
        610 => {
            say(host, this, &["Why did he give you one of the keys then?"])?;
            to(611);
        }
        611 => {
            npc(
                host,
                this,
                &[
                    "Only because the king ordered him to! The king",
                    "couldn't get Sir Prysin to part with his precious",
                    "ancestral sword, but he made him lock it up so he",
                    "couldn't lose it.",
                ],
            )?;
            to(612);
        }
        612 => {
            npc(
                host,
                this,
                &[
                    "I got one key and I think some wizard got another.",
                    "Now what happened to the third one?",
                ],
            )?;
            to(613);
        }
        613 => {
            say(host, this, &["Sir Prysin dropped it down a drain!"])?;
            to(614);
        }
        614 => {
            npc(host, this, &["Ha ha ha! The idiot!"])?;
            to(615);
        }
        615 => {
            npc(
                host,
                this,
                &[
                    "Okay, I'll give you the key, just so that it's you that",
                    "kills the demon and not Sir Prysin!",
                ],
            )?;
            to(616);
        }
        616 => {
            if content::Services::container_free_slots(host, p, Container::Inventory)? == 0 {
                npc(
                    host,
                    this,
                    &["Talk to me again when you have free inventory space."],
                )?;
                to(617);
                return Ok(());
            }
            let key = content::lumbridge::tutors::Host::constant_item(host, SECOND_KEY, 1)?;
            if content::Services::container_add(host, p, Container::Inventory, &key)? {
                j::item(host, this, SECOND_KEY, "Captain Rovin hands you a key.")?;
                to(618);
            }
        }
        620 => {
            say(
                host,
                this,
                &[
                    "Well I'm going to use the powerful sword Silverlight",
                    "which I believe you have one of the keys for?",
                ],
            )?;
            to(621);
        }
        621 => {
            npc(
                host,
                this,
                &["I already gave you my key. Check your pockets."],
            )?;
            to(622);
        }
        _ => {}
    }
    Ok(())
}
