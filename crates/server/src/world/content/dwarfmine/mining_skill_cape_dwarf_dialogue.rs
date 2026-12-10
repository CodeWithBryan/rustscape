//! `MiningSkillCapeDwarfDialogue` (content/region/asgarnia/dwarfmine/dialogue/MiningSkillCapeDwarfDialogue.java).
//! The Mining Guild's dwarf (3295): the guild, the ore the dwarves mine,
//! and his Skillcape of Mining, sold at 99 Mining for 99,000 coins: the
//! cape (9792, or the trimmed 9793 with more than one mastered skill) and
//! the hood (9794) in one `add(Item...)`. He sells it himself; he does not
//! call `Skillcape.purchase`.
//!
//! Checked against fixtures/mining-skill-cape-dwarf-dialogue
//! (oracle/mining-skill-cape-dwarf-dialogue, with its own Container overlay
//! for `add(Item...)`); docs/mining-skill-cape-dwarf-dialogue.md has the
//! scope. Its calls outside the dialogue library are the shared
//! `tutors::Host` services.
use crate::world::{
    content::{
        self, java_plugin as j,
        lumbridge::tutors::{self, Container},
    },
    dialogue::{self as d, Arg, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result},
};

/// `getIds()`: the dwarf.
pub const MINING_DWARF: i32 = 3295;
/// `Skills.MINING`.
pub const MINING: i32 = 14;
/// `ITEMS`: the cape, the trimmed cape and the hood.
pub const ITEMS: [i32; 3] = [9792, 9793, 9794];
/// `COINS`: 99,000 coins.
pub const COINS: (i32, i32) = (995, 99_000);

const TITLE: &str = "What would you like to say?";
const MENU: [&str; 4] = [
    "What have you got in the Guild?",
    "What do you dwarves do with the ore you mine?",
    "Can you tell me about your skillcape?",
    "No thanks, I'm fine.",
];

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.asgarnia.dwarfmine.dialogue.MiningSkillCapeDwarfDialogue",
    topic: "mining-skill-cape-dwarf-dialogue",
    live: true,
};

/// `MiningSkillCapeDwarfDialogue`, the registered prototype (ClassScanner: `MiningSkillCapeDwarfDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(MiningSkillCapeDwarfDialogue)
}

/// `MiningSkillCapeDwarfDialogue`.
pub struct MiningSkillCapeDwarfDialogue;
impl<H: content::Host> PluginBody<H> for MiningSkillCapeDwarfDialogue {
    fn class_name(&self) -> &str {
        "MiningSkillCapeDwarfDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![MINING_DWARF])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, MiningSkillCapeDwarfDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        j::npc_arg(this, args)?;
        let l = [
            "Welcome to the Mining Guild.",
            "Can I help you with anything?",
        ];
        npc(host, this, &l)?;
        this.set_stage(0);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        match this.stage() {
            0 | 11 => {
                j::options(host, this, TITLE, &MENU)?;
                this.set_stage(1);
            }
            1 => {
                let next = match button {
                    1 => 10,
                    2 => 20,
                    3 => 40,
                    4 => 30,
                    _ => return Ok(true),
                };
                let line = match button {
                    1 => "What have you got in the guild?",
                    n => MENU[n as usize - 1],
                };
                player(host, this, &[line])?;
                this.set_stage(next);
            }
            20 => {
                let l = [
                    "What do you think? We smelt it into bars, smith the metal",
                    "to make armour and weapons, then we exchange them for",
                    "goods and services.",
                ];
                npc(host, this, &l)?;
                this.set_stage(21);
            }
            21 => {
                let l = [
                    "I don't see many dwarves",
                    "selling armour or weapons here.",
                ];
                player(host, this, &l)?;
                this.set_stage(22);
            }
            22 => {
                let l = [
                    "No, this is only a mining outpost. We dwarves don't much",
                    "like to settle in human cities. Most of the ore is carted off",
                    "to Keldagrim, the great dwarven city. They've got a",
                    "special blast furnace up there - it makes smelting the ore",
                ];
                npc(host, this, &l)?;
                this.set_stage(12);
            }
            10 => {
                let l = [
                    "Ooh, it's WONDERFUL! There are lots of coal rocks,",
                    "and even a few mithril rocks in the guild,",
                    "all exclusively for people with at least level 60 mining.",
                    "There's no better mining site anywhere near here.",
                ];
                npc(host, this, &l)?;
                this.set_stage(11);
            }
            12 => {
                let l = [
                    "so much easier. There are plenty of dwarven traders",
                    "working in Keldagrim. Anyway, can I help you with anything ",
                    "else?",
                ];
                npc(host, this, &l)?;
                this.set_stage(11);
            }
            30 | 44 | 49 => this.end(host)?,
            40 => {
                let l = [
                    "Sure, this is a Skillcape of Mining. It shows my stature as",
                    "a master miner! It has all sorts of uses , if you",
                    "have a level of 99 mining I'll sell you one.",
                ];
                npc(host, this, &l)?;
                this.set_stage(41);
            }
            41 => {
                let p = player_of(this)?;
                if tutors::Host::static_level(host, &p, MINING)? < 99 {
                    j::options(host, this, TITLE, &MENU)?;
                    this.set_stage(1);
                } else {
                    let o = ["I'd like to buy a Skillcape of Mining.", "Goodbye."];
                    this.options(host, &j::lines(&o))?;
                    this.set_stage(43);
                }
            }
            43 => match button {
                1 => {
                    let l = ["I'd like to buy a Skillcape of Mining."];
                    this.player_lines(host, &j::lines(&l))?;
                    this.set_stage(45);
                }
                2 => {
                    this.player_lines(host, &j::lines(&["Goodbye."]))?;
                    this.set_stage(44);
                }
                _ => {}
            },
            45 => {
                npc(
                    host,
                    this,
                    &["It will cost you 99,000 gold coins, are you sure?"],
                )?;
                this.set_stage(46);
            }
            46 => {
                this.options(host, &j::lines(&["Yes.", "No."]))?;
                this.set_stage(47);
            }
            47 => match button {
                1 => {
                    this.player_lines(host, &j::lines(&["Yes."]))?;
                    this.set_stage(48);
                }
                2 => this.end(host)?,
                _ => {}
            },
            48 => buy(host, this)?,
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

/// The plugin's `player` field.
fn player_of<H: d::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(d::Error::Null)
}

/// `interpreter.sendDialogues(npc, OLD_NORMAL, lines...)`.
fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, lines: &[&str]) -> Result<()> {
    j::npc(host, this, Some(F::OldNormal), &j::lines(lines))
}

/// `interpreter.sendDialogues(player, HALF_GUILTY, lines...)`.
fn player<H: content::Host>(host: &mut H, this: &Plugin<H>, lines: &[&str]) -> Result<()> {
    j::player(host, this, Some(F::HalfGuilty), &j::lines(lines))
}

/// Stage 48: the coins, the room (`freeSlots() < 2`: the message and
/// `end()`), the coins again, then `remove(COINS) && add(cape, hood)`. A
/// refused remove or add says nothing and leaves the stage at 48.
fn buy<H: content::Host>(host: &mut H, this: &Plugin<H>) -> Result<()> {
    let coins = host.constant_item(COINS.0, COINS.1)?;
    let p = player_of(this)?;
    if !tutors::Host::contains_item(host, &p, Container::Inventory, &coins)? {
        let l = [
            "You need 99,000 gold coins in order to buy a Skillcape",
            "of mining.",
        ];
        npc(host, this, &l)?;
        this.set_stage(44);
        return Ok(());
    }
    let p = player_of(this)?;
    if tutors::Host::free_slots(host, &p, Container::Inventory)? < 2 {
        let p = player_of(this)?;
        tutors::dispatch_message(host, &p, "You don't have enough room in your inventory.")?;
        this.end(host)?;
        return Ok(());
    }
    let p = player_of(this)?;
    if !tutors::Host::contains_item(host, &p, Container::Inventory, &coins)? {
        this.end(host)?;
        return Ok(());
    }
    let p = player_of(this)?;
    if !host.inventory_remove(&p, &coins)? {
        return Ok(());
    }
    // `add(ITEMS[mastered > 1 ? 1 : 0], ITEMS[2])`: Container.add(Item...),
    // each item in turn, stopping at the first refused.
    let p = player_of(this)?;
    let trimmed = usize::from(host.mastered_skills(&p)? > 1);
    let p = player_of(this)?;
    let mut added = true;
    for id in [ITEMS[trimmed], ITEMS[2]] {
        let item = host.constant_item(id, 1)?;
        if !tutors::Host::add_item(host, &p, Container::Inventory, &item)? {
            added = false;
            break;
        }
    }
    if added {
        npc(host, this, &["Thanks!"])?;
        this.set_stage(49);
    }
    Ok(())
}
