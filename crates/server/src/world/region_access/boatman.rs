//! DwarvenBoatmanDialogue.kt: the Forth (2205, by the White Wolf Mountain
//! mines) and Back (2206, in Keldagrim) dialogues with their travel pulses
//! `TravelForthPulse` and `TravelBackPulse`. Checked against the unchanged
//! source by the region access corpus (its `dialogue`, `choose` and `pulse`
//! cases, docs/region-access.md).
//!
//! Both keep DialoguePlugin's own `open` and reach their topics through the
//! interpreter: the host answers `npcl`, `playerl` and `showTopics`, and the
//! stage the interpreter sets on a topic is the one [`forth_handle`] and
//! [`back_handle`] are given.
use super::{DitchHost, Host, Result, ShantayHost, dialogues::TalkHost, rug::RugHost};

pub const FORTH_CLASS: &str = "content.region.misc.keldagrim.dialogue.DwarvenBoatmanForthDialogue";
pub const BACK_CLASS: &str = "content.region.misc.keldagrim.dialogue.DwarvenBoatmanBackDialogue";
pub const FORTH_PULSE_CLASS: &str = "content.region.misc.keldagrim.dialogue.TravelForthPulse";
pub const BACK_PULSE_CLASS: &str = "content.region.misc.keldagrim.dialogue.TravelBackPulse";
/// `NPCs.DWARVEN_BOATMAN_2205` and `_2206`.
pub const FORTH_BOATMAN: i32 = 2205;
pub const BACK_BOATMAN: i32 = 2206;
/// `FacialExpression.OLD_HAPPY`, `OLD_NORMAL` and `FRIENDLY`'s animations.
pub const OLD_HAPPY: i32 = 588;
pub const OLD_NORMAL: i32 = 594;
pub const FRIENDLY: i32 = 9844;
/// `getAttribute(player, "/save:keldagrim-visited", false)`.
pub const VISITED: &str = "/save:keldagrim-visited";
/// `START_DIALOGUE` and `END_DIALOGUE`.
pub const START_DIALOGUE: i32 = 0;
pub const END_DIALOGUE: i32 = 1_000_000;
/// Where each pulse teleports.
pub const FORTH_TO: [i32; 3] = [2892, 10225, 0];
pub const BACK_TO: [i32; 3] = [2838, 10127, 0];
/// `Components.FADE_TO_BLACK_120` and `FADE_FROM_BLACK_170`.
pub const FADE_TO_BLACK: i32 = 120;
pub const FADE_FROM_BLACK: i32 = 170;
/// `Pulse(1)`'s delay.
pub const PULSE_DELAY: i32 = 1;

/// `Topic(expr, text, toStage)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BoatTopic {
    pub expr: i32,
    pub text: &'static str,
    pub to: i32,
}

/// What the boatmen ask beyond the dialogue hosts.
pub trait BoatHost: Host + DitchHost + ShantayHost + TalkHost + RugHost {
    /// `player.username`.
    fn username(&mut self) -> Result<String>;
    /// DialoguePlugin `npcl(expr, msg)`: 54-unit line splitting, the NPC's
    /// id (the first id without one).
    fn npcl(&mut self, expr: i32, message: &str) -> Result<()>;
    /// DialoguePlugin `playerl(expr, msg)`.
    fn playerl(&mut self, expr: i32, message: &str) -> Result<()>;
    /// DialoguePlugin `showTopics(topics...)`: the interpreter's active
    /// topics and the options.
    fn show_topics(&mut self, topics: &[BoatTopic]) -> Result<()>;
    /// `submitWorldPulse(Travel{Forth,Back}Pulse(player))`.
    fn submit_boat_pulse(&mut self, back: bool) -> Result<()>;
}

/// `DwarvenBoatmanForthDialogue.getIds()`.
pub fn forth_ids() -> &'static [i32] {
    &[FORTH_BOATMAN]
}

/// `DwarvenBoatmanBackDialogue.getIds()`.
pub fn back_ids() -> &'static [i32] {
    &[BACK_BOATMAN]
}

/// `DwarvenBoatmanForthDialogue.handle`: keldagrim-visited read on every
/// call; always true.
pub fn forth_handle<H: BoatHost + ?Sized>(h: &mut H, stage: &mut i32, button: i32) -> Result<bool> {
    if !h.attribute_bool(VISITED)? {
        match *stage {
            START_DIALOGUE => {
                h.npcl(OLD_HAPPY, "Ho there, human!")?;
                *stage += 1;
            }
            1 => {
                let name = h.username()?;
                h.playerl(FRIENDLY, &format!("{name}."))?;
                *stage += 1;
            }
            2 => {
                let name = h.username()?;
                h.npcl(
                    OLD_HAPPY,
                    &format!("Ho there, {name}! Want to take a ride with me?"),
                )?;
                *stage += 1;
            }
            3 => {
                h.playerl(FRIENDLY, "Where are you going? Across the river?")?;
                *stage += 1;
            }
            4 => {
                h.npcl(
                    OLD_HAPPY,
                    "No no, that's what the ferryman is for! I'm going to Keldagrim, my home!",
                )?;
                *stage += 1;
            }
            5 => {
                h.playerl(FRIENDLY, "How much will that cost me then?")?;
                *stage += 1;
            }
            6 => {
                h.npcl(OLD_HAPPY, "For a human like you, I can do it for free!")?;
                *stage += 1;
            }
            7 => h.show_topics(&[
                BoatTopic {
                    expr: FRIENDLY,
                    text: "That's a deal!",
                    to: 8,
                },
                BoatTopic {
                    expr: FRIENDLY,
                    text: "I prefer the mines to the city.",
                    to: 15,
                },
            ])?,
            8 => {
                h.npcl(
                    OLD_HAPPY,
                    "Excellent! I'm just waiting for my ship to arrive and then we can go.",
                )?;
                *stage += 1;
            }
            9 => {
                h.npcl(
                    OLD_HAPPY,
                    "Mind, this trip could take a few minutes! Are you sure you're ready to go as well?",
                )?;
                *stage += 1;
            }
            10 => {
                h.send_interface_config(228, 6, true)?;
                h.send_interface_config(228, 9, false)?;
                h.send_options("(Not Done) Start The Giant Dwarf quest?", &["Yes", "No"])?;
                *stage += 1;
            }
            11 => match button {
                1 => {
                    h.playerl(
                        FRIENDLY,
                        "Yes, I'm ready and don't mind it taking a few minutes.",
                    )?;
                    *stage = 12;
                }
                2 => {
                    h.playerl(
                        FRIENDLY,
                        "No, I don't have time right now, I'll be back later.",
                    )?;
                    *stage = 14;
                }
                _ => {}
            },
            12 => {
                h.npcl(OLD_HAPPY, "Well, let's not waste any more time then!")?;
                *stage += 1;
            }
            13 => {
                h.end()?;
                h.submit_boat_pulse(false)?;
            }
            14 => {
                h.npcl(OLD_HAPPY, "Sure, sure! Come back when you need to!")?;
                *stage = END_DIALOGUE;
            }
            15 => {
                h.npcl(OLD_HAPPY, "Well, suit yourself then!")?;
                *stage = END_DIALOGUE;
            }
            _ => {}
        }
    } else {
        match *stage {
            START_DIALOGUE => {
                let name = h.username()?;
                h.npcl(
                    OLD_HAPPY,
                    &format!("Hello again, {name}! Want to go back to Keldagrim?"),
                )?;
                *stage += 1;
            }
            1 => h.show_topics(&[
                BoatTopic {
                    expr: FRIENDLY,
                    text: "Yes, please take me.",
                    to: 2,
                },
                BoatTopic {
                    expr: FRIENDLY,
                    text: "What, on your ship? No way.",
                    to: 3,
                },
            ])?,
            2 => {
                h.end()?;
                h.submit_boat_pulse(false)?;
            }
            3 => {
                h.npcl(OLD_NORMAL, "Hey, it was only a little accident! Calm down!")?;
                *stage = END_DIALOGUE;
            }
            _ => {}
        }
    }
    Ok(true)
}

/// `DwarvenBoatmanBackDialogue.handle`: always true.
pub fn back_handle<H: BoatHost + ?Sized>(h: &mut H, stage: &mut i32, _button: i32) -> Result<bool> {
    match *stage {
        START_DIALOGUE => {
            h.npcl(OLD_HAPPY, "Want me to take you back to the mines?")?;
            *stage += 1;
        }
        1 => h.show_topics(&[
            BoatTopic {
                expr: FRIENDLY,
                text: "Yes, please take me.",
                to: 2,
            },
            BoatTopic {
                expr: FRIENDLY,
                text: "What, on your ship! No thanks!",
                to: 3,
            },
        ])?,
        2 => {
            h.end()?;
            h.submit_boat_pulse(true)?;
        }
        3 => {
            h.npcl(OLD_NORMAL, "Hey now, it was only a slight accident!")?;
            *stage += 1;
        }
        4 => {
            h.playerl(
                FRIENDLY,
                "A slight accident?? Have you any idea how much time I spent rebuilding that statue?",
            )?;
            *stage += 1;
        }
        5 => {
            h.npcl(
                OLD_NORMAL,
                "Calm down, calm down! You got what you paid for the trip, didn't you?",
            )?;
            *stage = END_DIALOGUE;
        }
        _ => {}
    }
    Ok(true)
}

/// A travel pulse: which way and its `counter`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Boat {
    pub back: bool,
    pub counter: i32,
}

/// `Travel{Forth,Back}Pulse.pulse()`: the fade out, the teleport on the
/// third tick after, the fade in, then the unlock (Forth also sets
/// keldagrim-visited) and true.
pub fn boat_pulse<H: BoatHost + ?Sized>(h: &mut H, b: &mut Boat) -> Result<bool> {
    let counter = b.counter;
    b.counter = b.counter.wrapping_add(1);
    match counter {
        0 => {
            h.lock(10)?;
            h.open_interface(FADE_TO_BLACK)?;
        }
        3 => h.teleport(if b.back { BACK_TO } else { FORTH_TO })?,
        4 => {
            h.close_interface()?;
            h.open_interface(FADE_FROM_BLACK)?;
        }
        6 => {
            h.unlock()?;
            h.close_interface()?;
            if !b.back {
                h.set_attribute_bool(VISITED, true)?;
            }
            return Ok(true);
        }
        _ => {}
    }
    Ok(false)
}
