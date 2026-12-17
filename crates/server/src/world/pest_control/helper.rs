//! `PestControlHelper` (Kotlin object), read only by the bots
//! (`pestcontrol/bots/**`, not ported here): its constants and border
//! checks. `pclocations` is drawn once from Kotlin's unseeded
//! `Random.nextBoolean()` at class initialisation; it is not ported.
use super::Loc;

pub const GATE_ENTRIES: [i32; 2] = [14233, 14235];
pub const PORTALS_ATTACKABLE_N: [i32; 4] = [6142, 6143, 6144, 6145];
pub const PORTALS_ATTACKABLE_I: [i32; 4] = [6150, 6151, 6152, 6153];
pub const PORTALS_ATTACKABLE_V: [i32; 4] = [7551, 7552, 7553, 7554];
pub const LANDER_INTERMEDIATE: Loc = [2644, 2646, 0];
pub const LANDER_NOVICE: Loc = [2657, 2642, 0];
pub const ISLAND_LOCATION: Loc = [2659, 2676, 0];

/// `ZoneBorders(x1, y1, x2, y2).insideBorder(l)`: the corners are
/// normalised (min, max); plane 0 borders accept any plane.
fn inside(b: [i32; 4], l: Loc) -> bool {
    let (x1, x2) = (b[0].min(b[2]), b[0].max(b[2]));
    let (y1, y2) = (b[1].min(b[3]), b[1].max(b[3]));
    l[0] >= x1 && l[1] >= y1 && l[0] <= x2 && l[1] <= y2
}

/// `BoatInfo`: boat border, outside border, ladder id.
pub const BOAT_INFO: [([i32; 4], [i32; 4], i32); 3] = [
    ([2660, 2638, 2663, 2643], [2658, 2635, 2656, 2646], 14315),
    ([2638, 2642, 2641, 2647], [2645, 2639, 2643, 2652], 25631),
    ([2632, 2649, 2635, 2654], [2638, 2652, 2638, 2655], 25632),
];

/// `isInPestControlInstance(p)`: the "pc_zeal" attribute is set.
pub fn is_in_instance(zeal: Option<i32>) -> bool {
    zeal.is_some()
}

/// `landerContainsLoc(l)` (and `landerContainsLoc2`).
pub fn lander_contains(l: Loc) -> bool {
    BOAT_INFO.iter().any(|(b, _, _)| inside(*b, l))
}

/// `outsideGangplankContainsLoc(l)` (and `...2`).
pub fn outside_gangplank_contains(l: Loc) -> bool {
    BOAT_INFO.iter().any(|(_, b, _)| inside(*b, l))
}
