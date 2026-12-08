//! The farming data: `PatchType`, `CompostType`, `Plantable` and `FarmingPatch`,
//! transcribed from the pinned enums (generated from their text; the corpus
//! checks every row against the original's values).

/// `PatchType`, in declaration order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PatchType {
    Allotment,
    HopsPatch,
    TreePatch,
    FruitTreePatch,
    BushPatch,
    FlowerPatch,
    HerbPatch,
    SpiritTreePatch,
    MushroomPatch,
    BelladonnaPatch,
    CactusPatch,
    EvilTurnipPatch,
    CalquatTreePatch,
}
impl PatchType {
    pub const ALL: [Self; 13] = [
        Self::Allotment,
        Self::HopsPatch,
        Self::TreePatch,
        Self::FruitTreePatch,
        Self::BushPatch,
        Self::FlowerPatch,
        Self::HerbPatch,
        Self::SpiritTreePatch,
        Self::MushroomPatch,
        Self::BelladonnaPatch,
        Self::CactusPatch,
        Self::EvilTurnipPatch,
        Self::CalquatTreePatch,
    ];
    /// `stageGrowthTime`, in minutes.
    pub const fn stage_growth_time(self) -> i32 {
        match self {
            Self::Allotment => 10,
            Self::HopsPatch => 10,
            Self::TreePatch => 40,
            Self::FruitTreePatch => 160,
            Self::BushPatch => 20,
            Self::FlowerPatch => 5,
            Self::HerbPatch => 20,
            Self::SpiritTreePatch => 295,
            Self::MushroomPatch => 30,
            Self::BelladonnaPatch => 80,
            Self::CactusPatch => 60,
            Self::EvilTurnipPatch => 5,
            Self::CalquatTreePatch => 160,
        }
    }
    /// The constant's name.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Allotment => "ALLOTMENT",
            Self::HopsPatch => "HOPS_PATCH",
            Self::TreePatch => "TREE_PATCH",
            Self::FruitTreePatch => "FRUIT_TREE_PATCH",
            Self::BushPatch => "BUSH_PATCH",
            Self::FlowerPatch => "FLOWER_PATCH",
            Self::HerbPatch => "HERB_PATCH",
            Self::SpiritTreePatch => "SPIRIT_TREE_PATCH",
            Self::MushroomPatch => "MUSHROOM_PATCH",
            Self::BelladonnaPatch => "BELLADONNA_PATCH",
            Self::CactusPatch => "CACTUS_PATCH",
            Self::EvilTurnipPatch => "EVIL_TURNIP_PATCH",
            Self::CalquatTreePatch => "CALQUAT_TREE_PATCH",
        }
    }
    /// `displayName()`: the name lowercased, underscores as spaces.
    pub fn display_name(self) -> String {
        self.name().to_lowercase().replace('_', " ")
    }
}

/// One `Plantable` constant: its ordinal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Plantable(pub usize);

/// A `Plantable` constant's fields (`protectionItem` and the two others are
/// (id, amount)).
#[derive(Clone, Copy, Debug)]
pub struct PlantableRow {
    pub name: &'static str,
    pub item_id: i32,
    pub display_name: &'static str,
    pub value: i32,
    pub stages: i32,
    pub planting_xp: f64,
    pub harvest_xp: f64,
    pub check_health_xp: f64,
    pub required_level: i32,
    pub applicable_patch: PatchType,
    pub harvest_item: i32,
    pub protection_item: Option<(i32, i32)>,
    pub protection_flower: Option<Plantable>,
    pub protection_item_secondary: Option<(i32, i32)>,
    pub protection_item_tertiary: Option<(i32, i32)>,
}

#[allow(dead_code)]
impl Plantable {
    pub const MARIGOLD_SEED: Self = Self(0);
    pub const ROSEMARY_SEED: Self = Self(1);
    pub const NASTURTIUM_SEED: Self = Self(2);
    pub const WOAD_SEED: Self = Self(3);
    pub const LIMPWURT_SEED: Self = Self(4);
    pub const WHITE_LILY_SEED: Self = Self(5);
    pub const SCARECROW: Self = Self(6);
    pub const POTATO_SEED: Self = Self(7);
    pub const ONION_SEED: Self = Self(8);
    pub const CABBAGE_SEED: Self = Self(9);
    pub const TOMATO_SEED: Self = Self(10);
    pub const SWEETCORN_SEED: Self = Self(11);
    pub const STRAWBERRY_SEED: Self = Self(12);
    pub const WATERMELON_SEED: Self = Self(13);
    pub const BARLEY_SEED: Self = Self(14);
    pub const HAMMERSTONE_SEED: Self = Self(15);
    pub const ASGARNIAN_SEED: Self = Self(16);
    pub const JUTE_SEED: Self = Self(17);
    pub const YANILLIAN_SEED: Self = Self(18);
    pub const KRANDORIAN_SEED: Self = Self(19);
    pub const WILDBLOOD_SEED: Self = Self(20);
    pub const OAK_SAPLING: Self = Self(21);
    pub const WILLOW_SAPLING: Self = Self(22);
    pub const MAPLE_SAPLING: Self = Self(23);
    pub const YEW_SAPLING: Self = Self(24);
    pub const MAGIC_SAPLING: Self = Self(25);
    pub const APPLE_SAPLING: Self = Self(26);
    pub const BANANA_SAPLING: Self = Self(27);
    pub const ORANGE_SAPLING: Self = Self(28);
    pub const CURRY_SAPLING: Self = Self(29);
    pub const PINEAPPLE_SAPLING: Self = Self(30);
    pub const PAPAYA_SAPLING: Self = Self(31);
    pub const PALM_SAPLING: Self = Self(32);
    pub const REDBERRY_SEED: Self = Self(33);
    pub const CADAVABERRY_SEED: Self = Self(34);
    pub const DWELLBERRY_SEED: Self = Self(35);
    pub const JANGERBERRY_SEED: Self = Self(36);
    pub const WHITEBERRY_SEED: Self = Self(37);
    pub const POISON_IVY_SEED: Self = Self(38);
    pub const GUAM_SEED: Self = Self(39);
    pub const MARRENTILL_SEED: Self = Self(40);
    pub const TARROMIN_SEED: Self = Self(41);
    pub const HARRALANDER_SEED: Self = Self(42);
    pub const RANARR_SEED: Self = Self(43);
    pub const AVANTOE_SEED: Self = Self(44);
    pub const TOADFLAX_SEED: Self = Self(45);
    pub const IRIT_SEED: Self = Self(46);
    pub const KWUARM_SEED: Self = Self(47);
    pub const SNAPDRAGON_SEED: Self = Self(48);
    pub const CADANTINE_SEED: Self = Self(49);
    pub const LANTADYME_SEED: Self = Self(50);
    pub const DWARF_WEED_SEED: Self = Self(51);
    pub const TORSTOL_SEED: Self = Self(52);
    pub const GOUT_TUBER: Self = Self(53);
    pub const SPIRIT_WEED_SEED: Self = Self(54);
    pub const BELLADONNA_SEED: Self = Self(55);
    pub const MUSHROOM_SPORE: Self = Self(56);
    pub const CACTUS_SEED: Self = Self(57);
    pub const EVIL_TURNIP_SEED: Self = Self(58);
    pub const CALQUAT_SAPLING: Self = Self(59);
    pub const SPIRIT_SAPLING: Self = Self(60);
    /// `values()`.
    pub const COUNT: usize = 61;
    pub fn all() -> impl Iterator<Item = Self> {
        (0..Self::COUNT).map(Self)
    }
    pub fn row(self) -> &'static PlantableRow {
        &PLANTABLES[self.0]
    }
    pub fn ordinal(self) -> i32 {
        self.0 as i32
    }
    /// `Plantable.forItemID(id)` (the map keeps the last constant of an id).
    pub fn for_item_id(id: i32) -> Option<Self> {
        Self::all().filter(|p| p.row().item_id == id).last()
    }
}

pub static PLANTABLES: [PlantableRow; 61] = [
    PlantableRow {
        name: "MARIGOLD_SEED",
        item_id: 5096,
        display_name: "marigold seed",
        value: 8,
        stages: 4,
        planting_xp: 8.5,
        harvest_xp: 47.0,
        check_health_xp: 0.0,
        required_level: 2,
        applicable_patch: PatchType::FlowerPatch,
        harvest_item: 6010,
        protection_item: None,
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "ROSEMARY_SEED",
        item_id: 5097,
        display_name: "rosemary seed",
        value: 13,
        stages: 4,
        planting_xp: 12.0,
        harvest_xp: 66.5,
        check_health_xp: 0.0,
        required_level: 11,
        applicable_patch: PatchType::FlowerPatch,
        harvest_item: 6014,
        protection_item: None,
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "NASTURTIUM_SEED",
        item_id: 5098,
        display_name: "nasturtium seed",
        value: 18,
        stages: 4,
        planting_xp: 19.5,
        harvest_xp: 111.0,
        check_health_xp: 0.0,
        required_level: 24,
        applicable_patch: PatchType::FlowerPatch,
        harvest_item: 6012,
        protection_item: None,
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "WOAD_SEED",
        item_id: 5099,
        display_name: "woad seed",
        value: 23,
        stages: 4,
        planting_xp: 20.5,
        harvest_xp: 115.5,
        check_health_xp: 0.0,
        required_level: 25,
        applicable_patch: PatchType::FlowerPatch,
        harvest_item: 1793,
        protection_item: None,
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "LIMPWURT_SEED",
        item_id: 5100,
        display_name: "limpwurt seed",
        value: 28,
        stages: 4,
        planting_xp: 21.5,
        harvest_xp: 120.0,
        check_health_xp: 0.0,
        required_level: 26,
        applicable_patch: PatchType::FlowerPatch,
        harvest_item: 225,
        protection_item: None,
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "WHITE_LILY_SEED",
        item_id: 14589,
        display_name: "white lily seed",
        value: 37,
        stages: 4,
        planting_xp: 42.0,
        harvest_xp: 250.0,
        check_health_xp: 0.0,
        required_level: 52,
        applicable_patch: PatchType::FlowerPatch,
        harvest_item: 14583,
        protection_item: None,
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "SCARECROW",
        item_id: 6059,
        display_name: "scarecrow",
        value: 36,
        stages: -3,
        planting_xp: 0.0,
        harvest_xp: 0.0,
        check_health_xp: 0.0,
        required_level: 23,
        applicable_patch: PatchType::FlowerPatch,
        harvest_item: 6059,
        protection_item: None,
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "POTATO_SEED",
        item_id: 5318,
        display_name: "potato seed",
        value: 6,
        stages: 4,
        planting_xp: 8.0,
        harvest_xp: 9.0,
        check_health_xp: 0.0,
        required_level: 1,
        applicable_patch: PatchType::Allotment,
        harvest_item: 1942,
        protection_item: Some((6032, 2)),
        protection_flower: Some(Plantable::MARIGOLD_SEED),
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "ONION_SEED",
        item_id: 5319,
        display_name: "onion seed",
        value: 13,
        stages: 4,
        planting_xp: 9.5,
        harvest_xp: 10.5,
        check_health_xp: 0.0,
        required_level: 5,
        applicable_patch: PatchType::Allotment,
        harvest_item: 1957,
        protection_item: Some((5438, 1)),
        protection_flower: Some(Plantable::MARIGOLD_SEED),
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "CABBAGE_SEED",
        item_id: 5324,
        display_name: "cabbage seed",
        value: 20,
        stages: 4,
        planting_xp: 10.0,
        harvest_xp: 11.5,
        check_health_xp: 0.0,
        required_level: 7,
        applicable_patch: PatchType::Allotment,
        harvest_item: 1965,
        protection_item: Some((5458, 1)),
        protection_flower: Some(Plantable::ROSEMARY_SEED),
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "TOMATO_SEED",
        item_id: 5322,
        display_name: "tomato seed",
        value: 27,
        stages: 4,
        planting_xp: 12.5,
        harvest_xp: 14.0,
        check_health_xp: 0.0,
        required_level: 12,
        applicable_patch: PatchType::Allotment,
        harvest_item: 1982,
        protection_item: Some((5478, 2)),
        protection_flower: Some(Plantable::MARIGOLD_SEED),
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "SWEETCORN_SEED",
        item_id: 5320,
        display_name: "sweetcorn seed",
        value: 34,
        stages: 6,
        planting_xp: 17.0,
        harvest_xp: 19.0,
        check_health_xp: 0.0,
        required_level: 20,
        applicable_patch: PatchType::Allotment,
        harvest_item: 5986,
        protection_item: Some((5931, 10)),
        protection_flower: Some(Plantable::SCARECROW),
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "STRAWBERRY_SEED",
        item_id: 5323,
        display_name: "strawberry seed",
        value: 43,
        stages: 6,
        planting_xp: 26.0,
        harvest_xp: 29.0,
        check_health_xp: 0.0,
        required_level: 31,
        applicable_patch: PatchType::Allotment,
        harvest_item: 5504,
        protection_item: Some((5386, 1)),
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "WATERMELON_SEED",
        item_id: 5321,
        display_name: "watermelon seed",
        value: 52,
        stages: 8,
        planting_xp: 48.5,
        harvest_xp: 54.5,
        check_health_xp: 0.0,
        required_level: 47,
        applicable_patch: PatchType::Allotment,
        harvest_item: 5982,
        protection_item: Some((5970, 10)),
        protection_flower: Some(Plantable::NASTURTIUM_SEED),
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "BARLEY_SEED",
        item_id: 5305,
        display_name: "barley seed",
        value: 49,
        stages: 4,
        planting_xp: 8.5,
        harvest_xp: 9.5,
        check_health_xp: 0.0,
        required_level: 3,
        applicable_patch: PatchType::HopsPatch,
        harvest_item: 6006,
        protection_item: Some((6032, 3)),
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "HAMMERSTONE_SEED",
        item_id: 5307,
        display_name: "Hammerstone hop seed",
        value: 4,
        stages: 4,
        planting_xp: 9.0,
        harvest_xp: 10.0,
        check_health_xp: 0.0,
        required_level: 4,
        applicable_patch: PatchType::HopsPatch,
        harvest_item: 5994,
        protection_item: Some((6010, 1)),
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "ASGARNIAN_SEED",
        item_id: 5308,
        display_name: "Asgarnian hop seed",
        value: 11,
        stages: 5,
        planting_xp: 10.9,
        harvest_xp: 12.0,
        check_health_xp: 0.0,
        required_level: 8,
        applicable_patch: PatchType::HopsPatch,
        harvest_item: 5996,
        protection_item: Some((5458, 1)),
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "JUTE_SEED",
        item_id: 5306,
        display_name: "jute plant seed",
        value: 56,
        stages: 5,
        planting_xp: 13.0,
        harvest_xp: 14.5,
        check_health_xp: 0.0,
        required_level: 13,
        applicable_patch: PatchType::HopsPatch,
        harvest_item: 5931,
        protection_item: Some((6008, 6)),
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "YANILLIAN_SEED",
        item_id: 5309,
        display_name: "Yanillian hop seed",
        value: 19,
        stages: 6,
        planting_xp: 14.5,
        harvest_xp: 16.0,
        check_health_xp: 0.0,
        required_level: 16,
        applicable_patch: PatchType::HopsPatch,
        harvest_item: 5998,
        protection_item: Some((5968, 1)),
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "KRANDORIAN_SEED",
        item_id: 5310,
        display_name: "Krandorian hop seed",
        value: 28,
        stages: 7,
        planting_xp: 17.5,
        harvest_xp: 19.5,
        check_health_xp: 0.0,
        required_level: 21,
        applicable_patch: PatchType::HopsPatch,
        harvest_item: 6000,
        protection_item: Some((5478, 3)),
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "WILDBLOOD_SEED",
        item_id: 5311,
        display_name: "Wildblood hop seed",
        value: 38,
        stages: 8,
        planting_xp: 23.0,
        harvest_xp: 26.0,
        check_health_xp: 0.0,
        required_level: 28,
        applicable_patch: PatchType::HopsPatch,
        harvest_item: 6002,
        protection_item: Some((6012, 1)),
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "OAK_SAPLING",
        item_id: 5370,
        display_name: "oak sapling",
        value: 8,
        stages: 4,
        planting_xp: 14.0,
        harvest_xp: 0.0,
        check_health_xp: 467.3,
        required_level: 15,
        applicable_patch: PatchType::TreePatch,
        harvest_item: 6043,
        protection_item: Some((5968, 1)),
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "WILLOW_SAPLING",
        item_id: 5371,
        display_name: "willow sapling",
        value: 15,
        stages: 6,
        planting_xp: 25.0,
        harvest_xp: 0.0,
        check_health_xp: 1456.5,
        required_level: 30,
        applicable_patch: PatchType::TreePatch,
        harvest_item: 6045,
        protection_item: Some((5386, 1)),
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "MAPLE_SAPLING",
        item_id: 5372,
        display_name: "maple sapling",
        value: 24,
        stages: 8,
        planting_xp: 45.0,
        harvest_xp: 0.0,
        check_health_xp: 3403.4,
        required_level: 45,
        applicable_patch: PatchType::TreePatch,
        harvest_item: 6047,
        protection_item: Some((5396, 1)),
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "YEW_SAPLING",
        item_id: 5373,
        display_name: "yew sapling",
        value: 35,
        stages: 10,
        planting_xp: 81.0,
        harvest_xp: 0.0,
        check_health_xp: 7069.9,
        required_level: 60,
        applicable_patch: PatchType::TreePatch,
        harvest_item: 6049,
        protection_item: Some((6016, 10)),
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "MAGIC_SAPLING",
        item_id: 5374,
        display_name: "magic Tree sapling",
        value: 48,
        stages: 12,
        planting_xp: 145.5,
        harvest_xp: 0.0,
        check_health_xp: 13768.3,
        required_level: 75,
        applicable_patch: PatchType::TreePatch,
        harvest_item: 6051,
        protection_item: Some((5974, 25)),
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "APPLE_SAPLING",
        item_id: 5496,
        display_name: "apple tree sapling",
        value: 8,
        stages: 6,
        planting_xp: 22.0,
        harvest_xp: 8.5,
        check_health_xp: 1199.5,
        required_level: 27,
        applicable_patch: PatchType::FruitTreePatch,
        harvest_item: 1955,
        protection_item: Some((5986, 9)),
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "BANANA_SAPLING",
        item_id: 5497,
        display_name: "banana tree sapling",
        value: 35,
        stages: 6,
        planting_xp: 28.0,
        harvest_xp: 10.5,
        check_health_xp: 1750.5,
        required_level: 33,
        applicable_patch: PatchType::FruitTreePatch,
        harvest_item: 1963,
        protection_item: Some((5386, 4)),
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "ORANGE_SAPLING",
        item_id: 5498,
        display_name: "orange tree sapling",
        value: 72,
        stages: 6,
        planting_xp: 35.5,
        harvest_xp: 13.5,
        check_health_xp: 2470.2,
        required_level: 39,
        applicable_patch: PatchType::FruitTreePatch,
        harvest_item: 2108,
        protection_item: Some((5406, 3)),
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "CURRY_SAPLING",
        item_id: 5499,
        display_name: "curry tree sapling",
        value: 99,
        stages: 6,
        planting_xp: 40.0,
        harvest_xp: 15.0,
        check_health_xp: 2906.9,
        required_level: 42,
        applicable_patch: PatchType::FruitTreePatch,
        harvest_item: 5970,
        protection_item: Some((5416, 5)),
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "PINEAPPLE_SAPLING",
        item_id: 5500,
        display_name: "pineapple plant",
        value: 136,
        stages: 6,
        planting_xp: 57.0,
        harvest_xp: 21.5,
        check_health_xp: 4605.7,
        required_level: 51,
        applicable_patch: PatchType::FruitTreePatch,
        harvest_item: 2114,
        protection_item: Some((5982, 10)),
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "PAPAYA_SAPLING",
        item_id: 5501,
        display_name: "papaya tree sapling",
        value: 163,
        stages: 6,
        planting_xp: 72.0,
        harvest_xp: 27.0,
        check_health_xp: 6146.4,
        required_level: 57,
        applicable_patch: PatchType::FruitTreePatch,
        harvest_item: 5972,
        protection_item: Some((2114, 10)),
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "PALM_SAPLING",
        item_id: 5502,
        display_name: "palm tree sapling",
        value: 200,
        stages: 6,
        planting_xp: 110.5,
        harvest_xp: 41.5,
        check_health_xp: 10150.1,
        required_level: 68,
        applicable_patch: PatchType::FruitTreePatch,
        harvest_item: 5974,
        protection_item: Some((5972, 15)),
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "REDBERRY_SEED",
        item_id: 5101,
        display_name: "redberry bush seed",
        value: 5,
        stages: 5,
        planting_xp: 11.5,
        harvest_xp: 4.5,
        check_health_xp: 64.0,
        required_level: 10,
        applicable_patch: PatchType::BushPatch,
        harvest_item: 1951,
        protection_item: Some((5478, 4)),
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "CADAVABERRY_SEED",
        item_id: 5102,
        display_name: "cadavaberry bush seed",
        value: 15,
        stages: 6,
        planting_xp: 18.0,
        harvest_xp: 7.0,
        check_health_xp: 102.5,
        required_level: 22,
        applicable_patch: PatchType::BushPatch,
        harvest_item: 753,
        protection_item: Some((5968, 3)),
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "DWELLBERRY_SEED",
        item_id: 5103,
        display_name: "dwellberry bush seed",
        value: 26,
        stages: 7,
        planting_xp: 31.5,
        harvest_xp: 12.0,
        check_health_xp: 177.5,
        required_level: 36,
        applicable_patch: PatchType::BushPatch,
        harvest_item: 2126,
        protection_item: Some((5406, 3)),
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "JANGERBERRY_SEED",
        item_id: 5104,
        display_name: "jangerberry bush seed",
        value: 38,
        stages: 8,
        planting_xp: 50.5,
        harvest_xp: 19.0,
        check_health_xp: 284.5,
        required_level: 48,
        applicable_patch: PatchType::BushPatch,
        harvest_item: 247,
        protection_item: Some((5982, 6)),
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "WHITEBERRY_SEED",
        item_id: 5105,
        display_name: "whiteberry bush seed",
        value: 51,
        stages: 8,
        planting_xp: 78.0,
        harvest_xp: 29.0,
        check_health_xp: 437.5,
        required_level: 59,
        applicable_patch: PatchType::BushPatch,
        harvest_item: 239,
        protection_item: Some((6004, 8)),
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "POISON_IVY_SEED",
        item_id: 5106,
        display_name: "poison ivy bush seed",
        value: 197,
        stages: 8,
        planting_xp: 120.0,
        harvest_xp: 45.0,
        check_health_xp: 675.0,
        required_level: 70,
        applicable_patch: PatchType::BushPatch,
        harvest_item: 6018,
        protection_item: None,
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "GUAM_SEED",
        item_id: 5291,
        display_name: "guam seed",
        value: 4,
        stages: 4,
        planting_xp: 11.0,
        harvest_xp: 12.5,
        check_health_xp: 0.0,
        required_level: 9,
        applicable_patch: PatchType::HerbPatch,
        harvest_item: 199,
        protection_item: None,
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "MARRENTILL_SEED",
        item_id: 5292,
        display_name: "marrentill seed",
        value: 11,
        stages: 4,
        planting_xp: 13.5,
        harvest_xp: 15.0,
        check_health_xp: 0.0,
        required_level: 14,
        applicable_patch: PatchType::HerbPatch,
        harvest_item: 201,
        protection_item: None,
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "TARROMIN_SEED",
        item_id: 5293,
        display_name: "tarromin seed",
        value: 18,
        stages: 4,
        planting_xp: 16.0,
        harvest_xp: 18.0,
        check_health_xp: 0.0,
        required_level: 19,
        applicable_patch: PatchType::HerbPatch,
        harvest_item: 203,
        protection_item: None,
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "HARRALANDER_SEED",
        item_id: 5294,
        display_name: "harralander seed",
        value: 25,
        stages: 4,
        planting_xp: 21.5,
        harvest_xp: 24.0,
        check_health_xp: 0.0,
        required_level: 26,
        applicable_patch: PatchType::HerbPatch,
        harvest_item: 205,
        protection_item: None,
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "RANARR_SEED",
        item_id: 5295,
        display_name: "ranarr seed",
        value: 32,
        stages: 4,
        planting_xp: 27.0,
        harvest_xp: 30.5,
        check_health_xp: 0.0,
        required_level: 32,
        applicable_patch: PatchType::HerbPatch,
        harvest_item: 207,
        protection_item: None,
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "AVANTOE_SEED",
        item_id: 5298,
        display_name: "avantoe seed",
        value: 39,
        stages: 4,
        planting_xp: 54.5,
        harvest_xp: 61.5,
        check_health_xp: 0.0,
        required_level: 50,
        applicable_patch: PatchType::HerbPatch,
        harvest_item: 211,
        protection_item: None,
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "TOADFLAX_SEED",
        item_id: 5296,
        display_name: "toadflax seed",
        value: 46,
        stages: 4,
        planting_xp: 34.0,
        harvest_xp: 38.5,
        check_health_xp: 0.0,
        required_level: 38,
        applicable_patch: PatchType::HerbPatch,
        harvest_item: 3049,
        protection_item: None,
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "IRIT_SEED",
        item_id: 5297,
        display_name: "irit seed",
        value: 53,
        stages: 4,
        planting_xp: 43.0,
        harvest_xp: 48.5,
        check_health_xp: 0.0,
        required_level: 44,
        applicable_patch: PatchType::HerbPatch,
        harvest_item: 209,
        protection_item: None,
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "KWUARM_SEED",
        item_id: 5299,
        display_name: "kwuarm seed",
        value: 68,
        stages: 4,
        planting_xp: 69.0,
        harvest_xp: 78.0,
        check_health_xp: 0.0,
        required_level: 56,
        applicable_patch: PatchType::HerbPatch,
        harvest_item: 213,
        protection_item: None,
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "SNAPDRAGON_SEED",
        item_id: 5300,
        display_name: "snapdragon seed",
        value: 75,
        stages: 4,
        planting_xp: 87.5,
        harvest_xp: 98.5,
        check_health_xp: 0.0,
        required_level: 62,
        applicable_patch: PatchType::HerbPatch,
        harvest_item: 3051,
        protection_item: None,
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "CADANTINE_SEED",
        item_id: 5301,
        display_name: "cadantine seed",
        value: 82,
        stages: 4,
        planting_xp: 106.5,
        harvest_xp: 120.0,
        check_health_xp: 0.0,
        required_level: 67,
        applicable_patch: PatchType::HerbPatch,
        harvest_item: 215,
        protection_item: None,
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "LANTADYME_SEED",
        item_id: 5302,
        display_name: "lantadyme seed",
        value: 89,
        stages: 4,
        planting_xp: 134.5,
        harvest_xp: 151.5,
        check_health_xp: 0.0,
        required_level: 73,
        applicable_patch: PatchType::HerbPatch,
        harvest_item: 2485,
        protection_item: None,
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "DWARF_WEED_SEED",
        item_id: 5303,
        display_name: "dwarf weed seed",
        value: 96,
        stages: 4,
        planting_xp: 170.5,
        harvest_xp: 192.0,
        check_health_xp: 0.0,
        required_level: 79,
        applicable_patch: PatchType::HerbPatch,
        harvest_item: 217,
        protection_item: None,
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "TORSTOL_SEED",
        item_id: 5304,
        display_name: "torstol seed",
        value: 103,
        stages: 4,
        planting_xp: 199.5,
        harvest_xp: 224.5,
        check_health_xp: 0.0,
        required_level: 85,
        applicable_patch: PatchType::HerbPatch,
        harvest_item: 219,
        protection_item: None,
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "GOUT_TUBER",
        item_id: 6311,
        display_name: "gout tuber",
        value: 192,
        stages: 4,
        planting_xp: 105.0,
        harvest_xp: 45.0,
        check_health_xp: 0.0,
        required_level: 29,
        applicable_patch: PatchType::HerbPatch,
        harvest_item: 3261,
        protection_item: None,
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "SPIRIT_WEED_SEED",
        item_id: 12176,
        display_name: "spirit weed seed",
        value: 204,
        stages: 4,
        planting_xp: 32.0,
        harvest_xp: 36.0,
        check_health_xp: 0.0,
        required_level: 36,
        applicable_patch: PatchType::HerbPatch,
        harvest_item: 12174,
        protection_item: None,
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "BELLADONNA_SEED",
        item_id: 5281,
        display_name: "belladonna seed",
        value: 4,
        stages: 4,
        planting_xp: 91.0,
        harvest_xp: 128.0,
        check_health_xp: 0.0,
        required_level: 63,
        applicable_patch: PatchType::BelladonnaPatch,
        harvest_item: 2398,
        protection_item: None,
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "MUSHROOM_SPORE",
        item_id: 5282,
        display_name: "mushroom spore",
        value: 4,
        stages: 6,
        planting_xp: 61.5,
        harvest_xp: 57.7,
        check_health_xp: 0.0,
        required_level: 53,
        applicable_patch: PatchType::MushroomPatch,
        harvest_item: 6004,
        protection_item: None,
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "CACTUS_SEED",
        item_id: 5280,
        display_name: "cactus seed",
        value: 8,
        stages: 7,
        planting_xp: 66.5,
        harvest_xp: 25.0,
        check_health_xp: 374.0,
        required_level: 55,
        applicable_patch: PatchType::CactusPatch,
        harvest_item: 6016,
        protection_item: None,
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "EVIL_TURNIP_SEED",
        item_id: 12148,
        display_name: "evil turnip seed",
        value: 4,
        stages: 1,
        planting_xp: 41.0,
        harvest_xp: 46.0,
        check_health_xp: 0.0,
        required_level: 42,
        applicable_patch: PatchType::EvilTurnipPatch,
        harvest_item: 12134,
        protection_item: None,
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "CALQUAT_SAPLING",
        item_id: 5503,
        display_name: "calquat tree sapling",
        value: 4,
        stages: 8,
        planting_xp: 130.5,
        harvest_xp: 48.5,
        check_health_xp: 12096.0,
        required_level: 72,
        applicable_patch: PatchType::CalquatTreePatch,
        harvest_item: 5980,
        protection_item: Some((6018, 8)),
        protection_flower: None,
        protection_item_secondary: None,
        protection_item_tertiary: None,
    },
    PlantableRow {
        name: "SPIRIT_SAPLING",
        item_id: 5375,
        display_name: "spirit tree sapling",
        value: 8,
        stages: 12,
        planting_xp: 199.5,
        harvest_xp: 0.0,
        check_health_xp: 19301.0,
        required_level: 83,
        applicable_patch: PatchType::SpiritTreePatch,
        harvest_item: 0,
        protection_item: Some((4012, 5)),
        protection_flower: None,
        protection_item_secondary: Some((4014, 1)),
        protection_item_tertiary: Some((9082, 1)),
    },
];

/// One `FarmingPatch` constant: its ordinal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FarmingPatch(pub usize);

#[allow(dead_code)]
impl FarmingPatch {
    pub const S_FALADOR_ALLOTMENT_NW: Self = Self(0);
    pub const S_FALADOR_ALLOTMENT_SE: Self = Self(1);
    pub const CATHERBY_ALLOTMENT_N: Self = Self(2);
    pub const CATHERBY_ALLOTMENT_S: Self = Self(3);
    pub const ARDOUGNE_ALLOTMENT_S: Self = Self(4);
    pub const ARDOUGNE_ALLOTMENT_N: Self = Self(5);
    pub const PORT_PHAS_ALLOTMENT_NW: Self = Self(6);
    pub const PORT_PHAS_ALLOTMENT_SE: Self = Self(7);
    pub const HARMONY_ISLAND_ALLOTMENT: Self = Self(8);
    pub const CATHERBY_HERB_CE: Self = Self(9);
    pub const S_FALADOR_HERB_NE: Self = Self(10);
    pub const ARDOUGNE_HERB_CE: Self = Self(11);
    pub const PORT_PHAS_HERB_NE: Self = Self(12);
    pub const TROLL_STRONGHOLD_HERB: Self = Self(13);
    pub const S_FALADOR_FLOWER_C: Self = Self(14);
    pub const CATHERBY_FLOWER_C: Self = Self(15);
    pub const ARDOUGNE_FLOWER_C: Self = Self(16);
    pub const PORT_PHAS_FLOWER_C: Self = Self(17);
    pub const WILDERNESS_FLOWER: Self = Self(18);
    pub const N_FALADOR_TREE: Self = Self(19);
    pub const TAVERLY_TREE: Self = Self(20);
    pub const GNOME_STRONGHOLD_TREE: Self = Self(21);
    pub const LUMBRIDGE_TREE: Self = Self(22);
    pub const VARROCK_TREE: Self = Self(23);
    pub const GNOME_STRONGHOLD_FRUIT_TREE: Self = Self(24);
    pub const CATHERBY_FRUIT_TREE: Self = Self(25);
    pub const TREE_GNOME_VILLAGE_FRUIT_TREE: Self = Self(26);
    pub const BRIMHAVEN_FRUIT_TREE: Self = Self(27);
    pub const LLETYA_FRUIT_TREE: Self = Self(28);
    pub const ENTRANA_HOPS: Self = Self(29);
    pub const LUMBRIDGE_HOPS: Self = Self(30);
    pub const MCGRUBOR_HOPS: Self = Self(31);
    pub const YANILLE_HOPS: Self = Self(32);
    pub const CHAMPIONS_GUILD_BUSH: Self = Self(33);
    pub const RIMMINGTON_BUSH: Self = Self(34);
    pub const ARDOUGNE_BUSH: Self = Self(35);
    pub const ETCETERIA_BUSH: Self = Self(36);
    pub const ETCETERIA_SPIRIT_TREE: Self = Self(37);
    pub const PORT_SARIM_SPIRIT_TREE: Self = Self(38);
    pub const KARAMJA_SPIRIT_TREE: Self = Self(39);
    pub const DRAYNOR_BELLADONNA: Self = Self(40);
    pub const CANIFIS_MUSHROOM: Self = Self(41);
    pub const ALKHARID_CACTUS: Self = Self(42);
    pub const EVIL_TURNIP: Self = Self(43);
    pub const CALQUAT_TREE: Self = Self(44);
    pub const COUNT: usize = 45;
    pub fn all() -> impl Iterator<Item = Self> {
        (0..Self::COUNT).map(Self)
    }
    pub fn name(self) -> &'static str {
        FARMING_PATCHES[self.0].0
    }
    pub fn varbit(self) -> i32 {
        FARMING_PATCHES[self.0].1
    }
    pub fn patch_type(self) -> PatchType {
        FARMING_PATCHES[self.0].2
    }
    pub fn ordinal(self) -> i32 {
        self.0 as i32
    }
    /// `FarmingPatch.patches[varbit]` (the map keeps the last constant of a varbit).
    pub fn for_varbit(varbit: i32) -> Option<Self> {
        Self::all().filter(|p| p.varbit() == varbit).last()
    }
}

pub static FARMING_PATCHES: [(&str, i32, PatchType); 45] = [
    ("S_FALADOR_ALLOTMENT_NW", 708, PatchType::Allotment),
    ("S_FALADOR_ALLOTMENT_SE", 709, PatchType::Allotment),
    ("CATHERBY_ALLOTMENT_N", 710, PatchType::Allotment),
    ("CATHERBY_ALLOTMENT_S", 711, PatchType::Allotment),
    ("ARDOUGNE_ALLOTMENT_S", 713, PatchType::Allotment),
    ("ARDOUGNE_ALLOTMENT_N", 712, PatchType::Allotment),
    ("PORT_PHAS_ALLOTMENT_NW", 714, PatchType::Allotment),
    ("PORT_PHAS_ALLOTMENT_SE", 715, PatchType::Allotment),
    ("HARMONY_ISLAND_ALLOTMENT", 3402, PatchType::Allotment),
    ("CATHERBY_HERB_CE", 781, PatchType::HerbPatch),
    ("S_FALADOR_HERB_NE", 780, PatchType::HerbPatch),
    ("ARDOUGNE_HERB_CE", 782, PatchType::HerbPatch),
    ("PORT_PHAS_HERB_NE", 783, PatchType::HerbPatch),
    ("TROLL_STRONGHOLD_HERB", 2788, PatchType::HerbPatch),
    ("S_FALADOR_FLOWER_C", 728, PatchType::FlowerPatch),
    ("CATHERBY_FLOWER_C", 729, PatchType::FlowerPatch),
    ("ARDOUGNE_FLOWER_C", 730, PatchType::FlowerPatch),
    ("PORT_PHAS_FLOWER_C", 731, PatchType::FlowerPatch),
    ("WILDERNESS_FLOWER", 5067, PatchType::FlowerPatch),
    ("N_FALADOR_TREE", 701, PatchType::TreePatch),
    ("TAVERLY_TREE", 700, PatchType::TreePatch),
    ("GNOME_STRONGHOLD_TREE", 2953, PatchType::TreePatch),
    ("LUMBRIDGE_TREE", 703, PatchType::TreePatch),
    ("VARROCK_TREE", 702, PatchType::TreePatch),
    (
        "GNOME_STRONGHOLD_FRUIT_TREE",
        704,
        PatchType::FruitTreePatch,
    ),
    ("CATHERBY_FRUIT_TREE", 707, PatchType::FruitTreePatch),
    (
        "TREE_GNOME_VILLAGE_FRUIT_TREE",
        705,
        PatchType::FruitTreePatch,
    ),
    ("BRIMHAVEN_FRUIT_TREE", 706, PatchType::FruitTreePatch),
    ("LLETYA_FRUIT_TREE", 4317, PatchType::FruitTreePatch),
    ("ENTRANA_HOPS", 717, PatchType::HopsPatch),
    ("LUMBRIDGE_HOPS", 718, PatchType::HopsPatch),
    ("MCGRUBOR_HOPS", 719, PatchType::HopsPatch),
    ("YANILLE_HOPS", 716, PatchType::HopsPatch),
    ("CHAMPIONS_GUILD_BUSH", 732, PatchType::BushPatch),
    ("RIMMINGTON_BUSH", 733, PatchType::BushPatch),
    ("ARDOUGNE_BUSH", 735, PatchType::BushPatch),
    ("ETCETERIA_BUSH", 734, PatchType::BushPatch),
    ("ETCETERIA_SPIRIT_TREE", 722, PatchType::SpiritTreePatch),
    ("PORT_SARIM_SPIRIT_TREE", 720, PatchType::SpiritTreePatch),
    ("KARAMJA_SPIRIT_TREE", 724, PatchType::SpiritTreePatch),
    ("DRAYNOR_BELLADONNA", 748, PatchType::BelladonnaPatch),
    ("CANIFIS_MUSHROOM", 746, PatchType::MushroomPatch),
    ("ALKHARID_CACTUS", 744, PatchType::CactusPatch),
    ("EVIL_TURNIP", 4291, PatchType::EvilTurnipPatch),
    ("CALQUAT_TREE", 726, PatchType::CalquatTreePatch),
];

/// `CompostType`, in declaration order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CompostType {
    None,
    Compost,
    Supercompost,
}
impl CompostType {
    pub const ALL: [Self; 3] = [Self::None, Self::Compost, Self::Supercompost];
    pub const fn name(self) -> &'static str {
        match self {
            Self::None => "NONE",
            Self::Compost => "COMPOST",
            Self::Supercompost => "SUPERCOMPOST",
        }
    }
    pub fn ordinal(self) -> i32 {
        self as i32
    }
}

/// `FarmingPatch.patchNodes`, in the order the companion's `init` adds them.
pub fn patch_nodes() -> Vec<i32> {
    let mut nodes = Vec::new();
    nodes.extend(8550..=8557); // allotment wrappers
    nodes.extend(7847..=7853); // flower patch wrappers
    nodes.extend(8150..=8156); // herb patch wrappers
    nodes.extend(8388..=8391); // tree patches
    nodes.push(19147); // tree patch
    nodes.extend(7962..=7965); // fruit trees
    nodes.extend(8173..=8176); // hops
    nodes.extend(7577..=7580); // bush
    nodes.push(23760); // evil turnip
    nodes.push(7572); // belladonna
    nodes.push(8337); // mushroom
    nodes.push(27197); // jade vine
    nodes.push(7771); // cactus
    nodes.push(7807); // calquat
    nodes.extend(8382..=8383); // spirit trees
    nodes.push(8338); // spirit tree
    nodes.push(18816); // death plateau wrapper
    nodes.push(21950); // harmony island allotment
    nodes.push(28919); // lletya fruit patch
    nodes
}
