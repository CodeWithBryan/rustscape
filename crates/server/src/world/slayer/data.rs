//! The data of the slayer content: `Tasks` (93 constants, ORDINAL BOUND:
//! the save file stores ordinals) and `Master` (six constants), generated
//! from the pinned `content/global/skill/slayer/Tasks.java` and
//! `Master.java`. `NPCs.KILLERWATT_3201`/`_3202` are the ids their names end
//! with; the commented-out master tasks stay out, as in the source.

/// A `Tasks` constant, by ordinal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Task(pub u8);

impl Task {
    pub const ABERRANT_SPECTRES: Task = Task(0);
    pub const ABYSSAL_DEMONS: Task = Task(1);
    pub const ANKOU: Task = Task(2);
    pub const BANSHEE: Task = Task(3);
    pub const BASILISKS: Task = Task(4);
    pub const BATS: Task = Task(5);
    pub const BEARS: Task = Task(6);
    pub const BIRDS: Task = Task(7);
    pub const BLACK_DEMONS: Task = Task(8);
    pub const BLACK_DRAGONS: Task = Task(9);
    pub const BLOODVELDS: Task = Task(10);
    pub const BLUE_DRAGONS: Task = Task(11);
    pub const BRINE_RATS: Task = Task(12);
    pub const BRONZE_DRAGONS: Task = Task(13);
    pub const CATABLEPONS: Task = Task(14);
    pub const CAVE_BUG: Task = Task(15);
    pub const CAVE_CRAWLERS: Task = Task(16);
    pub const CAVE_HORRORS: Task = Task(17);
    pub const CAVE_SLIMES: Task = Task(18);
    pub const COCKATRICES: Task = Task(19);
    pub const COWS: Task = Task(20);
    pub const CRAWLING_HAND: Task = Task(21);
    pub const CROCODILES: Task = Task(22);
    pub const DAGANNOTHS: Task = Task(23);
    pub const DARK_BEASTS: Task = Task(24);
    pub const DESERT_LIZARDS: Task = Task(25);
    pub const DOG: Task = Task(26);
    pub const DUST_DEVILS: Task = Task(27);
    pub const DWARF: Task = Task(28);
    pub const EARTH_WARRIORS: Task = Task(29);
    pub const ELVES: Task = Task(30);
    pub const FEVER_SPIDER: Task = Task(31);
    pub const FIRE_GIANTS: Task = Task(32);
    pub const FLESH_CRAWLERS: Task = Task(33);
    pub const GARGOYLES: Task = Task(34);
    pub const GHOSTS: Task = Task(35);
    pub const GHOULS: Task = Task(36);
    pub const GOBLINS: Task = Task(37);
    pub const GORAKS: Task = Task(38);
    pub const GREATER_DEMONS: Task = Task(39);
    pub const GREEN_DRAGONS: Task = Task(40);
    pub const HARPIE_BUG_SWARMS: Task = Task(41);
    pub const HELLHOUNDS: Task = Task(42);
    pub const HILL_GIANTS: Task = Task(43);
    pub const HOBGOBLINS: Task = Task(44);
    pub const ICE_FIENDS: Task = Task(45);
    pub const ICE_GIANTS: Task = Task(46);
    pub const ICE_WARRIOR: Task = Task(47);
    pub const INFERNAL_MAGES: Task = Task(48);
    pub const IRON_DRAGONS: Task = Task(49);
    pub const JELLIES: Task = Task(50);
    pub const JUNGLE_HORRORS: Task = Task(51);
    pub const KALPHITES: Task = Task(52);
    pub const KILLERWATTS: Task = Task(53);
    pub const KURASKS: Task = Task(54);
    pub const LESSER_DEMONS: Task = Task(55);
    pub const MINOTAURS: Task = Task(56);
    pub const MITHRIL_DRAGONS: Task = Task(57);
    pub const MOGRES: Task = Task(58);
    pub const MOLANISKS: Task = Task(59);
    pub const MONKEYS: Task = Task(60);
    pub const MOSS_GIANTS: Task = Task(61);
    pub const MUTATED_ZYGOMITES: Task = Task(62);
    pub const NECHRYAELS: Task = Task(63);
    pub const OGRES: Task = Task(64);
    pub const OTHERWORDLY_BEING: Task = Task(65);
    pub const PYREFIENDS: Task = Task(66);
    pub const RED_DRAGONS: Task = Task(67);
    pub const ROCK_SLUGS: Task = Task(68);
    pub const SCABARITES: Task = Task(69);
    pub const SCORPIONS: Task = Task(70);
    pub const SEA_SNAKES: Task = Task(71);
    pub const SHADE: Task = Task(72);
    pub const SHADOW_WARRIORS: Task = Task(73);
    pub const SKELETAL_WYVERN: Task = Task(74);
    pub const SKELETONS: Task = Task(75);
    pub const SPIDERS: Task = Task(76);
    pub const SPIRTUAL_MAGES: Task = Task(77);
    pub const SPIRTUAL_RANGERS: Task = Task(78);
    pub const SPIRTUAL_WARRIORS: Task = Task(79);
    pub const STEEL_DRAGONS: Task = Task(80);
    pub const SUQAHS: Task = Task(81);
    pub const TERROR_DOGS: Task = Task(82);
    pub const TROLLS: Task = Task(83);
    pub const TUROTHS: Task = Task(84);
    pub const VAMPIRES: Task = Task(85);
    pub const WALL_BEASTS: Task = Task(86);
    pub const WARPED_TERROR_BIRD: Task = Task(87);
    pub const WARPED_TORTOISE: Task = Task(88);
    pub const WATERFIENDS: Task = Task(89);
    pub const WEREWOLVES: Task = Task(90);
    pub const WOLVES: Task = Task(91);
    pub const ZOMBIES: Task = Task(92);

    /// `Tasks.values()[ordinal]`: `None` is Java's index failure.
    pub fn from_ordinal(ordinal: i32) -> Option<Self> {
        (0..TASKS.len() as i32)
            .contains(&ordinal)
            .then_some(Self(ordinal as u8))
    }
    pub fn ordinal(self) -> i32 {
        self.0 as i32
    }
    pub fn row(self) -> &'static TaskRow {
        &TASKS[self.0 as usize]
    }
    pub fn name(self) -> &'static str {
        self.row().name
    }
    /// `Tasks.valueOf(name)`.
    pub fn by_name(name: &str) -> Option<Self> {
        TASKS
            .iter()
            .position(|row| row.name == name)
            .map(|at| Self(at as u8))
    }
    /// `Tasks.forId(id)`: the first constant listing the id
    /// (`taskMap.putIfAbsent` in declaration order).
    pub fn for_id(id: i32) -> Option<Self> {
        TASKS
            .iter()
            .position(|row| row.ids.contains(&id))
            .map(|at| Self(at as u8))
    }
}

/// One `Tasks` constant's fields.
#[derive(Debug)]
pub struct TaskRow {
    pub name: &'static str,
    /// `combatCheck`.
    pub combat_check: i32,
    /// `ids` (`getNpcs()`).
    pub ids: &'static [i32],
    /// `info` (`getTip()`).
    pub info: &'static [&'static str],
    /// `levelReq`.
    pub level_req: i32,
    pub undead: bool,
    pub dragon: bool,
    /// `questReq`: the `Quests` constant's name.
    pub quest: Option<&'static str>,
}

/// A `Master` constant, by ordinal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Master(pub u8);

impl Master {
    pub const TURAEL: Master = Master(0);
    pub const MAZCHNA: Master = Master(1);
    pub const VANNAKA: Master = Master(2);
    pub const CHAELDAR: Master = Master(3);
    pub const SUMONA: Master = Master(4);
    pub const DURADEL: Master = Master(5);

    /// `Master.values()[ordinal]`.
    pub fn from_ordinal(ordinal: i32) -> Option<Self> {
        (0..MASTERS.len() as i32)
            .contains(&ordinal)
            .then_some(Self(ordinal as u8))
    }
    pub fn ordinal(self) -> i32 {
        self.0 as i32
    }
    pub fn row(self) -> &'static MasterRow {
        &MASTERS[self.0 as usize]
    }
    pub fn name(self) -> &'static str {
        self.row().name
    }
    pub fn by_name(name: &str) -> Option<Self> {
        MASTERS
            .iter()
            .position(|row| row.name == name)
            .map(|at| Self(at as u8))
    }
    /// `Master.forId(npcId)` (`idMap.putIfAbsent` over the constants).
    pub fn for_id(id: i32) -> Option<Self> {
        MASTERS
            .iter()
            .position(|row| row.npc == id)
            .map(|at| Self(at as u8))
    }
}

/// One `Master` constant's fields; `tasks` are its `Master.Task`s in order:
/// the task, its weight and its `task_range` (`None` is `{null, null}`).
#[derive(Debug)]
pub struct MasterRow {
    pub name: &'static str,
    pub npc: i32,
    pub required_combat: i32,
    pub required_slayer: i32,
    /// `default_assignment_range`.
    pub default_range: [i32; 2],
    /// `streakPoints` (`getTaskPoints()`).
    pub streak_points: [i32; 3],
    pub tasks: &'static [(Task, i32, Option<[i32; 2]>)],
}

pub const TASKS: &[TaskRow] = &[
    TaskRow {
        name: "ABERRANT_SPECTRES",
        combat_check: 65,
        ids: &[1604, 1605, 1606, 1607, 7801, 7802, 7803, 7804],
        info: &[
            "Aberrant Spectres are fetid, vile ghosts. The very",
            "smell of them will paralyse and harm you. A nose peg",
            "will help ignore their stink.",
        ],
        level_req: 60,
        undead: true,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "ABYSSAL_DEMONS",
        combat_check: 85,
        ids: &[1615],
        info: &[
            "Abyssal Demons are nasty creatures to fight. They",
            "aren't really part of this realm, and are able to",
            "move very quickly to trap their prey.",
        ],
        level_req: 85,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "ANKOU",
        combat_check: 40,
        ids: &[4381, 4382, 4383],
        info: &[
            "Ankou are undead skeletal ghosts. They'll fight you",
            "up close but make sure to take advantage out of their",
            "limited defence.",
        ],
        level_req: 1,
        undead: true,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "BANSHEE",
        combat_check: 20,
        ids: &[1612],
        info: &[
            "Banshees use a piercing scream to shock their enemies.",
            "You'll need some earmuffs to protect yourself from them.",
        ],
        level_req: 15,
        undead: true,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "BASILISKS",
        combat_check: 40,
        ids: &[1616, 1617],
        info: &[
            "Basilisks, like Cockatrice, have a gaze which will",
            "paralyse and harm their prey. You'll need a Mirror",
            "Shield to protect you.",
        ],
        level_req: 40,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "BATS",
        combat_check: 5,
        ids: &[412, 78, 3711],
        info: &[
            "Bats are rarely found on the ground, so you'll have",
            "to fight them while they're airborne, which won't be",
            "easy for melee.",
        ],
        level_req: 1,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "BEARS",
        combat_check: 13,
        ids: &[106, 105, 1195, 3645, 3664, 1326, 1327],
        info: &[
            "Bears are tough creatures and fierce fighters, watch",
            "out for their powerful claws.",
        ],
        level_req: 1,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "BIRDS",
        combat_check: 1,
        ids: &[
            1475, 5120, 5121, 5122, 5123, 5133, 1475, 1476, 41, 951, 1017, 1401, 1402, 2313, 2314,
            2315, 1016, 1550, 147, 1180, 1754, 1755, 1756, 2252, 4570, 4571, 1911, 6114, 46, 2693,
            6113, 6112, 146, 149, 150, 450, 451, 1179, 1322, 1323, 1324, 1325, 1400, 2726, 2727,
            3197, 138, 48, 4373, 4374, 4535, 139, 1751, 148, 1181, 6382, 2459, 2460, 2461, 2462,
            2707, 2708, 6115, 6116, 3296, 6378, 1996, 3675, 3676, 6792, 6946, 7320, 7322, 7324,
            7326, 7328, 1692, 6322, 3476, 1018, 1403,
        ],
        info: &[
            "Birds aren't the most intelligent of creatures, but",
            "watch out for their sharp stabbing beaks.",
        ],
        level_req: 1,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "BLACK_DEMONS",
        combat_check: 80,
        ids: &[84, 677, 4702, 4703, 4704, 4705, 6208],
        info: &[
            "Black Demons are magic creatures that are weak",
            "to magic attacks. They're a very strong",
            "demon and very dangerous.",
        ],
        level_req: 1,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "BLACK_DRAGONS",
        combat_check: 80,
        ids: &[54, 4673, 4674, 4675, 4676, 3376, 50],
        info: &[
            "Black dragons are the strongest dragons;",
            "watch out for their fiery breath.",
        ],
        level_req: 1,
        undead: false,
        dragon: true,
        quest: None,
    },
    TaskRow {
        name: "BLOODVELDS",
        combat_check: 50,
        ids: &[1618, 1619, 6215, 7643, 7642],
        info: &[
            "Bloodvelds are strange demonic creatures, they use their",
            "long rasping tongue to feed on just about",
            "anything they can find.",
        ],
        level_req: 50,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "BLUE_DRAGONS",
        combat_check: 65,
        ids: &[55, 4681, 4682, 4683, 4684, 5178, 52, 4665, 4666],
        info: &[
            "Blue dragons aren't as strong as other dragons but they're",
            "still very powerful, watch out for their fiery breath.",
        ],
        level_req: 1,
        undead: false,
        dragon: true,
        quest: None,
    },
    TaskRow {
        name: "BRINE_RATS",
        combat_check: 45,
        ids: &[3707],
        info: &[
            "Brine rats can be found in caves that are near the",
            "sea. They are hairless, bad-tempered and generally",
            "unfriendly.",
        ],
        level_req: 47,
        undead: false,
        dragon: false,
        quest: Some("OLAFS_QUEST"),
    },
    TaskRow {
        name: "BRONZE_DRAGONS",
        combat_check: 75,
        ids: &[1590],
        info: &[
            "Bronze Dragons are the weakest of the metallic",
            "dragons, their bronze scales are far thicker than",
            "normal bronze armour.",
        ],
        level_req: 1,
        undead: false,
        dragon: true,
        quest: None,
    },
    TaskRow {
        name: "CATABLEPONS",
        combat_check: 35,
        ids: &[4397, 4398, 4399],
        info: &[
            "Catablepon are mythical, cow like, magical creatures",
            "Beware their weakening glare.",
        ],
        level_req: 1,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "CAVE_BUG",
        combat_check: 1,
        ids: &[1832, 5750],
        info: &[
            "Cave Bugs are like Cave Crawlers, except smaller and",
            "easier to squish, though they still have a fondness",
            "for plants.",
        ],
        level_req: 7,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "CAVE_CRAWLERS",
        combat_check: 10,
        ids: &[1600, 1601, 1602, 1603],
        info: &[
            "Cave Crawlers are small and fast, often hiding in",
            "ambush. Avoid their barbed tongue or you'll",
            "get poisoned.",
        ],
        level_req: 10,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "CAVE_HORRORS",
        combat_check: 85,
        ids: &[4353, 4354, 4355, 4356, 4357],
        info: &[
            "Cave Horrors can be found under Mos Le'Harmless. You",
            "will need a Witchwood Icon to fight them effectively.",
        ],
        level_req: 58,
        undead: false,
        dragon: false,
        quest: Some("CABIN_FEVER"),
    },
    TaskRow {
        name: "CAVE_SLIMES",
        combat_check: 15,
        ids: &[1831],
        info: &[
            "Cave Slimes are the lesser cousins of Jellies, though",
            "don't be fooled they can still be dangerous as",
            "they're often poisonous.",
        ],
        level_req: 17,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "COCKATRICES",
        combat_check: 25,
        ids: &[1620, 1621, 4227],
        info: &[
            "Cockatrice, like Basilisks, have a gaze which will",
            "paralyse and harm their prey. You'll need a Mirror",
            "Shield to protect you.",
        ],
        level_req: 25,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "COWS",
        combat_check: 5,
        ids: &[81, 1766, 1768, 2310, 397, 955, 1767, 3309],
        info: &[
            "Cows are bigger than you, so they'll often hit fairly",
            "hard but are usually fairly slow to react.",
        ],
        level_req: 1,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "CRAWLING_HAND",
        combat_check: 1,
        ids: &[
            1648, 1649, 1650, 1651, 1652, 1653, 1654, 1655, 1656, 1657, 4226, 7640, 7641,
        ],
        info: &[
            "Crawling Hands are undead severed hands, fast and",
            "dexterous they claw their victims.",
        ],
        level_req: 5,
        undead: true,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "CROCODILES",
        combat_check: 50,
        ids: &[1993, 6779],
        info: &[
            "Crocodiles are large reptiles which live near water.",
            "You'll want to have a stabbing weapon handy for",
            "puncturing their thick scaly hides.",
        ],
        level_req: 1,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "DAGANNOTHS",
        combat_check: 75,
        ids: &[
            1338, 1339, 1340, 1341, 1342, 1343, 1344, 1345, 1346, 1347, 2454, 2455, 2456, 2881,
            2882, 2883, 2887, 2888, 3591,
        ],
        info: &[
            "Dagannoth are large sea dwelling creatures which are",
            "very aggressive. You'll often find them in caves",
            "near sea water.",
        ],
        level_req: 1,
        undead: false,
        dragon: false,
        quest: Some("HORROR_FROM_THE_DEEP"),
    },
    TaskRow {
        name: "DARK_BEASTS",
        combat_check: 90,
        ids: &[2783],
        info: &[
            "Dark Beasts are large, dog-like predators.",
            "Their massively muscled bodies protect",
            "them from crushing weapons.",
        ],
        level_req: 90,
        undead: false,
        dragon: false,
        quest: Some("MOURNINGS_END_PART_II"),
    },
    TaskRow {
        name: "DESERT_LIZARDS",
        combat_check: 15,
        ids: &[2803, 2804, 2805, 2806, 2807, 2808],
        info: &[
            "Lizards are large reptiles with tough skin. Those",
            "found in the desert will need you to douse them with",
            "freezing water to finish them off after a tough battle.",
        ],
        level_req: 22,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "DOG",
        combat_check: 15,
        ids: &[99, 3582, 1994, 1593, 1594, 3582],
        info: &[
            "Dogs are much like Wolves, they are",
            "pack creatures which will hunt in groups.",
        ],
        level_req: 1,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "DUST_DEVILS",
        combat_check: 70,
        ids: &[1624],
        info: &[
            "Dust Devils use clouds of dust, sand, ash and whatever",
            "else they can inhale to blind and disorientate",
            "their victims.",
        ],
        level_req: 65,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "DWARF",
        combat_check: 6,
        ids: &[
            118, 120, 121, 382, 3219, 3220, 3221, 3268, 3269, 3270, 3271, 3272, 3273, 3274, 3275,
            3294, 3295, 4316, 5880, 5881, 5882, 5883, 5884, 5885, 2130, 2131, 2132, 2133, 3276,
            3277, 3278, 3279, 119, 2423,
        ],
        info: &[
            "Dwarves are a small but tough race of miners, often",
            "using pickaxes to pierce their opponents armour.",
        ],
        level_req: 1,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "EARTH_WARRIORS",
        combat_check: 35,
        ids: &[124],
        info: &[
            "Earth Warriors are a kind of earth elemental,",
            "grind them to dust with blunt weapons.",
        ],
        level_req: 1,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "ELVES",
        combat_check: 70,
        ids: &[
            1183, 1184, 2359, 2360, 2361, 2362, 2373, 7438, 7439, 7440, 7441,
        ],
        info: &[
            "Elves are quick, agile, and vicious fighters which",
            "often favour bows and polearms.",
        ],
        level_req: 1,
        undead: false,
        dragon: false,
        quest: Some("REGICIDE"),
    },
    TaskRow {
        name: "FEVER_SPIDER",
        combat_check: 1,
        ids: &[2850],
        info: &[
            "Fever Spiders are giant spiders that carry the deadly",
            "Spider Fever. If you don't want to catch it I suggest",
            "you wear Slayer Gloves to fight them.",
        ],
        level_req: 42,
        undead: false,
        dragon: false,
        quest: Some("RUM_DEAL"),
    },
    TaskRow {
        name: "FIRE_GIANTS",
        combat_check: 65,
        ids: &[110, 1582, 1583, 1584, 1585, 1586, 7003, 7004],
        info: &[
            "Like other giants, Fire Giants often wield large weapons",
            "learn to recognise what kind of weapon it is,",
            "and act accordingly.",
        ],
        level_req: 1,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "FLESH_CRAWLERS",
        combat_check: 15,
        ids: &[4389, 4390, 4391],
        info: &[
            "Flesh Crawlers are scavengers and will eat you - and",
            "anyone else, given the chance.",
        ],
        level_req: 1,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "GARGOYLES",
        combat_check: 80,
        ids: &[1610, 6389],
        info: &[
            "Gargoyles are winged creatures of stone. You'll need",
            "to fight them to near death before breaking them apart",
            "with a rock hammer.",
        ],
        level_req: 75,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "GHOSTS",
        combat_check: 13,
        ids: &[
            103, 104, 491, 1541, 1549, 2716, 2931, 4387, 388, 5342, 5343, 5344, 5345, 5346, 5347,
            5348, 1698, 5349, 5350, 5351, 5352, 5369, 5370, 5371, 5372, 5373, 5374, 5572, 6094,
            6095, 6096, 6097, 6098, 6504, 13645, 13466, 13467, 13468, 13469, 13470, 13471, 13472,
            13473, 13474, 13475, 13476, 13477, 13478, 13479, 13480, 13481,
        ],
        info: &[
            "Ghosts are undead so magic is your best bet against",
            "them, there is even a spell specially for fighting",
            "the undead.",
        ],
        level_req: 1,
        undead: true,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "GHOULS",
        combat_check: 25,
        ids: &[1218, 3059],
        info: &[
            "Ghouls aren't undead but they are stronger and",
            "tougher than they look. However they're also very",
            "cowardly and will run if they're losing a fight.",
        ],
        level_req: 1,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "GOBLINS",
        combat_check: 1,
        ids: &[
            100, 101, 102, 444, 445, 489, 1769, 1770, 1771, 1772, 1773, 1774, 1775, 1776, 2274,
            2275, 2276, 2277, 2278, 2279, 2280, 2281, 2678, 2679, 2680, 2681, 3060, 3264, 3265,
            3266, 3267, 3413, 3414, 3415, 3726, 4261, 4262, 4263, 4264, 4265, 4266, 4267, 4268,
            4269, 4270, 4271, 4272, 4273, 4274, 4275, 4276, 4407, 4408, 4409, 4410, 4411, 4412,
            4479, 4480, 4481, 4482, 4483, 4484, 4485, 4486, 4487, 4488, 4489, 4490, 4491, 4492,
            4499, 4633, 4634, 4635, 4636, 4637, 5786, 5824, 5855, 5856, 6125, 6126, 6132, 6133,
            6279, 6280, 6281, 6282, 6283, 6402, 6403, 6404, 6405, 6406, 6407, 6408, 6409, 6410,
            6411, 6412, 6413, 6414, 6415, 6416, 6417, 6418, 6419, 6420, 6421, 6422, 6423, 6424,
            6425, 6426, 6427, 6428, 6429, 6430, 6431, 6432, 6433, 6434, 6435, 6436, 6437, 6438,
            6439, 6440, 6441, 6442, 6443, 6444, 6445, 6446, 6447, 6448, 6449, 6450, 6451, 6452,
            6453, 6454, 6455, 6456, 6457, 6458, 6459, 6460, 6461, 6462, 6463, 6464, 6465, 6466,
            6467, 6490, 6491, 6492, 6493, 6494, 6495, 6496, 6497,
        ],
        info: &[
            "Goblins are mostly just annoying, but they can be vicious.",
            "Watch out for the spears they sometimes carry.",
        ],
        level_req: 1,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "GORAKS",
        combat_check: 70,
        ids: &[4418, 6218],
        info: &[
            "Goraks are extremely aggressive creatures. They have",
            "been imprisoned on an alternative plane, which is",
            "only accessible by using the fairyrings. Be extremely",
            "careful, their touch drains health as well as skills!",
        ],
        level_req: 1,
        undead: false,
        dragon: false,
        quest: Some("FAIRYTALE_I_GROWING_PAINS"),
    },
    TaskRow {
        name: "GREATER_DEMONS",
        combat_check: 75,
        ids: &[83, 4698, 4699, 4700, 4701, 6204],
        info: &[
            "Greater Demons are magic creatures so they are weak",
            "to magical attacks. Though not the strongest demon,",
            "they are still dangerous.",
        ],
        level_req: 1,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "GREEN_DRAGONS",
        combat_check: 52,
        ids: &[941, 4677, 4678, 4679, 4680, 5362, 742],
        info: &[
            "Green Dragons are the weakest dragon but still very",
            "powerful, watch out for their fiery breath.",
        ],
        level_req: 1,
        undead: false,
        dragon: true,
        quest: None,
    },
    TaskRow {
        name: "HARPIE_BUG_SWARMS",
        combat_check: 45,
        ids: &[3153],
        info: &[
            "Harpie Bug Swarms are pesky critters that are hard to",
            "hit. You need a lit bug lantern to distract them with",
            "its hypnotic light.",
        ],
        level_req: 33,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "HELLHOUNDS",
        combat_check: 75,
        ids: &[49, 3586, 6210],
        info: &[
            "Hellhounds are a cross between Dogs and Demons, they",
            "are dangerous with a fierce bite.",
        ],
        level_req: 1,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "HILL_GIANTS",
        combat_check: 25,
        ids: &[117, 4689, 4690, 3058, 4691, 4692, 4693],
        info: &[
            "Hill Giants often wield large weapons, learn to",
            "recognise what kind of weapon it is and",
            "act accordingly.",
        ],
        level_req: 1,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "HOBGOBLINS",
        combat_check: 20,
        ids: &[
            122, 123, 2685, 2686, 3061, 6608, 6642, 6661, 6684, 6710, 6722, 6727, 2687, 2688, 3583,
            4898, 6275,
        ],
        info: &[
            "Hobgoblins are sneaky underhanded creatures, they",
            "often wield spears and some times carry javelins too.",
        ],
        level_req: 1,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "ICE_FIENDS",
        combat_check: 20,
        ids: &[3406, 6217, 7714, 7715, 7716],
        info: &[
            "Icefiends are beings of ice and freezing rock, they're",
            "quick and agile so you'll want to be careful when",
            "getting close to them.",
        ],
        level_req: 1,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "ICE_GIANTS",
        combat_check: 50,
        ids: &[111, 3072, 4685, 4686, 4687],
        info: &[
            "Like other giants, Ice Giants often wield large",
            "weapons, learn to recognise what kind of weapon it is",
            "and act accordingly.",
        ],
        level_req: 1,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "ICE_WARRIOR",
        combat_check: 45,
        ids: &[125, 145, 3073],
        info: &[
            "Ice Warriors are a kind of ice elemental, shatter them",
            "with blunt weapons or melt them with fire.",
        ],
        level_req: 1,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "INFERNAL_MAGES",
        combat_check: 40,
        ids: &[1643, 1644, 1645, 1646, 1647],
        info: &[
            "Infernal Mages are dangerous spell users, beware of",
            "their magic spells and go properly prepared",
        ],
        level_req: 45,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "IRON_DRAGONS",
        combat_check: 80,
        ids: &[1591],
        info: &[
            "Iron Dragons are some of the weaker metallic dragons,",
            "their iron scales are far thicker than normal",
            "iron armour.",
        ],
        level_req: 1,
        undead: false,
        dragon: true,
        quest: None,
    },
    TaskRow {
        name: "JELLIES",
        combat_check: 57,
        ids: &[1637, 1638, 1639, 1640, 1641, 1642],
        info: &[
            "Jellies are nasty cube-like gelatinous creatures which",
            "absorb everything they come across into themselves.",
        ],
        level_req: 52,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "JUNGLE_HORRORS",
        combat_check: 65,
        ids: &[4348, 4349, 4350, 4351, 4352],
        info: &[
            "Jungle Horrors can be found all over Mos Le'Harmless.",
            "They are strong and aggressive, so watch out!",
        ],
        level_req: 1,
        undead: false,
        dragon: false,
        quest: Some("CABIN_FEVER"),
    },
    TaskRow {
        name: "KALPHITES",
        combat_check: 15,
        ids: &[1153, 1154, 1155, 1156, 1157, 1159, 1160, 1161],
        info: &[
            "Kalphites are large insects which live in great hives",
            "under the desert sands.",
        ],
        level_req: 1,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "KILLERWATTS",
        combat_check: 1,
        ids: &[3201, 3202],
        info: &[
            "Killerwatts store huge amounts of energy in their",
            "bodies, which is released if they are touched. You'll",
            "need to wear heavily insulated boots to counter this",
            "shocking effect.",
        ],
        level_req: 37,
        undead: false,
        dragon: false,
        quest: Some("ERNEST_THE_CHICKEN"),
    },
    TaskRow {
        name: "KURASKS",
        combat_check: 65,
        ids: &[1608, 1609, 4229, 7805, 7797],
        info: &[
            "Kurasks are large brutal creatures with very thick",
            "hides. You'll need a Leaf-Tipped Spear Sword or",
            "Battle-axe, Broad Arrows, or a Magic Dart to harm them.",
        ],
        level_req: 70,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "LESSER_DEMONS",
        combat_check: 60,
        ids: &[82, 6203, 3064, 4694, 4695, 6206, 3064, 4696, 4697, 6101],
        info: &[
            "Lesser Demons are magic creatures so they are weak to",
            "magical attacks. Though they're relatively weak they",
            "are still dangerous.",
        ],
        level_req: 1,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "MINOTAURS",
        combat_check: 7,
        ids: &[4404, 4405, 4406],
        info: &[
            "Minotaurs are large manlike creatures but you'll",
            "want to be careful of their horns.",
        ],
        level_req: 1,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "MITHRIL_DRAGONS",
        combat_check: 60,
        ids: &[5363],
        info: &[
            "Mithril dragons are more vulnerable to magic and to",
            "stab-based melee attacks than to anything else.",
        ],
        level_req: 1,
        undead: false,
        dragon: true,
        quest: None,
    },
    TaskRow {
        name: "MOGRES",
        combat_check: 1,
        ids: &[114],
        info: &[
            "Mogres are a type of aquatic Ogre that is",
            "often mistaken for a giant mudskipper. You have to force",
            "them out of the water with a fishing explosive.",
        ],
        level_req: 32,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "MOLANISKS",
        combat_check: 1,
        ids: &[5751],
        info: &[
            "Molanisks are subterranean creatures. You can find",
            "them in caves deep below the ground. I heard that the",
            "goblins have recently had trouble with some, but they",
            "use a bell of some sort to deal with them.",
        ],
        level_req: 39,
        undead: false,
        dragon: false,
        quest: Some("DEATH_TO_THE_DORGESHUUN"),
    },
    TaskRow {
        name: "MONKEYS",
        combat_check: 1,
        ids: &[
            132, 1463, 1464, 2301, 4344, 4363, 6943, 7211, 7213, 7215, 7217, 7219, 7221, 7223,
            7225, 7227, 1455, 1459, 1460, 1456, 1457, 1458,
        ],
        info: &[
            "Monkeys are tricky creatures, they are agile and",
            "fairly fast. Learn to anticipate their movements.",
        ],
        level_req: 1,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "MOSS_GIANTS",
        combat_check: 40,
        ids: &[112, 1587, 1588, 1681, 4534, 4688, 4706],
        info: &[
            "Like other giants, Moss Giants often wield large",
            "weapons, learn to recognise what kind of weapon it is",
            "and act accordingly.",
        ],
        level_req: 1,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "MUTATED_ZYGOMITES",
        combat_check: 1,
        ids: &[3346, 3347],
        info: &[
            "Mutated Zygomites are hard to destroy. They regenerate",
            "quickly so you will need to finish them with fungicide.",
        ],
        level_req: 57,
        undead: false,
        dragon: false,
        quest: Some("LOST_CITY"),
    },
    TaskRow {
        name: "NECHRYAELS",
        combat_check: 85,
        ids: &[1613],
        info: &[
            "Nechryael are demons of decay which summon small",
            "winged beings to help them fight their victims.",
        ],
        level_req: 80,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "OGRES",
        combat_check: 40,
        ids: &[
            115, 374, 2044, 2045, 2046, 2047, 2048, 2049, 2050, 2051, 2052, 2053, 2054, 2055, 2056,
            2057, 2060, 2801, 3419, 7078, 7079, 7080, 7081, 7082,
        ],
        info: &[
            "Ogres are brutal creatures, favouring large blunt",
            "maces and clubs they often attack without warning.",
        ],
        level_req: 1,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "OTHERWORDLY_BEING",
        combat_check: 40,
        ids: &[126],
        info: &[
            "Otherworldly Beings are ethereal beings making them",
            "weak to magical attack.",
        ],
        level_req: 1,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "PYREFIENDS",
        combat_check: 25,
        ids: &[
            1633, 1634, 1635, 1636, 6216, 6631, 6641, 6660, 6668, 6683, 6709, 6721,
        ],
        info: &[
            "Pyrefiends are beings of fire and molten rock,",
            "they're quick and agile so you'll want to be careful",
            "when getting close to them.",
        ],
        level_req: 30,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "RED_DRAGONS",
        combat_check: 1,
        ids: &[53, 1589, 3588, 4667, 4668, 4669, 4670, 4671, 4672],
        info: &[
            "Red Dragons are very powerful, stronger than most",
            "dragons, watch out for their fiery breath.",
        ],
        level_req: 1,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "ROCK_SLUGS",
        combat_check: 20,
        ids: &[1631, 1632],
        info: &[
            "Rockslugs are strange stoney slugs. You'll need to",
            "fight them to near death before finishing them off",
            "with Salt.",
        ],
        level_req: 20,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "SCABARITES",
        combat_check: 1,
        ids: &[
            2001, 4500, 5251, 5252, 5255, 5256, 5250, 5254, 6777, 6778, 6774, 6780, 6781, 6773,
        ],
        info: &[
            "Scabarites are insectoid creatures, found beyond the",
            "Kharidian deserts. They can be extremely dangerous.",
        ],
        level_req: 1,
        undead: false,
        dragon: false,
        quest: Some("CONTACT"),
    },
    TaskRow {
        name: "SCORPIONS",
        combat_check: 7,
        ids: &[107, 1477, 4402, 4403, 144],
        info: &[
            "Scorpions are almost always poisonous, their hard",
            "carapace makes them resistant to crushing and",
            "stabbing attacks.",
        ],
        level_req: 1,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "SEA_SNAKES",
        combat_check: 1,
        ids: &[3939, 3940],
        info: &[
            "Sea Snakes are long and slithery with a venomous bite.",
            "The larger ones are more poisonous, so keep an eye on",
            "your health.",
        ],
        level_req: 1,
        undead: false,
        dragon: false,
        quest: Some("ROYAL_TROUBLE"),
    },
    TaskRow {
        name: "SHADE",
        combat_check: 30,
        ids: &[3617, 1250, 1241, 1246, 1248, 1250, 428, 1240],
        info: &[
            "Shades are undead so magic is your best best against",
            "them, you can find Shades at Mort'ton.",
        ],
        level_req: 1,
        undead: true,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "SHADOW_WARRIORS",
        combat_check: 1,
        ids: &[158],
        info: &[
            "Shadow Warriors are dark and mysterious, they hide in",
            "the shadows so be wary of ambushes.",
        ],
        level_req: 1,
        undead: false,
        dragon: false,
        quest: Some("LEGENDS_QUEST"),
    },
    TaskRow {
        name: "SKELETAL_WYVERN",
        combat_check: 70,
        ids: &[3068, 3069, 3070, 3071],
        info: &[
            "Skeletal Wyverns are extremely dangerous and they are",
            "hard to hit with arrows as they slip right through.",
            "To stand a good chance of surviving you'll need some",
            "elemental shielding from its icy breath.",
        ],
        level_req: 72,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "SKELETONS",
        combat_check: 15,
        ids: &[
            90, 91, 92, 93, 94, 459, 1471, 1575, 1973, 2036, 2037, 2715, 2717, 3065, 3151, 3291,
            3581, 3697, 3698, 3699, 3700, 3701, 3702, 3703, 3704, 3705, 3844, 3850, 3851, 4384,
            4385, 4386, 5332, 5333, 5334, 5335, 5336, 5337, 5338, 5339, 5340, 5341, 5359, 5365,
            5366, 5367, 5368, 5381, 5384, 5385, 5386, 5387, 5388, 5389, 5390, 5391, 5392, 5411,
            5412, 5422, 6091, 6092, 6093, 6103, 6104, 6105, 6106, 6107, 6764, 6765, 6766, 6767,
            6768, 2050, 2056, 2057, 1539, 7640,
        ],
        info: &[
            "Skeletons are undead so magic is your best bet against",
            "them, there is even a spell specially for fighting the undead.",
        ],
        level_req: 1,
        undead: true,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "SPIDERS",
        combat_check: 1,
        ids: &[
            61, 1004, 1221, 1473, 1474, 63, 4401, 2034, 977, 7207, 134, 1009, 59, 60, 4400, 58, 62,
            1478, 2491, 2492, 6376, 6377,
        ],
        info: &[
            "Spiders are often poisonous, and many varieties are",
            "camouflaged too.",
        ],
        level_req: 1,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "SPIRTUAL_MAGES",
        combat_check: 60,
        ids: &[6221, 6231, 6257, 6278],
        info: &[
            "Spiritual mages can be found in the icy caverns near",
            "Trollheim, supporting the cause of their chosen god.",
        ],
        level_req: 83,
        undead: false,
        dragon: false,
        quest: Some("DEATH_PLATEAU"),
    },
    TaskRow {
        name: "SPIRTUAL_RANGERS",
        combat_check: 60,
        ids: &[6220, 6230, 6256, 6276],
        info: &[
            "Spiritual rangers can be found in the icy caverns near",
            "Trollheim, supporting the cause of their chosen god.",
        ],
        level_req: 63,
        undead: false,
        dragon: false,
        quest: Some("DEATH_PLATEAU"),
    },
    TaskRow {
        name: "SPIRTUAL_WARRIORS",
        combat_check: 60,
        ids: &[6219, 6229, 6255, 6277],
        info: &[
            "Spiritual warriors can be found in the icy caverns near",
            "Trollheim, supporting the cause of their chosen god.",
        ],
        level_req: 68,
        undead: false,
        dragon: false,
        quest: Some("DEATH_PLATEAU"),
    },
    TaskRow {
        name: "STEEL_DRAGONS",
        combat_check: 85,
        ids: &[1592, 3590],
        info: &[
            "Steel dragons are dangerous and metallic, with steel",
            "scales that are far thicker than normal steel armour. As",
            "you are an accomplished slayer, I am sure you'll be",
            "able to deal with them easily.",
        ],
        level_req: 1,
        undead: false,
        dragon: true,
        quest: None,
    },
    TaskRow {
        name: "SUQAHS",
        combat_check: 65,
        ids: &[4527, 4528, 4529, 4530, 4531, 4532, 4533],
        info: &[
            "Suqahs can only be found on the mystical Lunar Isle.",
            "They are capable of melee and magic attacks and often",
            "drop hide, teeth and herbs!",
        ],
        level_req: 1,
        undead: false,
        dragon: false,
        quest: Some("LUNAR_DIPLOMACY"),
    },
    TaskRow {
        name: "TERROR_DOGS",
        combat_check: 1,
        ids: &[5417, 5418],
        info: &[
            "Terror dogs are the personal pets of Tarn Razorlor.",
            "Wherever you find him, you will find them. They are",
            "bad-tempered and generally unfriendly.",
        ],
        level_req: 40,
        undead: false,
        dragon: false,
        quest: Some("HAUNTED_MINE"),
    },
    TaskRow {
        name: "TROLLS",
        combat_check: 60,
        ids: &[
            72, 3584, 1098, 1096, 1097, 1095, 1101, 1105, 1102, 1103, 1104, 1130, 1131, 1132, 1133,
            1134, 1106, 1107, 1108, 1109, 1110, 1111, 1112, 1138, 1560, 1561, 1562, 1563, 1564,
            1565, 1566, 1935, 1936, 1937, 1938, 1939, 1940, 1941, 1942, 3840, 3841, 3842, 3843,
            3845, 1933, 1934, 1115, 1116, 1117, 1118, 1119, 1120, 1121, 1122, 1123, 1124, 391, 392,
            393, 394, 395, 396,
        ],
        info: &[
            "Trolls regenerate damage quickly but are still",
            "vulnerable to poisons, they usually use crushing",
            "weapons.",
        ],
        level_req: 1,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "TUROTHS",
        combat_check: 60,
        ids: &[1622, 1611, 1623, 1626, 1627, 1628, 1629, 1630, 7800],
        info: &[
            "Turoth are large vicious creatures with thick hides.",
            "You'll need a Leaf-Tipped Spear Sword or Battle-axe,",
            "Broad Arrows, or a Magic Dart to harm them.",
        ],
        level_req: 55,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "VAMPIRES",
        combat_check: 35,
        ids: &[1220, 1223, 1225, 6214],
        info: &[
            "Vampires are extremely powerful beings. They feed on",
            "the blood of the living so watch out you don't",
            "get bitten.",
        ],
        level_req: 1,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "WALL_BEASTS",
        combat_check: 1,
        ids: &[7823],
        info: &[
            "Wall Beasts are really much larger creatures but",
            "you'll only see their arms. You'll want something",
            "sharp on your head to stop them grabbing you.",
        ],
        level_req: 35,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "WARPED_TERROR_BIRD",
        combat_check: 1,
        ids: &[
            6285, 6286, 6287, 6288, 6289, 6290, 6291, 6292, 6293, 6294, 6295, 6323, 6324, 6325,
            6326, 6327, 6328, 6329, 6330, 6331, 6332, 6608,
        ],
        info: &[
            "Warped Creatures can supposedly be found within a",
            "mysterious dungeon on the eastern edge of the Poison",
            "Waste. Be aware that to defeat them, you'll need to",
            "purify them in some way.",
        ],
        level_req: 56,
        undead: false,
        dragon: false,
        quest: Some("THE_PATH_OF_GLOUPHRIE"),
    },
    TaskRow {
        name: "WARPED_TORTOISE",
        combat_check: 1,
        ids: &[6296, 6297],
        info: &[
            "Warped Creatures can supposedly be found within a",
            "mysterious dungeon on the eastern edge of the Poison",
            "Waste. Be aware that to defeat them, you'll need to",
            "purify them in some way.",
        ],
        level_req: 56,
        undead: false,
        dragon: false,
        quest: Some("THE_PATH_OF_GLOUPHRIE"),
    },
    TaskRow {
        name: "WATERFIENDS",
        combat_check: 75,
        ids: &[5361],
        info: &[
            "Waterfiends are creatures of water, which live under",
            "the Baxtorian Lake. Their watery form is well defended",
            "against slashing and piercing weapons, so use",
            "something blunt.",
        ],
        level_req: 1,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "WEREWOLVES",
        combat_check: 60,
        ids: &[
            6006, 6007, 6008, 6009, 6010, 6011, 6012, 6013, 6014, 6015, 6016, 6017, 6018, 6019,
            6020, 6021, 6022, 6023, 6024, 6025, 6212, 6213, 6607, 6609, 6614, 6617, 6625, 6632,
            6644, 6663, 6675, 6686, 6701, 6712, 6724, 6728,
        ],
        info: &[
            "Werewolves are feral creatures, they are strong and",
            "tough with sharp claws and teeth.",
        ],
        level_req: 1,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "WOLVES",
        combat_check: 20,
        ids: &[
            95, 96, 97, 141, 142, 143, 839, 1198, 1330, 1558, 1559, 1951, 1952, 1953, 1954, 1955,
            1956, 4413, 4414, 6046, 6047, 6048, 6049, 6050, 6051, 6052, 6829, 6830, 7005,
        ],
        info: &[
            "Wolves are pack animals, so you'll always find them",
            "in groups. Watch out for their bite, it can be nasty.",
        ],
        level_req: 1,
        undead: false,
        dragon: false,
        quest: None,
    },
    TaskRow {
        name: "ZOMBIES",
        combat_check: 10,
        ids: &[
            73, 74, 75, 76, 2060, 2714, 2863, 2866, 2869, 2878, 3622, 4392, 4393, 4394, 5293, 5294,
            5295, 5296, 5297, 5298, 5299, 5300, 5301, 5302, 5303, 5304, 5305, 5306, 5307, 5308,
            5309, 5310, 5311, 5312, 5313, 5314, 5315, 5316, 5317, 5318, 5319, 5320, 5321, 5322,
            5323, 5324, 5325, 5326, 5327, 5328, 5329, 5330, 5331, 5375, 5376, 5377, 5378, 5379,
            5380, 5393, 5394, 5395, 5396, 5397, 5398, 5399, 5400, 5401, 5402, 5403, 5404, 5405,
            5406, 5407, 5408, 5409, 5410, 6099, 6100, 6131, 8149, 8150, 8151, 8152, 8153, 8159,
            8160, 8161, 8162, 8163, 8164, 2044, 2045, 2046, 2047, 2048, 2049, 2050, 2051, 2052,
            2053, 2054, 2055, 7641, 1465, 1466, 1467, 2837, 2838, 2839, 2840, 2841, 2842, 5629,
            5630, 5631, 5632, 5633, 5634, 5635, 5636, 5637, 5638, 5639, 5640, 5641, 5642, 5643,
            5644, 5645, 5646, 5647, 5648, 5649, 5650, 5651, 5652, 5653, 5654, 5655, 5656, 5657,
            5658, 5659, 5660, 5661, 5662, 5663, 5664, 5665, 2843, 2844, 2845, 2846, 2847, 2848,
        ],
        info: &[
            "Zombies are undead so magic is your best bet against",
            "them, there is even a spell specially for",
            "fighting the undead.",
        ],
        level_req: 1,
        undead: true,
        dragon: false,
        quest: None,
    },
];

pub const MASTERS: &[MasterRow] = &[
    MasterRow {
        name: "TURAEL",
        npc: 8273,
        required_combat: 3,
        required_slayer: 0,
        default_range: [15, 50],
        streak_points: [0, 0, 0],
        tasks: &[
            (Task::BANSHEE, 8, None),
            (Task::BATS, 7, None),
            (Task::BEARS, 7, None),
            (Task::BIRDS, 6, None),
            (Task::CAVE_BUG, 8, None),
            (Task::CAVE_CRAWLERS, 8, None),
            (Task::CAVE_SLIMES, 8, None),
            (Task::COWS, 8, None),
            (Task::CRAWLING_HAND, 8, None),
            (Task::DESERT_LIZARDS, 8, None),
            (Task::DOG, 7, None),
            (Task::DWARF, 7, None),
            (Task::GHOSTS, 7, None),
            (Task::GOBLINS, 7, None),
            (Task::ICE_FIENDS, 8, None),
            (Task::KALPHITES, 6, None),
            (Task::MINOTAURS, 7, None),
            (Task::MONKEYS, 6, None),
            (Task::SCORPIONS, 7, None),
            (Task::SKELETONS, 7, None),
            (Task::SPIDERS, 6, None),
            (Task::WOLVES, 7, None),
            (Task::ZOMBIES, 7, None),
        ],
    },
    MasterRow {
        name: "MAZCHNA",
        npc: 8274,
        required_combat: 20,
        required_slayer: 0,
        default_range: [40, 70],
        streak_points: [2, 5, 15],
        tasks: &[
            (Task::BANSHEE, 8, None),
            (Task::BATS, 7, None),
            (Task::BEARS, 6, None),
            (Task::CATABLEPONS, 8, None),
            (Task::CAVE_BUG, 8, None),
            (Task::CAVE_CRAWLERS, 8, None),
            (Task::CAVE_SLIMES, 8, None),
            (Task::COCKATRICES, 8, None),
            (Task::CRAWLING_HAND, 8, None),
            (Task::DESERT_LIZARDS, 8, None),
            (Task::DOG, 7, None),
            (Task::EARTH_WARRIORS, 6, None),
            (Task::FLESH_CRAWLERS, 7, None),
            (Task::GHOSTS, 7, None),
            (Task::GHOULS, 7, None),
            (Task::HILL_GIANTS, 7, None),
            (Task::HOBGOBLINS, 7, None),
            (Task::ICE_WARRIOR, 7, None),
            (Task::KALPHITES, 6, None),
            (Task::MOGRES, 8, None),
            (Task::PYREFIENDS, 8, None),
            (Task::ROCK_SLUGS, 8, None),
            (Task::SHADE, 8, None),
            (Task::SKELETONS, 7, None),
            (Task::VAMPIRES, 6, None),
            (Task::WOLVES, 7, None),
            (Task::ZOMBIES, 7, None),
        ],
    },
    MasterRow {
        name: "VANNAKA",
        npc: 1597,
        required_combat: 40,
        required_slayer: 0,
        default_range: [60, 120],
        streak_points: [4, 20, 60],
        tasks: &[
            (Task::ABERRANT_SPECTRES, 8, None),
            (Task::ANKOU, 7, None),
            (Task::BANSHEE, 6, None),
            (Task::BASILISKS, 8, None),
            (Task::BLUE_DRAGONS, 7, None),
            (Task::BLOODVELDS, 8, None),
            (Task::BRINE_RATS, 7, None),
            (Task::CAVE_BUG, 7, None),
            (Task::CAVE_CRAWLERS, 7, None),
            (Task::CAVE_SLIMES, 7, None),
            (Task::COCKATRICES, 8, None),
            (Task::CRAWLING_HAND, 6, None),
            (Task::CROCODILES, 6, Some([30, 60])),
            (Task::DAGANNOTHS, 7, None),
            (Task::DESERT_LIZARDS, 7, Some([30, 60])),
            (Task::DUST_DEVILS, 8, None),
            (Task::EARTH_WARRIORS, 6, Some([30, 60])),
            (Task::ELVES, 7, Some([30, 60])),
            (Task::FIRE_GIANTS, 7, None),
            (Task::GHOULS, 7, None),
            (Task::GREEN_DRAGONS, 6, Some([30, 60])),
            (Task::HARPIE_BUG_SWARMS, 8, None),
            (Task::HELLHOUNDS, 7, None),
            (Task::HILL_GIANTS, 7, None),
            (Task::ICE_GIANTS, 7, Some([30, 60])),
            (Task::ICE_WARRIOR, 7, None),
            (Task::INFERNAL_MAGES, 8, None),
            (Task::JELLIES, 8, None),
            (Task::JUNGLE_HORRORS, 8, None),
            (Task::KALPHITES, 7, None),
            (Task::KILLERWATTS, 6, None),
            (Task::KURASKS, 7, None),
            (Task::LESSER_DEMONS, 7, None),
            (Task::MOGRES, 7, None),
            (Task::MOSS_GIANTS, 7, None),
            (Task::OGRES, 7, None),
            (Task::OTHERWORDLY_BEING, 8, None),
            (Task::PYREFIENDS, 8, None),
            (Task::ROCK_SLUGS, 7, None),
            (Task::SHADE, 8, None),
            (Task::TROLLS, 7, None),
            (Task::TUROTHS, 8, None),
            (Task::VAMPIRES, 7, None),
            (Task::WEREWOLVES, 7, None),
        ],
    },
    MasterRow {
        name: "CHAELDAR",
        npc: 1598,
        required_combat: 70,
        required_slayer: 0,
        default_range: [110, 170],
        streak_points: [10, 50, 150],
        tasks: &[
            (Task::ABERRANT_SPECTRES, 8, None),
            (Task::ABYSSAL_DEMONS, 12, None),
            (Task::BANSHEE, 5, None),
            (Task::BASILISKS, 7, None),
            (Task::BLUE_DRAGONS, 8, None),
            (Task::BLOODVELDS, 8, None),
            (Task::BRINE_RATS, 7, None),
            (Task::BRONZE_DRAGONS, 11, Some([30, 60])),
            (Task::CAVE_BUG, 5, None),
            (Task::CAVE_CRAWLERS, 5, None),
            (Task::CAVE_HORRORS, 10, None),
            (Task::CAVE_SLIMES, 6, None),
            (Task::COCKATRICES, 6, None),
            (Task::CRAWLING_HAND, 5, None),
            (Task::CROCODILES, 5, Some([30, 60])),
            (Task::DAGANNOTHS, 11, None),
            (Task::DESERT_LIZARDS, 5, Some([30, 60])),
            (Task::DUST_DEVILS, 9, None),
            (Task::ELVES, 8, Some([60, 90])),
            (Task::FIRE_GIANTS, 12, None),
            (Task::GARGOYLES, 11, None),
            (Task::GREATER_DEMONS, 9, None),
            (Task::HARPIE_BUG_SWARMS, 6, None),
            (Task::HELLHOUNDS, 9, None),
            (Task::IRON_DRAGONS, 12, Some([30, 60])),
            (Task::INFERNAL_MAGES, 7, None),
            (Task::JELLIES, 10, None),
            (Task::JUNGLE_HORRORS, 10, None),
            (Task::KALPHITES, 11, None),
            (Task::KURASKS, 12, None),
            (Task::LESSER_DEMONS, 9, None),
            (Task::MOGRES, 6, None),
            (Task::NECHRYAELS, 12, None),
            (Task::PYREFIENDS, 6, None),
            (Task::ROCK_SLUGS, 5, None),
            (Task::SPIRTUAL_WARRIORS, 4, None),
            (Task::SPIRTUAL_RANGERS, 4, None),
            (Task::SPIRTUAL_MAGES, 4, None),
            (Task::TROLLS, 11, None),
            (Task::TUROTHS, 10, None),
        ],
    },
    MasterRow {
        name: "SUMONA",
        npc: 7780,
        required_combat: 85,
        required_slayer: 35,
        default_range: [120, 185],
        streak_points: [12, 60, 180],
        tasks: &[
            (Task::ABERRANT_SPECTRES, 15, None),
            (Task::ABYSSAL_DEMONS, 10, None),
            (Task::BANSHEE, 15, None),
            (Task::BASILISKS, 15, None),
            (Task::BLACK_DEMONS, 10, None),
            (Task::BLUE_DRAGONS, 5, None),
            (Task::BLOODVELDS, 10, None),
            (Task::CAVE_CRAWLERS, 15, None),
            (Task::CAVE_HORRORS, 15, None),
            (Task::DAGANNOTHS, 10, None),
            (Task::DUST_DEVILS, 15, None),
            (Task::ELVES, 10, Some([60, 90])),
            (Task::FIRE_GIANTS, 10, None),
            (Task::GARGOYLES, 10, None),
            (Task::GREATER_DEMONS, 10, None),
            (Task::HELLHOUNDS, 10, None),
            (Task::IRON_DRAGONS, 7, Some([30, 60])),
            (Task::KALPHITES, 10, None),
            (Task::KURASKS, 15, None),
            (Task::NECHRYAELS, 10, None),
            (Task::RED_DRAGONS, 5, Some([30, 60])),
            (Task::SPIRTUAL_MAGES, 10, None),
            (Task::SPIRTUAL_WARRIORS, 10, None),
            (Task::TERROR_DOGS, 10, Some([30, 60])),
            (Task::TROLLS, 10, None),
            (Task::TUROTHS, 15, None),
        ],
    },
    MasterRow {
        name: "DURADEL",
        npc: 8275,
        required_combat: 100,
        required_slayer: 50,
        default_range: [130, 200],
        streak_points: [15, 75, 225],
        tasks: &[
            (Task::ABERRANT_SPECTRES, 7, None),
            (Task::ABYSSAL_DEMONS, 12, None),
            (Task::BLACK_DEMONS, 8, None),
            (Task::BLACK_DRAGONS, 9, Some([40, 80])),
            (Task::BLOODVELDS, 8, None),
            (Task::DAGANNOTHS, 9, None),
            (Task::DARK_BEASTS, 11, None),
            (Task::DUST_DEVILS, 5, None),
            (Task::FIRE_GIANTS, 7, None),
            (Task::GARGOYLES, 8, None),
            (Task::GORAKS, 9, Some([40, 80])),
            (Task::GREATER_DEMONS, 9, None),
            (Task::HELLHOUNDS, 10, None),
            (Task::IRON_DRAGONS, 5, Some([40, 80])),
            (Task::KALPHITES, 9, None),
            (Task::MITHRIL_DRAGONS, 9, Some([4, 8])),
            (Task::NECHRYAELS, 9, None),
            (Task::SKELETAL_WYVERN, 7, Some([40, 80])),
            (Task::SPIRTUAL_MAGES, 2, None),
            (Task::STEEL_DRAGONS, 7, Some([40, 80])),
            (Task::SUQAHS, 8, Some([40, 80])),
            (Task::WATERFIENDS, 2, None),
        ],
    },
];
