//! The runecrafting data: `Rune` (Rune.java) and RunecraftingData.kt's
//! `Staff`, `Tiara`, `Talisman`, `MysteriousRuins` and `Altar`, with the
//! lookups their companions declare. Kotlin's `mapped()` (the constant of
//! the same name in another enum) is a name lookup here too.
use super::Loc;

/// A `Rune` constant: the rune item, the level, the experience and the
/// levels at which another rune is made per essence.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rune {
    pub name: &'static str,
    pub item: i32,
    pub level: i32,
    pub experience: f64,
    pub multiple: &'static [i32],
}

pub const RUNES: [Rune; 14] = [
    rune(
        "AIR",
        556,
        1,
        5.0,
        &[1, 11, 22, 33, 44, 55, 66, 77, 88, 99, 110],
    ),
    rune("MIND", 558, 2, 5.5, &[1, 14, 28, 42, 56, 70, 84, 98, 112]),
    rune("WATER", 555, 5, 6.0, &[1, 19, 38, 57, 76, 95, 114]),
    rune("EARTH", 557, 9, 6.5, &[1, 26, 52, 78, 104]),
    rune("FIRE", 554, 14, 7.0, &[1, 35, 70, 105]),
    rune("BODY", 559, 20, 7.5, &[1, 46, 92, 138]),
    rune("COSMIC", 564, 27, 8.0, &[1, 59, 118]),
    rune("CHAOS", 562, 35, 8.5, &[1, 74, 148]),
    rune("ASTRAL", 9075, 40, 8.7, &[1, 82, 164]),
    rune("NATURE", 561, 44, 9.0, &[1, 91, 182]),
    rune("LAW", 563, 54, 9.5, &[1, 110]),
    rune("DEATH", 560, 65, 10.0, &[1, 131]),
    rune("BLOOD", 565, 77, 10.5, &[1, 154]),
    rune("SOUL", 566, 90, 11.0, &[]),
];

const fn rune(
    name: &'static str,
    item: i32,
    level: i32,
    experience: f64,
    multiple: &'static [i32],
) -> Rune {
    Rune {
        name,
        item,
        level,
        experience,
        multiple,
    }
}

impl Rune {
    /// `isNormal()`: the six runes rune essence can make.
    pub fn is_normal(&self) -> bool {
        matches!(
            self.name,
            "AIR" | "MIND" | "WATER" | "EARTH" | "FIRE" | "BODY"
        )
    }
    pub fn ordinal(&self) -> usize {
        RUNES.iter().position(|r| r.name == self.name).unwrap_or(0)
    }
}

/// `Rune.forItem(item)`.
pub fn rune_for_item(id: i32) -> Option<&'static Rune> {
    RUNES.iter().find(|r| r.item == id)
}
/// `Rune.forName(name)`.
pub fn rune_for_name(name: &str) -> Option<&'static Rune> {
    RUNES.iter().find(|r| r.name == name)
}

/// A `Staff` constant.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Staff {
    pub name: &'static str,
    pub item: i32,
}
pub const STAFFS: [Staff; 13] = [
    Staff {
        name: "AIR",
        item: 13630,
    },
    Staff {
        name: "MIND",
        item: 13631,
    },
    Staff {
        name: "WATER",
        item: 13632,
    },
    Staff {
        name: "EARTH",
        item: 13633,
    },
    Staff {
        name: "FIRE",
        item: 13634,
    },
    Staff {
        name: "BODY",
        item: 13635,
    },
    Staff {
        name: "COSMIC",
        item: 13636,
    },
    Staff {
        name: "CHAOS",
        item: 13637,
    },
    Staff {
        name: "NATURE",
        item: 13638,
    },
    Staff {
        name: "LAW",
        item: 13639,
    },
    Staff {
        name: "DEATH",
        item: 13640,
    },
    Staff {
        name: "BLOOD",
        item: 13641,
    },
    Staff {
        name: "OMNI",
        item: 13642,
    },
];

/// A `Tiara` constant.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tiara {
    pub name: &'static str,
    pub item: i32,
    pub experience: f64,
}
pub const TIARAS: [Tiara; 14] = [
    tiara("AIR", 5527, 25.0),
    tiara("MIND", 5529, 27.5),
    tiara("WATER", 5531, 30.0),
    tiara("EARTH", 5535, 32.5),
    tiara("FIRE", 5537, 35.0),
    tiara("BODY", 5533, 37.5),
    tiara("COSMIC", 5539, 40.0),
    tiara("CHAOS", 5543, 43.5),
    tiara("ASTRAL", 9106, 43.5),
    tiara("NATURE", 5541, 45.0),
    tiara("LAW", 5545, 47.5),
    tiara("DEATH", 5547, 50.0),
    tiara("BLOOD", 5549, 52.5),
    tiara("OMNI", 13655, 0.0),
];
const fn tiara(name: &'static str, item: i32, experience: f64) -> Tiara {
    Tiara {
        name,
        item,
        experience,
    }
}

/// A `Talisman` constant.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Talisman {
    pub name: &'static str,
    pub item: i32,
}
pub const TALISMANS: [Talisman; 14] = [
    Talisman {
        name: "AIR",
        item: 1438,
    },
    Talisman {
        name: "MIND",
        item: 1448,
    },
    Talisman {
        name: "WATER",
        item: 1444,
    },
    Talisman {
        name: "EARTH",
        item: 1440,
    },
    Talisman {
        name: "FIRE",
        item: 1442,
    },
    Talisman {
        name: "BODY",
        item: 1446,
    },
    Talisman {
        name: "COSMIC",
        item: 1454,
    },
    Talisman {
        name: "LAW",
        item: 1458,
    },
    Talisman {
        name: "NATURE",
        item: 1462,
    },
    Talisman {
        name: "CHAOS",
        item: 1452,
    },
    Talisman {
        name: "DEATH",
        item: 1456,
    },
    Talisman {
        name: "BLOOD",
        item: 1450,
    },
    Talisman {
        name: "ELEMENTAL",
        item: 5516,
    },
    Talisman {
        name: "OMNI",
        item: 13649,
    },
];

/// A `MysteriousRuins` constant: its "object ids" (the first is the
/// ruin's varbit, which `forObject` matches as a scenery id too), the
/// base outside and the end inside the altar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ruins {
    pub name: &'static str,
    pub object_ids: [i32; 3],
    pub base: Loc,
    pub end: Loc,
}
pub const RUINS: [Ruins; 12] = [
    ruins("AIR", [607, 7103, 7104], [2983, 3292, 0], [2841, 4829, 0]),
    ruins("MIND", [608, 7105, 7106], [2980, 3514, 0], [2793, 4828, 0]),
    ruins("WATER", [609, 7107, 7108], [3183, 3163, 0], [3482, 4838, 0]),
    ruins("EARTH", [610, 7109, 7110], [3304, 3475, 0], [2655, 4830, 0]),
    ruins("FIRE", [611, 7111, 7112], [3312, 3253, 0], [2574, 4849, 0]),
    ruins("BODY", [612, 7113, 7114], [3051, 3443, 0], [2521, 4834, 0]),
    ruins(
        "COSMIC",
        [613, 7115, 7116],
        [2406, 4375, 0],
        [2162, 4833, 0],
    ),
    ruins("LAW", [614, 7117, 7118], [2857, 3379, 0], [2464, 4819, 0]),
    ruins(
        "NATURE",
        [615, 7119, 7120],
        [2869, 3021, 0],
        [2400, 4835, 0],
    ),
    ruins("CHAOS", [616, 7121, 7122], [3058, 3589, 0], [2275, 4847, 3]),
    ruins("DEATH", [617, 7123, 7124], [1862, 4639, 0], [2208, 4830, 0]),
    ruins(
        "BLOOD",
        [619, 30529, 30530],
        [3561, 9779, 0],
        [2467, 4889, 1],
    ),
];
const fn ruins(name: &'static str, object_ids: [i32; 3], base: Loc, end: Loc) -> Ruins {
    Ruins {
        name,
        object_ids,
        base,
        end,
    }
}

/// An `Altar` constant: the altar, its exit portal, its abyss rift and the
/// rune it makes (none for Ourania's).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Altar {
    pub name: &'static str,
    pub object: i32,
    pub portal: i32,
    pub rift: i32,
    pub rune: Option<&'static str>,
}
pub const ALTARS: [Altar; 14] = [
    altar("AIR", 2478, 2465, 7139, Some("AIR")),
    altar("MIND", 2479, 2466, 7140, Some("MIND")),
    altar("WATER", 2480, 2467, 7137, Some("WATER")),
    altar("EARTH", 2481, 2468, 7130, Some("EARTH")),
    altar("FIRE", 2482, 2469, 7129, Some("FIRE")),
    altar("BODY", 2483, 2470, 7131, Some("BODY")),
    altar("COSMIC", 2484, 2471, 7132, Some("COSMIC")),
    altar("LAW", 2485, 2472, 7135, Some("LAW")),
    altar("NATURE", 2486, 2473, 7133, Some("NATURE")),
    altar("CHAOS", 2487, 2474, 7134, Some("CHAOS")),
    altar("ASTRAL", 17010, 0, 0, Some("ASTRAL")),
    altar("DEATH", 2488, 2475, 7136, Some("DEATH")),
    altar("BLOOD", 30624, 2477, 7141, Some("BLOOD")),
    altar("OURANIA", 26847, 0, 0, None),
];
const fn altar(
    name: &'static str,
    object: i32,
    portal: i32,
    rift: i32,
    rune: Option<&'static str>,
) -> Altar {
    Altar {
        name,
        object,
        portal,
        rift,
        rune,
    }
}

impl Altar {
    /// `isOurania`: no rune.
    pub fn is_ourania(&self) -> bool {
        self.rune.is_none()
    }
    pub fn rune(&self) -> Option<&'static Rune> {
        self.rune.and_then(rune_for_name)
    }
    pub fn ruin(&self) -> Option<&'static Ruins> {
        ruins_named(self.name)
    }
    pub fn talisman(&self) -> Option<&'static Talisman> {
        talisman_named(self.name)
    }
    pub fn tiara(&self) -> Option<&'static Tiara> {
        TIARAS.iter().find(|t| t.name == self.name)
    }
    pub fn staff(&self) -> Option<&'static Staff> {
        STAFFS.iter().find(|t| t.name == self.name)
    }
}

/// `Altar.forObject(scenery)`: the first constant whose altar, portal or
/// rift is the id (an id of 0 is ASTRAL's portal).
pub fn altar_for_object(id: i32) -> Option<&'static Altar> {
    ALTARS
        .iter()
        .find(|a| a.object == id || a.portal == id || a.rift == id)
}
pub fn altar_named(name: &str) -> Option<&'static Altar> {
    ALTARS.iter().find(|a| a.name == name)
}
/// `MysteriousRuins.forObject(scenery)`: the varbit matches too.
pub fn ruins_for_object(id: i32) -> Option<&'static Ruins> {
    RUINS.iter().find(|r| r.object_ids.contains(&id))
}
pub fn ruins_named(name: &str) -> Option<&'static Ruins> {
    RUINS.iter().find(|r| r.name == name)
}
/// `Talisman.forItem(item)`.
pub fn talisman_for_item(id: i32) -> Option<&'static Talisman> {
    TALISMANS.iter().find(|t| t.item == id)
}
/// `Talisman.forName(name)` (`valueOf`, null when there is none).
pub fn talisman_named(name: &str) -> Option<&'static Talisman> {
    TALISMANS.iter().find(|t| t.name == name)
}
/// `Tiara.forItem(item)`.
pub fn tiara_for_item(id: i32) -> Option<&'static Tiara> {
    TIARAS.iter().find(|t| t.item == id)
}
/// `Staff.forItem(item)`.
pub fn staff_for_item(id: i32) -> Option<&'static Staff> {
    STAFFS.iter().find(|t| t.item == id)
}

impl Talisman {
    pub fn ruin(&self) -> Option<&'static Ruins> {
        ruins_named(self.name)
    }
    pub fn tiara(&self) -> Option<&'static Tiara> {
        TIARAS.iter().find(|t| t.name == self.name)
    }
    pub fn staff(&self) -> Option<&'static Staff> {
        STAFFS.iter().find(|t| t.name == self.name)
    }
}

impl Ruins {
    pub fn talisman(&self) -> Option<&'static Talisman> {
        talisman_named(self.name)
    }
    pub fn tiara(&self) -> Option<&'static Tiara> {
        TIARAS.iter().find(|t| t.name == self.name)
    }
    pub fn staff(&self) -> Option<&'static Staff> {
        STAFFS.iter().find(|t| t.name == self.name)
    }
    pub fn altar(&self) -> Option<&'static Altar> {
        altar_named(self.name)
    }
}

/// `Talisman.locate`'s message for a player at `at`: `None` for the
/// elemental talisman or one without ruins ("You cannot tell which
/// direction..." is [`LOCATE_UNKNOWN`]), an empty direction sends nothing.
pub fn locate_direction(talisman: &Talisman, at: Loc) -> Option<&'static str> {
    let ruin = talisman.ruin().filter(|_| talisman.name != "ELEMENTAL")?;
    let [x, y, _] = ruin.base;
    let [px, py, _] = at;
    Some(if py > y && px.wrapping_sub(1) > x {
        "south-west"
    } else if px < x && py > y {
        "south-east"
    } else if px > x.wrapping_add(1) && py < y {
        "north-west"
    } else if px < x && py < y {
        "north-east"
    } else if py < y {
        "north"
    } else if py > y {
        "south"
    } else if px < x.wrapping_add(1) {
        "east"
    } else if px > x.wrapping_add(1) {
        "west"
    } else {
        ""
    })
}
pub const LOCATE_UNKNOWN: &str = "You cannot tell which direction the talisman is pulling...";

/// A `CombinationRune` constant: the rune, the level, the experience, the
/// altars it is made at and the two runes it combines.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CombinationRune {
    pub name: &'static str,
    pub item: i32,
    pub level: i32,
    pub experience: f64,
    pub altars: [&'static str; 2],
    pub runes: [&'static str; 2],
}
pub const COMBINATION_RUNES: [CombinationRune; 6] = [
    combination("MIST", 4695, 6, 8.0, ["WATER", "AIR"], ["AIR", "WATER"]),
    combination("DUST", 4696, 10, 8.3, ["EARTH", "AIR"], ["AIR", "EARTH"]),
    combination("MUD", 4698, 13, 9.3, ["EARTH", "WATER"], ["WATER", "EARTH"]),
    combination("SMOKE", 4697, 15, 8.5, ["FIRE", "AIR"], ["AIR", "FIRE"]),
    combination("STEAM", 4694, 19, 9.3, ["WATER", "FIRE"], ["WATER", "FIRE"]),
    combination("LAVA", 4699, 23, 10.0, ["FIRE", "EARTH"], ["EARTH", "FIRE"]),
];
const fn combination(
    name: &'static str,
    item: i32,
    level: i32,
    experience: f64,
    altars: [&'static str; 2],
    runes: [&'static str; 2],
) -> CombinationRune {
    CombinationRune {
        name,
        item,
        level,
        experience,
        altars,
        runes,
    }
}
