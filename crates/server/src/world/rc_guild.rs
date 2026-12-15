//! The Runecrafting Guild (`content/region/misthalin/wiztower/handlers/rcguild`):
//! `RunecraftingGuildListeners` (the portal, the four machines, the map
//! table, the bookcases and the runecrafter hats' goggles),
//! `TokenExchangeInterface` (Wizard Elriss's token exchange, 779) and
//! `MapTableInterface` (the altar map 780 and its side tab 778).
//!
//! Differential corpus: `fixtures/rc-guild` (oracle/rc-guild), replayed by
//! `tests/rc_guild.rs` over these functions with the oracle's declared
//! state. Every outside call is a [`Host`] method. docs/rc-guild.md has the
//! scope.

pub type Loc = [i32; 3];

/// `Scenery.PORTAL_38279` and the portal's two destinations.
pub const PORTAL: i32 = 38279;
pub const GUILD_ENTRY: Loc = [1696, 5460, 2];
pub const TOWER_EXIT: Loc = [3106, 3160, 1];
/// The machines and their animations (`SPHERES_ANIM`, ...).
pub const GLASS_SPHERES: i32 = 38331;
pub const RUNESTONE_ACCELERATOR: i32 = 38329;
pub const CONTAINMENT_UNIT: i32 = 38327;
pub const GYROSCOPE: i32 = 38330;
pub const SPHERES_ANIM: i32 = 10128;
pub const RUNESTONE_ANIM: i32 = 10196;
pub const CONTAINMENT_ANIM: i32 = 10197;
pub const GYRO_ANIM: i32 = 10127;
/// `Scenery.MAP_TABLE_38315` and the bookcases.
pub const MAP_TABLE: i32 = 38315;
pub const BOOKCASES: [i32; 3] = [38322, 38323, 38324];
/// `Components.RCGUILD_MAP_780`, `RCGUILD_SIDE_778`, `RCGUILD_REWARDS_779`.
pub const MAP: i32 = 780;
pub const MAP_SIDE: i32 = 778;
pub const EXCHANGE: i32 = 779;
/// The exchange's children (`TOKENS_INV`, `ITEM_BUY`) and buy button.
pub const TOKENS_INV: i32 = 135;
pub const ITEM_BUY: i32 = 136;
pub const BUY_BUTTON: i32 = 163;
/// `Items.RUNECRAFTING_GUILD_TOKEN_13650`.
pub const TOKEN: i32 = 13650;
/// The exchange's selection attributes.
pub const SELECTED_ITEM: &str = "rc_guild_item";
pub const SELECTED_QTY: &str = "rc_guild_qty";
pub const PURCH_PRICE: &str = "rc_guild_price";

/// `rcHats`: goggles up and down of the yellow, blue and green hats, and
/// each one's other state.
pub const HATS: [(i32, i32); 6] = [
    (13615, 13616),
    (13616, 13615),
    (13625, 13626),
    (13626, 13625),
    (13620, 13621),
    (13621, 13620),
];

/// `rcTalismans`: `Tiara.values().map { it.item.id }` (the tiaras, in the
/// enum's order: the "talismans" the map table takes are the tiaras).
pub const TIARAS: [i32; 14] = [
    5527, 5529, 5531, 5535, 5537, 5533, 5539, 5543, 9106, 5541, 5545, 5547, 5549, 13655,
];

/// The talismans, their map attribute (`MapTableInterface.attr*`) and the
/// map child each one shows, in the `when`'s order.
pub const TALISMANS: [(i32, &str, i32); 12] = [
    (1438, "rcmap-air", 35),
    (1448, "rcmap-mind", 37),
    (1444, "rcmap-water", 39),
    (1440, "rcmap-earth", 38),
    (1442, "rcmap-fire", 40),
    (1446, "rcmap-body", 36),
    (1454, "rcmap-cosmic", 48),
    (1452, "rcmap-chaos", 41),
    (1462, "rcmap-nature", 44),
    (1458, "rcmap-law", 42),
    (1456, "rcmap-death", 47),
    (1450, "rcmap-blood", 43),
];
pub const ELEMENTAL_TALISMAN: i32 = 5516;
pub const OMNI_TALISMAN: i32 = 13649;
/// The elemental talisman's four (air, water, earth, fire); the omni's
/// twelve in the order the use-with sets them.
const ELEMENTAL: [usize; 4] = [0, 2, 3, 4];
const OMNI: [usize; 12] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
/// onOpen(780)'s order of the attributes: air, mind, water, earth, fire,
/// body, cosmic, chaos, nature, law, death, blood (the TALISMANS order).
const OPEN_ORDER: [usize; 12] = OMNI;

#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    /// A NullPointerException.
    Null,
    /// A ClassCastException.
    Cast,
    /// A failure of the binding, not of the original.
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

/// An attribute's value as the guild reads and writes it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Attr {
    Bool(bool),
    Int(i32),
}
impl Attr {
    fn int(self) -> Result<i32> {
        match self {
            Attr::Int(n) => Ok(n),
            Attr::Bool(_) => Err(Error::Cast),
        }
    }
    fn bool(self) -> Result<bool> {
        match self {
            Attr::Bool(b) => Ok(b),
            Attr::Int(_) => Err(Error::Cast),
        }
    }
}

/// ContentAPI's `Container` of a `replaceSlot`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Container {
    Inventory,
    Equipment,
}

/// A registered handler.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Handler {
    Portal,
    Animate(i32),
    Study,
    Bookcase,
    Goggles,
    Operate,
}

/// One registration of the class scan, in order.
#[derive(Debug, Clone, PartialEq)]
pub enum Registration {
    /// `on(id, SCENERY|ITEM, option)`.
    On(i32, bool, &'static str, Handler),
    /// `onUseWith(SCENERY, used, with)`.
    UseWith(i32, i32),
    /// `onOpen(id)`, `onClose(id)`, `on(id)`.
    Open(i32),
    Close(i32),
    Button(i32),
}

/// The three classes' registrations, in the scan's order
/// (RunecraftingGuildListeners, TokenExchangeInterface, MapTableInterface).
pub fn registrations() -> Vec<Registration> {
    let mut out = vec![
        Registration::On(PORTAL, true, "enter", Handler::Portal),
        Registration::On(
            GLASS_SPHERES,
            true,
            "activate",
            Handler::Animate(SPHERES_ANIM),
        ),
        Registration::On(
            RUNESTONE_ACCELERATOR,
            true,
            "activate",
            Handler::Animate(RUNESTONE_ANIM),
        ),
        Registration::On(
            CONTAINMENT_UNIT,
            true,
            "activate",
            Handler::Animate(CONTAINMENT_ANIM),
        ),
        Registration::On(GYROSCOPE, true, "activate", Handler::Animate(GYRO_ANIM)),
        Registration::On(MAP_TABLE, true, "study", Handler::Study),
    ];
    out.extend(TIARAS.iter().map(|&t| Registration::UseWith(t, MAP_TABLE)));
    out.extend(
        BOOKCASES
            .iter()
            .map(|&b| Registration::On(b, true, "search", Handler::Bookcase)),
    );
    out.extend(
        HATS.iter()
            .map(|&(h, _)| Registration::On(h, false, "goggles", Handler::Goggles)),
    );
    out.extend(
        HATS.iter()
            .map(|&(h, _)| Registration::On(h, false, "operate", Handler::Operate)),
    );
    out.extend([
        Registration::Open(EXCHANGE),
        Registration::Button(EXCHANGE),
        Registration::Open(MAP),
        Registration::Close(MAP),
        Registration::Open(MAP_SIDE),
        Registration::Button(MAP_SIDE),
    ]);
    out
}

/// What the guild asks of the world.
pub trait Host {
    type P: Clone;
    /// `player.location`.
    fn location(&mut self, p: &Self::P) -> Result<Loc>;
    /// `getStatLevel(player, skill)`.
    fn static_level(&mut self, p: &Self::P, skill: i32) -> Result<i32>;
    /// `sendMessage(player, text)`, `sendDialogue(player, text)`.
    fn message(&mut self, p: &Self::P, text: &str) -> Result<()>;
    fn send_dialogue(&mut self, p: &Self::P, text: &str) -> Result<()>;
    /// `face(player, scenery)`: the original's `face` faces only a
    /// Location or an Entity, so a scenery is a no-op (recorded).
    fn face_scenery(&mut self, p: &Self::P, id: i32) -> Result<()>;
    /// `teleport(player, loc, TeleportType.RC_GUILD)`.
    fn teleport_rc_guild(&mut self, p: &Self::P, to: Loc) -> Result<()>;
    /// `animateScenery(scenery, anim)`.
    fn animate_scenery(&mut self, id: i32, at: Option<Loc>, anim: i32) -> Result<()>;
    /// `openInterface`, `openSingleTab`, `closeSingleTab`.
    fn open_interface(&mut self, p: &Self::P, id: i32) -> Result<()>;
    fn open_single_tab(&mut self, p: &Self::P, id: i32) -> Result<()>;
    fn close_single_tab(&mut self, p: &Self::P) -> Result<()>;
    /// `setInterfaceText`, `setComponentVisibility`.
    fn interface_text(&mut self, p: &Self::P, iface: i32, child: i32, text: &str) -> Result<()>;
    fn set_component_hidden(
        &mut self,
        p: &Self::P,
        iface: i32,
        child: i32,
        hide: bool,
    ) -> Result<()>;
    /// `getAttribute(player, key, default)`, `setAttribute`, `removeAttribute`.
    fn attribute(&mut self, p: &Self::P, key: &str, default: Attr) -> Result<Attr>;
    fn set_attribute(&mut self, p: &Self::P, key: &str, value: Attr) -> Result<()>;
    fn remove_attribute(&mut self, p: &Self::P, key: &str) -> Result<()>;
    /// `amountInInventory(player, id)`.
    fn amount_in_inventory(&mut self, p: &Self::P, id: i32) -> Result<i32>;
    /// `player.inventory.add(Item(id, amount))`.
    fn inventory_add(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<bool>;
    /// `removeItem(player, Item(id, amount), Container.INVENTORY)`.
    fn remove_item(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<bool>;
    /// `replaceSlot(player, slot, Item(id), container = container)`.
    fn replace_slot(&mut self, p: &Self::P, container: Container, slot: i32, id: i32)
    -> Result<()>;
    /// `sendInputDialogue(player, InputType.AMOUNT, prompt)`: its answer is
    /// [`exchange_input`] with the item.
    fn amount_prompt(&mut self, p: &Self::P, prompt: &str, item: ShopItem) -> Result<()>;
    /// `player.inventory.toArray()` and `player.inventory[slot]`.
    fn inventory(&mut self, p: &Self::P) -> Result<Vec<Option<(i32, i32)>>>;
    /// `InterfaceContainer.generateItems(player, items, options, iface, child, x, y)`.
    #[allow(clippy::too_many_arguments)]
    fn generate_items(
        &mut self,
        p: &Self::P,
        items: &[Option<(i32, i32)>],
        options: &[&str],
        iface: i32,
        child: i32,
        x: i32,
        y: i32,
    ) -> Result<()>;
    /// `Item(id).definition.examine`.
    fn examine(&mut self, id: i32) -> Result<String>;
}

/// `Skills.RUNECRAFTING`.
const RUNECRAFTING: i32 = 20;

/// A registered `on` handler of RunecraftingGuildListeners: `item` is the
/// item's id and slot for the hats.
pub fn handle<H: Host>(
    h: &mut H,
    p: &H::P,
    handler: Handler,
    id: i32,
    at: Option<Loc>,
    slot: i32,
) -> Result<bool> {
    match handler {
        Handler::Portal => {
            let loc = h.location(p)?;
            if loc[1] < 4000 {
                if h.static_level(p, RUNECRAFTING)? < 50 {
                    h.message(
                        p,
                        "You need level 50 Runecrafting to access the Runecrafting Guild.",
                    )?;
                    return Ok(false);
                }
                h.face_scenery(p, id)?;
                h.teleport_rc_guild(p, GUILD_ENTRY)?;
                h.message(p, "You enter the portal.")?;
            } else {
                h.face_scenery(p, id)?;
                h.teleport_rc_guild(p, TOWER_EXIT)?;
                h.message(p, "You enter the portal.")?;
            }
            Ok(true)
        }
        Handler::Animate(anim) => {
            h.animate_scenery(id, at, anim)?;
            Ok(true)
        }
        Handler::Study => {
            h.open_interface(p, MAP)?;
            Ok(true)
        }
        Handler::Bookcase => {
            h.message(p, "You search the books...")?;
            h.message(p, "None of them look very interesting.")?;
            Ok(true)
        }
        Handler::Goggles | Handler::Operate => {
            if let Some(&(_, other)) = HATS.iter().find(|(hat, _)| *hat == id) {
                let container = if handler == Handler::Goggles {
                    Container::Inventory
                } else {
                    Container::Equipment
                };
                h.replace_slot(p, container, slot, other)?;
            }
            Ok(true)
        }
    }
}

/// The map table's `onUseWith`: the `when` over the talisman ids (the
/// registered ids are the tiaras, so no branch is taken by them).
pub fn use_on_map<H: Host>(h: &mut H, p: &H::P, used: i32) -> Result<bool> {
    let set: &[usize] = if used == ELEMENTAL_TALISMAN {
        &ELEMENTAL
    } else if used == OMNI_TALISMAN {
        &OMNI
    } else if let Some(n) = TALISMANS.iter().position(|(t, _, _)| *t == used) {
        return h
            .set_attribute(p, TALISMANS[n].1, Attr::Bool(true))
            .map(|_| true);
    } else {
        &[]
    };
    for &n in set {
        h.set_attribute(p, TALISMANS[n].1, Attr::Bool(true))?;
    }
    Ok(true)
}

/// `onOpen(RCGUILD_MAP_780)`.
pub fn open_map<H: Host>(h: &mut H, p: &H::P) -> Result<bool> {
    h.open_single_tab(p, MAP_SIDE)?;
    for n in OPEN_ORDER {
        let (_, attr, child) = TALISMANS[n];
        if h.attribute(p, attr, Attr::Bool(false))?.bool()? {
            h.set_component_hidden(p, MAP, child, false)?;
        }
    }
    Ok(true)
}

/// `onClose(RCGUILD_MAP_780)`.
pub fn close_map<H: Host>(h: &mut H, p: &H::P) -> Result<bool> {
    h.close_single_tab(p)?;
    Ok(true)
}

/// `onOpen(RCGUILD_SIDE_778)`.
pub fn open_side<H: Host>(h: &mut H, p: &H::P) -> Result<bool> {
    let items = h.inventory(p)?;
    h.generate_items(p, &items, &["Use"], MAP_SIDE, 0, 7, 4)?;
    Ok(true)
}

/// `on(RCGUILD_SIDE_778)`: use (155) shows the talisman's altars, examine
/// (9) sends the item's examine.
pub fn side_button<H: Host>(h: &mut H, p: &H::P, opcode: i32, slot: i32) -> Result<bool> {
    let items = h.inventory(p)?;
    let id = usize::try_from(slot)
        .ok()
        .and_then(|s| items.get(s).copied())
        .ok_or_else(|| Error::Binding(format!("inventory slot {slot}")))?
        .ok_or(Error::Null)?
        .0;
    if opcode == 155 {
        let set: &[usize] = if id == ELEMENTAL_TALISMAN {
            &ELEMENTAL
        } else if id == OMNI_TALISMAN {
            &OMNI
        } else if let Some(n) = TALISMANS.iter().position(|(t, _, _)| *t == id) {
            h.set_component_hidden(p, MAP, TALISMANS[n].2, false)?;
            &[]
        } else {
            &[]
        };
        for &n in set {
            h.set_component_hidden(p, MAP, TALISMANS[n].2, false)?;
        }
    }
    if opcode == 9 {
        let examine = h.examine(id)?;
        h.message(p, &examine)?;
    }
    Ok(true)
}

/// `TokenExchangeInterface.ShopItem`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShopItem {
    pub id: i32,
    pub price: i32,
    pub name: &'static str,
}

/// `getItem(buttonID)`.
pub fn shop_item(button: i32) -> ShopItem {
    let (id, price, name) = match button {
        6 => (1438, 50, "Air talisman"),
        13 => (1448, 50, "Mind talisman"),
        15 => (1444, 50, "Water talisman"),
        10 => (1440, 50, "Earth talisman"),
        11 => (1442, 50, "Fire talisman"),
        7 => (1446, 50, "Body talisman"),
        9 => (1454, 125, "Cosmic talisman"),
        8 => (1452, 125, "Chaos talisman"),
        14 => (1462, 125, "Nature talisman"),
        12 => (1458, 125, "Law talisman"),
        36 => (13625, 1000, "Blue hat"),
        39 => (13624, 1000, "Blue robe"),
        42 => (13627, 1000, "Blue bottoms"),
        45 => (13628, 1000, "Blue gloves"),
        37 => (13615, 1000, "Yellow hat"),
        40 => (13614, 1000, "Yellow robe"),
        43 => (13617, 1000, "Yellow bottoms"),
        46 => (13618, 1000, "Yellow gloves"),
        38 => (13620, 1000, "Green hat"),
        41 => (13619, 1000, "Green robe"),
        44 => (13622, 1000, "Green bottoms"),
        47 => (13623, 1000, "Green gloves"),
        72 => (13599, 30, "Air altar tab"),
        80 => (13600, 32, "Mind altar tab"),
        83 => (13601, 34, "Water altar tab"),
        77 => (13602, 36, "Earth altar tab"),
        78 => (13603, 37, "Fire altar tab"),
        73 => (13604, 38, "Body altar tab"),
        75 => (13605, 39, "Cosmic altar tab"),
        74 => (13606, 40, "Chaos altar tab"),
        81 => (13611, 41, "Astral altar tab"),
        82 => (13607, 42, "Nature altar tab"),
        79 => (13608, 43, "Law altar tab"),
        76 => (13609, 44, "Death altar tab"),
        84 => (13610, 45, "Blood altar tab"),
        85 => (13598, 15, "RC guild tab"),
        114 => (13629, 10000, "Runecrafting staff"),
        115 => (7937, 1, "Pure essence"),
        _ => (0, 0, ""),
    };
    ShopItem { id, price, name }
}

fn tokens_text<H: Host>(h: &mut H, p: &H::P) -> Result<()> {
    let tokens = h.amount_in_inventory(p, TOKEN)?;
    h.interface_text(p, EXCHANGE, TOKENS_INV, &format!("Tokens: {tokens}"))
}

/// `onOpen(RCGUILD_REWARDS_779)`.
pub fn open_exchange<H: Host>(h: &mut H, p: &H::P) -> Result<bool> {
    tokens_text(h, p)?;
    Ok(true)
}

/// `on(RCGUILD_REWARDS_779)`.
pub fn exchange_button<H: Host>(h: &mut H, p: &H::P, opcode: i32, button: i32) -> Result<bool> {
    if opcode == 155 && button != BUY_BUTTON {
        let item = shop_item(button);
        h.set_attribute(p, SELECTED_ITEM, Attr::Int(item.id))?;
        tokens_text(h, p)?;
        h.interface_text(p, EXCHANGE, ITEM_BUY, &format!("{} (1)", item.name))?;
        h.set_attribute(p, SELECTED_QTY, Attr::Int(1))?;
        h.set_attribute(p, PURCH_PRICE, Attr::Int(item.price))?;
    } else if opcode == 196 && button != BUY_BUTTON {
        let item = shop_item(button);
        h.set_attribute(p, SELECTED_ITEM, Attr::Int(item.id))?;
        h.amount_prompt(p, "Enter the amount to buy:", item)?;
    }
    if button == BUY_BUTTON {
        let selected = h.attribute(p, SELECTED_ITEM, Attr::Int(0))?.int()?;
        let quantity = h.attribute(p, SELECTED_QTY, Attr::Int(0))?.int()?;
        let price = h.attribute(p, PURCH_PRICE, Attr::Int(0))?.int()?;
        if selected != 0 && quantity > 0 {
            attempt_purchase(h, p, selected, price, quantity)?;
            h.remove_attribute(p, SELECTED_ITEM)?;
            h.remove_attribute(p, SELECTED_QTY)?;
            h.remove_attribute(p, PURCH_PRICE)?;
        } else {
            h.send_dialogue(p, "Please select an item first.")?;
        }
    }
    Ok(true)
}

/// The X prompt's answer (`sendInputDialogue`'s handler).
pub fn exchange_input<H: Host>(h: &mut H, p: &H::P, item: ShopItem, amount: i32) -> Result<()> {
    let price = item.price.wrapping_mul(amount);
    if amount > 0 {
        h.set_attribute(p, SELECTED_QTY, Attr::Int(amount))?;
        h.set_attribute(p, PURCH_PRICE, Attr::Int(price))?;
        tokens_text(h, p)?;
        h.interface_text(p, EXCHANGE, ITEM_BUY, &format!("{} ({amount})", item.name))?;
    }
    Ok(())
}

/// `attemptPurchase(player, item, price, qty)`.
fn attempt_purchase<H: Host>(h: &mut H, p: &H::P, item: i32, price: i32, qty: i32) -> Result<()> {
    if h.amount_in_inventory(p, TOKEN)? < price {
        return h.send_dialogue(p, "You don't have enough tokens for that.");
    }
    if h.inventory_add(p, item, qty)? {
        h.remove_item(p, TOKEN, price)?;
        tokens_text(h, p)?;
        h.interface_text(p, EXCHANGE, ITEM_BUY, "")?;
        h.message(p, "Your purchase has been added to your inventory.")
    } else {
        h.send_dialogue(p, "You don't have enough inventory space for that.")
    }
}
