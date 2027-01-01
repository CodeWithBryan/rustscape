//! `AlfonseTheWaiterDialogue` and the file it opens, `AlfonseTheWaiterDialogueFile`
//! (content/region/asgarnia/burthorpe/quest/heroesquest/AlfonseTheWaiterDialogue.kt). Alfonse (793) at the Shrimp and
//! Parrot: his shop, the Phoenix password from stage 2 (stage 3) and the karambwan.
//!
//! Checked against fixtures/alfonse-the-waiter-dialogue (oracle/alfonse-the-waiter-dialogue), which compiles the class with the original HeroesQuest,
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

/// `NPCs.ALFONSE_THE_WAITER_793`.
pub const NPC: i32 = 793;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.asgarnia.burthorpe.quest.heroesquest.AlfonseTheWaiterDialogue",
    topic: "alfonse-the-waiter-dialogue",
    live: true,
};

/// `AlfonseTheWaiterDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(AlfonseTheWaiterDialogue)
}

/// `AlfonseTheWaiterDialogue`.
pub struct AlfonseTheWaiterDialogue;
impl<H: content::Host> PluginBody<H> for AlfonseTheWaiterDialogue {
    fn class_name(&self) -> &str {
        "AlfonseTheWaiterDialogue"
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
        Plugin::new(host, player, AlfonseTheWaiterDialogue).map(Some)
    }
    /// `openDialogue(player, AlfonseTheWaiterDialogueFile(), npc)`, then false.
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let file = file::<H>()?;
        dt::open_file(host, this, file)?;
        Ok(false)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// `AlfonseTheWaiterDialogueFile()`: `create(DialogueBuilder(this))`.
pub fn file<H: content::Host>() -> Result<File<H>> {
    builder::file("AlfonseTheWaiterDialogueFile", |b: &mut Builder<H>| {
        let menu = b
            .on_predicate(|_, _| Ok(true))
            .n(&[
                "Welcome to the Shrimp and Parrot.",
                "Would you like to order, sir?",
            ])?
            .options()?;
        menu.option_playerl("Yes please.")?
            .end_with(|host, df, player| {
                // `openNpcShop(player, npc!!.id)`.
                let npc = df.npc().ok_or(crate::world::dialogue::Error::Null)?;
                let id = crate::world::dialogue::Host::npc_id(host, &npc)?;
                host.api_open_npc_shop(player, id)?;
                Ok(())
            })?;
        menu.option_playerl("No thank you.")?.end()?;
        menu.option_if("Do you sell Gherkins?", |host, player| {
            Ok(hq::stage(host, player)? >= 2 && hq::is_phoenix(host, player)?)
        })?
        .pl("Do you sell Gherkins?")?
        .n(&[
            "Hmmmm Gherkins eh? Ask Charlie the cook, round the",
            "back. He may have some 'gherkins' for you!",
        ])?
        .linel("Alfonse winks at you.")?
        .end_with(|host, _, player| hq::advance(host, player, 2, 3))?;
        menu.option("Where do you get your Karambwan from?")?
            .n(&[
                "We buy directly off Lubufu, a local fisherman. He",
                "seems to have a monopoly over Karambwan sales.",
            ])?
            .end()
    })
}
