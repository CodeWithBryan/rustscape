//! `content.global.travel.EssenceTeleport`: a wizard's spell to the rune
//! essence mine (`teleport`) and the mine's portal back to that wizard
//! (`home`), each a world `Pulse(1)` ([`super::WorldPulse`]).
use super::{Host, Loc, Result, WorldPulse};

/// `EssenceTeleport.LOCATIONS`.
pub const LOCATIONS: [Loc; 7] = [
    [2911, 4832, 0],
    [2913, 4837, 0],
    [2930, 4850, 0],
    [2894, 4811, 0],
    [2896, 4845, 0],
    [2922, 4820, 0],
    [2931, 4813, 0],
];
/// `CURSE_PROJECTILE`.
pub const CURSE_PROJECTILE: i32 = 109;
/// `ANIMATION`.
pub const ANIMATION: i32 = 437;
/// `GLOWING_HANDS_GFX`.
pub const GLOWING_HANDS: i32 = 108;
/// `TELEPORT_GFX`: `Graphics(110, 150)`.
pub const TELEPORT_GFX: (i32, i32) = (110, 150);
/// `Sounds.CURSE_ALL_125`.
pub const CURSE_ALL: i32 = 125;
pub const INCANTATION: &str = "Senventior Disthine Molenko!";
/// The scrying orb (uncharged and charged) and its varp.
pub const SCRYING_ORB: i32 = 5519;
pub const SCRYING_ORB_CHARGED: i32 = 5518;
pub const ORB_VARP: i32 = 492;
pub const ORB_FULL: &str = "Your scrying orb has absorbed enough teleport information.";

/// An `EssenceTeleport.Wizard` constant.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Wizard {
    pub name: &'static str,
    pub npc: i32,
    pub mask: i32,
    pub location: Loc,
}
pub const WIZARDS: [Wizard; 4] = [
    Wizard {
        name: "AUBURY",
        npc: 553,
        mask: 0x2,
        location: [3253, 3401, 0],
    },
    Wizard {
        name: "SEDRIDOR",
        npc: 300,
        mask: 0x4,
        location: [3107, 9573, 0],
    },
    Wizard {
        name: "DISTENTOR",
        npc: 462,
        mask: 0x8,
        location: [2591, 3085, 0],
    },
    Wizard {
        name: "CROMPERTY",
        npc: 2328,
        mask: 0x12,
        location: [2682, 3323, 0],
    },
];

/// `Wizard.forNPC(npc)`: 844 is always Cromperty (the loop's first test),
/// an id no wizard has is Aubury. Returns the constant's ordinal.
pub fn for_npc(npc: i32) -> usize {
    if npc == 844 {
        return 3;
    }
    WIZARDS.iter().position(|w| w.npc == npc).unwrap_or(0)
}

/// `EssenceTeleport.teleport(npc, player)`.
pub fn teleport<H: Host + ?Sized>(h: &mut H, npc: &H::Npc) -> Result<()> {
    h.npc_animate(npc, ANIMATION)?;
    h.npc_face_player(npc, 1)?;
    h.npc_graphics(npc, GLOWING_HANDS, 0)?;
    h.lock(4)?;
    let at = h.player_location()?;
    h.global_audio(at, CURSE_ALL, 0, 1)?;
    h.projectile_to_player(npc, CURSE_PROJECTILE)?;
    h.npc_chat(npc, INCANTATION)?;
    h.submit(WorldPulse::Teleport {
        npc: npc.clone(),
        counter: 0,
    })
}

/// One run of the teleport pulse's body with `counter` before its
/// increment.
pub fn teleport_step<H: Host + ?Sized>(h: &mut H, npc: &H::Npc, counter: i32) -> Result<bool> {
    match counter {
        0 => {
            h.player_graphics(TELEPORT_GFX.0, TELEPORT_GFX.1)?;
        }
        1 => {
            if h.varp(ORB_VARP)? == 2 && h.inventory_contains(SCRYING_ORB, 1)? {
                let slot = h.inventory_slot(SCRYING_ORB)?;
                if h.inventory_item(slot)?.is_some() {
                    if h.item_charge(slot)? == 1000 {
                        h.reset_abyss()?;
                    }
                    let id = h.npc_id(npc)?;
                    let wizard = for_npc(id) as i32;
                    if !h.has_abyss_charge(wizard)? {
                        h.set_abyss_charge(wizard)?;
                        let charge = h.item_charge(slot)?;
                        h.set_item_charge(slot, charge.wrapping_add(1))?;
                        if h.item_charge(slot)? == 1003 {
                            h.message(ORB_FULL)?;
                            h.inventory_remove(SCRYING_ORB, 1)?;
                            h.inventory_add(SCRYING_ORB_CHARGED, 1)?;
                        }
                    }
                }
            }
            let id = h.npc_id(npc)?;
            h.set_essence_teleporter(id)?;
            h.player_graphics(TELEPORT_GFX.0, TELEPORT_GFX.1)?;
            // RandomFunction.random(0, LOCATIONS.size): 0 + random(7).
            let at = h.random(LOCATIONS.len() as i32)?;
            let to = *LOCATIONS.get(at as usize).ok_or(super::Error::Index)?;
            h.teleport(to)?;
            h.dispatch_teleport(npc, to)?;
        }
        2 => {
            h.unlock()?;
            return Ok(true);
        }
        _ => {}
    }
    Ok(false)
}

/// `EssenceTeleport.home(player, node)`: the node is the portal at
/// `portal`.
pub fn home<H: Host + ?Sized>(h: &mut H, portal: Loc) -> Result<()> {
    let teleporter = h.essence_teleporter()?;
    let wizard = WIZARDS[for_npc(teleporter)];
    let at = h.player_location()?;
    h.projectile_between(portal, at, CURSE_PROJECTILE, [15, 10, 0, 10, 0, 2])?;
    h.submit(WorldPulse::Home {
        to: wizard.location,
        counter: 0,
    })
}

/// One run of the home pulse's body with `counter` before its increment.
pub fn home_step<H: Host + ?Sized>(h: &mut H, to: Loc, counter: i32) -> Result<bool> {
    match counter {
        0 => {
            h.lock(2)?;
            h.player_graphics(TELEPORT_GFX.0, TELEPORT_GFX.1)?;
        }
        1 => {
            h.teleport(to)?;
            h.player_graphics(TELEPORT_GFX.0, TELEPORT_GFX.1)?;
            h.unlock()?;
            return Ok(true);
        }
        _ => {}
    }
    Ok(false)
}
