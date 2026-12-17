//! `PCObjectHandler` (the planks, barricades, gates and turret towers),
//! `PCLanderZone`, `PCIslandZone`, `PestControlSquire` (the Void Knight
//! squire's "talk-to" and "leave") and `VoidSealPlugin`.
use super::{
    Boat, Class, Error, Hitsplat, Host, Loc, Result, Source, add_zeal_gained, leave_location,
    queue_remove, transform,
};

/// `PCObjectHandler`'s instance fields (`PCnBotsSpawned` and
/// `PCiBotsSpawned` are never read: the GameWorld flags are).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Handler {
    /// `playersJoined`.
    pub players_joined: Vec<String>,
}

/// The scenery ids and options `newInstance` registers.
pub const HANDLERS: [(i32, &str); 38] = [
    (14227, "repair"),
    (14228, "repair"),
    (14229, "repair"),
    (14230, "repair"),
    (14231, "repair"),
    (14232, "repair"),
    (14233, "open"),
    (14234, "close"),
    (14235, "open"),
    (14236, "close"),
    (14237, "open"),
    (14237, "repair"),
    (14238, "close"),
    (14238, "repair"),
    (14239, "open"),
    (14239, "repair"),
    (14240, "close"),
    (14240, "repair"),
    (14241, "open"),
    (14241, "repair"),
    (14242, "close"),
    (14242, "repair"),
    (14243, "open"),
    (14243, "repair"),
    (14244, "close"),
    (14244, "repair"),
    (14245, "open"),
    (14245, "repair"),
    (14246, "close"),
    (14246, "repair"),
    (14247, "open"),
    (14247, "repair"),
    (14248, "close"),
    (14248, "repair"),
    (14296, "climb"),
    (14315, "cross"),
    (25631, "cross"),
    (25632, "cross"),
];

/// `PestControlSquire`'s registrations on NPC 3781.
pub const SQUIRE_OPTIONS: [&str; 2] = ["talk-to", "leave"];

/// `VoidSealPlugin`: "rub" on the items 11666 to 11673.
pub const SEAL_IDS: std::ops::RangeInclusive<i32> = 11666..=11673;

/// `startActivity(p, name, destination)`.
fn start_activity<H: Host>(h: &mut H, p: &H::P, name: &str, destination: Loc) -> Result<()> {
    if h.start_activity(p, name)? {
        h.message(p, "You board the lander.")?;
        h.teleport(p, destination)?;
    }
    Ok(())
}

fn joined<H: Host>(h: &mut H, p: &H::P) -> Result<()> {
    let name = h.username(p)?;
    if !h.world().objects.players_joined.contains(&name) && !h.artificial(p)? {
        h.world().objects.players_joined.push(name);
    }
    Ok(())
}

/// `handle(player, node, option)`.
pub fn handle<H: Host>(h: &mut H, p: &H::P, object: &H::O, option: &str) -> Result<bool> {
    if option == "cross" {
        if h.has_familiar(p)? && !h.admin(p)? {
            h.message(p, "You can't take a follower on the lander.")?;
            return Ok(true);
        }
        match h.object_id(object)? {
            14315 => {
                if !h.bots_spawned(true)? && !h.artificial(p)? {
                    h.set_bots_spawned(true, true)?;
                    for _ in 0..=35 {
                        h.create_bot(true, [2657, 2640, 0])?;
                    }
                }
                joined(h, p)?;
                start_activity(h, p, "pest control novice", [2661, 2639, 0])?;
                return Ok(true);
            }
            25631 => {
                if !h.bots_spawned(false)? && !h.artificial(p)? {
                    h.set_bots_spawned(false, true)?;
                    for _ in 0..=50 {
                        h.create_bot(false, [2644, 2644, 0])?;
                    }
                }
                joined(h, p)?;
                start_activity(h, p, "pest control intermediate", [2640, 2644, 0])?;
                return Ok(true);
            }
            25632 => {
                start_activity(h, p, "pest control veteran", [2634, 2653, 0])?;
                return Ok(true);
            }
            _ => {}
        }
    }
    let Some(s) = h.player_session(p)? else {
        return Ok(true);
    };
    let id = h.object_id(object)?;
    if id == 14296 {
        turret_tower(h, p, s, object)?;
        return Ok(true);
    }
    let listed = h
        .world()
        .sessions
        .get(s)
        .ok_or(Error::Null)?
        .barricades
        .contains(object);
    if !h.object_active(object)? || !listed {
        return Ok(true);
    }
    if option == "repair" {
        let id = h.object_id(object)?;
        repair(
            h,
            p,
            s,
            object,
            id.wrapping_sub(if id < 14233 { 3 } else { 4 }),
        )?;
        return Ok(true);
    }
    if h.object_id(object)? > 14232 {
        gates(h, p, s, object)?;
        return Ok(true);
    }
    Ok(false)
}

fn local(at: Loc) -> (i32, i32) {
    (at[0] & 63, at[1] & 63)
}

/// `handleTurretTower(player, session, object)`.
fn turret_tower<H: Host>(h: &mut H, p: &H::P, s: usize, object: &H::O) -> Result<()> {
    let (x, y) = local(h.object_location(object)?);
    let region = h.world().sessions.get(s).ok_or(Error::Null)?.region.clone();
    if x == 45 && y == 41 {
        let (px, _) = local(h.location(p)?);
        let base = h.base(&region)?;
        let dx = if px < x + 1 { x + 1 } else { x - 1 };
        h.teleport(p, transform(base, dx, 41, 0))?;
    } else if (x == 42 || x == 23) && y == 26 {
        let (_, py) = local(h.location(p)?);
        let base = h.base(&region)?;
        let dy = if py > 25 { 25 } else { 27 };
        h.teleport(p, transform(base, x, dy, 0))?;
    } else if x == 20 && y == 41 {
        let (px, _) = local(h.location(p)?);
        let base = h.base(&region)?;
        let dx = if px > 19 { x - 1 } else { x + 1 };
        h.teleport(p, transform(base, dx, 41, 0))?;
    }
    Ok(())
}

/// `getObjectType(objectId)`.
pub fn object_type(id: i32) -> i32 {
    if matches!(id, 14225 | 14226 | 14228 | 14229) {
        9
    } else {
        0
    }
}

/// `repair(player, session, object, newId)`.
fn repair<H: Host>(h: &mut H, p: &H::P, s: usize, object: &H::O, new_id: i32) -> Result<()> {
    if !h.inventory_contains(p, 2347, 1)? {
        h.message(p, "You'll need a hammer to make any repairs!")?;
        return Ok(());
    }
    if !h.inventory_remove(p, 1511, 1)? {
        h.message(p, "You'll need some logs to make any repairs!")?;
        return Ok(());
    }
    add_zeal_gained(h, p, 5)?;
    h.animate(p, 898)?;
    let list = &mut h.world().sessions.get_mut(s).ok_or(Error::Null)?.barricades;
    if let Some(i) = list.iter().position(|b| b == object) {
        list.remove(i);
        let rotation = h.object_rotation(object)?;
        let replacement = h.object_transform(object, new_id, rotation, object_type(new_id))?;
        h.world()
            .sessions
            .get_mut(s)
            .ok_or(Error::Null)?
            .barricades
            .push(replacement.clone());
        h.replace(object, &replacement)?;
    }
    Ok(())
}

/// `Direction.get(rotation)`'s steps and value.
fn direction(value: i32) -> Result<(i32, i32, i32)> {
    Ok(match value {
        0 => (0, 1, 0),
        1 => (1, 0, 1),
        2 => (0, -1, 2),
        3 => (-1, 0, 3),
        4 => (1, 1, 4),
        5 => (1, -1, 5),
        6 => (-1, -1, 6),
        7 => (-1, 1, 7),
        _ => return Err(Error::Argument),
    })
}

/// `getRotation(object)`.
fn rotation<H: Host>(h: &mut H, object: &H::O) -> Result<i32> {
    let mut id = h.object_id(object)?;
    if id > 14236 {
        id -= 4;
    }
    let r = h.object_rotation(object)?;
    Ok(match id {
        14233 => r.wrapping_add(1) % 4,
        14234 => r % 4,
        14235 => r.wrapping_add(3) % 4,
        14236 => r.wrapping_add(2) % 4,
        _ => 0,
    })
}

/// `getSecondDoor(object)`.
pub fn second_door<H: Host>(h: &mut H, object: &H::O) -> Result<Option<H::O>> {
    let l = h.object_location(object)?;
    for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
        if let Some(o) = h.object_at(transform(l, dx, dy, 0))?
            && h.object_name(&o)? == h.object_name(object)?
        {
            return Ok(Some(o));
        }
    }
    Ok(None)
}

/// `handleGates(player, session, object)`.
fn gates<H: Host>(h: &mut H, p: &H::P, s: usize, object: &H::O) -> Result<()> {
    let id = h.object_id(object)?;
    let open = id % 2 != 0;
    let Some(second) = second_door(h, object)? else {
        return Ok(());
    };
    if h.object_id(object)? > 14240 || h.object_id(&second)? > 14240 {
        h.message(p, "It's too damaged to be moved!")?;
        return Ok(());
    }
    let rot = rotation(h, object)?;
    let dir = if open {
        h.object_rotation(object)?
    } else {
        rot
    };
    let (sx, sy, value) = direction(if !open { dir } else { (3 + dir) % 4 })?;
    let both = {
        let list = &h.world().sessions.get(s).ok_or(Error::Null)?.barricades;
        list.contains(object) && list.contains(&second)
    };
    if both {
        {
            let list = &mut h.world().sessions.get_mut(s).ok_or(Error::Null)?.barricades;
            if let Some(i) = list.iter().position(|b| b == object) {
                list.remove(i);
            }
            if let Some(i) = list.iter().position(|b| *b == second) {
                list.remove(i);
            }
        }
        let l = transform(h.object_location(object)?, sx, sy, 0);
        let id = h.object_id(object)?;
        let r = if open { rot } else { (value + 3) % 4 };
        let replacement = h.object_new(id.wrapping_add(if open { 1 } else { -1 }), l, 0, r)?;
        h.replace(object, &replacement)?;
        h.world()
            .sessions
            .get_mut(s)
            .ok_or(Error::Null)?
            .barricades
            .push(replacement);
        let l = transform(h.object_location(&second)?, sx, sy, 0);
        let id = h.object_id(&second)?;
        let r = if open {
            rotation(h, &second)?
        } else {
            (value + 3) % 4
        };
        let replacement = h.object_new(id.wrapping_add(if open { 1 } else { -1 }), l, 0, r)?;
        h.replace(&second, &replacement)?;
        h.world()
            .sessions
            .get_mut(s)
            .ok_or(Error::Null)?
            .barricades
            .push(replacement);
    }
    Ok(())
}

// --- PCLanderZone -------------------------------------------------------------

/// `PCLanderZone.configure()`'s borders (x1, y1, x2, y2).
pub const LANDER_BORDERS: [[i32; 4]; 3] = [
    [2659, 2637, 2664, 2664],
    [2637, 2641, 2642, 2648],
    [2631, 2648, 2636, 2655],
];

/// `PCLanderZone.interact(e, target, option)` on a scenery: the exit
/// ladders. `None` for any other target.
pub fn lander_interact<H: Host>(h: &mut H, p: &H::P, object_id: i32) -> Result<bool> {
    let boat = match object_id {
        14314 => Boat::Novice,
        25629 => Boat::Intermediate,
        25630 => Boat::Veteran,
        _ => return Ok(false),
    };
    if h.activity(boat).waiting.contains(p) {
        queue_remove(h, boat, p)?;
        h.teleport(p, leave_location(boat))?;
    }
    Ok(true)
}

/// `PCLanderZone.teleport(e, type, node)` of a player.
pub fn lander_teleport<H: Host>(h: &mut H, p: &H::P, kind: i32) -> Result<bool> {
    if kind != -1 {
        for boat in Boat::ALL {
            if h.activity(boat).waiting.contains(p) {
                h.message(
                    p,
                    "The knights don't appreciate you teleporting off their craft!",
                )?;
                return Ok(false);
            }
        }
    }
    h.zone_teleport(p, kind)
}

/// `PCLanderZone.leave(e, logout)` of a player.
pub fn lander_leave<H: Host>(h: &mut H, p: &H::P, logout: bool) -> Result<bool> {
    if h.has_component(p, super::LANDER_INTERFACE)? {
        h.close_overlay(p)?;
    }
    for boat in Boat::ALL {
        if queue_remove(h, boat, p)? {
            if logout {
                h.set_location(p, leave_location(boat))?;
            }
            break;
        }
    }
    h.zone_leave(p, logout)
}

/// `PCIslandZone.death(e, killer)` for a player: teleported where they
/// stand, the death refused.
pub fn island_death<H: Host>(h: &mut H, p: &H::P) -> Result<bool> {
    let at = h.location(p)?;
    h.teleport(p, at)?;
    Ok(true)
}

/// `PCIslandZone.configure()`.
pub const ISLAND_REGION: i32 = 10537;

// --- PestControlSquire ----------------------------------------------------------

/// What `PestControlSquire.handle` asks of the host beyond the library.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SquireAction {
    /// No session: NPCDefinition's global "talk-to" handler.
    GlobalTalk,
    /// The squire's dialogue (3781) opened.
    Dialogue,
    /// No session: Ships.PEST_TO_PORT_SARIM.sail and jingle 172.
    Sail,
    /// Teleported to the session's leave location.
    Left,
    /// Another option: `false`.
    Unhandled,
}

/// `PestControlSquire.handle(player, node, option)`.
pub fn squire_option<H: Host>(
    h: &mut H,
    p: &H::P,
    npc: &H::N,
    option: &str,
) -> Result<SquireAction> {
    let session = h.npc_session(npc)?;
    match option {
        "talk-to" => match session {
            None => {
                h.default_talk(p, npc)?;
                Ok(SquireAction::GlobalTalk)
            }
            Some(_) => {
                h.open_squire_game(p, npc)?;
                Ok(SquireAction::Dialogue)
            }
        },
        "leave" => match session {
            None => {
                h.sail(p, false)?;
                h.jingle(p, 172)?;
                Ok(SquireAction::Sail)
            }
            Some(s) => {
                let boat = h.world().sessions.get(s).ok_or(Error::Null)?.boat;
                h.teleport(p, leave_location(boat))?;
                Ok(SquireAction::Left)
            }
        },
        _ => Ok(SquireAction::Unhandled),
    }
}

// --- VoidSealPlugin --------------------------------------------------------------

/// `VoidSealPlugin.handle(player, node, option)`: `slot` is the item's.
pub fn void_seal<H: Host>(h: &mut H, p: &H::P, item: i32, slot: i32, option: &str) -> Result<bool> {
    let at = h.location(p)?;
    if super::region_id_of(at) != super::REGION {
        h.message(p, "You can only use the seal in Pest Control.")?;
        return Ok(true);
    }
    let operate = option == "operate";
    h.lock(p, 1)?;
    h.message(p, "You unleash the power of the Void Knights!")?;
    let replace = if item != 11673 { Some(item + 1) } else { None };
    h.replace_item(p, operate, replace, slot)?;
    h.graphics(p, 1177)?;
    let at = h.location(p)?;
    for npc in h.local_npcs(at, 2)? {
        let pest = super::npcs::class_of(h, &npc).is_some_and(Class::is_pest);
        if pest {
            let roll = h.randomize(5)?;
            h.hit_npc(
                &npc,
                Source::Player(p.clone()),
                7 + roll,
                Hitsplat::Normal,
                Some(1),
            )?;
            h.npc_graphics(&npc, 1176)?;
        }
    }
    Ok(true)
}
