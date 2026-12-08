//! `content.global.skill.crafting.TanningProduct` (the table, `forId`,
//! `forItemId`, `open` and `tan`), `content.global.handlers.iface.
//! TanningInterface` (its `on(324)` listener) and the tanner's "trade" of
//! `content.region.asgarnia.handlers.CraftingGuildListeners`.
//!
//! Differential corpus: the tanning cases of `fixtures/crafting-armour`
//! (oracle/crafting-armour), replayed by `tests/crafting_armour.rs` over
//! these functions with the oracle's declared state. Every outside call is
//! a [`Host`] method.
pub use super::crafting_armour::{Error, Result};

/// `TanningInterface`'s interface (also what `open` opens).
pub const INTERFACE: i32 = 324;
/// `Items.COINS_995`.
pub const COINS: i32 = 995;
/// `NPCs.TANNER_804`, Ellis (2824) and Sbott (1041): the NPCs whose "trade"
/// Shops' listener answers with `TanningProduct.open`.
pub const TANNER: i32 = 804;
/// `DiaryType.LUMBRIDGE`'s name, with the level and task soft leather
/// finishes.
pub const LUMBRIDGE: &str = "LUMBRIDGE";

/// A `TanningProduct` constant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Product {
    pub name: &'static str,
    pub button: i32,
    pub item: i32,
    pub product: i32,
}

const fn row(name: &'static str, button: i32, item: i32, product: i32) -> Product {
    Product {
        name,
        button,
        item,
        product,
    }
}

/// `TanningProduct.values()`, in declaration order.
pub const PRODUCTS: [Product; 8] = [
    row("SOFT_LEATHER", 1, 1739, 1741),
    row("HARD_LEATHER", 2, 1739, 1743),
    row("SNAKESKIN", 3, 6287, 6289),
    row("SNAKESKIN2", 4, 7801, 6289),
    row("GREEN_DHIDE", 5, 1753, 1745),
    row("BLUEDHIDE", 6, 1751, 2505),
    row("REDDHIDE", 7, 1749, 2507),
    row("BLACKDHIDE", 8, 1747, 2509),
];

/// `TanningProduct.forId(id)`: the first with the button.
pub fn for_id(id: i32) -> Option<&'static Product> {
    PRODUCTS.iter().find(|p| p.button == id)
}

/// `TanningProduct.forItemId(id)`: the first with the item.
pub fn for_item_id(id: i32) -> Option<&'static Product> {
    PRODUCTS.iter().find(|p| p.item == id)
}

/// What the bodies ask of the world, for one player.
pub trait Host {
    /// `player.getInterfaceManager().open(new Component(id))`.
    fn open_interface(&mut self, id: i32) -> Result<()>;
    /// `player.getInterfaceManager().close()`.
    fn close_interface(&mut self) -> Result<()>;
    /// `player.getInventory().getAmount(new Item(id))`.
    fn amount(&mut self, id: i32) -> Result<i32>;
    /// `player.getInventory().contains(id, amount)`.
    fn contains(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `player.getInventory().remove(new Item(id, amount))`.
    fn remove(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `player.getInventory().add(new Item(id, amount))`; not read.
    fn add(&mut self, id: i32, amount: i32) -> Result<()>;
    /// `ItemDefinition.forId(id).getName()` (`None` for a null name).
    fn definition_name(&mut self, id: i32) -> Result<Option<String>>;
    /// `player.getPacketDispatch().sendMessage(message)`.
    fn send_message(&mut self, message: &str) -> Result<()>;
    /// `player.getAchievementDiaryManager().finishTask(player, diary,
    /// level, task)`.
    fn finish_task(&mut self, diary: &str, level: i32, task: i32) -> Result<()>;
    /// ContentAPI `amountInInventory(player, id)`.
    fn amount_in_inventory(&mut self, id: i32) -> Result<i32>;
    /// ContentAPI `sendInputDialogue(player, true, prompt) { value -> ..}`:
    /// the callback is [`input`] with the product.
    fn send_input_dialogue(
        &mut self,
        prompt: &str,
        product: Option<&'static Product>,
    ) -> Result<()>;
}

/// `TanningProduct.open(player, npc)`: the npc is not read.
pub fn open<H: Host + ?Sized>(h: &mut H, _npc: i32) -> Result<()> {
    h.open_interface(INTERFACE)
}

fn lower_name<H: Host + ?Sized>(h: &mut H, id: i32) -> Result<String> {
    // `getName().toLowerCase()`: a null name is dereferenced.
    Ok(h.definition_name(id)?.ok_or(Error::Null)?.to_lowercase())
}

/// `TanningProduct.tan(player, amount, def)`: `def` none is a null
/// product.
pub fn tan<H: Host + ?Sized>(
    h: &mut H,
    mut amount: i32,
    def: Option<&'static Product>,
) -> Result<()> {
    let def = def.ok_or(Error::Null)?;
    if amount > h.amount(def.item)? {
        amount = h.amount(def.item)?;
    }
    let coins: i32 = match def.name {
        "SOFT_LEATHER" => 1,
        "HARD_LEATHER" => 3,
        "SNAKESKIN" => 15,
        _ => 20,
    };
    if amount == 0 {
        return Ok(());
    }
    if !h.contains(def.item, amount)? {
        let name = lower_name(h, def.item)?;
        return h.send_message(&format!("You don't have any {name} to tan."));
    }
    h.close_interface()?;
    let cost = coins.wrapping_mul(amount);
    if !h.contains(COINS, cost)? {
        return h.send_message("You don't have enough coins to tan that many.");
    }
    if h.remove(COINS, cost)? && h.remove(def.item, amount)? {
        h.add(def.product, amount)?;
        if amount > 1 {
            let name = lower_name(h, def.item)?;
            h.send_message(&format!("The tanner tans {amount} {name}s for you."))?;
        } else {
            let name = lower_name(h, def.item)?;
            h.send_message(&format!("The tanner tans your {name}."))?;
        }
        if def.name == "SOFT_LEATHER" {
            h.finish_task(LUMBRIDGE, 1, 2)?;
        }
    } else {
        h.send_message("You don't have enough coins to tan that many.")?;
    }
    Ok(())
}

/// TanningInterface's `on(324)` listener: always true.
pub fn interface<H: Host + ?Sized>(h: &mut H, opcode: i32, button: i32) -> Result<bool> {
    let product = for_id(button);
    match opcode {
        155 => tan(h, 1, product)?,
        196 => tan(h, 5, product)?,
        124 => tan(h, 10, product)?,
        199 => h.send_input_dialogue("Enter the amount:", product)?,
        234 => {
            let item = product.ok_or(Error::Null)?.item;
            let amount = h.amount_in_inventory(item)?;
            tan(h, amount, product)?
        }
        _ => {}
    }
    Ok(true)
}

/// The input dialogue's callback: `TanningProduct.tan(player, value as
/// Int, product)`; `value` none is a value that is not an Int.
pub fn input<H: Host + ?Sized>(
    h: &mut H,
    value: Option<i32>,
    product: Option<&'static Product>,
) -> Result<()> {
    tan(h, value.ok_or(Error::Cast)?, product)
}

/// CraftingGuildListeners' `on(TANNER_804, NPC, "trade")`: always true.
pub fn tanner_trade<H: Host + ?Sized>(h: &mut H, npc: i32) -> Result<bool> {
    open(h, npc)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lookups_take_the_first_row() {
        assert_eq!(for_id(1).map(|p| p.name), Some("SOFT_LEATHER"));
        assert_eq!(for_item_id(1739).map(|p| p.name), Some("SOFT_LEATHER"));
        assert_eq!(for_item_id(6289), None);
        assert_eq!(for_id(9), None);
    }
}
