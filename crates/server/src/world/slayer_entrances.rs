//! The Slayer Tower doors and the slayer dungeon entrances:
//! `SlayerTowerPlugin` and `SlayerPlugin` (their scenery option handlers,
//! the keys `newInstance` puts on definitions, SlayerPlugin's
//! `getDestination` and the eight Bryne dig actions it registers with
//! DigSpadeHandler).
//!
//! Differential corpus: `fixtures/slayer-entrances`
//! (oracle/slayer-entrances), replayed by `tests/slayer_entrances.rs` over
//! these functions with the oracle's declared state. Every outside call is
//! a [`Host`] method.

/// The two classes, and SmokeDungeon's well and rope handler
/// (`SmokeDungeon$2`, world::smoke_dungeon), which its `newInstance`
/// defines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    Tower,
    Slayer,
    Smoke,
}
impl Class {
    pub const ALL: [Class; 3] = [Class::Tower, Class::Slayer, Class::Smoke];
    /// The handler's class name.
    pub fn class(self) -> &'static str {
        match self {
            Class::Tower => "content.global.skill.slayer.SlayerTowerPlugin",
            Class::Slayer => "content.global.skill.slayer.SlayerPlugin",
            Class::Smoke => crate::world::smoke_dungeon::HANDLER_CLASS,
        }
    }
    /// The scanned class whose `newInstance` registers the handler.
    pub fn scanned(self) -> &'static str {
        match self {
            Class::Smoke => crate::world::smoke_dungeon::CLASS,
            other => other.class(),
        }
    }
    /// `newInstance`'s `SceneryDefinition.forId(id).getHandlers().put(key,
    /// this)` lines, in its order.
    pub fn keys(self) -> &'static [(i32, &'static str)] {
        match self {
            Class::Tower => &[
                (4490, "option:open"),
                (4487, "option:open"),
                (4492, "option:close"),
                (10527, "option:open"),
                (10529, "option:open"),
            ],
            Class::Slayer => &[
                (8785, "option:climb-up"),
                (23158, "option:exit"),
                (23157, "option:exit"),
                (15767, "option:enter"),
                (15811, "option:exit"),
                (15812, "option:exit"),
            ],
            Class::Smoke => &crate::world::smoke_dungeon::KEYS,
        }
    }
    /// The class by its scanned name.
    pub fn of_class(class: &str) -> Option<Class> {
        Class::ALL.into_iter().find(|c| c.class() == class)
    }
}

/// SlayerTowerPlugin's `LOCATIONS`: the two statues.
pub const STATUES: [[i32; 3]; 2] = [[3430, 3534, 0], [3426, 3534, 0]];
/// `OPEN_ID` and `CLOSED_ID`.
pub const OPEN_ID: i32 = 5117;
pub const CLOSED_ID: i32 = 5116;
/// SlayerPlugin's `BRYNE_DIGS`, in source order.
pub const BRYNE_DIGS: [[i32; 3]; 8] = [
    [2749, 3733, 0],
    [2748, 3733, 0],
    [2747, 3733, 0],
    [2747, 3734, 0],
    [2747, 3735, 0],
    [2747, 3736, 0],
    [2748, 3736, 0],
    [2749, 3736, 0],
];
/// The Bryne dig's teleport and its two messages.
pub const BRYNE_PIT: [i32; 3] = [2697, 10119, 0];
pub const BRYNE_MESSAGES: [&str; 2] = [
    "You dig a hole...",
    "...And fall into a dark and slimy pit!",
];
/// `Quests.CABIN_FEVER`'s name.
pub const CABIN_FEVER: &str = "CABIN_FEVER";

#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    /// A NullPointerException.
    Null,
    /// A failure of the binding, not of the original.
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

/// The scenery of the option.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Node {
    pub id: i32,
    pub location: [i32; 3],
}

pub trait Host {
    /// ContentAPI `handleAutowalkDoor(player, door)` (its answer is not
    /// read).
    fn autowalk(&mut self, door: &Node) -> Result<()>;
    /// `RegionManager.getObject(location)`: the id of the object there.
    fn object_at(&mut self, at: [i32; 3]) -> Result<Option<i32>>;
    /// `SceneryBuilder.replace(object, object.transform(id))`.
    fn replace(&mut self, from: i32, at: [i32; 3], to: i32) -> Result<()>;
    /// `player.teleport(location)`.
    fn teleport(&mut self, to: [i32; 3]) -> Result<()>;
    /// `player.sendMessages(messages)`.
    fn messages(&mut self, lines: &[&str]) -> Result<()>;
    /// ContentAPI `hasRequirement(player, quest)` (message true).
    fn has_requirement(&mut self, quest: &str) -> Result<bool>;
}

/// The class's `handle(player, node, option)`: always true.
pub fn handle<H: Host + ?Sized>(h: &mut H, class: Class, node: &Node) -> Result<bool> {
    match class {
        Class::Tower => {
            if matches!(node.id, 4490 | 4487 | 10527 | 10529) {
                h.autowalk(node)?;
                switch_statue(h)?;
            }
        }
        Class::Slayer => match node.id {
            // Outside of the trapdoor in East Ardougne.
            8785 => h.teleport([2543, 3327, 0])?,
            // Outside the brine rat cave.
            23158 | 23157 => h.teleport([2729, 3733, 0])?,
            15767 => {
                if !h.has_requirement(CABIN_FEVER)? {
                    return Ok(true);
                }
                h.teleport([3748, 9373, 0])?;
            }
            15811 | 15812 => h.teleport([3749, 2973, 0])?,
            _ => {}
        },
        // SmokeDungeon$2.handle: `setTeleportLocation`, then one message.
        Class::Smoke => {
            if let Some((to, message)) = crate::world::smoke_dungeon::climb(node.id) {
                h.teleport(to)?;
                h.messages(&[message])?;
            }
        }
    }
    Ok(true)
}

/// SlayerTowerPlugin's `switchStatue()`.
fn switch_statue<H: Host + ?Sized>(h: &mut H) -> Result<()> {
    for at in STATUES {
        if let Some(id) = h.object_at(at)? {
            let to = if id == OPEN_ID { CLOSED_ID } else { OPEN_ID };
            h.replace(id, at, to)?;
        }
    }
    Ok(())
}

/// The class's `getDestination(player, node)`: SlayerPlugin's brine rat
/// cave exits lead inside the cave; anything else is null.
pub fn destination(class: Class, node: &Node) -> Option<[i32; 3]> {
    match class {
        Class::Slayer if matches!(node.id, 23158 | 23157) => Some([2690, 10124, 0]),
        _ => None,
    }
}

/// A Bryne dig action's `run(player)`.
pub fn bryne_dig<H: Host + ?Sized>(h: &mut H) -> Result<()> {
    h.teleport(BRYNE_PIT)?;
    h.messages(&BRYNE_MESSAGES)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classes_round_trip() {
        for class in Class::ALL {
            assert_eq!(Class::of_class(class.class()), Some(class));
        }
        assert_eq!(Class::of_class("x"), None);
    }
}
