//! The zones the original registers in regions at start-up.
//!
//! `fixtures/zone-claims/zones.txt` is recorded from the booted original
//! (`oracle/zone-claims/generate.py`): for every region its `regionZones`
//! in list order, each zone's class, name, the class that declares the
//! `MapZone.interact` it answers `ZoneMonitor.interact` with, and the
//! RegionZone's borders. This file embeds it byte for byte
//! (`tests/zone_claims.rs` checks that), so a world that does not install a
//! content zone can still tell when the original would have asked one.
//!
//! The inside test is the ported `ZoneBorders.insideBorder`
//! ([`zones::Borders`]). Whether an entity is in a zone is
//! `ZoneMonitor.updateLocation`'s answer, which asks `enter` (content may
//! refuse it): [`at`] answers which registered RegionZones of the
//! location's region contain it, which is what the monitor enters for a
//! player whose `enter` calls all answered true.
use super::zones::Borders;
use std::sync::OnceLock;

const TABLE: &str = include_str!("zone_claims.txt");

/// `MapZone`: the class a zone that does not override interact answers with.
pub const BASE: &str = "core.game.world.map.zone.MapZone";

/// One RegionZone's borders: south-west, north-east, plane, zeroPlaneCheck
/// and the exceptions, as recorded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rect {
    pub south_west: [i32; 2],
    pub north_east: [i32; 2],
    pub plane: i32,
    pub zero_plane_check: bool,
    pub exceptions: Vec<Rect>,
}
impl Rect {
    /// The ported ZoneBorders with these fields.
    pub fn borders(&self) -> Borders {
        let [x1, y1] = self.south_west;
        let [x2, y2] = self.north_east;
        let b = Borders::with_plane_check(x1, y1, x2, y2, self.plane, self.zero_plane_check);
        for e in &self.exceptions {
            b.add_exception(e.borders());
        }
        b
    }
}

/// One row: a RegionZone of a region.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub region: i32,
    pub index: usize,
    /// The zone object's class.
    pub class: &'static str,
    /// `MapZone.getName()`, spaces written as underscores.
    pub name: &'static str,
    /// The class declaring the zone's `interact(Entity, Node, Option)`.
    pub interact: &'static str,
    pub rect: Rect,
}
impl Row {
    pub fn overrides_interact(&self) -> bool {
        self.interact != BASE
    }
}

fn parse_rect(parts: &mut std::iter::Peekable<std::str::SplitWhitespace<'static>>) -> Option<Rect> {
    let mut n = || parts.next()?.parse::<i32>().ok();
    let rect = Rect {
        south_west: [n()?, n()?],
        north_east: [n()?, n()?],
        plane: n()?,
        zero_plane_check: n()? != 0,
        exceptions: Vec::new(),
    };
    Some(rect)
}

fn parse(line: &'static str) -> Option<Row> {
    let mut parts = line.split_whitespace().peekable();
    let region = parts.next()?.parse().ok()?;
    let index = parts.next()?.parse().ok()?;
    let class = parts.next()?;
    let name = parts.next()?;
    let interact = parts.next()?;
    let mut rect = parse_rect(&mut parts)?;
    // Exceptions are written in list order; an exception's own exceptions
    // would follow it (none are recorded).
    while parts.next_if_eq(&"except").is_some() {
        rect.exceptions.push(parse_rect(&mut parts)?);
    }
    if parts.next().is_some() {
        return None;
    }
    Some(Row {
        region,
        index,
        class,
        name,
        interact,
        rect,
    })
}

/// Every row, in the recorded order (region id, then list order).
pub fn rows() -> &'static [Row] {
    static ROWS: OnceLock<Vec<Row>> = OnceLock::new();
    ROWS.get_or_init(|| {
        TABLE
            .lines()
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .map(|l| parse(l).unwrap_or_else(|| panic!("zone_claims.txt: {l}")))
            .collect()
    })
}

/// `Location.getRegionId()`.
pub fn region_id(x: i32, y: i32) -> i32 {
    ((x >> 6) << 8) | (y >> 6)
}

/// The RegionZones of the location's region whose borders contain it, in
/// the region's list order, one per zone object (the monitor enters a zone
/// once: `z.getZone() == zone.getZone()`; a zone object is its class and
/// name here).
pub fn at(x: i32, y: i32, z: i32) -> Vec<&'static Row> {
    let region = region_id(x, y);
    let mut found: Vec<&'static Row> = Vec::new();
    for row in rows().iter().filter(|r| r.region == region) {
        if found
            .iter()
            .any(|f| f.class == row.class && f.name == row.name)
        {
            continue;
        }
        // The recorded borders hold no cyclic exception list, so the
        // ported test cannot fail on its depth limit.
        if row.rect.borders().inside(x, y, z).unwrap_or(false) {
            found.push(row);
        }
    }
    found
}
