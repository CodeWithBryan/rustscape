//! `TrobertDialogue` and the file it opens, `TrobertDialogueFile`
//! (content/region/asgarnia/burthorpe/quest/heroesquest/TrobertDialogue.kt). Trobert (1884), head of the Black Arm
//! Gang's Brimhaven hideout: the greeting (0, 1), Hartigen's I.D. papers for the volunteer (2: stage 3), the papers
//! again when lost (3 to 5), the greeting after (6, 100).
//!
//! Checked against fixtures/trobert-dialogue (oracle/trobert-dialogue), which compiles the class with the original HeroesQuest,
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

/// `Items.ID_PAPERS_1584`.
pub const ID_PAPERS: i32 = 1584;

/// `NPCs.TROBERT_1884`.
pub const NPC: i32 = 1884;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.asgarnia.burthorpe.quest.heroesquest.TrobertDialogue",
    topic: "trobert-dialogue",
    live: true,
};

/// `TrobertDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(TrobertDialogue)
}

/// `TrobertDialogue`.
pub struct TrobertDialogue;
impl<H: content::Host> PluginBody<H> for TrobertDialogue {
    fn class_name(&self) -> &str {
        "TrobertDialogue"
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
        Plugin::new(host, player, TrobertDialogue).map(Some)
    }
    /// `openDialogue(player, TrobertDialogueFile(), npc)`, then true.
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let file = file::<H>()?;
        dt::open_file(host, this, file)?;
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// `TrobertDialogueFile()`: `create(DialogueBuilder(this))`.
pub fn file<H: content::Host>() -> Result<File<H>> {
    builder::file("TrobertDialogueFile", |b: &mut Builder<H>| {
        hq::on_stages(b, &[0, 1])
            .nl("Welcome to our Brimhaven headquarters. I'm Trobert and I'm in charge here.")?
            .pl("Pleased to meet you.")?
            .nl("Likewise.")?
            .end()?;

        let menu = hq::on_stages(b, &[2])
            .nl("Welcome to our Brimhaven headquarters. I'm Trobert and I'm in charge here.")?
            .options()?;
        let continue_path = b.placeholder()?;
        menu.option("So can you help me get Scarface Pete's candlesticks?")?
            .goto(&continue_path)?;
        menu.option_playerl("Pleased to meet you.")?
            .nl("Likewise.")?
            .goto(&continue_path)?;
        let menu = continue_path
            .builder()?
            .pl("So can you help me get Scarface Pete's candlesticks?")?
            .nl("Well, we have made some progress there. We know that one of the only keys to Pete's treasure room is carried by Grip, the head guard, so we thought it might be good to get close to him somehow.")?
            .nl("Grip was taking on a new deputy called Hartigen, an Asgarnian Black Knight who was deserting the Black Knight Fortress and seeking new employment here on Brimhaven.")?
            .nl("We managed to waylay him on the journey here, and steal his I.D. papers. Now all we need is to find somebody willing to impersonate him and take the deputy role to get that key for us.")?
            .options()?;
        menu.option_playerl("I volunteer to undertake that mission!")?
            .nl("Good good. Well, here's the ID papers, take them and introduce yourself to the guards at Scarface Pete's mansion, we'll have that treasure in no time.")?
            .end_with(|host, _, player| {
                f::give(host, player, ID_PAPERS, 1)?;
                hq::advance(host, player, 2, 3)
            })?;
        menu.option_playerl("Well, good luck then.")?
            .nl("Someone will show up eventually.")?
            .end()?;

        let papers = hq::on_stages(b, &[3, 4, 5])
            .branch(|host, player| hq::holds(host, player, ID_PAPERS))?;
        papers
            .on_value(1)?
            .nl("How's it going?")?
            .pl("Fine, thanks.")?
            .end()?;
        papers
            .on_value(0)?
            .pl("I have lost Hartigen's ID papers.")?
            .nl("Well, that was careless of you, wasn't it? Fortunately for you, he had a spare. Take this one, but please try to be more careful with this one.")?
            .end_with(|host, _, player| f::give(host, player, ID_PAPERS, 1))?;

        hq::on_stages(b, &[6, 100])
            .nl("How's it going?")?
            .pl("Fine, thanks.")?
            .end()
    })
}
