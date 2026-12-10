//! The ghost disciple of the Ectofuntus:
//! `content.region.morytania.phas.dialogue.GhostDiscipleDialogue` (key
//! 1686, a native-interpreter dialogue plugin) and
//! `content.region.morytania.phas.handlers.TokenCollectOption` (the NPC's
//! "collect", which opens that dialogue with a second argument).
//!
//! [`open`] and [`handle`] take the plugin's `stage` as state the caller
//! keeps. The plugin's `npc` field is `(NPC) args[0]`; the caller keeps it
//! and answers [`Host::disciple_npc`] and [`Host::disciple_player`] with it.
use super::{Error, Host, Result};

pub const DIALOGUE_CLASS: &str = "content.region.morytania.phas.dialogue.GhostDiscipleDialogue";
pub const OPTION_CLASS: &str = "content.region.morytania.phas.handlers.TokenCollectOption";
/// The plugin's key (`getIds()`) and the NPC the option handler is put on.
pub const NPC: i32 = 1686;
/// The definition handler key of TokenCollectOption's `newInstance`.
pub const HANDLER_KEY: &str = "option:collect";
/// The ectotokens (`new Item(4278, amount)`).
pub const TOKENS: i32 = 4278;

/// One of `open`'s `Object... args`, as `(NPC) args[0]` sees it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Arg {
    Npc,
    Null,
    /// Anything else (a boxed integer or boolean).
    Other,
}

/// TokenCollectOption's `handle(player, node, option)`: "collect" opens
/// the dialogue with `(npc, true)`; every option answers true.
pub fn collect(h: &mut (impl Host + ?Sized), option: &str) -> Result<bool> {
    if option == "collect" {
        h.open_disciple_collect()?;
    }
    Ok(true)
}

/// The tokens given for the charges (`getEctoCharges() * 5`), as `open`
/// and stage 80 give them; `None` when there is no room (the player's
/// line sent).
fn give_tokens(h: &mut (impl Host + ?Sized)) -> Result<Option<i32>> {
    let amount = h.ecto_charges()?.wrapping_mul(5);
    if !h.has_space_for(TOKENS, amount)? {
        h.disciple_player(&["Sorry, I don't have enough inventory space."])?;
        return Ok(None);
    }
    Ok(Some(amount))
}

/// GhostDiscipleDialogue's `open(args...)`.
pub fn open(h: &mut (impl Host + ?Sized), args: &[Arg], stage: &mut i32) -> Result<bool> {
    // `npc = (NPC) args[0]`.
    match args.first().ok_or(Error::Index)? {
        Arg::Npc | Arg::Null => {}
        Arg::Other => return Err(Error::Cast),
    }
    if args.len() > 1 {
        let Some(amount) = give_tokens(h)? else {
            // No stage change: the next Continue reaches stage 0.
            return Ok(true);
        };
        if amount > 0 {
            h.add_items(&[(TOKENS, amount)])?;
            h.set_ecto_charges(0)?;
            h.disciple_npc(&[&format!("Certainly, mortal. Here's {amount} ectotokens.")])?;
        } else {
            h.disciple_npc(&["I'm sorry, but you haven't earned any."])?;
        }
        *stage = 81;
        return Ok(true);
    }
    if h.ecto_charges()? > 0 {
        h.disciple_player(&["Can I have the tokens I have earned?"])?;
        *stage = 80;
        return Ok(true);
    }
    if h.plane()? > 0 {
        // The original's `args.length > 1` test here is always false.
        h.disciple_player(&["How do I use the bone grinder?"])?;
        *stage = 60;
        return Ok(true);
    }
    h.disciple_player(&["What is this strange fountain?"])?;
    Ok(true)
}

/// GhostDiscipleDialogue's `handle(interfaceId, buttonId)`.
pub fn handle(h: &mut (impl Host + ?Sized), button: i32, stage: &mut i32) -> Result<bool> {
    match *stage {
        0 => {
            h.disciple_npc(&[
                "This is the Ectofuntus, the most marvellous creation of",
                "Necrovarus, our glorious leader.",
            ])?;
            *stage += 1;
        }
        1 => {
            h.send_dialogue_options(
                "Select an Option",
                &[
                    "What is the Ectofuntus?",
                    "Where do I get ectoplasm from?",
                    "How do I grind bones?",
                    "How do I receive Ectotokens?",
                    "Thanks for your time.",
                ],
            )?;
            *stage += 1;
        }
        2 => {
            let (line, next) = match button {
                1 => ("What is the Ectofuntus?", 10),
                2 => ("Where do I get ectoplasm from?", 20),
                3 => ("How do I grind bones?", 30),
                4 => ("How do I receive Ectotokens?", 40),
                5 => ("Thanks for your time.", 50),
                _ => return Ok(true),
            };
            h.disciple_player(&[line])?;
            *stage = next;
        }
        10 => {
            h.disciple_npc(&[
                "It provides the power to keep us ghosts from passing",
                "over into the next plane of existence.",
            ])?;
            *stage += 1;
        }
        11 => {
            h.disciple_player(&["And how does it work?"])?;
            *stage += 1;
        }
        12 => {
            h.disciple_npc(&[
                "You have to pour a bucket of ectoplasm into the",
                "fountain, a pot of ground bones, and then worship at",
                "the Ectofuntus. A unit of unholy power will then be",
                "created.",
            ])?;
            *stage = 1;
        }
        20 => {
            h.disciple_npc(&[
                "Necrovarus sensed the power bubbling beneath our feet,",
                "and we delved long and deep beneath Port Phasmatys,",
                "until we found a pool of natural ectoplasm. You may",
                "find it by using the trapdoor over there.",
            ])?;
            *stage = 1;
        }
        30 => {
            h.disciple_npc(&[
                "There is a bone grinding machine upstairs. Put bones",
                "of any type into the machine's hopper, and then turn",
                "the handle to grind them. You will need a pot to empty",
                "the machine of ground up bones.",
            ])?;
            *stage = 1;
        }
        40 => {
            h.disciple_npc(&[
                "We disciples keep track of how many units of power",
                "have been produced. Just talk to us once you have",
                "generated some and we will reimburse you with the",
                "correct amount of Ectotokens.",
            ])?;
            *stage += 1;
        }
        41 => {
            h.disciple_player(&["How do I generate units of power?"])?;
            *stage += 1;
        }
        42 => {
            h.disciple_npc(&[
                "You have to pour a bucket of ectoplasm into the",
                "fountain and then worship at the Ectofuntus with a pot",
                "of ground bones. This will create a unit of unholy",
                "power.",
            ])?;
            *stage = 1;
        }
        50 | 61 | 72 | 81 => h.end()?,
        60 => {
            h.disciple_npc(&[
                "Put bones of any type into the machine's hopper, and",
                "then turn the handle to grind them. You will need a pot",
                "to empty the machine of ground up bones.",
            ])?;
            *stage += 1;
        }
        70 => {
            h.disciple_player(&["Err, I was just curious..."])?;
            *stage += 1;
        }
        71 => {
            h.disciple_npc(&[
                "Inside that room is a coffin, inside which lie the mortal",
                "remains of our most glorious master. Necrovarus.",
                "None may enter.",
            ])?;
            *stage += 1;
        }
        80 => {
            let Some(amount) = give_tokens(h)? else {
                *stage += 1;
                return Ok(true);
            };
            *stage += 1;
            h.add_items(&[(TOKENS, amount)])?;
            h.set_ecto_charges(0)?;
            h.disciple_npc(&[&format!("Certainly, mortal. Here's {amount} ectotokens.")])?;
        }
        _ => {}
    }
    Ok(true)
}
