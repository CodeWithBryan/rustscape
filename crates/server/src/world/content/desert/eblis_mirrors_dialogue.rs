//! `EblisMirrorsDialogue` and the file it opens, `EblisMirrorsDialogueFile`
//! (content/region/desert/quest/deserttreasure/EblisMirrorsDialogue.kt).
//! Eblis at the scrying mirrors (1924, 1925) east of the Bandit Camp: at
//! Desert Treasure stage 8 he explains the mirrors (stage 9); at 9 and 10,
//! with all four diamonds, he sends the player to the pyramid's pillars; after
//! the quest he sells the ancient staff for 80,000 coins.
//!
//! Checked against fixtures/eblis-mirrors-dialogue
//! (oracle/eblis-mirrors-dialogue), which compiles the class with the
//! original DesertTreasure, Quest and QuestRepository under the quest kit's
//! overlay; docs/desert-treasure.md has the scope.
use super::{
    desert_treasure::ANCIENT_STAFF,
    dt::{self, Chain},
};
use crate::world::{
    content::{self, burthorpe::files as f},
    dialogue::{FacialExpression as F, File, NodeHandle, Plugin, PluginBody, Result},
    dialogue_dsl::builder::{self, Builder},
};

/// `NPCs.EBLIS_1924`, `NPCs.EBLIS_1925`.
pub const EBLIS_MIRRORS: [i32; 2] = [1924, 1925];
/// `Items.COINS_995`.
pub const COINS: i32 = 995;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.desert.quest.deserttreasure.EblisMirrorsDialogue",
    topic: "eblis-mirrors-dialogue",
    live: true,
};

/// `EblisMirrorsDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(EblisMirrorsDialogue)
}

/// `EblisMirrorsDialogue`.
pub struct EblisMirrorsDialogue;
impl<H: content::Host> PluginBody<H> for EblisMirrorsDialogue {
    fn class_name(&self) -> &str {
        "EblisMirrorsDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(EBLIS_MIRRORS.to_vec())
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, EblisMirrorsDialogue).map(Some)
    }
    /// `openDialogue(player!!, EblisMirrorsDialogueFile(), npc)`, then false.
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let file = file::<H>()?;
        dt::open_file(host, this, file)?;
        Ok(false)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// `EblisMirrorsDialogueFile()`: `create(DialogueBuilder(this))`.
pub fn file<H: content::Host>() -> Result<File<H>> {
    builder::file("EblisMirrorsDialogueFile", |b: &mut Builder<H>| {
        dt::on_stages(b, &[8])
            .nl("Ah, so you got here at last.")?
            .n(&[
                "As you may noticed, I have made the mirrors for",
                "the spell, and cast the enchantment upon them.",
            ])?
            .n(&[
                "By simply looking into each mirror, you will be able to",
                "see the area where the trace magics from the Diamonds",
                "of Azzanadra are emanating from.",
            ])?
            .n(&[
                "Unfortunately, I cannot narrow the search closer with",
                "this kind of spell, but if you search the areas shown to",
                "you, you may be able to find some clues leading you to",
                "the evil warriors of Zamorak who stole the diamonds in",
            ])?
            .n(&["the first place."])?
            .px(
                F::Thinking,
                &[
                    "So you can't be anymore specific about where to look",
                    "for these warriors and their diamonds?",
                ],
            )?
            .n(&[
                "I'm afraid not, other than the direction that the mirror",
                "is facing will be approximately the direction you will",
                "need to head in.",
            ])?
            .n(&[
                "Make sure to come and speak to me when you have",
                "retrieved all four diamonds.",
            ])?
            .end_with(|host, _, player| dt::advance(host, player, 8, 9))?;

        let branch = dt::on_stages(b, &[9, 10])
            .branch(|host, player| Ok(i32::from(dt::completed_all_substages(host, player)?)))?;
        branch
            .on_value(1)?
            .px(
                F::Thinking,
                &[
                    "So I have all four of these Diamonds of Azzanadra, now",
                    "what?",
                ],
            )?
            .n(&[
                "Azzanadra was our greatest ever hero.",
                "He was unkillable, and the cowardly traitors who stole",
                "our lands did not know what to do with him, for his",
                "hatred for them was as strong as his magics.",
            ])?
            .nx(
                F::Sad,
                &[
                    "In the end, they cast a spell upon him, to trap him in",
                    "the stone structure to the South of here.",
                ],
            )?
            .nx(
                F::Annoyed,
                &[
                    "They stole his very life force, the essence of his power,",
                    "and trapped it within four crystals - the very same",
                    "Four Diamonds which you have now recovered from",
                    "the brigands who stole from us.",
                ],
            )?
            .nx(
                F::Annoyed,
                &[
                    "The four pillars surrounding the structure are keeping",
                    "the containment spell intact.",
                    "By placing a diamond into each, you will breach the",
                    "magical defenses and begin to restore Azzanadra's",
                ],
            )?
            .nlx(F::Annoyed, "power, and be able to enter the structure.")?
            .nl("Go, place the diamonds, and free my lord Azzanadra!")?
            .nx(
                F::Friendly,
                &[
                    "The path will be hard, for his prison is full of traps",
                    "and danger to prevent his rescue, but he will reward you",
                    "beyond your wildest dreams when freed!",
                ],
            )?
            .n(&[
                "Quickly...",
                "After all these centuries, Lord Azzanadra is nearly free!",
                "You must spare no time, place the Diamonds upon the",
                "pillars and enter the pyramid so that you may free him!",
            ])?
            .end()?;
        branch
            .on_value(0)?
            .pl("So can you give me any help on where to find these warriors and their diamonds?")?
            .nl("No, the magic used in this spell is powerful, but inaccurate. The direction the scrying glass faces is roughly the direction you will find the warrior, but I'm afraid I")?
            .nl("can't be any more help than that.")?
            .pl("I don't understand why there are six mirrors when there are only four diamonds...")?
            .nl("As I say, the enchantment is very inaccurate.")?
            .nl("I can only focus upon the aura the diamonds have left behind them, so any place where the Diamonds were present for a significant period of time will still be shown - such as the Bandit Camp where I make my home.")?
            .nl("My apologies, but magic is an inaccurate art in many respects.")?
            .nl("Don't forget to come back here when you have collected all four diamonds.")?
            .end()?;

        let branch = dt::on_stages(b, &[100])
            .branch(|host, player| Ok(i32::from(f::held(host, player, ANCIENT_STAFF, 1)?)))?;
        branch
            .on_value(1)?
            .pl("Hello again.")?
            .nl("Greetings. I await the return of my Lord Azzanadra and of our god. I do not know why, but I feel this spot has some significance...")?
            .end()?;
        let offer = branch
            .on_value(0)?
            .nl("So have you spoken to my Lord Azzanadra yet?")?
            .pl("Yes I have.")?
            .nl("And what words did he have for his followers?")?
            .pl("Er... He didn't really mention you at all, but he did teach me some cool new magic spells.")?
            .nl("It is understandable perhaps... His poor mind must be addled after all of those years of confinement, he would not willingly ignore his followers...")?
            .nl("Anyway, if he has taught you our ancient magics, you may be interested in purchasing an ancient heirloom that was passed down to me. My ancestor fought in the ancient battles using the")?
            .nl("magic of our god. This heirloom will help you with the speed of your spell-casting.")?
            .nl("Normally I could not bear to part with such a priceless relic, but for your help in freeing my Lord Azzanadra, I will be prepared to sell it to you for a mere 80,000 gold.")?
            .nl("Are you interested?")?
            .options()?;
        let coins = offer
            .option("Yes please")?
            .branch(|host, player| Ok(i32::from(f::held(host, player, COINS, 80000)?)))?;
        coins
            .on_value(1)?
            .nl("Take care of it, it is the only heirloom from those times I possess, although rumour has it many of our ancient warriors were buried with identical weapons so that they could continue to fight for my Lord in their deaths.")?
            .end_with(|host, _, player| {
                if f::take(host, player, COINS, Some(80000))? {
                    f::give(host, player, ANCIENT_STAFF, 1)?;
                }
                Ok(())
            })?;
        coins
            .on_value(0)?
            .linel("You don't have enough money to buy that.")?
            .end()?;
        offer
            .option("No thanks")?
            .pl("No, not really.")?
            .nl("As you wish. Bear my offer in mind should you ever change your decision, I will remain here.")?
            .end()?;
        Ok(())
    })
}
