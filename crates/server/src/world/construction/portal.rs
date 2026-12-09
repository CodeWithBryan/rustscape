//! The portal chamber (`decoration/portalchamber`): PortalChamberPlugin
//! ("direct-portal" on the teleport focus, the greater focus and the
//! scrying pool, in building mode only, opening its DirectPortalDialogue
//! "con:directportal"; "enter" on the 21 directed portals; "scry" on the
//! pool, which does nothing), its `direct` (the frame's material kept, the
//! destination's runes paid, the room's portal hotspot set to the directed
//! portal, the house reloaded) and PortalChamberDialogue (dialogue 394857,
//! the destinations in two pages).
//!
//! Checked against fixtures/construction-house (the unchanged originals on
//! JDK 11, cases flagged `portal`). Every call outside this library is a
//! required [`Portals`] service.
use super::{Error, Result, rooms::Rooms, tables, visit};
use crate::world::doors::{Handle as Scenery, Location};

/// The plugin's and the dialogue's classes, as the class scan names them.
pub const CLASS: &str =
    "content.global.skill.construction.decoration.portalchamber.PortalChamberPlugin";
pub const DIALOGUE_CLASS: &str =
    "content.global.skill.construction.decoration.portalchamber.PortalChamberDialogue";
/// DirectPortalDialogue's key name and PortalChamberDialogue's id.
pub const DIRECT_DIALOGUE: &str = "con:directportal";
pub const CHAMBER_DIALOGUE: i32 = 394857;
/// The attribute holding the chosen frame (1-3).
pub const DP_ID: &str = "con:dp-id";
/// The foci with "direct-portal": the scrying pool (also "scry"), the
/// teleport focus and the greater focus.
pub const FOCI: [i32; 3] = [13639, 13640, 13641];
/// The directed portals with "enter".
pub const PORTALS: std::ops::RangeInclusive<i32> = 13615..=13635;

const FIRE: i32 = 554;
const WATER: i32 = 555;
const AIR: i32 = 556;
const EARTH: i32 = 557;
const LAW: i32 = 563;
const BLOOD: i32 = 565;

/// PortalChamberPlugin.Locations: the name, the destination and the runes
/// directing a portal there costs.
pub struct Destination {
    pub name: &'static str,
    pub location: [i32; 3],
    pub runes: &'static [(i32, i32)],
}

/// The Locations values in declaration order.
pub const DESTINATIONS: [Destination; 7] = [
    Destination {
        name: "VARROCK",
        location: [3213, 3428, 0],
        runes: &[(FIRE, 100), (AIR, 300), (LAW, 100)],
    },
    Destination {
        name: "LUMBRIDGE",
        location: [3222, 3217, 0],
        runes: &[(EARTH, 100), (AIR, 300), (LAW, 100)],
    },
    Destination {
        name: "FALADOR",
        location: [2965, 3380, 0],
        runes: &[(WATER, 100), (AIR, 300), (LAW, 100)],
    },
    Destination {
        name: "CAMELOT",
        location: [2730, 3485, 0],
        runes: &[(AIR, 500), (LAW, 100)],
    },
    Destination {
        name: "ARDOUGNE",
        location: [2663, 3305, 0],
        runes: &[(WATER, 200), (LAW, 200)],
    },
    Destination {
        name: "YANILLE",
        location: [2554, 3114, 0],
        runes: &[(EARTH, 200), (LAW, 200)],
    },
    Destination {
        name: "KHARYRLL",
        location: [3493, 3474, 0],
        runes: &[(BLOOD, 100), (LAW, 200)],
    },
];

/// The systems the portal chamber reaches outside this library.
pub trait Portals: Rooms {
    /// `player.getInterfaceManager().closeSingleTab()`.
    fn close_single_tab(&mut self, player: &Self::P) -> Result<()>;
    /// `player.getAttribute("con:dp-id", 1)`.
    fn dp_id(&mut self, player: &Self::P) -> Result<i32>;
    /// `player.setAttribute("con:dp-id", id)`.
    fn set_dp_id(&mut self, player: &Self::P, id: i32) -> Result<()>;
    /// `getAttribute(player, ARDOUGNE_TELE_ATTRIBUTE, false)`.
    fn ardougne_teleport(&mut self, player: &Self::P) -> Result<bool>;
    /// `isQuestComplete(player, Quests.DESERT_TREASURE)`.
    fn desert_treasure(&mut self, player: &Self::P) -> Result<bool>;
    /// The open portal dialogue's `end()`.
    fn end_portal_dialogue(&mut self, player: &Self::P) -> Result<()>;
    /// `getDialogueInterpreter().open(getDialogueKey("con:directportal"))`.
    fn open_direct_dialogue(&mut self, player: &Self::P) -> Result<()>;
    /// `getDialogueInterpreter().open(394857)`.
    fn open_chamber_dialogue(&mut self, player: &Self::P) -> Result<()>;
}

/// Whether `newInstance` puts the plugin on `option` of scenery `id`.
pub fn registered(id: i32, option: &str) -> bool {
    match option {
        "direct-portal" => FOCI.contains(&id),
        "scry" => id == FOCI[0],
        "enter" => PORTALS.contains(&id),
        _ => false,
    }
}

/// `HouseManager.getRoom(l)`'s indices: plane 3 in the dungeon region.
fn room_index(house: &visit::House, l: &Location) -> Result<(usize, usize, usize)> {
    let [x, y, mut z] = l.coordinates();
    let region_id = ((x >> 6) << 8) | (y >> 6);
    if let Some(dungeon) = &house.regions().dungeon
        && region_id == dungeon.read().id()
    {
        z = 3;
    }
    let cx = ((x >> 3) - ((x >> 6) << 3)) as usize;
    let cy = ((y >> 3) - ((y >> 6) << 3)) as usize;
    Ok((usize::try_from(z).map_err(|_| Error::Index)?, cx, cy))
}

/// PortalChamberPlugin.handle.
pub fn handle<H: Portals>(
    host: &mut H,
    player: &H::P,
    object: &Scenery,
    option: &str,
) -> Result<bool> {
    match option {
        "direct-portal" => {
            let house = host.own_house(player)?;
            if !house.manager.read().building_mode {
                host.message(player, "You can currently only do this in building mode.")?;
                return Ok(true);
            }
            host.open_direct_dialogue(player)?;
            Ok(true)
        }
        "enter" => {
            let name = object.read().name.clone().ok_or(Error::Null)?;
            let name = name.to_lowercase();
            for l in &DESTINATIONS {
                if name.contains(&l.name.to_lowercase()) {
                    let [x, y, z] = l.location;
                    host.set_teleport(player, Some(Location::new(x, y, z)))?;
                    // The Morytania diary step is commented out in the original.
                    break;
                }
            }
            Ok(true)
        }
        "scry" => Ok(true),
        _ => Ok(false),
    }
}

/// `PortalChamberPlugin.direct(player, identifier)`.
pub fn direct<H: Portals>(host: &mut H, player: &H::P, identifier: &str) -> Result<()> {
    host.close_single_tab(player)?;
    let dp_id = host.dp_id(player)?;
    let house = host.own_house(player)?;
    let location = host.location(player)?.ok_or(Error::Null)?;
    let (z, x, y) = room_index(&house, &location)?;
    let count = {
        let m = house.manager.read();
        let plane = m.rooms.get(z).ok_or(Error::Index)?;
        plane[x][y].as_ref().ok_or(Error::Null)?.hotspots.len()
    };
    let wanted = format!("PORTAL{dp_id}");
    for i in 0..count {
        let (hotspot, index) = {
            let m = house.manager.read();
            let h = &m.rooms[z][x][y].as_ref().ok_or(Error::Null)?.hotspots[i];
            (h.hotspot, h.decoration_index)
        };
        let build = &tables::HOTSPOTS[hotspot];
        if !build.name.eq_ignore_ascii_case(&wanted) {
            continue;
        }
        if index == -1 {
            host.message(player, "You must build a portal frame first!")?;
            return Ok(());
        }
        let previous = build
            .decorations
            .get(usize::try_from(index).map_err(|_| Error::Index)?)
            .ok_or(Error::Index)?
            .ok_or(Error::Null)?;
        let name = tables::DECORATIONS[previous].name.to_lowercase();
        let prefix = if name.contains("mahogany") {
            "MAHOGANY"
        } else if name.contains("marble") {
            "MARBLE"
        } else {
            "TEAK"
        };
        for l in &DESTINATIONS {
            if l.name.contains(identifier) {
                if (l.name == "ARDOUGNE" && !host.ardougne_teleport(player)?)
                    || (l.name == "KHARYRLL" && !host.desert_treasure(player)?)
                {
                    host.message(
                        player,
                        "You do not have the requirements to direct the portal there.",
                    )?;
                    return Ok(());
                }
                for &(id, amount) in l.runes {
                    if !host.contains(player, id, amount)? {
                        host.message(
                            player,
                            "You do not have the required runes to build this portal.",
                        )?;
                        return Ok(());
                    }
                }
                host.remove_all_of(player, l.runes)?;
                break;
            }
        }
        // Decoration.forName(...) (null when no value has the name), then
        // the hotspot's index of it (-1 when absent).
        let target = format!("{prefix}_{identifier}_PORTAL");
        let decoration = tables::DECORATIONS.iter().position(|d| d.name == target);
        let new_index = build
            .decorations
            .iter()
            .position(|d| *d == decoration)
            .map_or(-1, |i| i as i32);
        {
            let mut m = house.manager.write();
            let room = m.rooms[z][x][y].as_mut().ok_or(Error::Null)?;
            room.hotspots[i].decoration_index = new_index;
        }
        let building = house.manager.read().building_mode;
        visit::reload(host, &house, player, building)?;
    }
    Ok(())
}

/// DirectPortalDialogue.open.
pub fn direct_open<H: Portals>(host: &mut H, player: &H::P) -> Result<()> {
    host.send_options(
        player,
        "Select a portal",
        &["Portal 1", "Portal 2", "Portal 3"],
    )
}

/// DirectPortalDialogue.handle: the frame kept, the dialogue ended and
/// PortalChamberDialogue opened.
pub fn direct_handle<H: Portals>(host: &mut H, player: &H::P, button: i32) -> Result<()> {
    host.set_dp_id(player, button)?;
    host.end_portal_dialogue(player)?;
    host.open_chamber_dialogue(player)
}

/// PortalChamberDialogue.open: stage 0.
pub fn chamber_open<H: Portals>(host: &mut H, player: &H::P) -> Result<i32> {
    host.send_options(
        player,
        "Select one.",
        &[
            "Varrock Portal",
            "Lumbridge Portal",
            "Falador Portal",
            "More...",
        ],
    )?;
    Ok(0)
}

/// PortalChamberDialogue.handle: the stage after the answer.
pub fn chamber_handle<H: Portals>(
    host: &mut H,
    player: &H::P,
    stage: i32,
    button: i32,
) -> Result<i32> {
    let portal = match (stage, button) {
        (0, 1) => "varrock",
        (0, 2) => "lumbridge",
        (0, 3) => "falador",
        (0, 4) => {
            host.send_options(
                player,
                "Select an Option",
                &[
                    "Camelot Portal",
                    "Ardougne Portal",
                    "Yanille Portal",
                    "Kharyll Portal",
                ],
            )?;
            return Ok(1);
        }
        (1, 1) => "camelot",
        (1, 2) => "ardougne",
        (1, 3) => "yanille",
        (1, 4) => "kharyrll",
        _ => return Ok(stage),
    };
    // directPortal: direct, then end().
    direct(host, player, &portal.to_uppercase())?;
    host.end_portal_dialogue(player)?;
    Ok(stage)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn destinations_and_names() {
        assert_eq!(DESTINATIONS.len(), 7);
        for d in &DESTINATIONS {
            for prefix in ["TEAK", "MAHOGANY", "MARBLE"] {
                let name = format!("{prefix}_{}_PORTAL", d.name);
                assert!(tables::DECORATIONS.iter().any(|x| x.name == name), "{name}");
            }
        }
        assert!(tables::HOTSPOTS.iter().any(|h| h.name == "PORTAL3"));
    }
}
