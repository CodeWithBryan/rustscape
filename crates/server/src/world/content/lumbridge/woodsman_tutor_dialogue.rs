//! `WoodsmanTutorDialogue` (content/region/misthalin/lumbridge/dialogue/WoodsmanTutorDialogue.java).
//! Wilfred, the Lumbridge woodcutting tutor (4906): a menu of trees and
//! axes and the cape he wears; with 99 Woodcutting, the offer of the
//! Skillcape of Woodcutting for 99,000 coins. Buying it is the only branch
//! that gives items: the cape (9807, or the trimmed 9808 with more than one
//! mastered skill) and its hood (9809). No branch gives an axe (the
//! "talk to me if you have mislaid yours" line has no body behind it).
//!
//! Checked against fixtures/woodsman-tutor-dialogue (oracle/woodsman-tutor-dialogue);
//! docs/lumbridge-tutors.md has the scope and the services. Every
//! call outside the dialogue library is a required [`Host`] service with no
//! default.
use crate::world::{
    content::{
        self, java_plugin as j,
        lumbridge::tutors::{self, Container},
    },
    dialogue::{self as d, Arg, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result},
};

/// `NPCs.WOODCUTTING_TUTOR_4906`.
pub const WOODSMAN_TUTOR: i32 = 4906;
/// `Skills.WOODCUTTING`.
pub const WOODCUTTING: i32 = 8;
/// Coins.
pub const COINS: i32 = 995;
/// The cape's price.
pub const PRICE: i32 = 99_000;
/// The Skillcape of Woodcutting; the trimmed one is `CAPE + 1`.
pub const CAPE: i32 = 9807;
/// The Woodcutting hood.
pub const HOOD: i32 = 9809;

/// The calls WoodsmanTutorDialogue.java makes outside the dialogue library,
/// each on the plugin's player. Its inventory's `freeSlots()` and `add(item)`
/// are the combat tutors' shared services (`tutors::Host::free_slots` and
/// `add_item` on the inventory).
pub trait Host: content::Services {
    /// `player.getSkills().getLevel(skill)`.
    fn skill_level(&mut self, player: &NodeHandle, skill: i32) -> Result<i32>;
    /// `player.getSkills().getMasteredSkills()`: the skills whose static
    /// level is at least 99.
    fn mastered_skills(&mut self, player: &NodeHandle) -> Result<i32>;
    /// `player.getInventory().contains(id, amount)`.
    fn inventory_contains(&mut self, player: &NodeHandle, id: i32, amount: i32) -> Result<bool>;
    /// `player.getInventory().remove(item)`; the tutor discards the answer.
    fn inventory_remove(&mut self, player: &NodeHandle, item: &Self::Item) -> Result<bool>;
}

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.region.misthalin.lumbridge.dialogue.WoodsmanTutorDialogue",
    topic: "woodsman-tutor-dialogue",
    live: true,
};

/// `WoodsmanTutorDialogue`, the registered prototype (ClassScanner: `WoodsmanTutorDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(WoodsmanTutorDialogue)
}

const MENU: [&str; 3] = [
    "Tell me about different trees and axes.",
    "What is that cape you're wearing?",
    "Goodbye.",
];
const TREES: [&str; 5] = [
    "Oak and Willow",
    "Maple and Yew",
    "Magic and other trees",
    "Axes",
    "Go back to teaching",
];

/// The plugin's `player` field.
fn player_of<H: d::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(d::Error::Null)
}

/// `WoodsmanTutorDialogue`.
pub struct WoodsmanTutorDialogue;
impl<H: content::Host> PluginBody<H> for WoodsmanTutorDialogue {
    fn class_name(&self) -> &str {
        "WoodsmanTutorDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![WOODSMAN_TUTOR])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, WoodsmanTutorDialogue).map(Some)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        j::npc_arg(this, args)?;
        let player = player_of(this)?;
        if host.skill_level(&player, WOODCUTTING)? >= 99 {
            let l = j::lines(&[
                "Wow! It's not often I meet somebody as accomplished",
                "as me in Woodcutting! Seeing as youre so skilled,",
                "maybe you are interested in buying a Skillcape of",
                "Woodcutting?",
            ]);
            j::npc(host, this, Some(F::HalfGuilty), &l)?;
            this.set_stage(100);
        } else {
            j::options(host, this, "Select an Option", &MENU)?;
            this.set_stage(500);
        }
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let g = Some(F::HalfGuilty);
        let next = match this.stage() {
            0 => match button {
                1 => {
                    j::player(host, this, g, &j::lines(&["Who are you?"]))?;
                    10
                }
                2 => {
                    let l = j::lines(&["What is that cape you're wearing?"]);
                    j::player(host, this, g, &l)?;
                    20
                }
                _ => return Ok(true),
            },
            10 => {
                let l = j::lines(&[
                    "My name is Wilfred and I'm the best woodsman in",
                    "Asgarnia! I've spent my life studying the best methods for",
                    "woodcutting. That's why I have this cape, the Skillcape of",
                    "Woodcutting.",
                ]);
                j::npc(host, this, g, &l)?;
                11
            }
            20 => {
                let l = j::lines(&[
                    "This is a Skillcape of Woodcutting. Only a person who has",
                    "achieved the highest possible level in a skill can wear one.",
                ]);
                j::npc(host, this, g, &l)?;
                21
            }
            100 => {
                j::options(
                    host,
                    this,
                    "Select an Option",
                    &["Yes, please.", "No, thank you."],
                )?;
                101
            }
            101 => match button {
                1 => {
                    j::player(host, this, g, &j::lines(&["Yes, please."]))?;
                    1000
                }
                2 => {
                    j::player(host, this, g, &j::lines(&["No, thank you."]))?;
                    2000
                }
                _ => return Ok(true),
            },
            2000 => {
                j::options(host, this, "Select an Option", &MENU)?;
                500
            }
            2002 => {
                j::player(host, this, g, &j::lines(&["Bye!"]))?;
                2003
            }
            1000 => {
                // Exactly one free slot refuses, and the coin check still runs
                // after it (no else): either branch of the coin check then
                // replaces stage 99.
                let player = player_of(this)?;
                if tutors::Host::free_slots(host, &player, Container::Inventory)? == 1 {
                    let l = j::lines(&["Sorry, I don't have enough inventory space."]);
                    j::player(host, this, g, &l)?;
                    this.set_stage(99);
                }
                let player = player_of(this)?;
                if host.inventory_contains(&player, COINS, PRICE)? {
                    let coins = host.new_item_amount(COINS, PRICE)?;
                    host.inventory_remove(&player, &coins)?;
                    let player = player_of(this)?;
                    let trimmed = i32::from(host.mastered_skills(&player)? > 1);
                    let cape = host.new_item_amount(CAPE + trimmed, 1)?;
                    tutors::Host::add_item(host, &player, Container::Inventory, &cape)?;
                    let player = player_of(this)?;
                    let hood = host.new_item_amount(HOOD, 1)?;
                    tutors::Host::add_item(host, &player, Container::Inventory, &hood)?;
                    let l = j::lines(&["Excellent! Wear that cape with pride my friend."]);
                    j::npc(host, this, g, &l)?;
                    107
                } else {
                    let l = j::lines(&["Sorry, I don't seem to have enough coins."]);
                    j::player(host, this, g, &l)?;
                    160
                }
            }
            160 | 108 => {
                let l = j::lines(&["Very well, farewell adventurer."]);
                j::npc(host, this, g, &l)?;
                2001
            }
            107 => {
                j::player(host, this, g, &j::lines(&["Will do, Wilfred."]))?;
                108
            }
            11 | 21 | 2003 | 99 | 2001 | 530 => {
                this.end(host)?;
                return Ok(true);
            }
            500 => match button {
                1 => {
                    let l = j::lines(&["Tell me about different trees and axes."]);
                    j::player(host, this, None, &l)?;
                    510
                }
                2 => {
                    let l = j::lines(&["What is that cape you're wearing?"]);
                    j::player(host, this, None, &l)?;
                    520
                }
                3 => {
                    j::player(host, this, None, &j::lines(&["Goodbye."]))?;
                    530
                }
                _ => return Ok(true),
            },
            510 | 5102 => {
                j::options(host, this, "Trees", &TREES)?;
                511
            }
            511 => match button {
                1 => {
                    j::double_item(
                        host,
                        this,
                        1511,
                        1521,
                        "Almost every tree can be chopped down. Normal logs will be produced by chopping 'Trees' and Oak logs will come from chopping 'Oak Trees'. You can find Oak trees in amongst normal trees scatterd about the",
                    )?;
                    5100
                }
                2 => {
                    j::item(
                        host,
                        this,
                        1517,
                        "Maple logs can be gleaned from Maple trees. You'll usually find Maple trees standing alone amongst other trees.",
                    )?;
                    5200
                }
                3 => {
                    j::item(
                        host,
                        this,
                        1513,
                        "Magic trees are... magic. A difficult wood to work with, but worth it for the rewards. Find them in the areas south of Seers village or on the East side of the Mage arena.",
                    )?;
                    5300
                }
                4 => {
                    j::item(
                        host,
                        this,
                        1351,
                        "Bronze axes are easy to get, simply go visit Bob in his shop in Lumbridge, or talk to me if you have mislaid yours.",
                    )?;
                    5400
                }
                5 => {
                    j::options(host, this, "Select an Option", &MENU)?;
                    500
                }
                _ => return Ok(true),
            },
            5400 => {
                let l = j::lines(&[
                    "As you progress in your combat skill you will find you",
                    "can wield your woodcutting axe as a weapon, it's not",
                    "very effective, but it frees up a slot for another log.",
                ]);
                j::npc(host, this, None, &l)?;
                5401
            }
            5401 => {
                j::double_item(
                    host,
                    this,
                    1349,
                    1353,
                    "As your woodcutting skill increases you will find yourself able to use better axes to chop trees faster.... anything up to steel you can buy from Bob's axe shop.",
                )?;
                5402
            }
            5402 => {
                j::item(
                    host,
                    this,
                    1359,
                    "Rune axes can be player made with very high level smithing and mining. They can also be obtained through killing one of the fearsome tree spirits, though this is very rare.",
                )?;
                510
            }
            5300 => {
                let l = j::lines(&[
                    "Hollow trees can be found in the Haunted Woods east",
                    "of Canifis, but be careful of the leeches.",
                ]);
                j::npc(host, this, None, &l)?;
                510
            }
            5200 => {
                j::item(
                    host,
                    this,
                    1515,
                    "Yew trees are few and far between. We do our best to cultivate them. Look for the tree icon on your mini map to find rare trees. Try North of Port Sarim.",
                )?;
                510
            }
            5100 => {
                j::double_item(host, this, 1511, 1521, "lands.")?;
                5101
            }
            5101 => {
                j::item(
                    host,
                    this,
                    1519,
                    "Willow trees will yield willow logs. You'll find willows like to grow near water, you can find some south of Draynor.",
                )?;
                5102
            }
            520 => {
                let l = j::lines(&[
                    "This is a Skillcape of Woodcutting. Only a person who",
                    "has achieved the highest possible level in a skill can wear",
                    "one.",
                ]);
                j::npc(host, this, None, &l)?;
                530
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
