//! `MiningGuildDwarf` (content/region/asgarnia/falador/dialogue/MiningGuildDwarf.java).
//! The dwarf at the Mining Guild's entrance (NPC 382): what the guild holds,
//! what the dwarves do with their ore, and whether the player may go in
//! (level 60 Mining). Opened with two arguments (the Mining Guild's door and
//! ladder, MiningGuildPlugin, `open(382, npc, 1)`) below level 60 it says
//! only that the player needs level 60.
//!
//! Checked against fixtures/mining-guild-dwarf (oracle/mining-guild-dwarf);
//! docs/mining-guild-dwarf.md has the scope and the services. Every call
//! outside the dialogue library is a required [`content::Services`] or
//! [`tutors::Host`] service with no default.
use crate::world::{
    content::{
        self,
        lumbridge::tutors::{self, interp, lines, npc_arg, say_npc, say_player},
    },
    dialogue::{Arg, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result, text},
};

/// `getIds()`: the dwarf.
pub const NPC_382: i32 = 382;
/// `Skills.MINING`.
pub const MINING: i32 = 14;

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.asgarnia.falador.dialogue.MiningGuildDwarf",
    topic: "mining-guild-dwarf",
    live: true,
};

/// `MiningGuildDwarf`, the registered prototype (ClassScanner: `MiningGuildDwarf()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(MiningGuildDwarf)
}

/// `player.getSkills().getStaticLevel(Skills.MINING)`.
fn mining<H: content::Host>(host: &mut H, this: &Plugin<H>) -> Result<i32> {
    let p: NodeHandle = tutors::player(this)?;
    host.static_level(&p, MINING)
}

/// `MiningGuildDwarf`.
pub struct MiningGuildDwarf;
impl<H: content::Host> PluginBody<H> for MiningGuildDwarf {
    fn class_name(&self) -> &str {
        "MiningGuildDwarf"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![NPC_382])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, MiningGuildDwarf).map(Some)
    }
    /// `npc = (NPC) args[0]`; with two arguments and Mining below 60 the
    /// level line (stage 69), otherwise the welcome (stage 0).
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        this.set_npc(npc_arg(args)?);
        if args.len() == 2 && mining(host, this)? < 60 {
            say_npc(
                host,
                this,
                None,
                &["Sorry, but you need level 60 Mining to go in there."],
            )?;
            this.set_stage(69);
            return Ok(true);
        }
        say_npc(
            host,
            this,
            Some(F::Asking),
            &[
                "Welcome to the Mining Guild.",
                "Can I help you with anything?",
            ],
        )?;
        this.set_stage(0);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        match this.stage() {
            69 | 13 | 14 | 24 | 30 => this.end(host)?,
            0 => {
                interp(this)?.send_options(
                    host,
                    Some(text("What would you like to say?")),
                    &lines(&[
                        "What have you got in the Guild?",
                        "What do you dwarves do with the ore you mine?",
                        "No thanks, I'm fine.",
                    ]),
                )?;
                this.set_stage(1);
            }
            1 => match button {
                1 => {
                    say_player(
                        host,
                        this,
                        Some(F::Asking),
                        &["What have you got in the Guild?"],
                    )?;
                    this.set_stage(10);
                }
                2 => {
                    say_player(
                        host,
                        this,
                        Some(F::Asking),
                        &["What do you dwarves do with the ore you mine?"],
                    )?;
                    this.set_stage(20);
                }
                3 => {
                    say_player(host, this, Some(F::Neutral), &["No thanks, I'm fine."])?;
                    this.set_stage(30);
                }
                _ => {}
            },
            10 => {
                say_npc(
                    host,
                    this,
                    Some(F::Happy),
                    &[
                        "Ooh, it's WONDEFRFUL! There are lots of coal rocks,",
                        "and even a few mithril rocks in the guild,",
                        "all exclusively for people with at least level 60 mining",
                        "There's no better mining site anywhere near here.",
                    ],
                )?;
                this.set_stage(11);
            }
            11 => {
                say_player(
                    host,
                    this,
                    Some(F::HalfAsking),
                    &["So you won't let me go in there?"],
                )?;
                this.set_stage(12);
            }
            12 => {
                if mining(host, this)? < 60 {
                    say_npc(
                        host,
                        this,
                        Some(F::Neutral),
                        &[
                            "Sorry, but the rules are rules. Do some more training",
                            "first.",
                        ],
                    )?;
                    this.set_stage(13);
                } else {
                    say_npc(
                        host,
                        this,
                        Some(F::Neutral),
                        &["Yes, you can enter if you wish."],
                    )?;
                    this.set_stage(14);
                }
            }
            20 => {
                say_npc(
                    host,
                    this,
                    Some(F::HalfThinking),
                    &[
                        "What do you think? We smelt it into bars, smith the",
                        "metal to make armour and weapons, then we exchange",
                        "them for goods and services.",
                    ],
                )?;
                this.set_stage(21);
            }
            21 => {
                say_player(
                    host,
                    this,
                    Some(F::HalfThinking),
                    &["I don't see many dwarves here."],
                )?;
                this.set_stage(22);
            }
            22 => {
                say_npc(
                    host,
                    this,
                    Some(F::Neutral),
                    &[
                        "No, this is only a mining outpost. We dwarves don't",
                        "much like to settle in human cities. Most of the ore is",
                        "carted off to Keldagrim, the great dwarven city.",
                        "They've got a special blast furnace up there - it makes",
                    ],
                )?;
                this.set_stage(23);
            }
            23 => {
                say_npc(
                    host,
                    this,
                    Some(F::Neutral),
                    &[
                        "smelting the ore so much easier. There are plenty of",
                        "dwarven traders working in Keldagrim.",
                    ],
                )?;
                this.set_stage(24);
            }
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
