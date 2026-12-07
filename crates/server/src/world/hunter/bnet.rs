//! Butterfly and impling netting (`content.global.skill.hunter.bnet`):
//! `BNetTypes`, `BNetNode`, `ImplingNode` and `BNetPulse` (a `SkillPulse`
//! with `resetAnimation = false`), HunterPlugin's `HunterNetPlugin`
//! ("catch") and `HunterItemPlugin` ("release", "loot"), and
//! `ImplingJarListener`'s "loot" on the impling jars
//! (`content.global.handlers.item`).
//!
//! Differential corpus: `fixtures/hunter` (oracle/hunter). Every outside
//! call is a [`Host`] method, in the original's order.
use super::{Error, HUNTER, Result};
use rs09_game_core::java_lower::lowercase_root;

pub const PULSE_CLASS: &str = "content.global.skill.hunter.bnet.BNetPulse";
pub const NET_PLUGIN_CLASS: &str = "content.global.skill.hunter.HunterPlugin$HunterNetPlugin";
pub const ITEM_PLUGIN_CLASS: &str = "content.global.skill.hunter.HunterPlugin$HunterItemPlugin";
pub const JAR_LISTENER_CLASS: &str = "content.global.handlers.item.ImplingJarListener";
/// `Skills.AGILITY` and `Skills.STRENGTH`.
pub const AGILITY: i32 = 16;
pub const STRENGTH: i32 = 2;
/// `EquipmentContainer.SLOT_WEAPON`.
pub const SLOT_WEAPON: i32 = 3;
/// The butterfly net and the magic butterfly net.
pub const NET: i32 = 10010;
pub const MAGIC_NET: i32 = 11259;
/// `BNetNode.BUTTERFLY_JAR` and `IMPLING_JAR`.
pub const BUTTERFLY_JAR: i32 = 10012;
pub const IMPLING_JAR: i32 = 11260;
/// `BNetPulse.ANIMATION` (`new Animation(6999)`, MID priority).
pub const NET_ANIMATION: i32 = 6999;
/// `Sounds.HUNTING_BUTTERFLYNET_2623`.
pub const NET_SOUND: i32 = 2623;
/// The butterfly release's animation.
pub const RELEASE_ANIMATION: i32 = 5213;
pub const PURO_PURO: &str = "puro puro";
/// `DropFrequency.RATES` by ordinal (ALWAYS, COMMON, UNCOMMON, RARE, VERY_RARE).
pub const RATES: [i32; 5] = [1, 5, 15, 30, 60];

/// An `ImplingNode`'s own fields.
#[derive(Debug)]
pub struct Imp {
    pub respawn: i32,
    /// `ChanceItem(id, min, max, frequency)`: the frequency's ordinal.
    pub loot: &'static [(i32, i32, i32, usize)],
}

/// A `BNetTypes` constant: its `BNetNode` (or `ImplingNode` when `imp`).
#[derive(Debug)]
pub struct BNet {
    pub name: &'static str,
    pub npcs: &'static [i32],
    pub levels: &'static [i32],
    pub experience: &'static [f64],
    pub graphics: Option<[i32; 2]>,
    /// The reward item (amount 1).
    pub reward: i32,
    pub imp: Option<Imp>,
}
impl BNet {
    pub fn level(&self) -> i32 {
        self.levels[0]
    }
    pub fn jar(&self) -> i32 {
        if self.imp.is_some() {
            IMPLING_JAR
        } else {
            BUTTERFLY_JAR
        }
    }
}

/// `BNetTypes.values()`.
pub const BNET: [BNet; 14] = [
    BNet {
        name: "RUBY_HARVEST",
        npcs: &[5085],
        levels: &[15, 80, 75],
        experience: &[24.0, 300.0, 50.0],
        graphics: Some([913, 917]),
        reward: 10020,
        imp: None,
    },
    BNet {
        name: "SAPPHIRE_GLACIALIS",
        npcs: &[5084, 7499],
        levels: &[25, 85, 80],
        experience: &[34.0, 400.0, 70.0],
        graphics: Some([912, 916]),
        reward: 10018,
        imp: None,
    },
    BNet {
        name: "SNOWRY_KNIGHT",
        npcs: &[5083, 7498],
        levels: &[35, 90, 85],
        experience: &[44.0, 500.0, 100.0],
        graphics: Some([911, 915]),
        reward: 10016,
        imp: None,
    },
    BNet {
        name: "BLACK_WARLOCK",
        npcs: &[5082],
        levels: &[45, 95, 90],
        experience: &[54.0, 650.0, 125.0],
        graphics: Some([910, 914]),
        reward: 10014,
        imp: None,
    },
    BNet {
        name: "BABY_IMPLING",
        npcs: &[1028, 6055],
        levels: &[17],
        experience: &[20.0, 18.0],
        graphics: None,
        reward: 11238,
        imp: Some(Imp {
            respawn: 16,
            loot: &[
                (1755, 1, 1, 1),
                (1734, 1, 1, 1),
                (1733, 1, 1, 1),
                (946, 1, 1, 1),
                (1985, 1, 1, 1),
                (2347, 1, 1, 1),
                (1759, 1, 1, 1),
                (1927, 1, 1, 2),
                (319, 1, 1, 2),
                (2007, 1, 1, 2),
                (2007, 1, 1, 2),
                (1779, 1, 1, 2),
                (7170, 1, 1, 2),
                (401, 1, 1, 2),
                (1438, 1, 1, 2),
                (2355, 1, 1, 3),
                (1607, 1, 1, 3),
                (1743, 1, 1, 3),
                (379, 1, 1, 3),
                (1761, 1, 1, 3),
            ],
        }),
    },
    BNet {
        name: "YOUNG_IMPLING",
        npcs: &[1029, 6056],
        levels: &[22],
        experience: &[22.0, 20.0],
        graphics: None,
        reward: 11240,
        imp: Some(Imp {
            respawn: 16,
            loot: &[
                (1539, 5, 5, 1),
                (1901, 1, 1, 1),
                (7936, 1, 1, 1),
                (361, 1, 1, 1),
                (1523, 1, 1, 1),
                (453, 1, 1, 2),
                (1777, 1, 1, 2),
                (2293, 1, 1, 2),
                (1353, 1, 1, 2),
                (2359, 1, 1, 3),
            ],
        }),
    },
    BNet {
        name: "GOURMET_IMPLING",
        npcs: &[1030, 6057],
        levels: &[28],
        experience: &[24.0, 22.0],
        graphics: None,
        reward: 11242,
        imp: Some(Imp {
            respawn: 16,
            loot: &[
                (365, 1, 1, 1),
                (361, 1, 1, 1),
                (2011, 1, 1, 1),
                (1897, 1, 1, 1),
                (2327, 1, 1, 1),
                (5004, 1, 1, 1),
                (2007, 1, 1, 1),
                (5970, 1, 1, 1),
                (365, 4, 4, 2),
                (3145, 2, 2, 3),
                (7178, 1, 5, 2),
                (5755, 1, 1, 3),
                (386, 3, 3, 2),
                (5406, 1, 1, 3),
                (10136, 1, 1, 3),
                (1883, 1, 1, 2),
            ],
        }),
    },
    BNet {
        name: "EARTH_IMPLING",
        npcs: &[1031, 6058],
        levels: &[36],
        experience: &[27.0, 25.0],
        graphics: None,
        reward: 11244,
        imp: Some(Imp {
            respawn: 16,
            loot: &[
                (6033, 6, 6, 1),
                (1440, 1, 1, 1),
                (5535, 1, 1, 1),
                (557, 32, 32, 1),
                (1442, 1, 1, 1),
                (1784, 4, 4, 2),
                (447, 1, 1, 2),
                (447, 1, 1, 2),
                (1606, 2, 2, 3),
            ],
        }),
    },
    BNet {
        name: "ESSENCE_IMPLING",
        npcs: &[1032, 6059],
        levels: &[42],
        experience: &[29.0, 27.0],
        graphics: None,
        reward: 11246,
        imp: Some(Imp {
            respawn: 16,
            loot: &[
                (7937, 20, 20, 1),
                (555, 30, 30, 1),
                (556, 30, 30, 1),
                (558, 25, 25, 1),
                (559, 28, 28, 1),
                (562, 4, 4, 1),
                (1448, 1, 1, 1),
                (564, 4, 4, 2),
                (565, 7, 7, 3),
                (563, 13, 13, 3),
                (566, 11, 11, 3),
            ],
        }),
    },
    BNet {
        name: "ECLECTIC_IMPLING",
        npcs: &[1033, 6060],
        levels: &[50],
        experience: &[32.0, 30.0],
        graphics: None,
        reward: 11248,
        imp: Some(Imp {
            respawn: 16,
            loot: &[
                (1273, 1, 1, 1),
                (1199, 1, 1, 2),
                (2493, 1, 1, 3),
                (10083, 1, 1, 3),
                (1213, 1, 1, 3),
                (1391, 1, 1, 4),
                (5970, 1, 1, 1),
                (231, 1, 1, 1),
                (556, 30, 57, 1),
                (8779, 4, 4, 1),
                (4527, 1, 1, 2),
                (444, 1, 1, 2),
                (2358, 5, 5, 2),
                (7937, 20, 35, 2),
                (237, 1, 1, 2),
                (450, 10, 10, 3),
                (5760, 2, 2, 3),
                (7208, 1, 1, 3),
                (5321, 3, 3, 3),
                (1601, 1, 1, 4),
            ],
        }),
    },
    BNet {
        name: "NATURE_IMPLING",
        npcs: &[1034, 6061],
        levels: &[58],
        experience: &[36.0, 34.0],
        graphics: None,
        reward: 11250,
        imp: Some(Imp {
            respawn: 16,
            loot: &[
                (5303, 1, 1, 4),
                (270, 2, 2, 4),
                (5295, 1, 1, 3),
                (5304, 1, 1, 3),
                (5298, 5, 5, 2),
                (5299, 1, 1, 2),
                (5297, 1, 1, 2),
                (5974, 1, 1, 2),
                (3000, 1, 1, 2),
                (5285, 1, 1, 2),
                (5286, 1, 1, 2),
                (5100, 1, 1, 1),
                (5104, 1, 1, 1),
                (5281, 1, 1, 1),
                (5294, 1, 1, 1),
                (6016, 1, 1, 1),
                (1513, 1, 1, 1),
                (254, 4, 4, 1),
                (5313, 1, 1, 2),
            ],
        }),
    },
    BNet {
        name: "MAGPIE_IMPLING",
        npcs: &[1035, 6062],
        levels: &[65],
        experience: &[216.0, 44.0],
        graphics: None,
        reward: 11252,
        imp: Some(Imp {
            respawn: 500,
            loot: &[
                (1682, 3, 3, 1),
                (1732, 3, 3, 1),
                (2569, 3, 3, 1),
                (3391, 1, 1, 1),
                (1347, 1, 1, 2),
                (2571, 4, 4, 2),
                (4097, 1, 1, 2),
                (4095, 1, 1, 2),
                (1215, 1, 1, 3),
                (1185, 1, 1, 3),
                (5541, 1, 1, 1),
                (1748, 6, 6, 1),
                (2364, 2, 2, 2),
                (1602, 4, 4, 3),
                (5287, 1, 1, 3),
                (985, 1, 1, 3),
                (987, 1, 1, 3),
                (993, 1, 1, 4),
                (5300, 1, 1, 4),
            ],
        }),
    },
    BNet {
        name: "NINJA_IMPLING",
        npcs: &[6053, 6063],
        levels: &[74],
        experience: &[240.0, 50.0],
        graphics: None,
        reward: 11254,
        imp: Some(Imp {
            respawn: 2000,
            loot: &[
                (4097, 1, 1, 1),
                (1113, 1, 1, 2),
                (3385, 1, 1, 1),
                (1215, 1, 1, 2),
                (811, 70, 70, 2),
                (1333, 1, 1, 2),
                (1347, 1, 1, 2),
                (9342, 2, 2, 2),
                (9194, 4, 4, 3),
                (140, 4, 4, 1),
                (6155, 3, 3, 2),
                (1748, 10, 16, 1),
            ],
        }),
    },
    BNet {
        name: "DRAGON_IMPLING",
        npcs: &[6054, 6064],
        levels: &[83],
        experience: &[300.0, 65.0],
        graphics: None,
        reward: 11256,
        imp: Some(Imp {
            respawn: 3000,
            loot: &[
                (1705, 2, 3, 3),
                (4093, 1, 1, 4),
                (1684, 2, 3, 4),
                (11212, 100, 500, 1),
                (9341, 3, 40, 1),
                (1305, 1, 1, 1),
                (5699, 3, 3, 2),
                (11230, 105, 350, 2),
                (11232, 105, 350, 1),
                (11237, 100, 500, 1),
                (9193, 10, 49, 1),
                (535, 111, 297, 1),
                (5316, 1, 1, 2),
                (537, 52, 99, 2),
                (1616, 3, 6, 2),
                (5300, 6, 6, 3),
                (7219, 5, 15, 3),
            ],
        }),
    },
];
pub const ECLECTIC_IMPLING: usize = 9;
pub const ESSENCE_IMPLING: usize = 8;
pub const BABY_IMPLING: usize = 4;

/// The NPC ids HunterNetPlugin.newInstance puts "option:catch" on, in its
/// order.
pub fn net_plugin_npcs() -> Vec<i32> {
    BNET.iter().flat_map(|t| t.npcs.iter().copied()).collect()
}
/// The item ids HunterItemPlugin.newInstance puts "option:loot" on: the
/// rewards from `BNetTypes.BABY_IMPLING.ordinal() - 1` on.
pub fn item_plugin_loot_ids() -> Vec<i32> {
    BNET[BABY_IMPLING - 1..].iter().map(|t| t.reward).collect()
}
/// ImplingJarListener's `JARS`.
pub fn jar_ids() -> Vec<i32> {
    JARS.iter().map(|j| j.jar).collect()
}

/// `BNetTypes.forNpc`.
pub fn for_npc(id: i32) -> Option<usize> {
    BNET.iter().position(|t| t.npcs.contains(&id))
}
/// `BNetTypes.forItem`.
pub fn for_item(id: i32) -> Option<usize> {
    BNET.iter().position(|t| t.reward == id)
}

/// `WeightBasedTable.insert*Clue`'s level.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Clue {
    Easy,
    Medium,
    Hard,
}
/// An `ImplingLoot` constant: the jar and its table's entries in
/// `WeightBasedTable.create` order, then the clue slot.
#[derive(Debug)]
pub struct Jar {
    pub name: &'static str,
    pub jar: i32,
    pub items: &'static [(i32, i32, i32, f64)],
    pub clue: Clue,
    pub clue_weight: f64,
}
/// `ImplingLoot.values()`.
pub const JARS: [Jar; 10] = [
    Jar {
        name: "BABY_IMPLING",
        jar: 11238,
        items: &[
            (1755, 1, 1, 10.0),
            (1734, 1, 1, 10.0),
            (1733, 1, 1, 10.0),
            (946, 1, 1, 10.0),
            (1985, 1, 1, 10.0),
            (2347, 1, 1, 10.0),
            (1759, 1, 1, 10.0),
            (319, 1, 1, 10.0),
            (0, 1, 1, 10.0),
            (2007, 1, 1, 1.0),
            (1779, 1, 1, 1.0),
            (7170, 1, 1, 1.0),
            (401, 1, 1, 1.0),
            (1438, 1, 1, 1.0),
            (2355, 1, 1, 1.0),
            (1607, 1, 1, 1.0),
            (1743, 1, 1, 1.0),
            (379, 1, 1, 1.0),
        ],
        clue: Clue::Easy,
        clue_weight: 1.0,
    },
    Jar {
        name: "YOUNG_IMPLING",
        jar: 11240,
        items: &[
            (1539, 5, 5, 10.0),
            (1523, 1, 1, 10.0),
            (7936, 1, 1, 10.0),
            (361, 1, 1, 10.0),
            (1901, 1, 1, 10.0),
            (1353, 1, 1, 10.0),
            (2293, 1, 1, 10.0),
            (453, 1, 1, 10.0),
            (1777, 1, 1, 10.0),
            (231, 1, 1, 1.0),
            (1761, 1, 1, 1.0),
            (1097, 1, 1, 1.0),
            (1157, 1, 1, 1.0),
            (8778, 1, 1, 1.0),
            (133, 1, 1, 1.0),
            (2359, 1, 1, 1.0),
            (855, 1, 1, 1.0),
            (7178, 1, 1, 1.0),
            (247, 1, 1, 1.0),
        ],
        clue: Clue::Easy,
        clue_weight: 2.0,
    },
    Jar {
        name: "GOURMET_IMPLING",
        jar: 11242,
        items: &[
            (361, 1, 1, 20.0),
            (365, 1, 1, 10.0),
            (2011, 1, 1, 10.0),
            (2327, 1, 1, 10.0),
            (1897, 1, 1, 10.0),
            (5004, 1, 1, 10.0),
            (2007, 1, 1, 10.0),
            (5970, 1, 1, 10.0),
            (1883, 1, 1, 1.0),
            (380, 4, 4, 1.0),
            (386, 3, 3, 1.0),
            (7188, 1, 1, 1.0),
            (5833, 1, 1, 1.0),
            (10137, 5, 5, 1.0),
            (7179, 6, 6, 1.0),
            (374, 3, 3, 1.0),
            (5406, 1, 1, 1.0),
            (3145, 2, 2, 1.0),
        ],
        clue: Clue::Easy,
        clue_weight: 4.0,
    },
    Jar {
        name: "EARTH_IMPLING",
        jar: 11244,
        items: &[
            (1442, 1, 1, 10.0),
            (1440, 1, 1, 10.0),
            (5535, 1, 1, 10.0),
            (557, 32, 32, 10.0),
            (447, 1, 1, 10.0),
            (1784, 4, 4, 10.0),
            (237, 1, 1, 10.0),
            (6033, 6, 6, 10.0),
            (444, 1, 1, 10.0),
            (2353, 1, 1, 1.0),
            (1273, 1, 1, 1.0),
            (5311, 2, 2, 1.0),
            (5104, 2, 2, 1.0),
            (6035, 2, 2, 1.0),
            (448, 3, 3, 1.0),
            (5294, 2, 2, 1.0),
            (454, 6, 6, 1.0),
            (1606, 2, 2, 1.0),
            (1603, 1, 1, 1.0),
        ],
        clue: Clue::Medium,
        clue_weight: 1.0,
    },
    Jar {
        name: "ESSENCE_IMPLING",
        jar: 11246,
        items: &[
            (7937, 20, 20, 10.0),
            (555, 30, 30, 10.0),
            (556, 30, 30, 10.0),
            (554, 50, 50, 10.0),
            (558, 25, 25, 10.0),
            (559, 28, 28, 10.0),
            (562, 4, 4, 10.0),
            (564, 4, 4, 10.0),
            (1448, 1, 1, 10.0),
            (7937, 35, 35, 1.0),
            (4699, 4, 4, 1.0),
            (4698, 4, 4, 1.0),
            (4697, 4, 4, 1.0),
            (4694, 4, 4, 1.0),
            (560, 13, 13, 1.0),
            (563, 13, 13, 1.0),
            (565, 7, 7, 1.0),
            (566, 11, 11, 1.0),
            (561, 13, 13, 1.0),
        ],
        clue: Clue::Medium,
        clue_weight: 2.0,
    },
    Jar {
        name: "ECLECTIC_IMPLING",
        jar: 11248,
        items: &[
            (1273, 1, 1, 10.0),
            (5970, 1, 1, 10.0),
            (231, 1, 1, 10.0),
            (556, 30, 58, 10.0),
            (8779, 4, 4, 10.0),
            (4527, 1, 1, 10.0),
            (444, 1, 1, 10.0),
            (2358, 5, 5, 10.0),
            (237, 1, 1, 10.0),
            (1199, 1, 1, 1.0),
            (2493, 1, 1, 1.0),
            (10083, 1, 1, 1.0),
            (1213, 1, 1, 1.0),
            (1391, 1, 1, 1.0),
            (450, 10, 10, 1.0),
            (5842, 2, 2, 1.0),
            (7208, 1, 1, 1.0),
            (5321, 3, 3, 1.0),
            (1601, 1, 1, 1.0),
        ],
        clue: Clue::Medium,
        clue_weight: 4.0,
    },
    Jar {
        name: "NATURE_IMPLING",
        jar: 11250,
        items: &[
            (5100, 1, 1, 10.0),
            (5104, 1, 1, 10.0),
            (5281, 1, 1, 10.0),
            (5294, 1, 1, 10.0),
            (6016, 1, 1, 10.0),
            (1513, 1, 1, 10.0),
            (254, 4, 4, 10.0),
            (5974, 1, 1, 10.0),
            (5297, 1, 1, 10.0),
            (5286, 1, 1, 1.0),
            (5285, 1, 1, 1.0),
            (3000, 1, 1, 1.0),
            (5299, 1, 1, 1.0),
            (5298, 5, 5, 1.0),
            (5313, 1, 1, 1.0),
            (5304, 1, 1, 1.0),
            (5295, 1, 1, 1.0),
            (270, 2, 2, 1.0),
            (5303, 1, 1, 1.0),
        ],
        clue: Clue::Hard,
        clue_weight: 1.0,
    },
    Jar {
        name: "MAGPIE_IMPLING",
        jar: 11252,
        items: &[
            (1748, 6, 6, 10.0),
            (1701, 3, 3, 5.0),
            (1732, 3, 3, 5.0),
            (2569, 3, 3, 5.0),
            (3391, 1, 1, 5.0),
            (4097, 1, 1, 5.0),
            (4095, 1, 1, 5.0),
            (1347, 1, 1, 5.0),
            (2571, 4, 4, 5.0),
            (1185, 1, 1, 5.0),
            (1215, 1, 1, 5.0),
            (5541, 1, 1, 5.0),
            (2364, 2, 2, 5.0),
            (1602, 4, 4, 5.0),
            (5287, 1, 1, 5.0),
            (987, 1, 1, 5.0),
            (985, 1, 1, 5.0),
            (5300, 1, 1, 5.0),
            (993, 1, 1, 5.0),
        ],
        clue: Clue::Hard,
        clue_weight: 2.0,
    },
    Jar {
        name: "NINJA_IMPLING",
        jar: 11254,
        items: &[
            (6328, 1, 1, 1.65),
            (3385, 1, 1, 1.65),
            (4098, 1, 1, 1.65),
            (1113, 1, 1, 1.65),
            (4095, 1, 1, 1.65),
            (6313, 1, 1, 1.65),
            (3101, 1, 1, 1.65),
            (1333, 1, 1, 1.65),
            (5680, 1, 1, 1.65),
            (892, 70, 70, 1.65),
            (811, 70, 70, 1.65),
            (868, 40, 40, 1.65),
            (805, 50, 50, 1.65),
            (9342, 2, 2, 1.65),
            (9194, 4, 4, 1.65),
            (1748, 10, 10, 1.65),
            (140, 4, 4, 1.65),
            (5938, 4, 4, 1.65),
            (6156, 3, 3, 1.65),
        ],
        clue: Clue::Hard,
        clue_weight: 1.0,
    },
    Jar {
        name: "DRAGON_IMPLING",
        jar: 11256,
        items: &[
            (9193, 10, 30, 2.0),
            (9193, 36, 36, 2.0),
            (4093, 1, 1, 2.0),
            (1705, 3, 3, 2.0),
            (1703, 2, 2, 2.0),
            (11212, 100, 250, 2.0),
            (9341, 10, 40, 2.0),
            (1305, 1, 1, 2.0),
            (5699, 3, 3, 2.0),
            (11230, 100, 250, 2.0),
            (1616, 3, 3, 2.0),
            (11232, 100, 350, 2.0),
            (11237, 100, 350, 2.0),
            (535, 100, 300, 2.0),
            (537, 50, 100, 2.0),
            (5316, 1, 1, 2.0),
            (5300, 6, 6, 2.0),
            (7219, 15, 15, 2.0),
        ],
        clue: Clue::Hard,
        clue_weight: 1.0,
    },
];
/// `ImplingLoot.forId`.
pub fn jar_for_id(id: i32) -> Option<usize> {
    JARS.iter().position(|j| j.jar == id)
}

/// HunterItemPlugin's `ReleaseType`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Release {
    Traps,
    Butterfly,
}
pub const RELEASE_TRAPS: [i32; 7] = [10033, 10034, 10092, 10146, 10147, 10148, 10149];
pub const RELEASE_BUTTERFLY: [i32; 4] = [10020, 10018, 10016, 10014];
/// `ReleaseType.forId`.
pub fn release_for_id(id: i32) -> Option<Release> {
    if RELEASE_TRAPS.contains(&id) {
        Some(Release::Traps)
    } else if RELEASE_BUTTERFLY.contains(&id) {
        Some(Release::Butterfly)
    } else {
        None
    }
}

/// The calls the netting, the release, the jar loot and their pulse make
/// outside these classes.
pub trait Host {
    type Player: Clone;
    type Npc: Clone;
    /// `GameWorld.getTicks()`.
    fn ticks(&mut self) -> Result<i32>;
    /// `RandomFunction.random(int)` (its `RANDOM` draw).
    fn random(&mut self, max: i32) -> Result<i32>;
    /// `new Random().nextInt(bound)`: an unseeded generator.
    fn unseeded_next_int(&mut self, bound: i32) -> Result<i32>;
    /// `Collections.shuffle(list)` of `len` entries: the new order, as
    /// indices into the old.
    fn shuffle(&mut self, len: usize) -> Result<Vec<usize>>;
    fn level(&mut self, p: &Self::Player, skill: i32) -> Result<i32>;
    fn add_experience(&mut self, p: &Self::Player, skill: i32, xp: f64) -> Result<()>;
    /// `sendMessage` and `getPacketDispatch().sendMessage`.
    fn message(&mut self, p: &Self::Player, text: &str) -> Result<()>;
    /// `getEquipment().get(slot)`'s item id.
    fn equipment_slot(&mut self, p: &Self::Player, slot: i32) -> Result<Option<i32>>;
    /// `getEquipment().contains(id, 1)`.
    fn equipped(&mut self, p: &Self::Player, id: i32) -> Result<bool>;
    /// `getInventory().containsItem(new Item(id, amount))`.
    fn contains(&mut self, p: &Self::Player, id: i32, amount: i32) -> Result<bool>;
    fn free_slots(&mut self, p: &Self::Player) -> Result<i32>;
    fn remove_item(&mut self, p: &Self::Player, id: i32, amount: i32) -> Result<bool>;
    /// `getInventory().add(item)`.
    fn add_item(&mut self, p: &Self::Player, id: i32, amount: i32) -> Result<()>;
    /// `getInventory().add(item, player)`: what does not fit is dropped.
    fn add_or_drop_inventory(&mut self, p: &Self::Player, id: i32, amount: i32) -> Result<()>;
    /// ContentAPI `removeItem(player, item, Container.INVENTORY)`.
    fn remove_item_api(&mut self, p: &Self::Player, id: i32, amount: i32) -> Result<bool>;
    /// ContentAPI `addItemOrDrop(player, id, amount)`.
    fn add_item_or_drop(&mut self, p: &Self::Player, id: i32, amount: i32) -> Result<()>;
    fn item_name(&mut self, id: i32) -> Result<String>;
    fn npc_name(&mut self, id: i32) -> Result<String>;
    /// `player.animate(new Animation(id))` (MID priority).
    fn animate(&mut self, p: &Self::Player, id: i32) -> Result<()>;
    fn graphics(&mut self, p: &Self::Player, id: i32) -> Result<()>;
    /// `playAudio(player, id)`.
    fn audio(&mut self, p: &Self::Player, id: i32) -> Result<()>;
    fn lock(&mut self, p: &Self::Player, ticks: i32) -> Result<()>;
    fn in_zone(&mut self, p: &Self::Player, name: &str) -> Result<bool>;
    /// `AnimationDefinition.forId(id).getDurationTicks()`.
    fn animation_duration(&mut self, id: i32) -> Result<i32>;
    /// `player.getPulseManager().run(pulse)`: the manager's own steps, then
    /// `pulse.start()` (the host calls [`BNetPulse::start`]).
    fn run_pulse(&mut self, p: &Self::Player, pulse: BNetPulse<Self::Npc>) -> Result<()>;
    fn npc_invisible(&mut self, n: &Self::Npc) -> Result<bool>;
    /// `npc.isActive()` (Pulse.hasInactiveNode).
    fn npc_active(&mut self, n: &Self::Npc) -> Result<bool>;
    /// `DeathTask.isDead(npc)`.
    fn npc_dead(&mut self, n: &Self::Npc) -> Result<bool>;
    /// `npc.getAttribute(key, default)` of an Integer.
    fn npc_attribute(&mut self, n: &Self::Npc, key: &str, default: i32) -> Result<i32>;
    fn npc_set_attribute(&mut self, n: &Self::Npc, key: &str, value: i32) -> Result<()>;
    fn npc_finalize_death(&mut self, n: &Self::Npc, killer: &Self::Player) -> Result<()>;
    fn npc_move_step(&mut self, n: &Self::Npc) -> Result<()>;
    /// TreasureTrailManager.getInstance(player).hasClue().
    fn has_clue(&mut self, p: &Self::Player) -> Result<bool>;
    /// `table.excluding(*CLUE_SCROLL_SLOTS)` of the jar's table.
    fn exclude_clues(&mut self, jar: usize) -> Result<()>;
    /// `roll()` of the jar's table (`excluded`: the table `exclude_clues`
    /// made): the rolled items.
    fn roll(&mut self, jar: usize, excluded: bool) -> Result<Vec<(i32, i32)>>;
}

/// `StringUtils.isPlusN`.
pub fn is_plus_n(word: &str) -> bool {
    let s: Vec<char> = lowercase_root(word).chars().collect();
    match s.first() {
        None => false,
        Some('a' | 'e' | 'i' | 'o' | 'u') => true,
        Some('h') => s.len() > 1 && s[1] != 'e',
        Some(_) => false,
    }
}

/// `BNetNode.hasNet`.
fn has_net<H: Host>(h: &mut H, p: &H::Player) -> Result<bool> {
    Ok(h.equipped(p, NET)? || h.equipped(p, MAGIC_NET)?)
}
/// `BNetNode.hasWeapon`.
fn has_weapon<H: Host>(h: &mut H, p: &H::Player) -> Result<bool> {
    let item = h.equipment_slot(p, SLOT_WEAPON)?;
    Ok(matches!(item, Some(id) if id != NET && id != MAGIC_NET))
}
/// `BNetNode.isBareHand` (`ImplingNode`: never).
fn is_bare_hand<H: Host>(h: &mut H, p: &H::Player, t: &BNet) -> Result<bool> {
    if t.imp.is_some() {
        return Ok(false);
    }
    Ok(
        !has_net(h, p)?
            && h.level(p, HUNTER)? >= t.levels[1]
            && h.level(p, AGILITY)? >= t.levels[2],
    )
}
/// `getExperience(player)` (`ImplingNode`: the Puro Puro experience there).
fn experience<H: Host>(h: &mut H, p: &H::Player, t: &BNet) -> Result<f64> {
    if t.imp.is_some() && h.in_zone(p, PURO_PURO)? {
        return Ok(t.experience[1]);
    }
    Ok(t.experience[0])
}

/// `BNetNode.reward(player, npc)`.
fn reward<H: Host>(h: &mut H, p: &H::Player, t: &BNet) -> Result<()> {
    if !is_bare_hand(h, p, t)? {
        if h.remove_item(p, t.jar(), 1)? {
            h.add_item(p, t.reward, 1)?;
            let xp = experience(h, p, t)?;
            h.add_experience(p, HUNTER, xp)?;
        }
    } else {
        let graphics = t.graphics.ok_or(Error::Null)?;
        h.graphics(p, graphics[0])?;
        h.add_experience(p, HUNTER, t.experience[1])?;
        h.add_experience(p, AGILITY, t.experience[2])?;
    }
    Ok(())
}

/// `message(player, type, success)` of the node.
fn node_message<H: Host>(
    h: &mut H,
    p: &H::Player,
    t: &BNet,
    kind: i32,
    success: bool,
) -> Result<()> {
    if !success || kind != 1 {
        return Ok(());
    }
    if t.imp.is_some() {
        return h.message(
            p,
            "You manage to catch the impling and squeeze it into a jar.",
        );
    }
    h.message(p, "You manage to catch the butterfly.")?;
    if is_bare_hand(h, p, t)? {
        let name = lowercase_root(&h.npc_name(t.npcs[0])?);
        h.message(p, &format!("You release the {name} butterfly."))?;
    }
    Ok(())
}

/// What a thrown exception does inside `Pulse.update`: stop and drop.
fn thrown(e: &Error) -> bool {
    !matches!(e, Error::Binding(_))
}

/// A `BNetPulse` (`SkillPulse<NPC>` over `Pulse(1, player, npc)`).
#[derive(Clone, Debug)]
pub struct BNetPulse<N> {
    pub npc: N,
    /// The `BNetTypes` ordinal of its node.
    pub kind: usize,
    pub success: bool,
    pub ticks: i32,
    pub running: bool,
    pub ticks_passed: i32,
}

impl<N: Clone> BNetPulse<N> {
    /// `new BNetPulse(player, node, type)`: the constructor's
    /// `super.stop()` leaves it stopped.
    pub fn new(npc: N, kind: usize) -> Self {
        Self {
            npc,
            kind,
            success: false,
            ticks: 0,
            running: false,
            ticks_passed: 0,
        }
    }
    fn node(&self) -> &'static BNet {
        &BNET[self.kind]
    }

    /// `checkRequirements()`.
    pub fn check<H: Host<Npc = N>>(&mut self, h: &mut H, p: &H::Player) -> Result<bool> {
        let t = self.node();
        if h.level(p, HUNTER)? < t.level() {
            h.message(
                p,
                &format!(
                    "You need a Hunter level of at least {} in order to do that.",
                    t.level()
                ),
            )?;
            return Ok(false);
        }
        if has_weapon(h, p)? {
            h.message(p, "Your hands need to be free.")?;
            return Ok(false);
        } else if !has_net(h, p)? {
            let what = if t.imp.is_some() {
                "implings"
            } else {
                "butterflies"
            };
            h.message(
                p,
                &format!("You need to be wielding a butterfly net to catch {what}."),
            )?;
            return Ok(false);
        } else if !h.contains(p, t.jar(), 1)? {
            let n = if is_plus_n(&h.item_name(t.jar())?) {
                "n"
            } else {
                ""
            };
            let name = lowercase_root(&h.item_name(t.jar())?);
            h.message(p, &format!("You need to have a{n} {name}."))?;
            return Ok(false);
        }
        let npc = self.npc.clone();
        if h.npc_invisible(&npc)? || h.npc_dead(&npc)? {
            return Ok(false);
        }
        Ok(true)
    }

    /// `SkillPulse.start()`.
    pub fn start<H: Host<Npc = N>>(&mut self, h: &mut H, p: &H::Player) -> Result<()> {
        if self.check(h, p)? {
            self.running = true;
            self.message(h, p, 0)?;
        }
        Ok(())
    }

    /// `BNetPulse.message(type)`.
    fn message<H: Host<Npc = N>>(&mut self, h: &mut H, p: &H::Player, kind: i32) -> Result<()> {
        if kind == 0 {
            let now = h.ticks()?;
            let duration = h.animation_duration(NET_ANIMATION)?;
            let npc = self.npc.clone();
            h.npc_set_attribute(&npc, "looting", now.wrapping_add(duration).wrapping_add(1))?;
            let duration = h.animation_duration(NET_ANIMATION)?;
            h.lock(p, duration)?;
        }
        node_message(h, p, self.node(), kind, self.success)
    }

    /// `SkillPulse.stop()` (no animation reset), then `message(1)`.
    pub fn stop<H: Host<Npc = N>>(&mut self, h: &mut H, p: &H::Player) -> Result<()> {
        self.running = false;
        self.message(h, p, 1)
    }

    /// `Pulse.update()`: whether the pulse is done. Of its checked nodes the
    /// player is active while the host runs it.
    pub fn update<H: Host<Npc = N>>(&mut self, h: &mut H, p: &H::Player) -> Result<bool> {
        let npc = self.npc.clone();
        if !h.npc_active(&npc)? {
            self.stop(h, p)?;
            return Ok(true);
        }
        if !self.running {
            return Ok(true);
        }
        self.ticks_passed += 1;
        if self.ticks_passed < 1 {
            return Ok(false);
        }
        self.ticks_passed = 0;
        match self.pulse(h, p) {
            Ok(true) => {
                self.stop(h, p)?;
                Ok(true)
            }
            Ok(false) => Ok(!self.running),
            Err(e) if thrown(&e) => {
                self.stop(h, p)?;
                Ok(true)
            }
            Err(e) => Err(e),
        }
    }

    /// `SkillPulse.pulse()`.
    fn pulse<H: Host<Npc = N>>(&mut self, h: &mut H, p: &H::Player) -> Result<bool> {
        if !self.check(h, p)? {
            return Ok(true);
        }
        // animate().
        if self.ticks < 1 {
            h.animate(p, NET_ANIMATION)?;
            h.audio(p, NET_SOUND)?;
        }
        // reward().
        let npc = self.npc.clone();
        if h.npc_invisible(&npc)? || h.npc_dead(&npc)? {
            return Ok(true);
        }
        self.ticks = self.ticks.wrapping_add(1);
        if self.ticks % 2 != 0 {
            return Ok(false);
        }
        if h.npc_attribute(&npc, "dead", 0)? > h.ticks()? {
            h.message(p, "Ooops! It's gone.")?;
            return Ok(true);
        }
        self.success = self.successful(h, p)?;
        if self.success {
            h.npc_finalize_death(&npc, p)?;
            reward(h, p, self.node())?;
            let now = h.ticks()?;
            h.npc_set_attribute(&npc, "dead", now.wrapping_add(10))?;
            if self.kind == ECLECTIC_IMPLING || self.kind == ESSENCE_IMPLING {
                // updateLumbridgeImplingTask: the diary update is commented out.
                h.in_zone(p, PURO_PURO)?;
            }
        } else {
            h.npc_move_step(&npc)?;
        }
        Ok(true)
    }

    /// `isSuccessful()`.
    fn successful<H: Host<Npc = N>>(&mut self, h: &mut H, p: &H::Player) -> Result<bool> {
        let mut hunting = h.level(p, HUNTER)?;
        let level = self.node().level();
        if has_net(h, p)? {
            if h.equipment_slot(p, SLOT_WEAPON)? == Some(MAGIC_NET) {
                hunting = hunting.wrapping_add(5);
            }
        } else {
            // `huntingLevel *= 0.5`.
            hunting = (f64::from(hunting) * 0.5) as i32;
        }
        let current = h.random(hunting)?.wrapping_add(1);
        let ratio = f64::from(current)
            / f64::from(h.unseeded_next_int(level.wrapping_add(5))?.wrapping_add(1));
        Ok(java_round(ratio * f64::from(hunting)) >= i64::from(level))
    }
}

/// `Math.round(double)`.
pub fn java_round(v: f64) -> i64 {
    if v.is_nan() {
        return 0;
    }
    (v + 0.5).floor() as i64
}

/// HunterNetPlugin.handle(player, npc, "catch").
pub fn catch_npc<H: Host>(h: &mut H, p: &H::Player, npc: &H::Npc, npc_id: i32) -> Result<bool> {
    let Some(kind) = for_npc(npc_id) else {
        h.message(
            p,
            "There seems to be something wrong with this catch option.",
        )?;
        h.message(p, "Please submit a detailed bug report on gitlab.")?;
        return Ok(true);
    };
    // BNetTypes.handle: the pulse manager runs a new BNetPulse.
    h.run_pulse(p, BNetPulse::new(npc.clone(), kind))?;
    Ok(true)
}

/// HunterItemPlugin.handle(player, item, option) (`amount`: the item's).
pub fn item_option<H: Host>(
    h: &mut H,
    p: &H::Player,
    id: i32,
    amount: i32,
    option: &str,
) -> Result<bool> {
    match option {
        "release" => match release_for_id(id) {
            Some(Release::Traps) => {
                let multiple = amount > 1;
                h.remove_item(p, id, amount)?;
                let name = lowercase_root(&h.item_name(id)?);
                h.message(
                    p,
                    &format!(
                        "You release the {name}{} and {} bound{} away.",
                        if multiple { "s" } else { "" },
                        if multiple { "they" } else { "it" },
                        if !multiple { "s" } else { "" }
                    ),
                )?;
            }
            Some(Release::Butterfly) => {
                let node = for_item(id).map(|i| &BNET[i]);
                if h.remove_item(p, id, amount)? {
                    h.animate(p, RELEASE_ANIMATION)?;
                    h.add_item(p, BUTTERFLY_JAR, 1)?;
                    let graphics = node.ok_or(Error::Null)?.graphics.ok_or(Error::Null)?;
                    h.graphics(p, graphics[1])?;
                }
            }
            None => {}
        },
        "loot" => {
            // `((ImplingNode) BNetTypes.forItem(item)).loot(player, item)`.
            let node = for_item(id).map(|i| &BNET[i]);
            match node {
                None => return Err(Error::Null),
                Some(t) if t.imp.is_none() => return Err(Error::Cast),
                Some(t) => loot(h, p, t, id, amount)?,
            }
        }
        _ => {}
    }
    Ok(true)
}

/// `ImplingNode.loot(player, item)`.
fn loot<H: Host>(h: &mut H, p: &H::Player, t: &BNet, id: i32, amount: i32) -> Result<()> {
    h.lock(p, 1)?;
    if h.free_slots(p)? < 1 {
        h.message(p, "You don't have enough inventory space.")?;
        return Ok(());
    }
    let imp = t.imp.as_ref().ok_or(Error::Cast)?;
    // RandomFunction.getChanceItem(getLoot()).getRandomItem().
    let total: f64 = imp.loot.iter().map(|l| f64::from(RATES[l.3])).sum();
    let random = h.random(total as i32)?;
    let order = h.shuffle(imp.loot.len())?;
    let mut sub_total = 0.0;
    let mut chosen = None;
    for i in order {
        let entry = imp.loot.get(i).ok_or(Error::Index)?;
        sub_total += f64::from(RATES[entry.3]);
        if f64::from(random) < sub_total {
            chosen = Some(*entry);
            break;
        }
    }
    let (item, min, max, _) = chosen.ok_or(Error::Null)?;
    let reward_amount = if min == max {
        min
    } else {
        // RandomFunction.random(a, b).
        let n = max.wrapping_sub(min).wrapping_abs();
        min.min(max)
            .wrapping_add(if n == 0 { 0 } else { h.random(n)? })
    };
    if h.remove_item(p, id, amount)? {
        if broken(h, p, t)? {
            h.message(
                p,
                "You break the jar as you try and open it. You throw the shattered remains away.",
            )?;
        } else {
            h.add_item(p, IMPLING_JAR, 1)?;
        }
        h.add_or_drop_inventory(p, item, reward_amount)?;
    }
    Ok(())
}

/// `ImplingNode.isBroken(player)`.
fn broken<H: Host>(h: &mut H, p: &H::Player, t: &BNet) -> Result<bool> {
    let strength = h.level(p, STRENGTH)?;
    // `strengthLevel /= 0.5`.
    let strength = (f64::from(strength) / 0.5) as i32;
    let level = t.level();
    let current = h.random(strength)?.wrapping_add(1);
    let ratio =
        f64::from(current) / f64::from(h.unseeded_next_int(level.wrapping_add(5))?.wrapping_add(1));
    Ok(java_round(ratio * f64::from(strength)) < i64::from(level))
}

/// ImplingJarListener's `on(JARS, ITEM, "loot")` handler.
pub fn jar_loot<H: Host>(h: &mut H, p: &H::Player, id: i32, amount: i32) -> Result<bool> {
    let Some(jar) = jar_for_id(id) else {
        return Ok(false);
    };
    let excluded = h.has_clue(p)?;
    if excluded {
        h.exclude_clues(jar)?;
    }
    let rolled = h.roll(jar, excluded)?;
    let Some(&(loot, loot_amount)) = rolled.first() else {
        return Ok(false);
    };
    if h.remove_item_api(p, id, amount)? {
        h.add_item_or_drop(p, loot, loot_amount)?;
        h.add_item_or_drop(p, IMPLING_JAR, 1)?;
    }
    Ok(true)
}
