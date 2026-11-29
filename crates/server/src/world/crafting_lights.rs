//! `content.global.skill.crafting.lightsources` (`LightSources`,
//! `LanternCrafting`, `LightSourceLighter` and `LightSourceExtinguisher`)
//! and `content.global.skill.crafting.SnelmCraftPlugin` with its
//! `SnelmCraftPulse`: lanterns put together, light sources lit with a
//! tinderbox and put out, and snail shells chiselled into helmets.
//!
//! Differential corpus: `fixtures/crafting-lights` (oracle/crafting-lights),
//! replayed by `tests/crafting_lights.rs` over these functions with the
//! oracle's declared state. Every outside call is a [`Host`] method.
//!
//! Covered: the tables, what the four plugins register, their `handle`,
//! and the snelm pulse with `SkillPulse`'s `start`, `pulse` and `stop`. Not
//! covered: the rest of crafting (docs/crafting-lights.md).

/// `Skills.CRAFTING` and `Skills.FIREMAKING`.
pub const CRAFTING: i32 = 12;
pub const FIREMAKING: i32 = 11;
/// The tinderbox.
pub const TINDERBOX: i32 = 590;
/// The chisel, SnelmCraftPlugin's allowed node.
pub const CHISEL: i32 = 1755;
/// The option LightSourceExtinguisher handles.
pub const EXTINGUISH: &str = "extinguish";
/// The Sea Slug platform's region, where a tinderbox is damp.
pub const DAMP_REGION: i32 = 11059;
/// Temple of Ikov's dark basement.
pub const IKOV_REGION: i32 = 10648;
pub const IKOV_DARK: [i32; 3] = [2639, 9738, 0];
/// The light basement lies this far north of the dark one.
pub const IKOV_LIGHT_OFFSET: i32 = 23;

/// The classes (`scan.initializable` names the plugins).
pub const LANTERN_CLASS: &str = "content.global.skill.crafting.lightsources.LanternCrafting";
pub const LIGHTER_CLASS: &str = "content.global.skill.crafting.lightsources.LightSourceLighter";
pub const EXTINGUISHER_CLASS: &str =
    "content.global.skill.crafting.lightsources.LightSourceExtinguisher";
pub const SNELM_CLASS: &str = "content.global.skill.crafting.SnelmCraftPlugin";
pub const SNELM_PULSE_CLASS: &str =
    "content.global.skill.crafting.SnelmCraftPlugin$SnelmCraftPulse";

/// LanternCrafting's allowed nodes and the items it is registered under.
pub const LANTERN_ALLOWED: [i32; 5] = [36, 38, 4525, 4542, 1607];
pub const LANTERN_KEYS: [i32; 3] = [4527, 4540, 4544];
/// LightSourceLighter's allowed nodes and the items it is registered under.
pub const LIGHTER_ALLOWED: [i32; 3] = [TINDERBOX, 36, 38];
pub const LIGHTER_KEYS: [i32; 9] = [590, 596, 4529, 4532, 4522, 4537, 4548, 4701, 9064];
/// SnelmCraftPlugin's `DATA`: each shell and its helmet.
pub const SNELMS: [[i32; 2]; 9] = [
    [3345, 3327],
    [3355, 3337],
    [3349, 3331],
    [3359, 3341],
    [3347, 3329],
    [3357, 3339],
    [3351, 3333],
    [3361, 3343],
    [3353, 3335],
];
/// The level, the experience and the message of a snelm.
pub const SNELM_LEVEL: i32 = 15;
pub const SNELM_EXPERIENCE: f64 = 32.5;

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

/// A `LightSources` constant.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Light {
    pub name: &'static str,
    pub empty: i32,
    pub full: i32,
    pub lit: i32,
    pub level: i32,
    pub open_flame: bool,
}
const fn light(
    name: &'static str,
    empty: i32,
    full: i32,
    lit: i32,
    level: i32,
    open_flame: bool,
) -> Light {
    Light {
        name,
        empty,
        full,
        lit,
        level,
        open_flame,
    }
}
pub const LIGHTS: [Light; 11] = [
    light("WHITE_CANDLE", 0, 36, 33, 0, true),
    light("BLACK_CANDLE", 0, 38, 32, 0, true),
    light("TORCH", 0, 596, 594, 0, true),
    light("WHITE_CANDLE_LANTERN", 4527, 4529, 4531, 4, true),
    light("BLACK_CANDLE_LANTERN", 4527, 4532, 4534, 4, true),
    light("OIL_LAMP", 4525, 4522, 4524, 12, true),
    light("OIL_LANTERN", 4535, 4537, 4539, 26, false),
    light("BULLSEYE_LANTERN", 4546, 4548, 4550, 49, false),
    light("SAPPHIRE_LANTERN", 0, 4701, 4702, 49, false),
    light("MINING_HELMET", 0, 5014, 5013, 65, false),
    light("EMERALD_LANTERN", 0, 9064, 9065, 49, false),
];

/// `LightSources.forId(id)`: a light by its full or its lit id.
pub fn light_for(id: i32) -> Option<&'static Light> {
    LIGHTS.iter().find(|l| l.full == id || l.lit == id)
}

/// An item of a use-with event, as `event.used` and `event.usedWith` give
/// it: its id, amount and slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Item {
    pub id: i32,
    pub amount: i32,
    pub slot: i32,
}

/// What the bodies ask of the world, for one player.
pub trait Host {
    /// `player.getInventory().remove(item)`.
    fn remove(&mut self, item: Item) -> Result<bool>;
    /// `player.getInventory().add(new Item(id))`; the answer is not read.
    fn add(&mut self, id: i32) -> Result<()>;
    /// `player.getInventory().replace(new Item(id), slot)`.
    fn replace(&mut self, id: i32, slot: i32) -> Result<()>;
    /// `player.getSkills().getLevel(skill)`.
    fn level(&mut self, skill: i32) -> Result<i32>;
    /// `player.getSkills().getStaticLevel(skill)`.
    fn static_level(&mut self, skill: i32) -> Result<i32>;
    /// `player.sendMessage(message)`.
    fn send_message(&mut self, message: &str) -> Result<()>;
    /// ContentAPI `sendMessage(player, message)`.
    fn api_send_message(&mut self, message: &str) -> Result<()>;
    /// `player.getLocation()`: its x, y and plane.
    fn location(&mut self) -> Result<[i32; 3]>;
    /// `player.getLocation().isInRegion(region)`.
    fn in_region(&mut self, region: i32) -> Result<bool>;
    /// `player.getLocation().withinDistance(new Location(x, y, z), dist)`.
    fn within_distance(&mut self, other: [i32; 3], dist: i32) -> Result<bool>;
    /// ContentAPI `teleport(player, location)` (INSTANT).
    fn teleport(&mut self, to: [i32; 3]) -> Result<()>;
    /// ContentAPI `closeDialogue(player)`.
    fn close_dialogue(&mut self) -> Result<()>;
    /// `player.dispatch(new LitLightSourceEvent(id))`.
    fn dispatch_lit(&mut self, id: i32) -> Result<()>;
    /// `LightSource.getActiveLightSource(player).product.name`: `None`
    /// when the player has no light source (the original dereferences it)
    /// and `Some(None)` for a null name.
    fn active_light_name(&mut self) -> Result<Option<Option<String>>>;
    /// `log(class, Log.WARN, message)`.
    fn log_warn(&mut self, message: &str) -> Result<()>;
    /// `player.lock(ticks)`.
    fn lock(&mut self, ticks: i32) -> Result<()>;
    /// `player.getSkills().addExperience(Skills.CRAFTING, xp, true)`.
    fn add_experience(&mut self, xp: f64) -> Result<()>;
    /// `player.getPulseManager().run(pulse)`: the pulse is constructed
    /// stopped and the manager runs its `start`.
    fn run_pulse(&mut self, pulse: SnelmPulse) -> Result<()>;
    /// `player.animate(new Animation(-1, Priority.HIGH))`.
    fn reset_animation(&mut self) -> Result<()>;
}

/// `removeEventItems`: the used item, then the item used with.
fn remove_event_items<H: Host>(h: &mut H, used: Item, with: Item) -> Result<()> {
    h.remove(used)?;
    h.remove(with)?;
    Ok(())
}

/// `LanternCrafting.handle(event)`: `None` for a null event.
pub fn lantern_handle<H: Host>(h: &mut H, event: Option<(Item, Item)>) -> Result<bool> {
    let Some((used, with)) = event else {
        return Ok(false);
    };
    match used.id {
        4527 => match with.id {
            36 | 38 => {
                remove_event_items(h, used, with)?;
                h.add(if with.id == 36 { 4529 } else { 4532 })?;
                h.send_message("You place the unlit candle inside the lantern.")?;
                Ok(true)
            }
            _ => Ok(false),
        },
        4540 => match with.id {
            4525 => {
                remove_event_items(h, used, with)?;
                h.add(4535)?;
                h.send_message("You place the oil lamp inside its metal frame.")?;
                Ok(true)
            }
            _ => Ok(false),
        },
        4544 => match with.id {
            4542 => {
                remove_event_items(h, used, with)?;
                h.add(4546)?;
                h.send_message("You fashion the lens onto the lantern.")?;
                Ok(true)
            }
            1607 => {
                if h.level(CRAFTING)? >= 20 {
                    remove_event_items(h, used, with)?;
                    h.add(4700)?;
                    h.send_message("You fashion the gem into a lens and fit it onto the lantern.")?;
                } else {
                    h.send_message("You require a crafting level of 20 to use a gem as a lens.")?;
                }
                Ok(true)
            }
            _ => Ok(false),
        },
        _ => Ok(false),
    }
}

/// `Container.replace(item, with)` of the two lighting plugins: the item
/// is removed, and when it was, the other added.
fn swap<H: Host>(h: &mut H, item: Item, with: i32) -> Result<()> {
    if h.remove(item)? {
        h.add(with)?;
    }
    Ok(())
}

/// `LightSourceLighter.handle(event)`: `None` for a null event.
pub fn lighter_handle<H: Host>(h: &mut H, event: Option<(Item, Item)>) -> Result<bool> {
    let Some((used, with)) = event else {
        return Ok(false);
    };
    let item = if used.id == TINDERBOX { with } else { used };
    let Some(source) = light_for(item.id) else {
        return Ok(false);
    };
    if h.in_region(DAMP_REGION)? {
        h.send_message("Your tinderbox is damp from the sea crossing. It won't work here.")?;
        return Ok(true);
    }
    if h.in_region(IKOV_REGION)? && h.within_distance(IKOV_DARK, 8)? {
        // `Location.create(location.x, location.y + 23, location.z)`, each
        // read from its own `getLocation()`.
        let x = h.location()?[0];
        let y = h.location()?[1].wrapping_add(IKOV_LIGHT_OFFSET);
        let z = h.location()?[2];
        h.teleport([x, y, z])?;
        h.close_dialogue()?;
    }
    // `light(player, item, lightSource)`.
    if h.level(FIREMAKING)? < source.level {
        h.send_message(&format!(
            "You need a Firemaking level of at least {} to light this.",
            source.level
        ))?;
    } else {
        swap(h, item, source.lit)?;
        h.dispatch_lit(source.lit)?;
    }
    Ok(true)
}

/// `LightSourceExtinguisher.handle(player, node, option)`: `node` is the
/// item, `None` for a null node.
pub fn extinguish_handle<H: Host>(h: &mut H, node: Option<Item>) -> Result<bool> {
    let Some(node) = node else {
        return Ok(false);
    };
    let Some(source) = light_for(node.id) else {
        h.log_warn(&format!("UNHANDLED EXTINGUISH OPTION: ID = {}", node.id))?;
        return Ok(false);
    };
    if h.in_region(IKOV_REGION)? {
        let name = h.active_light_name()?.ok_or(Error::Null)?;
        let name = name.ok_or(Error::Null)?;
        h.api_send_message(&format!(
            "Extinguishing the {} would leave you without a light source.",
            name.to_lowercase()
        ))?;
        return Ok(true);
    }
    swap(h, node, source.full)?;
    Ok(true)
}

/// `SnelmCraftPlugin.handle(event)`: `used` is `event.getUsedItem()`.
pub fn snelm_handle<H: Host>(h: &mut H, used: Option<Item>) -> Result<bool> {
    let mut snelm = None;
    for data in &SNELMS {
        for _ in data.iter() {
            if data[0] == used.ok_or(Error::Null)?.id {
                snelm = Some(data);
                break;
            }
        }
    }
    let Some(data) = snelm else {
        return Ok(false);
    };
    h.lock(1)?;
    h.run_pulse(SnelmPulse::new(used, data))?;
    Ok(true)
}

/// A `SnelmCraftPulse`.
#[derive(Debug, Clone, PartialEq)]
pub struct SnelmPulse {
    /// `SkillPulse.node`: the shell.
    pub node: Option<Item>,
    pub data: &'static [i32; 2],
    /// `Pulse.running`.
    pub running: bool,
}
impl SnelmPulse {
    pub fn new(node: Option<Item>, data: &'static [i32; 2]) -> Self {
        Self {
            node,
            data,
            running: false,
        }
    }
    fn check_requirements<H: Host>(&mut self, h: &mut H) -> Result<bool> {
        if h.static_level(CRAFTING)? < SNELM_LEVEL {
            h.send_message("You need a Crafting level of at least 15 in order to do this.")?;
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
        h.send_message("You craft the shell into a helmet.")?;
        let helmet = self.data[1];
        let slot = self.node.ok_or(Error::Null)?.slot;
        h.replace(helmet, slot)?;
        h.add_experience(SNELM_EXPERIENCE)?;
        Ok(true)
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
        assert_eq!(light_for(33).map(|l| l.name), Some("WHITE_CANDLE"));
        assert_eq!(light_for(4527), None);
        assert_eq!(SNELMS[8], [3353, 3335]);
    }
}
