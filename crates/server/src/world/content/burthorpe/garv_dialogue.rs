//! `GarvDialogue` and the file it opens, `GarvDialogueFile`
//! (content/region/asgarnia/burthorpe/quest/heroesquest/GarvDialogue.kt). Garv (788), Scarface Pete's door guard:
//! private before stage 3; from 3 the player passes as Hartigen in black full helm, platebody and platelegs with the
//! I.D. papers (stage 4), or is turned away.
//!
//! Checked against fixtures/garv-dialogue (oracle/garv-dialogue), which compiles the class with the original HeroesQuest,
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

/// `Items.BLACK_FULL_HELM_1165`, `BLACK_PLATEBODY_1125`, `BLACK_PLATELEGS_1077`, `ID_PAPERS_1584`.
pub const BLACK_FULL_HELM: i32 = 1165;
pub const BLACK_PLATEBODY: i32 = 1125;
pub const BLACK_PLATELEGS: i32 = 1077;
pub const ID_PAPERS: i32 = 1584;

/// `NPCs.GARV_788`.
pub const NPC: i32 = 788;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.asgarnia.burthorpe.quest.heroesquest.GarvDialogue",
    topic: "garv-dialogue",
    live: true,
};

/// `GarvDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(GarvDialogue)
}

/// `GarvDialogue`.
pub struct GarvDialogue;
impl<H: content::Host> PluginBody<H> for GarvDialogue {
    fn class_name(&self) -> &str {
        "GarvDialogue"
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
        Plugin::new(host, player, GarvDialogue).map(Some)
    }
    /// `openDialogue(player, GarvDialogueFile(), npc)`, then true.
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let file = file::<H>()?;
        dt::open_file(host, this, file)?;
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// `GarvDialogueFile()`: `create(DialogueBuilder(this))`.
pub fn file<H: content::Host>() -> Result<File<H>> {
    builder::file("GarvDialogueFile", |b: &mut Builder<H>| {
        let menu = hq::on_stages(b, &[0, 1, 2])
            .nl("Hello. What do you want?")?
            .options()?;
        menu.option_playerl("Can I go in there?")?
            .nl("No. In there is private.")?
            .end()?;
        menu.option_playerl("I want for nothing!")?
            .nl("You're one of a very lucky few then.")?
            .end()?;

        let dressed = hq::on_stages(b, &[3, 4, 5, 6, 100])
            .nl("Hello. What do you want?")?
            .pl("Hi. I'm Hartigen. I've come to work here.")?
            .branch(|host, player| {
                for id in [BLACK_FULL_HELM, BLACK_PLATEBODY, BLACK_PLATELEGS] {
                    if !host.api_in_equipment(player, id, 1)? {
                        return Ok(0);
                    }
                }
                Ok(1)
            })?;
        let papers = dressed
            .on_value(1)?
            .nl("I assume you have your I.D. papers then?")?
            .branch(|host, player| hq::holds(host, player, ID_PAPERS))?;
        papers
            .on_value(1)?
            .nl("You'd better come in then, Grip will want to talk to you.")?
            .end_with(|host, _, player| hq::advance(host, player, 3, 4))?;
        papers
            .on_value(0)?
            .pl("Uh... Yeah. About that...I must have left them in my other suit of armour.")?
            .end()?;
        dressed
            .on_value(0)?
            .nl("Hartigen the Black Knight? I don't think so. He doesn't dress like that.")?
            .end()
    })
}
