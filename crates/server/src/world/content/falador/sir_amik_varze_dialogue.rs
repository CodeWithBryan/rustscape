//! `SirAmikVarzeDialogue` (content/region/asgarnia/falador/quest/blackknightsfortress/SirAmikVarzeDialogue.java).
//! Sir Amik Varze (608), in Falador's castle: with at least 12 quest points
//! he starts Black Knights' Fortress (the dossier added, `quest.start`); at
//! 10 he hands a lost dossier back; at 30 he pays the 2500 coins (added, or
//! dropped under the player) and finishes it.
//!
//! Checked against fixtures/sir-amik-varze-dialogue
//! (oracle/sir-amik-varze-dialogue), which compiles the class with
//! BlackKnightsFortress under the quest kit's overlay;
//! docs/black-knights-fortress.md has the scope. Quest calls are Rune
//! Mysteries' shared service, the ground drop Pikkupstix's. Not ported:
//! stage 100's `openDialogue(player, new SirAmikVarzeDialogueFile(), npc)`
//! (Recruitment Drive's DialogueBuilderFile), refused by name.
use super::black_knights_fortress::{BLACK_KNIGHTS_FORTRESS, CLASS as QUEST_CLASS, DOSSIER};
use crate::world::{
    content::{
        self, Container,
        lumbridge::{
            rune_mysteries::{QuestCall, quest_value},
            tutors::Host as Tutors,
        },
        taverley::pikkupstix_dialogue::Host as Ground,
        varrock::gc::{dispatch_message, message, npc, say, select},
    },
    dialogue::{self as d, Error, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result},
};

/// `getIds()`: Sir Amik Varze.
pub const SIR_AMIK: i32 = 608;
/// The reward (`new Item(995, 2500)`).
pub const COINS: i32 = 995;
pub const REWARD: i32 = 2500;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.asgarnia.falador.quest.blackknightsfortress.SirAmikVarzeDialogue",
    topic: "sir-amik-varze-dialogue",
    live: true,
};

/// BlackKnightsFortress's `newInstance` defines it (`definePlugins`).
pub const DEFINED_BY: &str = QUEST_CLASS;

/// `SirAmikVarzeDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(SirAmikVarzeDialogue)
}

fn quest<H: content::Host>(host: &mut H, this: &Plugin<H>, call: QuestCall) -> Result<i32> {
    let p = this.player().ok_or(Error::Null)?;
    quest_value(host, &p, BLACK_KNIGHTS_FORTRESS, call)
}
fn player_of<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(Error::Null)
}

/// The refusal of stage 100's DialogueFile.
fn not_ported() -> Error {
    content::refused(
        "SirAmikVarzeDialogue at stage 100: openDialogue(player, new SirAmikVarzeDialogueFile(), npc) (Recruitment Drive's dialogue file is not ported)",
    )
}

const N: Option<F> = Some(F::Neutral);
const SEEK: &str = "I seek a quest!";
const LOOK: &str = "I don't, I'm just looking around.";
const LAUGH: &str = "I laugh in the face of danger!";
const COWER: &str = "I go and cower in the corner at the first sign of danger!";
const GO: &str = "Oh. I suppose I'll give it a go then.";
const NOT_READY: &str = "No, I'm not ready to do that.";
const BEST: &str = "Ok, I'll do my best.";

/// `SirAmikVarzeDialogue`.
pub struct SirAmikVarzeDialogue;
impl<H: content::Host> PluginBody<H> for SirAmikVarzeDialogue {
    fn class_name(&self) -> &str {
        "SirAmikVarzeDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![SIR_AMIK])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, SirAmikVarzeDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[d::Arg<H>]) -> Result<bool> {
        content::java_plugin::npc_arg(this, args)?;
        quest(host, this, QuestCall::Get)?;
        match quest(host, this, QuestCall::Stage)? {
            30 => {
                let l = ["I have ruined the Black Knights' invincibility potion."];
                say(host, this, Some(F::Happy), &l)?;
            }
            10 | 20 => npc(host, this, Some(F::Asking), &["How's the mission going?"])?,
            100 => say(host, this, Some(F::Happy), &["Hello Sir Amik."])?,
            _ => {
                let l = [
                    "I am the leader of the White Knights of Falador. Why",
                    "do you seek my audience?",
                ];
                npc(host, this, Some(F::Asking), &l)?;
            }
        }
        this.set_stage(0);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let to = |stage: i32| this.set_stage(stage);
        match quest(host, this, QuestCall::Stage)? {
            100 => return Err(not_ported()),
            30 => match this.stage() {
                0 => {
                    let l = [
                        "Yes, we have just received a message from the Black",
                        "Knights saying they withdraw their demands, which",
                        "would seem to confirm your story.",
                    ];
                    npc(host, this, N, &l)?;
                    to(1);
                }
                1 => {
                    let l = ["Now I believe there was some talk of a cash reward..."];
                    say(host, this, Some(F::HalfAsking), &l)?;
                    to(2);
                }
                2 => {
                    let l = ["Absolutely right. Please accept this reward."];
                    npc(host, this, Some(F::Happy), &l)?;
                    to(3);
                }
                3 => {
                    message(host, this, &["Sir Amik hands you 2500 coins."])?;
                    to(4);
                }
                4 => {
                    let p = player_of(this)?;
                    let coins =
                        crate::world::dialogue_dsl::Host::new_item_amount(host, COINS, REWARD)?;
                    if !content::Services::container_add(host, &p, Container::Inventory, &coins)? {
                        let coins =
                            crate::world::dialogue_dsl::Host::new_item_amount(host, COINS, REWARD)?;
                        Ground::ground_create_player(host, &p, &coins)?;
                    }
                    quest(host, this, QuestCall::Finish)?;
                    quest(host, this, QuestCall::SyncTab)?;
                    this.end(host)?;
                }
                _ => {}
            },
            20 => match this.stage() {
                0 => {
                    let l = [
                        "I have managed to find what the secret weapon is",
                        "I am now in the process of destroying it.",
                    ];
                    say(host, this, N, &l)?;
                    to(1);
                }
                1 => this.end(host)?,
                _ => {}
            },
            10 => match this.stage() {
                0 => {
                    let l = [
                        "I haven't managed to find what the secret weapon is",
                        "yet...",
                    ];
                    say(host, this, Some(F::HalfGuilty), &l)?;
                    to(1);
                }
                1 => {
                    npc(
                        host,
                        this,
                        N,
                        &["Well keep at it! Falador's future is at stake!"],
                    )?;
                    to(2);
                }
                2 => {
                    let p = player_of(this)?;
                    let dossier = Tutors::constant_item(host, DOSSIER, 1)?;
                    let held = content::Services::container_contains_item(
                        host,
                        &p,
                        Container::Inventory,
                        &dossier,
                    )?;
                    let banked = !held
                        && content::Services::container_contains_item(
                            host,
                            &p,
                            Container::Bank,
                            &dossier,
                        )?;
                    if !held && !banked {
                        npc(host, this, N, &["Here's the dossier on the case."])?;
                        to(3);
                    } else {
                        let l = [
                            "Don't forget to read that dossier of information I gave",
                            "you.",
                        ];
                        npc(host, this, N, &l)?;
                        to(4);
                    }
                }
                3 => {
                    let p = player_of(this)?;
                    let dossier = Tutors::constant_item(host, DOSSIER, 1)?;
                    content::Services::container_add(host, &p, Container::Inventory, &dossier)?;
                    this.end(host)?;
                }
                4 => this.end(host)?,
                _ => {}
            },
            0 => match this.stage() {
                0 => {
                    if quest(host, this, QuestCall::RepositoryPoints)? < 12 {
                        say(host, this, N, &["I don't I'm just looking around."])?;
                        to(2);
                    } else {
                        select(host, this, &[SEEK, LOOK])?;
                        to(1);
                    }
                }
                1 => match button {
                    1 => {
                        say(host, this, N, &["I seek a quest."])?;
                        to(5);
                    }
                    2 => {
                        say(host, this, N, &["I don't I'm just looking around."])?;
                        to(2);
                    }
                    _ => {}
                },
                2 | 4 | 14 | 30 => this.end(host)?,
                3 => {
                    npc(
                        host,
                        this,
                        Some(F::HalfWorried),
                        &["Ok. Please don't break anything."],
                    )?;
                    to(4);
                }
                5 => {
                    let l = [
                        "Well, I need some spy work doing but it's quite",
                        "dangerous. It will involve going into the Black Knights'",
                        "fortress.",
                    ];
                    npc(host, this, N, &l)?;
                    to(6);
                }
                6 => {
                    select(host, this, &[LAUGH, COWER])?;
                    to(7);
                }
                7 => match button {
                    1 => {
                        say(host, this, Some(F::Happy), &[LAUGH])?;
                        to(15);
                    }
                    2 => {
                        let l = ["I go and cower in a corner at the first sign of danger!"];
                        say(host, this, Some(F::HalfGuilty), &l)?;
                        to(8);
                    }
                    _ => {}
                },
                8 => {
                    npc(host, this, N, &["Err...."])?;
                    to(9);
                }
                9 => {
                    npc(host, this, N, &["Well."])?;
                    to(10);
                }
                10 => {
                    let l = [
                        "I... suppose spy work DOES involve a little hiding in",
                        "corners.",
                    ];
                    npc(host, this, N, &l)?;
                    to(11);
                }
                11 => {
                    select(host, this, &[GO, NOT_READY])?;
                    to(12);
                }
                12 => match button {
                    1 => {
                        say(host, this, Some(F::Friendly), &[GO])?;
                        to(17);
                    }
                    2 => {
                        say(host, this, Some(F::HalfGuilty), &[NOT_READY])?;
                        to(13);
                    }
                    _ => {}
                },
                13 | 29 => {
                    npc(
                        host,
                        this,
                        N,
                        &["Come see me again if you change your mind."],
                    )?;
                    to(if this.stage() == 13 { 14 } else { 30 });
                }
                15 => {
                    let l = ["Well that's good. Don't get too overconfident though."];
                    npc(host, this, N, &l)?;
                    to(16);
                }
                16 => {
                    let l = [
                        "You've come along at just the right time actually. All of",
                        "my knights are already known to the Black Knights.",
                    ];
                    npc(host, this, N, &l)?;
                    to(17);
                }
                17 => {
                    let l = ["Subtlety isn't exactly our strong point."];
                    npc(host, this, Some(F::HalfGuilty), &l)?;
                    to(18);
                }
                18 => {
                    let l = [
                        "Can't you just take your White Knights' armour off?",
                        "They wouldn't recognise you then!",
                    ];
                    say(host, this, Some(F::HalfAsking), &l)?;
                    to(19);
                }
                19 => {
                    let l = [
                        "I am afraid our charter prevents us using espionage in",
                        "any form, that is the domain of the Temple Knights.",
                    ];
                    npc(host, this, N, &l)?;
                    to(20);
                }
                20 => {
                    say(
                        host,
                        this,
                        Some(F::HalfAsking),
                        &["Temple Knights? Who are they?"],
                    )?;
                    to(21);
                }
                21 => {
                    let l = [
                        "The information is classified. I am forbidden to share it",
                        "with outsiders.",
                    ];
                    npc(host, this, N, &l)?;
                    to(22);
                }
                22 => {
                    say(
                        host,
                        this,
                        Some(F::HalfAsking),
                        &["So... What do you need doing?"],
                    )?;
                    to(23);
                }
                23 => {
                    let l = [
                        "Well, the Black Knights have started making strange",
                        "threats to us; demanding large amounts of money and",
                        "land, and threatening to invade Falador if we don't pay",
                        "them.",
                    ];
                    npc(host, this, Some(F::Angry), &l)?;
                    to(24);
                }
                24 => {
                    npc(
                        host,
                        this,
                        N,
                        &["Now, NORMALLY this wouldn't be a problem..."],
                    )?;
                    to(25);
                }
                25 => {
                    let l = ["But they claim to have a powerful new secret weapon."];
                    npc(host, this, Some(F::Angry), &l)?;
                    to(26);
                }
                26 => {
                    let l = [
                        "Your mission, should you decide to accept it, is to",
                        "infiltrate their fortress, find out what their secret",
                        "weapon is, and then sabotage it.",
                    ];
                    npc(host, this, N, &l)?;
                    to(27);
                }
                27 => {
                    select(host, this, &[BEST, NOT_READY])?;
                    to(28);
                }
                28 => match button {
                    1 => {
                        say(host, this, N, &[BEST])?;
                        to(31);
                    }
                    2 => {
                        say(host, this, N, &[NOT_READY])?;
                        to(29);
                    }
                    _ => {}
                },
                31 => {
                    let l = [
                        "Good luck! Let me know how you get on. Here's the",
                        "dossier for the case, I've already given you the details.",
                    ];
                    npc(host, this, N, &l)?;
                    to(32);
                }
                32 => {
                    let p = player_of(this)?;
                    let dossier = Tutors::constant_item(host, DOSSIER, 1)?;
                    if content::Services::container_add(host, &p, Container::Inventory, &dossier)? {
                        quest(host, this, QuestCall::Start)?;
                    } else {
                        dispatch_message(host, &p, "You don't have enough inventory space.")?;
                    }
                    this.end(host)?;
                }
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
