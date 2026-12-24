//! `WormbrainDialogue` (content/region/misthalin/varrock/quest/dragonslayer/WormbrainDialogue.java).
//! Wormbrain (745), the goblin in Port Sarim's jail: "Whut you want?", then
//! at Dragon Slayer's stage 20, without his map piece (1536) in the
//! inventory or the bank, the piece bought for 10,000 coins; otherwise (and
//! after stage 20's branches, which fall through, as the original's
//! `switch` does) the two topics.
//!
//! Checked against fixtures/wormbrain-dialogue (oracle/wormbrain-dialogue),
//! which compiles the class with the original Quest, QuestRepository and
//! DragonSlayer under the quest kit's overlay; docs/dragon-slayer.md has the
//! scope. Quest calls are Rune Mysteries' shared service.
use crate::world::{
    content::{
        self, Container,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
        taverley::pikkupstix_dialogue,
        varrock::dragon_slayer::{DRAGON_SLAYER, WORMBRAIN_PIECE},
    },
    dialogue::{self as d, Arg, Error, NodeHandle, Plugin, PluginBody, Result},
};

/// `getIds()`: Wormbrain.
pub const WORMBRAIN: i32 = 745;
/// `COINS`: 10,000 coins.
pub const COINS: (i32, i32) = (995, 10_000);

/// The call Wormbrain makes that no shared service answers.
pub trait Host: content::Services {
    /// `Discord.sendToOpenRSC(player.getName(), message)`: the alert the
    /// original posts (it returns at once while `DISCORD_OPENRSC_HOOK` is
    /// empty, its default).
    fn discord_send_to_open_rsc(&mut self, player: &NodeHandle, message: &str) -> Result<()>;
}

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.varrock.quest.dragonslayer.WormbrainDialogue",
    topic: "wormbrain-dialogue",
    live: true,
};
/// The scanned class whose `newInstance` registers [`PORT`]'s class
/// (ClassScanner.definePlugin): DragonSlayer's `definePlugins(...)`.
pub const DEFINED_BY: &str = "content.region.misthalin.varrock.quest.dragonslayer.DragonSlayer";

/// `WormbrainDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(WormbrainDialogue)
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
fn piece<H: content::Host>(host: &mut H) -> Result<H::Item> {
    content::lumbridge::tutors::Host::constant_item(host, WORMBRAIN_PIECE, 1)
}
fn holds_piece<H: content::Host>(host: &mut H, p: &NodeHandle, c: Container) -> Result<bool> {
    let item = piece(host)?;
    content::Services::container_contains_item(host, p, c, &item)
}

/// `WormbrainDialogue`.
pub struct WormbrainDialogue;

impl WormbrainDialogue {
    /// `defaultDial(buttonId)`.
    fn default_dial<H: content::Host>(
        &self,
        host: &mut H,
        this: &Plugin<H>,
        button: i32,
    ) -> Result<()> {
        let next = |s: i32| this.set_stage(s);
        match this.stage() {
            -1 => {
                let l = ["What are you in for?", "Sorry, thought this was a zoo."];
                this.options(host, &lines(&l))?;
                next(0);
            }
            0 => match button {
                1 => {
                    say(host, this, &["What are you in for?"])?;
                    next(10);
                }
                2 => {
                    say(host, this, &["Sorry, thought this was a zoo."])?;
                    next(15);
                }
                _ => {}
            },
            10 => {
                npc(
                    host,
                    this,
                    &["Me not sure. Me pick some stuff up and take it away."],
                )?;
                next(11);
            }
            11 => {
                say(host, this, &["Well, did the stuff belong to you?"])?;
                next(12);
            }
            12 => {
                npc(host, this, &["Umm...no."])?;
                next(13);
            }
            13 => {
                say(host, this, &["Well, that would be why then."])?;
                next(14);
            }
            14 => {
                npc(host, this, &["Oh, right."])?;
                next(15);
            }
            15 => this.end(host)?,
            _ => {}
        }
        Ok(())
    }

    /// Stage 20's `switch (stage)` (the case then falls through to the
    /// default's `defaultDial`).
    fn stage_20<H: content::Host>(
        &self,
        host: &mut H,
        this: &Plugin<H>,
        p: &NodeHandle,
        button: i32,
    ) -> Result<()> {
        let next = |s: i32| this.set_stage(s);
        match this.stage() {
            -1 => {
                if !holds_piece(host, p, Container::Inventory)?
                    && !holds_piece(host, p, Container::Bank)?
                {
                    say(
                        host,
                        this,
                        &["I believe you've got a piece of a map that I need."],
                    )?;
                    next(500);
                } else {
                    self.default_dial(host, this, button)?;
                }
            }
            500 => {
                let l = [
                    "So? Why should I be giving it to you? What you do",
                    "for Wormbrain?",
                ];
                npc(host, this, &l)?;
                next(501);
            }
            501 => {
                let l = [
                    "I suppose I could pay you for the map piece. Say, 500",
                    "coins?",
                ];
                say(host, this, &l)?;
                next(502);
            }
            502 => {
                npc(
                    host,
                    this,
                    &["Me not stoopid, it worth at least 10,000 coins!"],
                )?;
                next(503);
            }
            503 => {
                let l = [
                    "You must be joking! Forget it.",
                    "Alright then, 10,000 it is.",
                ];
                this.options(host, &lines(&l))?;
                next(504);
            }
            504 => match button {
                1 => {
                    say(host, this, &["You must be joking! Forget it."])?;
                    next(505);
                }
                2 => {
                    say(host, this, &["Alright, then, 10,000 it is."])?;
                    next(506);
                }
                _ => {}
            },
            505 | 508 => this.end(host)?,
            506 => {
                let coins =
                    content::lumbridge::tutors::Host::constant_item(host, COINS.0, COINS.1)?;
                if content::Services::container_contains_item(
                    host,
                    p,
                    Container::Inventory,
                    &coins,
                )? && content::Services::container_remove(host, p, Container::Inventory, &coins)?
                {
                    let item = piece(host)?;
                    if !content::Services::container_add(host, p, Container::Inventory, &item)? {
                        pikkupstix_dialogue::Host::ground_create_player(host, p, &item)?;
                    }
                    let interpreter = this.interpreter().ok_or(Error::Null)?;
                    let l = ["You buy the map piece from Wormbrain."];
                    interpreter.send_item_message_id(host, WORMBRAIN_PIECE, &lines(&l))?;
                    Host::discord_send_to_open_rsc(
                        host,
                        p,
                        "Player obtained Wormbrain piece! (Dialogue)",
                    )?;
                    next(507);
                } else {
                    this.end(host)?;
                    let text = "You don't have enough coins in order to do that.";
                    let dispatch = d::Host::dispatch(host, p)?;
                    crate::world::dialogue_dsl::Host::dispatch_message(
                        host,
                        dispatch,
                        text.encode_utf16().collect(),
                    )?;
                }
            }
            507 => {
                npc(
                    host,
                    this,
                    &["Fank you very much! Now me can bribe da guards,", "hehehe."],
                )?;
                next(508);
            }
            _ => {}
        }
        Ok(())
    }
}

impl<H: content::Host> PluginBody<H> for WormbrainDialogue {
    fn class_name(&self) -> &str {
        "WormbrainDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![WORMBRAIN])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, WormbrainDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        content::java_plugin::npc_arg(this, args)?;
        let p = this.player().ok_or(Error::Null)?;
        // `switch (quest.getStage(player))` with only a default.
        quest_value(host, &p, DRAGON_SLAYER, QuestCall::Stage)?;
        npc(host, this, &["Whut you want?"])?;
        this.set_stage(-1);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let p = this.player().ok_or(Error::Null)?;
        if quest_value(host, &p, DRAGON_SLAYER, QuestCall::Stage)? == 20 {
            self.stage_20(host, this, &p, button)?;
        }
        // The default case, reached from case 20 too (no break).
        self.default_dial(host, this, button)?;
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
