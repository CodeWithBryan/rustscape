//! `ReldoDialogue` (content/region/misthalin/varrock/quest/shieldofarrav/ReldoDialogue.java).
//! Reldo (2660, 2661), the palace librarian in Varrock, registered by
//! ShieldofArrav's `newInstance`: the Shield of Arrav start (the book's quest,
//! `start`), its stage 10 (the book's whereabouts; the bookcase's "book"
//! opening and the book taken) and 20 (Baraeck, `setStage(30)`), The Knight's
//! Sword's Imcando dwarves at its stage 10 (`setStage(20)`), The Lost Tribe's
//! brooch at its stage 40 (`setStage(42)`), the Varrock Achievement Diary
//! (level 1) and his small talk.
//!
//! Checked against fixtures/reldo-dialogue (oracle/reldo-dialogue), which
//! compiles the class with the original ShieldofArrav (its book) and LostTribe
//! under this port's overlay; docs/lost-tribe.md has the scope. Quest calls
//! go through Rune Mysteries' quest service; [`Host`] has the diary statics.
use std::sync::atomic::{AtomicBool, Ordering};

use crate::world::{
    content::{
        self, Container,
        java_plugin::{self as j, lines},
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{Arg, Error, NodeHandle, Plugin, PluginBody, Result, text},
};

/// `getIds()`: Reldo.
pub const IDS: [i32; 2] = [2660, 2661];
/// `Quests.THE_KNIGHTS_SWORD`, `SHIELD_OF_ARRAV`, `THE_LOST_TRIBE`.
pub const THE_KNIGHTS_SWORD: &str = "THE_KNIGHTS_SWORD";
pub const SHIELD_OF_ARRAV: &str = "SHIELD_OF_ARRAV";
pub const THE_LOST_TRIBE: &str = "THE_LOST_TRIBE";
/// `Items.BROOCH_5008`.
pub const BROOCH: i32 = 5008;
/// `ShieldofArrav.BOOK`: `new Item(757)`.
pub const BOOK: i32 = 757;
/// The diary level the dialogue asks about (`level = 1`).
pub const DIARY_LEVEL: i32 = 1;

/// The AchievementDiary statics Reldo calls (DiaryType.VARROCK, level 1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiaryCall {
    /// `canClaimLevelRewards`.
    CanClaim,
    /// `canReplaceReward`.
    CanReplace,
    /// `flagRewarded` (its answer is discarded).
    FlagRewarded,
    /// `grantReplacement` (its answer is discarded).
    GrantReplacement,
}

/// The calls ReldoDialogue makes outside the dialogue library and the
/// shared services.
pub trait Host: content::Services {
    /// `AchievementDiary.<call>(player, DiaryType.VARROCK, 1)`.
    fn reldo_varrock_diary(&mut self, player: &NodeHandle, call: DiaryCall) -> Result<bool>;
}

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.varrock.quest.shieldofarrav.ReldoDialogue",
    topic: "reldo-dialogue",
    live: true,
};
/// The scanned class whose `newInstance` registers [`PORT`]'s class
/// (ClassScanner.definePlugin): ShieldofArrav's `definePlugins(...)`.
pub const DEFINED_BY: &str = "content.region.misthalin.varrock.quest.shieldofarrav.ShieldofArrav";

/// `ReldoDialogue`, the registered prototype (ClassScanner: `ReldoDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(ReldoDialogue::default())
}

fn player_of<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(Error::Null)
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
/// DialoguePlugin's `options(options...)`.
fn options<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.options(host, &lines(l))?;
    Ok(())
}
fn quest<H: content::Host>(
    host: &mut H,
    this: &Plugin<H>,
    q: &str,
    call: QuestCall,
) -> Result<i32> {
    let p = player_of(this)?;
    quest_value(host, &p, q, call)
}
fn diary<H: content::Host>(host: &mut H, this: &Plugin<H>, call: DiaryCall) -> Result<bool> {
    let p = player_of(this)?;
    Host::reldo_varrock_diary(host, &p, call)
}

/// `ReldoDialogue`: `isDiary` is its field.
#[derive(Default)]
pub struct ReldoDialogue {
    is_diary: AtomicBool,
}

impl ReldoDialogue {
    /// The `isDiary` branch of `handle`.
    fn diary_handle<H: content::Host>(host: &mut H, this: &Plugin<H>, button: i32) -> Result<()> {
        match this.stage() {
            999 => this.end(host)?,
            -1 => {
                let l = [
                    "What is the Achievement Diary?",
                    "What are the rewards?",
                    "How do I claim the rewards?",
                    "See you later.",
                ];
                options(host, this, &l)?;
                this.increment();
            }
            0 => match button {
                1 => {
                    say(host, this, &["What is the Achievement Diary?"])?;
                    this.set_stage(410);
                }
                2 => {
                    say(host, this, &["What are the rewards?"])?;
                    this.set_stage(420);
                }
                3 => {
                    say(host, this, &["How do I claim the rewards?"])?;
                    this.set_stage(430);
                }
                4 => {
                    say(host, this, &["See you later."])?;
                    this.set_stage(999);
                }
                _ => {}
            },
            440 => {
                let l = [
                    "Really? How extraordinary! Well, that certainly is a ",
                    "worthy achievement indeed.",
                ];
                npc(host, this, &l)?;
                this.increment();
            }
            441 => {
                say(host, this, &["Thanks. Was there a reward?"])?;
                this.increment();
            }
            442 => {
                npc(
                    host,
                    this,
                    &["A reward? Well, yes, I suppose I can help you there."],
                )?;
                this.set_stage(444);
            }
            444 => {
                diary(host, this, DiaryCall::FlagRewarded)?;
                let l = lines(&[
                    "Reldo takes the Varrock armour and attaches some more plate metal",
                    "to it, filling it out to look like a proper suit of armour. He etches",
                    "some words into the armour, which glows slightly before fading.",
                ]);
                this.send_dialogue(host, Some(&l))?;
                this.increment();
            }
            445 => {
                let l = [
                    "I have enhanced your body armour with a spell so that,",
                    "when using the Edgeville furnace, you'll have the chance",
                    "of smelting an extra bar up to mithril. It will also give",
                    "you the chance of an extra ore when Mining up to",
                ];
                npc(host, this, &l)?;
                this.increment();
            }
            446 => {
                npc(host, this, &["mithril as well."])?;
                this.increment();
            }
            447 => {
                let l = [
                    "Smithing can take time, so I have placed a small speed",
                    "enhancement on the armour. When you smith with this armour on, there is a chance that you will be able to",
                    "smith faster each time and thus decrease the time it",
                ];
                npc(host, this, &l)?;
                this.increment();
            }
            448 => {
                npc(host, this, &["takes to produce forged items."])?;
                this.increment();
            }
            449 => {
                let l = [
                    "I can also change your Varrock Teleport spell so that it",
                    "takes you to the Grand Exchange, if you'd find that more convenient.",
                ];
                npc(host, this, &l)?;
                this.increment();
            }
            450 => {
                let l = [
                    "As an extra reward I have also given you a magical lamp to help with your skills.",
                ];
                npc(host, this, &l)?;
                this.increment();
            }
            451 => {
                say(host, this, &["Wow, thanks! What if I lose the armour?"])?;
                this.increment();
            }
            452 => {
                let l = [
                    "Oh, that's not a problem. You can come back to see me",
                    "and I'll get you another set.",
                ];
                npc(host, this, &l)?;
                this.set_stage(-1);
            }
            460 => {
                diary(host, this, DiaryCall::GrantReplacement)?;
                npc(host, this, &["You better be more careful this time."])?;
                this.set_stage(999);
            }
            410 => {
                let l = [
                    "It's a diary that helps you keep track of particular",
                    "achievements. Here in Varrock it can help you",
                    "discover some quite useful things. Eventually, with",
                    "enough exploration, the people of Varrock will reward",
                ];
                npc(host, this, &l)?;
                this.increment();
            }
            411 => {
                npc(host, this, &["you."])?;
                this.increment();
            }
            412 => {
                let l = [
                    "You can see what tasks you have listed by clicking on",
                    "the green button in the Quest List.",
                ];
                npc(host, this, &l)?;
                this.set_stage(999);
            }
            420 => {
                let l = [
                    "Well, there's three different levels of Varrock Armour,",
                    "which match up with the three levels of difficulty. Each",
                    "has the same rewards as the previous level, and an",
                    "additional one too... but I won't spoil your surprise.",
                ];
                npc(host, this, &l)?;
                this.increment();
            }
            421 => {
                let l = [
                    "Rest assured, the people of Varrock are happy to see",
                    "you visiting the land.",
                ];
                npc(host, this, &l)?;
                this.set_stage(999);
            }
            430 => {
                let l = [
                    "Just complete the tasks so they're all ticked off, then",
                    "you can claim your reward. Most of them are",
                    "straightforward; you might find some require quests to",
                    "be started, if not finished.",
                ];
                npc(host, this, &l)?;
                this.increment();
            }
            431 => {
                let l = [
                    "To claim the different Varrock Armour, speak to Vannaka",
                    "Rat Burgis, and myself.",
                ];
                npc(host, this, &l)?;
                this.set_stage(999);
            }
            _ => {}
        }
        Ok(())
    }

    /// `sendDiaryDialogue()`.
    fn send_diary_dialogue<H: content::Host>(&self, host: &mut H, this: &Plugin<H>) -> Result<()> {
        self.is_diary.store(true, Ordering::Relaxed);
        if diary(host, this, DiaryCall::CanClaim)? {
            let l = [
                "I've finished all the medium tasks in my Varrock",
                "Achievement Diary.",
            ];
            say(host, this, &l)?;
            this.set_stage(440);
            return Ok(());
        }
        if diary(host, this, DiaryCall::CanReplace)? {
            say(host, this, &["I've seemed to have lost my armour..."])?;
            this.set_stage(460);
            return Ok(());
        }
        let l = [
            "What is the Achievement Diary?",
            "What are the rewards?",
            "How do I claim the rewards?",
            "See you later.",
        ];
        options(host, this, &l)?;
        this.set_stage(0);
        Ok(())
    }

    /// The Lost Tribe's brooch (stages 2000 and on).
    fn brooch<H: content::Host>(host: &mut H, this: &Plugin<H>) -> Result<()> {
        match this.stage() {
            2000 => {
                npc(
                    host,
                    this,
                    &[
                        "I've never seen that symbol before. Where did you find",
                        "it?",
                    ],
                )?;
                this.increment();
            }
            2001 => {
                say(host, this, &["In a cave beneath Lumbridge."])?;
                this.increment();
            }
            2002 => {
                npc(
                    host,
                    this,
                    &["Very odd. Have you any idea how it got there?"],
                )?;
                this.increment();
            }
            2003 => {
                say(host, this, &["A goblin might have dropped it."])?;
                this.increment();
            }
            2004 => {
                let l = [
                    "I've never heard of a goblin carrying a brooch like this.",
                    "But just a minute...",
                ];
                npc(host, this, &l)?;
                this.increment();
            }
            2005 => {
                let l = [
                    "The other day I filed a book about ancient goblin tribes.",
                    "It's somewhere on the west end of the library, I think.",
                    "Maybe that will be of some use.",
                ];
                npc(host, this, &l)?;
                quest(host, this, THE_LOST_TRIBE, QuestCall::SetStage(42))?;
                this.increment();
            }
            2006 => this.end(host)?,
            _ => {}
        }
        Ok(())
    }

    /// `handleQuest(buttonId)`.
    fn handle_quest<H: content::Host>(host: &mut H, this: &Plugin<H>) -> Result<()> {
        match this.stage() {
            10 => {
                npc(
                    host,
                    this,
                    &["Hmmm. I don't... believe there are any here..."],
                )?;
                this.set_stage(11);
            }
            11 => {
                npc(host, this, &["Let me think actually..."])?;
                this.set_stage(12);
            }
            12 => {
                let l = [
                    "Ah yes. I know. If you look in a book called 'The Shield",
                    "of Arrav', you'll find a quest in there.",
                ];
                npc(host, this, &l)?;
                this.set_stage(13);
            }
            13 => {
                quest(host, this, SHIELD_OF_ARRAV, QuestCall::Start)?;
                let l = [
                    "I'm not not sure where the book is mind you... but I'm",
                    "sure it's around here somewhere.",
                ];
                npc(host, this, &l)?;
                this.set_stage(14);
            }
            14 => {
                say(host, this, &["Thank you."])?;
                this.set_stage(15);
            }
            15 => this.end(host)?,
            _ => {}
        }
        Ok(())
    }

    /// The trade and librarian topics `regular`, `handleKnightSword` and the
    /// stage 0 menu share (stages 20 to 24 and 30 to 33): true when the stage
    /// is one of them.
    fn small_talk<H: content::Host>(host: &mut H, this: &Plugin<H>) -> Result<bool> {
        match this.stage() {
            30 => {
                npc(host, this, &["I am the palace librarian."])?;
                this.set_stage(31);
            }
            31 => {
                say(host, this, &["Ah. That's why you're in the library then."])?;
                this.set_stage(32);
            }
            32 => {
                npc(host, this, &["Yes."])?;
                this.set_stage(33);
            }
            33 | 24 => this.end(host)?,
            20 => {
                npc(host, this, &["Only knowledge."])?;
                this.set_stage(21);
            }
            21 => {
                say(host, this, &["How much do you want for that then?"])?;
                this.set_stage(22);
            }
            22 => {
                let l = [
                    "No, sorry, that was just my little joke. I'm not the",
                    "trading type.",
                ];
                npc(host, this, &l)?;
                this.set_stage(23);
            }
            23 => {
                say(host, this, &["Ah well."])?;
                this.set_stage(24);
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// `regular(buttonId)`.
    fn regular<H: content::Host>(host: &mut H, this: &Plugin<H>, button: i32) -> Result<()> {
        if this.stage() == 1 {
            match button {
                1 => {
                    say(host, this, &["Do you have anything to trade?"])?;
                    this.set_stage(20);
                }
                2 => {
                    say(host, this, &["What do you do?"])?;
                    this.set_stage(30);
                }
                _ => {}
            }
            return Ok(());
        }
        Self::small_talk(host, this)?;
        Ok(())
    }

    /// `handleKnightSword(buttonId)`.
    fn knight_sword<H: content::Host>(host: &mut H, this: &Plugin<H>, button: i32) -> Result<()> {
        match this.stage() {
            0 => {
                let l = [
                    "Do you have anything to trade?",
                    "What do you do?",
                    "What do you know about Imcando dwarves?",
                ];
                options(host, this, &l)?;
                this.set_stage(1);
            }
            1 => match button {
                1 => {
                    say(host, this, &["Do you have anything to trade?"])?;
                    this.set_stage(20);
                }
                2 => {
                    say(host, this, &["What do you do?"])?;
                    this.set_stage(30);
                }
                3 => {
                    say(host, this, &["What do you know about Imcando dwarves?"])?;
                    this.set_stage(40);
                }
                _ => {}
            },
            40 => {
                npc(host, this, &["The Imcando dwarves, you say?"])?;
                this.set_stage(41);
            }
            41 => {
                let l = [
                    "Ah yes... for many hundreds of years they were the",
                    "world's most skilled smiths. They used secret smithing",
                    "knowledge passed down from generation to generation.",
                ];
                npc(host, this, &l)?;
                this.set_stage(42);
            }
            42 => {
                let l = [
                    "Unfortunately, about a century ago, the once thriving",
                    "race was wiped out during the barbarian invasions of",
                    "that time.",
                ];
                npc(host, this, &l)?;
                this.set_stage(43);
            }
            43 => {
                say(host, this, &["So are there any Imcando left at all?"])?;
                this.set_stage(44);
            }
            44 => {
                let l = [
                    "I believe a few of them survived, but with the bulk of",
                    "their population destroyed their numbers have dwindled",
                    "even further.",
                ];
                npc(host, this, &l)?;
                this.set_stage(45);
            }
            45 => {
                let l = [
                    "I believe I remember a couple living in Asgarnia near",
                    "the cliffs on the Asgarnian southern peninusla, but they",
                    "DO tend to keep to themselves.",
                ];
                npc(host, this, &l)?;
                this.set_stage(46);
            }
            46 => {
                let l = [
                    "They tend not to tell people that they're the",
                    "descendants of the Imcando, which is why people think",
                    "that the tribe has died out totally, but you may well",
                    "have more luck talking to them if you bring them some",
                ];
                npc(host, this, &l)?;
                this.set_stage(47);
            }
            47 => {
                npc(
                    host,
                    this,
                    &["redberry pie. They REALLY like redberry pie."],
                )?;
                this.set_stage(48);
            }
            48 => {
                quest(host, this, THE_KNIGHTS_SWORD, QuestCall::SetStage(20))?;
                this.end(host)?;
            }
            _ => {
                Self::small_talk(host, this)?;
            }
        }
        Ok(())
    }

    /// Shield of Arrav's stage 20: Baraeck.
    fn arrav_20<H: content::Host>(host: &mut H, this: &Plugin<H>) -> Result<()> {
        match this.stage() {
            0 => {
                let l = [
                    "Ok. I've read the book. Do you know where I can find",
                    "the Phoenix Gang?",
                ];
                say(host, this, &l)?;
                this.set_stage(1);
            }
            1 => {
                npc(
                    host,
                    this,
                    &["No, I don't. I think I know someone who might", "however."],
                )?;
                this.set_stage(2);
            }
            2 => {
                let l = [
                    "If I were you I would talk to Baraeck, the fur trader in",
                    "the market place. I've heard he has connections with the",
                    "Phoenix Gang.",
                ];
                npc(host, this, &l)?;
                this.set_stage(3);
            }
            3 => {
                say(host, this, &["Thanks, I'll try that!"])?;
                this.set_stage(4);
            }
            4 => {
                quest(host, this, SHIELD_OF_ARRAV, QuestCall::SetStage(30))?;
                this.end(host)?;
            }
            _ => {}
        }
        Ok(())
    }

    /// Shield of Arrav's stage 10: the book.
    fn arrav_10<H: content::Host>(host: &mut H, this: &Plugin<H>) -> Result<()> {
        match this.stage() {
            0 => {
                say(host, this, &["About that book... where is it again?"])?;
                this.set_stage(1);
            }
            1 => {
                let l = [
                    "I'm not sure where it is exactly... but I'm sure it's",
                    "around here somewhere.",
                ];
                npc(host, this, &l)?;
                this.set_stage(2);
            }
            2 | 14 => this.end(host)?,
            3 => {
                let interpreter = this.interpreter().ok_or(Error::Null)?;
                interpreter.send_dialogue(
                    host,
                    Some(&lines(&["You take the book from the bookcase."])),
                )?;
                this.set_stage(4);
            }
            4 => {
                let p = player_of(this)?;
                let book = content::lumbridge::tutors::Host::constant_item(host, BOOK, 1)?;
                if !content::Services::container_add(host, &p, Container::Inventory, &book)? {
                    content::taverley::pikkupstix_dialogue::Host::ground_create_player(
                        host, &p, &book,
                    )?;
                }
                this.end(host)?;
            }
            _ => {}
        }
        Ok(())
    }

    /// Shield of Arrav's stage 0: the quest asked for.
    fn arrav_0<H: content::Host>(host: &mut H, this: &Plugin<H>, button: i32) -> Result<()> {
        match this.stage() {
            0 => {
                let l = [
                    "I'm in search  of a quest.",
                    "Do you have anything to trade?",
                    "What do you do?",
                ];
                options(host, this, &l)?;
                this.set_stage(1);
            }
            1 => match button {
                1 => {
                    say(host, this, &["I'm in search of a quest."])?;
                    this.set_stage(10);
                }
                2 => {
                    say(host, this, &["Do you have anything to trade?"])?;
                    this.set_stage(20);
                }
                3 => {
                    say(host, this, &["What do you do?"])?;
                    this.set_stage(30);
                }
                _ => {}
            },
            _ => {
                if !Self::small_talk(host, this)? {
                    Self::handle_quest(host, this)?;
                }
            }
        }
        Ok(())
    }
}

impl<H: content::Host> PluginBody<H> for ReldoDialogue {
    fn class_name(&self) -> &str {
        "ReldoDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(IDS.to_vec())
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, ReldoDialogue::default()).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        j::npc_arg(this, args)?;
        // The two quest fields (`getQuest`: null for an unregistered quest,
        // read later).
        let p = player_of(this)?;
        for q in [THE_KNIGHTS_SWORD, SHIELD_OF_ARRAV] {
            content::lumbridge::rune_mysteries::Host::rune_quest(host, &p, q, QuestCall::Get)?;
        }
        if args.len() == 2 {
            // `((String) args[1]).equals("book")`.
            let book = match &args[1] {
                Arg::Text(t) => *t == text("book"),
                Arg::Null => return Err(Error::Null),
                _ => return Err(Error::Cast),
            };
            if book {
                say(
                    host,
                    this,
                    &[
                        "Aha! 'The Shield of Arrav'! Exactly what I was looking",
                        "for.",
                    ],
                )?;
                this.set_stage(3);
                return Ok(true);
            }
        }
        let at_40 = quest_value(host, &p, THE_LOST_TRIBE, QuestCall::Stage)? == 40;
        if at_40
            && content::Services::container_contains(host, &p, Container::Inventory, BROOCH, 1)?
        {
            let l = [
                "Hello stranger.",
                "I have a question about my Achievement Diary.",
                "Ask about the brooch.",
            ];
            options(host, this, &l)?;
        } else {
            options(
                host,
                this,
                &[
                    "Hello stranger.",
                    "I have a question about my Achievement Diary.",
                ],
            )?;
        }
        this.set_stage(-1);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        if self.is_diary.load(Ordering::Relaxed) {
            Self::diary_handle(host, this, button)?;
            return Ok(true);
        }
        let stage = this.stage();
        if stage == -1 {
            match button {
                1 => {
                    npc(host, this, &["Hello stranger."])?;
                    this.set_stage(0);
                }
                2 => {
                    say(
                        host,
                        this,
                        &["I have a question about my Achievement Diary."],
                    )?;
                    this.set_stage(900);
                }
                3 => {
                    say(host, this, &["What can you tell me about this brooch?"])?;
                    this.set_stage(2000);
                }
                _ => {}
            }
            return Ok(true);
        }
        if stage == 900 {
            self.send_diary_dialogue(host, this)?;
            return Ok(true);
        }
        if stage >= 2000 {
            Self::brooch(host, this)?;
            return Ok(true);
        }
        if quest(host, this, THE_KNIGHTS_SWORD, QuestCall::Stage)? == 10 {
            Self::knight_sword(host, this, button)?;
            Self::handle_quest(host, this)?;
            return Ok(true);
        }
        match quest(host, this, SHIELD_OF_ARRAV, QuestCall::Stage)? {
            20 => Self::arrav_20(host, this)?,
            10 => Self::arrav_10(host, this)?,
            0 => Self::arrav_0(host, this, button)?,
            _ => {
                if this.stage() == 0 {
                    options(
                        host,
                        this,
                        &["Do you have anything to trade?", "What do you do?"],
                    )?;
                    this.set_stage(1);
                } else {
                    Self::regular(host, this, button)?;
                }
            }
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
