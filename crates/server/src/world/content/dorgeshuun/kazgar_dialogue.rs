//! `KazgarDialogue` (content/region/misthalin/dorgeshuun/quest/thelosttribe/KazgarDialogue.kt).
//! Kazgar (2085), the guide at the Lumbridge end of the Dorgeshuun tunnels:
//! who he is, and the way to the mine (GoblinFollower's fade and teleport).
//!
//! Checked against fixtures/kazgar-dialogue (oracle/kazgar-dialogue);
//! docs/lost-tribe.md has the scope. The follower is Mistag's
//! [`mistag_dialogue::Host`] service.
use super::mistag_dialogue;
use crate::world::{
    content::{self, java_plugin as j},
    dialogue::{self as d, Arg, Error, NodeHandle, Plugin, PluginBody, Result},
};

/// `NPCs.KAZGAR_2085`.
pub const KAZGAR: i32 = 2085;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.dorgeshuun.quest.thelosttribe.KazgarDialogue",
    topic: "kazgar-dialogue",
    live: true,
};

/// `KazgarDialogue`, the registered prototype (ClassScanner:
/// `KazgarDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(KazgarDialogue)
}

/// `KazgarDialogue`.
pub struct KazgarDialogue;

impl<H: content::Host> PluginBody<H> for KazgarDialogue {
    fn class_name(&self) -> &str {
        "KazgarDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![KAZGAR])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, KazgarDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        // `npc = (args[0] as NPC).getShownNPC(player)`.
        let npc = match args.first().ok_or(Error::Index)? {
            Arg::Npc(npc) => npc.clone(),
            Arg::Null => return Err(Error::Null),
            _ => return Err(Error::Cast),
        };
        let player = this.player();
        let shown = d::Host::shown_npc(host, &npc, player.as_ref())?;
        this.set_npc(Some(shown));
        let l = ["Who are you?", "Can you show me to the mine?"];
        this.options(host, &j::lines(&l))?;
        this.set_stage(0);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        match this.stage() {
            0 => match button {
                1 => {
                    this.player_lines(host, &j::lines(&["Who are you?"]))?;
                    this.set_stage(10);
                }
                2 => {
                    let l = ["Can you show me the way to the other side?"];
                    this.player_lines(host, &j::lines(&l))?;
                    this.set_stage(20);
                }
                _ => {}
            },
            10 => {
                let l = ["I'm Kazgar, I guide people through the mines."];
                this.npc_lines(host, &j::lines(&l))?;
                this.set_stage(1000);
            }
            20 => {
                this.npc_lines(host, &j::lines(&["Certainly!"]))?;
                this.increment();
            }
            21 => {
                this.end(host)?;
                let p = this.player().ok_or(Error::Null)?;
                mistag_dialogue::Host::goblin_follower_to_mines(host, &p)?;
            }
            1000 => this.end(host)?,
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
