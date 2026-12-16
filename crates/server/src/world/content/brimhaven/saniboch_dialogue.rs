//! `SanibochDialogue` (content/region/karamja/brimhaven/dialogue/SanibochDialogue.java).
//! Saniboch (1595) at the Brimhaven Dungeon's entrance: the 875-coin entry
//! fee ("saniboch:paid"), his talk about the dungeon, and the "pay" stage 35
//! SanibochPlugin and BrimhavenDungeonListeners open him at.
//!
//! Checked against fixtures/saniboch-dialogue (oracle/saniboch-dialogue);
//! docs/saniboch-dialogue.md has the scope. Every call outside the dialogue
//! library is a shared service: `content::Services` attributes and the
//! tutors host's inventory and packet dispatch.
use crate::world::{
    content::{
        self, Attr,
        java_plugin::{int_arg, item, lines, npc_arg, options},
        lumbridge::tutors,
    },
    dialogue::{self as d, Arg, FacialExpression, NodeHandle, Plugin, PluginBody, Result},
};

/// An NPC id of getIds.
pub const NPC_1595: i32 = 1595;
/// The entry fee, in coins (995).
pub const FEE: i32 = 875;
/// The attribute the fee sets.
pub const PAID: &str = "saniboch:paid";

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.karamja.brimhaven.dialogue.SanibochDialogue",
    topic: "saniboch-dialogue",
    live: true,
};

/// `SanibochDialogue`, the registered prototype (ClassScanner: `SanibochDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(SanibochDialogue)
}

/// `player.getAttribute("saniboch:paid", false)`: a value of another type
/// is a ClassCastException.
fn paid<H: content::Host>(host: &mut H, this: &Plugin<H>) -> Result<bool> {
    let p = tutors::player(this)?;
    match content::Services::attribute(host, &p, PAID)? {
        None => Ok(false),
        Some(Attr::Bool(v)) => Ok(v),
        Some(_) => Err(d::Error::Cast),
    }
}

fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.npc_lines(host, &lines(l)).map(drop)
}

fn player<H: content::Host>(host: &mut H, this: &Plugin<H>, l: &[&str]) -> Result<()> {
    this.player_lines(host, &lines(l)).map(drop)
}

/// `SanibochDialogue`.
pub struct SanibochDialogue;
impl<H: content::Host> PluginBody<H> for SanibochDialogue {
    fn class_name(&self) -> &str {
        "SanibochDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![NPC_1595])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, SanibochDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        npc_arg(this, args)?;
        let stage = if args.len() > 1 { int_arg(args, 1)? } else { 0 };
        this.set_stage(stage);
        if stage == 0 {
            let interpreter = tutors::interp(this)?;
            interpreter.send_dialogues(
                host,
                NPC_1595,
                FacialExpression::HalfGuilty.animation_id(),
                false,
                &lines(&["Good day to you bwana."]),
            )?;
        } else {
            self.handle(host, this, 0, 0)?;
        }
        Ok(true)
    }
    // The original passes interfaceId on unchanged to its own handle call.
    #[allow(clippy::only_used_in_recursion)]
    fn handle(&self, host: &mut H, this: &Plugin<H>, interface: i32, button: i32) -> Result<bool> {
        match this.stage() {
            0 => {
                options(
                    host,
                    this,
                    "Select an Option",
                    &[
                        "Can I go through that door please?",
                        "Where does this strange entrance lead?",
                        "Good day to you too.",
                        "I'm impressed, that tree  is growing on that shed.",
                    ],
                )?;
                this.set_stage(1);
            }
            1 => match button {
                1 => {
                    player(host, this, &["Can I go through that door please?"])?;
                    this.set_stage(10);
                }
                2 => {
                    player(host, this, &["Where does this strange entrance lead?"])?;
                    this.set_stage(20);
                }
                3 => {
                    player(host, this, &["Good day to you too."])?;
                    this.set_stage(-1);
                }
                4 => {
                    player(
                        host,
                        this,
                        &["I'm impressed, that tree  is growing on that shed."],
                    )?;
                    this.set_stage(40);
                }
                _ => {}
            },
            10 => {
                if paid(host, this)? {
                    npc(
                        host,
                        this,
                        &[
                            "Most certainly, you have already given me lots of nice",
                            "coins.",
                        ],
                    )?;
                    this.set_stage(-1);
                } else {
                    npc(
                        host,
                        this,
                        &[
                            "Most certainly, but I must charge you the sum of 875",
                            "coins first.",
                        ],
                    )?;
                    this.set_stage(11);
                }
            }
            11 => {
                let p = tutors::player(this)?;
                if !host.inventory_contains(&p, 995, FEE)? {
                    player(host, this, &["I don't have the money on me at the moment."])?;
                    this.set_stage(-1);
                } else {
                    this.options(
                        host,
                        &lines(&[
                            "Ok, here's 875 coins.",
                            "Never mind.",
                            "Why is it worth the entry cost?",
                        ]),
                    )?;
                    this.set_stage(12);
                }
            }
            12 => match button {
                1 => {
                    player(host, this, &["Ok, here's 875 coins."])?;
                    this.set_stage(32);
                }
                2 => {
                    player(host, this, &["Never mind."])?;
                    this.set_stage(-1);
                }
                3 => {
                    player(host, this, &["Why is it worth the entry cost?"])?;
                    this.set_stage(30);
                }
                _ => {}
            },
            20 => {
                npc(
                    host,
                    this,
                    &[
                        "To a huge fearsome dungeon, populated by giants and",
                        "strange dogs. Adventurers come from all around to",
                        "explore its depths.",
                    ],
                )?;
                this.set_stage(21);
            }
            21 => {
                npc(
                    host,
                    this,
                    &[
                        "I know not what lies deeper in myself, for my skills in",
                        "agility and woodcutting are inadequate.",
                    ],
                )?;
                this.set_stage(-1);
            }
            30 => {
                npc(
                    host,
                    this,
                    &[
                        "It leads to a huge fearsome dungeon, populated by",
                        "giants and strange dogs. Adventurers come from all",
                        "around to explore its depths.",
                    ],
                )?;
                this.set_stage(31);
            }
            31 => {
                npc(
                    host,
                    this,
                    &[
                        "I know not what lies deeper in myself, for my skills in",
                        "agility and woodcutting are inadequate, but I hear tell",
                        "of even greater dangers deeper in.",
                    ],
                )?;
                this.set_stage(-1);
            }
            32 => {
                let coins = host.new_item_amount(995, FEE)?;
                let p = tutors::player(this)?;
                if host.inventory_remove(&p, &coins)? {
                    tutors::dispatch_message(host, &p, "You pay Saniboch 875 coins.")?;
                    content::Services::put_attribute(host, &p, PAID, Attr::Bool(true))?;
                    item(host, this, 6964, "You give Saniboch 875 coins.")?;
                    this.set_stage(33);
                } else {
                    this.end(host)?;
                }
            }
            33 => {
                npc(
                    host,
                    this,
                    &[
                        "Many thanks. You may now pass the door. May your",
                        "death be a glorious one!",
                    ],
                )?;
                this.set_stage(-1);
            }
            35 => {
                if paid(host, this)? {
                    npc(
                        host,
                        this,
                        &[
                            "You have already given me lots of nice coins, you may",
                            "go in.",
                        ],
                    )?;
                    this.set_stage(-1);
                } else {
                    let p = tutors::player(this)?;
                    if !host.inventory_contains(&p, 995, FEE)? {
                        player(host, this, &["I don't have the money on me at the moment."])?;
                        this.set_stage(36);
                    } else {
                        this.set_stage(12);
                        self.handle(host, this, interface, 1)?;
                    }
                }
            }
            36 => {
                npc(
                    host,
                    this,
                    &[
                        "Well this is a dungeon for the more wealthy discerning",
                        "adventurer, be gone with your riff raff.",
                    ],
                )?;
                this.set_stage(37);
            }
            37 => {
                player(
                    host,
                    this,
                    &[
                        "But you don't even have clothes, how can you seriously",
                        "call anyone riff raff.",
                    ],
                )?;
                this.set_stage(38);
            }
            38 => {
                npc(host, this, &["Hummph."])?;
                this.set_stage(-1);
            }
            40 => {
                npc(
                    host,
                    this,
                    &[
                        "My employer tells me it is an uncommon sort of tree",
                        "called the Fyburglars tree.",
                    ],
                )?;
                this.set_stage(-1);
            }
            -1 => this.end(host)?,
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
