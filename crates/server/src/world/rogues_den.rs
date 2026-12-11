//! `content.global.handlers.scenery.ThievingGuidePlugin`: the Rogues' Den
//! wall safes (7236 "crack"), the floor trap (7227 "disarm") and the door
//! (7256 "open"); the safe's `Pulse(3, player)` and its trap's
//! animation-reset `Pulse(1)`, both world pulses of `GameWorld.getPulser()`.
//!
//! Differential corpus: `fixtures/rogues-den` (oracle/rogues-den), replayed
//! by `tests/rogues_den.rs` over this module with the oracle's declared
//! state. Every outside call is a [`Host`] method.

/// The plugin's class (the class scan names it).
pub const CLASS: &str = "content.global.handlers.scenery.ThievingGuidePlugin";
/// The safe pulse's and the reset pulse's classes.
pub const CRACK_PULSE_CLASS: &str = "content.global.handlers.scenery.ThievingGuidePlugin$1";
pub const RESET_PULSE_CLASS: &str = "content.global.handlers.scenery.ThievingGuidePlugin$1$1";
/// The wall safe, the floor trap, the door and the cracked safe.
pub const SAFE: i32 = 7236;
pub const TRAP: i32 = 7227;
pub const DOOR: i32 = 7256;
pub const CRACKED_SAFE: i32 = 7238;
/// `newInstance`'s handler lines, in order.
pub const KEYS: [(i32, &str); 3] = [
    (SAFE, "option:crack"),
    (TRAP, "option:disarm"),
    (DOOR, "option:open"),
];
/// `Skills.THIEVING`.
pub const THIEVING: i32 = 17;
/// The level the safe asks, its experience and the stethoscope.
pub const LEVEL: i32 = 50;
pub const EXPERIENCE: f64 = 70.0;
pub const STETHOSCOPE: i32 = 5560;
/// `animations`: a failed crack, a successful one, the trap, the search.
pub const ANIMATIONS: [i32; 4] = [2247, 2248, 1113, 2244];
/// Brian O'Richard, who speaks at the door.
pub const DOOR_NPC: i32 = 2266;
pub const DOOR_LINES: [&str; 3] = [
    "And where do you think you're going? A little too eager",
    "I think. Come and talk to me before you go wandering",
    "around in there.",
];

/// A `ChanceItem(id, amount, amount, chanceRate)` of the loot tables.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Chance {
    pub id: i32,
    pub amount: i32,
    pub rate: f64,
}
const fn chance(id: i32, amount: i32, rate: f64) -> Chance {
    Chance { id, amount, rate }
}
/// `COINS` and `GEMS`, in the source's order.
pub const COINS: [Chance; 2] = [chance(995, 20, 90.0), chance(995, 40, 80.0)];
pub const GEMS: [Chance; 4] = [
    chance(1623, 1, 80.0),
    chance(1621, 1, 60.0),
    chance(1619, 1, 8.0),
    chance(1617, 1, 7.0),
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// An IndexOutOfBoundsException.
    Index,
    /// A NullPointerException.
    Null,
    /// A failure of the binding (a refusal in the live world).
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

/// An animation's priority (`new Animation(id)` is MID).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Priority {
    Mid,
    High,
}

/// The plugin's pulses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pulse {
    /// `new Pulse(3, player)` of "crack", with the roll's outcome.
    Crack { success: bool },
    /// `new Pulse(1)` of the trap: the animation reset.
    Reset,
}
impl Pulse {
    pub const fn delay(self) -> i32 {
        match self {
            Self::Crack { .. } => 3,
            Self::Reset => 1,
        }
    }
    /// Whether the player is the pulse's checked node.
    pub const fn checks_player(self) -> bool {
        matches!(self, Self::Crack { .. })
    }
    pub const fn class(self) -> &'static str {
        match self {
            Self::Crack { .. } => CRACK_PULSE_CLASS,
            Self::Reset => RESET_PULSE_CLASS,
        }
    }
    /// `pulse()`: always done after one run.
    pub fn pulse<H: Host + ?Sized>(self, h: &mut H) -> Result<bool> {
        match self {
            Self::Crack { success: true } => {
                handle_success(h)?;
                Ok(true)
            }
            Self::Crack { success: false } => {
                let trapped = h.random(3)? == 1;
                if trapped {
                    h.message("You slip and trigger a trap!")?;
                    h.animate(ANIMATIONS[2], Priority::Mid)?;
                    let hit = h.random_range(2, 6)?;
                    h.manual_hit(hit)?;
                    h.submit(Self::Reset)?;
                }
                Ok(true)
            }
            Self::Reset => {
                h.animate(-1, Priority::High)?;
                Ok(true)
            }
        }
    }
}

/// The plugin's outside calls, for the player of the option (and the
/// scenery of the option, or of the pulse, for `replace`).
pub trait Host {
    /// `player.getPacketDispatch().sendMessage(message)`.
    fn message(&mut self, message: &str) -> Result<()>;
    /// `getDialogueInterpreter().sendDialogues(npcId, null, messages)`.
    fn npc_dialogue(&mut self, npc: i32, lines: &[&str]) -> Result<()>;
    /// `getSkills().getLevel(Skills.THIEVING)`.
    fn level(&mut self) -> Result<i32>;
    /// `getInventory().freeSlots()`.
    fn free_slots(&mut self) -> Result<i32>;
    /// `getInventory().containsItem(new Item(5560))`.
    fn has_stethoscope(&mut self) -> Result<bool>;
    /// `getInventory().add(item)` of a loot table's ChanceItem.
    fn add(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `player.lock(ticks)`.
    fn lock(&mut self, ticks: i32) -> Result<()>;
    /// `player.animate(animation)`.
    fn animate(&mut self, id: i32, priority: Priority) -> Result<()>;
    /// `getImpactHandler().manualHit(player, hit, HitsplatType.NORMAL)`.
    fn manual_hit(&mut self, hit: i32) -> Result<()>;
    /// `getSkills().addExperience(Skills.THIEVING, experience, true)`.
    fn add_experience(&mut self, experience: f64) -> Result<()>;
    /// `SceneryBuilder.replace(object, object.transform(id), ticks)`.
    fn replace(&mut self, id: i32, ticks: i32) -> Result<()>;
    /// `GameWorld.getPulser().submit(pulse)`.
    fn submit(&mut self, pulse: Pulse) -> Result<()>;
    /// `RandomFunction.random(maxValue)`.
    fn random(&mut self, max_value: i32) -> Result<i32>;
    /// `RandomFunction.random(a, b)`.
    fn random_range(&mut self, a: i32, b: i32) -> Result<i32>;
    /// `nextInt(bound)` of `Collections.shuffle(List)`'s generator.
    fn shuffle_int(&mut self, bound: i32) -> Result<i32>;
}

/// `ThievingGuidePlugin.handle(player, node, option)`: always true.
pub fn handle<H: Host + ?Sized>(h: &mut H, option: &str) -> Result<bool> {
    match option {
        "open" => h.npc_dialogue(DOOR_NPC, &DOOR_LINES)?,
        "crack" => {
            if h.level()? < LEVEL {
                h.message(&format!(
                    "You need to be level {LEVEL} thief to crack this safe."
                ))?;
                return Ok(true);
            }
            if h.free_slots()? == 0 {
                h.message("Not enough inventory space.")?;
                return Ok(true);
            }
            let success = success(h)?;
            h.lock(4)?;
            h.message("You start cracking the safe.")?;
            h.animate(ANIMATIONS[usize::from(success)], Priority::Mid)?;
            h.submit(Pulse::Crack { success })?;
        }
        "search" => {
            h.animate(ANIMATIONS[3], Priority::Mid)?;
            h.message("You temporarily disarm the trap!")?;
        }
        _ => {}
    }
    Ok(true)
}

/// `handleSuccess(player, object)`.
fn handle_success<H: Host + ?Sized>(h: &mut H) -> Result<()> {
    h.replace(CRACKED_SAFE, 1)?;
    h.message("You get some loot.")?;
    h.add_experience(EXPERIENCE)?;
    add_item(h)
}

/// `addItem(player)`: the shuffled table's first entry, whatever the roll
/// (the loop never moves past it), except a diamond above its rate, which
/// becomes `COINS[0]`.
fn add_item<H: Host + ?Sized>(h: &mut H) -> Result<()> {
    let table: &[Chance] = if h.random(2)? == 1 { &GEMS } else { &COINS };
    let mut chances = table.to_vec();
    // Collections.shuffle(list): size < SHUFFLE_THRESHOLD, swap from the end.
    for i in (2..=chances.len()).rev() {
        let other = h.shuffle_int(i as i32)?;
        let other = usize::try_from(other).map_err(|_| Error::Index)?;
        if other >= chances.len() {
            return Err(Error::Index);
        }
        chances.swap(i - 1, other);
    }
    let rand = h.random(100)?;
    let first = *chances.first().ok_or(Error::Index)?;
    let item = if f64::from(rand) <= first.rate {
        first
    } else if first.id == 1617 {
        COINS[0]
    } else {
        first
    };
    h.add(item.id, item.amount)?;
    Ok(())
}

/// `success(player, Skills.THIEVING)`.
fn success<H: Host + ?Sized>(h: &mut H) -> Result<bool> {
    let level = f64::from(h.level()?);
    let req = 50.0;
    let modifier = if h.has_stethoscope()? { 8.0 } else { 17.0 };
    let chance = ((level * 50.0 - req * modifier) / req / 3.0 * 4.0).ceil();
    let roll = h.random(99)?;
    Ok(chance >= f64::from(roll))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_follow_new_instance() {
        assert_eq!(KEYS[0], (7236, "option:crack"));
        assert_eq!(Pulse::Crack { success: true }.delay(), 3);
        assert_eq!(Pulse::Reset.delay(), 1);
    }
}
