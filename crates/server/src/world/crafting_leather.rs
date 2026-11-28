//! `content.global.skill.crafting` with a needle: leather crafting
//! (`content.global.handlers.iface.LeatherCraftPlugin`,
//! `LeatherCraftInterface`, `LeatherCraftDialogue`,
//! `armour.LeatherCrafting`, `armour.SoftCraftPulse`,
//! `armour.HardCraftPulse`, `armour.DragonCraftPulse`).
//!
//! Differential corpus: `fixtures/crafting-leather`
//! (oracle/crafting-leather), replayed by `tests/crafting_leather.rs` over
//! these functions with the oracle's declared state. Every outside call is
//! a [`Host`] method.
//!
//! Covered: the two tables, what the three classes register, the plugin's
//! `handle`, LeatherCraftInterface's `handle` with its amount prompt, the
//! dialogue's `open` and `handle` with its two amount prompts,
//! `LeatherCrafting.decayThread` and the three pulses with `SkillPulse`'s
//! `start`, `pulse` and `stop`. Not covered: the rest of crafting
//! (docs/crafting-leather.md).

/// `Skills.CRAFTING`.
pub const CRAFTING: i32 = 12;
/// The interface's opcodes: make one, five, all and X.
pub const OP_MAKE_ONE: i32 = 155;
pub const OP_MAKE_FIVE: i32 = 196;
pub const OP_MAKE_ALL: i32 = 124;
pub const OP_MAKE_X: i32 = 199;

pub const NEEDLE: i32 = 1733;
pub const THREAD: i32 = 1734;
pub const LEATHER: i32 = 1741;
pub const HARD_LEATHER: i32 = 1743;
pub const GREEN_LEATHER: i32 = 1745;
pub const BLUE_LEATHER: i32 = 2505;
pub const RED_LEATHER: i32 = 2507;
pub const BLACK_LEATHER: i32 = 2509;
/// LeatherCraftPlugin's allowed nodes, in the constructor's order.
pub const LEATHERS: [i32; 6] = [
    LEATHER,
    HARD_LEATHER,
    GREEN_LEATHER,
    BLUE_LEATHER,
    RED_LEATHER,
    BLACK_LEATHER,
];
/// `LeatherCrafting.COMPONENT`: the soft leather interface.
pub const INTERFACE: i32 = 154;
/// LeatherCraftDialogue's key and its two chatbox interfaces.
pub const DIALOGUE: i32 = 48923;
pub const HARD_CHATBOX: i32 = 309;
pub const DRAGON_CHATBOX: i32 = 304;
/// The hardleather body, its level and its experience.
pub const HARD_BODY: i32 = 1131;
pub const HARD_LEVEL: i32 = 28;
pub const HARD_EXPERIENCE: f64 = 35.0;
/// The three pulses' animation.
pub const ANIMATION: i32 = 1249;
/// `DiaryType.LUMBRIDGE.ordinal()`.
pub const LUMBRIDGE: i32 = 2;
/// The thread's attribute, as read and as written.
pub const THREAD_CHARGES: &str = "threadCharges";
pub const THREAD_CHARGES_SAVED: &str = "/save:threadCharges";

/// The classes (`scan.initializable`).
pub const PLUGIN_CLASS: &str = "content.global.handlers.iface.LeatherCraftPlugin";
pub const INTERFACE_CLASS: &str = "content.global.handlers.iface.LeatherCraftInterface";
pub const DIALOGUE_CLASS: &str = "content.global.skill.crafting.LeatherCraftDialogue";

#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    /// A NullPointerException.
    Null,
    /// A ClassCastException.
    Cast,
    /// A StringIndexOutOfBoundsException.
    Index,
    /// A failure of the binding, not of the original.
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

/// A `LeatherCrafting.SoftLeather` constant.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Soft {
    pub name: &'static str,
    pub button: i32,
    pub level: i32,
    pub experience: f64,
    pub product: i32,
}
const fn soft(name: &'static str, button: i32, level: i32, experience: f64, product: i32) -> Soft {
    Soft {
        name,
        button,
        level,
        experience,
        product,
    }
}
pub const SOFT: [Soft; 7] = [
    soft("ARMOUR", 28, 14, 25.0, 1129),
    soft("GLOVES", 29, 1, 13.8, 1059),
    soft("BOOTS", 30, 7, 16.3, 1061),
    soft("VAMBRACES", 31, 11, 22.0, 1063),
    soft("CHAPS", 32, 18, 27.0, 1095),
    soft("COIF", 33, 38, 37.0, 1169),
    soft("COWL", 34, 9, 18.5, 1167),
];
/// `SoftLeather.forButton(button)`.
pub fn soft_for_button(button: i32) -> Option<&'static Soft> {
    SOFT.iter().find(|s| s.button == button)
}

/// A `LeatherCrafting.DragonHide` constant.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hide {
    pub name: &'static str,
    pub leather: i32,
    pub amount: i32,
    pub product: i32,
    pub level: i32,
    pub experience: f64,
}
const fn hide(
    name: &'static str,
    leather: i32,
    amount: i32,
    product: i32,
    level: i32,
    experience: i32,
) -> Hide {
    Hide {
        name,
        leather,
        amount,
        product,
        level,
        experience: experience as f64,
    }
}
pub const HIDES: [Hide; 12] = [
    hide("GREEN_D_HIDE_VAMBS", 1745, 1, 1065, 57, 62),
    hide("GREEN_D_HIDE_CHAPS", 1745, 2, 1099, 60, 124),
    hide("GREEN_D_HIDE_BODY", 1745, 3, 1135, 63, 186),
    hide("BLUE_D_HIDE_VAMBS", 2505, 1, 2487, 66, 70),
    hide("BLUE_D_HIDE_CHAPS", 2505, 2, 2493, 68, 140),
    hide("BLUE_D_HIDE_BODY", 2505, 3, 2499, 71, 210),
    hide("RED_D_HIDE_VAMBS", 2507, 1, 2489, 73, 78),
    hide("RED_D_HIDE_CHAPS", 2507, 2, 2495, 75, 156),
    hide("RED_D_HIDE_BODY", 2507, 3, 2501, 77, 234),
    hide("BLACK_D_HIDE_VAMBS", 2509, 1, 2491, 79, 86),
    hide("BLACK_D_HIDE_CHAPS", 2509, 2, 2497, 82, 172),
    hide("BLACK_D_HIDE_BODY", 2509, 3, 2503, 84, 258),
];
/// `DragonHide.forLeather(leather)`: the first constant of the leather.
pub fn hide_for_leather(leather: i32) -> Option<&'static Hide> {
    HIDES.iter().find(|h| h.leather == leather)
}
/// The dialogue's constant of a leather and a piece ("BODY", "VAMBS",
/// "CHAPS"); `None` for a leather that is none of the four.
fn hide_of(leather: i32, piece: &str) -> Option<&'static Hide> {
    HIDES
        .iter()
        .find(|h| h.leather == leather && h.name.ends_with(piece))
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

/// What an amount prompt was answered with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Input {
    Int(i32),
    Text(String),
}
/// An amount prompt: its type and what its handler runs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Prompt {
    /// LeatherCraftInterface's: `sendInputDialogue(player, true, ..)`, whose
    /// handler submits a SoftCraftPulse with the leather as its node.
    Soft(&'static Soft),
    /// The dialogue's "hard" prompt (`true`): a HardCraftPulse.
    Hard,
    /// The dialogue's "dragon" prompt (`InputType.AMOUNT`): a
    /// DragonCraftPulse.
    Dragon(&'static Hide),
}

/// What the bodies ask of the world, for one player.
pub trait Host {
    /// `player.getInterfaceManager().open(new Component(id))`.
    fn open_interface(&mut self, id: i32) -> Result<()>;
    /// `player.getInterfaceManager().close()`.
    fn close_interface(&mut self) -> Result<()>;
    /// `player.getInterfaceManager().openChatbox(id)`.
    fn open_chatbox(&mut self, id: i32) -> Result<()>;
    /// `player.getInterfaceManager().closeChatbox()`.
    fn close_chatbox(&mut self) -> Result<()>;
    /// `player.getDialogueInterpreter().open(48923, "hard")` (`None`) or
    /// `open(48923, "dragon", used)`.
    fn open_dialogue(&mut self, dragon: Option<i32>) -> Result<()>;
    /// `player.getDialogueInterpreter().sendDialogue(message)`.
    fn send_dialogue(&mut self, message: &str) -> Result<()>;
    /// `player.getInventory().contains(id, amount)` (and `containsItem`).
    fn contains(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `player.getInventory().getAmount(new Item(id))`.
    fn amount(&mut self, id: i32) -> Result<i32>;
    /// `player.getInventory().remove(new Item(id, amount))`.
    fn remove(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `player.getInventory().add(new Item(id))`; the answer is not read.
    fn add(&mut self, id: i32) -> Result<()>;
    /// ContentAPI `removeItem(player, id, Container.INVENTORY)`.
    fn remove_item(&mut self, id: i32) -> Result<bool>;
    /// `sendItemZoomOnInterface(item, zoom, interface, child)`.
    fn send_item_zoom(&mut self, item: i32, zoom: i32, interface: i32, child: i32) -> Result<()>;
    /// `sendString(text, interface, child)`.
    fn send_string(&mut self, text: &str, interface: i32, child: i32) -> Result<()>;
    /// `player.getSkills().getLevel(Skills.CRAFTING)`.
    fn level(&mut self) -> Result<i32>;
    /// `ItemDefinition.forId(id).getName()`; `None` for a null name.
    fn item_name(&mut self, id: i32) -> Result<Option<String>>;
    /// `soft.getProduct().getName()`: the name the constant's Item took
    /// from its definition when it was constructed; `None` for a null name.
    fn product_name(&mut self, id: i32) -> Result<Option<String>>;
    /// `player.getPacketDispatch().sendMessage(message)`.
    fn send_message(&mut self, message: &str) -> Result<()>;
    /// ContentAPI `sendMessage(player, message)`.
    fn api_send_message(&mut self, message: &str) -> Result<()>;
    /// `sendInputDialogue(player, true or InputType.AMOUNT, "Enter the
    /// amount:", handler)`: the handler is [`input`].
    fn send_input(&mut self, prompt: Prompt) -> Result<()>;
    /// `player.getPulseManager().run(pulse)`: the pulse is constructed
    /// stopped and the manager runs [`CraftPulse::start`].
    fn run_pulse(&mut self, pulse: CraftPulse) -> Result<()>;
    /// ContentAPI `submitIndividualPulse(player, pulse)`.
    fn submit_individual_pulse(&mut self, pulse: CraftPulse) -> Result<()>;
    /// `player.getSkills().addExperience(Skills.CRAFTING, xp, true)`.
    fn add_experience(&mut self, xp: f64) -> Result<()>;
    /// `getAttribute(player, "threadCharges", 5)`.
    fn thread_charges(&mut self) -> Result<i32>;
    /// `setAttribute(player, "/save:threadCharges", charges)`.
    fn set_thread_charges(&mut self, charges: i32) -> Result<()>;
    /// `player.getAchievementDiaryManager().finishTask(player, type, level,
    /// index)`.
    fn finish_task(&mut self, diary: i32, level: i32, index: i32) -> Result<()>;
    /// `player.animate(Animation.create(id))`.
    fn animate(&mut self, id: i32) -> Result<()>;
    /// `player.animate(new Animation(-1, Priority.HIGH))`.
    fn reset_animation(&mut self) -> Result<()>;
}

fn name_of<H: Host>(h: &mut H, id: i32) -> Result<String> {
    h.item_name(id)?.ok_or(Error::Null)
}
fn product_name_of<H: Host>(h: &mut H, id: i32) -> Result<String> {
    h.product_name(id)?.ok_or(Error::Null)
}

/// `LeatherCraftPlugin.handle(event)` for the ids of the event's base item
/// (`getUsedWith`) and its used item.
pub fn handle<H: Host>(h: &mut H, base: i32, used: i32) -> Result<bool> {
    if base == LEATHER || used == LEATHER {
        h.open_interface(INTERFACE)?;
    } else if base == HARD_LEATHER || used == HARD_LEATHER {
        h.open_dialogue(None)?;
    } else {
        h.open_dialogue(Some(used))?;
    }
    Ok(true)
}

/// `LeatherCraftInterface.handle` for the opcode and the button; its answer
/// is always `true`.
pub fn button<H: Host>(h: &mut H, opcode: i32, button: i32) -> Result<bool> {
    let Some(soft) = soft_for_button(button) else {
        return Ok(true);
    };
    let amount = match opcode {
        OP_MAKE_ONE => 1,
        OP_MAKE_FIVE => 5,
        OP_MAKE_ALL => h.amount(LEATHER)?,
        OP_MAKE_X => {
            h.send_input(Prompt::Soft(soft))?;
            return Ok(true);
        }
        _ => 0,
    };
    h.run_pulse(CraftPulse::new(Kind::Soft(soft), amount, false))?;
    Ok(true)
}

/// An amount prompt's handler: `(int) value`, then the prompt's pulse.
pub fn input<H: Host>(h: &mut H, prompt: Prompt, value: &Input) -> Result<()> {
    let amount = match value {
        Input::Int(amount) => *amount,
        Input::Text(_) => return Err(Error::Cast),
    };
    match prompt {
        Prompt::Soft(soft) => {
            h.submit_individual_pulse(CraftPulse::new(Kind::Soft(soft), amount, true))
        }
        Prompt::Hard => h.run_pulse(CraftPulse::new(Kind::Hard, amount, false)),
        Prompt::Dragon(hide) => h.run_pulse(CraftPulse::new(Kind::Dragon(hide), amount, false)),
    }
}

/// A LeatherCraftDialogue instance: its `type` and its `leather`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LeatherDialogue {
    pub kind: String,
    pub leather: i32,
}
impl LeatherDialogue {
    /// `open(args)` with `args[0]` a String and, for a type that is not
    /// "hard", `args[1]` an int.
    pub fn open<H: Host>(&mut self, h: &mut H, kind: &str, leather: Option<i32>) -> Result<bool> {
        self.kind = kind.to_string();
        if kind == "hard" {
            h.open_chatbox(HARD_CHATBOX)?;
            h.send_item_zoom(HARD_BODY, 150, HARD_CHATBOX, 2)?;
            h.send_string("<br><br><br><br>Hardleather body", HARD_CHATBOX, 6)?;
            return Ok(true);
        }
        // `(int) args[1]` of a missing argument.
        self.leather = leather.ok_or(Error::Index)?;
        h.open_chatbox(DRAGON_CHATBOX)?;
        let mut index = [0; 3];
        for (at, piece) in ["BODY", "VAMBS", "CHAPS"].into_iter().enumerate() {
            if let Some(hide) = hide_of(self.leather, piece) {
                index[at] = hide.product;
            }
        }
        h.send_item_zoom(index[0], 175, DRAGON_CHATBOX, 2)?;
        h.send_item_zoom(index[1], 175, DRAGON_CHATBOX, 3)?;
        h.send_item_zoom(index[2], 165, DRAGON_CHATBOX, 4)?;
        for (item, child) in index.into_iter().zip([8, 11, 16]) {
            // A null name is the text "null" in the concatenation.
            let name = h.item_name(item)?.unwrap_or_else(|| "null".into());
            h.send_string(&format!("<br><br><br><br>{name}"), DRAGON_CHATBOX, child)?;
        }
        Ok(true)
    }

    /// `handle(interfaceId, buttonId)`.
    pub fn handle<H: Host>(&mut self, h: &mut H, button: i32) -> Result<bool> {
        h.close_chatbox()?;
        match self.kind.as_str() {
            "hard" => {
                let amount = match button {
                    6 => 1,
                    4 => 5,
                    3 => {
                        h.send_input(Prompt::Hard)?;
                        return Ok(true);
                    }
                    2 => h.amount(HARD_LEATHER)?,
                    _ => 0,
                };
                h.run_pulse(CraftPulse::new(Kind::Hard, amount, false))?;
            }
            "dragon" => {
                let piece = match button {
                    4..=7 => Some("BODY"),
                    8..=11 => Some("VAMBS"),
                    12..=15 => Some("CHAPS"),
                    _ => None,
                };
                let hide = piece.and_then(|piece| hide_of(self.leather, piece));
                let amount = match button {
                    7 | 11 | 15 => 1,
                    6 | 10 | 14 => 5,
                    5 | 9 | 13 => 10,
                    4 | 8 | 12 => {
                        let Some(hide) = hide else {
                            return Ok(false);
                        };
                        h.send_input(Prompt::Dragon(hide))?;
                        return Ok(true);
                    }
                    _ => 0,
                };
                let Some(hide) = hide else {
                    return Ok(false);
                };
                h.run_pulse(CraftPulse::new(Kind::Dragon(hide), amount, false))?;
            }
            _ => {}
        }
        Ok(true)
    }
}

/// `LeatherCrafting.decayThread(player)`.
pub fn decay_thread<H: Host>(h: &mut H) -> Result<()> {
    let mut charges = h.thread_charges()?.wrapping_sub(1);
    if charges <= 0 && h.remove_item(THREAD)? {
        charges = 5;
        h.api_send_message("You use a reel of your thread.")?;
    }
    h.set_thread_charges(charges)
}

/// Which of the three pulses a [`CraftPulse`] is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    Soft(&'static Soft),
    Hard,
    Dragon(&'static Hide),
}

/// A `SoftCraftPulse`, `HardCraftPulse` or `DragonCraftPulse`.
#[derive(Debug, Clone, PartialEq)]
pub struct CraftPulse {
    pub kind: Kind,
    pub amount: i32,
    pub ticks: i32,
    /// Whether the pulse was constructed with a node (the Make-X soft
    /// pulse's leather); nothing reads the node.
    pub node: bool,
    /// `Pulse.running`.
    pub running: bool,
}
impl CraftPulse {
    pub fn new(kind: Kind, amount: i32, node: bool) -> Self {
        Self {
            kind,
            amount,
            ticks: 0,
            node,
            running: false,
        }
    }

    fn check_requirements<H: Host>(&mut self, h: &mut H) -> Result<bool> {
        match self.kind {
            Kind::Soft(soft) => {
                if h.level()? < soft.level {
                    // `(isPlusN(name) ? "an" : "a" + " " + name).toLowerCase()`.
                    let what = if is_plus_n(h.product_name(soft.product)?.as_deref())? {
                        "an".to_string()
                    } else {
                        // A null name is the text "null" in the concatenation.
                        let name = h.product_name(soft.product)?;
                        format!("a {}", name.as_deref().unwrap_or("null")).to_lowercase()
                    };
                    h.send_dialogue(&format!(
                        "You need a crafting level of {} to make {what}.",
                        soft.level
                    ))?;
                    return Ok(false);
                }
                if !h.contains(NEEDLE, 1)? || !h.contains(LEATHER, 1)? {
                    return Ok(false);
                }
                if !h.contains(THREAD, 1)? {
                    h.send_dialogue("You need thread to make this.")?;
                    self.amount = 0;
                    return Ok(false);
                }
            }
            Kind::Hard => {
                if h.level()? < HARD_LEVEL {
                    h.send_dialogue(&format!(
                        "You need a crafting level of {HARD_LEVEL} to make a hardleather body."
                    ))?;
                    return Ok(false);
                }
                if !h.contains(NEEDLE, 1)? || !h.contains(HARD_LEATHER, 1)? {
                    return Ok(false);
                }
                if !h.contains(THREAD, 1)? {
                    h.send_dialogue("You need thread to make this.")?;
                    return Ok(false);
                }
            }
            Kind::Dragon(hide) => {
                if h.level()? < hide.level {
                    let name = h.item_name(hide.product)?;
                    h.send_dialogue(&format!(
                        "You need a crafting level of {} to make {}.",
                        hide.level,
                        name.as_deref().unwrap_or("null")
                    ))?;
                    self.amount = 0;
                    return Ok(false);
                }
                if !h.contains(NEEDLE, 1)? {
                    h.send_dialogue("You need a needle to make this.")?;
                    self.amount = 0;
                    return Ok(false);
                }
                if !h.contains(THREAD, 1)? {
                    h.send_dialogue("You need thread to make this.")?;
                    self.amount = 0;
                    return Ok(false);
                }
                if !h.contains(hide.leather, hide.amount)? {
                    let name = name_of(h, hide.leather)?.to_lowercase();
                    h.send_dialogue(&format!("You need {} {name} to make this.", hide.amount))?;
                    self.amount = 0;
                    return Ok(false);
                }
            }
        }
        h.close_interface()?;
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
        match self.kind {
            Kind::Soft(soft) => {
                if h.remove(LEATHER, 1)? {
                    if matches!(soft.name, "GLOVES" | "BOOTS" | "VAMBRACES") {
                        let name = product_name_of(h, soft.product)?.to_lowercase();
                        h.send_message(&format!("You make a pair of {name}."))?;
                    } else {
                        let an = if is_plus_n(h.product_name(soft.product)?.as_deref())? {
                            "an "
                        } else {
                            "a "
                        };
                        let name = product_name_of(h, soft.product)?.to_lowercase();
                        h.send_message(&format!("You make {an}{name}."))?;
                    }
                    h.add(soft.product)?;
                    h.add_experience(soft.experience)?;
                    decay_thread(h)?;
                    if soft.name == "GLOVES" {
                        h.finish_task(LUMBRIDGE, 1, 3)?;
                    }
                }
                self.amount = self.amount.wrapping_sub(1);
            }
            Kind::Hard => {
                if h.remove(HARD_LEATHER, 1)? {
                    h.add(HARD_BODY)?;
                    h.add_experience(HARD_EXPERIENCE)?;
                    decay_thread(h)?;
                }
                self.amount = self.amount.wrapping_sub(1);
            }
            Kind::Dragon(hide) => {
                if h.remove(hide.leather, hide.amount)? {
                    if hide.name.contains("VAMBS") {
                        let name = name_of(h, hide.product)?.to_lowercase();
                        h.send_message(&format!("You make a pair of {name}'s."))?;
                    } else {
                        let an = if is_plus_n(Some(&name_of(h, hide.product)?.to_lowercase()))? {
                            "an"
                        } else {
                            "a"
                        };
                        let name = name_of(h, hide.product)?.to_lowercase();
                        h.send_message(&format!("You make {an} {name}."))?;
                    }
                    h.add(hide.product)?;
                    h.add_experience(hide.experience)?;
                    decay_thread(h)?;
                    self.amount = self.amount.wrapping_sub(1);
                }
            }
        }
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
    fn the_tables_are_the_pinned_lists() {
        assert_eq!(soft_for_button(29).map(|s| s.product), Some(1059));
        assert_eq!(soft_for_button(35), None);
        assert_eq!(
            hide_for_leather(BLUE_LEATHER).map(|h| h.name),
            Some("BLUE_D_HIDE_VAMBS")
        );
        assert_eq!(hide_of(RED_LEATHER, "BODY").map(|h| h.product), Some(2501));
        assert_eq!(hide_of(NEEDLE, "BODY"), None);
        assert_eq!(is_plus_n(Some("Hardleather body")), Ok(true));
        assert_eq!(is_plus_n(Some("Leather body")), Ok(false));
        assert_eq!(is_plus_n(None), Ok(false));
        assert_eq!(is_plus_n(Some("")), Err(Error::Index));
    }
}
