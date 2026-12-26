//! `HighPriestEntranaDialogue`
//! (content/region/misc/entrana/dialogue/HighPriestEntranaDialogue.kt). The
//! High Priest of Entrana (216): he welcomes the player and tells of the
//! island, or, when the player holds one of Desert Treasure's silver pots
//! (4658, 4660, 4662, 4664, 4666), blesses the first held into its blessed
//! pot (4659, 4661, 4663, 4665, 4667).
//!
//! Checked against fixtures/high-priest-entrana-dialogue
//! (oracle/high-priest-entrana-dialogue); docs/desert-treasure.md has the
//! scope. Its calls are the shared ContentAPI services (`inInventory`,
//! `removeItem(player, id)`, `addItemOrDrop`).
use crate::world::{
    content::{self, ApiContainer, ItemArg},
    dialogue::{
        self as d, END_DIALOGUE, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result,
        START_DIALOGUE, text,
    },
};

/// `NPCs.HIGH_PRIEST_216`.
pub const HIGH_PRIEST: i32 = 216;
/// (`Items.SILVER_POT_*`, the `Items.BLESSED_POT_*` it becomes), in the
/// source's order.
pub const POTS: [(i32, i32); 5] = [
    (4658, 4659),
    (4660, 4661),
    (4662, 4663),
    (4664, 4665),
    (4666, 4667),
];

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misc.entrana.dialogue.HighPriestEntranaDialogue",
    topic: "high-priest-entrana-dialogue",
    live: true,
};

/// `HighPriestEntranaDialogue`, the registered prototype (ClassScanner: `HighPriestEntranaDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(HighPriestEntranaDialogue)
}

fn npcl<H: content::Host>(host: &mut H, this: &Plugin<H>, m: &str) -> Result<()> {
    this.npcl(host, Some(F::Friendly), Some(&text(m)))?;
    Ok(())
}

/// `HighPriestEntranaDialogue`.
pub struct HighPriestEntranaDialogue;
impl<H: content::Host> PluginBody<H> for HighPriestEntranaDialogue {
    fn class_name(&self) -> &str {
        "HighPriestEntranaDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![HIGH_PRIEST])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, HighPriestEntranaDialogue).map(Some)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        match this.stage() {
            START_DIALOGUE => {
                npcl(host, this, "Many greetings. Welcome to our fair island.")?;
                let p = this.player().ok_or(d::Error::Null)?;
                let mut held = false;
                for (silver, _) in POTS {
                    if content::Services::api_in_inventory(host, &p, silver, 1)? {
                        held = true;
                        break;
                    }
                }
                this.set_stage(if held { 6 } else { 1 });
            }
            1 => {
                npcl(
                    host,
                    this,
                    "You are standing on the holy island of Entrana. It was here that Saradomin first stepped upon Gielinor.",
                )?;
                this.set_stage(2);
            }
            2 => {
                npcl(
                    host,
                    this,
                    "In homage to Saradomin's first arrival, we have built a great church, and devoted the island to those who wish peace for the world.",
                )?;
                this.set_stage(3);
            }
            3 => {
                npcl(
                    host,
                    this,
                    "The inhabitants of this island are mostly monks who spend their time meditating on Saradomin's ways.",
                )?;
                this.set_stage(4);
            }
            4 => {
                npcl(
                    host,
                    this,
                    "Of course, there are now more pilgrims to this holy site, since Saradomin defeated Zamorak in the battle of Lumbridge.",
                )?;
                this.set_stage(5);
            }
            5 => {
                npcl(
                    host,
                    this,
                    "It is good that so many see Saradomin's true glory!",
                )?;
                this.set_stage(END_DIALOGUE);
            }
            6 => {
                let m = "Hi, I was wondering, can you quickly bless this for me?";
                this.playerl(host, Some(F::Friendly), Some(&text(m)))?;
                this.set_stage(7);
            }
            7 => {
                let l = [
                    "A somewhat strange request, but I see no harm in it.",
                    "There you go.",
                    "May Saradomin walk with you.",
                ];
                this.npc_expr(host, Some(F::Friendly), &content::java_plugin::lines(&l))?;
                let p = this.player().ok_or(d::Error::Null)?;
                for (silver, blessed) in POTS {
                    if content::Services::api_in_inventory(host, &p, silver, 1)? {
                        let item = ItemArg::Id(silver);
                        if content::Services::api_remove_item(
                            host,
                            &p,
                            item,
                            ApiContainer::Inventory,
                        )? {
                            content::Services::api_add_item_or_drop(host, &p, blessed, 1)?;
                        }
                        break;
                    }
                }
                this.set_stage(END_DIALOGUE);
            }
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
