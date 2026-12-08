//! `content.global.skill.crafting.StuddedArmourPlugin` with its
//! `StudArmourPulse` and `StuddedArmour`, `SnakeSkinPlugin` with
//! `armour.SnakeSkin` and `armour.SnakeSkinPulse`, and `StitchCraftPlugin`:
//! steel studs on leather chaps and bodies, snakeskin on a needle, and the
//! needle on leather; and `content.region.fremennik.neitiznot.handlers.
//! YakArmourPlugin` with its `YakArmourPulse`: the needle on cured
//! yak-hide.
//!
//! Differential corpus: `fixtures/crafting-armour` (oracle/crafting-armour),
//! replayed by `tests/crafting_armour.rs` over these functions with the
//! oracle's declared state. Every outside call is a [`Host`] method.
//!
//! Covered: the tables, what the three plugins register, their `handle`,
//! the two SkillDialogueHandlers' `create`, `getAll` and snakeskin's
//! `getName`, `LeatherCrafting.decayThread`, and both pulses with
//! `SkillPulse`'s `start`, `pulse` and `stop`. Not covered: the rest of
//! crafting (docs/crafting-armour.md).

/// `Skills.CRAFTING`.
pub const CRAFTING: i32 = 12;
/// StuddedArmourPlugin's `STEEL_STUDS` and its allowed node.
pub const STUDS: i32 = 2370;
/// `LeatherCrafting.NEEDLE`: SnakeSkinPlugin's allowed node and the item
/// StitchCraftPlugin is registered under.
pub const NEEDLE: i32 = 1733;
/// `LeatherCrafting.THREAD`'s id (its amount is one).
pub const THREAD: i32 = 1734;
/// The snakeskin SnakeSkinPlugin is registered under.
pub const SNAKESKIN: i32 = 6289;
/// StitchCraftPlugin's allowed node: soft leather.
pub const LEATHER: i32 = 1741;
/// The interface StitchCraftPlugin opens.
pub const STITCH_INTERFACE: i32 = 154;
/// The attribute StitchCraftPlugin puts the used item's id in.
pub const LEATHER_ID: &str = "leatherId";
/// Both pulses' animation.
pub const ANIMATION: i32 = 1249;
/// `LeatherCrafting.decayThread`'s attribute, as read and as written.
pub const THREAD_CHARGES: &str = "threadCharges";
pub const THREAD_CHARGES_SAVED: &str = "/save:threadCharges";

/// The classes (`scan.initializable` names the plugins).
pub const STUDDED_CLASS: &str = "content.global.skill.crafting.StuddedArmourPlugin";
pub const STUD_PULSE_CLASS: &str =
    "content.global.skill.crafting.StuddedArmourPlugin$StudArmourPulse";
pub const SNAKESKIN_CLASS: &str = "content.global.skill.crafting.SnakeSkinPlugin";
pub const SNAKESKIN_PULSE_CLASS: &str = "content.global.skill.crafting.armour.SnakeSkinPulse";
pub const STITCH_CLASS: &str = "content.global.skill.crafting.StitchCraftPlugin";
/// The anonymous SkillDialogueHandlers.
pub const STUDDED_DIALOGUE_CLASS: &str = "content.global.skill.crafting.StuddedArmourPlugin$1";
pub const SNAKESKIN_DIALOGUE_CLASS: &str = "content.global.skill.crafting.SnakeSkinPlugin$1";
/// YakArmourPlugin, its pulse and its anonymous SkillDialogueHandler.
pub const YAK_CLASS: &str = "content.region.fremennik.neitiznot.handlers.YakArmourPlugin";
pub const YAK_PULSE_CLASS: &str =
    "content.region.fremennik.neitiznot.handlers.YakArmourPlugin$YakArmourPulse";
pub const YAK_DIALOGUE_CLASS: &str =
    "content.region.fremennik.neitiznot.handlers.YakArmourPlugin$1";
/// The scanned class whose `newInstance` defines YakArmourPlugin.
pub const YAK_DEFINED_BY: &str = "content.region.fremennik.neitiznot.handlers.NeitiznotZone";
/// The cured yak-hide YakArmourPlugin is registered under.
pub const CURED_YAK_HIDE: i32 = 10820;
/// YakArmourPlugin's `BODY` and `LEGS`.
pub const YAK_BODY: i32 = 10822;
pub const YAK_LEGS: i32 = 10824;

#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    /// A NullPointerException.
    Null,
    /// A ClassCastException.
    Cast,
    /// An ArrayIndexOutOfBoundsException.
    Index,
    /// A failure of the binding, not of the original.
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

/// A `StuddedArmour` constant.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Studded {
    pub name: &'static str,
    pub item: i32,
    pub studded: i32,
    pub level: i32,
    pub experience: f64,
}
pub const STUDDED: [Studded; 2] = [
    Studded {
        name: "CHAPS",
        item: 1095,
        studded: 1097,
        level: 44,
        experience: 42.0,
    },
    Studded {
        name: "BODY",
        item: 1129,
        studded: 1133,
        level: 41,
        experience: 40.0,
    },
];

/// `StuddedArmour.forItem(item)` of an item that is not null.
pub fn studded_for(item: i32) -> Option<&'static Studded> {
    STUDDED.iter().find(|s| s.item == item)
}

/// A `SnakeSkin` constant.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Skin {
    pub name: &'static str,
    pub product: i32,
    pub level: i32,
    pub experience: f64,
    pub required: i32,
}
pub const SKINS: [Skin; 5] = [
    Skin {
        name: "SNAKESKIN_BOOT",
        product: 6328,
        level: 45,
        experience: 30.0,
        required: 6,
    },
    Skin {
        name: "SNAKESKIN_VAMBRACES",
        product: 6330,
        level: 47,
        experience: 35.0,
        required: 8,
    },
    Skin {
        name: "SNAKESKIN_BANDANA",
        product: 6326,
        level: 48,
        experience: 45.0,
        required: 5,
    },
    Skin {
        name: "SNAKESKIN_CHAPS",
        product: 6324,
        level: 51,
        experience: 50.0,
        required: 12,
    },
    Skin {
        name: "SNAKESKIN_BODY",
        product: 6322,
        level: 53,
        experience: 55.0,
        required: 15,
    },
];

/// SnakeSkinPlugin's dialogue `getName(item)`.
pub fn skin_label(id: i32) -> &'static str {
    match id {
        6328 => "Boots",
        6330 => "Vambs",
        6326 => "Bandana",
        6324 => "Chaps",
        _ => "Body",
    }
}

/// What the bodies ask of the world, for one player.
pub trait Host {
    /// `new SkillDialogueHandler(player, SkillDialogue.ONE_OPTION,
    /// armour.getStudded()) {..}.open()`: `base` is the event's base item.
    fn open_studded_dialogue(&mut self, armour: &'static Studded, base: i32) -> Result<()>;
    /// `new SkillDialogueHandler(player, SkillDialogue.FIVE_OPTION,
    /// getSkins()) {..}.open()`: `used` is the event's used item, if any.
    fn open_skin_dialogue(&mut self, used: Option<i32>) -> Result<()>;
    /// `new SkillDialogueHandler(player, SkillDialogue.TWO_OPTION, LEGS,
    /// BODY) {..}.open()`: `used` is the event's used item, if any.
    fn open_yak_dialogue(&mut self, used: Option<i32>) -> Result<()>;
    /// `player.getInventory().contains(id, amount)` (and `containsItem`).
    fn contains(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `player.getInventory().getAmount(item)`.
    fn amount(&mut self, id: i32) -> Result<i32>;
    /// `player.getInventory().getAmount(item)` of an item that may be
    /// null (0 for null).
    fn amount_of(&mut self, id: Option<i32>) -> Result<i32>;
    /// `player.getInventory().remove(new Item(id, amount))`.
    fn remove(&mut self, id: i32, amount: i32) -> Result<bool>;
    /// `player.getInventory().remove(armour.getItem(), STEEL_STUDS)`: each
    /// is removed whether or not the other was; true when both were.
    fn remove_both(&mut self, first: i32, second: i32) -> Result<bool>;
    /// `player.getInventory().add(item)` of one; the answer is not read.
    fn add(&mut self, id: i32) -> Result<()>;
    /// `player.sendMessage(message)`.
    fn player_message(&mut self, message: &str) -> Result<()>;
    /// ContentAPI `removeItem(player, id, Container.INVENTORY)`.
    fn remove_item(&mut self, id: i32) -> Result<bool>;
    /// `player.getSkills().getLevel(Skills.CRAFTING)`.
    fn level(&mut self) -> Result<i32>;
    /// `item.getName()`: the name the Item took from its definition when
    /// it was constructed; `None` for a null name.
    fn item_name(&mut self, id: i32) -> Result<Option<String>>;
    /// `player.getPacketDispatch().sendMessage(message)`.
    fn send_message(&mut self, message: &str) -> Result<()>;
    /// ContentAPI `sendMessage(player, message)`.
    fn api_send_message(&mut self, message: &str) -> Result<()>;
    /// `player.getDialogueInterpreter().sendDialogue(message)`.
    fn send_dialogue(&mut self, message: &str) -> Result<()>;
    /// `player.getInterfaceManager().open(new Component(id))`.
    fn open_interface(&mut self, id: i32) -> Result<()>;
    /// `player.getInterfaceManager().close()`.
    fn close_interface(&mut self) -> Result<()>;
    /// `player.getAttributes().put("leatherId", id)`.
    fn put_leather_id(&mut self, id: i32) -> Result<()>;
    /// `getAttribute(player, "threadCharges", 5)`.
    fn thread_charges(&mut self) -> Result<i32>;
    /// `setAttribute(player, "/save:threadCharges", charges)`.
    fn set_thread_charges(&mut self, charges: i32) -> Result<()>;
    /// `player.getSkills().addExperience(Skills.CRAFTING, xp, true)`.
    fn add_experience(&mut self, xp: f64) -> Result<()>;
    /// `player.getPulseManager().run(pulse)`: the pulse is constructed
    /// stopped and the manager runs its `start`.
    fn run_pulse(&mut self, pulse: ArmourPulse) -> Result<()>;
    /// `player.animate(Animation.create(1249))`.
    fn animate(&mut self, id: i32) -> Result<()>;
    /// `player.animate(new Animation(-1, Priority.HIGH))`.
    fn reset_animation(&mut self) -> Result<()>;
}

/// `StuddedArmourPlugin.handle(event)`: `base` is `event.getBaseItem()`'s
/// id, or none when the node used with is not an item.
pub fn studded_handle<H: Host>(h: &mut H, base: Option<i32>) -> Result<bool> {
    let base = base.ok_or(Error::Null)?;
    // forItem's null is dereferenced by `armour.getStudded()`.
    let armour = studded_for(base).ok_or(Error::Null)?;
    if h.amount(armour.item)? == 1 {
        studded_create(h, armour, base, 1)?;
    } else {
        h.open_studded_dialogue(armour, base)?;
    }
    Ok(true)
}

/// The studded dialogue's `create(amount, index)`: the index is not read.
pub fn studded_create<H: Host>(
    h: &mut H,
    armour: &'static Studded,
    base: i32,
    amount: i32,
) -> Result<()> {
    h.run_pulse(ArmourPulse::new(Kind::Studs(armour), Some(base), amount))
}

/// The studded dialogue's `getAll(index)`: the studs held.
pub fn studded_get_all<H: Host>(h: &mut H) -> Result<i32> {
    h.amount(STUDS)
}

/// `SnakeSkinPlugin.handle(event)`.
pub fn skin_handle<H: Host>(h: &mut H, used: Option<i32>) -> Result<bool> {
    h.open_skin_dialogue(used)?;
    Ok(true)
}

/// The snakeskin dialogue's `create(amount, index)`.
pub fn skin_create<H: Host>(h: &mut H, used: Option<i32>, amount: i32, index: i32) -> Result<()> {
    let skin = usize::try_from(index)
        .ok()
        .and_then(|index| SKINS.get(index))
        .ok_or(Error::Index)?;
    h.run_pulse(ArmourPulse::new(Kind::Skin(skin), used, amount))
}

/// The snakeskin dialogue's `getAll(index)`: the snakeskins held.
pub fn skin_get_all<H: Host>(h: &mut H) -> Result<i32> {
    h.amount(SNAKESKIN)
}

/// `StitchCraftPlugin.handle(event)`: `used` is `event.getUsedItem()`'s id.
pub fn stitch_handle<H: Host>(h: &mut H, used: Option<i32>) -> Result<bool> {
    let used = used.ok_or(Error::Null)?;
    h.put_leather_id(used)?;
    h.open_interface(STITCH_INTERFACE)?;
    Ok(true)
}

/// `YakArmourPlugin.handle(event)`: `used` is `event.getUsedItem()`'s id.
pub fn yak_handle<H: Host>(h: &mut H, used: Option<i32>) -> Result<bool> {
    h.open_yak_dialogue(used)?;
    Ok(true)
}

/// The yak dialogue's `create(amount, index)`: index 1 is the body.
pub fn yak_create<H: Host>(h: &mut H, amount: i32, index: i32) -> Result<()> {
    let node = if index == 1 { YAK_BODY } else { YAK_LEGS };
    h.run_pulse(ArmourPulse::new(Kind::Yak(index), Some(node), amount))
}

/// The yak dialogue's `getAll(index)`: the event's used item held.
pub fn yak_get_all<H: Host>(h: &mut H, used: Option<i32>) -> Result<i32> {
    h.amount_of(used)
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

/// Which pulse.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Kind {
    /// A `StudArmourPulse`.
    Studs(&'static Studded),
    /// A `SnakeSkinPulse`.
    Skin(&'static Skin),
    /// A `YakArmourPulse` with its dialogue index (1 is the body).
    Yak(i32),
}

/// A `StudArmourPulse` or a `SnakeSkinPulse`.
#[derive(Debug, Clone, PartialEq)]
pub struct ArmourPulse {
    pub kind: Kind,
    /// `SkillPulse.node`: the item's id, or none for a null node.
    pub node: Option<i32>,
    pub amount: i32,
    pub ticks: i32,
    /// `Pulse.running`.
    pub running: bool,
}
impl ArmourPulse {
    pub fn new(kind: Kind, node: Option<i32>, amount: i32) -> Self {
        Self {
            kind,
            node,
            amount,
            ticks: 0,
            running: false,
        }
    }
    pub fn class(&self) -> &'static str {
        match self.kind {
            Kind::Studs(_) => STUD_PULSE_CLASS,
            Kind::Skin(_) => SNAKESKIN_PULSE_CLASS,
            Kind::Yak(_) => YAK_PULSE_CLASS,
        }
    }
    fn check_requirements<H: Host>(&mut self, h: &mut H) -> Result<bool> {
        match self.kind {
            Kind::Studs(armour) => {
                if h.level()? < armour.level {
                    h.send_message(&format!(
                        "You need a Crafting level of at least {} to do this.",
                        armour.level
                    ))?;
                    return Ok(false);
                }
                if !h.contains(STUDS, 1)? {
                    h.send_message("You need studs in order to make studded armour.")?;
                    return Ok(false);
                }
                h.contains(armour.item, 1)
            }
            Kind::Skin(skin) => {
                if h.level()? < skin.level {
                    h.send_dialogue(&format!(
                        "You need a crafting level of {} to make this.",
                        skin.level
                    ))?;
                    return Ok(false);
                }
                if !h.contains(NEEDLE, 1)? {
                    return Ok(false);
                }
                if !h.contains(THREAD, 1)? {
                    h.send_dialogue("You need thread to make this.")?;
                    return Ok(false);
                }
                if !h.contains(SNAKESKIN, skin.required)? {
                    h.send_dialogue(&format!(
                        "You need {} snakeskins in order to do this.",
                        skin.required
                    ))?;
                    return Ok(false);
                }
                h.close_interface()?;
                Ok(true)
            }
            Kind::Yak(index) => {
                let level = if index == 1 { 46 } else { 43 };
                if h.level()? < level {
                    h.send_dialogue(&format!(
                        "You need a Crafting level of at least {level} in order to do this."
                    ))?;
                    return Ok(false);
                }
                if !h.contains(NEEDLE, 1)? {
                    return Ok(false);
                }
                if !h.contains(THREAD, 1)? {
                    h.send_dialogue("You need some thread to make anything out of leather.")?;
                    return Ok(false);
                }
                let required = if index == 1 { 2 } else { 1 };
                if !h.contains(CURED_YAK_HIDE, required)? {
                    h.send_dialogue(
                        "You don't have the required amount of yak-hide in order to do this.",
                    )?;
                    return Ok(false);
                }
                h.close_interface()?;
                Ok(true)
            }
        }
    }
    /// `message(0)`: only StudArmourPulse overrides it.
    fn message<H: Host>(&mut self, h: &mut H) -> Result<()> {
        if let Kind::Studs(_) = self.kind {
            let node = self.node.ok_or(Error::Null)?;
            let name = h.item_name(node)?.ok_or(Error::Null)?;
            h.send_message(&format!(
                "You use the studs with the {}.",
                name.to_lowercase()
            ))?;
        }
        Ok(())
    }
    /// `SkillPulse.start()`.
    pub fn start<H: Host>(&mut self, h: &mut H) -> Result<()> {
        if self.check_requirements(h)? {
            self.running = true;
            self.message(h)?;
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
            Kind::Studs(armour) => {
                if h.remove_both(armour.item, STUDS)? {
                    h.add(armour.studded)?;
                    h.add_experience(armour.experience)?;
                    let name = h.item_name(armour.studded)?.ok_or(Error::Null)?;
                    h.send_message(&format!("You make a {}.", name.to_lowercase()))?;
                }
            }
            Kind::Skin(skin) => {
                if h.remove(SNAKESKIN, skin.required)? {
                    h.add(skin.product)?;
                    h.add_experience(skin.experience)?;
                    decay_thread(h)?;
                }
            }
            Kind::Yak(index) => {
                let required = if index == 1 { 2 } else { 1 };
                if h.remove(CURED_YAK_HIDE, required)? {
                    let node = self.node.ok_or(Error::Null)?;
                    h.add(node)?;
                    h.add_experience(32.0)?;
                    decay_thread(h)?;
                    let name = h.item_name(node)?.ok_or(Error::Null)?;
                    h.player_message(&format!("You make {}.", name.to_lowercase()))?;
                }
            }
        }
        self.amount = self.amount.wrapping_sub(1);
        Ok(self.amount < 1)
    }
    /// `SkillPulse.stop()`: `resetAnimation` is true; `message(1)` does
    /// nothing in either pulse.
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
        assert_eq!(STUDDED.map(|s| s.studded), [1097, 1133]);
        assert_eq!(SKINS.map(|s| s.required), [6, 8, 5, 12, 15]);
        assert_eq!(studded_for(1129).map(|s| s.name), Some("BODY"));
        assert_eq!(studded_for(STUDS), None);
        assert_eq!(skin_label(6322), "Body");
    }
}
