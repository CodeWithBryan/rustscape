//! `GripDialogue` and the file it opens, `GripDialogueFile`
//! (content/region/asgarnia/burthorpe/quest/heroesquest/GripDialogue.kt). Grip (792), Scarface Pete's head guard: the
//! new deputy's I.D. papers taken (`griptookpapers`), then the topics: the treasure room, the duties (once:
//! `gripsaidduties`), the room, and once told the duties the miscellaneous key.
//!
//! Checked against fixtures/grip-dialogue (oracle/grip-dialogue), which compiles the class with the original HeroesQuest,
//! ShieldofArrav, Quest and QuestRepository under the quest kit overlay; docs/heroes-quest.md has the scope.
use super::{heroes_quest as q, hq};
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

/// `Items.ID_PAPERS_1584`, `MISCELLANEOUS_KEY_1586`.
pub const ID_PAPERS: i32 = 1584;
pub const MISCELLANEOUS_KEY: i32 = 1586;

/// `NPCs.GRIP_792`.
pub const NPC: i32 = 792;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.asgarnia.burthorpe.quest.heroesquest.GripDialogue",
    topic: "grip-dialogue",
    live: true,
};

/// `GripDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(GripDialogue)
}

/// `GripDialogue`.
pub struct GripDialogue;
impl<H: content::Host> PluginBody<H> for GripDialogue {
    fn class_name(&self) -> &str {
        "GripDialogue"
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
        Plugin::new(host, player, GripDialogue).map(Some)
    }
    /// `openDialogue(player, GripDialogueFile(), npc)`, then true.
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let file = file::<H>()?;
        dt::open_file(host, this, file)?;
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// `GripDialogueFile()`: `create(DialogueBuilder(this))`.
pub fn file<H: content::Host>() -> Result<File<H>> {
    builder::file("GripDialogueFile", |b: &mut Builder<H>| {
        let took = b.on_predicate(|_, _| Ok(true)).branch(|host, player| {
            Ok(i32::from(hq::attr(host, player, q::ATTR_GRIP_TOOK_PAPERS)?))
        })?;
        let continue_path = b.placeholder()?;
        took.on_value(1)?.goto(&continue_path)?;
        let papers = took
            .on_value(0)?
            .pl("Hi there. I am Hartigen, reporting for duty as your new deputy sir!")?
            .nl("Ah good, at last. You took your time getting here! Now let me see...")?
            .nl("I'll get your hours and duty roster sorted out in a while. Oh, and do you have your I.D. papers with you? Internal security is almost as important as external security for a guard.")?
            .branch(|host, player| hq::holds(host, player, ID_PAPERS))?;
        let continue_path2 = b.placeholder()?;
        papers
            .on_value(1)?
            .pl("Right here sir!")?
            .linel("You hand the ID papers over to Grip.")?
            .between_stage(|host, _, player, _, _| {
                if hq::remove(host, player, ID_PAPERS)? {
                    hq::set_attr(host, player, q::ATTR_GRIP_TOOK_PAPERS)?;
                }
                Ok(())
            })?
            .goto(&continue_path2)?;
        papers
            .on_value(0)?
            .pl("Oh, dear. I don't have that with me any more.")?
            .nl("Well, that's no good! Go get them immediately, then report back for duty.")?
            .end()?;
        continue_path2.builder()?.goto(&continue_path)?;
        let menu = continue_path.builder()?.options()?;
        let return_join = b.placeholder()?;
        menu.option_playerl("So can I please guard the treasure room please?")?
            .nl("Well, I might post you outside it sometimes. I prefer to be the only one allowed inside however.")?
            .nl("There's some pretty valuable artefacts in there! Those keys stay ONLY with the head guard and Scarface Pete.")?
            .goto(&return_join)?;
        menu.option_if("So what do my duties involve?", |host, player| {
            Ok(!hq::attr(host, player, q::ATTR_GRIP_SAID_DUTIES)?)
        })?
        .between_stage(|host, _, player, _, _| hq::set_attr(host, player, q::ATTR_GRIP_SAID_DUTIES))?
        .pl("So what do my duties involve?")?
        .nl("You'll have various guard related duties on various shifts. I'll assign specific duties as they are required as and when they become necessary. Just so you know, if anything happens to me")?
        .nl("you'll need to take over as head guard here. You'll find important keys to the treasure room and Pete's quarters inside my jacket - although I doubt anything bad's going to happen to")?
        .nl("me anytime soon!")?
        .linel("Grip laughs to himself at the thought.")?
        .goto(&return_join)?;
        menu.option_playerl("Well, I'd better sort my new room out.")?
            .nl("Yeah, I'll give you time to settle in. Better get a good night's sleep, I expect you to report for duty at oh five hundred hours tomorrow on the dot!")?
            .end()?;
        let key = menu
            .option_if("Anything I can do now?", |host, player| {
                hq::attr(host, player, q::ATTR_GRIP_SAID_DUTIES)
            })?
            .pl("Anything I can do now?")?
            .branch(|host, player| hq::holds(host, player, MISCELLANEOUS_KEY))?;
        key.on_value(1)?
            .nl("Can't think of anything right now.")?
            .end()?;
        key.on_value(0)?
            .nl("Hmm. Well, you could find out what this key opens for me. Apparently it's for something in this building, but for the life of me I can't find what.")?
            .linel("Grip hands you a key.")?
            .end_with(|host, _, player| f::give(host, player, MISCELLANEOUS_KEY, 1))?;
        return_join.builder()?;
        Ok(())
    })
}
