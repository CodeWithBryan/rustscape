//! Creature of Fenkenstrain's dialogue files (content/region/morytania/quest/creatureoffenkenstrain):
//! BookcaseDialogueFile.kt's `BookcaseWestDialogueFile` (the marble amulet behind "The Joy of Gravedigging") and
//! `BookcaseEastDialogueFile` (the obsidian amulet at stage 2; "Chimney Sweeping on a Budget" opens
//! `ChimneySweepingOnABudgetBook`), `RoavarDialogueFile` (the pickled brain, 50 coins) and GardenerGhostDialogue.kt's
//! `GardenerGhostDialogueFile` (the headless gardener with the Amulet of Ghostspeak worn: Fenkenstrain's story, the
//! shed key and the mould at stage 4, his head, his name). The listeners that open them are a live-only binding
//! (world/live/creature_of_fenkenstrain.rs).
//!
//! Checked against fixtures/fenkenstrain-files (oracle/fenkenstrain-files); docs/creature-of-fenkenstrain.md has the
//! scope. The services outside the dialogue library are this module's [`Host`].
use super::creature_of_fenkenstrain::CREATURE_OF_FENKENSTRAIN;
use super::fenkenstrain_dialogue::on_stages;
use crate::world::{
    content::{
        self,
        burthorpe::files as f,
        desert::dt::Chain,
        lumbridge::rune_mysteries::{QuestCall, quest_value},
    },
    dialogue::{
        self as d, END_DIALOGUE, Error, FacialExpression as F, File, FileBody, NodeHandle, Result,
        Target, Topic, TopicData,
    },
    dialogue_dsl::builder,
};

/// The package of the files.
pub const PACKAGE: &str = "content.region.morytania.quest.creatureoffenkenstrain.";
/// `Items.MARBLE_AMULET_4187`, `OBSIDIAN_AMULET_4188`, `PICKLED_BRAIN_4199`, `COINS_995`, `GHOSTSPEAK_AMULET_552`,
/// `SHED_KEY_4186`.
pub const MARBLE_AMULET: i32 = 4187;
pub const OBSIDIAN_AMULET: i32 = 4188;
pub const PICKLED_BRAIN: i32 = 4199;
pub const COINS: i32 = 995;
pub const GHOSTSPEAK: i32 = 552;
pub const SHED_KEY: i32 = 4186;
/// `BookInterface.FANCY_BOOK_3_49`.
pub const FANCY_BOOK_3_49: i32 = 49;
/// ChimneySweepingOnABudgetBook's `TITLE`.
pub const CHIMNEY_BOOK_TITLE: &str = "Chimney Sweeping on a Budget";

/// The services these files call beyond the dialogue library, the quest calls and the shared ContentAPI services.
pub trait Host: crate::world::content::Services {
    /// `BookInterface.pageSetup(player, FANCY_BOOK_3_49, TITLE, CONTENTS)` of ChimneySweepingOnABudgetBook (one page
    /// set, pagination on).
    fn cof_chimney_book(&mut self, player: &NodeHandle) -> Result<()>;
    /// `player.equipment.containsAtLeastOneItem(id)`.
    fn cof_equipment_contains(&mut self, player: &NodeHandle, id: i32) -> Result<bool>;
    /// `(df.npc!! as GardenerGhostNPC).startFollowing(player)`: a cast error for an NPC that is not the ghost.
    fn cof_start_following(&mut self, npc: &Self::Npc, player: &NodeHandle) -> Result<()>;
}

/// The two bookcases' and Roavar's files (the gardener's is a builder file, [`gardener_file`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CofFile {
    BookcaseWest,
    BookcaseEast,
    /// `RoavarDialogueFile(dialogueNum)`.
    Roavar(i32),
}

impl CofFile {
    /// The simple class name.
    pub fn class(self) -> &'static str {
        match self {
            CofFile::BookcaseWest => "BookcaseWestDialogueFile",
            CofFile::BookcaseEast => "BookcaseEastDialogueFile",
            CofFile::Roavar(_) => "RoavarDialogueFile",
        }
    }
}

/// The file of this simple or full class name built from its constructor arguments (Roavar's `Int`, as its decimal
/// text; none is its default 0); `None` for another class or arguments it does not take.
pub fn file<H: content::Host>(class: &str, args: &[Option<String>]) -> Option<File<H>> {
    let name = class.strip_prefix(PACKAGE).unwrap_or(class);
    match (name, args) {
        ("BookcaseWestDialogueFile", []) => Some(File::new(CofFile::BookcaseWest)),
        ("BookcaseEastDialogueFile", []) => Some(File::new(CofFile::BookcaseEast)),
        ("RoavarDialogueFile", []) => Some(File::new(CofFile::Roavar(0))),
        ("RoavarDialogueFile", [Some(n)]) => Some(File::new(CofFile::Roavar(n.parse().ok()?))),
        ("GardenerGhostDialogueFile", []) => gardener_file().ok(),
        _ => None,
    }
}

impl<H: content::Host> FileBody<H> for CofFile {
    fn class_name(&self) -> &str {
        self.class()
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn handle(&self, host: &mut H, this: &File<H>, _: i32, button: i32) -> Result<()> {
        match *self {
            CofFile::BookcaseWest => west(host, this, button),
            CofFile::BookcaseEast => east(host, this, button),
            CofFile::Roavar(n) => roavar(host, this, n, button),
        }
    }
}

/// ContentAPI `sendDialogueOptions(player, title, vararg options)`: `dialogueInterpreter.sendOptions(title, options)`.
fn send_options<H: content::Host>(
    host: &mut H,
    this: &File<H>,
    title: &str,
    l: &[&str],
) -> Result<()> {
    let p = f::player_of(this)?;
    let interpreter = d::Host::interpreter(host, &p)?.ok_or(Error::Null)?;
    interpreter.send_options(host, Some(d::text(title)), &content::java_plugin::lines(l))?;
    Ok(())
}
/// ContentAPI `setComponentVisibility(player, iface, child, hide)`.
fn visibility<H: content::Host>(
    host: &mut H,
    p: &NodeHandle,
    child: i32,
    hide: bool,
) -> Result<()> {
    let dispatch = d::Host::dispatch(host, p)?;
    d::Host::send_interface_config(host, dispatch, 232, child, hide)?;
    Ok(())
}

fn west<H: content::Host>(host: &mut H, this: &File<H>, button: i32) -> Result<()> {
    let p = f::player_of(this)?;
    let end = |host: &mut H, m: &str| -> Result<()> {
        f::send_dialogue(host, &p, m)?;
        f::goto(host, this, END_DIALOGUE)
    };
    match this.stage(host)? {
        0 => {
            send_options(
                host,
                this,
                "Which book would you like to read?",
                &[
                    "1001 Ways To Eat Fried Gizzards",
                    "Practical Gardening For The Headless",
                    "Human Taxidermy for Nincompoops",
                    "The Joy of Gravedigging",
                ],
            )?;
            visibility(host, &p, 9, false)?;
            visibility(host, &p, 8, true)?;
            f::next(host, this)?;
        }
        1 => match button {
            1 => end(host, "This book leaves you contemplating vegetarianism.")?,
            2 => end(
                host,
                "This book has some very enlightening points to make, but you are at a loss to know how anyone without a head could possibly read it.",
            )?,
            3 => end(
                host,
                "This book seems to have been read hundreds of times, and has scribbles and formulae on every page. One such scribble says None good enough - have to lock them in the caverns...",
            )?,
            4 => {
                f::send_dialogue(
                    host,
                    &p,
                    "As you pull the book a hidden latch springs into place, and the bookcase swings open, revealing a secret compartment.",
                )?;
                f::next(host, this)?;
            }
            _ => {}
        },
        2 => {
            f::send_item_dialogue(
                host,
                &p,
                MARBLE_AMULET,
                "You find a marble amulet in the secret compartment.",
            )?;
            f::give(host, &p, MARBLE_AMULET, 1)?;
            f::goto(host, this, END_DIALOGUE)?;
        }
        _ => {}
    }
    Ok(())
}

fn east<H: content::Host>(host: &mut H, this: &File<H>, button: i32) -> Result<()> {
    let p = f::player_of(this)?;
    // `val opposingGender = if (player!!.isMale) "female" else "male"`, read at every handle.
    let opposing = if d::Host::is_male(host, &p)? {
        "female"
    } else {
        "male"
    };
    match this.stage(host)? {
        0 => {
            send_options(
                host,
                this,
                "Which book would you like to read?",
                &[
                    "Men are from Morytania, Women are from Lumbridge",
                    "Chimney Sweeping on a Budget",
                    "Handy Maggot Avoidance Techniques",
                    "My Family and Other Zombies",
                ],
            )?;
            f::next(host, this)?;
        }
        1 => match button {
            1 => {
                f::send_dialogue(
                    host,
                    &p,
                    &format!(
                        "You discover some fascinating insights into the mind of the {opposing} kind."
                    ),
                )?;
                f::goto(host, this, END_DIALOGUE)?;
            }
            2 => {
                // ChimneySweepingOnABudgetBook.display(player, 0, 0).also { end() }.
                Host::cof_chimney_book(host, &p)?;
                this.end(host)?;
            }
            3 => {
                f::send_dialogue(
                    host,
                    &p,
                    "As you pull the book a hidden latch springs into place, and the bookcase swings open, revealing a secret compartment.",
                )?;
                f::next(host, this)?;
            }
            4 => {
                f::send_dialogue(host, &p, "The book is appallingly dull.")?;
                f::goto(host, this, END_DIALOGUE)?;
            }
            _ => {}
        },
        2 => {
            let stage = quest_value(host, &p, CREATURE_OF_FENKENSTRAIN, QuestCall::ApiStage)?;
            if stage == 2 {
                f::send_item_dialogue(
                    host,
                    &p,
                    OBSIDIAN_AMULET,
                    "You find an obsidian amulet in the secret compartment.",
                )?;
                f::give(host, &p, OBSIDIAN_AMULET, 1)?;
                f::goto(host, this, END_DIALOGUE)?;
            } else {
                f::send_dialogue(host, &p, "The secret compartment is empty.")?;
            }
        }
        _ => {}
    }
    Ok(())
}

/// `Topic(HALF_GUILTY, text, stage, true)`.
fn skip_topic<H: d::Host>(message: &str, stage: i32) -> Topic<H> {
    Topic::new(TopicData {
        expr: F::HalfGuilty,
        text: d::text(message),
        to_stage: Target::Stage(stage),
        skip_player: true,
        show_condition: None,
    })
}

fn roavar<H: content::Host>(host: &mut H, this: &File<H>, n: i32, _: i32) -> Result<()> {
    let npcl = |host: &mut H, m: &str| -> Result<()> {
        this.npcl_plain(host, Some(&d::text(m)))?;
        Ok(())
    };
    let playerl = |host: &mut H, m: &str| -> Result<()> {
        this.playerl_plain(host, Some(&d::text(m)))?;
        Ok(())
    };
    match this.stage(host)? {
        0 => match n {
            1 => {
                npcl(
                    host,
                    "If you've got the money, I've got a real treat for you.",
                )?;
                f::goto(host, this, 1)?;
            }
            2 => {
                npcl(
                    host,
                    "You're interested in our speciality, I see. Would you like to buy some?",
                )?;
                f::goto(host, this, 2)?;
            }
            3 => {
                npcl(
                    host,
                    "You can leave that alone, my friend. I've already sold you one of your own - eat that. I can't afford to give away freebies in this business!",
                )?;
                f::goto(host, this, END_DIALOGUE)?;
            }
            _ => {
                npcl(host, "Hey! Don't touch that.")?;
                f::goto(host, this, END_DIALOGUE)?;
            }
        },
        1 => {
            playerl(host, "What have you got?")?;
            f::goto(host, this, 3)?;
        }
        2 => {
            playerl(host, "What exactly is in the jar?")?;
            f::goto(host, this, 3)?;
        }
        3 => {
            npcl(host, "Pickled brain, my friend. Only 50 gold to you.")?;
            f::next(host, this)?;
        }
        4 => {
            playerl(host, "Err... pickled brain from what animal?")?;
            f::next(host, this)?;
        }
        5 => {
            npcl(
                host,
                "Animal? Don't be disgusting, man! No, this a human brain - only the best for my customers.",
            )?;
            f::next(host, this)?;
        }
        6 => {
            let topics = [
                skip_topic("I'll buy one.", 10),
                skip_topic("I'm not hungry.", 20),
            ];
            this.show_topics(host, &topics, None)?;
        }
        10 => {
            playerl(host, "I'll buy one, please.")?;
            f::next(host, this)?;
        }
        11 => {
            let p = f::player_of(this)?;
            if content::Services::api_amount_in_inventory(host, &p, COINS)? >= 50 {
                if f::take(host, &p, COINS, Some(50))? {
                    f::give(host, &p, PICKLED_BRAIN, 1)?;
                    npcl(
                        host,
                        "A very wise choice. Don't eat it all at once, savour every morsel - that's my advice to you.",
                    )?;
                }
            } else {
                f::send_dialogue(host, &p, "You do not have enough coins.")?;
            }
            f::goto(host, this, END_DIALOGUE)?;
        }
        20 => {
            playerl(host, "I'm afraid I'm not really hungry at the moment.")?;
            f::goto(host, this, END_DIALOGUE)?;
        }
        _ => {}
    }
    Ok(())
}

/// Every stage `b.onQuestStages(Quests.CREATURE_OF_FENKENSTRAIN, *(0..8).toIntArray(), 100)` names.
const GARDENER_STAGES: [i32; 10] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 100];
const GHOSTSPEAK_LINES: [&str; 3] = [
    "You feel power emanate from the Amulet of Ghostspeak",
    "and the air around you vibrates with the ghostly voice",
    "of the headless gardener.",
];

fn ghostspeak<H: content::Host>(b: builder::Builder<H>) -> Result<builder::Builder<H>> {
    let lines: Vec<d::Text> = GHOSTSPEAK_LINES.iter().map(|l| d::text(l)).collect();
    b.item(GHOSTSPEAK, &lines)
}

fn stage_is<H: content::Host>(host: &mut H, p: &NodeHandle, f: fn(i32) -> bool) -> Result<bool> {
    Ok(f(quest_value(
        host,
        p,
        CREATURE_OF_FENKENSTRAIN,
        QuestCall::ApiStage,
    )?))
}

/// `GardenerGhostDialogueFile()`: `create(DialogueBuilder(this))`.
pub fn gardener_file<H: content::Host>() -> Result<File<H>> {
    builder::file("GardenerGhostDialogueFile", |b| {
        b.on_predicate(|host, player| Ok(!Host::cof_equipment_contains(host, player, GHOSTSPEAK)?))
            .nl("Wooo wooo wooooo.")?
            .end()?;
        let menu = on_stages(b, &GARDENER_STAGES).options()?;
        let fenky = menu
            .option("Tell me about Fenkenstrain.")?
            .pl("Can you tell me anything about Fenkenstrain?")?;
        ghostspeak(fenky)?
            .nl("Oi could tell you a few things about old Fenky, yeah.")?
            .pl("Go on.")?
            .nl("Once, this castle were full o' good folk - my friends. Fenky was just the castle doctor, you know, to the lord and the castle folk. I don't know what happened to them all, but one by one they all disappeared.")?
            .nl("When they were gone a while, I went an dug graves for 'em in the forest. After a while there weren't no one left, but the lord, Fenkenstrain and meself.")?
            .nl("Old Fenky sent me into the forest to dig 'im a pit - never said what for - then would you believe it, someone chops me 'ead off.")?
            .pl("Did you see who did it...before...?")?
            .nl("Before oi kicked the bucket, you mean?")?
            .pl("Umm...")?
            .nl("Don't worry yerself. I'm not worried about bein' dead. Worse things could happen, I suppose.")?
            .nl("One thing I do know is, there ain't no lord of the castle anymore, 'cept for old Fenky. Makes ya think a bit, don't it?")?
            .end()?;
        let key = menu.option_if(
            "Do you know where the key to the shed is?",
            |host, player| stage_is(host, player, |s| s == 4),
        )?;
        ghostspeak(key)?
            .nl("Got it right 'ere in my pocket. Here you go.")?
            .iteml(SHED_KEY, "The headless gardener hands you a rusty key.")?
            .end_with(|host, _, player| f::give(host, player, SHED_KEY, 1))?;
        let mould = menu.option_if(
            "Do you know where I can find a lightning conductor mould is?",
            |host, player| stage_is(host, player, |s| s == 4),
        )?;
        ghostspeak(mould)?
            .nl("A conductor mould, you say? Let me see...")?
            .nl("There used to be a bloke 'ere, sort of an 'andyman 'e was. Did everything 'round the place - fixed what was broke, swept the chimneys and the like. He would 'ave had a mould, I imagine.")?
            .pl("Where is he now?")?
            .nl("E's dead, just like everyone else round 'ere... 'cept for me.")?
            .end()?;
        let head = menu
            .option("What happened to your head?")?
            .pl("What happened to your head?")?;
        ghostspeak(head)?
            .nl("Oi was in the old 'aunted Forest to the south, diggin' a pit for moi old master, old Fenkenstrain, when would you believe it, someone chops me head off. Awful bad luck weren't it?")?
            .pl("Oh yes, dreadful bad luck.")?
            .nl("So oi thinks to meself, I don't needs any 'ead to be getting on with me gardenin', long as I got me hands and me spade.")?
            .pl("Would you show me where the place was?")?
            .nl("Well, oi s'pose oi've got ten minutes to spare.")?
            .end_with(|host, df, player| {
                let npc = df.npc().ok_or(Error::Null)?;
                Host::cof_start_following(host, &npc, player)
            })?;
        let name = menu
            .option_if("What's your name?", |host, player| {
                stage_is(host, player, |s| s < 4)
            })?
            .pl("What's your name?")?;
        ghostspeak(name)?
            .nl("Me name? It's been a moivellous long while, mate, since I had any use for such a thing as a name.")?
            .pl("Don't worry, I was just trying to make conversation.")?
            .nl("No, no, I can't be havin' that. I'll remember in a minute...")?
            .pl("Please, don't worry.")?
            .nl("Lestwit, that's it! Ed Lestwit.")?
            .end()
    })
}
