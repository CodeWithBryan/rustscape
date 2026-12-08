//! `DarkMageDialogue` (content/global/skill/runecrafting/abyss/DarkMageDialogue.java).
//! The Dark mage (2262) at the centre of the abyss: the talk about his
//! portal and the essence pouches' repair (in the talk, and through
//! AbyssPlugin's "repair-pouches", which opens the dialogue with a second
//! argument).
//!
//! Checked against fixtures/dark-mage-dialogue (oracle/dark-mage-dialogue);
//! docs/dark-mage-dialogue.md has the scope and the services. Its one call
//! outside the dialogue library, `player.pouchManager.repair()`, is its
//! [`Host`].
use crate::world::{
    content::{self, java_plugin as j},
    dialogue::{Arg, Error, NodeHandle, Plugin, PluginBody, Result},
};

/// `getIds()`: the Dark mage.
pub const NPC_2262: i32 = 2262;

/// The call DarkMageDialogue makes outside the dialogue library.
pub trait Host: content::Services {
    /// `player.pouchManager.repair()`: whether a pouch needed repair.
    fn player_pouch_manager_repair(&mut self, player: &NodeHandle) -> Result<bool>;
}

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.global.skill.runecrafting.abyss.DarkMageDialogue",
    topic: "dark-mage-dialogue",
    live: true,
};
/// AbyssPlugin's `defineListeners` defines this class.
pub const DEFINED_BY: &str = "content.global.skill.runecrafting.abyss.AbyssPlugin";

/// `DarkMageDialogue`, the registered prototype (ClassScanner: `DarkMageDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(DarkMageDialogue)
}

/// The dialogue's player.
fn player_of<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(Error::Null)
}

/// `npc(String...)`: FRIENDLY (the id is below 8591).
fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, lines: &[&str]) -> Result<()> {
    this.npc_lines(host, &j::lines(lines)).map(drop)
}

/// `player(String...)`: a null expression.
fn player<H: content::Host>(host: &mut H, this: &Plugin<H>, lines: &[&str]) -> Result<()> {
    this.player_lines(host, &j::lines(lines)).map(drop)
}

/// `DarkMageDialogue`.
pub struct DarkMageDialogue;
impl<H: content::Host> PluginBody<H> for DarkMageDialogue {
    fn class_name(&self) -> &str {
        "DarkMageDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![NPC_2262])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, DarkMageDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        j::npc_arg(this, args)?;
        if args.len() >= 2 {
            if host.player_pouch_manager_repair(&player_of(this)?)? {
                npc(
                    host,
                    this,
                    &[
                        "There, I have repaired your pouches.",
                        "Now leave me alone. I'm concentrating.",
                    ],
                )?;
            } else {
                npc(
                    host,
                    this,
                    &[
                        "You don't seem to have any pouches in need of repair.",
                        "Leave me alone.",
                    ],
                )?;
            }
            this.set_stage(30);
            return Ok(true);
        }
        player(host, this, &["Hello there."])?;
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let next = match this.stage() {
            0 => {
                npc(
                    host,
                    this,
                    &["Quiet!", "You must not break my concentration!"],
                )?;
                Some(1)
            }
            1 => {
                let options = [
                    "Why not?",
                    "What are you doing here?",
                    "Can you repair my pouches?",
                    "Ok, Sorry",
                ];
                j::options(host, this, "Select an Option", &options)?;
                Some(2)
            }
            2 => match button {
                1 => {
                    player(host, this, &["Why not?"])?;
                    Some(10)
                }
                2 => {
                    player(host, this, &["What are you doing here?"])?;
                    Some(20)
                }
                3 => {
                    player(host, this, &["Can you repair my pouches, please?"])?;
                    Some(50)
                }
                4 => {
                    player(host, this, &["Ok, sorry."])?;
                    Some(30)
                }
                _ => None,
            },
            10 => {
                npc(
                    host,
                    this,
                    &[
                        "Well, if my concentration is broken while keeping this",
                        "gate open, then if we are lucky, everyone within a one",
                        "mile radius will either have their heads explode, or will be",
                        "consumed internally by the creatures of the Abyss.",
                    ],
                )?;
                Some(11)
            }
            11 => {
                player(host, this, &["Erm...", "And if we are unlucky?"])?;
                Some(12)
            }
            12 => {
                npc(
                    host,
                    this,
                    &[
                        "If we are unlucky, then the entire universe will begin",
                        "to fold in upon itself, and all reality as we know it will",
                        "be annihilated in a single stroke.",
                    ],
                )?;
                Some(13)
            }
            13 => {
                npc(host, this, &["So leave me alone!"])?;
                Some(30)
            }
            20 => {
                npc(
                    host,
                    this,
                    &[
                        "Do you mean what am I doing here in Abyssal space,",
                        "Or are you asking me what I consider my ultimate role",
                        "to be in this voyage that we call life?",
                    ],
                )?;
                Some(21)
            }
            21 => {
                player(host, this, &["Um... the first one."])?;
                Some(22)
            }
            22 => {
                npc(
                    host,
                    this,
                    &[
                        "By remaining here and holding this portal open, I am",
                        "providing a permanent link between normal space and",
                        "this strange dimension that we call Abyssal space.",
                    ],
                )?;
                Some(23)
            }
            23 => {
                npc(
                    host,
                    this,
                    &[
                        "As long as this spell remains in effect, we have the",
                        "capability to teleport into abyssal space at will.",
                    ],
                )?;
                Some(24)
            }
            24 => {
                npc(
                    host,
                    this,
                    &[
                        "Now leave me be!",
                        "I can afford no distraction in my task!",
                    ],
                )?;
                Some(30)
            }
            30 => {
                this.end(host)?;
                None
            }
            50 => {
                npc(host, this, &["Fine, fine! Give them here."])?;
                Some(51)
            }
            51 => {
                host.player_pouch_manager_repair(&player_of(this)?)?;
                npc(
                    host,
                    this,
                    &["There, I've repaired them all.", "Now get out of my sight!"],
                )?;
                Some(30)
            }
            _ => None,
        };
        if let Some(stage) = next {
            this.set_stage(stage);
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
