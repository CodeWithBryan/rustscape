//! JossikDialogue and JossikDialogueFile (`content/region/fremennik/lighthouse/dialogue/JossikDialogue.kt`): Jossik
//! (1334) in the lighthouse after Horror from the Deep. Talk-to opens a DialogueLabeller conversation: with the
//! rusty casket held (or owed: `/save:needs-casket`) the casket's reading, which grants god books access and swaps
//! the casket (or the debt) for the damaged book of the god chosen (`chooseBook`, the save's `godBook`); otherwise
//! his shop and the prayerbooks: the completed and damaged god books the player lost given back, else the
//! uncompleted ones sold for 5000 coins.
//!
//! `GodBook` (`content/data/GodBook.java`) is here as the members the file reads: each book's ids and ordinal
//! ([`GOD_BOOKS`]); its page insertion (GodBookPlugin) is not ported (docs/horror-from-the-deep.md).
//!
//! Checked against fixtures/jossik-dialogue (oracle/jossik-dialogue, over the quest kit's overlay with
//! HorrorFromTheDeep registered and the Horror from the Deep kit's GlobalData members); docs/jossik-dialogue.md has
//! the scope.
use super::horror_from_the_deep::{GOD_BOOKS_ACCESS, HFTD_NEEDS_CASKET, RUSTY_CASKET};
use crate::world::{
    content::{
        self, ApiContainer, Attr, ItemArg, everyday,
        listener::{self as l, Listener, ListenerHost, Node, On},
    },
    dialogue::{self as d, FacialExpression as F, NodeHandle, Result},
    dialogue_dsl::{
        self, ChatAnim, Dialogue, Text,
        labeller::{self, Conversation, DialogueOption, Dsl},
        texts,
    },
};
use std::sync::Arc;

/// The scanned class name.
pub const CLASS: &str = "content.region.fremennik.lighthouse.dialogue.JossikDialogue";

pub const LISTENER: l::Port = l::Port {
    class: CLASS,
    topic: "jossik-dialogue",
    live: true,
};

/// `NPCs.JOSSIK_1334`.
pub const JOSSIK: i32 = 1334;
/// `Items.COINS_995`.
pub const COINS: i32 = 995;

/// A `GodBook` constant: its name (`name()`), the completed and damaged books' ids.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GodBook {
    pub name: &'static str,
    pub book: i32,
    pub damaged: i32,
}

/// `GodBook.values()` in ordinal order: HOLY_BOOK, BOOK_OF_BALANCE, UNHOLY_BOOK.
pub const GOD_BOOKS: [GodBook; 3] = [
    GodBook {
        name: "HOLY_BOOK",
        book: 3840,
        damaged: 3839,
    },
    GodBook {
        name: "BOOK_OF_BALANCE",
        book: 3844,
        damaged: 3843,
    },
    GodBook {
        name: "UNHOLY_BOOK",
        book: 3842,
        damaged: 3841,
    },
];

/// `GodBook.forItem(Item(id), true)`: the ordinal of the book whose damaged book is the id.
pub fn for_damaged(id: i32) -> Option<usize> {
    GOD_BOOKS.iter().position(|b| b.damaged == id)
}

/// The calls only this class makes.
pub trait Host: content::Services {
    /// `player.savedData.globalData.godBook` (the damaged book being filled, -1 for none).
    fn jossik_god_book(&mut self, player: &NodeHandle) -> Result<i32>;
    /// `player.savedData.globalData.godBook = value`.
    fn jossik_set_god_book(&mut self, player: &NodeHandle, value: i32) -> Result<()>;
    /// `player.savedData.globalData.hasCompletedGodBook(book)`.
    fn jossik_completed_god_book(&mut self, player: &NodeHandle, ordinal: usize) -> Result<bool>;
    /// `book.book.name`: the completed book's item name (`GodBook`'s own Item constant).
    fn jossik_book_name(&mut self, ordinal: usize) -> Result<Text>;
}

pub fn listener<H: ListenerHost>() -> Listener<H> {
    Listener {
        define_listeners: define_listeners::<H>,
        define_destination_overrides: l::no_overrides::<H>,
    }
}

/// `defineListeners()`.
fn define_listeners<H: ListenerHost>(host: &mut H) -> Result<()> {
    l::on_ids(
        host,
        CLASS,
        &[JOSSIK],
        l::NPC,
        &["talk-to"],
        On::new("defineListeners$1", talk::<H>),
    )?;
    Ok(())
}

/// `DialogueLabeller.open(player, JossikDialogueFile(), node.asNpc())`, then true.
fn talk<H: ListenerHost>(host: &mut H, player: &NodeHandle, node: &Node<H>) -> Result<bool> {
    let file = labeller::file(JossikDialogueFile);
    let npc = node.as_npc()?.clone();
    labeller::open(host, player, &Dialogue::File(file), &npc)?;
    Ok(true)
}

/// `DialogueOption(goto, option, skipPlayer = true)`.
fn skip<H: dialogue_dsl::Host>(goto: &str, option: &str) -> Arc<DialogueOption<H>> {
    Arc::new(DialogueOption::new(goto, option).skip_player(true))
}

/// `hasAnItem(player, id).exists()`.
fn owns<H: content::Services>(host: &mut H, p: &NodeHandle, id: i32) -> Result<bool> {
    Ok(host.api_has_an_item(p, &[id], false, false)?.is_some())
}

/// `chooseBook(player, book)`: the casket (or the debt) swapped for the book.
fn choose_book<H: content::Host>(host: &mut H, p: &NodeHandle, book: i32) -> Result<()> {
    if host.api_remove_item(p, ItemArg::Id(RUSTY_CASKET), ApiContainer::Inventory)?
        || everyday::get_attribute_bool(host, p, HFTD_NEEDS_CASKET, false)?
    {
        // `GodBook.forItem(Item(book), true)`: the `Item` is made first.
        crate::world::dialogue_dsl::Host::new_item_amount(host, book, 1)?;
        if let Some(ordinal) = for_damaged(book) {
            host.jossik_set_god_book(p, ordinal as i32)?;
        }
        host.api_add_item_or_drop(p, book, 1)?;
        host.api_remove_attribute(p, HFTD_NEEDS_CASKET)?;
    }
    Ok(())
}

/// `JossikDialogueFile`.
pub struct JossikDialogueFile;

impl<H: content::Host> Conversation<H> for JossikDialogueFile {
    fn class_name(&self) -> &str {
        "JossikDialogueFile"
    }
    fn add_conversation(&self, host: &mut H, c: &Dsl<'_, H>) -> Result<()> {
        let npc = |host: &mut H, x: ChatAnim, l: &[&str]| c.npc_lines(host, x, &texts(l), false);
        let player =
            |host: &mut H, x: ChatAnim, l: &[&str]| c.player_lines(host, x, &texts(l), false);
        let options = |host: &mut H, o: &[Arc<DialogueOption<H>>]| {
            c.options(host, o, "Select an Option", false)
        };
        c.exec(host, |host, p, _| {
            if host.api_in_inventory(p, RUSTY_CASKET, 1)?
                || everyday::get_attribute_bool(host, p, HFTD_NEEDS_CASKET, false)?
            {
                c.load_label(p, "casket_start");
            } else {
                c.load_label(p, "standard_start");
            }
            Ok(())
        })?;

        c.label(&["standard_start"]);
        c.npc(
            host,
            &texts(&["Hello again, adventurer.", "What brings you this way?"]),
        )?;
        options(
            host,
            &[
                Arc::new(DialogueOption::new("shop", "Can I see your wares?")),
                Arc::new(DialogueOption::new(
                    "prayerbooks",
                    "Have you found any prayerbooks?",
                )),
            ],
        )?;

        c.label(&["shop"]);
        c.npc(
            host,
            &texts(&[
                "Sure thing!",
                "I think you'll agree, my prices are remarkable!",
            ]),
        )?;
        c.exec(host, |host, p, n| {
            let id = d::Host::npc_id(host, n)?;
            host.api_open_npc_shop(p, id)?;
            Ok(())
        })?;
        c.goto("end");

        c.label(&["prayerbooks"]);
        c.exec(host, |host, p, _| {
            let mut missing = false;
            // check for fully completed books the player lost
            for (ordinal, book) in GOD_BOOKS.iter().enumerate() {
                if host.jossik_completed_god_book(p, ordinal)? && !owns(host, p, book.book)? {
                    missing = true;
                    host.api_add_item(p, book.book, 1, ApiContainer::Inventory)?;
                }
            }
            // check for damaged books the player lost
            let damaged = host.jossik_god_book(p)?;
            if damaged != -1 {
                let book = *GOD_BOOKS.get(damaged as usize).ok_or(d::Error::Index)?;
                if !owns(host, p, book.damaged)? {
                    missing = true;
                    host.api_add_item(p, book.damaged, 1, ApiContainer::Inventory)?;
                }
            }
            if missing {
                c.load_label(p, "found_missing_books");
            } else {
                let mut has_uncompleted = false;
                for book in GOD_BOOKS {
                    if owns(host, p, book.damaged)? {
                        has_uncompleted = true;
                    }
                }
                let mut uncompleted = 0;
                for ordinal in 0..GOD_BOOKS.len() {
                    if !host.jossik_completed_god_book(p, ordinal)? {
                        uncompleted += 1;
                    }
                }
                if uncompleted == 0 || has_uncompleted {
                    c.load_label(p, "no_books");
                } else {
                    c.load_label(p, "sell_uncompleted");
                }
            }
            Ok(())
        })?;

        c.label(&["found_missing_books"]);
        c.npc(
            host,
            &texts(&[
                "As a matter of fact, I did! This book washed up on the",
                "beach, and I recognised it as yours!",
            ]),
        )?;
        c.goto("end");

        c.label(&["no_books"]);
        c.npc(host, &texts(&["No, sorry adventurer, I haven't."]))?;
        c.goto("end");

        c.label(&["sell_uncompleted"]);
        c.npc(
            host,
            &texts(&[
                "Funnily enough I have! I found some books in caskets",
                "just the other day! I'll sell one to you for 5000 coins;",
                "what do you say?",
            ]),
        )?;
        c.goto("sell_uncompleted_options");

        // get the options for god books
        let mut book_options = Vec::new();
        for (ordinal, book) in GOD_BOOKS.iter().enumerate() {
            let name = host.jossik_book_name(ordinal)?;
            let mut option =
                DialogueOption::new(&format!("buy_book_{}", book.name), "").skip_player(true);
            option.option = name.clone();
            option.spoken_text = name;
            let option = option
                .only_if(move |h: &mut H, p, _| Ok(!h.jossik_completed_god_book(p, ordinal)?));
            book_options.push(Arc::new(option));
        }
        book_options.push(skip("cancel_buy", "Don't buy anything."));

        c.label(&["sell_uncompleted_options"]);
        options(host, &book_options)?;

        c.label(&["cancel_buy"]);
        c.goto("end");

        // generate purchase dialogue for books
        for (ordinal, book) in GOD_BOOKS.iter().enumerate() {
            c.label(&[&format!("buy_book_{}", book.name)]);
            c.exec(host, |host, p, _| {
                if !host.api_in_inventory(p, COINS, 5000)? {
                    c.load_label(p, "buy_no_coins");
                } else if host.api_free_slots(p)? == 0 {
                    c.load_label(p, "buy_no_space");
                } else {
                    let coins = dialogue_dsl::Host::new_item_amount(host, COINS, 5000)?;
                    if host.api_remove_item(p, ItemArg::Item(&coins), ApiContainer::Inventory)? {
                        host.jossik_set_god_book(p, ordinal as i32)?;
                        host.api_add_item(p, book.damaged, 1, ApiContainer::Inventory)?;
                        c.load_label(p, "buy_success");
                    } else {
                        c.load_label(p, "end");
                    }
                }
                Ok(())
            })?;
        }

        c.label(&["buy_no_coins"]);
        c.player(host, &texts(&["Sorry, I don't seem to have enough coins."]))?;
        c.goto("end");

        c.label(&["buy_no_space"]);
        c.player(
            host,
            &texts(&["Sorry, I don't have enough inventory space."]),
        )?;
        c.goto("end");

        c.label(&["buy_success"]);
        c.npc(host, &texts(&["Here you go!"]))?;
        c.goto("end");

        // Horror From The Deep
        c.label(&["casket_start"]);
        player(
            host,
            F::Friendly,
            &["I see you managed to escape from those monsters intact!"],
        )?;
        c.exec(host, |host, p, _| {
            host.api_set_attribute(p, GOD_BOOKS_ACCESS, Attr::Bool(true))
        })?;
        npc(
            host,
            F::Friendly,
            &[
                "It seems I was not as injured as I thought I was after all! I must thank you again for all of your help!",
            ],
        )?;
        npc(
            host,
            F::Friendly,
            &["Now, about that casket you found on that monster's corpse..."],
        )?;
        c.exec(host, |host, p, _| {
            if host.api_in_inventory(p, RUSTY_CASKET, 1)? {
                c.load_label(p, "casket_has");
            } else {
                c.load_label(p, "casket_needs");
            }
            Ok(())
        })?;

        c.label(&["casket_needs"]);
        player(
            host,
            F::Neutral,
            &["I never had any casket from that monster."],
        )?;
        npc(
            host,
            F::Neutral,
            &["Why, of course you did! You dropped it and I picked it up! I have it right here."],
        )?;
        npc(
            host,
            F::Neutral,
            &[
                "Now, let's have a look at it. There is some writing on it, but it is very faint. Can you make it out?",
            ],
        )?;
        c.goto("casket_choices");

        c.label(&["casket_has"]);
        player(
            host,
            F::Friendly,
            &["I have it here. You said you might be able to tell me something about it...?"],
        )?;
        npc(
            host,
            F::Friendly,
            &["I can indeed! Here, let me have a closer look..."],
        )?;
        npc(
            host,
            F::Friendly,
            &["Yes! There is something written on it!"],
        )?;
        npc(
            host,
            F::Friendly,
            &["It is very faint however... Can you read it?"],
        )?;
        c.goto("casket_choices");

        c.label(&["casket_choices"]);
        options(
            host,
            &[
                skip("choose_sara", "Saradomin"),
                skip("choose_zammy", "Zamorak"),
                skip("choose_guthix", "Guthix"),
            ],
        )?;

        // (god, its label stem, the confirmation's three options' gotos, the book's line, the damaged book)
        let gods: [(&str, &str, [&str; 3], &str, i32); 3] = [
            (
                "Saradomin",
                "sara",
                ["confirm_sara", "choose_zammy", "choose_guthix"],
                "Wow! It's a Holy Book of Saradomin! I thought these things had all vanished! Well, it's all yours, I hope you appreciate it.",
                3839,
            ),
            (
                "Zamorak",
                "zammy",
                ["choose_sara", "confirm_zammy", "choose_guthix"],
                "Wow! It's an Unholy Book of Zamorak! I thought these things had all vanished! Well, it's all yours, I hope you appreciate it.",
                3841,
            ),
            (
                "Guthix",
                "guthix",
                ["choose_sara", "choose_zammy", "confirm_guthix"],
                "Wow! It's a Balance Book of Guthix! I thought these things had all vanished! Well, it's all yours, I hope you appreciate it.",
                3843,
            ),
        ];
        for (god, stem, gotos, found, book) in gods {
            c.label(&[&format!("choose_{stem}")]);
            player(
                host,
                F::Friendly,
                &[&format!("I think it says... {god}...")],
            )?;
            npc(
                host,
                F::Friendly,
                &[
                    "Are you sure? I mean, are you REALLY sure?",
                    "Maybe you'd better look again...",
                ],
            )?;
            options(
                host,
                &[
                    skip(gotos[0], "Saradomin"),
                    skip(gotos[1], "Zamorak"),
                    skip(gotos[2], "Guthix"),
                ],
            )?;

            c.label(&[&format!("confirm_{stem}")]);
            player(
                host,
                F::Friendly,
                &[&format!("Nope, it definitely says {god}.")],
            )?;
            npc(
                host,
                F::Friendly,
                &["I think you're right! Hand it over, and let's see what's inside!"],
            )?;
            npc(host, F::Friendly, &[found])?;
            c.exec(host, |host, p, _| choose_book(host, p, book))?;
            c.goto("end");
        }
        Ok(())
    }
}
