//! `BurdenInterfacePlugin`: the beast of burden's store (665, the
//! inventory) and withdraw (671, the beast's container) grids.
//!
//! The familiar and its container are the host's (`world::familiars` with
//! `BurdenBeast.transfer` and `withdrawAll`); this is only the button
//! dispatch. Replayed by the summoning corpus (`fixtures/summoning`).
pub use super::creation::{Error, Input, Result};

/// The store grid over the inventory.
pub const STORE_INTERFACE: i32 = 665;
/// The withdraw grid over the beast's container.
pub const WITHDRAW_INTERFACE: i32 = 671;
/// The withdraw grid's "Withdraw all" button.
pub const WITHDRAW_ALL_BUTTON: i32 = 29;
pub const CLASS: &str = "content.global.skill.summoning.familiar.BurdenInterfacePlugin";

/// What the original reads and calls. `withdraw` names the container:
/// the beast's (`beast.getContainer()`) or the inventory.
pub trait Host {
    type Item: Clone;
    /// `getFamiliarManager().hasFamiliar()`.
    fn has_familiar(&mut self) -> Result<bool>;
    /// `getFamiliarManager().getFamiliar().isBurdenBeast()`.
    fn is_burden_beast(&mut self) -> Result<bool>;
    /// `container.capacity()`.
    fn capacity(&mut self, withdraw: bool) -> Result<i32>;
    /// `container.get(slot)`, for a slot inside the capacity.
    fn get(&mut self, withdraw: bool, slot: i32) -> Result<Option<Self::Item>>;
    /// `container.getAmount(item)` (0 for null).
    fn amount(&mut self, withdraw: bool, item: Option<&Self::Item>) -> Result<i32>;
    /// `beast.transfer(item, amount, withdraw)`.
    fn transfer(&mut self, item: Option<Self::Item>, amount: i32, withdraw: bool) -> Result<()>;
    /// `beast.withdrawAll()`.
    fn withdraw_all(&mut self) -> Result<()>;
    /// `item.getDefinition().getExamine()`.
    fn examine(&mut self, item: &Self::Item) -> Result<Option<String>>;
    /// `sendMessage` (nothing for null).
    fn send_message(&mut self, message: &str) -> Result<()>;
    /// `sendInputDialogue(player, true, "Enter the amount:", handler)`.
    fn send_input(&mut self, prompt: Prompt<Self::Item>) -> Result<()>;
}

/// The X prompt's handler: what it transfers when answered.
#[derive(Clone, Debug, PartialEq)]
pub struct Prompt<I> {
    pub item: Option<I>,
    pub withdraw: bool,
}

/// `handle(player, component, opcode, button, slot, itemId)`.
pub fn handle<H: Host>(
    host: &mut H,
    component: i32,
    opcode: i32,
    button: i32,
    slot: i32,
) -> Result<bool> {
    if !host.has_familiar()? || !host.is_burden_beast()? {
        return Ok(false);
    }
    let withdraw = component == WITHDRAW_INTERFACE;
    let item = if slot >= 0 && slot < host.capacity(withdraw)? {
        host.get(withdraw, slot)?
    } else {
        None
    };
    if item.is_none() && button != WITHDRAW_ALL_BUTTON {
        return Ok(true);
    }
    match opcode {
        155 => {
            if button == WITHDRAW_ALL_BUTTON {
                host.withdraw_all()?;
            } else {
                host.transfer(item, 1, withdraw)?;
            }
            Ok(true)
        }
        196 => host.transfer(item, 5, withdraw).map(|()| true),
        124 => host.transfer(item, 10, withdraw).map(|()| true),
        199 => {
            let amount = host.amount(withdraw, item.as_ref())?;
            host.transfer(item, amount, withdraw).map(|()| true)
        }
        234 => {
            host.send_input(Prompt { item, withdraw })?;
            Ok(false)
        }
        168 => {
            let item = item.ok_or(Error::Null)?;
            if let Some(text) = host.examine(&item)? {
                host.send_message(&text)?;
            }
            Ok(true)
        }
        _ => Ok(false),
    }
}

/// The X prompt's handler: `beast.transfer(item, (int) value, withdraw)`;
/// a text answer is a ClassCastException.
pub fn input<H: Host>(host: &mut H, prompt: Prompt<H::Item>, value: &Input) -> Result<()> {
    match value {
        Input::Int(amount) => host.transfer(prompt.item, *amount, prompt.withdraw),
        Input::Text(_) => Err(Error::Cast),
    }
}
