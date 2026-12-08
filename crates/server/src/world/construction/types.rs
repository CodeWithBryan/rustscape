//! The shapes of the construction tables (tables.rs, generated from the corpus).

/// `HouseLocation`: the portal, the exit tile, the move's cost and level.
#[derive(Clone, Copy, Debug)]
pub struct HouseLocation {
    pub name: &'static str,
    /// `getName()`: `StringUtils.formatDisplayName(name().toLowerCase())`.
    pub display_name: &'static str,
    pub portal_id: i32,
    pub exit: Option<(i32, i32, i32)>,
    pub cost: i32,
    pub level: i32,
}

/// `HousingStyle`: the template region and plane, doors, walls and window.
#[derive(Clone, Copy, Debug)]
pub struct HousingStyle {
    pub name: &'static str,
    pub level: i32,
    pub cost: i32,
    pub region_id: i32,
    pub plane: i32,
    pub door_id: i32,
    pub second_door_id: i32,
    pub wall_id: i32,
    pub second_wall_id: i32,
    /// The window decoration (an index of `DECORATIONS`).
    pub window: usize,
}

/// `CrestType`: its name and cost (the eligibility lambdas are not tables).
#[derive(Clone, Copy, Debug)]
pub struct Crest {
    pub name: &'static str,
    pub crest_name: &'static str,
    pub cost: i32,
}

/// `RoomProperties`: cost, level, the template chunk offsets, the
/// configuration flags and the hotspots (hotspot index, chunk x, chunk y,
/// chunk x2, chunk y2; -1 where the original has none).
#[derive(Clone, Copy, Debug)]
pub struct RoomProperties {
    pub name: &'static str,
    pub display_name: &'static str,
    pub cost: i32,
    pub level: i32,
    pub z: i32,
    pub chunk_x: i32,
    pub chunk_y: i32,
    pub land: bool,
    pub roof: bool,
    pub dungeon: bool,
    pub chamber: bool,
    pub hotspots: &'static [(usize, i32, i32, i32, i32)],
}

/// `BuildHotspotType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HotspotType {
    Individual,
    Recursive,
    Linked,
    Crest,
    Staircase,
}

/// `BuildHotspot`: the hotspot object (per style when `object_ids` is set),
/// its type, building animation, decorations (indices of `DECORATIONS`) and
/// linked group (an index of `LINKED`).
#[derive(Clone, Copy, Debug)]
pub struct BuildHotspot {
    pub name: &'static str,
    pub object_id: i32,
    pub object_ids: Option<&'static [i32]>,
    pub kind: HotspotType,
    pub animation: Option<i32>,
    pub decorations: &'static [Option<usize>],
    pub linked: Option<usize>,
}

/// `Decoration`. `reqs_text` is `Some` when the constructor was given its
/// text; `None` is `generateDefaultReqsText` over the item names.
#[derive(Clone, Copy, Debug)]
pub struct Decoration {
    pub name: &'static str,
    pub object_id: i32,
    pub object_ids: Option<&'static [i32]>,
    pub interface_item: i32,
    pub level: i32,
    pub experience: i32,
    pub tools: &'static [i32],
    pub items: &'static [(i32, i32)],
    pub refund_items: &'static [(i32, i32)],
    pub flatpack_item_id: i32,
    pub invisible: bool,
    pub reqs_text: Option<[&'static str; 4]>,
}

/// `NailType`.
#[derive(Clone, Copy, Debug)]
pub struct Nail {
    pub name: &'static str,
    pub item_id: i32,
    pub bend_rate: i32,
}

/// `ServantType`.
#[derive(Clone, Copy, Debug)]
pub struct ServantType {
    pub name: &'static str,
    pub npc_id: i32,
    pub cost: i32,
    pub capacity: i32,
    pub level: i32,
    pub timer: i32,
    pub food: &'static [(i32, i32)],
}
