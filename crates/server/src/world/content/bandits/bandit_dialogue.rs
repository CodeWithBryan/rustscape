//! `BanditDialogue` and the file it opens, `BanditDialogueFile`
//! (content/region/desert/bandits/handlers/BanditDialogue.kt). The bandits
//! (1926) of the Bandit Camp: thanks once Desert Treasure is complete
//! (stage 100), one of five rebuffs (a Kotlin `(0..4).random()` draw) at
//! stages 1 to 15, else they send the player away.
//!
//! Checked against fixtures/bandit-dialogue (oracle/bandit-dialogue), which
//! compiles the file with the original DesertTreasure, Quest and
//! QuestRepository under the quest kit overlay; docs/desert-treasure.md has
//! the scope. The draw is chieftan_brundt's Kotlin random service.
use crate::world::content::desert::dt::{self, Chain};
use crate::world::{
    content::{self, rellekka::chieftan_brundt},
    dialogue::{File, NodeHandle, Plugin, PluginBody, Result},
    dialogue_dsl::builder::{self, Builder},
};

/// `NPCs.BANDIT_1926`.
pub const BANDIT: i32 = 1926;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.desert.bandits.handlers.BanditDialogue",
    topic: "bandit-dialogue",
    live: true,
};

/// `BanditDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(BanditDialogue)
}

/// `BanditDialogue`.
pub struct BanditDialogue;
impl<H: content::Host> PluginBody<H> for BanditDialogue {
    fn class_name(&self) -> &str {
        "BanditDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![BANDIT])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, BanditDialogue).map(Some)
    }
    /// `openDialogue(player!!, BanditDialogueFile(), npc)`, then false.
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let file = file::<H>()?;
        dt::open_file(host, this, file)?;
        Ok(false)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// `BanditDialogueFile()`: `create(DialogueBuilder(this))`.
pub fn file<H: content::Host>() -> Result<File<H>> {
    builder::file("BanditDialogueFile", |b: &mut Builder<H>| {
        dt::on_stages(b, &[100])
            .nl("So you're the one who freed Azzanadra from his prison? Thank you, kind @g[sir,lady]!")?
            .end()?;
        let branch = dt::on_stages(b, &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15])
            .nl("What do you want @g[lad,lass]?")?
            .pl("I'm here on an archaeological expedition for the Museum of Varrock. I believe there may be some interesting artefacts in the area.")?
            // `(0..4).random()`: Random.Default.nextInt(0, 5).
            .branch(|host, _| chieftan_brundt::Host::ft_kotlin_random(host, 0, 5))?;
        for (value, line) in [
            (
                0,
                "You are a crazy @g[man,woman]. The only thing you will find out here in the desert is your death.",
            ),
            (
                1,
                "I have no interest in the world that betrayed my people. Search where you will, you will find nothing.",
            ),
            (
                2,
                "The gods forsake us, and drove us to this place. Anything of worth has been long gone.",
            ),
            (
                3,
                "I'm sure there are many secrets buried beneath the sands here. The thing about this being a desert, is that they're likely to stay that way.",
            ),
            (
                4,
                "Do I look like I care who you are or where you came from?",
            ),
        ] {
            branch.on_value(value)?.nl(line)?.end()?;
        }
        b.on_predicate(|_, _| Ok(true))
            .nl("Get out of this village. You are not welcome here.")?
            .end()?;
        Ok(())
    })
}
