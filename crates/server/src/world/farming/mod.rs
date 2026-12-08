//! Farming (`content/global/skill/farming`): the data enums, `Patch`, the
//! `CropGrowth` timer and the handlers that work on a patch, ported over
//! [`Host`]. docs/farming.md says what is ported, what the corpus covers and
//! what is not ported.
//!
//! Every call the original makes outside these classes is a required
//! [`Host`] method with no default: the player's varbits (the patches'
//! state lives in them: `getCurrentState` is `getVarbit`), the real-time
//! clock (`System.currentTimeMillis`, `LocalTime.now().minute`), the shared
//! generator (`RandomFunction.RANDOM`), `core.api.log`, the patch
//! definitions (`FarmingPatch.getSceneryDefByVarbit`) and the player's name
//! and debug messages.
pub mod actions;
pub mod compost;
pub mod crops;
pub mod data;
pub mod dig;
pub mod farmers;
pub mod leprechaun;
pub mod patch;
pub mod patch_zone;
pub mod sacks;
pub mod seedlings;

pub use crops::Crops;
pub use data::{CompostType, FarmingPatch, PatchType, Plantable};
pub use patch::Patch;

/// What a call into the original can end with besides its value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// A `NullPointerException` (`!!` on null, a null cast).
    Null,
    /// A `ClassCastException`.
    Cast,
    /// A `NumberFormatException` (`toInt`, `toLong`).
    Number,
    /// An `ArrayIndexOutOfBoundsException` (`values()[ordinal]`).
    Index,
    /// A service of the host failed or is not ported.
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

/// `core.tools.Log`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Fine,
    Info,
    Debug,
    Warn,
    Err,
}
impl Level {
    pub fn name(self) -> &'static str {
        match self {
            Self::Fine => "FINE",
            Self::Info => "INFO",
            Self::Debug => "DEBUG",
            Self::Warn => "WARN",
            Self::Err => "ERR",
        }
    }
}

/// A patch scenery definition as `Patch.ensureStateSanity` reads it
/// (`FarmingPatch.getSceneryDefByVarbit`): its own name and its children
/// (id and name; -1 has no definition).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PatchDefinition {
    pub name: String,
    pub children: Option<Vec<(i32, String)>>,
}
impl PatchDefinition {
    /// `getChildObjectAtIndex(index).name`.
    pub fn child_name_at(&self, index: i32) -> String {
        let Some(children) = self.children.as_ref().filter(|c| !c.is_empty()) else {
            return self.name.clone();
        };
        let len = children.len() as i32;
        if index < 0 || index >= len - 1 || children[index as usize].0 == -1 {
            let (id, name) = &children[children.len() - 1];
            if *id != -1 {
                return name.clone();
            }
            return self.name.clone();
        }
        children[index as usize].1.clone()
    }
}

/// The services farming reaches outside its classes, for one player.
pub trait Host {
    /// `getVarbit(player, id)`.
    fn varbit(&mut self, id: i32) -> Result<i32>;
    /// `setVarbit(player, id, value)` (not saved).
    fn set_varbit(&mut self, id: i32, value: i32) -> Result<()>;
    /// `System.currentTimeMillis()`.
    fn now(&mut self) -> Result<i64>;
    /// `LocalTime.now().getMinute()`.
    fn minute(&mut self) -> Result<i32>;
    /// `RandomFunction.RANDOM.nextInt(bound)` (bound > 0).
    fn next_int(&mut self, bound: i32) -> Result<i32>;
    /// `log(origin, level, message)`; `origin` is the class's simple name.
    fn log(&mut self, origin: &str, level: Level, message: &str) -> Result<()>;
    /// `player.username`.
    fn username(&mut self) -> Result<String>;
    /// `player.debug(message)`.
    fn debug(&mut self, message: &str) -> Result<()>;
    /// `FarmingPatch.getSceneryDefByVarbit(varbit)`.
    fn patch_definition(&mut self, varbit: i32) -> Result<Option<PatchDefinition>>;
}

/// `RandomFunction.random(maxValue)`.
pub fn random(h: &mut impl Host, max: i32) -> Result<i32> {
    if max <= 0 {
        return Ok(0);
    }
    h.next_int(max)
}

/// `RandomFunction.random(a, b)`.
pub fn random_range(h: &mut impl Host, a: i32, b: i32) -> Result<i32> {
    let n = b.wrapping_sub(a).wrapping_abs();
    Ok(a.min(b)
        .wrapping_add(if n == 0 { 0 } else { random(h, n)? }))
}

/// `RandomFunction.roll(chance)`.
pub fn roll(h: &mut impl Host, chance: i32) -> Result<bool> {
    if chance <= 1 {
        return Ok(true);
    }
    Ok(random(h, chance)? == 1)
}

/// `TimeUnit.MINUTES.toMillis(minutes)`.
pub fn minutes_to_millis(minutes: i64) -> i64 {
    minutes.saturating_mul(60_000)
}

/// `core.tools.secondsToTicks(seconds)`.
pub fn seconds_to_ticks(seconds: i32) -> i32 {
    seconds.wrapping_mul(1000) / 600
}
