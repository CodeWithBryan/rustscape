//! The Brimhaven Agility Arena's two dialogue files:
//! `CapnIzzyDialogue(it)` (talk-to 0, the entrance ladder without the fee
//! 1, pay 2) and `PirateJackieDialogue`, which BrimhavenListeners opens
//! with `openDialogue`.
//!
//! Differential corpus: `fixtures/brimhaven-dialogues`
//! (oracle/brimhaven-dialogues), replayed by `tests/brimhaven_dialogues.rs`
//! over [`handle`] with the oracle's declared state. Every outside call is
//! a [`Host`] method; the file's stage is the host's.

/// `END_DIALOGUE`.
pub const END_DIALOGUE: i32 = 1_000_000;
/// `NPCs.PARROT_4535`, `NPCs.CAPN_IZZY_NO_BEARD_437`,
/// `NPCs.PIRATE_JACKIE_THE_FRUIT_1055`.
pub const PARROT: i32 = 4535;
pub const IZZY: i32 = 437;
pub const JACKIE: i32 = 1055;
/// `Items.COINS_995`, `Items.COINS_6964` (the item dialogue's model).
pub const COINS: i32 = 995;
pub const COINS_MODEL: i32 = 6964;
/// `Skills.AGILITY`.
pub const AGILITY: i32 = 16;
/// `Components.AGILITYARENA_TRADE_6`.
pub const TRADE: i32 = 6;
/// The attribute the fee sets (read without, written with "/save:").
pub const PAID: &str = "capn_izzy";
pub const PAID_SAVE: &str = "/save:capn_izzy";

pub const IZZY_CLASS: &str = "content.region.karamja.brimhaven.dialogue.CapnIzzyDialogue";
pub const JACKIE_CLASS: &str = "content.region.karamja.brimhaven.dialogue.PirateJackieDialogue";

/// Which file: `CapnIzzyDialogue(it)` or `PirateJackieDialogue()`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dialogue {
    Izzy(i32),
    Jackie,
}
impl Dialogue {
    pub fn class(self) -> &'static str {
        match self {
            Dialogue::Izzy(_) => IZZY_CLASS,
            Dialogue::Jackie => JACKIE_CLASS,
        }
    }
}

/// The FacialExpressions the files name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Expr {
    Happy,
    Angry,
    Thinking,
    Neutral,
    HalfAsking,
    Amazed,
}
impl Expr {
    pub fn name(self) -> &'static str {
        match self {
            Expr::Happy => "HAPPY",
            Expr::Angry => "ANGRY",
            Expr::Thinking => "THINKING",
            Expr::Neutral => "NEUTRAL",
            Expr::HalfAsking => "HALF_ASKING",
            Expr::Amazed => "AMAZED",
        }
    }
}

/// AchievementDiary's calls on the Karamja diary, level 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Diary {
    CanClaim,
    CanReplace,
    FlagRewarded,
    GrantReplacement,
}
impl Diary {
    pub fn name(self) -> &'static str {
        match self {
            Diary::CanClaim => "canClaimLevelRewards",
            Diary::CanReplace => "canReplaceReward",
            Diary::FlagRewarded => "flagRewarded",
            Diary::GrantReplacement => "grantReplacement",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    /// A NullPointerException.
    Null,
    /// A failure of the binding, not of the original.
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

pub trait Host {
    /// The file's `stage` (read).
    fn stage(&mut self) -> Result<i32>;
    /// The file's `stage` (written).
    fn set_stage(&mut self, stage: i32) -> Result<()>;
    /// `playerl(expr, msg)`.
    fn playerl(&mut self, expr: Expr, msg: &str) -> Result<()>;
    /// `npcl(expr, msg)` (`id` None) or `npcl(id, expr, msg)`.
    fn npcl(&mut self, id: Option<i32>, expr: Expr, msg: &str) -> Result<()>;
    /// `options(vararg options)` with the default title.
    fn options(&mut self, options: &[&str]) -> Result<()>;
    /// `sendNormalDialogue(NPC(id), expr, lines...)`.
    fn normal_dialogue(&mut self, npc: i32, expr: Expr, lines: &[&str]) -> Result<()>;
    /// The file's `end()`.
    fn end(&mut self) -> Result<()>;
    /// `getAttribute(player, key, false)`.
    fn attribute(&mut self, key: &str) -> Result<bool>;
    /// `setAttribute(player, key, true)`.
    fn set_attribute(&mut self, key: &str) -> Result<()>;
    /// `inInventory(player, id, amount)`.
    fn in_inventory(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `removeItem(player, Item(id, amount))`.
    fn remove_item(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `sendItemDialogue(player, id, message)`.
    fn item_dialogue(&mut self, id: i32, message: &str) -> Result<()>;
    /// `sendMessage(player, message)`.
    fn message(&mut self, message: &str) -> Result<()>;
    /// `freeSlots(player)`.
    fn free_slots(&mut self) -> Result<i32>;
    /// `Skillcape.isMaster(player, skill)`.
    fn is_master(&mut self, skill: i32) -> Result<bool>;
    /// `Skillcape.purchase(player, skill)` (its answer is not read).
    fn purchase(&mut self, skill: i32) -> Result<()>;
    /// `openInterface(player, id)`.
    fn open_interface(&mut self, id: i32) -> Result<()>;
    /// `AchievementDiary.<call>(player, DiaryType.KARAMJA, 0)`.
    fn diary(&mut self, call: Diary) -> Result<bool>;
}

/// The file's `handle(componentID, buttonID)`.
pub fn handle<H: Host + ?Sized>(h: &mut H, dialogue: Dialogue, button: i32) -> Result<()> {
    match dialogue {
        Dialogue::Izzy(0) => izzy_talk(h, button),
        Dialogue::Izzy(1) => izzy_ladder(h),
        Dialogue::Izzy(2) => pay(h),
        Dialogue::Izzy(_) => Ok(()),
        Dialogue::Jackie => jackie(h, button),
    }
}

/// `.also { stage++ }`.
fn next<H: Host + ?Sized>(h: &mut H) -> Result<()> {
    let stage = h.stage()?;
    h.set_stage(stage + 1)
}

fn npcl<H: Host + ?Sized>(h: &mut H, expr: Expr, msg: &str) -> Result<()> {
    h.npcl(None, expr, msg)
}

fn izzy_talk<H: Host + ?Sized>(h: &mut H, button: i32) -> Result<()> {
    use Expr::*;
    let stage = h.stage()?;
    match stage {
        0 => {
            h.playerl(Happy, "Ahoy Cap'n!")?;
            next(h)
        }
        1 => {
            npcl(h, Happy, "Ahoy there!")?;
            next(h)
        }
        2 => {
            h.npcl(Some(PARROT), Angry, "Avast ye scurvy swabs!")?;
            next(h)
        }
        3 => {
            h.playerl(Thinking, "Huh?")?;
            next(h)
        }
        4 => {
            npcl(
                h,
                Happy,
                "Don't mind me parrot, he's Cracked Jenny's Tea Cup!",
            )?;
            next(h)
        }
        5 => {
            if h.is_master(AGILITY)? {
                h.options(&[
                    "What is this place?",
                    "What do I do in the arena?",
                    "I'd like to use the Agility Arena, please.",
                    "Is it true you sell the Skillcape of Agility?",
                    "See you later.",
                ])?;
                next(h)
            } else {
                h.options(&[
                    "What is this place?",
                    "What do I do in the arena?",
                    "I'd like to use the Agility Arena, please.",
                    "Can you tell me a bit about the Skillcape of Agility, please?",
                    "See you later.",
                ])?;
                h.set_stage(7)
            }
        }
        6 | 7 => {
            let (expr, text, to) = match (stage, button) {
                (_, 1) => (Neutral, "What is this place?", 10),
                (_, 2) => (Neutral, "What do I do in the arena?", 20),
                (_, 3) => (Neutral, "I'd like to use the Agility Arena, please.", 30),
                (6, 4) => (HalfAsking, "May I buy a Skillcape of Agility, please?", 40),
                (_, 4) => (
                    Neutral,
                    "Can you tell me a bit about the Skillcape of Agility, please?",
                    50,
                ),
                (_, 5) => (Neutral, "See you later.", END_DIALOGUE),
                _ => return Ok(()),
            };
            h.playerl(expr, text)?;
            h.set_stage(to)
        }
        10 => {
            npcl(
                h,
                Neutral,
                "This, me hearty, is the entrance to the Brimhaven, Agility Arena!",
            )?;
            next(h)
        }
        11 => {
            npcl(
                h,
                Neutral,
                "I were diggin for buried treasure when I found it! Amazed I was! It was a sight to behold!",
            )?;
            next(h)
        }
        12 => {
            npcl(
                h,
                Neutral,
                "It were the biggest thing I'd ever seen! it must've been at least a league from side to side!",
            )?;
            next(h)
        }
        13 => {
            npcl(h, Neutral, "It made me list, I were that excited!")?;
            next(h)
        }
        14 => {
            npcl(
                h,
                Neutral,
                "I'd found a huge cave with all these platforms. I reckon it be an ancient civilisation that made it. I had to be mighty careful as there was these traps everywhere! Dangerous it was!",
            )?;
            next(h)
        }
        15 => {
            npcl(h, Neutral, "Entrance is only 200 coins!")?;
            h.set_stage(5)
        }
        20 => {
            npcl(
                h,
                Neutral,
                "Well, me hearty, it's simple. Ye can cross between two platforms by using the traps or obstacles strung across 'em. Try and make your way to the pillar that is indicated by the flashing arrow.",
            )?;
            next(h)
        }
        21 => {
            npcl(
                h,
                Neutral,
                "Ye receive tickets for tagging more than one pillar in a row. So ye won't get a ticket from the first pillar but ye will for every platform ye tag in a row after that.",
            )?;
            next(h)
        }
        22 => {
            npcl(
                h,
                Neutral,
                "If ye miss a platform ye will miss out on the next ticket so try and get every platform you can! When ye be done, take the tickets to Jackie over there and she'll exchange them for more stuff!",
            )?;
            next(h)
        }
        23 => {
            h.playerl(Neutral, "Thanks!")?;
            h.set_stage(5)
        }
        30 => {
            npcl(h, Neutral, "Aye, entrance be 200 coins.")?;
            next(h)
        }
        31 => {
            h.npcl(Some(PARROT), Angry, "Pieces of eight!")?;
            next(h)
        }
        32 => {
            npcl(
                h,
                Amazed,
                "A word of warning me hearty! There are dangerous traps down there!",
            )?;
            next(h)
        }
        33 => {
            h.options(&["Ok, here's 200 coins.", "Never mind."])?;
            next(h)
        }
        34 => match button {
            1 => {
                h.playerl(Neutral, "Ok, here's 200 coins.")?;
                next(h)
            }
            2 => {
                h.playerl(Neutral, "Never mind.")?;
                h.set_stage(END_DIALOGUE)
            }
            _ => Ok(()),
        },
        35 => {
            if !h.attribute(PAID)? {
                if h.in_inventory(COINS, 200)? && h.remove_item(COINS, 200)? {
                    h.item_dialogue(COINS_MODEL, "You give Cap'n Izzy 200 coins.")?;
                    next(h)?;
                    npcl(h, Happy, "May the wind be in ye sails!")?;
                    h.set_stage(END_DIALOGUE)?;
                    h.message("You give Cap'n Izzy 200 coins.")?;
                    h.set_attribute(PAID_SAVE)
                } else {
                    h.end()?;
                    h.message("You don't have the 200 coin entrance fee.")
                }
            } else {
                npcl(h, Neutral, "Avast there, ye've already paid!")?;
                h.set_stage(END_DIALOGUE)
            }
        }
        40 => {
            npcl(
                h,
                Neutral,
                "Most certainly, I think it'll really suit you. All that remains to be done is pay me 99000 gold!",
            )?;
            next(h)
        }
        41 => {
            h.options(&["I'm afraid I can't afford that.", "Certainly, here you go."])?;
            next(h)
        }
        42 => match button {
            1 => {
                h.playerl(Neutral, "I'm afraid I can't afford that.")?;
                next(h)
            }
            2 => {
                h.playerl(Happy, "Certainly, here you go.")?;
                h.set_stage(44)
            }
            _ => Ok(()),
        },
        43 => {
            npcl(
                h,
                Neutral,
                "So sad, too bad. Go and pickpocket some wealthy people and come back here once you're richer.",
            )?;
            h.set_stage(END_DIALOGUE)
        }
        44 => {
            if !h.in_inventory(COINS, 99000)? {
                h.playerl(
                    Neutral,
                    "But, unfortunately, I don't have enough money with me.",
                )?;
                h.set_stage(45)
            } else if h.free_slots()? < 2 {
                npcl(
                    h,
                    Neutral,
                    "Unfortunately all Skillcapes are only available with a free hood, it's part of a skill promotion deal; buy one get one free, you know. So you'll need to free up some inventory space before I can sell you one.",
                )?;
                h.set_stage(END_DIALOGUE)
            } else {
                h.purchase(AGILITY)?;
                npcl(h, Happy, "Excellent! That cape really does suit you.")?;
                h.set_stage(END_DIALOGUE)
            }
        }
        45 => {
            npcl(h, Neutral, "Well, come back and see me when you do.")?;
            h.set_stage(END_DIALOGUE)
        }
        50 => {
            h.normal_dialogue(
                IZZY,
                Neutral,
                &[
                    "Aye, to be sure! The Skillcape of Agility be the symbol",
                    "of the master of dexterity! One who wears it can climb",
                    "like a cat, run like the wind and jump like...err, well",
                    "jump like a jumping thing!",
                ],
            )?;
            next(h)
        }
        51 => {
            npcl(h, Neutral, "Now, be there anything else ye'd like to know?")?;
            h.set_stage(5)
        }
        _ => Ok(()),
    }
}

/// `CapnIzzyDialogue(1)`: the entrance ladder without the fee.
fn izzy_ladder<H: Host + ?Sized>(h: &mut H) -> Result<()> {
    match h.stage()? {
        0 => {
            h.npcl(Some(PARROT), Expr::Angry, "Clap him in irons!")?;
            next(h)
        }
        1 => {
            h.npcl(Some(IZZY), Expr::Neutral, "Ahoy there! Pay up first!")?;
            h.set_stage(END_DIALOGUE)
        }
        _ => Ok(()),
    }
}

/// `CapnIzzyDialogue(2)`: pay (the stage is not read).
fn pay<H: Host + ?Sized>(h: &mut H) -> Result<()> {
    if !h.attribute(PAID)? {
        if h.in_inventory(COINS, 200)? && h.remove_item(COINS, 200)? {
            h.item_dialogue(
                COINS_MODEL,
                "You give Cap'n Izzy the 200 coin entrance fee.",
            )?;
            h.set_stage(END_DIALOGUE)?;
            h.message("You give Cap'n Izzy the 200 coin entrance fee.")?;
            h.set_attribute(PAID_SAVE)
        } else {
            h.message("You don't have the 200 coin entrance fee.")
        }
    } else {
        h.npcl(
            Some(IZZY),
            Expr::Neutral,
            "Avast there, ye've already paid!",
        )?;
        h.set_stage(END_DIALOGUE)
    }
}

fn jackie<H: Host + ?Sized>(h: &mut H, button: i32) -> Result<()> {
    use Expr::Neutral;
    match h.stage()? {
        0 => {
            h.playerl(Neutral, "Ahoy there!")?;
            next(h)
        }
        1 => {
            npcl(h, Neutral, "Ahoy!")?;
            next(h)
        }
        2 => {
            h.options(&[
                "What is this place?",
                "What do you do?",
                "I'd like to trade in my tickets, please.",
                "I have a question about my Achievement Diary.",
                "See you later.",
            ])?;
            next(h)
        }
        3 => {
            let (text, to) = match button {
                1 => ("What is this place?", 10),
                2 => ("What do you do?", 20),
                3 => ("I'd like to trade in my tickets, please.", 30),
                4 => ("I have a question about my Achievement Diary.", 40),
                5 => ("See you later.", END_DIALOGUE),
                _ => return Ok(()),
            };
            h.playerl(Neutral, text)?;
            h.set_stage(to)
        }
        10 => {
            npcl(h, Neutral, "Welcome to the Brimhaven Agility Arena!")?;
            next(h)
        }
        11 => {
            npcl(
                h,
                Neutral,
                "If ye want to know more talk to Cap'n Izzy, he found it!",
            )?;
            h.set_stage(END_DIALOGUE)
        }
        20 => {
            npcl(
                h,
                Neutral,
                "I be the Jack o' tickets. I exchange the tickets ye collect in the Agility Arena for more stuff. Ye can obtain more agility experience or some items ye won't find anywhere else!",
            )?;
            next(h)
        }
        21 => {
            h.playerl(Neutral, "Sounds good!")?;
            h.set_stage(END_DIALOGUE)
        }
        30 => {
            npcl(h, Neutral, "Aye, ye be on the right track.")?;
            h.set_stage(END_DIALOGUE)?;
            h.end()?;
            h.open_interface(TRADE)
        }
        40 => {
            if h.diary(Diary::CanClaim)? {
                h.playerl(
                    Neutral,
                    "I've done all the easy tasks in my Karamja Achievement Diary.",
                )?;
                h.set_stage(410)
            } else if h.diary(Diary::CanReplace)? {
                h.playerl(Neutral, "I've seemed to have lost my gloves..")?;
                h.set_stage(420)
            } else {
                h.options(&[
                    "What is the Achievement Diary?",
                    "What are the rewards?",
                    "How do I claim the rewards?",
                    "See you later.",
                ])?;
                next(h)
            }
        }
        41 => {
            let (text, to) = match button {
                1 => ("What is the Achievement Diary?", 430),
                2 => ("What are the rewards?", 440),
                3 => ("How do I claim the rewards?", 450),
                4 => ("See you later.", END_DIALOGUE),
                _ => return Ok(()),
            };
            h.playerl(Neutral, text)?;
            h.set_stage(to)
        }
        410 => {
            npcl(
                h,
                Neutral,
                "Arr, ye have that, I see yer list. I s'pose ye'll be wanting yer reward then!",
            )?;
            next(h)
        }
        411 => {
            h.playerl(Neutral, "Yes please.")?;
            next(h)
        }
        412 => {
            h.diary(Diary::FlagRewarded)?;
            npcl(
                h,
                Neutral,
                "These 'ere Karamja gloves be a symbol of yer explorin' on the island. All the merchants will recognise 'em when yer wear 'em and mabe give ye a little discount. I'll ave a word with some of the seafarin' folk who ",
            )?;
            next(h)
        }
        413 => {
            npcl(
                h,
                Neutral,
                "sail to Port Sarim and Ardougne, so they'll take ye on board half price if year wearin' them. Arrr, take this lamp I found washed ashore too.",
            )?;
            next(h)
        }
        414 => {
            h.playerl(Neutral, "Wow, thanks!")?;
            h.set_stage(40)
        }
        420 => {
            h.diary(Diary::GrantReplacement)?;
            npcl(
                h,
                Neutral,
                "Arr matey, have another pair. Ye better be more careful this time.",
            )?;
            h.set_stage(40)
        }
        430 => {
            npcl(
                h,
                Neutral,
                "It's a diary that helps you keep track of particular achievements. Here on Karamja it can help you discover some quite useful things. Eventually, with enough exploration, the people of Karamja will reward you.",
            )?;
            next(h)
        }
        431 => {
            npcl(
                h,
                Neutral,
                "You can see what tasks you have listed by clicking on the green button in the Quest List.",
            )?;
            h.set_stage(40)
        }
        440 => {
            h.normal_dialogue(
                JACKIE,
                Neutral,
                &[
                    "Well, there's three different pairs of Karamja gloves,",
                    "which match up with the three levels of difficulty. Each",
                    "has the same rewards as the previous level, and an",
                    "additional one too... but I won't spoil your surprise.",
                ],
            )?;
            next(h)
        }
        441 => {
            npcl(
                h,
                Neutral,
                "Rest assured, the people of Karamja are happy to see you visiting the island.",
            )?;
            h.set_stage(40)
        }
        450 => {
            npcl(
                h,
                Neutral,
                "To claim the different Karamja gloves, speak to Kaleb Paramaya in Shilo Village, one of the jungle foresters near the Kharazi Jungle, or me.",
            )?;
            h.set_stage(40)
        }
        _ => Ok(()),
    }
}
