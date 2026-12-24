//! `DSChestDialogue` (content/region/misthalin/varrock/quest/dragonslayer/DSChestDialogue.java).
//! The inscription on the Dwarven Mine's secret chest (dialogue key
//! 3802875): four pages, then the magic map piece (1537) shown and added
//! (dropped for the player when the inventory is full). The only opener is
//! DragonSlayerPlugin's chest (2587, not ported: docs/dragon-slayer.md), so
//! live the dialogue is registered but nothing opens it.
//!
//! Checked against fixtures/dschest-dialogue (oracle/dschest-dialogue).
use crate::world::{
    content::{
        self, Container, taverley::pikkupstix_dialogue, varrock::dragon_slayer::MAGIC_PIECE,
    },
    dialogue::{Arg, Error, NodeHandle, Plugin, PluginBody, Result},
};

/// `getIds()`: the dialogue key DragonSlayerPlugin opens.
pub const KEY: i32 = 3802875;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.varrock.quest.dragonslayer.DSChestDialogue",
    topic: "dschest-dialogue",
    live: true,
};
/// The scanned class whose `newInstance` registers [`PORT`]'s class
/// (ClassScanner.definePlugin): DragonSlayer's `definePlugins(...)`.
pub const DEFINED_BY: &str = "content.region.misthalin.varrock.quest.dragonslayer.DragonSlayer";

/// `DSChestDialogue`, the registered prototype.
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(DSChestDialogue)
}

/// `interpreter.sendDialogue(lines...)`.
fn message<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.send_dialogue(host, Some(&content::java_plugin::lines(l)))?;
    Ok(())
}

/// `DSChestDialogue`.
pub struct DSChestDialogue;

impl<H: content::Host> PluginBody<H> for DSChestDialogue {
    fn class_name(&self) -> &str {
        "DSChestDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![KEY])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, DSChestDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, _: &[Arg<H>]) -> Result<bool> {
        message(
            host,
            this,
            &["As you open the chest, you notice an inscription on the lid:"],
        )?;
        this.set_stage(0);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        match this.stage() {
            0 => {
                let l = [
                    "Here I rest the map to my beloved home. To whoever finds it, I beg",
                    "of you, let it be. I was honour-bound not to destroy the map piece,",
                    "but I have used all my magical skill to keep it from being recovered.",
                ];
                message(host, this, &l)?;
                this.set_stage(1);
            }
            1 => {
                let l = [
                    "This map leads to the lair of the beast that destroyed my home,",
                    "devoured my family, and burned to a cinder all that I love. But",
                    "revenge would not benefit me now, and to disturb this beast is to risk",
                    "bringing its wrath down upon another land.",
                ];
                message(host, this, &l)?;
                this.set_stage(2);
            }
            2 => {
                let l = [
                    "I cannot stop you from taking this map piece now, but think on this:",
                    "if you can slay the Dragon of Crandor, you are a greater hero than",
                    "my land ever produced. There is no shame in backing out now.",
                ];
                message(host, this, &l)?;
                this.set_stage(3);
            }
            3 => {
                let interpreter = this.interpreter().ok_or(Error::Null)?;
                let l = content::java_plugin::lines(&["You find a map piece in the chest."]);
                interpreter.send_item_message_id(host, MAGIC_PIECE, &l)?;
                this.set_stage(4);
            }
            4 => {
                let p = this.player().ok_or(Error::Null)?;
                let piece = content::lumbridge::tutors::Host::constant_item(host, MAGIC_PIECE, 1)?;
                if !content::Services::container_add(host, &p, Container::Inventory, &piece)? {
                    pikkupstix_dialogue::Host::ground_create_player(host, &p, &piece)?;
                }
                this.end(host)?;
            }
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
