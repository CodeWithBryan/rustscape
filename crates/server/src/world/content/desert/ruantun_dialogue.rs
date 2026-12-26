//! `RuantunDialogue` and the file it opens, `RuantunDialogueFile`
//! (content/region/desert/quest/deserttreasure/RuantunDialogue.kt). Ruantun
//! (1916), Count Draynor's old assistant in the Draynor sewers: before stage
//! 9 three questions; from stage 9 he turns a silver bar into the silver pot
//! (4658) Malak asked for, or tells the player to bring one.
//!
//! Checked against fixtures/ruantun-dialogue (oracle/ruantun-dialogue),
//! which compiles the class with the original DesertTreasure, Quest and
//! QuestRepository under the quest kit's overlay; docs/desert-treasure.md
//! has the scope.
use super::dt::{self, Chain};
use crate::world::{
    content::{self, burthorpe::files as f},
    dialogue::{FacialExpression as F, File, NodeHandle, Plugin, PluginBody, Result},
    dialogue_dsl::builder::{self, Builder},
};

/// `NPCs.RUANTUN_1916`.
pub const RUANTUN: i32 = 1916;
/// `Items.SILVER_BAR_2355`.
pub const SILVER_BAR: i32 = 2355;
/// `Items.SILVER_POT_4658`.
pub const SILVER_POT: i32 = 4658;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.desert.quest.deserttreasure.RuantunDialogue",
    topic: "ruantun-dialogue",
    live: true,
};

/// `RuantunDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(RuantunDialogue)
}

/// `RuantunDialogue`.
pub struct RuantunDialogue;
impl<H: content::Host> PluginBody<H> for RuantunDialogue {
    fn class_name(&self) -> &str {
        "RuantunDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![RUANTUN])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, RuantunDialogue).map(Some)
    }
    /// `openDialogue(player!!, RuantunDialogueFile(), npc)`, then false.
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let file = file::<H>()?;
        dt::open_file(host, this, file)?;
        Ok(false)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// `RuantunDialogueFile()`: `create(DialogueBuilder(this))`.
pub fn file<H: content::Host>() -> Result<File<H>> {
    builder::file("RuantunDialogueFile", |b: &mut Builder<H>| {
        let old = F::OldNormal;
        let menu = dt::on_stages(b, &[0, 1, 2, 3, 4, 5, 6, 7, 8])
            .pl("Hello.")?
            .nlx(old, "You ssshould not be down here...")?
            .options()?;
        menu.option("Who are you?")?
            .pl("Who are you?")?
            .nlx(
                old,
                "My name isss unimportant... I live only to ssserve my massster.",
            )?
            .pl("Um... Okay then.")?
            .end()?;
        menu.option("Why are you down here?")?
            .pl("Why are you down here?")?
            .nlx(old, "Thisss isss where I belong... Beingsss sssuch as myssself cannot abide in the light... It is in the darknesss where we find our homesss...")?
            .pl("Uh... Okay then.")?
            .end()?;
        menu.option("Can I use your anvil?")?
            .pl("Can I use your anvil?")?
            .nlx(
                old,
                "Of courssse you may... I have very little ussse for it nowadaysss...",
            )?
            .pl("Uh... Thanks, I guess.")?
            .end()?;

        let branch = dt::on_stages(b, &[9, 10, 100])
            .pl("Hello.")?
            .nlx(old, "You sshould not be down here...")?
            .pl("Are you an assistant to Count Draynor?")?
            .nx(
                old,
                &["I usssed to have that honour...", "Why do you ssseek me?"],
            )?
            .branch(|host, player| Ok(i32::from(f::held(host, player, SILVER_BAR, 1)?)))?;
        branch
            .on_value(1)?
            .pl("I have a silver bar with me, I was wondering if you could make it into a 'sacrificial offering pot' for me?")?
            .between_stage(|host, _, player, _, _| {
                if content::Services::api_remove_item(
                    host,
                    player,
                    content::ItemArg::Id(SILVER_BAR),
                    content::ApiContainer::Inventory,
                )? {
                    f::give(host, player, SILVER_POT, 1)?;
                }
                Ok(())
            })?
            .nx(old, &["Yesss, of courssse...", "There you are, put it to good usssse..."])?
            .end()?;
        branch
            .on_value(0)?
            .pl("I understand that you can make me a 'sacrificial offering pot' if I bring you a bar of silver?")?
            .nlx(old, "And where did you hear thisss?")?
            .pl("It was from Malak in Canifis.")?
            .nx(old, &["Ah, I sssee...", "Yesss, I know how to make sssuch an item...", "It has been many yearsss sssince I have needed to however..."])?
            .nlx(old, "It is not my wisssh to quessstion your desssire for sssuch an item, I wasss merely sssurprisssed that one sssuch as you would make sssuch a requessst...")?
            .nlx(old, "I will happily make you thisss pot, but you mussst bring me a bar of sssilver... Alasss, I can no longer collect my own ingredientsss, and mussst remain here...")?
            .end()?;
        Ok(())
    })
}
