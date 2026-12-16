//! Keldagrim's leftovers: `KeldagrimListeners` (the doorways 23286 and
//! 23287), `GETrapdoorDialogue` (KeldagrimPlugin.kt: the Grand Exchange
//! trapdoor 28094's dialogue) and `KeldagrimCartMethods` with its two pulses
//! (`TravelToKeldagrimPulse`, `TravelFromKeldagrimPulse`: the cart rides).
//! Checked against the unchanged sources by the region access corpus (its
//! `listen`, `listener`, `dialogue` and `pulse` cases, docs/region-access.md).
use super::{
    DitchHost, GE_TRAPDOOR_DIALOGUE, Host, Result, ShantayHost,
    dialogues::{OPTIONS_TITLE, TalkHost},
};

pub const LISTENERS_CLASS: &str = "content.region.misc.keldagrim.handlers.KeldagrimListeners";
pub const TRAPDOOR_DIALOGUE_CLASS: &str =
    "content.region.misc.keldagrim.handlers.GETrapdoorDialogue";
pub const TO_PULSE_CLASS: &str = "content.region.misc.keldagrim.handlers.TravelToKeldagrimPulse";
pub const FROM_PULSE_CLASS: &str =
    "content.region.misc.keldagrim.handlers.TravelFromKeldagrimPulse";
/// The two `on(Scenery.DOORWAY_x, IntType.SCENERY, "enter")` registrations,
/// in source order, with where each teleports.
pub const DOORWAYS: [(i32, [i32; 3]); 2] = [(23286, [2941, 10179, 0]), (23287, [2435, 5535, 0])];
pub const ENTER: &str = "enter";
/// The two lambdas' classes, in source order.
pub const LAMBDAS: [&str; 2] = [
    "content.region.misc.keldagrim.handlers.KeldagrimListeners$defineListeners$1",
    "content.region.misc.keldagrim.handlers.KeldagrimListeners$defineListeners$2",
];
/// `getAttribute("keldagrim-visited", false)`.
pub const VISITED: &str = "keldagrim-visited";
/// `Quests.THE_GIANT_DWARF`.
pub const GIANT_DWARF: &str = "THE_GIANT_DWARF";
/// `NPC(1544)`: the cart left at the station.
pub const CART: i32 = 1544;
/// `Components.FADE_FROM_BLACK_170`, `FADE_TO_BLACK_120`, and the 115 fade.
pub const FADE_FROM_BLACK: i32 = 170;
pub const FADE_TO_BLACK: i32 = 120;
pub const FADE_IN: i32 = 115;
/// `Pulse()`'s delay.
pub const PULSE_DELAY: i32 = 1;

/// What the cart methods and their pulses ask beyond the dialogue host.
pub trait CartHost: Host + DitchHost + ShantayHost + TalkHost {
    /// ContentAPI `hasRequirement(player, quest)` (message true).
    fn has_requirement(&mut self, quest: &str) -> Result<bool>;
    /// `interfaceManager.close(Component(id))`.
    fn close_component(&mut self, id: i32) -> Result<()>;
    /// `appearance.rideCart(ride)`.
    fn ride_cart(&mut self, ride: bool) -> Result<()>;
    /// `walkingQueue.reset()`.
    fn walk_reset(&mut self) -> Result<()>;
    /// `walkingQueue.addPath(x, y)`.
    fn walk_add_path(&mut self, x: i32, y: i32) -> Result<()>;
    /// `NPC(id)`: a new NPC at no location.
    fn new_npc(&mut self, id: i32) -> Result<Self::Npc>;
    /// `npc.location = at`.
    fn npc_set_location(&mut self, npc: &Self::Npc, at: [i32; 3]) -> Result<()>;
    /// `npc.direction = Direction.<name>`.
    fn npc_set_direction(&mut self, npc: &Self::Npc, direction: &str) -> Result<()>;
    /// `GameWorld.Pulser.submit(pulse)` of a cart pulse.
    fn submit_cart_pulse(&mut self, ride: Ride<Self::Npc>) -> Result<()>;
}

/// A cart pulse: its `counter` and its state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ride<N> {
    /// `TravelToKeldagrimPulse`: the cart NPC made at construction.
    To { counter: i32, cart: N },
    /// `TravelFromKeldagrimPulse`.
    From { counter: i32, dest: [i32; 3] },
}

/// The `index`th registration's handler (`defineListeners$1`, `$2`): its
/// teleport, whatever node it is invoked with; true.
pub fn enter<H: DitchHost + ?Sized>(h: &mut H, index: usize) -> Result<bool> {
    let (_, to) = DOORWAYS.get(index).ok_or(super::Error::Index)?;
    h.teleport(*to)?;
    Ok(true)
}

/// `KeldagrimCartMethods.goToKeldagrim`.
pub fn go_to_keldagrim<H: CartHost + ?Sized>(h: &mut H) -> Result<()> {
    if !h.has_requirement(GIANT_DWARF)? {
        return Ok(());
    }
    let cart = h.new_npc(CART)?;
    h.submit_cart_pulse(Ride::To { counter: 0, cart })
}

/// `KeldagrimCartMethods.leaveKeldagrimTo`.
pub fn leave_keldagrim_to<H: CartHost + ?Sized>(h: &mut H, dest: [i32; 3]) -> Result<()> {
    if !h.has_requirement(GIANT_DWARF)? {
        return Ok(());
    }
    h.submit_cart_pulse(Ride::From { counter: 0, dest })
}

/// One run of a cart pulse's `pulse()`: true when it is done.
pub fn ride_pulse<H: CartHost + ?Sized>(h: &mut H, ride: &mut Ride<H::Npc>) -> Result<bool> {
    match ride {
        Ride::To { counter, cart } => {
            let at = *counter;
            *counter += 1;
            match at {
                0 => {
                    h.lock_forever()?;
                    h.open_interface(FADE_IN)?;
                }
                // `teleportLocation = Location.create(..).also { rideCart(true) }`:
                // the ride first.
                3 => {
                    h.ride_cart(true)?;
                    h.teleport([2942, 10175, 0])?;
                }
                5 => {
                    h.walk_reset()?;
                    h.walk_add_path(2915, 10175)?;
                }
                7 => {
                    h.close_component(FADE_IN)?;
                    h.open_interface(FADE_FROM_BLACK)?;
                }
                19 => {
                    h.close_component(FADE_FROM_BLACK)?;
                    h.unlock()?;
                    h.ride_cart(false)?;
                    let here = h.player_location()?;
                    h.npc_set_location(cart, here)?;
                    h.npc_set_direction(cart, "WEST")?;
                    h.npc_init_base(cart)?;
                    let here = h.player_location()?;
                    h.teleport([here[0], here[1] + 1, here[2]])?;
                }
                33 => {
                    h.npc_clear_base(cart)?;
                    return Ok(true);
                }
                _ => {}
            }
            Ok(false)
        }
        Ride::From { counter, dest } => {
            let at = *counter;
            *counter += 1;
            match at {
                0 => {
                    h.lock_forever()?;
                    h.open_interface(FADE_FROM_BLACK)?;
                }
                4 => {
                    h.teleport([2911, 10171, 0])?;
                    h.ride_cart(true)?;
                }
                5 => {
                    h.walk_reset()?;
                    h.walk_add_path(2936, 10171)?;
                }
                6 => {
                    h.close_component(FADE_FROM_BLACK)?;
                    h.open_interface(FADE_FROM_BLACK)?;
                }
                14 => h.open_interface(FADE_TO_BLACK)?,
                21 => {
                    h.walk_reset()?;
                    h.teleport(*dest)?;
                    h.ride_cart(false)?;
                }
                23 => {
                    h.close_component(FADE_TO_BLACK)?;
                    h.open_interface(FADE_FROM_BLACK)?;
                }
                25 => {
                    h.unlock()?;
                    h.close_component(FADE_FROM_BLACK)?;
                    return Ok(true);
                }
                _ => {}
            }
            Ok(false)
        }
    }
}

/// `GETrapdoorDialogue.getIds()`.
pub fn trapdoor_ids() -> &'static [i32] {
    &[GE_TRAPDOOR_DIALOGUE]
}

/// `GETrapdoorDialogue.open`: the options when Keldagrim was visited
/// (stage 10), else the plain line (stage 0). Answers the stage.
pub fn trapdoor_open<H: CartHost + ?Sized>(h: &mut H) -> Result<i32> {
    if h.attribute_bool(VISITED)? {
        h.send_options(OPTIONS_TITLE, &["Travel to Keldagrim", "Nevermind."])?;
        Ok(10)
    } else {
        h.send_plain_dialogue(&["Perhaps I should visit Keldagrim first."])?;
        Ok(0)
    }
}

/// `GETrapdoorDialogue.handle`: stage 0 ends; stage 10's first option rides
/// (goToKeldagrim, then end), its second ends; anything else does nothing.
pub fn trapdoor_handle<H: CartHost + ?Sized>(h: &mut H, stage: i32, button: i32) -> Result<()> {
    match (stage, button) {
        (0, _) => h.end(),
        (10, 1) => {
            go_to_keldagrim(h)?;
            h.end()
        }
        (10, 2) => h.end(),
        _ => Ok(()),
    }
}
