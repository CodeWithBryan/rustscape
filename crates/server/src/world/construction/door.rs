//! ConstructionDoorPlugin (`decoration/ConstructionDoorPlugin.kt`): "open"
//! on every housing style's two door ids and "open", "pick-lock" and
//! "force" on the dungeon doors (the decorations of DUNGEON_DOOR_LEFT and
//! DUNGEON_DOOR_RIGHT). Opening is `DoorActionHandler.open` (`world::doors`)
//! with the plugin's replacement ids, clipping and a 500-tick restore.
//!
//! Checked against fixtures/construction-house (cases flagged `doors`).
use super::{decoration_object, tables};
use crate::world::doors::{self, Context, Entity, Error, Handle, Result};

/// The plugin's class, as the class scan names it.
pub const CLASS: &str = "content.global.skill.construction.decoration.ConstructionDoorPlugin";

/// `ConstructionDoorPlugin.REPLACEMENT`: a door id and its open id.
pub const REPLACEMENT: [(i32, i32); 12] = [
    (13100, 13102),
    (13101, 13103),
    (13006, 13008),
    (13007, 13008),
    (13015, 13017),
    (13016, 13018),
    (13094, 13095),
    (13096, 13097),
    (13109, 13110),
    (13107, 13108),
    (13118, 13120),
    (13119, 13121),
];

/// The ticks before an opened door closes again.
pub const RESTORE_TICKS: i32 = 500;

/// `getReplaceId(object)`: the table's open id, else the id plus 6.
pub fn replace_id(id: i32) -> i32 {
    REPLACEMENT
        .iter()
        .find(|(door, _)| *door == id)
        .map_or(id.wrapping_add(6), |(_, open)| *open)
}

/// What `newInstance` registers: each scenery id with its options, in the
/// original's order (the styles' doors, then the dungeon doors' decorations;
/// a later registration of the same key replaces nothing but itself).
pub fn registrations() -> Vec<(i32, &'static [&'static str])> {
    const OPEN: &[&str] = &["open"];
    const DUNGEON: &[&str] = &["open", "pick-lock", "force"];
    let mut out = Vec::new();
    for style in tables::HOUSING_STYLES {
        out.push((style.door_id, OPEN));
        out.push((style.second_door_id, OPEN));
    }
    for name in ["DUNGEON_DOOR_LEFT", "DUNGEON_DOOR_RIGHT"] {
        let hotspot = tables::HOTSPOTS
            .iter()
            .find(|h| h.name == name)
            .expect("the dungeon door hotspots are in the table");
        for decoration in hotspot.decorations.iter().flatten() {
            let decoration = &tables::DECORATIONS[*decoration];
            out.push((decoration_object(decoration, 0), DUNGEON));
        }
    }
    out
}

/// `handle(player, node, option)`: "pick-lock" and "force" answer false
/// (the original's TODO); any other option opens the door and the door
/// beside it (`getSecondDoor`). A door with no second door throws
/// (`getReplaceId(null)`) before anything changes.
pub fn handle(
    ctx: &mut impl Context,
    _player: Entity,
    object: &Handle,
    option: &str,
) -> Result<bool> {
    if matches!(option, "pick-lock" | "force") {
        return Ok(false);
    }
    let second = doors::second_door(ctx, object)?;
    let first = replace_id(object.read().id);
    let Some(second) = second else {
        return Err(Error::Null);
    };
    let other = replace_id(second.read().id);
    doors::open(
        ctx,
        object,
        Some(&second),
        first,
        other,
        true,
        RESTORE_TICKS,
        false,
    )?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replacement_ids() {
        assert_eq!(replace_id(13100), 13102);
        assert_eq!(replace_id(13007), 13008);
        assert_eq!(replace_id(13344), 13350);
    }

    #[test]
    fn registered_ids() {
        let ids: Vec<i32> = registrations().into_iter().map(|(id, _)| id).collect();
        assert_eq!(
            ids,
            [
                13100, 13101, 13094, 13096, 13006, 13007, 13109, 13107, 13016, 13015, 13119, 13118,
                13344, 13346, 13348, 13345, 13347, 13349
            ]
        );
    }
}
