//! `DiceGameInterfaceListener`
//! (content/region/asgarnia/burthorpe/quest/deathplateau/DiceGameInterfaceListener.kt):
//! Harold's dice game, interface 99 (`Components.DEATH_DICE_99`). Opening it
//! shows the stake as a coin stack, rolls all four dice at once (`preRoll`:
//! Kotlin's `(1..5).random()`, again on a tie up to five more times) and
//! starts Harold's roll pulse; button 10 starts the player's, button 12
//! closes the interface and invokes the callback HaroldDialogueFile stored
//! (super::harold_dialogue::resume); closing shows children 9 and 11 again.
//!
//! Checked against fixtures/death-plateau-interaction-listener
//! (oracle/death-plateau-interaction-listener: the iface and pulse actions).
use super::harold_dialogue::{self as harold, DICE, WAGER, WIN_STATE};
use crate::world::{
    content::{self, Attr},
    dialogue::{self as d, NodeHandle, Result},
};

/// The class the listener's lookup knows (content::listener::interface_listener).
pub const CLASS: &str =
    "content.region.asgarnia.burthorpe.quest.deathplateau.DiceGameInterfaceListener";

/// `GOLDSTACKS`.
pub const GOLDSTACKS: [i32; 10] = [995, 996, 997, 998, 999, 1000, 1001, 1002, 1003, 1004];
/// `DICEANIM` (index 0 is never a roll).
pub const DICEANIM: [i32; 7] = [42069, 1150, 1151, 1152, 1153, 1154, 1155];
pub const HAROLD_DICE_1: &str = "deathplateau:harold1";
pub const HAROLD_DICE_2: &str = "deathplateau:harold2";
pub const PLAYER_DICE_1: &str = "deathplateau:player1";
pub const PLAYER_DICE_2: &str = "deathplateau:player2";

/// What the dice game needs beyond the shared services.
pub trait Host: content::Services {
    /// ContentAPI `submitWorldPulse(InterfaceUpdatePulse(...))`: [`pulse`]
    /// runs it each tick from the next until it answers true.
    fn dice_submit_pulse(&mut self, player: &NodeHandle, pulse: RollPulse) -> Result<()>;
    /// ContentAPI `getAttribute(player, "deathplateau:dicegameclose", null)`:
    /// the callback stored, if any.
    fn dice_close_callback(&mut self, player: &NodeHandle) -> Result<Option<harold::Resume<Self>>>
    where
        Self: Sized;
}

/// `InterfaceUpdatePulse`: one player's two dice shown over seven ticks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RollPulse {
    pub npc_turn: bool,
    pub component1: i32,
    pub component2: i32,
    pub roll1: i32,
    pub roll2: i32,
    pub counter: i32,
}

fn text<H: content::Host>(host: &mut H, p: &NodeHandle, s: &str, child: i32) -> Result<()> {
    // setInterfaceText: player.packetDispatch.sendString(text, 99, child).
    let dispatch = d::Host::dispatch(host, p)?;
    d::Host::send_string(host, dispatch, Some(d::text(s)), DICE, child)?;
    Ok(())
}
fn hidden<H: content::Host>(host: &mut H, p: &NodeHandle, child: i32, hide: bool) -> Result<()> {
    let dispatch = d::Host::dispatch(host, p)?;
    d::Host::send_interface_config(host, dispatch, DICE, child, hide)?;
    Ok(())
}
fn animation<H: content::Host>(host: &mut H, p: &NodeHandle, anim: i32, child: i32) -> Result<()> {
    let dispatch = d::Host::dispatch(host, p)?;
    d::Host::send_animation_interface(host, dispatch, anim, DICE, child)?;
    Ok(())
}
fn set<H: content::Host>(host: &mut H, p: &NodeHandle, key: &str, value: Attr) -> Result<()> {
    content::Services::put_attribute(host, p, key, value)
}
/// `(1..5).random()`: Random.Default.nextInt(1, 6).
fn die<H: content::Host>(host: &mut H) -> Result<i32> {
    content::rellekka::chieftan_brundt::Host::ft_kotlin_random(host, 1, 6)
}

/// `onOpen(99)`.
pub fn on_open<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<bool> {
    // player.getAttribute<Int>("deathplateau:wager", 50).
    let wager = match content::Services::attribute(host, p, WAGER)? {
        None => 50,
        Some(Attr::Int(v)) => v,
        Some(_) => return Err(d::Error::Cast),
    };
    for key in [HAROLD_DICE_1, HAROLD_DICE_2, PLAYER_DICE_1, PLAYER_DICE_2] {
        set(host, p, key, Attr::Int(0))?;
    }
    set(host, p, WIN_STATE, Attr::Bool(false))?;
    let gold = GOLDSTACKS[match wager {
        1..=5 => (wager - 1) as usize,
        25..=99 => 5,
        100..=249 => 6,
        250..=999 => 7,
        1000..=9999 => 8,
        _ => 9,
    }];
    for child in [7, 8] {
        let dispatch = d::Host::dispatch(host, p)?;
        d::Host::send_item_on_interface(host, dispatch, gold, wager, DICE, child)?;
    }
    hidden(host, p, 9, true)?;
    text(host, p, "Harold rolls...", 13)?;
    pre_roll(host, p, 5)?;
    let name = d::Host::username(host, p)?.ok_or(d::Error::Null)?;
    let dispatch = d::Host::dispatch(host, p)?;
    d::Host::send_string(host, dispatch, Some(name), DICE, 6)?;
    for child in 1..=4 {
        animation(host, p, 1149, child)?;
    }
    submit_roll_pulse(host, p, true)?;
    Ok(true)
}

/// `on(99)`: every button.
pub fn on_button<H: content::Host>(host: &mut H, p: &NodeHandle, button: i32) -> Result<bool> {
    match button {
        10 => submit_roll_pulse(host, p, false)?,
        12 => {
            content::Services::api_close_interface(host, p)?;
            if let Some(callback) = host.dice_close_callback(p)? {
                harold::resume(host, callback)?;
            }
        }
        _ => {}
    }
    Ok(true)
}

/// `onClose(99)`.
pub fn on_close<H: content::Host>(host: &mut H, p: &NodeHandle) -> Result<bool> {
    hidden(host, p, 9, true)?;
    hidden(host, p, 11, true)?;
    Ok(true)
}

/// `preRoll(player, triesRemaining)`.
fn pre_roll<H: content::Host>(host: &mut H, p: &NodeHandle, tries: i32) -> Result<()> {
    let (h1, h2, p1, p2) = (die(host)?, die(host)?, die(host)?, die(host)?);
    if h1 + h2 == p1 + p2 && tries > 0 {
        return pre_roll(host, p, tries - 1);
    }
    set(host, p, HAROLD_DICE_1, Attr::Int(h1))?;
    set(host, p, HAROLD_DICE_2, Attr::Int(h2))?;
    set(host, p, PLAYER_DICE_1, Attr::Int(p1))?;
    set(host, p, PLAYER_DICE_2, Attr::Int(p2))?;
    set(host, p, WIN_STATE, Attr::Bool(h1 + h2 < p1 + p2))
}

/// `getAttribute<Int?>(player, key, null) ?: return`.
fn roll<H: content::Host>(host: &mut H, p: &NodeHandle, key: &str) -> Result<Option<i32>> {
    match content::Services::api_get_attribute(host, p, key, None)? {
        None => Ok(None),
        Some(Attr::Int(v)) => Ok(Some(v)),
        Some(_) => Err(d::Error::Cast),
    }
}

/// `submitRollPulse(player, isNPCTurn)`.
fn submit_roll_pulse<H: content::Host>(host: &mut H, p: &NodeHandle, npc_turn: bool) -> Result<()> {
    let (k1, k2) = if npc_turn {
        (HAROLD_DICE_1, HAROLD_DICE_2)
    } else {
        (PLAYER_DICE_1, PLAYER_DICE_2)
    };
    let Some(roll1) = roll(host, p, k1)? else {
        return Ok(());
    };
    let Some(roll2) = roll(host, p, k2)? else {
        return Ok(());
    };
    let (component1, component2) = if npc_turn { (2, 1) } else { (3, 4) };
    let pulse = RollPulse {
        npc_turn,
        component1,
        component2,
        roll1,
        roll2,
        counter: 0,
    };
    host.dice_submit_pulse(p, pulse)
}

fn anim_of(roll: i32) -> Result<i32> {
    usize::try_from(roll)
        .ok()
        .and_then(|i| DICEANIM.get(i).copied())
        .ok_or(d::Error::Index)
}

/// `InterfaceUpdatePulse.pulse()`: true when it is done.
pub fn pulse<H: content::Host>(host: &mut H, p: &NodeHandle, this: &mut RollPulse) -> Result<bool> {
    let counter = this.counter;
    this.counter = counter.wrapping_add(1);
    match counter {
        1 => {
            hidden(host, p, 9, true)?;
            let m = if this.npc_turn {
                "Harold rolls..."
            } else {
                "Your roll..."
            };
            text(host, p, m, 13)?;
            animation(host, p, anim_of(this.roll1)?, this.component1)?;
        }
        4 => animation(host, p, anim_of(this.roll2)?, this.component2)?,
        7 => {
            if this.npc_turn {
                hidden(host, p, 9, false)?;
            } else {
                // player.getAttribute<Boolean>("deathplateau:winstate"): null unboxes to an NPE.
                let win = match content::Services::attribute(host, p, WIN_STATE)? {
                    Some(Attr::Bool(b)) => b,
                    None => return Err(d::Error::Null),
                    Some(_) => return Err(d::Error::Cast),
                };
                text(host, p, if win { "You win!" } else { "You lose!" }, 13)?;
                hidden(host, p, 11, false)?;
                hidden(host, p, 9, true)?;
            }
            return Ok(true);
        }
        _ => {}
    }
    Ok(false)
}
