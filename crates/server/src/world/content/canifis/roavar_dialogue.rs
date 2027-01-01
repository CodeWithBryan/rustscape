//! `RoavarDialogue` (content/region/morytania/canifis/dialogue/RoavarDialogue.kt).
//! Roavar (1042), the bartender of The Hair Of The Dog in Canifis: Moonlight Mead for 5 coins, no gossip, and at
//! Creature of Fenkenstrain's stage 2 the topic that opens `RoavarDialogueFile(1)` (the pickled brain,
//! world::content::morytania::fenkenstrain_files). Stages 30, 31 and 42 (the silver sickle) are kept as written:
//! no stage leads there.
//!
//! Checked against fixtures/roavar-dialogue (oracle/roavar-dialogue), the class compiled with
//! CreatureOfFenkenstrain and RoavarDialogueFile under the quest kit's overlay; docs/roavar-dialogue.md has the
//! scope. The quest stage is Rune Mysteries' shared quest service; everything else is a shared ContentAPI service,
//! so it has no `Host` of its own.
use crate::world::{
    content::{
        self,
        burthorpe::files as f,
        java_plugin::{self as j, lines},
        lumbridge::rune_mysteries::{QuestCall, quest_value},
        morytania::{
            creature_of_fenkenstrain::CREATURE_OF_FENKENSTRAIN, fenkenstrain_files::CofFile,
        },
    },
    dialogue::{
        self as d, Arg, FacialExpression as F, File, NodeHandle, Plugin, PluginBody, Result,
        Target, Topic, TopicData, text,
    },
};

/// `NPCs.ROAVAR_1042`.
pub const ROAVAR: i32 = 1042;
/// `Items.COINS_995`, `Items.MOONLIGHT_MEAD_2955`, `Items.SILVER_SICKLEB_2963`.
pub const COINS: i32 = 995;
pub const MOONLIGHT_MEAD: i32 = 2955;
pub const SILVER_SICKLE_B: i32 = 2963;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.morytania.canifis.dialogue.RoavarDialogue",
    topic: "roavar-dialogue",
    live: true,
};

/// `RoavarDialogue`, the registered prototype (ClassScanner: `RoavarDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(RoavarDialogue)
}

/// `npc(FacialExpression.HALF_GUILTY, lines...)`.
fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.npc_expr(host, Some(F::HalfGuilty), &lines(l))
        .map(drop)
}

/// `player(FacialExpression.HALF_GUILTY, lines...)`.
fn player<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.player_expr(host, Some(F::HalfGuilty), &lines(l))
        .map(drop)
}

/// `Topic(HALF_GUILTY, text, to, false)` / `IfTopic(..., show, false)`.
fn topic<H: content::Host>(message: &str, to: Target<H>, show: Option<bool>) -> Topic<H> {
    Topic::new(TopicData {
        expr: F::HalfGuilty,
        text: text(message),
        to_stage: to,
        skip_player: false,
        show_condition: show,
    })
}

/// `RoavarDialogue`.
pub struct RoavarDialogue;
impl<H: content::Host> PluginBody<H> for RoavarDialogue {
    fn class_name(&self) -> &str {
        "RoavarDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![ROAVAR])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, RoavarDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        // `npc = args[0] as NPC`.
        match args.first().ok_or(d::Error::Index)? {
            Arg::Npc(n) => this.set_npc(Some(n.clone())),
            Arg::Null => return Err(d::Error::Null),
            _ => return Err(d::Error::Cast),
        }
        player(host, this, &["Hello there!"])?;
        this.set_stage(0);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let p = || this.player().ok_or(d::Error::Null);
        match this.stage() {
            0 => {
                let l = [
                    "Greeting traveller. Welcome to 'The Hair Of The Dog'",
                    "Tavern. What can I do you for?",
                ];
                npc(host, this, &l)?;
                this.set_stage(1);
            }
            1 => {
                let stage = quest_value(host, &p()?, CREATURE_OF_FENKENSTRAIN, QuestCall::Stage)?;
                let topics = [
                    topic("Can I buy a beer?", Target::Stage(10), None),
                    topic("Can I hear some gossip?", Target::Stage(20), None),
                    topic(
                        "Can I buy something to eat?",
                        Target::File(File::new(CofFile::Roavar(1))),
                        Some(stage == 2),
                    ),
                    topic("Nothing thanks.", Target::Stage(40), None),
                ];
                this.show_topics(host, &topics)?;
            }
            10 => {
                let l = [
                    "Well that's my speciality! The local brew's named",
                    "'Moonlight Mead' and will set you back 5 gold.",
                    "Waddya say? Fancy a pint?",
                ];
                npc(host, this, &l)?;
                this.set_stage(11);
            }
            11 => {
                j::options(
                    host,
                    this,
                    "Select an Option",
                    &["Yes please.", "Actually, no thanks."],
                )?;
                this.set_stage(12);
            }
            12 => match button {
                1 => {
                    player(host, this, &["Yes please."])?;
                    this.set_stage(15);
                }
                2 => {
                    player(host, this, &["Actually, no thanks."])?;
                    this.set_stage(14);
                }
                _ => {}
            },
            14 | 16 | 21 | 31 | 41 => this.end(host)?,
            15 => {
                let p = p()?;
                if content::Services::api_in_inventory(host, &p, COINS, 5)? {
                    if f::take(host, &p, COINS, Some(5))? {
                        content::Services::api_add_item_or_drop(host, &p, MOONLIGHT_MEAD, 1)?;
                        npc(host, this, &["Here ya go pal. Enjoy!"])?;
                        this.set_stage(16);
                    }
                } else {
                    this.end(host)?;
                    let m = "You need 5 gold coins to buy a pint of beer.";
                    content::Services::api_send_message(host, &p, m)?;
                }
            }
            20 => {
                npc(host, this, &["I am not one to gossip!"])?;
                this.set_stage(21);
            }
            30 => {
                if content::Services::api_in_inventory(host, &p()?, SILVER_SICKLE_B, 1)? {
                    let l = [
                        "I don't have a spare lying around, sorry friend.",
                        "Hopefully you'll find something else that can protect you",
                        "against ghasts!",
                    ];
                    npc(host, this, &l)?;
                    this.set_stage(31);
                } else {
                    let l = [
                        "Ah, well I do have one lying around.",
                        "I suppose you could have it.",
                    ];
                    npc(host, this, &l)?;
                    this.set_stage(42);
                }
            }
            40 => {
                let l = [
                    "...I don't know why you talked to me if you don't want",
                    "anything then...",
                ];
                npc(host, this, &l)?;
                this.set_stage(41);
            }
            42 => {
                let p = p()?;
                if content::Services::api_free_slots(host, &p)? < 1 {
                    npc(
                        host,
                        this,
                        &["Oh, nevermind. It seems your backpack is full."],
                    )?;
                } else {
                    f::send_dialogue(host, &p, "The bartender hands you a silver sickle.")?;
                    content::Services::api_add_item_or_drop(host, &p, SILVER_SICKLE_B, 1)?;
                }
                this.set_stage(31);
            }
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
