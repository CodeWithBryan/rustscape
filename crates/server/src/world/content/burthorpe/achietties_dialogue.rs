//! `AchiettiesDialogue` and the file it opens, `AchiettiesDialogueFile`
//! (content/region/asgarnia/burthorpe/quest/heroesquest/AchiettiesDialogue.kt). Achietties (796) at the Heroes'
//! Guild: the application (0: the requirements refused, or met: stage 1 and the three items named), the reminder and
//! hints (1 to 4, 6 without the items), the items handed over at 6 (removed and `finishQuest`), the greeting at 100.
//!
//! Checked against fixtures/achietties-dialogue (oracle/achietties-dialogue), which compiles the class with the
//! original HeroesQuest, ShieldofArrav, Quest and QuestRepository under the quest kit overlay; docs/heroes-quest.md
//! has the scope.
use super::{heroes_quest as q, hq};
use crate::world::{
    content::{
        self,
        desert::dt::{self, Chain},
    },
    dialogue::{FacialExpression as F, File, NodeHandle, Plugin, PluginBody, Result},
    dialogue_dsl::builder::{self, Builder, OptionsBuilder},
};

/// `NPCs.ACHIETTIES_796`.
pub const ACHIETTIES: i32 = 796;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.asgarnia.burthorpe.quest.heroesquest.AchiettiesDialogue",
    topic: "achietties-dialogue",
    live: true,
};

/// `AchiettiesDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(AchiettiesDialogue)
}

/// `AchiettiesDialogue`.
pub struct AchiettiesDialogue;
impl<H: content::Host> PluginBody<H> for AchiettiesDialogue {
    fn class_name(&self) -> &str {
        "AchiettiesDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![ACHIETTIES])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, AchiettiesDialogue).map(Some)
    }
    /// `openDialogue(player, AchiettiesDialogueFile(), npc)`, then true.
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let file = file::<H>()?;
        dt::open_file(host, this, file)?;
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// The four hints (`optionBuilder2`).
fn hints<H: content::Host>(menu: OptionsBuilder<H>) -> Result<()> {
    menu.option_playerl("Any hints on getting the thieves armband?")?
        .nl("I'm sure you have the relevant contacts to find out about that.")?
        .end()?;
    menu.option_playerl("Any hints on getting the feather?")?
        .nl("Not really - other than Entranan firebirds tend to live on Entrana.")?
        .end()?;
    menu.option_playerl("Any hints on getting the eel?")?
        .nl("Maybe go and find someone who knows a lot about fishing?")?
        .end()?;
    menu.option_playerl("I'll start looking for all those things then.")?
        .nl("Good luck with that.")?
        .end()
}

/// "It's tough. I've not done it yet." and the reminder, then the hints.
fn reminder<H: content::Host>(b: Builder<H>) -> Result<()> {
    hints(
        b.pl("It's tough. I've not done it yet.")?
            .nl("Remember, the items you need to enter are:")?
            .nl("An Entranan Firebirds' feather, A Master Thieves armband, and a cooked Lava Eel.")?
            .options()?,
    )
}

fn greeting<H: content::Host>(b: Builder<H>) -> Result<Builder<H>> {
    b.nl("Greetings. Welcome to the Heroes' Guild.")?
        .nl("How goes thy quest adventurer?")
}

/// `AchiettiesDialogueFile()`: `create(DialogueBuilder(this))`.
pub fn file<H: content::Host>() -> Result<File<H>> {
    builder::file("AchiettiesDialogueFile", |b: &mut Builder<H>| {
        let branch = hq::on_stages(b, &[0, 1]).branch(|host, player| hq::stage(host, player))?;
        let menu = branch
            .on_value(0)?
            .nlx(F::Friendly, "Greetings. Welcome to the Heroes' Guild.")?
            .nl("Only the greatest heroes of this land may gain entrance to this guild.")?
            .options()?;
        let applied = menu
            .option("I'm a hero, may I apply to join?")?
            .pl("I'm a hero. May I apply to join?")?
            .branch(|host, player| Ok(i32::from(hq::has_requirements(host, player)?)))?;
        applied
            .on_value(0)?
            .nl("You're a hero? I've never heard of YOU. You are required to possess at least 55 quest points to file an application.")?
            .nl("Additionally you must have completed the Shield of Arrav, Lost City, Merlin's Crystal and Dragon Slayer quests.")?
            .end()?;
        hints(
            applied
                .on_value(1)?
                .between_stage(|host, _, player, _, _| hq::advance(host, player, 0, 1))?
                .nl("Well you seem to meet our initial requirements, so you may now begin the tasks to earn membership in the Heroes' Guild.")?
                .nl("The three items required for entrance are: An Entranan Firebird feather, a Master Thieves' armband, and a cooked Lava Eel.")?
                .options()?,
        )?;
        menu.option_playerl("Good for the foremost heroes of the land.")?
            .nl("Yes. Yes it is.")?
            .end()?;
        reminder(greeting(branch.on_value(1)?)?)?;

        reminder(greeting(hq::on_stages(b, &[2, 3, 4]))?)?;

        let items = greeting(hq::on_stages(b, &[6]))?
            .branch(|host, player| Ok(i32::from(hq::all_items_in_inventory(host, player)?)))?;
        reminder(items.on_value(0)?)?;
        items
            .on_value(1)?
            .pl("I have all the required items.")?
            .nl("I see that you have. Well done. Now, to complete the quest, and gain entry to the Heroes' Guild in your final task all that you have to do is...")?
            .pl("W-what? What do you mean? There's MORE?")?
            .nl("I'm sorry, I was just having a little fun with you. Just a little Heroes' Guild humour there. What I really meant was")?
            .nl("Congratulations! You have completed the Heroes' Guild entry requirements! You will find the door now open for you! Enter, Hero! And take this reward!")?
            .end_with(|host, _, player| {
                if hq::all_items_in_inventory(host, player)? {
                    hq::remove(host, player, q::FIRE_FEATHER)?;
                    hq::remove(host, player, q::LAVA_EEL)?;
                    hq::remove(host, player, q::THIEVES_ARMBAND)?;
                    if hq::stage(host, player)? == 6 {
                        hq::finish(host, player)?;
                    }
                }
                Ok(())
            })?;

        // No `end()`: the chain stops at the line.
        hq::on_stages(b, &[100]).nl("Greetings. Welcome to the Heroes' Guild.")?;
        Ok(())
    })
}
