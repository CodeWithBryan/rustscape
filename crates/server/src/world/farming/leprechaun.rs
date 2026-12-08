//! The tool leprechauns: `ToolLeprechaunInterface` (the tool store, an
//! InterfaceListener on the farming tools interface and its side tab),
//! `LeprechaunNoter` (a crop used on a leprechaun) and
//! `ToolLeprechaunHandler` (the NPCs' "exchange" and "teleport" options),
//! over [`Store`]. The leprechauns' dialogues are content-kit ports
//! (`world::content::global::tool_leprechaun_*`).
//!
//! The store lives in saved varbits (1435-1443 and 1848), as in the
//! original: nothing is cached here.
use super::{Host, Plantable, Result};

/// `Components.FARMING_TOOLS_125`.
pub const FARMING_TOOLS: i32 = 125;
/// `Components.FARMING_TOOLS_SIDE_126`.
pub const TOOLS_SIDE: i32 = 126;
/// `TL_IDS` and `LeprechaunNoter.LEPRECHAUNS`, in their order.
pub const LEPRECHAUNS: [i32; 4] = [3021, 8000, 4965, 2861];
/// `NPCs.TOOL_LEPRECHAUN_3021`.
pub const TOOL_LEPRECHAUN: i32 = 3021;

pub const INTERFACE_CLASS: &str = "content.global.skill.farming.ToolLeprechaunInterface";
pub const NOTER_CLASS: &str = "content.global.skill.farming.LeprechaunNoter";
pub const HANDLER_CLASS: &str = "content.global.skill.farming.ToolLeprechaunHandler";
/// `getClass().getSimpleName()` of the handler.
pub const HANDLER_SIMPLE_NAME: &str = "ToolLeprechaunHandler";
/// The options `ToolLeprechaunHandler.newInstance` sets, in its order.
pub const HANDLER_OPTIONS: [&str; 2] = ["option:exchange", "option:teleport"];

const RAKE: i32 = 5341;
const SEED_DIBBER: i32 = 5343;
const SPADE: i32 = 952;
const SECATEURS: i32 = 5329;
const MAGIC_SECATEURS: i32 = 7409;
const WATERING_CAN: i32 = 5331;
const TROWEL: i32 = 5325;
const BUCKET: i32 = 1925;
const COMPOST: i32 = 6032;
const SUPERCOMPOST: i32 = 6034;

const HAS_RAKE: i32 = 1435;
const HAS_DIBBER: i32 = 1436;
const HAS_SPADE: i32 = 1437;
const HAS_SECATEURS: i32 = 1438;
const WATERING_CAN_STORED: i32 = 1439;
const HAS_TROWEL: i32 = 1440;
const BUCKETS: i32 = 1441;
const COMPOSTS: i32 = 1442;
const SUPERCOMPOSTS: i32 = 1443;
const HAS_MAGIC_SECATEURS: i32 = 1848;

/// `FacialExpression.OLD_NORMAL` and `FRIENDLY`: their animation ids.
pub const OLD_NORMAL: i32 = 594;
pub const FRIENDLY: i32 = 9844;

/// `core.api.InputType`'s two kinds the store asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputKind {
    /// `sendInputDialogue(player, true, ...)`: NUMERIC.
    Numeric,
    /// `InputType.AMOUNT` (sets "parseamount").
    Amount,
}
impl InputKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Numeric => "NUMERIC",
            Self::Amount => "AMOUNT",
        }
    }
}

/// What an input dialogue's handler captured: the stack and the amounts
/// read before the prompt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pending {
    /// `doStackedDeposit`'s handler: `hasAmount` and `spaceLeft`.
    Deposit {
        item: i32,
        has_amount: i32,
        space_left: i32,
    },
    /// `doStackedWithdrawal`'s handler: `hasAmount`.
    Withdraw { item: i32, has_amount: i32 },
}

/// The value an input dialogue answered (`value as Int`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Input {
    Int(i32),
    Text(String),
}

/// One item of `player.inventory.toArray()` that is not null.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Held {
    pub id: i32,
    pub amount: i32,
}

/// What the item an item was used on is, as `LeprechaunNoter` reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Noting {
    /// `definition.isUnnoted`.
    pub unnoted: bool,
    /// `definition.noteId`.
    pub note_id: i32,
}

/// The calls the store, the noter and the handler make outside farming.
pub trait Store: Host {
    /// `setVarbit(player, id, value, true)`.
    fn set_saved_varbit(&mut self, id: i32, value: i32) -> Result<()>;
    /// `openSingleTab(player, component)`.
    fn open_single_tab(&mut self, component: i32) -> Result<()>;
    /// `closeTabInterface(player)`.
    fn close_tab_interface(&mut self) -> Result<()>;
    /// `sendMessage(player, text)`.
    fn message(&mut self, text: &str) -> Result<()>;
    /// `getItemName(id)` and `Item.name`: the definition's name.
    fn item_name(&mut self, id: i32) -> Result<String>;
    /// `freeSlots(player)`.
    fn free_slots(&mut self) -> Result<i32>;
    /// `hasSpaceFor(player, Item(id, amount))`.
    fn has_space_for(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `addItem(player, id, amount)`.
    fn add_item(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `removeItem(player, Item(id, amount))` (an id: amount 1).
    fn remove_item(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `inInventory(player, id, 1)`.
    fn in_inventory(&mut self, id: i32) -> Result<bool>;
    /// `amountInInventory(player, id)`.
    fn amount_in_inventory(&mut self, id: i32) -> Result<i32>;
    /// `player.inventory.toArray()` without the nulls, in slot order.
    fn inventory_items(&mut self) -> Result<Vec<Held>>;
    /// `sendInputDialogue(player, kind, "Enter the amount:", handler)`.
    fn input(&mut self, kind: InputKind, prompt: &str, pending: Pending) -> Result<()>;
    /// `item.definition.isUnnoted` and `noteId`.
    fn noting(&mut self, id: i32) -> Result<Noting>;
    /// `player.dialogueInterpreter.sendDialogues(npc, expression, message)`.
    fn npc_dialogue(&mut self, npc: i32, expression: i32, message: &str) -> Result<()>;
    /// `sendItemDialogue(player, id, message)`.
    fn item_dialogue(&mut self, id: i32, message: &str) -> Result<()>;
    /// `player.interfaceManager.open(Component(id))`.
    fn open_interface(&mut self, id: i32) -> Result<()>;
    /// `Vinesweeper.VinesweeperTeleport.teleport(npc, player)`.
    fn vinesweeper_teleport(&mut self, npc: i32) -> Result<()>;
}

// ------------------------------------------------- ToolLeprechaunInterface

/// `onOpen(FARMING_TOOLS)`.
pub fn on_open(h: &mut impl Store) -> Result<bool> {
    h.open_single_tab(TOOLS_SIDE)?;
    Ok(true)
}

/// `onClose(FARMING_TOOLS)`.
pub fn on_close(h: &mut impl Store) -> Result<bool> {
    h.close_tab_interface()?;
    Ok(true)
}

/// `getAmount(opcode)`.
pub fn amount_of(opcode: i32) -> i32 {
    match opcode {
        155 => 1,
        196 => 5,
        124 => -1,
        199 => -2,
        _ => 0,
    }
}

/// A flag of the store: (varbit, item).
fn flag(item: i32) -> i32 {
    match item {
        RAKE => HAS_RAKE,
        SEED_DIBBER => HAS_DIBBER,
        SPADE => HAS_SPADE,
        SECATEURS | MAGIC_SECATEURS => HAS_SECATEURS,
        _ => HAS_TROWEL,
    }
}
fn has(h: &mut impl Store, varbit: i32) -> Result<bool> {
    Ok(h.varbit(varbit)? == 1)
}
fn set(h: &mut impl Store, varbit: i32, value: bool) -> Result<()> {
    h.set_saved_varbit(varbit, value as i32)
}
fn stack_varbit(item: i32) -> i32 {
    match item {
        BUCKET => BUCKETS,
        COMPOST => COMPOSTS,
        _ => SUPERCOMPOSTS,
    }
}
fn update(h: &mut impl Store, item: i32, amount: i32) -> Result<()> {
    let varbit = stack_varbit(item);
    let now = h.varbit(varbit)?;
    h.set_saved_varbit(varbit, now.wrapping_add(amount))
}

/// `on(FARMING_TOOLS)`: a withdrawal.
pub fn withdraw_button(h: &mut impl Store, opcode: i32, button: i32) -> Result<bool> {
    match button {
        33 => withdraw(h, RAKE)?,
        34 => withdraw(h, SEED_DIBBER)?,
        35 => withdraw(h, SPADE)?,
        36 => {
            let sec = if h.varbit(HAS_MAGIC_SECATEURS)? == 1 {
                MAGIC_SECATEURS
            } else {
                SECATEURS
            };
            withdraw(h, sec)?;
        }
        37 => {
            if h.varbit(WATERING_CAN_STORED)? <= 0 {
                h.message("You haven't got a watering can stored in here!")?;
            } else {
                if h.free_slots()? == 0 {
                    h.message("You don't have enough space for that.")?;
                }
                let mut can = h.varbit(WATERING_CAN_STORED)?;
                if can == 1 {
                    can = 0;
                }
                if h.add_item(WATERING_CAN.wrapping_add(can), 1)? {
                    h.set_saved_varbit(WATERING_CAN_STORED, 0)?;
                }
            }
        }
        38 => withdraw(h, TROWEL)?,
        39 => stacked_withdrawal(h, BUCKET, amount_of(opcode))?,
        40 => stacked_withdrawal(h, COMPOST, amount_of(opcode))?,
        41 => stacked_withdrawal(h, SUPERCOMPOST, amount_of(opcode))?,
        _ => {}
    }
    Ok(true)
}

/// `on(TOOLS_SIDE)`: a deposit.
pub fn deposit_button(h: &mut impl Store, opcode: i32, button: i32) -> Result<bool> {
    match button {
        18 => deposit(h, RAKE)?,
        19 => deposit(h, SEED_DIBBER)?,
        20 => deposit(h, SPADE)?,
        21 => {
            if !h.in_inventory(SECATEURS)? && !h.in_inventory(MAGIC_SECATEURS)? {
                h.message("You haven't got any secateurs to store.")?;
            } else if !has(h, HAS_SECATEURS)? {
                if h.in_inventory(MAGIC_SECATEURS)? {
                    h.remove_item(MAGIC_SECATEURS, 1)?;
                    set(h, HAS_SECATEURS, true)?;
                    set(h, HAS_MAGIC_SECATEURS, true)?;
                } else {
                    h.remove_item(SECATEURS, 1)?;
                    set(h, HAS_SECATEURS, true)?;
                    set(h, HAS_MAGIC_SECATEURS, false)?;
                }
            } else {
                h.message("You cannot store more than one pair of secateurs in here.")?;
            }
        }
        22 => match highest_can(h)? {
            None => h.message("You haven't got a watering can to store.")?,
            Some(can) => {
                if h.varbit(WATERING_CAN_STORED)? <= 0 {
                    h.remove_item(can.id, can.amount)?;
                    let stored = match can.id {
                        5331 => 1,
                        5333..=5340 => can.id - 5331,
                        _ => 0,
                    };
                    h.set_saved_varbit(WATERING_CAN_STORED, stored)?;
                } else {
                    h.message("You cannot store more than one watering can in here.")?;
                }
            }
        },
        23 => deposit(h, TROWEL)?,
        24 => stacked_deposit(h, BUCKET, amount_of(opcode))?,
        25 => stacked_deposit(h, COMPOST, amount_of(opcode))?,
        26 => stacked_deposit(h, SUPERCOMPOST, amount_of(opcode))?,
        _ => {}
    }
    Ok(true)
}

/// `getHighestCan`: the inventory's watering can with the highest id.
fn highest_can(h: &mut impl Store) -> Result<Option<Held>> {
    let mut highest = Held { id: 0, amount: 1 };
    for item in h.inventory_items()? {
        if h.item_name(item.id)?.contains("Watering") && item.id > highest.id {
            highest = item;
        }
    }
    Ok((highest.id != 0).then_some(highest))
}

/// "any" for a plural name, "a" otherwise.
fn determiner(h: &mut impl Store, item: i32) -> Result<&'static str> {
    Ok(if h.item_name(item)?.to_lowercase().ends_with('s') {
        "any"
    } else {
        "a"
    })
}

/// `doWithdrawal`.
fn withdraw(h: &mut impl Store, item: i32) -> Result<()> {
    let varbit = flag(item);
    if !has(h, varbit)? {
        let determiner = determiner(h, item)?;
        let name = h.item_name(item)?.to_lowercase();
        return h.message(&format!(
            "You haven't got {determiner} {name} stored in here!"
        ));
    }
    if !h.has_space_for(item, 1)? {
        return h.message("You don't have enough space for that.");
    }
    set(h, varbit, false)?;
    h.add_item(item, 1)?;
    Ok(())
}

/// `doDeposit`.
fn deposit(h: &mut impl Store, item: i32) -> Result<()> {
    if !h.in_inventory(item)? {
        let determiner = determiner(h, item)?;
        let name = h.item_name(item)?.to_lowercase();
        return h.message(&format!("You haven't got {determiner} {name} to store."));
    }
    let varbit = flag(item);
    if !has(h, varbit)? {
        set(h, varbit, true)?;
        h.remove_item(item, 1)?;
    } else {
        let name = match item {
            RAKE => "rake".to_string(),
            SEED_DIBBER => "dibber".into(),
            SPADE => "spade".into(),
            TROWEL => "trowel".into(),
            _ => h.item_name(item)?.to_lowercase(),
        };
        h.message(&format!("You cannot store more than one {name} in here."))?;
    }
    Ok(())
}

/// "buckets", or the item's name.
fn stack_name(h: &mut impl Store, item: i32) -> Result<String> {
    if item == BUCKET {
        Ok("buckets".into())
    } else {
        Ok(h.item_name(item)?.to_lowercase())
    }
}

/// `doStackedDeposit`.
fn stacked_deposit(h: &mut impl Store, item: i32, amount: i32) -> Result<()> {
    let has_amount = h.amount_in_inventory(item)?;
    let mut final_amount = amount;
    let cap: i32 = if item == BUCKET { 31 } else { 255 };
    let space_left = cap.wrapping_sub(h.varbit(stack_varbit(item))?);
    if has_amount == 0 {
        let name = stack_name(h, item)?;
        return h.message(&format!("You haven't got any {name} to store."));
    }
    if amount == -2 {
        return h.input(
            InputKind::Numeric,
            "Enter the amount:",
            Pending::Deposit {
                item,
                has_amount,
                space_left,
            },
        );
    }
    if amount == -1 {
        final_amount = has_amount;
        if final_amount > space_left {
            final_amount = space_left;
        }
    }
    if final_amount > has_amount {
        final_amount = has_amount;
    }
    if final_amount > space_left {
        if item == BUCKET {
            h.message("You can't store that many buckets in here.")?;
        } else {
            let name = h.item_name(item)?.to_lowercase();
            h.message(&format!("You can't store that much {name} in here."))?;
        }
        return Ok(());
    }
    h.remove_item(item, final_amount)?;
    update(h, item, final_amount)
}

/// `doStackedWithdrawal`.
fn stacked_withdrawal(h: &mut impl Store, item: i32, amount: i32) -> Result<()> {
    let has_amount = h.varbit(stack_varbit(item))?;
    let mut final_amount = amount;
    if has_amount == 0 {
        let name = stack_name(h, item)?;
        return h.message(&format!("You haven't got any {name} stored in here!"));
    }
    if amount == -2 {
        return h.input(
            InputKind::Amount,
            "Enter the amount:",
            Pending::Withdraw { item, has_amount },
        );
    }
    if amount == -1 {
        final_amount = h.free_slots()?;
    }
    if final_amount > has_amount {
        final_amount = has_amount;
    }
    if !h.has_space_for(item, final_amount)? || final_amount == 0 {
        return h.message("You don't have enough inventory space for that.");
    }
    h.add_item(item, final_amount)?;
    update(h, item, final_amount.wrapping_neg())
}

/// An input dialogue's handler with the value it was answered.
pub fn input(h: &mut impl Store, pending: Pending, value: &Input) -> Result<()> {
    // `value as Int`.
    let Input::Int(value) = value else {
        return Err(super::Error::Cast);
    };
    let mut amt = *value;
    match pending {
        Pending::Deposit {
            item,
            has_amount,
            space_left,
        } => {
            if amt > has_amount {
                amt = has_amount;
            }
            if amt > space_left {
                amt = space_left;
            }
            if h.remove_item(item, amt)? {
                update(h, item, amt)?;
            }
        }
        Pending::Withdraw { item, has_amount } => {
            if amt > has_amount {
                amt = has_amount;
            }
            if amt > h.free_slots()? {
                amt = h.free_slots()?;
            }
            if amt <= 0 {
                h.message("You don't have enough inventory space for that.")?;
            } else {
                h.add_item(item, amt)?;
                update(h, item, amt.wrapping_neg())?;
            }
        }
    }
    Ok(())
}

// ------------------------------------------------------- LeprechaunNoter

/// `LeprechaunNoter.CROPS`: every plantable's harvest item.
pub fn crops() -> Vec<i32> {
    Plantable::all().map(|p| p.row().harvest_item).collect()
}

/// `onUseAnyWith(IntType.NPC, *LEPRECHAUNS)`: `item` used on the NPC `npc`.
pub fn note(h: &mut impl Store, item: i32, npc: i32) -> Result<bool> {
    let expression = if npc == TOOL_LEPRECHAUN {
        OLD_NORMAL
    } else {
        FRIENDLY
    };
    let noting = h.noting(item)?;
    if !noting.unnoted {
        h.npc_dialogue(npc, expression, "That IS a banknote!")?;
    } else if !crops().contains(&item) || h.noting(item)?.note_id < 0 {
        h.npc_dialogue(npc, expression, "Nay, I can't turn that into a banknote.")?;
    } else {
        let amt = h.amount_in_inventory(item)?;
        if h.remove_item(item, amt)? {
            // `usedItem.noteChange`.
            let note = h.noting(item)?.note_id;
            let change = if note > -1 { note } else { item };
            h.add_item(change, amt)?;
        }
        h.item_dialogue(item, "The leprechaun exchanges your items for banknotes.")?;
    }
    Ok(true)
}

// ------------------------------------------------- ToolLeprechaunHandler

/// `handle(player, node, option)` on a leprechaun (`None`: a null node).
pub fn handle(h: &mut impl Store, npc: Option<i32>, option: &str) -> Result<bool> {
    let Some(npc) = npc else {
        return Ok(false);
    };
    match option {
        "exchange" => h.open_interface(FARMING_TOOLS)?,
        "teleport" => h.vinesweeper_teleport(npc)?,
        _ => {}
    }
    Ok(true)
}
