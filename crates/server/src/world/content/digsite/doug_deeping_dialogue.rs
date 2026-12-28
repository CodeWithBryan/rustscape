//! `DougDeepingDialogue` and the file it opens, `DougDeepingDialogueFile`
//! (content/region/misthalin/digsite/quest/thedigsite/DougDeepingDialogue.kt).
//! Doug Deeping (614) under the Dig Site: his small talk and the chest key
//! (709) for the blocked shaft's chest.
//!
//! Checked against fixtures/doug-deeping-dialogue
//! (oracle/doug-deeping-dialogue); docs/the-dig-site.md has the scope.
use crate::world::{
    content::{
        self,
        desert::dt::{self, Chain},
        digsite::ds,
    },
    dialogue::{FacialExpression as F, File, NodeHandle, Plugin, PluginBody, Result},
    dialogue_dsl::builder::{self, Builder},
};
/// `Items.CHEST_KEY_709`.
pub const CHEST_KEY: i32 = 709;
/// The NPC ids `getIds()` answers.
pub const DOUG: [i32; 1] = [614];

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.digsite.quest.thedigsite.DougDeepingDialogue",
    topic: "doug-deeping-dialogue",
    live: true,
};

/// `DougDeepingDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(DougDeepingDialogue)
}

/// `DougDeepingDialogue`.
pub struct DougDeepingDialogue;
impl<H: content::Host> PluginBody<H> for DougDeepingDialogue {
    fn class_name(&self) -> &str {
        "DougDeepingDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(DOUG.to_vec())
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, DougDeepingDialogue).map(Some)
    }
    /// `openDialogue(player, DougDeepingDialogueFile(), npc)`, then true.
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let file = file::<H>()?;
        dt::open_file(host, this, file)?;
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// `DougDeepingDialogueFile()`: `create(DialogueBuilder(this))`.
pub fn file<H: content::Host>() -> Result<File<H>> {
    builder::file("DougDeepingDialogueFile", |b: &mut Builder<H>| {
        let menu = b
            .on_predicate(|_, _| Ok(true))
            .plx(F::Friendly, "Hello.")?
            .nlx(
                F::Friendly,
                "Well, well... I have a visitor. What are you doing here?",
            )?
            .options()?;
        let inner = menu
            .option_playerl("I have been invited to research here ")?
            .nlx(
                F::Friendly,
                "Indeed, you must be someone special to be allowed down here.",
            )?
            .options()?;
        inner
            .option_playerl("Do you know where to find a specimen jar?")?
            .nl("Hmmm, let me think... Nope, can't help you there, I'm afraid. Try asking at the Exam Centre.")?
            .end()?;
        inner
            .option_playerl("I have things to do...")?
            .nl("Of course, don't let me keep you.")?
            .end()?;
        menu.option_playerl("I'm not really sure.")?
            .nl("A miner without a clue - how funny!")?
            .end()?;
        menu.option_playerl("I'm here to get rich, rich, rich!")?
            .nl("Oh, well, don't forget that wealth and riches aren't everything.")?
            .end()?;
        let branch = menu
            .option_playerl("How could I move a large pile of rocks?")?
            .nl("There used to be this chap that worked in the other shaft. He was working on an explosive chemical mixture to be used for clearing blocked areas underground.")?
            .nl("He left in a hurry one day. Apparently, something in the shaft scared him to death, but he didn't say what.")?
            .plx(F::Friendly, "Oh?")?
            .nlx(F::Friendly, "Rumour has it he'd been writing a book on his chemical mixture. I'm not sure what was in it, but he left in such a hurry, he probably left something behind in the other dig shaft.")?
            .nl("In fact, I still have a chest key he gave me to look after - perhaps it's more useful to you.")?
            .branch(|host, p| {
                if ds::held(host, p, CHEST_KEY)? {
                    Ok(0)
                } else {
                    ds::give(host, p, CHEST_KEY)?;
                    Ok(1)
                }
            })?;
        branch
            .on_value(0)?
            .pl("It's okay, I already have one.")?
            .end()?;
        branch
            .on_value(1)?
            .iteml(CHEST_KEY, "Doug hands you a key.")?
            .end()?;

        Ok(())
    })
}
