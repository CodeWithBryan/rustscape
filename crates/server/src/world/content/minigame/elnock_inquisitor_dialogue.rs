//! `ElnockInquisitorDialogue` (content/minigame/puropuro/ElnockInquisitorDialogue.java).
//! Elnock Inquisitor (6070) of Puro-Puro: the impling collector's scroll,
//! the lecture on catching implings, the free equipment once (then five
//! jars for 25,000 coins), and the impling exchange (interface 540, its
//! ComponentPlugin `ElnockExchangeInterfaceHandler` with the four
//! `ElnockExchange` trades) that his "trade" option and the dialogue open.
//!
//! Checked against fixtures/elnock-inquisitor-dialogue
//! (oracle/elnock-inquisitor-dialogue); docs/elnock-inquisitor-dialogue.md
//! has the scope and the services. Every call outside the dialogue library
//! is a [`Host`] or shared service with no default. `open` overrides the base
//! without reading its arguments: the plugin's `npc` stays null and every
//! `npc(...)` line is spoken by `getIds()[0]`. `init` overrides the base:
//! `super.init()`, then `ClassScanner.definePlugin(new
//! ElnockExchangeInterfaceHandler())`.
use crate::world::{
    content::{self, Container},
    dialogue::{self as d, Arg, NodeHandle, Plugin, PluginBody, Registry, Result},
    dialogue_dsl,
};

/// An NPC id of getIds.
pub const NPC_6070: i32 = 6070;
/// `SCROLL`: the impling collector's scroll.
pub const SCROLL: i32 = 11273;
/// The exchange interface.
pub const INTERFACE: i32 = 540;
/// The exchange's confirm button.
pub const CONFIRM: i32 = 34;
/// The varp of the exchange's selection.
pub const VARP: i32 = 1018;
/// The handler class `init` defines.
pub const HANDLER_CLASS: &str =
    "content.minigame.puropuro.ElnockInquisitorDialogue$ElnockExchangeInterfaceHandler";
/// `openShop`'s children for the four exchanges' items.
const ZOOM_CHILDREN: [i32; 4] = [22, 25, 28, 31];
/// The impling jars `BNetTypes.getImplings()` gives as rewards, baby to
/// dragon (world::hunter's implings, in BNetTypes' order).
pub const IMPLING_JARS: [i32; 10] = [
    11238, 11240, 11242, 11244, 11246, 11248, 11250, 11252, 11254, 11256,
];

/// `ElnockExchange`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Exchange {
    ImpRepellant,
    MagicButterfly,
    JarGenerator,
    ImplingJar,
}
impl Exchange {
    /// `values()`.
    pub const ALL: [Exchange; 4] = [
        Exchange::ImpRepellant,
        Exchange::MagicButterfly,
        Exchange::JarGenerator,
        Exchange::ImplingJar,
    ];
    /// `name()`.
    pub fn name(self) -> &'static str {
        match self {
            Exchange::ImpRepellant => "IMP_REPELLANT",
            Exchange::MagicButterfly => "MAGIC_BUTTERFLY",
            Exchange::JarGenerator => "JAR_GENERATOR",
            Exchange::ImplingJar => "IMPLING_JAR",
        }
    }
    /// `valueOf(name)`.
    pub fn by_name(name: &str) -> Option<Exchange> {
        Self::ALL.into_iter().find(|e| e.name() == name)
    }
    /// `getButton()`.
    pub fn button(self) -> i32 {
        match self {
            Exchange::ImpRepellant => 23,
            Exchange::MagicButterfly => 26,
            Exchange::JarGenerator => 29,
            Exchange::ImplingJar => 32,
        }
    }
    /// `getConfigValue()`.
    pub fn config_value(self) -> i32 {
        match self {
            Exchange::ImpRepellant => 444928,
            Exchange::MagicButterfly => 707072,
            Exchange::JarGenerator => 969216,
            Exchange::ImplingJar => 1231360,
        }
    }
    /// `getSendItem()`.
    pub fn send_item(self) -> i32 {
        match self {
            Exchange::ImpRepellant => 11271,
            Exchange::MagicButterfly => 11268,
            Exchange::JarGenerator => 11267,
            Exchange::ImplingJar => 11269,
        }
    }
    /// `getReward()`: (id, amount).
    pub fn reward(self) -> (i32, i32) {
        match self {
            Exchange::ImpRepellant => (11262, 1),
            Exchange::MagicButterfly => (11259, 1),
            Exchange::JarGenerator => (11258, 1),
            Exchange::ImplingJar => (11260, 3),
        }
    }
    /// `getRequired()`: (id, amount) each.
    pub fn required(self) -> &'static [(i32, i32)] {
        match self {
            Exchange::ImpRepellant => &[(11238, 3), (11240, 2), (11242, 1)],
            Exchange::MagicButterfly => &[(11242, 3), (11244, 2), (11246, 1)],
            Exchange::JarGenerator => &[(11246, 3), (11248, 2), (11250, 1)],
            Exchange::ImplingJar => &[],
        }
    }
    /// `forButton(button)`.
    pub fn for_button(button: i32) -> Option<Exchange> {
        Self::ALL.into_iter().find(|e| e.button() == button)
    }
}
impl std::fmt::Display for Exchange {
    /// `toString()`: an enum's name.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name())
    }
}

/// The calls ElnockInquisitorDialogue.java makes outside the dialogue library
/// and the shared services.
pub trait Host: content::Services {
    /// `player.getSavedData().getActivityData().isElnockSupplies()`.
    fn elnock_supplies(&mut self, player: &NodeHandle) -> Result<bool>;
    /// `player.getSavedData().getActivityData().setElnockSupplies(value)`.
    fn set_elnock_supplies(&mut self, player: &NodeHandle, value: bool) -> Result<()>;
    /// `ClassScanner.definePlugin(new <class>())`: the plugin's
    /// `newInstance(null)` (here, [`HANDLER_CLASS`]'s).
    fn define_plugin(&mut self, class: &'static str) -> Result<()>;
    /// `ComponentDefinition.forId(id).setPlugin(this)` of [`HANDLER_CLASS`].
    fn set_component_plugin(&mut self, id: i32) -> Result<()>;
    /// `player.getInterfaceManager().open(new Component(id))`.
    fn open_component(&mut self, player: &NodeHandle, id: i32) -> Result<()>;
    /// `player.getInterfaceManager().close()`.
    fn close_interfaces(&mut self, player: &NodeHandle) -> Result<bool>;
    /// `player.getAttribute("exchange", null)`: an `ElnockExchange`, or null
    /// (another stored type fails the cast).
    fn exchange_attribute(&mut self, player: &NodeHandle) -> Result<Option<Exchange>>;
    /// `player.setAttribute("exchange", exchange)`.
    fn set_exchange_attribute(&mut self, player: &NodeHandle, exchange: Exchange) -> Result<()>;
}

/// This module's entry in the content registry (crates/server/build.rs).
pub const PORT: content::Port = content::Port {
    class: "content.minigame.puropuro.ElnockInquisitorDialogue",
    topic: "elnock-inquisitor-dialogue",
    live: true,
};
/// PuroPuroPlugin's `newInstance` defines it (`ClassScanner.definePlugin`).
pub const DEFINED_BY: &str = "content.minigame.puropuro.PuroPuroPlugin";

/// `ElnockInquisitorDialogue`, the registered prototype (ClassScanner: `ElnockInquisitorDialogue()`, then `init()`).
pub fn prototype<H: content::Host>() -> Plugin<H> {
    Plugin::prototype(ElnockInquisitorDialogue)
}

fn tutors_interp<H: content::Host>(this: &Plugin<H>) -> Result<d::Interpreter<H>> {
    content::lumbridge::tutors::interp(this)
}
fn player_of<H: content::Host>(this: &Plugin<H>) -> Result<NodeHandle> {
    this.player().ok_or(d::Error::Null)
}
fn npc<H: content::Host>(host: &mut H, this: &Plugin<H>, lines: &[&str]) -> Result<()> {
    this.npc_lines(host, &content::java_plugin::lines(lines))
        .map(drop)
}
fn player<H: content::Host>(host: &mut H, this: &Plugin<H>, lines: &[&str]) -> Result<()> {
    this.player_lines(host, &content::java_plugin::lines(lines))
        .map(drop)
}

/// A static `Item` constant (SCROLL, an exchange's reward or requirement,
/// an impling's jar): built by a class initialiser, not recorded.
fn constant<H: content::Host>(host: &mut H, (id, amount): (i32, i32)) -> Result<H::Item> {
    content::lumbridge::tutors::Host::constant_item(host, id, amount)
}

/// `player.hasItem(item)`: the inventory, the active bank, then the
/// equipment.
fn has_item<H: content::Host>(host: &mut H, p: &NodeHandle, item: &H::Item) -> Result<bool> {
    for c in [Container::Inventory, Container::Bank, Container::Equipment] {
        if host.container_contains_item(p, c, item)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// `player.getInventory().add(item, player)`: the add, else
/// `GroundItemManager.create(item, player)`.
fn add_or_drop<H: content::Host>(host: &mut H, p: &NodeHandle, item: &H::Item) -> Result<bool> {
    if host.container_add(p, Container::Inventory, item)? {
        return Ok(true);
    }
    content::taverley::pikkupstix_dialogue::Host::ground_create_player(host, p, item)?;
    Ok(false)
}

/// `openShop(player)`.
pub fn open_shop<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<()> {
    Host::open_component(host, p, INTERFACE)?;
    for (i, e) in Exchange::ALL.into_iter().enumerate() {
        let dispatch = d::Host::dispatch(host, p)?;
        dialogue_dsl::Host::send_item_zoom_on_interface(
            host,
            dispatch,
            e.send_item(),
            115,
            INTERFACE,
            ZOOM_CHILDREN[i],
        )?;
    }
    Ok(())
}

/// `ElnockExchangeInterfaceHandler.newInstance(null)`.
pub fn handler_new_instance<H: content::Host>(host: &mut H) -> Result<()> {
    Host::set_component_plugin(host, INTERFACE)
}

/// `ElnockExchange.getItem(player)`: the first impling jar held.
fn impling_jar<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<Option<H::Item>> {
    for jar in IMPLING_JARS {
        let jar = constant(host, (jar, 1))?;
        if host.container_contains_item(p, Container::Inventory, &jar)? {
            return Ok(Some(jar));
        }
    }
    Ok(None)
}

/// `exchange.hasItems(player)`: IMPLING_JAR's override (any impling jar),
/// otherwise `containsItems(getRequired())`.
fn has_items<H: content::Host>(host: &mut H, p: &NodeHandle, e: Exchange) -> Result<bool> {
    if e == Exchange::ImplingJar {
        return Ok(impling_jar(host, p)?.is_some());
    }
    for &required in e.required() {
        let item = constant(host, required)?;
        if !host.container_contains_item(p, Container::Inventory, &item)? {
            return Ok(false);
        }
    }
    Ok(true)
}

fn message<H: content::Host>(host: &mut H, p: &NodeHandle, text: &str) -> Result<()> {
    d::Host::send_message(host, p, d::text(text))
}

/// `ElnockExchangeInterfaceHandler.handle(player, component, opcode, button,
/// slot, itemId)`.
pub fn handler_handle<H: content::Host>(host: &mut H, p: &NodeHandle, button: i32) -> Result<bool> {
    let exchange = Host::exchange_attribute(host, p)?;
    if button == CONFIRM {
        host.set_varp(p, VARP, 0, false)?;
        let Some(exchange) = exchange else {
            message(host, p, "Making a selection before confirming.")?;
            return Ok(true);
        };
        if !has_items(host, p, exchange)? {
            let text = "You don't have the required implings in a jar to trade for this.";
            message(host, p, text)?;
            return Ok(true);
        }
        if exchange == Exchange::JarGenerator {
            let reward = constant(host, Exchange::JarGenerator.reward())?;
            if has_item(host, p, &reward)? {
                let text = "You can't have more than one jar generator at a time.";
                message(host, p, text)?;
                return Ok(true);
            }
        }
        let reward = constant(host, exchange.reward())?;
        if !host.container_has_space_for(p, Container::Inventory, &reward)? {
            message(host, p, "You don't have enough inventory space.")?;
            Host::close_interfaces(host, p)?;
            host.remove_attribute_key(p, "exchange")?;
            return Ok(true);
        }
        let removed = if exchange == Exchange::ImplingJar {
            // remove(getItem(player)): a null item fails inside remove.
            let jar = impling_jar(host, p)?.ok_or(d::Error::Null)?;
            host.container_remove(p, Container::Inventory, &jar)?
        } else {
            let mut required = Vec::new();
            for &r in exchange.required() {
                required.push(constant(host, r)?);
            }
            content::global::slayer_master_dialogue::Host::inventory_remove_all(host, p, &required)?
        };
        if removed {
            Host::close_interfaces(host, p)?;
            host.remove_attribute_key(p, "exchange")?;
            add_or_drop(host, p, &reward)?;
        }
        return Ok(true);
    }
    if let Some(exchange) = Exchange::for_button(button) {
        Host::set_exchange_attribute(host, p, exchange)?;
        host.set_varp(p, VARP, exchange.config_value(), false)?;
    }
    Ok(true)
}

/// `ElnockInquisitorDialogue`.
pub struct ElnockInquisitorDialogue;
impl<H: content::Host> PluginBody<H> for ElnockInquisitorDialogue {
    fn class_name(&self) -> &str {
        "ElnockInquisitorDialogue"
    }
    fn ids(&self, _: &mut H, _: &Plugin<H>) -> Result<Vec<i32>> {
        Ok(vec![NPC_6070])
    }
    fn new_instance(
        &self,
        host: &mut H,
        _: &Plugin<H>,
        player: Option<NodeHandle>,
    ) -> Result<Option<Plugin<H>>> {
        Plugin::new(host, player, ElnockInquisitorDialogue).map(Some)
    }
    fn init(&self, host: &mut H, this: &Plugin<H>, registry: &Registry<H>) -> Result<()> {
        this.base_init(host, registry)?;
        Host::define_plugin(host, HANDLER_CLASS)
    }
    fn open(&self, host: &mut H, this: &Plugin<H>, _: &[Arg<H>]) -> Result<bool> {
        npc(
            host,
            this,
            &["Ah, good day, it's you again. What can I do for you?"],
        )?;
        Ok(true)
    }
    fn handle(&self, host: &mut H, this: &Plugin<H>, _: i32, button: i32) -> Result<bool> {
        let stage = this.stage();
        let next = |s: i32| this.set_stage(s);
        match stage {
            0 => {
                let p = player_of(this)?;
                let scroll = constant(host, (SCROLL, 1))?;
                if !has_item(host, &p, &scroll)? {
                    let l = ["Ah, I notice you don't own an impling collector's scroll."];
                    npc(host, this, &l)?;
                    next(900);
                    return Ok(true);
                }
                let o = [
                    "Can you remind me how to catch implings again?",
                    "Can I trade some jarred implings please?",
                    "Do you have some spare equipment I can use?",
                ];
                content::lumbridge::tutors::options(host, this, &o)?;
                next(stage + 1);
            }
            1 => match button {
                1 => {
                    player(
                        host,
                        this,
                        &["Can you remind me how to catch implings again?"],
                    )?;
                    next(10);
                }
                2 => {
                    player(host, this, &["Can I trade some jarred implings please?"])?;
                    next(20);
                }
                3 => {
                    player(host, this, &["Do you have some spare equipment I can use?"])?;
                    next(30);
                }
                _ => {}
            },
            10..=15 => {
                let lines: &[&str] = match stage {
                    10 => &["Certainly."],
                    11 => &[
                        "Firstly you will need a butterfly net in which to catch",
                        "them and at least one special impling jar to store an",
                        "impling.",
                    ],
                    12 => &[
                        "You will also require some experience as a Hunter",
                        "since these creatures are elusive. The more immature",
                        "implings require less experience, but some of the rarer",
                        "implings are extraordinarily hard to find and catch.",
                    ],
                    13 => &[
                        "Once you have caught one, you may break the jar",
                        "open and obtain the object the impling is carrying.",
                        "Alternatively, you may exchange certain combinations of",
                        "jars with me. I will return the jars to my clients. In",
                    ],
                    14 => &[
                        "exchange I will be able to provide you with some",
                        "equipment that may help you hunt butterflies more",
                        "effectively.",
                    ],
                    _ => &[
                        "also beware. Those imps walking around the maze do",
                        "not like the fact that their kindred spirits are being",
                        "captured and will attempt to steal any full jars you have",
                        "on you, setting the implings free.",
                    ],
                };
                npc(host, this, lines)?;
                next(stage + 1);
            }
            16 | 33 | 504 | 902 => this.end(host)?,
            20 => {
                this.end(host)?;
                let p = player_of(this)?;
                open_shop(host, &p)?;
            }
            30 => {
                let p = player_of(this)?;
                if !Host::elnock_supplies(host, &p)? {
                    Host::set_elnock_supplies(host, &p, true)?;
                    let net = d::Host::new_item(host, 10010)?;
                    add_or_drop(host, &p, &net)?;
                    let repellent = dialogue_dsl::Host::new_item_amount(host, 11262, 1)?;
                    add_or_drop(host, &p, &repellent)?;
                    let jars = dialogue_dsl::Host::new_item_amount(host, 11260, 6)?;
                    add_or_drop(host, &p, &jars)?;
                    npc(host, this, &["Here you go!"])?;
                    next(stage + 1);
                } else {
                    let l = [
                        "Since I have already given you some equipment for free,",
                        "I'll be willing to sell you some now.",
                    ];
                    npc(host, this, &l)?;
                    next(500);
                }
            }
            31 => {
                let l = [
                    "If you are ready to start hunting implings, then enter",
                    "the main part of the maze.",
                ];
                npc(host, this, &l)?;
                next(stage + 1);
            }
            32 => {
                let l = [
                    "Just push through the wheat that surrounds the centre",
                    "of the maze and get catching!",
                ];
                npc(host, this, &l)?;
                next(stage + 1);
            }
            900 => {
                content::lumbridge::tutors::options(host, this, &["Yes, please.", "No, thanks."])?;
                next(stage + 1);
            }
            901 => match button {
                1 => {
                    let p = player_of(this)?;
                    let scroll = constant(host, (SCROLL, 1))?;
                    add_or_drop(host, &p, &scroll)?;
                    let text = "Elnock gives you a scroll. If you check it whilst in the maze, you will see how many of each impling you have captured.";
                    let lines = content::java_plugin::lines(&[text]);
                    tutors_interp(this)?.send_item_message(host, &scroll, &lines)?;
                    next(stage + 1);
                }
                2 => this.end(host)?,
                _ => {}
            },
            500 => {
                player(
                    host,
                    this,
                    &["*sigh*", "Alright, sell me some Impling jars."],
                )?;
                next(stage + 1);
            }
            501 => {
                npc(
                    host,
                    this,
                    &["I'll sell you five jars for 25,000gp, what do you say?"],
                )?;
                next(stage + 1);
            }
            502 => {
                let p = player_of(this)?;
                if host.container_contains(&p, Container::Inventory, 995, 25000)? {
                    let l = [
                        "Wow, that's expensive!",
                        "Alright... here's some gold for a few jars.",
                    ];
                    player(host, this, &l)?;
                    next(stage + 1);
                } else {
                    let l = ["Actually, I don't have that many coins at the moment."];
                    player(host, this, &l)?;
                    next(902);
                }
            }
            503 => {
                let l = [
                    "Young one, that is the price you pay for",
                    "forgetting to save some impling jars!",
                ];
                npc(host, this, &l)?;
                let p = player_of(this)?;
                let coins = dialogue_dsl::Host::new_item_amount(host, 995, 25000)?;
                if host.container_remove(&p, Container::Inventory, &coins)? {
                    let jars = dialogue_dsl::Host::new_item_amount(host, 11260, 5)?;
                    host.container_add(&p, Container::Inventory, &jars)?;
                }
                next(stage + 1);
            }
            _ => {}
        }
        Ok(true)
    }
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
