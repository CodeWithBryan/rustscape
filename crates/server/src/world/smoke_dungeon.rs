//! The Smoke Dungeon (`content.global.skill.slayer.dungeon.SmokeDungeon`):
//! its MapZone ("zmoke dungeon", entered and left), the static smoke pulse
//! (`SmokeDungeon$1`, a `Pulse(3)` on the world pulser) and the well and
//! rope handler `newInstance` defines (`SmokeDungeon$2`).
//!
//! Differential corpus: `fixtures/smoke-dungeon` (oracle/smoke-dungeon),
//! replayed by `tests/smoke_dungeon.rs` over these functions with the
//! oracle's declared state. Every outside call is a [`Host`] method; the
//! static `PLAYERS` list and the pulse's running flag are the host's.

/// The scanned class, the zone's name and the two anonymous classes.
pub const CLASS: &str = "content.global.skill.slayer.dungeon.SmokeDungeon";
pub const PULSE_CLASS: &str = "content.global.skill.slayer.dungeon.SmokeDungeon$1";
pub const HANDLER_CLASS: &str = "content.global.skill.slayer.dungeon.SmokeDungeon$2";
pub const NAME: &str = "zmoke dungeon";
/// `configure`'s `ZoneBorders(3196, 9337, 3344, 9407)`.
pub const BORDERS: [i32; 4] = [3196, 9337, 3344, 9407];
/// The handler's `newInstance` lines, in order.
pub const KEYS: [(i32, &str); 2] = [(36002, "option:climb-down"), (6439, "option:climb-up")];
/// The overlay `enter` opens, `DELAY`, the hit and the pulse's delay.
pub const OVERLAY: i32 = 118;
pub const DELAY: i32 = 20;
pub const HIT: i32 = 10;
pub const PULSE_DELAY: i32 = 3;
pub const CHATS: [&str; 2] = ["*choke*", "*cough*"];
pub const CHOKE: &str = "The stagnant, smoky air chokes you.";
/// The attribute of the next effect's tick.
pub const ATTRIBUTE: &str = "smoke-delay";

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
    /// `getProperties().setTeleportLocation(location)`.
    fn teleport(&mut self, p: &Self::P, to: [i32; 3]) -> Result<()>;
    /// `getPacketDispatch().sendMessage(text)`.
    fn message(&mut self, p: &Self::P, text: &str) -> Result<()>;
    /// `getInterfaceManager().isOpened()`, `hasChatbox()`.
    fn is_opened(&mut self, p: &Self::P) -> Result<bool>;
    fn has_chatbox(&mut self, p: &Self::P) -> Result<bool>;
    /// `getLocks().isMovementLocked()`.
    fn movement_locked(&mut self, p: &Self::P) -> Result<bool>;
    /// `getInterfaceManager().openOverlay(new Component(id))`,
    /// `closeOverlay()`.
    fn open_overlay(&mut self, p: &Self::P, id: i32) -> Result<()>;
    fn close_overlay(&mut self, p: &Self::P) -> Result<()>;
    /// `getAttribute("smoke-delay", 0)`, `setAttribute`, `removeAttribute`.
    fn delay(&mut self, p: &Self::P) -> Result<i32>;
    fn set_delay(&mut self, p: &Self::P, tick: i32) -> Result<()>;
    fn remove_delay(&mut self, p: &Self::P) -> Result<()>;
    /// `SlayerEquipmentFlags.hasFaceMask(player)`.
    fn face_mask(&mut self, p: &Self::P) -> Result<bool>;
    /// `RandomFunction.random(bound)`.
    fn random(&mut self, bound: i32) -> Result<i32>;
    /// `player.sendChat(text)`.
    fn chat(&mut self, p: &Self::P, text: &str) -> Result<()>;
    /// `getImpactHandler().manualHit(player, hit, NORMAL)`.
    fn manual_hit(&mut self, p: &Self::P, hit: i32) -> Result<()>;
}

/// Where the handler takes a node of `id`, with its message; `None` for an
/// id it does not name (it still answers true).
pub fn climb(id: i32) -> Option<([i32; 3], &'static str)> {
    match id {
        36002 => Some(([3206, 9379, 0], "You climb down the well.")),
        6439 => Some(([3310, 2963, 0], "You climb up the rope.")),
        _ => None,
    }
}

/// `SmokeDungeon$2.handle(player, node, option)`: always true.
pub fn handle<H: Host + ?Sized>(h: &mut H, p: &H::P, id: i32) -> Result<bool> {
    if let Some((to, message)) = climb(id) {
        h.teleport(p, to)?;
        h.message(p, message)?;
    }
    Ok(true)
}

/// `configure()` after its border registration: `pulse.stop()`.
pub fn configure<H: Host + ?Sized>(h: &mut H) -> Result<()> {
    h.pulse_stop()
}

/// `enter(entity)` of a player: always true.
pub fn enter<H: Host + ?Sized>(h: &mut H, p: &H::P) -> Result<bool> {
    set_delay(h, p)?;
    h.players().push(p.clone());
    if !h.pulse_running()? {
        h.pulse_restart()?;
        h.pulse_start()?;
        h.submit()?;
    }
    h.open_overlay(p, OVERLAY)?;
    Ok(true)
}

/// `leave(entity, logout)` of a player: `super.leave` (true).
pub fn leave<H: Host + ?Sized>(h: &mut H, p: &H::P) -> Result<bool> {
    h.close_overlay(p)?;
    let players = h.players();
    if let Some(at) = players.iter().position(|q| q == p) {
        players.remove(at);
    }
    h.remove_delay(p)?;
    Ok(true)
}

/// The smoke pulse's `pulse()`: true (finished) once `PLAYERS` is empty.
pub fn pulse<H: Host + ?Sized>(h: &mut H) -> Result<bool> {
    let players = h.players().clone();
    for p in &players {
        if h.is_opened(p)? || h.has_chatbox(p)? || h.movement_locked(p)? {
            continue;
        }
        if h.delay(p)? < h.ticks()? && !h.face_mask(p)? {
            effect(h, p)?;
        }
    }
    Ok(h.players().is_empty())
}

fn effect<H: Host + ?Sized>(h: &mut H, p: &H::P) -> Result<()> {
    set_delay(h, p)?;
    if h.random(2)? == 1 {
        let chat = h.random(CHATS.len() as i32)?;
        h.chat(p, CHATS[chat as usize])?;
        h.message(p, CHOKE)?;
    }
    h.manual_hit(p, HIT)
}

fn set_delay<H: Host + ?Sized>(h: &mut H, p: &H::P) -> Result<()> {
    let tick = h.ticks()? + DELAY;
    h.set_delay(p, tick)
}
