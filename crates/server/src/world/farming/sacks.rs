//! `BasketsAndSacks` (the produce sacks and fruit baskets: each filled
//! container's id) and `SackBasketOptionHandler` ("fill", "empty" and
//! "remove-one" on the containers, "fill" on the empty sack and basket),
//! over [`Sacks`].
use super::{Error, Result};

pub const CLASS: &str = "content.global.skill.farming.SackBasketOptionHandler";
/// `getClass().getSimpleName()` of the handler.
pub const SIMPLE_NAME: &str = "SackBasketOptionHandler";
pub const EMPTY_SACK: i32 = 5418;
pub const BASKET: i32 = 5376;

/// `BasketsAndSacks`: name, `produceID`, `baseContainer`, `capacity`.
pub const BASKETS_AND_SACKS: [(&str, i32, i32, i32); 8] = [
    ("POTATO", 1942, 5420, 10),
    ("ONION", 1957, 5440, 10),
    ("CABBAGE", 1965, 5460, 10),
    ("APPLE", 1955, 5378, 5),
    ("BANANA", 1963, 5408, 5),
    ("ORANGE", 2108, 5388, 5),
    ("STRAWBERRY", 5504, 5398, 5),
    ("TOMATO", 1982, 5960, 5),
];
/// The handler's `fruit`, in its order.
const FRUIT: [i32; 5] = [2108, 1955, 1963, 5504, 1982];
/// The handler's `produce`, in its order.
const PRODUCE: [i32; 3] = [1942, 1957, 1965];

/// A `BasketsAndSacks` constant by ordinal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Container(pub usize);
impl Container {
    pub fn produce(self) -> i32 {
        BASKETS_AND_SACKS[self.0].1
    }
    /// `containers`: `baseContainer + i * 2` for each of `capacity`.
    pub fn containers(self) -> Vec<i32> {
        let (_, _, base, capacity) = BASKETS_AND_SACKS[self.0];
        (0..capacity).map(|i| base + i * 2).collect()
    }
    /// `checkWhich(id)`: `containers.indexOf(id)`.
    pub fn which(self, id: i32) -> i32 {
        self.containers()
            .iter()
            .position(|c| *c == id)
            .map_or(-1, |i| i as i32)
    }
    /// `forId(itemId)`: a produce id or a container id (the map's last put).
    pub fn for_id(id: i32) -> Option<Self> {
        let mut found = None;
        for (i, row) in BASKETS_AND_SACKS.iter().enumerate() {
            if row.1 == id {
                found = Some(Self(i));
            }
        }
        for i in 0..BASKETS_AND_SACKS.len() {
            if Self(i).containers().contains(&id) {
                found = Some(Self(i));
            }
        }
        found
    }
    fn empty_item(self) -> i32 {
        if PRODUCE.contains(&self.produce()) {
            EMPTY_SACK
        } else {
            BASKET
        }
    }
}

/// The item definitions' option keys `newInstance` sets, in its order.
pub fn handler_keys() -> Vec<(i32, &'static str)> {
    let mut out = Vec::new();
    for i in 0..BASKETS_AND_SACKS.len() {
        for id in Container(i).containers() {
            for key in ["option:fill", "option:empty", "option:remove-one"] {
                out.push((id, key));
            }
        }
    }
    out.push((EMPTY_SACK, "option:fill"));
    out.push((BASKET, "option:fill"));
    out
}

/// The calls the handler makes on the player.
pub trait Sacks {
    /// `player.sendMessage(message)`.
    fn message(&mut self, text: &str) -> Result<()>;
    /// `player.inventory.contains(id, amount)`.
    fn contains(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `player.inventory.getAmount(id)`.
    fn amount(&mut self, id: i32) -> Result<i32>;
    /// `player.inventory.hasSpaceFor(Item(id, amount))`.
    fn has_space_for(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `player.inventory.remove(Item(id, amount))`.
    fn remove(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `player.inventory.add(Item(id, amount))`.
    fn add(&mut self, id: i32, amount: i32) -> Result<bool>;
}

/// `handle(player, node, option)`: `item` the clicked item (id, amount),
/// `None` for a null node.
pub fn handle(h: &mut impl Sacks, item: Option<(i32, i32)>, option: &str) -> Result<bool> {
    let Some(item) = item else {
        return Ok(false);
    };
    match option {
        "fill" => fill(h, item)?,
        "empty" => empty(h, item)?,
        "remove-one" => take_one(h, item)?,
        _ => {}
    }
    Ok(true)
}

/// `getAppropriateProduce(player, containerID)`.
fn appropriate(h: &mut impl Sacks, container: i32) -> Result<Option<(i32, i32)>> {
    let produce = match Container::for_id(container) {
        None => {
            let list: &[i32] = if container == EMPTY_SACK {
                &PRODUCE
            } else {
                &FRUIT
            };
            let mut selected = 0;
            for &i in list {
                if h.contains(i, 1)? {
                    selected = i;
                    break;
                }
            }
            selected
        }
        Some(c) => c.produce(),
    };
    if produce == 0 {
        return Ok(None);
    }
    Ok(Some((produce, h.amount(produce)?)))
}

fn fill(h: &mut impl Sacks, item: (i32, i32)) -> Result<()> {
    let id = item.0;
    let Some((produce, mut amount)) = appropriate(h, id)? else {
        return Ok(());
    };
    let Some(container) = Container::for_id(id).or_else(|| Container::for_id(produce)) else {
        return Ok(());
    };
    let containers = container.containers();
    let last = containers.last() == Some(&id);
    let specific = container.which(id);
    let max = containers.len() as i32 - 1;
    if last {
        return h.message("This is already full.");
    }
    if specific.wrapping_add(amount) > max {
        amount = max.wrapping_sub(specific);
    }
    if h.remove(produce, amount)? && h.remove(item.0, item.1)? {
        let index = specific.wrapping_add(amount);
        let next = usize::try_from(index)
            .ok()
            .and_then(|i| containers.get(i))
            .ok_or(Error::Index)?;
        h.add(*next, 1)?;
    }
    Ok(())
}

fn empty(h: &mut impl Sacks, item: (i32, i32)) -> Result<()> {
    let Some(container) = Container::for_id(item.0) else {
        return Ok(());
    };
    let empty = container.empty_item();
    let back = (container.produce(), container.which(item.0).wrapping_add(1));
    if !h.has_space_for(back.0, back.1)? {
        return h.message("You don't have enough inventory space to do this.");
    }
    if h.remove(item.0, item.1)? {
        h.add(empty, 1)?;
        h.add(back.0, back.1)?;
    }
    Ok(())
}

fn take_one(h: &mut impl Sacks, item: (i32, i32)) -> Result<()> {
    let Some(container) = Container::for_id(item.0) else {
        return Ok(());
    };
    let empty = container.empty_item();
    let containers = container.containers();
    let first = containers.first() == Some(&item.0);
    let produce = container.produce();
    if !h.has_space_for(produce, 1)? {
        return h.message("You don't have enough inventory space to do this.");
    }
    if h.remove(item.0, item.1)? {
        if first {
            h.add(empty, 1)?;
        } else {
            let index = container.which(item.0).wrapping_sub(1);
            let previous = usize::try_from(index)
                .ok()
                .and_then(|i| containers.get(i))
                .ok_or(Error::Index)?;
            h.add(*previous, 1)?;
        }
        h.add(produce, 1)?;
    }
    Ok(())
}
