//! `ManDialoguePlugin` (content/global/dialogue/ManDialoguePlugin.java).
//! The men and women of Lumbridge and elsewhere (`NPC_IDS`, 18 ids): the
//! player's "Hello, how's it going?" and one of five short answers picked by
//! `RandomFunction.random(0, 5)`.
//!
//! Checked against fixtures/man-dialogue-plugin (oracle/man-dialogue-plugin);
//! docs/man-dialogue-plugin.md has the scope. Its one call outside the
//! dialogue library on the Talk-to path, the draw, is the shared
//! `content::random_between`, so it has no `Host` of its own.
//!
//! `open`'s cider branch runs only when `open` gets an `Item` second
//! argument, which no caller of the pinned source passes (Talk-to passes the
//! NPC alone) and which no native caller can pass (a dialogue argument has no
//! Item variant). An argument named as an Item is refused by name instead of
//! guessing at `Item.equals(CIDER)` and the branch's Seers' Village diary:
//! deliberately broader than the original, which falls through to the
//! greeting for an Item that is not CIDER or that `remove` does not take.
use crate::world::{
    content::{self, java_plugin as j},
    dialogue::{self as d, Arg, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result},
};

/// `ManDialoguePlugin.NPC_IDS`, in the original's order: the Lumbridge men
/// (1-3) and women (4-6), and the same class's men and women elsewhere.
pub const NPC_IDS: [i32; 18] = [
    1, 2, 3, 4, 5, 6, 16, 24, 25, 170, 1086, 2675, 2776, 3224, 3225, 3227, 5923, 5924,
];

/// The stage that ends the conversation on the next Continue.
const END: i32 = 999;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.global.dialogue.ManDialoguePlugin",
    topic: "man-dialogue-plugin",
    live: true,
};

/// `ManDialoguePlugin`, the registered prototype (ClassScanner: `ManDialoguePlugin()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(ManDialoguePlugin)
}

/// `args[1] instanceof Item`: only an object named as an Item could be one.
fn is_item<H: d::Host>(arg: &Arg<H>) -> bool {
    matches!(arg, Arg::Other("Item") | Arg::Object("Item", _))
}

/// `ManDialoguePlugin`.
pub struct ManDialoguePlugin;
impl<H: content::Host> PluginBody<H> for ManDialoguePlugin {
    fn class_name(&self) -> &str {
        "ManDialoguePlugin"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(NPC_IDS.to_vec())
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, ManDialoguePlugin).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        j::npc_arg(this, args)?;
        if this.npc().is_none() {
            return Ok(false);
        }
        if args.get(1).is_some_and(is_item) {
            return Err(content::refused(
                "ManDialoguePlugin.open's cider branch (an Item argument: Item.equals(CIDER), \
                 Container.remove and the Seers' Village diary)",
            ));
        }
        let l = j::lines(&["Hello, how's it going?"]);
        j::player(host, this, Some(F::HalfGuilty), &l)?;
        let mut stage = content::random_between(host, 0, 5)?;
        if stage == 1 {
            stage = 0;
        }
        this.set_stage(stage);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, _: i32) -> Result<bool> {
        let g = Some(F::HalfGuilty);
        let next = match this.stage() {
            0 => {
                j::npc(host, this, g, &j::lines(&["I'm very well thank you."]))?;
                END
            }
            END => {
                this.end(host)?;
                return Ok(true);
            }
            2 => {
                j::npc(host, this, g, &j::lines(&["Who are you?"]))?;
                20
            }
            3 => {
                j::npc(host, this, g, &j::lines(&["I'm fine, how are you?"]))?;
                30
            }
            4 => {
                let l = j::lines(&["No, I don't want to buy anything!"]);
                j::npc(host, this, g, &l)?;
                END
            }
            5 => {
                let l = j::lines(&[
                    "I think we need a new king. The one we've got isn't",
                    "very good.",
                ]);
                j::npc(host, this, g, &l)?;
                END
            }
            20 => {
                j::player(host, this, g, &j::lines(&["I'm a bold adventurer."]))?;
                21
            }
            21 => {
                j::npc(host, this, g, &j::lines(&["Ah, a very noble profession."]))?;
                END
            }
            30 => {
                j::player(host, this, g, &j::lines(&["Very well thank you."]))?;
                END
            }
            _ => return Ok(true),
        };
        this.set_stage(next);
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
