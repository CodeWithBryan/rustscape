//! `ArchaeologistDialogue` and the file it opens, `ArchaeologistDialogueFile`
//! (content/region/desert/quest/deserttreasure/ArchaeologistDialogue.kt).
//! The Archaeologist (1918, Asgarnia Smith) in the Bedabin Camp starts Desert
//! Treasure: with its requirements he hands over the etchings (stage 1); at
//! stage 3 he takes Terry Balando's translation (stage 4, optionally reading
//! it first), and at 4 he proposes the treasure hunt (stage 5).
//!
//! Checked against fixtures/archaeologist-dialogue
//! (oracle/archaeologist-dialogue), which compiles the class with the
//! original DesertTreasure, Quest and QuestRepository under the quest kit's
//! overlay; docs/desert-treasure.md has the scope. The DialogueBuilderFile is
//! built with the dialogue library's builder (`dialogue_dsl::builder`), the
//! quest calls go through Rune Mysteries' quest service (`dt`), and the book
//! is this module's [`Host`].
use super::dt::{self, Chain};
use crate::world::{
    content,
    dialogue::{FacialExpression as F, File, NodeHandle, Plugin, PluginBody, Result},
    dialogue_dsl::builder::{self, Builder},
};

/// The call the Archaeologist makes that no shared service answers.
pub trait Host: content::Services {
    /// `BookInterface.openBook(player, BookInterface.FANCY_BOOK_3_49,
    /// TranslationBook.Companion::display)`: the translation (book component
    /// 49).
    fn open_translation_book(&mut self, player: &NodeHandle) -> Result<()>;
}

/// `NPCs.ARCHAEOLOGIST_1918`.
pub const ARCHAEOLOGIST: i32 = 1918;
/// `Items.ETCHINGS_4654`.
pub const ETCHINGS: i32 = 4654;
/// `Items.TRANSLATION_4655`.
pub const TRANSLATION: i32 = 4655;
/// `BookInterface.FANCY_BOOK_3_49`.
pub const FANCY_BOOK_3_49: i32 = 49;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.desert.quest.deserttreasure.ArchaeologistDialogue",
    topic: "archaeologist-dialogue",
    live: true,
};

/// `ArchaeologistDialogue`, the registered prototype (ClassScanner:
/// `ArchaeologistDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(ArchaeologistDialogue)
}

/// `ArchaeologistDialogue`.
pub struct ArchaeologistDialogue;
impl<H: content::Host> PluginBody<H> for ArchaeologistDialogue {
    fn class_name(&self) -> &str {
        "ArchaeologistDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![ARCHAEOLOGIST])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, ArchaeologistDialogue).map(Some)
    }
    /// `openDialogue(player!!, ArchaeologistDialogueFile(), npc)`, then false.
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let file = file::<H>()?;
        dt::open_file(host, this, file)?;
        Ok(false)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// The partnership's acceptance (`optionBuilder.option("Help him")`), as both
/// menus of stage 4 write it.
fn help_him<H: content::Host>(b: Builder<H>) -> Result<()> {
    b.pl("Well... I guess nobody is really going to lose out on anything, and we don't even know if there is any treasure...")?
        .pl("Aw, go on then. Count me in.")?
        .nl("Good @g[lad,lass]! Well, if we split up we'll be able to find treasure quicker.")?
        .nl("I'll continue searching around here in this Bedabin Camp, you head due South to the Bandit Village. If either of us find anything, we'll come find each other and say what, okay?")?
        .nl("You head due South, see what you can find out about this tablet.")?
        .end_with(|host, _, player| dt::advance(host, player, 4, 5))
}

/// `ArchaeologistDialogueFile()`: `create(DialogueBuilder(this))`.
pub fn file<H: content::Host>() -> Result<File<H>> {
    builder::file("ArchaeologistDialogueFile", |b| {
        let branch = dt::on_stages(b, &[0])
            .plx(F::Friendly, "Hello there.")?
            .branch(|host, player| Ok(i32::from(dt::has_requirements(host, player)?)))?;
        branch
            .on_value(0)?
            .l(&["He seems to be lost in his own thoughts..."])?
            .end()?;
        let path = branch.on_value(1)?.nx(
            F::Friendly,
            &["Howdy stranger. What brings you out to these parts?"],
        )?;
        let original = b.placeholder()?;
        path.goto(&original)?;
        let menu = original.builder()?.options()?;
        menu.option("What are you doing here?")?
            .p(&[
                "Nothing much - What are you doing here?",
                "It doesn't seem like there's much to do out here in the",
                "desert!",
            ])?
            .n(&[
                "Well, that's where you'd be wrong.",
                "I work for the Archaeological Society of Varrock, and",
                "have been excavating around here recently.",
            ])?
            .nl("Was there something you specifically wanted?")?
            .goto(&original)?;
        let offer = menu
            .option("Do you have any quests?")?
            .px(
                F::Friendly,
                &[
                    "Do you have any quests?",
                    "Call it a hunch, but you look like the type of man who",
                    "might...",
                ],
            )?
            .nx(
                F::HalfThinking,
                &[
                    "Well, it's funny you should say that.",
                    "I'm not sure if I would really call it a quest as such,",
                    "but I found this ancient stone tablet in one of my",
                    "excavations, and it would really help me out if you",
                ],
            )?
            .nx(
                F::Friendly,
                &[
                    "could go and take it back to the digsite for me and get",
                    "it examined.",
                ],
            )?
            .nx(
                F::Neutral,
                &[
                    "It's very old, and I don't recognise and of the",
                    "inscriptions on it.",
                ],
            )?
            .options()?;
        offer
            .option("Yes, I'll help you.")?
            .between_stage(|host, _, player, _, _| {
                content::Services::api_add_item_or_drop(host, player, ETCHINGS, 1)
            })?
            .p(&[
                "Sure, I was heading that way anyway.",
                "Any particular person at the digsite you want me to",
                "talk to?",
            ])?
            .nx(
                F::Neutral,
                &[
                    "His name's Terry Balando. Give it to nobody but him.",
                    "I'm sorry, I can't entrust you with the actual tablet I",
                    "found, but it is far too valuable to give away, but I took",
                    "these etchings - they should be enough for him to make",
                ],
            )?
            .nx(
                F::Neutral,
                &[
                    "a preliminary translation on.",
                    "Come back and let me know what he says, I would hate",
                    "to waste my time excavating anything that isn't worth",
                    "my time as a world famous archaeologist!",
                ],
            )?
            .end_with(|host, _, player| dt::advance(host, player, 0, 1))?;
        offer
            .option("No thanks, I don't want to help.")?
            .pl("No thanks. Playing delivery boy doesn't really sound like much fun to me. ")?
            .nl(" Well, okay. Can't say as I blame you for thinking that. I'll go take it there myself later I guess.")?
            .end()?;
        menu.option("Who are you?")?
            .plx(F::Thinking, "Who are you, anyway?")?
            .nx(
                F::ExtremelyShocked,
                &[
                    "You don't recognize me???",
                    "I am the world famous Asgarnia Smith, Archaeologist",
                    "extraordinaire!",
                ],
            )?
            .nx(
                F::HalfThinking,
                &[
                    "I am the one who discovered the long forgotten",
                    "Temple of Ikov!",
                    "The one who unearthed the strange trap filled arena",
                    "in Brimhaven!",
                ],
            )?
            .nx(
                F::HalfThinking,
                &[
                    "I'm the leading archaeological expert of our time!",
                    "I was voted archaeologist of the year four years",
                    "running by the Varrock Herald! Are you REALLY",
                    "sure you've never heard of me?",
                ],
            )?
            .plx(F::Thinking, "No, I really haven't.")?
            .nx(
                F::ExtremelyShocked,
                &[
                    "Well then, I'm confused.",
                    "Why did you come over and speak to me if you don't",
                    "know who I am? What do you want?",
                ],
            )?
            .goto(&original)?;
        menu.option("Nothing really.")?
            .pl("Nothing really. I'm just wandering around for no good reason.")?
            .nl("Uh-huh. Well, if you'll excuse me, I have a lot more work to do before I can bed down for the night.")?
            .end()?;

        dt::on_stages(b, &[1, 2])
            .nl("So what did Terry Balando say about those etchings? Did he give you a translation for me?")?
            .pl("Um...yeah...about that... I kind of didn't go and speak to him yet...")?
            .nl("Well what are you waiting for? A written invitation? All I want you to do is take those etchings up to the digsite for me!")?
            .pl("Okay, I'll do that then.")?
            .end()?;

        let branch = dt::on_stages(b, &[3])
            .pl("Hello there.")?
            .nl("So what did Terry Balando say about those etchings? Did he give you a translation for me?")?
            .branch(|host, player| {
                let held = content::Services::api_in_inventory(host, player, TRANSLATION, 1)?;
                Ok(i32::from(held))
            })?;
        branch
            .on_value(0)?
            .pl("Yeah, he did. But I don't have it with me.")?
            .nl("...")?
            .nl("I see.")?
            .nl("Well could you go and get me that translation? It could be vital!")?
            .end()?;
        let read = branch
            .on_value(1)?
            .pl("Yeah, he did. I have it here in this book.")?
            .nl("Did you take a read of this? It will do you good to understand how this profession works. Here, have a read.")?
            .options()?;
        read.option("Read book")?
            .end_with(|host, _, player| H::open_translation_book(host, player))?;
        read.option("Don't read book")?
            .pl("Yeah, I did. Kind of boring really.")?
            .nl("Excellent. Just give me a moment to read this, and talk to me again in a second.")?
            .end_with(|host, _, player| {
                if dt::stage(host, player)? == 3 {
                    content::Services::api_remove_item(
                        host,
                        player,
                        content::everyday::ItemArg::Id(TRANSLATION),
                        content::everyday::ApiContainer::Inventory,
                    )?;
                    dt::set_stage(host, player, 4)?;
                }
                Ok(())
            })?;

        let partners = dt::on_stages(b, &[4])
            .pl("Hello there.")?
            .nl("Hmmm. Interesting. It seems to me like there's some kind of treasure hidden out in the desert.")?
            .nl("So what do you say? Fancy being a treasure hunter like me?")?
            .pl("Uh... don't you mean archaeologist?")?
            .nl("Yeeees... An archaeologist...")?
            .nl("It's all this hot sun getting to me I think.")?
            .nl("Well anyway, let's just assume there is a treasure hidden in the desert somewhere, and let's just say for the sake of argument that maybe if I found a big stash of gold and treasure I wouldn't necessarily just hand it")?
            .nl("all over to the Museum of Varrock.")?
            .nl("Let's also say, purely hypothetically, that if there were such a big stash of treasure and someone were to help me find it, then that hypothetical personal might be entitled to, oh, let's say a purely for the sake of")?
            .nl("argument thirty percent split...")?
            .pl("Fifty percent.")?
            .nl("That's right!")?
            .nl("A purely for the sake of argument fifty-fifty split on this hypothetical treasure, should it exist...")?
            .nl("Do you see where I'm going with this?")?
            .pl("You want me to help you find some treasure for a fifty percent share, as long as I don't tell anybody, and your reputation as an esteemed archaeologist with the Museum of Varrock remains intact, and nobody")?
            .pl("discovers you're actually just a treasure hunter?")?
            .nl("Uh... yes, but the way you said it makes it sound like I'm doing something wrong...")?
            .nl("So what do you say? Partners?")?
            .options()?;
        help_him(partners.option("Help him")?)?;
        let again = partners
            .option("Don't help him")?
            .pl("This all sounds very immoral, and I don't want any part of your seedy little schemes.")?
            .nl("Aw, c'mon, cut me a break here man! Look, nobody is really getting hurt, right? This treasure is either going to lie around in some underground ruin, or lie around in some museum for")?
            .nl("people to look at!")?
            .nl("It makes sense for the people to go to all the risk to get a little payback for it, right? Besides, anything of real historical value we can hand over to the museum - we'll just keep the cash for")?
            .nl("ourselves!")?
            .nl("C'mon... what do you say? Partners?")?
            .options()?;
        help_him(again.option("Help him")?)?;
        again
            .option("Don't help him")?
            .pl("I don't trust anything about your little scheme, including you! I want nothing to do with this!")?
            .nl("Eh, you'll come running back when you realize just how much money we could be talking here.")?
            .nl("I'll see you again when you come crawling back, begging to be cut in on the deal.")?
            .end()?;

        dt::on_stages(b, &[5])
            .pl("Hello there.")?
            .nl("Hello again. You find any signs of that treasure yet?")?
            .pl("Not yet...")?
            .nl("Well, head south to that bandit camp. I bet if there's anything out here, they'll know about it. Don't let on it might be valuable though! Those thieves will steal it as soon as look at you!")?;

        dt::on_stages(b, &[6, 7, 8])
            .pl("Hello there.")?
            .nl("Hello again. You find any signs of that treasure yet?")?
            .pl("Not as such... Although I think I'm onto something of a promising lead...")?
            .pl("Did you ever hear of something called the Diamonds of Azzanadra?")?
            .nl("Diamonds of Azzanadra? That sounds very promising indeed!")?
            .pl("So you have heard of them?")?
            .nl("Nope, never heard of them before, but you said diamonds! Diamonds are always promising!")?;
        Ok(())
    })
}
