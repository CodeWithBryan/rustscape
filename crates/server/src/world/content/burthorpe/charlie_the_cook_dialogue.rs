//! `CharlieTheCookDialogue` and the file it opens, `CharlieTheCookDialogueFile`
//! (content/region/asgarnia/burthorpe/quest/heroesquest/CharlieTheCookDialogue.kt). Charlie (794) in the Shrimp and
//! Parrot's kitchen: a Phoenix member from stage 3 hears of the secret door to Scarface Pete's mansion (stage 4);
//! anyone else is thrown out.
//!
//! Checked against fixtures/charlie-the-cook-dialogue (oracle/charlie-the-cook-dialogue), which compiles the class with the original HeroesQuest,
//! ShieldofArrav, Quest and QuestRepository under the quest kit overlay; docs/heroes-quest.md has the scope.
use super::hq;
#[allow(unused_imports)]
use crate::world::{
    content::{
        self,
        burthorpe::files as f,
        desert::dt::{self, Chain},
    },
    dialogue::{FacialExpression as F, File, NodeHandle, Plugin, PluginBody, Result},
    dialogue_dsl::builder::{self, Builder},
};

/// `NPCs.CHARLIE_THE_COOK_794`.
pub const NPC: i32 = 794;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.asgarnia.burthorpe.quest.heroesquest.CharlieTheCookDialogue",
    topic: "charlie-the-cook-dialogue",
    live: true,
};

/// `CharlieTheCookDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(CharlieTheCookDialogue)
}

/// `CharlieTheCookDialogue`.
pub struct CharlieTheCookDialogue;
impl<H: content::Host> PluginBody<H> for CharlieTheCookDialogue {
    fn class_name(&self) -> &str {
        "CharlieTheCookDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![NPC])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, CharlieTheCookDialogue).map(Some)
    }
    /// `openDialogue(player, CharlieTheCookDialogueFile(), npc)`, then false.
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let file = file::<H>()?;
        dt::open_file(host, this, file)?;
        Ok(false)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// `CharlieTheCookDialogueFile()`: `create(DialogueBuilder(this))`.
pub fn file<H: content::Host>() -> Result<File<H>> {
    builder::file("CharlieTheCookDialogueFile", |b: &mut Builder<H>| {
        let menu = b
            .on_predicate(|_, _| Ok(true))
            .nx(F::Angry, &["Hey! What are you doing back here?"])?
            .options()?;
        let continue_path = b.placeholder()?;
        let phoenix = |host: &mut H, player: &NodeHandle| -> Result<bool> {
            Ok(hq::stage(host, player)? >= 3 && hq::is_phoenix(host, player)?)
        };
        menu.option_if("I'm looking for a gherkin...", phoenix)?
            .pl("I'm looking for a gherkin...")?
            .goto(&continue_path)?;
        menu.option_if("I'm a fellow member of the Phoenix Gang.", phoenix)?
            .pl("I'm a fellow member of the Phoenix Gang.")?
            .goto(&continue_path)?;
        menu.option_playerl("Just exploring.")?
            .nlx(F::Angry, "Well, get out! This kitchen isn't for exploring. It's a private establishment! It's out of bounds to customers!")?
            .end()?;
        let menu = continue_path
            .builder()?
            .nl(
                "Ah, a fellow Phoenix! So, tell me compadre... What brings you to sunny Brimhaven?",
            )?
            .options()?;
        menu.option_playerl("Sun, sand, and the fresh sea air!")?
            .pl("Sun, sand, and the fresh sea air!")?
            .nl("Well, can't say I blame you, compadre. I used to be a city boy myself, but have to admit it's a lot nicer living here nowadays. Brimhaven's certainly good for it.")?
            .pl("I also want to steal Scarface Pete's candlesticks.")?
            .nl("Ah yes, of course. The candlesticks. Well, I have to be honest with you, compadre, we haven't made much progress in that task ourselves so far.")?
            .nl("We can however offer a little assistance. Setting up this restaurant was the start of things; we have a secret door out the back of here that leads through the back of Cap'n Arnav's garden.")?
            .nl("Now, at the other side of Cap'n Arnav's garden, is an old side entrance to Scarface Pete's mansion. It seems to have been blocked off from the rest of the mansion some years ago and we can't seem to find a way through.")?
            .nl("We're positive this is the key to entering the house undetected, however, and I promise to let you know if we find anything there.")?
            .pl("Mind if I check it out for myself?")?
            .nl("Not at all! The more minds we have working on the problem, the quicker we get that loot!")?
            .end_with(|host, _, player| hq::advance(host, player, 3, 4))?;
        menu.option_playerl("I want to steal Scarface Pete's candlesticks.")?
            .nl("Ah yes, of course. The candlesticks. Well, I have to be honest with you, compadre, we haven't made much progress in that task ourselves so far.")?
            .nl("We can however offer a little assistance. Setting up this restaurant was the start of things; we have a secret door out the back of here that leads through the back of Cap'n Arnav's garden.")?
            .nl("Now, at the other side of Cap'n Arnav's garden, is an old side entrance to Scarface Pete's mansion. It seems to have been blocked off from the rest of the mansion some years ago and we can't seem to find a way through.")?
            .nl("We're positive this is the key to entering the house undetected, however, and I promise to let you know if we find anything there.")?
            .pl("Mind if I check it out for myself?")?
            .nl("Not at all! The more minds we have working on the problem, the quicker we get that loot!")?
            .end_with(|host, _, player| hq::advance(host, player, 3, 4))?;
        Ok(())
    })
}
