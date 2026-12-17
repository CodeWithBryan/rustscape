//! The Kharidian desert's heat (`content.region.desert.handlers.DesertZone`):
//! its MapZone ("Desert Zone", entered and left), the static heat pulse
//! (`DesertZone$1`, a `Pulse(3)` on the world pulser), the water vessels
//! that evaporate, the waterskins drunk and the thirst damage.
//!
//! Differential corpus: `fixtures/desert-zone` (oracle/desert-zone),
//! replayed by `tests/desert_zone.rs` over these functions with the
//! oracle's declared state. Every outside call is a [`Host`] method; the
//! static `PLAYERS` list and the pulse's running flag are the host's.

/// The scanned class, the zone's name and the pulse's class.
pub const CLASS: &str = "content.region.desert.handlers.DesertZone";
pub const PULSE_CLASS: &str = "content.region.desert.handlers.DesertZone$1";
pub const NAME: &str = "Desert Zone";
/// `configure`'s `ZoneBorders(3063, 2725, 3544, 3115)`.
pub const BORDERS: [i32; 4] = [3063, 2725, 3544, 3115];
/// Its exceptions, in order: the Bandit camp, Nardah (twice), the Bedabin
/// camp, the pyramid, Sophanem, Pollnivneach, the agility pyramid's top and
/// the mining camp (above and below ground).
pub const EXCEPTIONS: [[i32; 4]; 10] = [
    [3152, 2961, 3191, 2999],
    [3398, 2914, 3450, 2941],
    [3410, 2883, 3450, 2941],
    [3147, 3019, 3185, 3059],
    [3217, 2881, 3248, 2914],
    [3264, 2752, 3323, 2810],
    [3326, 2942, 3371, 3006],
    [3007, 4672, 3071, 4735],
    [3274, 3014, 3305, 3041],
    [3260, 9408, 3331, 9472],
];
/// `WATER_SKINS` (4 to 1 mouthfuls); a drink gives the id two higher.
pub const WATER_SKINS: [i32; 4] = [1823, 1825, 1827, 1829];
pub const EMPTY_SKIN: i32 = 1831;
/// `VESSILS`: each full vessel and what is left once it evaporates.
pub const VESSELS: [(i32, i32); 5] = [
    (1937, 1935),
    (1929, 1925),
    (1921, 1923),
    (227, 229),
    (4458, 1980),
];
/// The desert robes that each add 17 ticks: the shirt, the robe, the boots.
pub const ROBES: [i32; 3] = [1833, 1835, 1837];
pub const BASE_DELAY: i32 = 116;
pub const ROBE_DELAY: i32 = 17;
pub const ANIMATION: i32 = 829;
/// `Sounds.LIQUID_2401`.
pub const DRINK_SOUND: i32 = 2401;
pub const PULSE_DELAY: i32 = 3;
/// The attribute of the next effect's tick.
pub const ATTRIBUTE: &str = "desert-delay";
pub const THIRST: &str = "You start dying of thirst while you're in the desert.";
pub const DRINK: &str = "You take a drink of water.";
pub const FILL: &str = "Perhaps you should fill up one of your empty waterskins.";
pub const GET_SKIN: &str = "You should get a waterskin for any travelling in the desert.";

#[derive(Debug, Clone, PartialEq)]
pub enum Error {
    /// A NullPointerException.
    Null,
    /// A failure of the binding, not of the original.
    Binding(String),
}
pub type Result<T> = std::result::Result<T, Error>;

pub trait Host {
    /// A player.
    type P: Clone + PartialEq;
    /// The static `PLAYERS` list.
    fn players(&mut self) -> &mut Vec<Self::P>;
    /// `pulse.isRunning()`, `restart()`, `start()`, `stop()` and
    /// `GameWorld.getPulser().submit(pulse)`.
    fn pulse_running(&mut self) -> Result<bool>;
    fn pulse_restart(&mut self) -> Result<()>;
    fn pulse_start(&mut self) -> Result<()>;
    fn pulse_stop(&mut self) -> Result<()>;
    fn submit(&mut self) -> Result<()>;
    /// `GameWorld.getTicks()`.
    fn ticks(&mut self) -> Result<i32>;
    /// `getAttribute(key, false)`.
    fn attribute_bool(&mut self, p: &Self::P, key: &str) -> Result<bool>;
    /// `getAttribute(key, fallback)` of an int.
    fn attribute_int(&mut self, p: &Self::P, key: &str, fallback: i32) -> Result<i32>;
    /// `setAttribute("desert-delay", tick)`, `removeAttribute`.
    fn set_delay(&mut self, p: &Self::P, tick: i32) -> Result<()>;
    fn remove_delay(&mut self, p: &Self::P) -> Result<()>;
    /// `getInterfaceManager().isOpened()`, `hasChatbox()`.
    fn is_opened(&mut self, p: &Self::P) -> Result<bool>;
    fn has_chatbox(&mut self, p: &Self::P) -> Result<bool>;
    /// `getLocks().isMovementLocked()`.
    fn movement_locked(&mut self, p: &Self::P) -> Result<bool>;
    /// `getInventory().contains(id, amount)`.
    fn inventory_contains(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<bool>;
    /// `getInventory().containsItem(new Item(id))`.
    fn inventory_contains_item(&mut self, p: &Self::P, id: i32) -> Result<bool>;
    /// `getInventory().remove(new Item(id))`.
    fn inventory_remove(&mut self, p: &Self::P, id: i32) -> Result<bool>;
    /// `getInventory().add(new Item(id))`.
    fn inventory_add(&mut self, p: &Self::P, id: i32) -> Result<()>;
    /// `getEquipment().contains(id, 1)`.
    fn equipment_contains(&mut self, p: &Self::P, id: i32) -> Result<bool>;
    /// `ItemDefinition.forId(id).getName()`.
    fn item_name(&mut self, id: i32) -> Result<String>;
    /// `getPacketDispatch().sendMessage(text)`.
    fn message(&mut self, p: &Self::P, text: &str) -> Result<()>;
    /// `getLocation().getY()`.
    fn location_y(&mut self, p: &Self::P) -> Result<i32>;
    /// `RandomFunction.random(low, high)`.
    fn random(&mut self, low: i32, high: i32) -> Result<i32>;
    /// ContentAPI `impact(player, amount, NORMAL)`.
    fn impact(&mut self, p: &Self::P, amount: i32) -> Result<()>;
    /// `animate(new Animation(829))`.
    fn animate(&mut self, p: &Self::P, animation: i32) -> Result<()>;
    /// ContentAPI `playAudio(player, id)`.
    fn play_audio(&mut self, p: &Self::P, id: i32) -> Result<()>;
}

/// `configure()` after its border registration: `pulse.stop()`.
pub fn configure<H: Host + ?Sized>(h: &mut H) -> Result<()> {
    h.pulse_stop()
}

/// `getDelay(player)`: 116, plus 17 per desert robe piece worn.
pub fn delay<H: Host + ?Sized>(h: &mut H, p: &H::P) -> Result<i32> {
    let mut delay = BASE_DELAY;
    for robe in ROBES {
        if h.equipment_contains(p, robe)? {
            delay += ROBE_DELAY;
        }
    }
    Ok(delay)
}

fn set_delay<H: Host + ?Sized>(h: &mut H, p: &H::P) -> Result<()> {
    let ticks = h.ticks()?;
    let tick = ticks.wrapping_add(delay(h, p)?);
    h.set_delay(p, tick)
}

/// `enter(entity)` of a player: always true. A player past tutorial stage
/// 71 is let in without the heat (the original's check).
pub fn enter<H: Host + ?Sized>(h: &mut H, p: &H::P) -> Result<bool> {
    if h.attribute_int(p, "tutorial:stage", 0)? > 71 {
        return Ok(true);
    }
    set_delay(h, p)?;
    h.players().push(p.clone());
    if !h.pulse_running()? {
        h.pulse_restart()?;
        h.pulse_start()?;
        h.submit()?;
    }
    Ok(true)
}

/// `leave(entity, logout)` of a player: `super.leave` (true).
pub fn leave<H: Host + ?Sized>(h: &mut H, p: &H::P) -> Result<bool> {
    let players = h.players();
    if let Some(at) = players.iter().position(|q| q == p) {
        players.remove(at);
    }
    h.remove_delay(p)?;
    Ok(true)
}

/// The heat pulse's `pulse()`: true (finished) once `PLAYERS` is empty.
pub fn pulse<H: Host + ?Sized>(h: &mut H) -> Result<bool> {
    let players = h.players().clone();
    for p in &players {
        if !h.attribute_bool(p, "tutorial:complete")?
            || h.is_opened(p)?
            || h.has_chatbox(p)?
            || h.movement_locked(p)?
        {
            continue;
        }
        if h.attribute_int(p, ATTRIBUTE, -1)? < h.ticks()? {
            effect(h, p)?;
        }
    }
    Ok(h.players().is_empty())
}

fn effect<H: Host + ?Sized>(h: &mut H, p: &H::P) -> Result<()> {
    set_delay(h, p)?;
    evaporate(h, p)?;
    if drink(h, p)? {
        return Ok(());
    }
    let high = if h.location_y(p)? < 2990 { 12 } else { 8 };
    let hit = h.random(1, high)?;
    h.impact(p, hit)?;
    h.message(p, THIRST)
}

/// `evaporate(player)`: every full vessel held, emptied, with its message.
pub fn evaporate<H: Host + ?Sized>(h: &mut H, p: &H::P) -> Result<()> {
    for (full, empty) in VESSELS {
        if h.inventory_contains(p, full, 1)? && h.inventory_remove(p, full)? {
            h.inventory_add(p, empty)?;
            let name = h.item_name(full)?.to_lowercase();
            let name = name.replace("of water", "");
            let text = format!(
                "The water in your {} evaporates in the desert heat.",
                name.trim()
            );
            h.message(p, &text)?;
        }
    }
    Ok(())
}

/// `drink(player)`: the first waterskin with water, a mouthful less; else
/// the advice (an empty skin held or not). True when it drank.
pub fn drink<H: Host + ?Sized>(h: &mut H, p: &H::P) -> Result<bool> {
    for skin in WATER_SKINS {
        if h.inventory_contains_item(p, skin)? && h.inventory_remove(p, skin)? {
            h.inventory_add(p, skin + 2)?;
            h.animate(p, ANIMATION)?;
            h.message(p, DRINK)?;
            h.play_audio(p, DRINK_SOUND)?;
            return Ok(true);
        }
    }
    if h.inventory_contains(p, EMPTY_SKIN, 1)? {
        h.message(p, FILL)?;
    } else {
        h.message(p, GET_SKIN)?;
    }
    Ok(false)
}
