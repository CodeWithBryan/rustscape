//! `EstateAgentDialogue` (content/global/skill/construction/EstateAgentDialogue.kt).
//! The estate agents (4247): a starter house in Rimmington for 1,000 coins,
//! moving the house, redecorating it in another style, the Construction
//! guidebook, the lore of houses and the skillcape (sold at 99). Moving and
//! redecorating at the Varrock agent finish two Varrock diary tasks.
//!
//! Checked against fixtures/estate-agent-dialogue (oracle/estate-agent-dialogue);
//! docs/estate-agent-dialogue.md has the scope and the services. The house
//! calls are this port's [`Host`]; the live world answers them with the
//! native HouseManager data (world/construction). Every other call is a
//! shared service: the containers, static levels and Skillcape.purchase
//! (`content::Services`, `lumbridge::tutors::Host`), the diary
//! (`Services::diary_is_complete` and the Lumbridge Guide's
//! `finish_diary_task`, the same AchievementDiaryManager.finishTask call).
use crate::world::{
    construction::tables,
    content::{self, java_plugin as j},
    dialogue::{
        Arg, END_DIALOGUE, Error, FacialExpression as F, NodeHandle, Plugin, PluginBody, Result,
        START_DIALOGUE, text,
    },
    player_managers::diary_data::TYPES,
};
use std::sync::RwLock;

/// An NPC id of getIds.
pub const NPC_4247: i32 = 4247;
/// Items.COINS_995, Items.CONSTRUCTION_GUIDE_8463.
pub const COINS: i32 = 995;
pub const CONSTRUCTION_GUIDE: i32 = 8463;
/// Skills.CONSTRUCTION.
pub const CONSTRUCTION: i32 = 22;
/// The starter house's price.
pub const STARTER_COST: i32 = 1000;
/// `REGION_VARROCK_NE`.
pub const REGION_VARROCK_NE: i32 = 12854;
/// HouseLocation ordinals.
pub const RIMMINGTON: usize = 1;
pub const TAVERLY: usize = 2;
pub const POLLNIVNEACH: usize = 3;
pub const RELLEKKA: usize = 4;
pub const BRIMHAVEN: usize = 5;
pub const YANILLE: usize = 6;

/// `DiaryType.VARROCK`: its index in the diary types.
pub fn varrock_diary() -> usize {
    TYPES
        .iter()
        .position(|t| t.constant == "VARROCK")
        .expect("DiaryType.VARROCK")
}

/// The calls EstateAgentDialogue.kt makes on the player's HouseManager and
/// its Location. Locations and styles are ordinals of
/// `construction::tables::{HOUSE_LOCATIONS, HOUSING_STYLES}`.
pub trait Host: content::Services {
    /// `player.houseManager.hasHouse()`.
    fn house_has_house(&mut self, player: &NodeHandle) -> Result<bool>;
    /// `player.houseManager.location`.
    fn house_location(&mut self, player: &NodeHandle) -> Result<usize>;
    /// `player.houseManager.location = location`.
    fn house_set_location(&mut self, player: &NodeHandle, location: usize) -> Result<()>;
    /// `player.houseManager.style`.
    fn house_style(&mut self, player: &NodeHandle) -> Result<usize>;
    /// `player.houseManager.redecorate(style)`.
    fn house_redecorate(&mut self, player: &NodeHandle, style: usize) -> Result<()>;
    /// `player.houseManager.createNewHouseAt(location)`.
    fn house_create_new_house_at(&mut self, player: &NodeHandle, location: usize) -> Result<()>;
    /// `location.isInRegion(region)`.
    fn location_in_region(&mut self, location: &Self::Location, region: i32) -> Result<bool>;
}

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.global.skill.construction.EstateAgentDialogue",
    topic: "estate-agent-dialogue",
    live: true,
};

/// `EstateAgentDialogue`, the registered prototype (ClassScanner: `EstateAgentDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(EstateAgentDialogue::<H> {
        guide: RwLock::new(None),
    })
}

/// `EstateAgentDialogue`. Its `CONSTRUCTION_GUIDE_8463` is an instance
/// property, a new Item at each construction: the plugin made by
/// `newInstance` builds it then; the registered prototype's is built at its
/// first host call (`init()`'s `getIds()`, right after the constructor).
pub struct EstateAgentDialogue<H: content::Host> {
    guide: RwLock<Option<H::Item>>,
}
impl<H: content::Host> EstateAgentDialogue<H> {
    fn guide(&self, host: &mut H) -> Result<H::Item> {
        if let Some(item) = self.guide.read().unwrap().clone() {
            return Ok(item);
        }
        let item = host.new_item_amount(CONSTRUCTION_GUIDE, 1)?;
        *self.guide.write().unwrap() = Some(item.clone());
        Ok(item)
    }
}

fn player<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(Error::Null)
}

fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, lines: &[&str]) -> Result<()> {
    this.npc_lines(host, &j::lines(lines))?;
    Ok(())
}

fn npc_owned<H: content::Host>(host: &mut H, this: &Plugin<H>, lines: Vec<Vec<u16>>) -> Result<()> {
    let lines = crate::world::dialogue::Lines::new(lines.into_iter().map(Some).collect());
    this.npc_lines(host, &lines)?;
    Ok(())
}

fn say<H: content::Host>(host: &mut H, this: &Plugin<H>, lines: &[&str]) -> Result<()> {
    this.player_lines(host, &j::lines(lines))?;
    Ok(())
}

fn options<H: content::Host>(host: &mut H, this: &Plugin<H>, lines: &[&str]) -> Result<()> {
    this.options(host, &j::lines(lines))?;
    Ok(())
}

/// `settings!!.name`.
fn settings_name<H: content::Host>(host: &mut H) -> Result<Vec<u16>> {
    host.settings_name()?.ok_or(Error::Null)
}

fn concat(parts: &[&[u16]]) -> Vec<u16> {
    parts.concat()
}

const MOVES: [&str; 5] = [
    "Rimmington (5,000)",
    "Taverley (5,000)",
    "Pollnivneach (7,500)",
    "Rellekka (10,000)",
    "More...",
];
const STYLES: [&str; 5] = [
    "Basic wood (5,000)",
    "Basic stone (5,000)",
    "Whitewashed stone (7,500)",
    "Fremennik-style wood (10,000)",
    "More...",
];

/// `player.inventory.contains(Items.COINS_995, cost)`.
fn has_coins<H: content::Host>(host: &mut H, p: &NodeHandle, cost: i32) -> Result<bool> {
    host.container_contains(p, content::Container::Inventory, COINS, cost)
}

/// `player.inventory.remove(Item(Items.COINS_995, cost))`.
fn take_coins<H: content::Host>(host: &mut H, p: &NodeHandle, cost: i32) -> Result<bool> {
    let coins = host.new_item_amount(COINS, cost)?;
    host.container_remove(p, content::Container::Inventory, &coins)
}

/// `player.location.isInRegion(REGION_VARROCK_NE)`.
fn in_varrock<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<bool> {
    let location = host.location(p)?.ok_or(Error::Null)?;
    host.location_in_region(&location, REGION_VARROCK_NE)
}

/// `configureMove(location)`.
fn configure_move<H: content::Host>(host: &mut H, this: &Plugin<H>, location: usize) -> Result<()> {
    let p = player(this)?;
    let completed = host.diary_is_complete(&p, "VARROCK", 0, 11)?;
    let l = &tables::HOUSE_LOCATIONS[location];
    if host.static_level(&p, CONSTRUCTION)? < l.level {
        let second = format!("level to move there. You need to have level {}.", l.level);
        npc_owned(
            host,
            this,
            vec![
                text("I'm afraid you don't have a high enough construction"),
                text(&second),
            ],
        )?;
        this.set_stage(11);
        return Ok(());
    }
    if location == host.house_location(&p)? {
        npc(host, this, &["Your house is already there!"])?;
        this.set_stage(11);
        return Ok(());
    }
    if !has_coins(host, &p, l.cost)? {
        let line = format!("Hmph. Come back when you have {} coins.", l.cost);
        npc_owned(host, this, vec![text(&line)])?;
        this.set_stage(END_DIALOGUE);
        return Ok(());
    }
    take_coins(host, &p, l.cost)?;
    host.house_set_location(&p, location)?;
    let line = format!("Your house has been moved to {}.", l.display_name);
    npc_owned(host, this, vec![text(&line)])?;
    if in_varrock(host, &p)? && !completed {
        host.finish_diary_task(&p, varrock_diary(), 0, 11)?;
    }
    this.set_stage(END_DIALOGUE);
    Ok(())
}

/// `redecorate(style)`.
fn redecorate<H: content::Host>(host: &mut H, this: &Plugin<H>, style: usize) -> Result<()> {
    let p = player(this)?;
    let completed = host.diary_is_complete(&p, "VARROCK", 2, 7)?;
    let s = &tables::HOUSING_STYLES[style];
    if host.static_level(&p, CONSTRUCTION)? < s.level {
        let line = format!(
            "You need a Construction level of {} to buy this style.",
            s.level
        );
        npc_owned(host, this, vec![text(&line)])?;
        this.set_stage(31);
        return Ok(());
    }
    if style == host.house_style(&p)? {
        npc(host, this, &["Your house is already in that style!"])?;
        this.set_stage(31);
        return Ok(());
    }
    if !has_coins(host, &p, s.cost)? {
        let line = format!("Hmph. Come back when you have {} coins.", s.cost);
        npc_owned(host, this, vec![text(&line)])?;
        this.set_stage(END_DIALOGUE);
        return Ok(());
    }
    take_coins(host, &p, s.cost)?;
    host.house_redecorate(&p, style)?;
    npc(host, this, &["Your house has been redecorated."])?;
    if in_varrock(host, &p)? && !completed {
        host.finish_diary_task(&p, varrock_diary(), 2, 7)?;
    }
    this.set_stage(END_DIALOGUE);
    Ok(())
}

impl<H: content::Host> PluginBody<H> for EstateAgentDialogue<H> {
    fn class_name(&self) -> &str {
        "EstateAgentDialogue"
    }
    fn ids(&self, host: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        self.guide(host)?;
        Ok(vec![NPC_4247])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        // `EstateAgentDialogue(player)`: super(player), then the properties.
        let body = EstateAgentDialogue::<H> {
            guide: RwLock::new(None),
        };
        let plugin = Plugin::new(host, player, body)?;
        let item = host.new_item_amount(CONSTRUCTION_GUIDE, 1)?;
        let body = plugin.body::<EstateAgentDialogue<H>>().ok_or(Error::Null)?;
        *body.guide.write().unwrap() = Some(item);
        Ok(Some(plugin))
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, args: &[Arg<H>]) -> Result<bool> {
        // `npc = args[0] as NPC`: a null argument fails the Kotlin cast.
        match args.first().ok_or(Error::Index)? {
            Arg::Npc(npc) => this.set_npc(Some(npc.clone())),
            Arg::Null => return Err(Error::Null),
            _ => return Err(Error::Cast),
        }
        let name = settings_name(host)?;
        let first = concat(&[
            &text("Hello. Welcome to the "),
            &name,
            &text(" Housing Agency! What"),
        ]);
        npc_owned(host, this, vec![first, text("can I do for you?")])?;
        this.set_stage(START_DIALOGUE);
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let stage = this.stage();
        match stage {
            START_DIALOGUE => {
                let p = player(this)?;
                if host.house_has_house(&p)? {
                    options(
                        host,
                        this,
                        &[
                            "Can you move my house please?",
                            "Can you redecorate my house please?",
                            "Could I have a Construction guidebook?",
                            "Tell me about houses.",
                            "Tell me about that skillcape you're wearing.",
                        ],
                    )?;
                    this.set_stage(1);
                } else {
                    options(
                        host,
                        this,
                        &["How can I get a house?", "Tell me about houses."],
                    )?;
                    this.set_stage(2);
                }
            }
            1 => match button {
                1 => {
                    say(host, this, &["Can you move my house please?"])?;
                    this.set_stage(10);
                }
                2 => {
                    say(host, this, &["Can you redecorate my house please?"])?;
                    this.set_stage(30);
                }
                3 => {
                    say(host, this, &["Could I have a Construction guidebook?"])?;
                    this.set_stage(50);
                }
                4 => {
                    say(host, this, &["Tell me about houses!"])?;
                    this.set_stage(60);
                }
                5 => {
                    say(
                        host,
                        this,
                        &["Tell me about that skillcape you're wearing!"],
                    )?;
                    // Skillcape.isMaster: the static level is 99.
                    let p = player(this)?;
                    let master = host.static_level(&p, CONSTRUCTION)? == 99;
                    this.set_stage(if master { 102 } else { 100 });
                }
                _ => {}
            },
            2 => match button {
                1 => {
                    say(host, this, &["How can I get a house?"])?;
                    this.set_stage(3);
                }
                2 => {
                    say(host, this, &["Tell me about houses."])?;
                    this.set_stage(60);
                }
                _ => {}
            },
            3 => {
                npc(
                    host,
                    this,
                    &[
                        "I can sell you a starting house in Rimmington for",
                        "1000 coins. As you increase your construction skill you",
                        "will be able to have your house moved to other areas",
                        "and redecorated in other styles.",
                    ],
                )?;
                this.next();
            }
            4 => {
                npc(host, this, &["Do you want to buy a starter house?"])?;
                this.next();
            }
            5 => {
                options(host, this, &["Yes please!", "No thanks."])?;
                this.next();
            }
            6 => match button {
                1 => {
                    say(host, this, &["Yes please!"])?;
                    this.set_stage(7);
                }
                2 => {
                    say(host, this, &["No thanks."])?;
                    this.set_stage(END_DIALOGUE);
                }
                _ => {}
            },
            7 => {
                let p = player(this)?;
                if host.container_contains(
                    &p,
                    content::Container::Inventory,
                    COINS,
                    STARTER_COST,
                )? {
                    take_coins(host, &p, STARTER_COST)?;
                    host.house_create_new_house_at(&p, RIMMINGTON)?;
                    npc(
                        host,
                        this,
                        &[
                            "Thank you. Go through the Rimmington house portal",
                            "and you will find your house ready for you to start",
                            "building in it.",
                        ],
                    )?;
                } else {
                    npc(
                        host,
                        this,
                        &[
                            "You don't have enough money to buy a house,",
                            "come back when you can afford one.",
                        ],
                    )?;
                }
                this.set_stage(END_DIALOGUE);
            }
            10 => {
                npc(
                    host,
                    this,
                    &["Certainly. Where would you like it moved to?"],
                )?;
                this.next();
            }
            11 => {
                options(host, this, &MOVES)?;
                this.next();
            }
            12 => match button {
                1 => {
                    say(host, this, &["To Rimmington please!"])?;
                    this.set_stage(15);
                }
                2 => {
                    say(host, this, &["To Taverly please!"])?;
                    this.set_stage(16);
                }
                3 => {
                    say(host, this, &["To Pollnivneach please!"])?;
                    this.set_stage(17);
                }
                4 => {
                    say(host, this, &["To Rellekka please!"])?;
                    this.set_stage(18);
                }
                5 => {
                    let more = [
                        "Brimhaven (15,000)",
                        "Yanille (25,000)",
                        "...Previous",
                        "Back",
                    ];
                    options(host, this, &more)?;
                    this.set_stage(13);
                }
                _ => {}
            },
            13 => match button {
                1 => {
                    say(host, this, &["To Brimhaven please!"])?;
                    this.set_stage(19);
                }
                2 => {
                    say(host, this, &["To Yanille please!"])?;
                    this.set_stage(20);
                }
                3 => {
                    options(host, this, &MOVES)?;
                    this.set_stage(12);
                }
                _ => {}
            },
            15 => configure_move(host, this, RIMMINGTON)?,
            16 => configure_move(host, this, TAVERLY)?,
            17 => configure_move(host, this, POLLNIVNEACH)?,
            18 => configure_move(host, this, RELLEKKA)?,
            19 => configure_move(host, this, BRIMHAVEN)?,
            20 => configure_move(host, this, YANILLE)?,
            30 => {
                npc(
                    host,
                    this,
                    &[
                        "Certainly. My magic can rebuild the house in a",
                        "completely new style! What style would you like?",
                    ],
                )?;
                this.next();
            }
            31 => {
                options(host, this, &STYLES)?;
                this.next();
            }
            32 => match button {
                1 => {
                    say(host, this, &["Basic wood please!"])?;
                    this.set_stage(35);
                }
                2 => {
                    say(host, this, &["Basic stone please!"])?;
                    this.set_stage(36);
                }
                3 => {
                    say(host, this, &["Whitewashed stone please!"])?;
                    this.set_stage(37);
                }
                4 => {
                    say(host, this, &["Fremennik-style wood please!"])?;
                    this.set_stage(38);
                }
                5 => {
                    let more = [
                        "Tropical wood (15,000)",
                        "Fancy stone (25,000)",
                        "Previous...",
                        "Back",
                    ];
                    options(host, this, &more)?;
                    this.set_stage(33);
                }
                _ => {}
            },
            33 => match button {
                1 => {
                    say(host, this, &["Tropical wood please!"])?;
                    this.set_stage(39);
                }
                2 => {
                    say(host, this, &["Fancy stone please!"])?;
                    this.set_stage(40);
                }
                3 => {
                    options(host, this, &STYLES)?;
                    this.set_stage(32);
                }
                _ => {}
            },
            35..=40 => redecorate(host, this, (stage - 35) as usize)?,
            50 => {
                let p = player(this)?;
                let guide = self.guide(host)?;
                // player.hasItem(item): the inventory, the bank, the equipment.
                let has =
                    host.container_contains_item(&p, content::Container::Inventory, &guide)?
                        || host.container_contains_item(&p, content::Container::Bank, &guide)?
                        || host.container_contains_item(
                            &p,
                            content::Container::Equipment,
                            &guide,
                        )?;
                if has {
                    npc(host, this, &["You've already got one!"])?;
                } else {
                    npc(host, this, &["Certainly."])?;
                    host.container_add(&p, content::Container::Inventory, &guide)?;
                }
                this.set_stage(END_DIALOGUE);
            }
            60 => {
                npc(
                    host,
                    this,
                    &[
                        "It all came out of the wizards' experiments. They found",
                        "a way to fold space, so that they could pack many",
                        "acres of land into an area only a foot across.",
                    ],
                )?;
                this.next();
            }
            61 => {
                let name = settings_name(host)?;
                let second = concat(&[&name, &text(". Each one contains hundreds of small plots")]);
                npc_owned(
                    host,
                    this,
                    vec![
                        text("They created several folded-space regions across"),
                        second,
                        text("where people can build houses."),
                    ],
                )?;
                this.next();
            }
            62 => {
                say(
                    host,
                    this,
                    &[
                        "Ah, so that's how everyone can have a house without",
                        "them cluttering up the world!",
                    ],
                )?;
                this.next();
            }
            63 => {
                npc(
                    host,
                    this,
                    &[
                        "Quite. The wizards didn't want to get bogged down",
                        "in the business side of things so they ",
                        "hired me to sell the houses.",
                    ],
                )?;
                this.next();
            }
            64 => {
                let name = settings_name(host)?;
                let first = concat(&[
                    &text("There are various other people across "),
                    &name,
                    &text(" who can"),
                ]);
                npc_owned(
                    host,
                    this,
                    vec![
                        first,
                        text("help you furnish your house. You should start buying"),
                        text("planks from the sawmill operator in Varrock."),
                    ],
                )?;
                this.set_stage(END_DIALOGUE);
            }
            100 => {
                npc(
                    host,
                    this,
                    &[
                        "As you may know, skillcapes are only available to masters",
                        "in a skill. I have spent my entire life building houses and",
                        "now I spend my time selling them! As a sign of my abilites",
                        "I wear this Skillcape of Construction. If you ever have",
                    ],
                )?;
                this.set_stage(101);
            }
            101 => {
                npc(
                    host,
                    this,
                    &[
                        "enough skill to build a demonic throne, come and talk to",
                        "me and I'll sell you a skillcape like mine.",
                    ],
                )?;
                this.set_stage(END_DIALOGUE);
            }
            102 => {
                let l = j::lines(&[
                    "I see you have recently achieved 99 construction.",
                    "Would you like to buy a cape for 99,0000 gp?",
                ]);
                j::npc(host, this, Some(F::Jolly), &l)?;
                this.next();
            }
            103 => {
                options(
                    host,
                    this,
                    &["Yes, I'll pay the 99k", "No thanks, maybe later."],
                )?;
                this.next();
            }
            104 => match button {
                1 => {
                    let p = player(this)?;
                    if host.skillcape_purchase(&p, CONSTRUCTION)? {
                        npc(host, this, &["Here you go lad, enjoy!"])?;
                    }
                    this.set_stage(END_DIALOGUE);
                }
                2 => {
                    say(host, this, &["No thanks, maybe later."])?;
                    this.set_stage(END_DIALOGUE);
                }
                _ => {}
            },
            END_DIALOGUE => this.end(host)?,
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
