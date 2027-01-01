//! Heroes' Quest's `KatrineDialogueFile` and `StravenDialogueFile`
//! (content/region/asgarnia/burthorpe/quest/heroesquest/), which Shield of Arrav's KatrineDialogue and
//! StravenDialogue open once that quest is complete, for their gang's member, while Heroes' Quest is under way (stages
//! 1 to 99): the candlesticks' errand (1: stage 2), the reminder (2 to 4, and 5 without the candlestick), the
//! candlestick traded for the Master Thieves' armband (5: stage 6) and a spare armband (6).
//!
//! Checked against fixtures/katrine-dialogue and fixtures/straven-dialogue, which compile each file with its plugin;
//! docs/heroes-quest.md has the scope.
use super::{heroes_quest as q, hq};
use crate::world::{
    content::{self, burthorpe::files as f, desert::dt::Chain},
    dialogue::{File, Result},
    dialogue_dsl::builder::{self, Builder},
};

/// `openDialogue(player, new KatrineDialogueFile(), npc)` (or Straven's) from a Java DialoguePlugin's `handle`: a
/// null `npc` reaches the file as a null vararg element (Java passes no Kotlin null check for it).
pub fn open<H: content::Host>(
    host: &mut H,
    this: &crate::world::dialogue::Plugin<H>,
    file: File<H>,
) -> Result<()> {
    use crate::world::dialogue::{Arg, Error};
    use crate::world::dialogue_dsl::{Dialogue, api};
    let p = this.player().ok_or(Error::Null)?;
    let npc = this.npc().map_or(Arg::Null, Arg::Npc);
    api::open_dialogue(host, &p, &Dialogue::File(file), &[npc])
}

/// `Items.PETES_CANDLESTICK_1577`.
pub const PETES_CANDLESTICK: i32 = 1577;

/// `if (removeItem(player, PETES_CANDLESTICK)) { addItemOrDrop(player, THIEVES_ARMBAND); stage 5 to 6 }`.
fn trade<H: content::Host>(
    host: &mut H,
    player: &crate::world::dialogue::NodeHandle,
) -> Result<()> {
    if hq::remove(host, player, PETES_CANDLESTICK)? {
        f::give(host, player, q::THIEVES_ARMBAND, 1)?;
        hq::advance(host, player, 5, 6)?;
    }
    Ok(())
}

const KATRINE_ERRAND: [&str; 6] = [
    "Some of the MOST coveted prizes in thiefdom right now are in the pirate town of Brimhaven on Karamja.",
    "The pirate leader Scarface Pete has a pair of extremely valuable candlesticks.",
    "His security is VERY good.",
    "We, of course, have gang members in a town like Brimhaven who may be able to help you.",
    "Visit our hideout in the alleyway on palm street.",
    "To get in you will need to tell them the secret password 'four leaved clover'.",
];

fn katrine_reminder<H: content::Host>(b: Builder<H>, pair: &str) -> Result<()> {
    let mut b = b
        .pl("What am I supposed to be doing again?")?
        .nl("You told me you wanted to get the rank of master thief! Now pay attention.")?
        .nl(KATRINE_ERRAND[0])?
        .nl(pair)?;
    for line in &KATRINE_ERRAND[2..6] {
        b = b.nl(line)?;
    }
    b.end()
}

/// `KatrineDialogueFile()`: `create(DialogueBuilder(this))`.
pub fn katrine_file<H: content::Host>() -> Result<File<H>> {
    builder::file("KatrineDialogueFile", |b: &mut Builder<H>| {
        let menu = hq::on_stages(b, &[1]).pl("Hey.")?.nl("Hey.")?.options()?;
        menu.option_playerl("Who are all those people in there?")?
            .nl("They're just various rogues and thieves.")?
            .pl("They don't say a lot...")?
            .nl("Nope.")?
            .end()?;
        menu.option_playerl("Is there any way I can get the rank of master thief?")?
            .nl("Master thief? Ain't we the ambitious one!")?
            .nl("Well, you're gonna have to do something pretty amazing.")?
            .pl("Anything you can suggest?")?
            .nl("Well, some of the MOST coveted prizes in thiefdom right now are in the pirate town of Brimhaven on Karamja.")?
            .nl(KATRINE_ERRAND[1])?
            .nl(KATRINE_ERRAND[2])?
            .nl(KATRINE_ERRAND[3])?
            .nl(KATRINE_ERRAND[4])?
            .nl(KATRINE_ERRAND[5])?
            .end_with(|host, _, player| hq::advance(host, player, 1, 2))?;

        katrine_reminder(hq::on_stages(b, &[2, 3, 4]), KATRINE_ERRAND[1])?;

        let held = hq::on_stages(b, &[5])
            .branch(|host, player| hq::holds(host, player, PETES_CANDLESTICK))?;
        let menu = held.on_value(1)?.options()?;
        menu.option_playerl("Who are all those people in there?")?
            .nl("They're just various rogues and thieves.")?
            .pl("They don't say a lot...")?
            .nl("Nope.")?
            .end()?;
        menu.option("I have a candlestick now.")?
            .pl("I have a candlestick now!")?
            .nl("Wow... is... it REALLY it?")?
            .nl("This really is a FINE bit of thievery.")?
            .nl("Us thieves have been trying to get hold of this one for a while!")?
            .n(&[
                "You wanted to be ranked as a master thief didn't you?",
                "Well, I guess this just about ranks as good enough!",
            ])?
            .linel("Katrine gives you a master thief armband.")?
            .end_with(|host, _, player| trade(host, player))?;
        katrine_reminder(
            held.on_value(0)?,
            "The pirate leader Scarface Pete keeps an extremely valuable candlesticks.",
        )?;

        hq::on_stages(b, &[6])
            .pl("I have lost my master thief's armband...")?
            .nl("Lucky I 'ave a spare ain't it? Don't lose it again.")?
            .end_with(|host, _, player| f::give(host, player, q::THIEVES_ARMBAND, 1))
    })
}

fn straven_reminder<H: content::Host>(b: Builder<H>) -> Result<()> {
    b.pl("What am I supposed to be doing again?")?
        .nl("You told me you wanted to get a Master thief's armband! Now pay attention.")?
        .nl("Some of the more aspiring thieves in our gang are working on right now is to steal some very valuable candlesticks from Scarface Pete - the pirate leader on Karamja.")?
        .nl("His security is excellent, and the target very valuable so that might be enough to get you the rank.")?
        .nl("Go talk to our man Alfonse, the waiter in the Shrimp and Parrot.")?
        .nl("Use the secret word 'gherkin' to show you're one of us.")?
        .end()
}

/// `StravenDialogueFile()`: `create(DialogueBuilder(this))`.
pub fn straven_file<H: content::Host>() -> Result<File<H>> {
    builder::file("StravenDialogueFile", |b: &mut Builder<H>| {
        hq::on_stages(b, &[1])
            .pl("How would I go about getting a Master Thief armband?")?
            .nl("Ooh... tricky stuff. Took me YEARS to get that rank.")?
            .nl("Well, what some of the more aspiring thieves in our gang are working on right now is to steal some very valuable candlesticks from Scarface Pete - the pirate leader on Karamja.")?
            .nl("His security is excellent, and the target very valuable so that might be enough to get you the rank.")?
            .nl("Go talk to our man Alfonse, the waiter in the Shrimp and Parrot.")?
            .nl("Use the secret word 'gherkin' to show you're one of us.")?
            .end_with(|host, _, player| hq::advance(host, player, 1, 2))?;

        straven_reminder(hq::on_stages(b, &[2, 3, 4]))?;

        let held = hq::on_stages(b, &[5])
            .branch(|host, player| hq::holds(host, player, PETES_CANDLESTICK))?;
        held.on_value(1)?
            .pl("I have retrieved a candlestick!")?
            .nl("Hmmm. Not bad, not bad. Let's see it, make sure it's genuine.")?
            .linel("You hand Straven the candlestick.")?
            .pl("So is this enough to get me a Master Thief armband?")?
            .nl("Hmm... I dunno... Aww, go on then. I suppose I'm in a generous mood today.")?
            .linel("Straven hands you a Master Thief armband.")?
            .end_with(|host, _, player| trade(host, player))?;
        straven_reminder(held.on_value(0)?)?;

        hq::on_stages(b, &[6])
            .pl("I'm afraid I've lost my master thief's armband.")?
            .nl("Lucky for you I have a spare. Don't lose it again!")?
            .end_with(|host, _, player| f::give(host, player, q::THIEVES_ARMBAND, 1))
    })
}
