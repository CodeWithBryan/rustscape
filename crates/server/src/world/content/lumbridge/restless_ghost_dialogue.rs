//! `RestlessGhostDialogue` (content/region/misthalin/lumbridge/quest/therestlessghost/RestlessGhostDialogue.java).
//! The restless ghost (457) in Lumbridge's graveyard: without the Amulet of
//! Ghostspeak worn only "Wooo"; with it, at stage 20 the story of the stolen
//! skull (stage 30), at 30 and 40 the skull asked after.
//!
//! Checked against fixtures/restless-ghost-dialogue
//! (oracle/restless-ghost-dialogue), which compiles the class with
//! RestlessGhost, RestlessGhostPlugin, RestlessGhostSkull and SkullDropPlugin
//! under the quest kit's overlay; docs/restless-ghost.md has the scope.
use super::restless_ghost::{AMULET, SKULL, THE_RESTLESS_GHOST};
use crate::world::{
    content::{
        self, Container,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{self as d, Error, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result},
};

/// `getIds()`: the restless ghost.
pub const RESTLESS_GHOST: i32 = 457;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.lumbridge.quest.therestlessghost.RestlessGhostDialogue",
    topic: "restless-ghost-dialogue",
    live: true,
};

/// `RestlessGhostDialogue`, the registered prototype (ClassScanner: `RestlessGhostDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(RestlessGhostDialogue)
}

const HG: Option<F> = Some(F::HalfGuilty);

fn lines(l: &[&str]) -> d::Lines {
    content::java_plugin::lines(l)
}
/// `interpreter.sendDialogues(npc, expression, ...)`.
fn ghost<H: content::Host>(host: &mut H, this: &Plugin<H>, x: Option<F>, l: &[&str]) -> Result<()> {
    content::java_plugin::npc(host, this, x, &lines(l))
}
/// `interpreter.sendDialogues(player, HALF_GUILTY, ...)`.
fn say<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    content::java_plugin::player(host, this, HG, &lines(l))
}
fn me<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(Error::Null)
}
fn stage<H: content::Host>(host: &mut H, this: &Plugin<H>) -> Result<i32> {
    quest_value(host, &me(this)?, THE_RESTLESS_GHOST, QuestCall::Stage)
}

/// `RestlessGhostDialogue`.
pub struct RestlessGhostDialogue;
impl<H: content::Host> PluginBody<H> for RestlessGhostDialogue {
    fn class_name(&self) -> &str {
        "RestlessGhostDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![RESTLESS_GHOST])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, RestlessGhostDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<bool> {
        content::java_plugin::npc_arg(this, args)?;
        say(host, this, &["Hello ghost, how are you?"])?;
        this.set_stage(0);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let to = |stage: i32| this.set_stage(stage);
        match this.stage() {
            0 => {
                let p = me(this)?;
                if !content::Services::container_contains(
                    host,
                    &p,
                    Container::Equipment,
                    AMULET,
                    1,
                )? {
                    ghost(host, this, HG, &["Wooo wooo wooooo!"])?;
                    to(1);
                } else if stage(host, this)? == 20 {
                    ghost(host, this, HG, &["Not very good actually."])?;
                    to(500);
                } else if stage(host, this)? == 30 {
                    ghost(host, this, HG, &["How are you doing finding my skull?"])?;
                    to(520);
                } else if stage(host, this)? == 40 {
                    ghost(host, this, HG, &["How are you doing finding my skull?"])?;
                    to(550);
                } else {
                    ghost(host, this, None, &["Fine, thanks."])?;
                    to(990);
                }
            }
            990 | 514 | 523 | 14 | 28 => this.end(host)?,
            500 => {
                say(host, this, &["What's the problem then?"])?;
                to(501);
            }
            501 => {
                ghost(host, this, HG, &["Did you just understand what I said???"])?;
                to(502);
            }
            502 => {
                say(host, this, &["Yep, now tell me what the problem is."])?;
                to(503);
            }
            503 => {
                let l = [
                    "WOW! This is INCREDIBLE! I didn't expect anyone",
                    "to ever understand me again!",
                ];
                ghost(host, this, HG, &l)?;
                to(504);
            }
            504 => {
                say(host, this, &["Ok, Ok, I can understand you!"])?;
                to(505);
            }
            505 => {
                say(
                    host,
                    this,
                    &["But have you any idea WHY you're doomed to be a", "ghost?"],
                )?;
                to(506);
            }
            506 => {
                ghost(host, this, HG, &["Well, to be honest... I'm not sure."])?;
                to(507);
            }
            507 => {
                let l = [
                    "I've been told a certain task may need to be completed",
                    "so you can rest in peace.",
                ];
                say(host, this, &l)?;
                to(508);
            }
            508 => {
                let l = [
                    "I should think it is probably because a warlock has come",
                    "along and stolen my skull. If you look inside my coffin",
                    "there, you'll find my corpse without a head on it.",
                ];
                ghost(host, this, HG, &l)?;
                to(509);
            }
            509 => {
                say(
                    host,
                    this,
                    &["Do you know where this warlock might be now?"],
                )?;
                to(510);
            }
            510 => {
                let l = [
                    "I think it was one of the warlocks who lives in the big",
                    "tower by the sea south-west from here.",
                ];
                ghost(host, this, HG, &l)?;
                to(511);
            }
            511 => {
                let l = [
                    "Ok. I will try and get the skull back for you, then you",
                    "can rest in peace.",
                ];
                say(host, this, &l)?;
                quest_value(
                    host,
                    &me(this)?,
                    THE_RESTLESS_GHOST,
                    QuestCall::SetStage(30),
                )?;
                to(512);
            }
            512 => {
                let l = ["Ooh, thank you. That would be such a great relief!"];
                ghost(host, this, HG, &l)?;
                to(513);
            }
            513 => {
                ghost(host, this, HG, &["It is so dull being a ghost..."])?;
                to(514);
            }
            520 => {
                // With the skull held: an empty branch (the stage stays 520).
                let p = me(this)?;
                if !content::Services::container_contains(host, &p, Container::Inventory, SKULL, 1)?
                {
                    say(host, this, &["Sorry, I can't find it at the moment."])?;
                    to(521);
                }
            }
            521 => {
                ghost(host, this, HG, &["Ah well. Keep on looking."])?;
                to(522);
            }
            522 => {
                let l = [
                    "I'm pretty sure it's somewhere in the tower south-west",
                    "from here. There's a lot of levels to the tower, though. I",
                    "suppose it might take a little while to find.",
                ];
                ghost(host, this, HG, &l)?;
                to(523);
            }
            550 => {
                say(host, this, &["I have found it!"])?;
                to(551);
            }
            551 => {
                let l = [
                    "Hurrah! Now I can stop being a ghost! You just need",
                    "to put it on my coffin there, and I will be free!",
                ];
                ghost(host, this, HG, &l)?;
                to(523);
            }
            1 => {
                let l = [
                    "Sorry, I don't speak ghost.",
                    "Ooh... THAT'S interesting.",
                    "Any hints where I can find some treasure?",
                ];
                content::java_plugin::options(host, this, "Select an Option", &l)?;
                to(2);
            }
            2 => match button {
                1 => {
                    say(host, this, &["Sorry, I don't speak ghost."])?;
                    to(10);
                }
                2 => {
                    say(host, this, &["Ooh... THAT'S interesting."])?;
                    to(20);
                }
                3 => {
                    say(host, this, &["Any hints where I can find some treasure?"])?;
                    to(30);
                }
                _ => {}
            },
            10 | 32 => {
                ghost(host, this, HG, &["Woo woo?"])?;
                to(11);
            }
            11 => {
                say(host, this, &["Nope, still don't understand you."])?;
                to(12);
            }
            12 => {
                ghost(host, this, HG, &["WOOOOOOOOO!"])?;
                to(13);
            }
            13 => {
                say(host, this, &["Never mind."])?;
                to(14);
            }
            30 => {
                let l = [
                    "Wooooooo woo! Wooooo woo wooooo woowoowoo wooo",
                    "Woo woooo. Wooooo woo woo? Wooooooooooooooooooo!",
                ];
                ghost(host, this, HG, &l)?;
                to(31);
            }
            31 => {
                say(host, this, &["Sorry, I don't speak ghost."])?;
                to(32);
            }
            20 => {
                ghost(host, this, HG, &["Woo woooo. Woooooooooooooooooo!"])?;
                to(21);
            }
            21 => {
                say(host, this, &["Did he really?"])?;
                to(22);
            }
            22 => {
                ghost(host, this, HG, &["Woo."])?;
                to(23);
            }
            23 => {
                say(host, this, &["My brother had EXACTLY the same problem."])?;
                to(24);
            }
            24 => {
                ghost(host, this, HG, &["Woo Wooooo!"])?;
                to(25);
            }
            25 => {
                ghost(host, this, HG, &["Wooooo Woo woo woo!"])?;
                to(26);
            }
            26 => {
                say(host, this, &["Goodbye. Thanks for the chat."])?;
                to(27);
            }
            27 => {
                ghost(host, this, HG, &["Wooo wooo?"])?;
                to(28);
            }
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
