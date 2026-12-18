//! The Ancient Cavern (content/global/skill/slayer/dungeon/AncientCavern.java
//! with WhirlpoolWarningDialogue.kt): the whirlpool's "dive in" handler on
//! scenery 25274 with its destination and its Pulse(1), the zone's
//! `interact` (the log ride 25216 with its Pulse(1) and the skeleton piles
//! 25362), the skeletons' Pulse(200) and the warning DialogueFile.
//!
//! Replayed by `fixtures/ancient-cavern` (oracle/ancient-cavern). Every
//! outside call goes through [`Host`]. Not here: the zone's borders and
//! restrictions (recorded in `world::zone_claims`), the zone monitor that
//! asks `interact`.

pub const CLASS: &str = "content.global.skill.slayer.dungeon.AncientCavern";
pub const WARNING_CLASS: &str = "content.global.skill.slayer.dungeon.WhirlpoolWarningDialogue";
/// The anonymous OptionHandler and the three anonymous pulses.
pub const HANDLER_CLASS: &str = "content.global.skill.slayer.dungeon.AncientCavern$1";
pub const DIVE_PULSE_CLASS: &str = "content.global.skill.slayer.dungeon.AncientCavern$1$1";
pub const LOG_PULSE_CLASS: &str = "content.global.skill.slayer.dungeon.AncientCavern$2";
pub const SKELETON_PULSE_CLASS: &str = "content.global.skill.slayer.dungeon.AncientCavern$3";

/// The zone: `MapZone("ancient cavern", true, CANNON, FOLLOWERS)` with
/// `register(new ZoneBorders(1723, 5278, 1831, 5394))`.
pub const ZONE_NAME: &str = "ancient cavern";
pub const ZONE_RESTRICTIONS: [&str; 2] = ["CANNON", "FOLLOWERS"];
pub const ZONE_BORDERS: [i32; 4] = [1723, 5278, 1831, 5394];

/// The whirlpool and its handler key.
pub const WHIRLPOOL: i32 = 25274;
pub const DIVE_KEY: &str = "option:dive in";
/// The zone's `interact` targets.
pub const LOG: i32 = 25216;
pub const SKELETON_PILE: i32 = 25362;
/// `SKELETONS`.
pub const SKELETONS: [i32; 2] = [6103, 6106];
/// `LOOTS`: bones and mangled bones.
pub const LOOTS: [i32; 2] = [526, 11337];
/// `ANCIENT_PAGES`: 11341 to 11366.
pub const ANCIENT_PAGES: [i32; 26] = {
    let mut pages = [0; 26];
    let mut i = 0;
    while i < 26 {
        pages[i] = 11341 + i as i32;
        i += 1;
    }
    pages
};
/// `BarbarianTraining.attributePyreShip` and `attributeWhirlpool`.
pub const ATTR_PYRE_SHIP: &str = "/save:barbtraining:pyreship";
pub const ATTR_WHIRLPOOL: &str = "/save:barbtraining:whirlpool";
/// The log ride's overlay close guard.
pub const ATTR_CAN_CLOSE: &str = "canClose";
/// The swirl overlay both rides open.
pub const OVERLAY: i32 = 115;
/// The dive's force-walk animation.
pub const DIVE_ANIMATION: i32 = 6723;
/// Where the dive ends: the cavern (with the pyre ship started) or the river bank.
pub const CAVERN: Loc = [1763, 5365, 1];
pub const RIVER_BANK: Loc = [2531, 3446, 0];
/// Where the log ride ends.
pub const LOG_END: Loc = [2532, 3412, 0];
/// The tabs the log ride removes.
pub const LOG_TABS: [i32; 9] = [0, 1, 2, 3, 4, 5, 6, 11, 12];

pub const CAVERN_LINES: [&str; 3] = [
    "You dive into the swirling maelstorm of the whirlpool.",
    "You are swirled beneath the water, the darkness and pressure are overwhelming.",
    "Mystical forces guide you into a cavern below the whirlpool.",
];
pub const RIVER_LINES: [&str; 3] = [
    "You are swept, out of control, through horrific underwater currents.",
    "You are swirled beneath the water, dashed against sharp rocks.",
    "You find yourself on the banks of the river, far below the lake.",
];
pub const FOLLOWER: &str = "You can't take a follower into the whirlpool.";
pub const RUMMAGE: &str =
    "You rummage in the sharp, slimy pile of bones in search of something useful...";
pub const STOWED: &str = "...you find something and stow it in your pack.";
pub const DROPPED: &str = "...you find something, but it drops to the floor.";
pub const OBJECT: &str = "...the bones object.";
pub const NOTHING: &str = "...but there's nothing remotely valuable.";
pub const WARNING_LINES: [&str; 3] = [
    "You realise that you are about to attempt entry an unknown and",
    "potentially hideously dangerous place, with no known exits. Doughty",
    "barbarian warriors have entered, never to return.",
];
pub const WARNING_TITLE: &str = "Are you really sure you wish to enter?";
pub const WARNING_OPTIONS: [&str; 2] = [
    "Yes, I wish to enter the unknown.",
    "No, I fear the unknown perils.",
];
pub const VALOUR: &str = "You decide that discretion is the better part of valour.";

pub type Loc = [i32; 3];

/// The agility binding's errors (the live host is the agility runner's).
pub use crate::world::agility::{Error, Result};

/// The class's pulses, with their fields.
#[derive(Clone, Debug, PartialEq)]
pub enum Pulse<O, N> {
    /// The dive's `Pulse(1, player)`: `count` (pre-incremented), the
    /// handler's `hasStartedPyre` and `currentHp`.
    Dive {
        count: i32,
        started_pyre: bool,
        current_hp: i32,
    },
    /// `handleLog`'s `Pulse(1)`: `count` (post-incremented).
    Log { count: i32 },
    /// `removeSkeleton`'s `Pulse(200)`: the scenery and its skeleton.
    Skeleton { object: O, spawn: Option<N> },
}

impl<O, N> Pulse<O, N> {
    /// The pulse's delay.
    pub fn delay(&self) -> i32 {
        match self {
            Self::Skeleton { .. } => 200,
            _ => 1,
        }
    }
    pub fn class(&self) -> &'static str {
        match self {
            Self::Dive { .. } => DIVE_PULSE_CLASS,
            Self::Log { .. } => LOG_PULSE_CLASS,
            Self::Skeleton { .. } => SKELETON_PULSE_CLASS,
        }
    }
    /// Whether the player is one of the pulse's nodes (`Pulse(1, player)`).
    pub fn has_player(&self) -> bool {
        matches!(self, Self::Dive { .. })
    }
}

pub trait Host {
    type P: Clone;
    /// A scenery node.
    type O: Clone;
    /// An NPC.
    type N: Clone;
    /// `getAttribute(player, key, default)` of an Int.
    fn attribute_int(&mut self, p: &Self::P, key: &str, default: i32) -> Result<i32>;
    /// `getAttribute(player, key, default)` of a Boolean.
    fn attribute_bool(&mut self, p: &Self::P, key: &str, default: bool) -> Result<bool>;
    /// `setAttribute(player, key, value)` / `player.setAttribute(key, value)`.
    fn set_attribute_bool(&mut self, p: &Self::P, key: &str, value: bool) -> Result<()>;
    /// `player.removeAttribute(key)`.
    fn remove_attribute(&mut self, p: &Self::P, key: &str) -> Result<()>;
    /// `player.getSkills().getLifepoints()`.
    fn lifepoints(&mut self, p: &Self::P) -> Result<i32>;
    /// `player.getFamiliarManager().hasFamiliar()`.
    fn has_familiar(&mut self, p: &Self::P) -> Result<bool>;
    /// `sendMessage(player, text)` / `getPacketDispatch().sendMessage(text)`.
    fn send_message(&mut self, p: &Self::P, text: &str) -> Result<()>;
    /// `getPacketDispatch().sendMessages(lines...)`.
    fn send_messages(&mut self, p: &Self::P, lines: &[&str]) -> Result<()>;
    /// `openDialogue(player, new WhirlpoolWarningDialogue(() -> handle(player,
    /// node, option)))`: the file keeps the whirlpool for its confirm.
    fn open_warning(&mut self, p: &Self::P, whirlpool: &Self::O) -> Result<()>;
    /// `lock(player, ticks)` / `player.lock(ticks)`.
    fn lock(&mut self, p: &Self::P, ticks: i32) -> Result<()>;
    /// `unlock(player)` / `player.unlock()`.
    fn unlock(&mut self, p: &Self::P) -> Result<()>;
    /// `player.getLocation()`.
    fn location(&mut self, p: &Self::P) -> Result<Loc>;
    /// `AgilityHandler.forceWalk(player, -1, start, end, Animation.create(anim),
    /// speed, experience, null)`.
    fn force_walk(
        &mut self,
        p: &Self::P,
        start: Loc,
        end: Loc,
        animation: i32,
        speed: i32,
        experience: f64,
    ) -> Result<()>;
    /// `GameWorld.getPulser().submit(pulse)`.
    fn submit(&mut self, p: &Self::P, pulse: Pulse<Self::O, Self::N>) -> Result<()>;
    /// `getInterfaceManager().openOverlay(new Component(115))`; `guarded`:
    /// the log ride's CloseEvent (it answers `getAttribute("canClose", false)`).
    fn open_overlay(&mut self, p: &Self::P, id: i32, guarded: bool) -> Result<()>;
    /// `getInterfaceManager().close()`.
    fn close_interface(&mut self, p: &Self::P) -> Result<()>;
    /// `getInterfaceManager().closeOverlay()`.
    fn close_overlay(&mut self, p: &Self::P) -> Result<()>;
    /// `getAnimator().reset()`.
    fn reset_animator(&mut self, p: &Self::P) -> Result<()>;
    /// `getProperties().setTeleportLocation(location)`.
    fn teleport(&mut self, p: &Self::P, at: Loc) -> Result<()>;
    /// `getImpactHandler().manualHit(player, amount, NORMAL)`.
    fn manual_hit(&mut self, p: &Self::P, amount: i32) -> Result<()>;
    /// `getImpactHandler().setDisabledTicks(ticks)`.
    fn disable_impacts(&mut self, p: &Self::P, ticks: i32) -> Result<()>;
    /// `PacketRepository.send(MinimapState, new MinimapStateContext(player, state))`.
    fn minimap_state(&mut self, p: &Self::P, state: i32) -> Result<()>;
    /// `getInterfaceManager().removeTabs(tabs...)`.
    fn remove_tabs(&mut self, p: &Self::P, tabs: &[i32]) -> Result<()>;
    /// `getInterfaceManager().restoreTabs()`.
    fn restore_tabs(&mut self, p: &Self::P) -> Result<()>;
    /// `getInventory().freeSlots()`.
    fn free_slots(&mut self, p: &Self::P) -> Result<i32>;
    /// `RandomFunction.random(bound)`: `RANDOM.nextInt`, 0 for a bound <= 0.
    fn random(&mut self, bound: i32) -> Result<i32>;
    /// `addItemOrDrop(player, id, amount)`.
    fn add_item_or_drop(&mut self, p: &Self::P, id: i32, amount: i32) -> Result<()>;
    /// The scenery's location.
    fn object_location(&mut self, object: &Self::O) -> Result<Loc>;
    /// `NPC.create(id, location)`.
    fn npc_create(&mut self, id: i32, at: Loc) -> Result<Self::N>;
    /// `spawn.init()`.
    fn npc_init(&mut self, npc: &Self::N) -> Result<()>;
    /// `spawn.setRespawn(value)`.
    fn npc_set_respawn(&mut self, npc: &Self::N, value: bool) -> Result<()>;
    /// `spawn.getProperties().getCombatPulse().attack(player)`.
    fn npc_attack(&mut self, npc: &Self::N, p: &Self::P) -> Result<()>;
    /// `spawn.isActive()`.
    fn npc_active(&mut self, npc: &Self::N) -> Result<bool>;
    /// `spawn.clear()`.
    fn npc_clear(&mut self, npc: &Self::N) -> Result<()>;
    /// `SceneryBuilder.remove(object)`.
    fn scenery_remove(&mut self, object: &Self::O) -> Result<()>;
    /// `SceneryBuilder.add(object)`.
    fn scenery_add(&mut self, object: &Self::O) -> Result<()>;
    /// `sendDialogueLines(player, lines...)`.
    fn dialogue_lines(&mut self, p: &Self::P, lines: &[&str]) -> Result<()>;
    /// `sendDialogueOptions(player, title, options...)`.
    fn dialogue_options(&mut self, p: &Self::P, title: &str, options: &[&str]) -> Result<()>;
    /// The DialogueFile's `end()`.
    fn end(&mut self, p: &Self::P) -> Result<()>;
}

/// `RandomFunction.random(a, b)`: `min(a, b) + (n == 0 ? 0 : random(n))`,
/// `n = |b - a|`.
pub fn random_range<H: Host + ?Sized>(h: &mut H, a: i32, b: i32) -> Result<i32> {
    let n = b.wrapping_sub(a).wrapping_abs();
    let draw = if n == 0 { 0 } else { h.random(n)? };
    Ok(a.min(b).wrapping_add(draw))
}

/// The whirlpool handler's `getDestination(node, n)`: MovementPulse calls
/// it with (mover, destination), so `node` is the player: the split is at
/// the player's x, not the whirlpool's.
pub fn destination(mover_x: i32) -> Loc {
    if mover_x <= 2511 {
        [2511, 3516, 0]
    } else {
        [2512, 3516, 0]
    }
}

/// The whirlpool handler's `handle(player, node, option)`.
pub fn dive<H: Host + ?Sized>(h: &mut H, p: &H::P, whirlpool: &H::O) -> Result<bool> {
    let started_pyre = h.attribute_int(p, ATTR_PYRE_SHIP, 0)? >= 1;
    let warned = h.attribute_bool(p, ATTR_WHIRLPOOL, false)?;
    let current_hp = h.lifepoints(p)?;
    if h.has_familiar(p)? {
        h.send_message(p, FOLLOWER)?;
        return Ok(true);
    }
    if started_pyre && !warned {
        h.open_warning(p, whirlpool)?;
        return Ok(true);
    }
    h.lock(p, 30)?;
    let start = h.location(p)?;
    let end = h.location(p)?;
    let end = [end[0], end[1].wrapping_sub(6), end[2]];
    h.force_walk(p, start, end, DIVE_ANIMATION, 10, 0.0)?;
    h.submit(
        p,
        Pulse::Dive {
            count: 0,
            started_pyre,
            current_hp,
        },
    )?;
    Ok(true)
}

/// The zone's `interact(e, target, option)` for a player: `Some(true)` when
/// it takes the target, `None` for `super.interact` (MapZone's false).
pub fn interact<H: Host + ?Sized>(
    h: &mut H,
    p: &H::P,
    id: i32,
    target: &H::O,
) -> Result<Option<bool>> {
    match id {
        LOG => {
            handle_log(h, p)?;
            Ok(Some(true))
        }
        SKELETON_PILE => {
            rummage(h, p, target)?;
            Ok(Some(true))
        }
        _ => Ok(None),
    }
}

/// `handleLog(player)`.
pub fn handle_log<H: Host + ?Sized>(h: &mut H, p: &H::P) -> Result<()> {
    h.remove_attribute(p, ATTR_CAN_CLOSE)?;
    h.lock(p, 14)?;
    h.disable_impacts(p, 14)?;
    h.submit(p, Pulse::Log { count: 0 })
}

/// `rummageSkeleton(player, object)`.
pub fn rummage<H: Host + ?Sized>(h: &mut H, p: &H::P, object: &H::O) -> Result<()> {
    let full = h.free_slots(p)? < 1;
    // random(0, 2) draws 0 or 1: the third branch is never taken.
    let random = random_range(h, 0, 2)?;
    h.send_messages(p, &[RUMMAGE])?;
    if random == 0 {
        if !full {
            let category = h.random(3)?;
            let loot = if category < 2 {
                LOOTS[category as usize]
            } else {
                let page = h.random(ANCIENT_PAGES.len() as i32)?;
                ANCIENT_PAGES[page as usize]
            };
            h.add_item_or_drop(p, loot, 1)?;
            h.send_message(p, STOWED)?;
        } else {
            h.send_message(p, DROPPED)?;
        }
    } else if random == 1 {
        let which = h.random(SKELETONS.len() as i32)?;
        let at = h.object_location(object)?;
        let spawn = h.npc_create(SKELETONS[which as usize], at)?;
        h.npc_init(&spawn)?;
        h.npc_set_respawn(&spawn, false)?;
        remove_skeleton(h, p, object, &spawn)?;
        h.npc_attack(&spawn, p)?;
        h.send_message(p, OBJECT)?;
    } else {
        h.send_message(p, NOTHING)?;
    }
    if h.random(10)? < 3 {
        let amount = h.random(14)?;
        h.manual_hit(p, amount)?;
    }
    Ok(())
}

/// `removeSkeleton(object, spawn)`.
pub fn remove_skeleton<H: Host + ?Sized>(
    h: &mut H,
    p: &H::P,
    object: &H::O,
    spawn: &H::N,
) -> Result<()> {
    h.scenery_remove(object)?;
    h.submit(
        p,
        Pulse::Skeleton {
            object: object.clone(),
            spawn: Some(spawn.clone()),
        },
    )
}

/// `removeSkeleton`'s Pulse(200) `pulse()`: it reads no player.
pub fn skeleton_pulse<H: Host + ?Sized>(
    h: &mut H,
    object: &H::O,
    spawn: Option<&H::N>,
) -> Result<bool> {
    if let Some(spawn) = spawn
        && h.npc_active(spawn)?
    {
        h.npc_clear(spawn)?;
    }
    h.scenery_add(object)?;
    Ok(true)
}

/// A pulse's `pulse()`: true when it is done.
pub fn pulse<H: Host + ?Sized>(h: &mut H, p: &H::P, pulse: &mut Pulse<H::O, H::N>) -> Result<bool> {
    match pulse {
        Pulse::Dive {
            count,
            started_pyre,
            current_hp,
        } => {
            *count = count.wrapping_add(1);
            match *count {
                4 => h.open_overlay(p, OVERLAY, false)?,
                7 => {
                    h.reset_animator(p)?;
                    h.close_interface(p)?;
                    h.close_overlay(p)?;
                    if *started_pyre {
                        h.teleport(p, CAVERN)?;
                        h.send_messages(p, &CAVERN_LINES)?;
                    } else {
                        h.teleport(p, RIVER_BANK)?;
                        h.send_messages(p, &RIVER_LINES)?;
                    }
                }
                8 => {
                    if !*started_pyre {
                        let hit = (*current_hp as f64 * 0.12).ceil() as i32;
                        h.manual_hit(p, hit)?;
                    }
                    h.unlock(p)?;
                    return Ok(true);
                }
                _ => {}
            }
            Ok(false)
        }
        Pulse::Log { count } => {
            let now = *count;
            *count = count.wrapping_add(1);
            match now {
                1 => h.open_overlay(p, OVERLAY, true)?,
                3 => {
                    h.minimap_state(p, 2)?;
                    h.remove_tabs(p, &LOG_TABS)?;
                }
                13 => h.teleport(p, LOG_END)?,
                14 => {
                    h.set_attribute_bool(p, ATTR_CAN_CLOSE, true)?;
                    h.unlock(p)?;
                    h.close_interface(p)?;
                    h.close_overlay(p)?;
                    h.restore_tabs(p)?;
                    h.minimap_state(p, 0)?;
                    return Ok(true);
                }
                _ => {}
            }
            Ok(false)
        }
        Pulse::Skeleton { object, spawn } => skeleton_pulse(h, object, spawn.as_ref()),
    }
}

/// The log ride overlay's CloseEvent: `getAttribute("canClose", false)`.
pub fn overlay_closes<H: Host + ?Sized>(h: &mut H, p: &H::P) -> Result<bool> {
    h.attribute_bool(p, ATTR_CAN_CLOSE, false)
}

/// WhirlpoolWarningDialogue's `handle(componentID, buttonID)`; `stage` is
/// the file's. A confirm runs the handler again (`onConfirm.run()`).
pub fn warning<H: Host + ?Sized>(
    h: &mut H,
    p: &H::P,
    whirlpool: &H::O,
    stage: &mut i32,
    button: i32,
) -> Result<()> {
    match *stage {
        0 => {
            h.dialogue_lines(p, &WARNING_LINES)?;
            *stage += 1;
        }
        1 => {
            h.dialogue_options(p, WARNING_TITLE, &WARNING_OPTIONS)?;
            *stage += 1;
        }
        2 => match button {
            1 => {
                h.set_attribute_bool(p, ATTR_WHIRLPOOL, true)?;
                h.end(p)?;
                dive(h, p, whirlpool)?;
            }
            2 => {
                h.send_message(p, VALOUR)?;
                h.end(p)?;
            }
            _ => {}
        },
        _ => {}
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages_run_from_11341_to_11366() {
        assert_eq!(ANCIENT_PAGES[0], 11341);
        assert_eq!(ANCIENT_PAGES[25], 11366);
    }

    #[test]
    fn destination_splits_at_2511() {
        assert_eq!(destination(2511), [2511, 3516, 0]);
        assert_eq!(destination(2512), [2512, 3516, 0]);
    }
}
