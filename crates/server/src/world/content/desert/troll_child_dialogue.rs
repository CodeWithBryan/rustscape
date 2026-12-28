//! `TrollChildDialogue` and the file it opens, `TrollChildDialogueFile`
//! (content/region/desert/quest/deserttreasure/TrollChildDialogue.kt). The
//! troll child (1932) by the ice gate: crying before stage 9 and at ice
//! sub-stage 0 (a cake stops it: DiamondOfIceListeners, sub-stage 1); at 1
//! the story of the bad man and the deal (agreeing sets 2); 2 to 4 asks
//! after the parents; 100 thanks the player, or gives the Diamond of Ice
//! back when it is not held.
//!
//! Checked against fixtures/troll-child-dialogue (oracle/troll-child-dialogue),
//! which compiles the class with the original DesertTreasure, Quest and
//! QuestRepository under the quest kit overlay; docs/desert-treasure.md has
//! the scope.
use super::{
    desert_treasure::ATTR_ICE_STAGE as ICE,
    dt::{self, Chain},
};
use crate::world::{
    content::{self, burthorpe::files as f},
    dialogue::{FacialExpression as F, File, NodeHandle, Plugin, PluginBody, Result},
    dialogue_dsl::builder::{self, Builder},
};

/// `NPCs.BANDIT_1932` (the source's id: the troll child's, 1932, under the
/// wrong constant name; 1933 and 1934 are its varbit-controlled forms).
pub const TROLL_CHILD: i32 = 1932;
/// `Items.ICE_DIAMOND_4671`.
pub const ICE_DIAMOND: i32 = 4671;

fn hello<H: content::Host>(b: Builder<H>) -> Result<Builder<H>> {
    b.pl("Hello there.")
}

/// `dialogueHaveYouFreedThem`.
fn not_yet<H: content::Host>(b: Builder<H>) -> Result<()> {
    b.nlx(F::OldSad, "You didn't free my mommy and daddy yet?")?
        .p(&["Not yet..."])?
        .nx(
            F::OldSad,
            &["Please try harder!", "I love my mommy and daddy!"],
        )?
        .end()
}

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.desert.quest.deserttreasure.TrollChildDialogue",
    topic: "troll-child-dialogue",
    live: true,
};

/// `TrollChildDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(TrollChildDialogue)
}

/// `TrollChildDialogue`.
pub struct TrollChildDialogue;
impl<H: content::Host> PluginBody<H> for TrollChildDialogue {
    fn class_name(&self) -> &str {
        "TrollChildDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![TROLL_CHILD])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, TrollChildDialogue).map(Some)
    }
    /// `openDialogue(player!!, TrollChildDialogueFile(), npc)`, then false.
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let file = file::<H>()?;
        dt::open_file(host, this, file)?;
        Ok(false)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// `TrollChildDialogueFile()`: `create(DialogueBuilder(this))`.
pub fn file<H: content::Host>() -> Result<File<H>> {
    builder::file("TrollChildDialogueFile", |b: &mut Builder<H>| {
        let cry = F::OldNearlyCrying;
        hello(dt::on_stages(b, &[0, 1, 2, 3, 4, 5, 6, 7, 8]))?
            .l(&[
                "The troll child is crying to itself.",
                "It is ignoring you completely.",
            ])?
            .end()?;

        let branch =
            dt::on_stages(b, &[9]).branch(|host, player| dt::sub_stage(host, player, ICE))?;
        hello(branch.on_value(0)?)?
            .nlx(cry, "Waaaaaaa!")?
            .l(&[
                "This troll seems very upset about something.",
                "Maybe some sweet food would take his mind off things?",
            ])?
            .end()?;
        let menu = hello(branch.on_value(1)?)?
            .nx(F::OldSad, &["-sniff-", "H-hello there."])?
            .pl("Why so sad, little troll?")?
            .nx(cry, &["It was the bad man!", "He hurt my mommy and daddy!", "He made them all freezey!"])?
            .pl("Bad man...?")?
            .nlx(cry, "He said it was because they stole his diamond! But they never did! They found it, and didn't know who it belonged to!")?
            .nlx(cry, "My mommy always told me stealing is wrong, they would never steal from someone!")?
            .nlx(cry, "Then he did some wavey hand thing and my mommy and daddy got frozified!")?
            .pl("A diamond you say? Listen, I think I might be able to help your parents, but I need that Diamond in return.")?
            .nlx(cry, "-sniff- I don't think they really wanted it anyway, they would have given it back to the bad man if he'd asked before freezifying them...")?
            .nlx(cry, "I give you my promise mister that if you unfreeze my mommy and daddy, you can have the stupid diamond.")?
            .nlx(cry, "Do we have a deal?")?
            .options()?;
        menu.option("Yes")?
            .pl("Absolutely. Don't worry kid, I'll get your parents back to you safe and sound.")?
            .end_with(|host, _, player| {
                if dt::sub_stage(host, player, ICE)? == 1 {
                    dt::set_sub_stage(host, player, ICE, 2)?;
                }
                Ok(())
            })?;
        menu.option("No")?
            .pl("Sorry, I can't make any promises about that, and I don't think I have the time to waste trying to defrost some stupid ice trolls.")?
            .nlx(cry, "Waaaaaaa!")?
            .end()?;
        for value in [2, 3, 4] {
            not_yet(branch.on_value(value)?)?;
        }
        let lost = branch
            .on_value(100)?
            .branch(|host, player| Ok(i32::from(!f::held(host, player, ICE_DIAMOND, 1)?)))?;
        lost.on_value(1)?
            .pl("I lost that diamond of Ice you gave me...")?
            .nlx(F::OldCalmTalk1, "That's okay, it blew back on an icy wind... It's almost like it wants to stay here! Here, take it back, you've earned it.")?
            .end_with(|host, _, player| f::give(host, player, ICE_DIAMOND, 1))?;
        lost.on_value(0)?
            .nx(
                F::OldCalmTalk1,
                &[
                    "Thanks for all of your help!",
                    "I'm surprised you managed to survive the blizzard,",
                    "being a thin skinned fleshy and all!",
                ],
            )?
            .p(&["What can I say?", "I'm a lot tougher than I look."])?
            .end()?;
        Ok(())
    })
}
