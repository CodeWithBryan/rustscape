//! `content.global.skill.crafting` at a potter's wheel and a pottery oven:
//! pottery (`PotteryPlugin` with its `FireOvenPlugin` and `FireUseHandler`,
//! `pottery.PotteryItem`, `pottery.PotteryPulse`,
//! `pottery.FirePotteryPulse`).
//!
//! Differential corpus: `fixtures/crafting-pottery`
//! (oracle/crafting-pottery), replayed by `tests/crafting_pottery.rs` over
//! these functions with the oracle's declared state. Every outside call is
//! a [`Host`] method.
//!
//! Covered: the table, what the three classes register, the three
//! `handle`s, the two SkillDialogueHandlers' `create` and `getAll`, and
//! the two pulses with `SkillPulse`'s `start`, `pulse` and `stop`. Not
//! covered: the rest of crafting (docs/crafting-pottery.md).

/// `Skills.CRAFTING`.
pub const CRAFTING: i32 = 12;
pub const SOFT_CLAY: i32 = 1761;
/// The potter's wheels PotteryPlugin adds itself to, in order.
pub const WHEELS: [i32; 4] = [2642, 4310, 20375, 34801];
/// `PotteryPlugin.OVENS`: the "fire" option's and the FireUseHandler's.
pub const OVENS: [i32; 4] = [2643, 4308, 11601, 34802];
/// FireUseHandler's allowed nodes, in the constructor's order.
pub const UNFIRED: [i32; 5] = [1787, 1789, 1791, 5352, 4438];
/// PotteryPulse's and FirePotteryPulse's animations.
pub const SPIN_ANIMATION: i32 = 896;
pub const FIRE_ANIMATION: i32 = 899;
/// `DiaryType.VARROCK.ordinal()` and `DiaryType.LUMBRIDGE.ordinal()`.
pub const VARROCK: i32 = 1;
pub const LUMBRIDGE: i32 = 2;
/// The Barbarian Village wheel and oven the diaries ask for.
pub const DIARY_WHEEL: [i32; 3] = [3086, 3410, 0];
pub const DIARY_OVEN: [i32; 3] = [3085, 3408, 0];
/// The Varrock diary's attribute, as written and as read.
pub const SPUN_BOWL_SAVED: &str = "/save:diary:varrock:spun-bowl";
pub const SPUN_BOWL: &str = "diary:varrock:spun-bowl";

/// The classes (`scan.initializable` names the first; it makes the others).
pub const PLUGIN_CLASS: &str = "content.global.skill.crafting.PotteryPlugin";
pub const OVEN_CLASS: &str = "content.global.skill.crafting.PotteryPlugin$FireOvenPlugin";
pub const FIRE_USE_CLASS: &str =
    "content.global.skill.crafting.PotteryPlugin$FireOvenPlugin$FireUseHandler";
pub const SPIN_PULSE_CLASS: &str = "content.global.skill.crafting.pottery.PotteryPulse";
pub const FIRE_PULSE_CLASS: &str = "content.global.skill.crafting.pottery.FirePotteryPulse";

#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    /// A NullPointerException.
    Null,
    /// A ClassCastException.
    Cast,
    /// An ArrayIndexOutOfBoundsException or
    /// StringIndexOutOfBoundsException.
    Index,
    /// A failure of the binding, not of the original.
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

/// A `PotteryItem` constant.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pottery {
    pub name: &'static str,
    pub unfinished: i32,
    pub product: i32,
    pub level: i32,
    pub experience: f64,
    pub fire_experience: f64,
}
const fn row(
    name: &'static str,
    unfinished: i32,
    product: i32,
    level: i32,
    experience: f64,
    fire_experience: f64,
) -> Pottery {
    Pottery {
        name,
        unfinished,
        product,
        level,
        experience,
        fire_experience,
    }
}
pub const POTTERY: [Pottery; 5] = [
    row("POT", 1787, 1931, 1, 6.3, 6.3),
    row("DISH", 1789, 2313, 7, 15.0, 10.0),
    row("BOWL", 1791, 1923, 8, 18.0, 15.0),
    row("PLANT", 5352, 5350, 19, 20.0, 17.5),
    row("LID", 4438, 4440, 25, 20.0, 20.0),
];
/// `PotteryItem.forId(id)`: the constant of an unfinished item.
pub fn for_id(id: i32) -> Option<&'static Pottery> {
    POTTERY.iter().find(|p| p.unfinished == id)
}
/// `PotteryItem.values()[index]`.
fn at(index: i32) -> Result<&'static Pottery> {
    usize::try_from(index)
        .ok()
        .and_then(|index| POTTERY.get(index))
        .ok_or(Error::Index)
}

/// `StringUtils.isPlusN(word)`: false for a null word.
fn is_plus_n(word: Option<&str>) -> Result<bool> {
    let Some(word) = word else {
        return Ok(false);
    };
    let word = word.to_lowercase();
    let mut chars = word.chars();
    let first = chars.next().ok_or(Error::Index)?;
    Ok(matches!(first, 'a' | 'e' | 'i' | 'o' | 'u')
        || (first == 'h' && chars.next().is_some_and(|second| second != 'e')))
}

/// Which SkillDialogueHandler a dialogue is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dialogue {
    /// PotteryPlugin's: the unfinished items; `create` spins.
    Spin,
    /// FireOvenPlugin's: the products; `create` fires.
    Fire,
}

/// What the bodies ask of the world, for one player.
pub trait Host {
    /// `new SkillDialogueHandler(player, SkillDialogue.FIVE_OPTION,
    /// items) {..}.open()` with the five unfinished items or the five
    /// products.
    fn open_dialogue(&mut self, dialogue: Dialogue, items: [i32; 5]) -> Result<()>;
    /// `player.getInventory().contains(id, amount)` (and `containsItem`).
    fn contains(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `player.getInventory().getAmount(item)`.
    fn amount(&mut self, id: i32) -> Result<i32>;
    /// `player.getInventory().remove(item)` of one.
    fn remove(&mut self, id: i32) -> Result<bool>;
    /// `player.getInventory().add(item)` of one; the answer is not read.
    fn add(&mut self, id: i32) -> Result<()>;
    /// `player.getSkills().getLevel(Skills.CRAFTING)`.
    fn level(&mut self) -> Result<i32>;
    /// `item.getName()` of a constant's Item: the name it took from its
    /// definition when it was constructed; `None` for a null name.
    fn item_name(&mut self, id: i32) -> Result<Option<String>>;
    /// `player.getPacketDispatch().sendMessage(message)`.
    fn send_message(&mut self, message: &str) -> Result<()>;
    /// `player.getSkills().addExperience(Skills.CRAFTING, xp, true)`.
    fn add_experience(&mut self, xp: f64) -> Result<()>;
    /// `player.getLocation().withinDistance(Location.create(x, y, z))`.
    fn within_distance(&mut self, location: [i32; 3]) -> Result<bool>;
    /// `player.setAttribute("/save:diary:varrock:spun-bowl", true)`.
    fn set_spun_bowl(&mut self) -> Result<()>;
    /// `player.getAttribute("diary:varrock:spun-bowl", false)`.
    fn spun_bowl(&mut self) -> Result<bool>;
    /// `player.getAchievementDiaryManager().finishTask(player, type, level,
    /// index)`.
    fn finish_task(&mut self, diary: i32, level: i32, index: i32) -> Result<()>;
    /// `player.getPulseManager().run(pulse)`: the pulse is constructed
    /// stopped and the manager runs its `start`.
    fn run_pulse(&mut self, pulse: Pulse) -> Result<()>;
    /// `player.animate(animation)` of 896 or 899.
    fn animate(&mut self, id: i32) -> Result<()>;
    /// `player.animate(new Animation(-1, Priority.HIGH))`.
    fn reset_animation(&mut self) -> Result<()>;
}

/// `PotteryPlugin.handle(event)`: the wheel's dialogue.
pub fn wheel_handle<H: Host>(h: &mut H) -> Result<bool> {
    h.open_dialogue(Dialogue::Spin, POTTERY.map(|p| p.unfinished))?;
    Ok(true)
}

/// `FireOvenPlugin.handle` and `FireUseHandler.handle`:
/// `getSkillHandler(player).open()`.
pub fn oven_handle<H: Host>(h: &mut H) -> Result<bool> {
    h.open_dialogue(Dialogue::Fire, POTTERY.map(|p| p.product))?;
    Ok(true)
}

/// A dialogue's `create(amount, index)`. `used` is the id of the event's
/// used item (`None` when what was used is not an item): the spin pulse's
/// node, which nothing reads. The fire pulse's node is the unfinished item.
pub fn create<H: Host>(
    h: &mut H,
    dialogue: Dialogue,
    used: Option<i32>,
    amount: i32,
    index: i32,
) -> Result<()> {
    let pottery = at(index)?;
    h.run_pulse(match dialogue {
        Dialogue::Spin => Pulse::Spin(PotteryPulse::new(used, pottery, amount)),
        Dialogue::Fire => Pulse::Fire(FirePotteryPulse::new(pottery, amount)),
    })
}

/// A dialogue's `getAll(index)`.
pub fn get_all<H: Host>(h: &mut H, dialogue: Dialogue, index: i32) -> Result<i32> {
    match dialogue {
        // The index is not read.
        Dialogue::Spin => h.amount(SOFT_CLAY),
        Dialogue::Fire => h.amount(at(index)?.unfinished),
    }
}

/// One of the two pulses.
#[derive(Debug, Clone, PartialEq)]
pub enum Pulse {
    Spin(PotteryPulse),
    Fire(FirePotteryPulse),
}
impl Pulse {
    pub fn running(&self) -> bool {
        match self {
            Self::Spin(pulse) => pulse.running,
            Self::Fire(pulse) => pulse.running,
        }
    }
    pub fn start<H: Host>(&mut self, h: &mut H) -> Result<()> {
        match self {
            Self::Spin(pulse) => pulse.start(h),
            Self::Fire(pulse) => pulse.start(h),
        }
    }
    pub fn pulse<H: Host>(&mut self, h: &mut H) -> Result<bool> {
        match self {
            Self::Spin(pulse) => pulse.pulse(h),
            Self::Fire(pulse) => pulse.pulse(h),
        }
    }
    /// `SkillPulse.stop()`: `resetAnimation` is true.
    pub fn stop<H: Host>(&mut self, h: &mut H) -> Result<()> {
        h.reset_animation()?;
        match self {
            Self::Spin(pulse) => pulse.running = false,
            Self::Fire(pulse) => pulse.running = false,
        }
        Ok(())
    }
}

/// A `PotteryPulse`.
#[derive(Debug, Clone, PartialEq)]
pub struct PotteryPulse {
    /// `SkillPulse.node`: the event's used item.
    pub node: Option<i32>,
    pub pottery: &'static Pottery,
    pub amount: i32,
    pub ticks: i32,
    /// `Pulse.running`.
    pub running: bool,
}
impl PotteryPulse {
    pub fn new(node: Option<i32>, pottery: &'static Pottery, amount: i32) -> Self {
        Self {
            node,
            pottery,
            amount,
            ticks: 0,
            running: false,
        }
    }
    fn check_requirements<H: Host>(&mut self, h: &mut H) -> Result<bool> {
        if !h.contains(SOFT_CLAY, 1)? {
            h.send_message("You need soft clay in order to do this.")?;
            return Ok(false);
        }
        if h.level()? < self.pottery.level {
            h.send_message(&format!(
                "You need a crafting level of {} to make this.",
                self.pottery.level
            ))?;
            return Ok(false);
        }
        Ok(true)
    }
    /// `SkillPulse.start()`.
    pub fn start<H: Host>(&mut self, h: &mut H) -> Result<()> {
        if self.check_requirements(h)? {
            self.running = true;
        }
        Ok(())
    }
    /// `SkillPulse.pulse()`: whether the pulse is done.
    pub fn pulse<H: Host>(&mut self, h: &mut H) -> Result<bool> {
        if !self.check_requirements(h)? {
            return Ok(true);
        }
        if self.ticks % 5 == 0 {
            h.animate(SPIN_ANIMATION)?;
        }
        self.ticks = self.ticks.wrapping_add(1);
        if self.ticks % 5 != 0 {
            return Ok(false);
        }
        if h.remove(SOFT_CLAY)? {
            if self.pottery.name == "BOWL" && h.within_distance(DIARY_WHEEL)? {
                h.set_spun_bowl()?;
            }
            h.add(self.pottery.unfinished)?;
            h.add_experience(self.pottery.experience)?;
            let an = if is_plus_n(h.item_name(self.pottery.unfinished)?.as_deref())? {
                "an"
            } else {
                "a"
            };
            let name = h.item_name(self.pottery.unfinished)?.ok_or(Error::Null)?;
            h.send_message(&format!(
                "You make the soft clay into {an} {}.",
                name.to_lowercase()
            ))?;
        }
        self.amount = self.amount.wrapping_sub(1);
        Ok(self.amount < 1)
    }
}

/// A `FirePotteryPulse`.
#[derive(Debug, Clone, PartialEq)]
pub struct FirePotteryPulse {
    pub pottery: &'static Pottery,
    pub amount: i32,
    pub ticks: i32,
    /// `Pulse.running`.
    pub running: bool,
}
impl FirePotteryPulse {
    pub fn new(pottery: &'static Pottery, amount: i32) -> Self {
        Self {
            pottery,
            amount,
            ticks: 0,
            running: false,
        }
    }
    fn check_requirements<H: Host>(&mut self, h: &mut H) -> Result<bool> {
        if h.level()? < self.pottery.level {
            h.send_message(&format!(
                "You need a crafting level of {} in order to do this.",
                self.pottery.level
            ))?;
            return Ok(false);
        }
        if !h.contains(self.pottery.unfinished, 1)? {
            // `pottery.name().toLowerCase()`: the constant's name.
            h.send_message(&format!(
                "You need a {} in order to do this.",
                self.pottery.name.to_lowercase()
            ))?;
            return Ok(false);
        }
        Ok(true)
    }
    /// `SkillPulse.start()`.
    pub fn start<H: Host>(&mut self, h: &mut H) -> Result<()> {
        if self.check_requirements(h)? {
            self.running = true;
        }
        Ok(())
    }
    /// `SkillPulse.pulse()`: whether the pulse is done.
    pub fn pulse<H: Host>(&mut self, h: &mut H) -> Result<bool> {
        if !self.check_requirements(h)? {
            return Ok(true);
        }
        if self.ticks % 5 == 0 {
            h.animate(FIRE_ANIMATION)?;
        }
        self.ticks = self.ticks.wrapping_add(1);
        if self.ticks % 5 != 0 {
            return Ok(false);
        }
        if h.remove(self.pottery.unfinished)? {
            h.add(self.pottery.product)?;
            h.add_experience(self.pottery.fire_experience)?;
            let unfinished = h.item_name(self.pottery.unfinished)?.ok_or(Error::Null)?;
            h.send_message(&format!(
                "You put the {} in the oven.",
                unfinished.to_lowercase()
            ))?;
            let product = h.item_name(self.pottery.product)?.ok_or(Error::Null)?;
            h.send_message(&format!(
                "You remove a {} from the oven.",
                product.to_lowercase()
            ))?;
            if self.pottery.name == "BOWL" && h.within_distance(DIARY_OVEN)? && h.spun_bowl()? {
                h.finish_task(VARROCK, 0, 9)?;
            }
            if self.pottery.name == "POT" && h.within_distance(DIARY_OVEN)? {
                h.finish_task(LUMBRIDGE, 0, 7)?;
            }
        }
        self.amount = self.amount.wrapping_sub(1);
        Ok(self.amount < 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_is_the_pinned_list() {
        assert_eq!(for_id(1791).map(|p| p.name), Some("BOWL"));
        assert_eq!(for_id(1931), None);
        assert_eq!(at(4).map(|p| p.product), Ok(4440));
        assert_eq!(at(5), Err(Error::Index));
        assert_eq!(at(-1), Err(Error::Index));
        assert_eq!(is_plus_n(Some("Unfired pot")), Ok(true));
        assert_eq!(is_plus_n(Some("Pot")), Ok(false));
    }
}
