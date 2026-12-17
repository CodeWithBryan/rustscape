//! The Shantay Pass's two dialogue plugins: `ShantayDialogue` (Shantay,
//! 836: the pass, the shop, the jail and its fine) and `ShantayGuard` (the
//! guards 837 and 838: the pass check and the walk through the gate).
//! Checked against the unchanged sources by the region access corpus (its
//! `dialogue` cases, docs/region-access.md).
//!
//! Each dialogue's calls on the interpreter, the inventory and the player
//! are [`ShantayHost`], [`Host`] and [`DitchHost`] services; the rest
//! (options, `end`, `close`, locks, the pulses, the shop, the NPC lookup)
//! is [`TalkHost`].
use super::{
    COINS, DitchHost, Error, Host, NO_MONEY, Result, SHANTAY, SHANTAY_GUARD, SHANTAY_JAIL,
    SHANTAY_PASS, ShantayHost,
};

pub const SHANTAY_DIALOGUE_CLASS: &str = "content.region.desert.dialogue.ShantayDialogue";
pub const GUARD_DIALOGUE_CLASS: &str = "content.region.desert.dialogue.ShantayGuard";
/// The guard at the gate (`npc.getId() != 837`).
pub const GATE_GUARD: i32 = 837;
/// `FacialExpression.NEUTRAL`, `HALF_GUILTY`; a null expression.
pub const NEUTRAL: i32 = 9808;
pub const HALF_GUILTY: i32 = 9760;
pub const NONE: i32 = -1;
/// The player as `sendDialogues`' npc.
const PLAYER: i32 = -1;
/// The jail inside the pass and the Port Sarim prison.
pub const JAIL: [i32; 3] = [3298, 3123, 0];
pub const PRISON: [i32; 3] = [3018, 3188, 0];
/// The "/save:" key the jail pulse sets.
pub const SAVED_JAIL: &str = "/save:shantay-jail";
/// `ShantayDialogue`'s jail pulse: `new Pulse(3, player)`.
pub const JAIL_PULSE_DELAY: i32 = 3;
/// `ShantayGuard`'s walk pulse: `new Pulse(1, player)`.
pub const PASS_PULSE_DELAY: i32 = 1;
pub const JAIL_PULSE_CLASS: &str = "content.region.desert.dialogue.ShantayDialogue$1";
pub const PASS_PULSE_CLASS: &str = "content.region.desert.dialogue.ShantayGuard$1";
pub const OPTIONS_TITLE: &str = "Select an Option";

/// One of the two dialogue classes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Which {
    Shantay,
    Guard,
}
impl Which {
    pub fn class_name(self) -> &'static str {
        match self {
            Self::Shantay => SHANTAY_DIALOGUE_CLASS,
            Self::Guard => GUARD_DIALOGUE_CLASS,
        }
    }
    /// `getIds()`.
    pub fn ids(self) -> &'static [i32] {
        match self {
            Self::Shantay => &[SHANTAY],
            Self::Guard => &[GATE_GUARD, SHANTAY_GUARD],
        }
    }
}

/// An `Object... args` entry of `open`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arg {
    /// An NPC, by id.
    Npc(i32),
    Null,
    /// Anything else (`true`).
    Other,
}

/// A dialogue instance's fields (`newInstance(player)`): its stage and
/// its NPC (by id).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Talk {
    pub stage: i32,
    pub npc: Option<i32>,
}

/// The dialogue calls beyond [`ShantayHost`], [`Host`] and [`DitchHost`].
pub trait TalkHost {
    /// `interpreter.sendOptions(title, options...)`.
    fn send_options(&mut self, title: &str, options: &[&str]) -> Result<()>;
    /// `DialoguePlugin.end()`: `interpreter.close()`.
    fn end(&mut self) -> Result<()>;
    /// `DialoguePlugin.close()`: the chatbox closed, 137 opened, finished.
    fn close(&mut self) -> Result<()>;
    /// `player.lock(ticks)`.
    fn lock(&mut self, ticks: i32) -> Result<()>;
    /// `player.lock()`: until unlocked.
    fn lock_forever(&mut self) -> Result<()>;
    /// `player.unlock()`.
    fn unlock(&mut self) -> Result<()>;
    /// `npc.openShop(player)` of the dialogue's NPC.
    fn open_shop(&mut self, npc: i32) -> Result<()>;
    /// `Repository.findNPC(id)`: the NPC's id, or `None`.
    fn find_npc(&mut self, id: i32) -> Result<Option<i32>>;
    /// `GameWorld.getPulser().submit(new Pulse(3, player) {..})`: its
    /// `pulse()` is [`jail_pulse`] on this dialogue.
    fn submit_jail_pulse(&mut self) -> Result<()>;
    /// `GameWorld.getPulser().submit(new Pulse(1, player) {..})`: its
    /// `pulse()` is [`pass_pulse`] with `dest`.
    fn submit_pass_pulse(&mut self, dest: [i32; 3]) -> Result<()>;
}

/// The hosts the dialogues run on.
pub trait DialogueHost: Host + DitchHost + ShantayHost + TalkHost {}
impl<T: Host + DitchHost + ShantayHost + TalkHost + ?Sized> DialogueHost for T {}

/// `open(args)`: `args[0]` is read first (an empty array throws), then
/// the length.
pub fn open<H: DialogueHost + ?Sized>(
    h: &mut H,
    which: Which,
    talk: &mut Talk,
    args: &[Arg],
) -> Result<bool> {
    match args.first() {
        None => return Err(Error::Index),
        Some(Arg::Npc(id)) => talk.npc = Some(*id),
        Some(_) => {}
    }
    match which {
        Which::Shantay => {
            if args.len() == 2 {
                h.message("Shantay saunters over to talk with you.")?;
                h.send_dialogues(
                    SHANTAY,
                    NEUTRAL,
                    false,
                    &[
                        "If you want to be let out, you have to pay a fine of",
                        "five gold. Do you want to pay now?",
                    ],
                )?;
                talk.stage = 703;
                return Ok(true);
            }
            h.send_dialogues(SHANTAY, NEUTRAL, false, &["Hello effendi, I am Shantay."])?;
            talk.stage = 0;
        }
        Which::Guard => {
            if args.len() == 2 {
                h.send_dialogues(
                    SHANTAY_GUARD,
                    NONE,
                    false,
                    &["Can I see your Desert Pass please?"],
                )?;
                talk.stage = 13;
                return Ok(true);
            }
            if talk.npc.is_some_and(|id| id != GATE_GUARD) {
                h.send_dialogues(SHANTAY_GUARD, HALF_GUILTY, false, &["Hello there!"])?;
                talk.stage = 0;
            } else {
                h.send_dialogues(
                    SHANTAY_GUARD,
                    NONE,
                    false,
                    &[
                        "Go talk to Shantay. I'm on duty and I don't have time",
                        "to talk to the likes of you!",
                    ],
                )?;
                talk.stage = 100;
            }
        }
    }
    Ok(true)
}

/// `handle(interfaceId, buttonId)`: always true.
pub fn handle<H: DialogueHost + ?Sized>(
    h: &mut H,
    which: Which,
    talk: &mut Talk,
    button: i32,
) -> Result<bool> {
    match which {
        Which::Shantay => shantay(h, talk, button)?,
        Which::Guard => guard(h, talk, button)?,
    }
    Ok(true)
}

fn npc<H: DialogueHost + ?Sized>(h: &mut H, lines: &[&str]) -> Result<()> {
    h.send_dialogues(SHANTAY, NEUTRAL, false, lines)
}
fn player<H: DialogueHost + ?Sized>(h: &mut H, expression: i32, lines: &[&str]) -> Result<()> {
    h.send_dialogues(PLAYER, expression, false, lines)
}

/// The fine paid: the coins taken, the messages and Shantay's line, or the
/// player's apology.
fn pay_fine<H: DialogueHost + ?Sized>(h: &mut H, talk: &mut Talk, unjail: bool) -> Result<()> {
    if h.inventory_remove(COINS, 5)? {
        h.message("You hand over the five gold pieces to Shantay.")?;
        h.message("Shantay unlocks the door to the cell.")?;
        npc(h, &["Great, Effendi, now please try to keep the peace."])?;
        if unjail {
            h.remove_attribute(SHANTAY_JAIL)?;
        }
        talk.stage = 822;
    } else {
        player(h, NEUTRAL, &[NO_MONEY])?;
        talk.stage = 825;
    }
    Ok(())
}

fn shantay<H: DialogueHost + ?Sized>(h: &mut H, talk: &mut Talk, button: i32) -> Result<()> {
    match talk.stage {
        0 => {
            npc(
                h,
                &[
                    "I see you're new. Please read the billboard poster",
                    "before going into the desert. It'll give yer details on the",
                    "dangers you can face.",
                ],
            )?;
            talk.stage = 1;
        }
        1 => {
            npc(
                h,
                &[
                    "There is a heartbroken mother just past the gates and",
                    "in the desert. Her name is Irena and she mourns her",
                    "lost daughter. Such a shame.",
                ],
            )?;
            talk.stage = 2;
        }
        2 => {
            h.send_options(
                OPTIONS_TITLE,
                &[
                    "What is this place?",
                    "Can I see what you have to sell please?",
                    "I must be going.",
                    "I want to buy a Shantay pass for 5 gold coins.",
                ],
            )?;
            talk.stage = 3;
        }
        3 => match button {
            1 => {
                player(h, NEUTRAL, &["What is this place?"])?;
                talk.stage = 10;
            }
            2 => {
                player(h, NEUTRAL, &["Can I see what you have to sell please?"])?;
                talk.stage = 20;
            }
            3 => {
                player(h, NEUTRAL, &["I must be going."])?;
                talk.stage = 30;
            }
            4 => {
                player(
                    h,
                    NEUTRAL,
                    &["I want to buy a Shantay pass for 5 gold coins."],
                )?;
                talk.stage = 40;
            }
            _ => {}
        },
        40 => {
            if !h.inventory_contains(COINS, 5)? {
                h.end()?;
                return Ok(());
            }
            if h.inventory_remove(COINS, 5)? {
                h.inventory_add(SHANTAY_PASS, 1)?;
                h.send_item_message(SHANTAY_PASS, &["You purchase a Shantay Pass."])?;
            } else {
                player(h, NEUTRAL, &[NO_MONEY])?;
            }
            talk.stage = 41;
        }
        41 | 31 | 822 | 825 | 712 | 723 => h.end()?,
        30 => {
            npc(h, &["So long..."])?;
            talk.stage = 31;
        }
        10 => {
            npc(
                h,
                &[
                    "This is the pass of Shantay. I guard this area with my",
                    "men. I am responsible for keeping this pass open and",
                    "repaired.",
                ],
            )?;
            talk.stage = 11;
        }
        11 => {
            npc(
                h,
                &[
                    "My men and I prevent outlaws from getting out of the",
                    "desert. And we stop the inexeperienced from a dry death",
                    "in the sands. Which would you say you were?",
                ],
            )?;
            talk.stage = 12;
        }
        12 => {
            h.send_options(
                OPTIONS_TITLE,
                &[
                    "I am definitely an outlaw, prepare to die!",
                    "I am a little inexperienced.",
                    "Er, neither, I'm an adventurer.",
                ],
            )?;
            talk.stage = 13;
        }
        13 => match button {
            1 => {
                player(h, NEUTRAL, &["I am definitely an outlaw, prepare to die."])?;
                talk.stage = 700;
            }
            2 => {
                player(h, NEUTRAL, &["I am a little inexperienced."])?;
                talk.stage = 710;
            }
            3 => {
                player(h, NEUTRAL, &["Er, neither, I'm an adventurer."])?;
                talk.stage = 720;
            }
            _ => {}
        },
        20 => {
            npc(h, &["Absolutely Effendi!"])?;
            talk.stage = 21;
        }
        21 => {
            h.end()?;
            let npc = talk.npc.ok_or(Error::Null)?;
            h.open_shop(npc)?;
        }
        700 => {
            npc(h, &["Ha, very funny....."])?;
            talk.stage = 701;
        }
        701 => {
            npc(h, &["Guards arrest him!"])?;
            talk.stage = 702;
        }
        702 => {
            h.message("The guards arrest you and place you in the jail.")?;
            h.close()?;
            h.lock(10)?;
            h.submit_jail_pulse()?;
        }
        703 => {
            h.send_options(
                OPTIONS_TITLE,
                &["Yes, okay.", "No thanks, you're not having my money."],
            )?;
            talk.stage = 704;
        }
        704 => match button {
            1 => {
                player(h, NEUTRAL, &["Yes, okay."])?;
                talk.stage = 705;
            }
            2 => {
                player(h, NEUTRAL, &["No thanks, you're not having my money."])?;
                talk.stage = 800;
            }
            _ => {}
        },
        705 => pay_fine(h, talk, true)?,
        800 => {
            npc(
                h,
                &[
                    "You have a choice. You can either pay five gold pieces",
                    "or... You can be transported to a maximum security",
                    "prison in Port Sarim",
                ],
            )?;
            talk.stage = 801;
        }
        801 => {
            npc(h, &["Will you pay the five gold pieces?"])?;
            talk.stage = 802;
        }
        802 => {
            h.send_options(OPTIONS_TITLE, &["Yes, okay.", "No, do your worst!"])?;
            talk.stage = 803;
        }
        803 => match button {
            1 => {
                player(h, NEUTRAL, &["Yes, okay."])?;
                talk.stage = 820;
            }
            2 => {
                player(h, NEUTRAL, &["No, do your worst!"])?;
                talk.stage = 804;
            }
            _ => {}
        },
        804 => {
            npc(
                h,
                &[
                    "You are to be transported to a maximum security",
                    "prison in Port Sarim. I hope you've learnt an important",
                    "lesson from this.",
                ],
            )?;
            talk.stage = 805;
        }
        805 => {
            h.message("You find yourself in a prison.")?;
            h.remove_attribute(SHANTAY_JAIL)?;
            h.teleport(PRISON)?;
            h.end()?;
        }
        820 => {
            npc(h, &["Good, I see that you have come to your senses."])?;
            talk.stage = 821;
        }
        821 => pay_fine(h, talk, false)?,
        710 => {
            npc(
                h,
                &[
                    "Can I recommend that you purchase a full waterskin",
                    "and a knife! These items will no doubt save your life. A",
                    "waterskin will keep water from evaporating in the desert.",
                ],
            )?;
            talk.stage = 711;
        }
        711 => {
            npc(
                h,
                &[
                    "And a keen woodsman with a knife can extract juice",
                    "from a cactus. Before you go into the desert, it's",
                    "advisable to wear desert clothes. It's very hot in the",
                    "desert and you'll surely cook if you wear amour.",
                ],
            )?;
            talk.stage = 712;
        }
        720 => {
            npc(
                h,
                &[
                    "Great, I have just the thing for you the desert adventurer.",
                    "I sell desert clothes which will keep you cool in the heat",
                    "of the desert. I also sell waterskins so that you won't",
                    "die in the desert.",
                ],
            )?;
            talk.stage = 721;
        }
        721 => {
            npc(
                h,
                &[
                    "A waterskin and a knife help you survive from the juice",
                    "of a cactus. Use the chest to store your items, we'll take",
                    "them to the bank. It's hot in the desert, you'll bake in",
                    "all that armour.",
                ],
            )?;
            talk.stage = 722;
        }
        722 => {
            npc(
                h,
                &[
                    "To keep the pass open we ask for 5 gold pieces. And",
                    "we give you a Shantay Pass, just ask to see what I sell",
                    "to buy one.",
                ],
            )?;
            talk.stage = 723;
        }
        _ => {}
    }
    Ok(())
}

/// ShantayDialogue's jail pulse (`new Pulse(3, player)`): the saved
/// attribute, the jail, Shantay's fine line on the dialogue's interpreter
/// and stage 703. Always true.
pub fn jail_pulse<H: DialogueHost + ?Sized>(h: &mut H, talk: &mut Talk) -> Result<bool> {
    h.set_attribute_bool(SAVED_JAIL, true)?;
    h.teleport(JAIL)?;
    npc(
        h,
        &[
            "You'll have to stay in there until you pay the fine of",
            "five gold pieces. Do you want to pay now?",
        ],
    )?;
    talk.stage = 703;
    Ok(true)
}

fn guard<H: DialogueHost + ?Sized>(h: &mut H, talk: &mut Talk, button: i32) -> Result<()> {
    let guard_line = |h: &mut H, expression: i32, lines: &[&str]| {
        h.send_dialogues(SHANTAY_GUARD, expression, false, lines)
    };
    match talk.stage {
        0 => {
            guard_line(h, HALF_GUILTY, &["What can I do for you?"])?;
            talk.stage = 1;
        }
        1 => {
            h.send_options(
                OPTIONS_TITLE,
                &["I'd like to go into the desert please.", "Nothing thanks."],
            )?;
            talk.stage = 2;
        }
        2 => match button {
            1 => {
                player(h, HALF_GUILTY, &["I'd like to go into the desert please."])?;
                talk.stage = 10;
            }
            2 => h.end()?,
            _ => {}
        },
        10 => {
            guard_line(h, HALF_GUILTY, &["Of course!"])?;
            talk.stage = 11;
        }
        11 => {
            if !h.inventory_contains_item(SHANTAY_PASS, 1)? {
                // sendDialogues(Repository.findNPC(838), null, ...): a null
                // NPC throws.
                let id = h.find_npc(SHANTAY_GUARD)?.ok_or(Error::Null)?;
                h.send_dialogues(
                    id,
                    NONE,
                    false,
                    &[
                        "You need a Shantay pass to get through this gate. See",
                        "Shantay, he will sell you one for a very reasonable",
                        "price.",
                    ],
                )?;
                talk.stage = 12;
                return Ok(());
            }
            guard_line(h, NONE, &["Can I see your Desert Pass please?"])?;
            talk.stage = 13;
        }
        12 | 101 => h.end()?,
        13 => {
            if !h.inventory_contains_item(SHANTAY_PASS, 1)? {
                player(h, NONE, &["Sorry, I don't have one with me."])?;
                talk.stage = 101;
                return Ok(());
            }
            h.send_item_message(SHANTAY_PASS, &["You hand over a Shantay Pass."])?;
            talk.stage = 14;
        }
        14 => {
            player(h, NONE, &["Sure, here you go!"])?;
            talk.stage = 15;
        }
        15 => {
            if h.inventory_remove(SHANTAY_PASS, 1)? {
                let dest = if h.player_location()?[1] < 3304 {
                    [3303, 3117, 0]
                } else {
                    [3305, 3117, 0]
                };
                h.find_walk(dest)?;
                h.lock_forever()?;
                h.submit_pass_pulse(dest)?;
            }
            h.end()?;
        }
        100 => {
            h.send_plain_dialogue(&[
                "The guard seems quite bad tempered, probably from having to wear",
                "heavy armour in this intense heat.",
            ])?;
            talk.stage = 101;
        }
        _ => {}
    }
    Ok(())
}

/// ShantayGuard's walk pulse (`new Pulse(1, player)`): at `dest`, unlock
/// and `handleShantayPass` (true); else false.
pub fn pass_pulse<H: DialogueHost + ?Sized>(h: &mut H, dest: [i32; 3]) -> Result<bool> {
    if h.player_location()? == dest {
        h.unlock()?;
        handle_shantay_pass(h)?;
        return Ok(true);
    }
    Ok(false)
}

/// `ShantayGuard.handleShantayPass(player)`: AgilityHandler.walk two tiles
/// south from above y 3116, else north.
pub fn handle_shantay_pass<H: DialogueHost + ?Sized>(h: &mut H) -> Result<()> {
    let here = h.player_location()?;
    let dy = if here[1] > 3116 { -2 } else { 2 };
    h.agility_walk(0, here, [here[0], here[1] + dy, here[2]], None, 0.0)
}
