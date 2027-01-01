//! `GerrantDialogue` and the file it opens, `GerrantDialogueFile`
//! (content/region/asgarnia/burthorpe/quest/heroesquest/GerrantDialogue.kt). Gerrant (558) of Port Sarim's fishing
//! shop: the shop, and from Heroes' Quest's stage 1 the lava eel (the blamish slime given when not held).
//!
//! Checked against fixtures/gerrant-dialogue (oracle/gerrant-dialogue), which compiles the class with the original HeroesQuest,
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

/// `Items.BLAMISH_SNAIL_SLIME_1581`.
pub const BLAMISH_SNAIL_SLIME: i32 = 1581;

/// `NPCs.GERRANT_558`.
pub const NPC: i32 = 558;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.asgarnia.burthorpe.quest.heroesquest.GerrantDialogue",
    topic: "gerrant-dialogue",
    live: true,
};

/// `GerrantDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(GerrantDialogue)
}

/// `GerrantDialogue`.
pub struct GerrantDialogue;
impl<H: content::Host> PluginBody<H> for GerrantDialogue {
    fn class_name(&self) -> &str {
        "GerrantDialogue"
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
        Plugin::new(host, player, GerrantDialogue).map(Some)
    }
    /// `openDialogue(player, GerrantDialogueFile(), npc)`, then false.
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let file = file::<H>()?;
        dt::open_file(host, this, file)?;
        Ok(false)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// `GerrantDialogueFile()`: `create(DialogueBuilder(this))`.
pub fn file<H: content::Host>() -> Result<File<H>> {
    builder::file("GerrantDialogueFile", |b: &mut Builder<H>| {
        let menu = b
            .on_predicate(|_, _| Ok(true))
            .nx(
                F::Happy,
                &[
                    "Welcome! You can buy fishing equipment at my store.",
                    "We'll also buy anything you catch off you.",
                ],
            )?
            .options()?;
        menu.option_playerl("Let's see what you've got then.")?
            .end_with(|host, df, player| {
                // `openNpcShop(player, npc!!.id)`.
                let npc = df.npc().ok_or(crate::world::dialogue::Error::Null)?;
                let id = crate::world::dialogue::Host::npc_id(host, &npc)?;
                host.api_open_npc_shop(player, id)?;
                Ok(())
            })?;
        menu.option_playerl("Sorry, I'm not interested.")?.end()?;
        let slime = menu
            .option_if("I want to find out how to catch a lava eel.", |host, player| {
                Ok(hq::stage(host, player)? >= 1)
            })?
            .pl("I want to find out how to catch a lava eel.")?
            .nl("Lava eels, eh? That's a tricky one, that is. You'll need a lava-proof fishing rod. The method for making this would be to take an ordinary fishing rod, and then cover it with fire-proof blamish oil.")?
            .branch(|host, player| hq::holds(host, player, BLAMISH_SNAIL_SLIME))?;
        slime
            .on_value(1)?
            .nl("Of course, you knew that already.")?
            .pl("So where can I fish lava eels?")?
            .nl("Taverley dungeon or the lava maze in the Wilderness.")?
            .end()?;
        slime
            .on_value(0)?
            .nl("You know... thinking about it... I may have a jar of blamish slime around here somewhere. Now where did I put it?")?
            .linel("Gerrant searches around a bit.")?
            .between_stage(|host, _, player, _, _| f::give(host, player, BLAMISH_SNAIL_SLIME, 1))?
            .nl("Aha! Here it is! Take this slime, mix it with some Harralander and water and you'll have the blamish oil you need to treat your fishing rod.")?
            .end()
    })
}
