//! `IceTrollDialogue` and the file it opens, `IceTrollDialogueFile`
//! (content/region/desert/quest/deserttreasure/IceTrollDialogue.kt). The ice
//! trolls (1935) on the way to the Diamond of Ice: one warning about the
//! icy wind, at any stage.
//!
//! Checked against fixtures/ice-troll-dialogue (oracle/ice-troll-dialogue);
//! docs/desert-treasure.md has the scope.
use super::dt::{self, Chain};
use crate::world::{
    content,
    dialogue::{FacialExpression as F, File, NodeHandle, Plugin, PluginBody, Result},
    dialogue_dsl::builder::{self, Builder},
};

/// `NPCs.ICE_TROLL_1935`.
pub const ICE_TROLL: i32 = 1935;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.desert.quest.deserttreasure.IceTrollDialogue",
    topic: "ice-troll-dialogue",
    live: true,
};

/// `IceTrollDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(IceTrollDialogue)
}

/// `IceTrollDialogue`.
pub struct IceTrollDialogue;
impl<H: content::Host> PluginBody<H> for IceTrollDialogue {
    fn class_name(&self) -> &str {
        "IceTrollDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![ICE_TROLL])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, IceTrollDialogue).map(Some)
    }
    /// `openDialogue(player!!, IceTrollDialogueFile(), npc)`, then false.
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let file = file::<H>()?;
        dt::open_file(host, this, file)?;
        Ok(false)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// `IceTrollDialogueFile()`: `create(DialogueBuilder(this))`.
pub fn file<H: content::Host>() -> Result<File<H>> {
    builder::file("IceTrollDialogueFile", |b: &mut Builder<H>| {
        let x = F::OldLaugh1;
        b.on_predicate(|_, _| Ok(true))
            .nx(x, &["Hur hur hur!", "Well look here, a puny fleshy human!"])?
            .nx(
                x,
                &[
                    "You should beware of the icy wind that runs through",
                    "this valley, it will bring a fleshy like you to a cold end",
                    "indeed!",
                ],
            )?
            .end()?;
        Ok(())
    })
}
