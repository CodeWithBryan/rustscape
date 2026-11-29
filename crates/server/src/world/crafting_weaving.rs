//! `content.global.skill.crafting.WeaveOptionPlugin` with its `WeavePulse`
//! and `WeavingItem`: weaving at a loom.
//!
//! Differential corpus: `fixtures/crafting-weaving`
//! (oracle/crafting-weaving), replayed by `tests/crafting_weaving.rs` over
//! these functions with the oracle's declared state. Every outside call is
//! a [`Host`] method.
//!
//! Covered: the table, what the plugin registers, its `handle`, the
//! SkillDialogueHandler's `create` and base `getAll`, and the pulse with
//! `SkillPulse`'s `start`, `pulse` and `stop`. Not covered: the rest of
//! crafting (docs/crafting-weaving.md).

/// `Skills.CRAFTING`.
pub const CRAFTING: i32 = 12;
/// The option `SceneryDefinition.setOptionHandler` gets.
pub const OPTION: &str = "weave";
/// WeavePulse's animation.
pub const ANIMATION: i32 = 2270;
/// `DiaryType.FALADOR.ordinal()`.
pub const FALADOR: i32 = 3;
/// The loom of the Falador diary's task and where it stands.
pub const DIARY_LOOM: i32 = 8717;
pub const DIARY_LOCATION: [i32; 3] = [3039, 3287, 0];

/// The classes (`scan.initializable` names the first).
pub const PLUGIN_CLASS: &str = "content.global.skill.crafting.WeaveOptionPlugin";
pub const PULSE_CLASS: &str = "content.global.skill.crafting.WeaveOptionPlugin$WeavePulse";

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

/// A `WeavingItem` constant.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Weaving {
    pub name: &'static str,
    pub product: i32,
    pub required: i32,
    pub amount: i32,
    pub level: i32,
    pub experience: f64,
    /// What follows the required item's name in the two messages.
    suffix: &'static str,
}
pub const WEAVING: [Weaving; 3] = [
    Weaving {
        name: "SACK",
        product: 5418,
        required: 5931,
        amount: 4,
        level: 21,
        experience: 38.0,
        suffix: "s",
    },
    Weaving {
        name: "BASKET",
        product: 5376,
        required: 5933,
        amount: 6,
        level: 36,
        experience: 56.0,
        suffix: "es",
    },
    Weaving {
        name: "CLOTH",
        product: 3224,
        required: 1759,
        amount: 4,
        level: 10,
        experience: 12.0,
        suffix: "",
    },
];

/// `StringUtils.isPlusN(word)` of a word that is not null.
fn is_plus_n(word: &str) -> Result<bool> {
    let word = word.to_lowercase();
    let mut chars = word.chars();
    let first = chars.next().ok_or(Error::Index)?;
    Ok(matches!(first, 'a' | 'e' | 'i' | 'o' | 'u')
        || (first == 'h' && chars.next().is_some_and(|second| second != 'e')))
}

/// What the option's node is, as `create` casts it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    /// A scenery with its id.
    Scenery(i32),
    /// No node.
    Null,
    /// A node that is not a scenery.
    Other,
}

/// What the bodies ask of the world, for one player.
pub trait Host {
    /// `new SkillDialogueHandler(player, SkillDialogue.THREE_OPTION,
    /// items) {..}.open()` with the three products.
    fn open_dialogue(&mut self, items: [i32; 3]) -> Result<()>;
    /// `player.getInventory().containsItem(item)`.
    fn contains(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `player.getInventory().getAmount(item)`.
    fn amount(&mut self, id: i32) -> Result<i32>;
    /// `player.getInventory().remove(item)`.
    fn remove(&mut self, id: i32, amount: i32) -> Result<bool>;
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
    /// `player.getLocation().withinDistance(new Location(x, y, z))`.
    fn within_distance(&mut self, location: [i32; 3]) -> Result<bool>;
    /// `getDiary(DiaryType.FALADOR).isComplete(1, 0)`.
    fn falador_task_complete(&mut self) -> Result<bool>;
    /// `getDiary(DiaryType.FALADOR).updateTask(player, 1, 0, true)`.
    fn update_falador_task(&mut self) -> Result<()>;
    /// `player.getPulseManager().run(pulse)`: the pulse is constructed
    /// stopped and the manager runs its `start`.
    fn run_pulse(&mut self, pulse: WeavePulse) -> Result<()>;
    /// `player.animate(new Animation(2270))`.
    fn animate(&mut self, id: i32) -> Result<()>;
    /// `player.animate(new Animation(-1, Priority.HIGH))`.
    fn reset_animation(&mut self) -> Result<()>;
}

/// `WeaveOptionPlugin.handle(player, node, option)`.
pub fn handle<H: Host>(h: &mut H) -> Result<bool> {
    h.open_dialogue(WEAVING.map(|w| w.product))?;
    Ok(true)
}

/// The dialogue's `create(amount, index)`: the node is cast before the
/// index is read.
pub fn create<H: Host>(h: &mut H, node: Target, amount: i32, index: i32) -> Result<()> {
    let node = match node {
        Target::Scenery(id) => Some(id),
        Target::Null => None,
        Target::Other => return Err(Error::Cast),
    };
    let weaving = usize::try_from(index)
        .ok()
        .and_then(|index| WEAVING.get(index))
        .ok_or(Error::Index)?;
    h.run_pulse(WeavePulse::new(node, weaving, amount))
}

/// The dialogue's `getAll(index)`: SkillDialogueHandler's base, the amount
/// of the first item, whatever the index.
pub fn get_all<H: Host>(h: &mut H) -> Result<i32> {
    h.amount(WEAVING[0].product)
}

/// A `WeavePulse`.
#[derive(Debug, Clone, PartialEq)]
pub struct WeavePulse {
    /// `SkillPulse.node`: the loom's id, or none for a null node.
    pub node: Option<i32>,
    pub weaving: &'static Weaving,
    pub amount: i32,
    pub ticks: i32,
    /// `Pulse.running`.
    pub running: bool,
}
impl WeavePulse {
    pub fn new(node: Option<i32>, weaving: &'static Weaving, amount: i32) -> Self {
        Self {
            node,
            weaving,
            amount,
            ticks: 0,
            running: false,
        }
    }
    /// The required item's name as the messages have it.
    fn material<H: Host>(&self, h: &mut H) -> Result<String> {
        let name = h.item_name(self.weaving.required)?.ok_or(Error::Null)?;
        Ok(format!(
            "{}{}",
            name.to_lowercase().replace("ball", "balls"),
            self.weaving.suffix
        ))
    }
    /// "a" or "an" and the product's name in lower case.
    fn product<H: Host>(&self, h: &mut H) -> Result<String> {
        let name = h.item_name(self.weaving.product)?.ok_or(Error::Null)?;
        let name = name.to_lowercase();
        let an = if is_plus_n(&name)? { "an" } else { "a" };
        Ok(format!("{an} {name}"))
    }
    fn check_requirements<H: Host>(&mut self, h: &mut H) -> Result<bool> {
        if h.level()? < self.weaving.level {
            h.send_message(&format!(
                "You need a Crafting level of at least {} in order to do this.",
                self.weaving.level
            ))?;
            return Ok(false);
        }
        if !h.contains(self.weaving.required, self.weaving.amount)? {
            let material = self.material(h)?;
            let product = self.product(h)?;
            h.send_message(&format!(
                "You need {} {material} to weave {product}.",
                self.weaving.amount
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
            h.animate(ANIMATION)?;
        }
        self.ticks = self.ticks.wrapping_add(1);
        if self.ticks % 5 != 0 {
            return Ok(false);
        }
        if h.remove(self.weaving.required, self.weaving.amount)? {
            h.add(self.weaving.product)?;
            h.add_experience(self.weaving.experience)?;
            let material = self.material(h)?;
            let product = self.product(h)?;
            h.send_message(&format!("You weave the {material} into {product}."))?;
            if self.weaving.name == "BASKET"
                && self.node.ok_or(Error::Null)? == DIARY_LOOM
                && h.within_distance(DIARY_LOCATION)?
                && !h.falador_task_complete()?
            {
                h.update_falador_task()?;
            }
        }
        self.amount = self.amount.wrapping_sub(1);
        Ok(self.amount < 1)
    }
    /// `SkillPulse.stop()`: `resetAnimation` is true.
    pub fn stop<H: Host>(&mut self, h: &mut H) -> Result<()> {
        h.reset_animation()?;
        self.running = false;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_is_the_pinned_list() {
        assert_eq!(WEAVING.map(|w| w.product), [5418, 5376, 3224]);
        assert_eq!(WEAVING.map(|w| w.amount), [4, 6, 4]);
        assert_eq!(is_plus_n("empty sack"), Ok(true));
        assert_eq!(is_plus_n("basket"), Ok(false));
        assert_eq!(is_plus_n(""), Err(Error::Index));
    }
}
