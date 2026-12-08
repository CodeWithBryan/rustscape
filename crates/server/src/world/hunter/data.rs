//! The tables of `Traps`, its `TrapSetting` subclasses and `TrapNode`s,
//! `NetTrapSetting.NetTrap`, `HunterGear` and firemaking's `Log` ids (read by
//! `DeadfallSetting`), in the original's declaration order.

/// `Traps`' constants, by ordinal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Trap {
    BirdSnare,
    BoxTrap,
    RabbitSnare,
    ImpBox,
    DeadFall,
    NetTrap,
}
pub const TRAPS: [Trap; 6] = [
    Trap::BirdSnare,
    Trap::BoxTrap,
    Trap::RabbitSnare,
    Trap::ImpBox,
    Trap::DeadFall,
    Trap::NetTrap,
];

/// The `TrapSetting` class a trap's setting is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingClass {
    Plain,
    MagicBox,
    Deadfall,
    Net,
}

/// A `TrapSetting`'s fields.
pub struct Setting {
    pub class: SettingClass,
    pub node_ids: &'static [i32],
    /// `items` as (id, amount).
    pub items: &'static [(i32, i32)],
    pub object_ids: &'static [i32],
    pub bait_ids: &'static [i32],
    pub option: &'static str,
    pub level: i32,
    pub fail_id: i32,
    pub setup_animation: i32,
    pub dismantle_animation: i32,
    pub object_trap: bool,
}

/// The `TrapNode` class a node is (its `canCatch` override).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeClass {
    Plain,
    /// `BoxTrapNode` with its Summoning level.
    Box(i32),
    /// `NetTrapNode` with its Summoning level.
    Net(i32),
    /// `Traps$1`: the bird snare node that never catches.
    Never,
    /// `Traps$2`: the grenwall's box node, which sends a note first.
    Grenwall,
}

pub struct Node {
    pub class: NodeClass,
    pub npc_ids: &'static [i32],
    pub level: i32,
    pub experience: f64,
    pub object_ids: &'static [i32],
    pub rewards: &'static [(i32, i32)],
}

const BOX_OBJECTS: &[i32] = &[19188, 19189];
const NO_OBJECTS: &[i32] = &[];

const fn bird(
    npc: &'static [i32],
    level: i32,
    xp: f64,
    objects: &'static [i32],
    feather: i32,
) -> Node {
    Node {
        class: NodeClass::Plain,
        npc_ids: npc,
        level,
        experience: xp,
        object_ids: objects,
        rewards: match feather {
            10088 => &[(10088, 8), (9978, 1), (526, 1)],
            10090 => &[(10090, 8), (9978, 1), (526, 1)],
            10091 => &[(10091, 8), (9978, 1), (526, 1)],
            10089 => &[(10089, 8), (9978, 1), (526, 1)],
            10087 => &[(10087, 8), (9978, 1), (526, 1)],
            _ => &[(11525, 8), (9978, 1), (526, 1)],
        },
    }
}
const fn boxed(
    npc: &'static [i32],
    level: i32,
    xp: f64,
    reward: &'static [(i32, i32)],
    summoning: i32,
) -> Node {
    Node {
        class: NodeClass::Box(summoning),
        npc_ids: npc,
        level,
        experience: xp,
        object_ids: BOX_OBJECTS,
        rewards: reward,
    }
}
const fn net(
    npc: &'static [i32],
    level: i32,
    xp: f64,
    reward: &'static [(i32, i32)],
    summoning: i32,
) -> Node {
    Node {
        class: NodeClass::Net(summoning),
        npc_ids: npc,
        level,
        experience: xp,
        object_ids: NO_OBJECTS,
        rewards: reward,
    }
}
const fn fall(
    npc: &'static [i32],
    level: i32,
    xp: f64,
    objects: &'static [i32],
    reward: &'static [(i32, i32)],
) -> Node {
    Node {
        class: NodeClass::Plain,
        npc_ids: npc,
        level,
        experience: xp,
        object_ids: objects,
        rewards: reward,
    }
}

pub const BIRD_NODES: [Node; 6] = [
    bird(&[5073], 1, 34.0, &[19179, 19180], 10088),
    bird(&[5075], 5, 48.0, &[19183, 19184], 10090),
    bird(&[5076], 9, 61.0, &[19185, 19186], 10091),
    bird(&[5074], 11, 64.7, &[19181, 19182], 10089),
    bird(&[5072], 19, 95.2, &[19177, 19178], 10087),
    Node {
        class: NodeClass::Never,
        ..bird(&[7031], 39, 167.0, &[28931, 28930], 11525)
    },
];

pub const BOX_NODES: [Node; 24] = [
    boxed(&[5081], 27, 100.0, &[(10092, 1)], 1),
    boxed(&[6917], 27, 100.0, &[(12488, 1)], 10),
    boxed(&[7285], 27, 100.0, &[(12738, 1)], 10),
    boxed(&[7286], 27, 100.0, &[(12739, 1)], 10),
    boxed(&[7287], 27, 100.0, &[(12740, 1)], 10),
    boxed(&[7288], 27, 100.0, &[(12741, 1)], 10),
    boxed(&[6997], 27, 100.0, &[(12486, 1)], 80),
    boxed(&[7275], 27, 100.0, &[(12734, 1)], 80),
    boxed(&[7276], 27, 100.0, &[(12736, 1)], 80),
    boxed(&[6944], 27, 100.0, &[(12496, 1)], 95),
    boxed(&[7228], 27, 100.0, &[(12682, 1)], 95),
    boxed(&[7229], 27, 100.0, &[(12684, 1)], 95),
    boxed(&[7230], 27, 100.0, &[(12686, 1)], 95),
    boxed(&[7231], 27, 100.0, &[(12688, 1)], 95),
    boxed(&[7232], 27, 100.0, &[(12690, 1)], 95),
    boxed(&[7233], 27, 100.0, &[(12692, 1)], 95),
    boxed(&[7234], 27, 100.0, &[(12694, 1)], 95),
    boxed(&[7235], 27, 100.0, &[(12696, 1)], 95),
    boxed(&[7236], 27, 100.0, &[(12698, 1)], 95),
    boxed(&[7021, 7022, 7023], 48, 150.0, &[(12551, 1)], 1),
    boxed(&[5079], 53, 198.0, &[(10033, 1)], 1),
    boxed(&[5080], 63, 265.0, &[(10034, 1)], 1),
    boxed(&[7012, 7014], 66, 400.0, &[(12535, 1)], 1),
    Node {
        class: NodeClass::Grenwall,
        ..boxed(&[7010, 7011], 77, 0.0, &[(12539, 1)], 1)
    },
];

pub const IMP_NODES: [Node; 1] = [fall(
    &[708, 709, 1531],
    71,
    450.0,
    &[-1, 19226],
    &[(10027, 1)],
)];

pub const DEADFALL_NODES: [Node; 5] = [
    fall(
        &[5089],
        23,
        128.0,
        &[19213, 19214, 19218],
        &[(10113, 1), (526, 1)],
    ),
    fall(
        &[5088],
        33,
        168.0,
        &[19211, 19212, 19217],
        &[(10129, 1), (526, 1)],
    ),
    fall(
        &[5086],
        37,
        204.0,
        &[19208, 19208, 19217],
        &[(10105, 1), (526, 1)],
    ),
    fall(
        &[7039],
        44,
        200.0,
        &[28939, 28940, 28941],
        &[(12567, 1), (526, 1)],
    ),
    fall(
        &[5087],
        51,
        200.0,
        &[19209, 19210, 19216],
        &[(10109, 1), (526, 1)],
    ),
];

pub const NET_NODES: [Node; 9] = [
    net(&[5117], 29, 152.0, &[(10149, 1)], 1),
    net(&[5114], 47, 224.0, &[(10146, 1)], 1),
    net(&[6921], 29, 152.0, &[(12490, 1)], 60),
    net(&[7309], 29, 152.0, &[(12754, 1)], 60),
    net(&[7310], 29, 152.0, &[(12756, 1)], 60),
    net(&[7311], 29, 152.0, &[(12758, 1)], 60),
    net(&[7312], 29, 152.0, &[(12760, 1)], 60),
    net(&[5115], 59, 272.0, &[(10147, 1)], 1),
    net(&[5116], 67, 304.0, &[(10148, 1)], 1),
];

/// `NetTrap`: original, bent, failing, failed, catching, caught, net.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NetTrap {
    pub name: &'static str,
    pub original: i32,
    pub bent: i32,
    pub failing: i32,
    pub failed: i32,
    pub catching: i32,
    pub caught: i32,
    pub net: i32,
}
const fn nt(name: &'static str, v: [i32; 7]) -> NetTrap {
    NetTrap {
        name,
        original: v[0],
        bent: v[1],
        failing: v[2],
        failed: v[3],
        catching: v[4],
        caught: v[5],
        net: v[6],
    }
}
pub const NET_TRAPS: [NetTrap; 5] = [
    nt("GREEN", [19679, 19678, 19676, 19677, 19674, 19675, 19651]),
    nt("SQUIREL", [28564, 28563, 28752, 28753, 28750, 28751, 28566]),
    nt("ORANGE", [19652, 19650, 19657, 19656, 19655, 19654, 19665]),
    nt("RED", [19663, 19662, 19660, 19661, 19658, 19659, 19673]),
    nt("BLACK", [19671, 19670, 19668, 19669, 19666, 19667, 19681]),
];
/// `NetTrap.getIds()`: bent, caught, net and original of each.
pub const NET_OBJECT_IDS: [i32; 20] = [
    19678, 19675, 19651, 19679, 28563, 28751, 28566, 28564, 19650, 19654, 19665, 19652, 19662,
    19659, 19673, 19663, 19670, 19667, 19681, 19671,
];
pub fn net_for_id(id: i32) -> Option<&'static NetTrap> {
    NET_TRAPS.iter().find(|n| n.original == id)
}

pub const SETTINGS: [Setting; 6] = [
    Setting {
        class: SettingClass::Plain,
        node_ids: &[10006],
        items: &[(10006, 1)],
        object_ids: &[19175],
        bait_ids: &[],
        option: "lay",
        level: 1,
        fail_id: 19174,
        setup_animation: 5208,
        dismantle_animation: 5207,
        object_trap: false,
    },
    Setting {
        class: SettingClass::Plain,
        node_ids: &[10008],
        items: &[(10008, 1)],
        object_ids: &[19187],
        bait_ids: &[1963, 12579, 1869, 9996, 5972, 12535],
        option: "lay",
        level: 27,
        fail_id: 19192,
        setup_animation: 5208,
        dismantle_animation: 9726,
        object_trap: false,
    },
    Setting {
        class: SettingClass::Plain,
        node_ids: &[10031],
        items: &[(10031, 1)],
        object_ids: &[19333],
        bait_ids: &[],
        option: "lay",
        level: 27,
        fail_id: -1,
        setup_animation: 5208,
        dismantle_animation: 9726,
        object_trap: false,
    },
    Setting {
        class: SettingClass::MagicBox,
        node_ids: &[10025],
        items: &[(10025, 1)],
        object_ids: &[19223],
        bait_ids: &[1470, 1472, 1476, 1474],
        option: "activate",
        level: 27,
        fail_id: 19224,
        setup_animation: 5208,
        dismantle_animation: 9726,
        object_trap: false,
    },
    Setting {
        class: SettingClass::Deadfall,
        node_ids: &[28935, 19205],
        items: &[(946, 1)],
        object_ids: &[28937, 19206],
        bait_ids: &[10138, 6006, 12574, 341, 2132],
        option: "set-trap",
        level: 23,
        fail_id: -1,
        setup_animation: 5208,
        dismantle_animation: 9726,
        object_trap: true,
    },
    Setting {
        class: SettingClass::Net,
        node_ids: &[19652, 19663, 19671, 19679, 28564],
        items: &[(303, 1), (954, 1)],
        object_ids: &NET_OBJECT_IDS,
        bait_ids: &[10142, 10143, 10144, 10145],
        option: "set-trap",
        level: 29,
        fail_id: -1,
        setup_animation: 5215,
        dismantle_animation: 5207,
        object_trap: true,
    },
];

impl Trap {
    pub fn ordinal(self) -> usize {
        self as usize
    }
    pub fn name(self) -> &'static str {
        [
            "BIRD_SNARE",
            "BOX_TRAP",
            "RABBIT_SNARE",
            "IMP_BOX",
            "DEAD_FALL",
            "NET_TRAP",
        ][self as usize]
    }
    pub fn setting(self) -> &'static Setting {
        &SETTINGS[self as usize]
    }
    pub fn nodes(self) -> &'static [Node] {
        match self {
            Trap::BirdSnare => &BIRD_NODES,
            Trap::BoxTrap => &BOX_NODES,
            Trap::RabbitSnare => &[],
            Trap::ImpBox => &IMP_NODES,
            Trap::DeadFall => &DEADFALL_NODES,
            Trap::NetTrap => &NET_NODES,
        }
    }
    /// `Traps.forNode(node)`, by the node's id.
    pub fn for_node(id: i32) -> Option<Trap> {
        TRAPS.into_iter().find(|t| {
            let s = t.setting();
            s.node_ids.contains(&id)
                || s.object_ids.contains(&id)
                || t.nodes().iter().any(|n| n.object_ids.contains(&id))
                || s.fail_id == id
                || (*t == Trap::NetTrap
                    && NET_TRAPS.iter().any(|n| {
                        n.original == id
                            || n.failed == id
                            || n.net == id
                            || n.bent == id
                            || n.caught == id
                    }))
        })
    }
    /// `forNpc(npc)`: the node listing the NPC's id.
    pub fn for_npc(self, id: i32) -> Option<usize> {
        self.nodes().iter().position(|n| n.npc_ids.contains(&id))
    }
    /// `Traps.getNode(id)`.
    pub fn get_node(id: i32) -> Option<(Trap, usize)> {
        TRAPS
            .into_iter()
            .find_map(|t| t.for_npc(id).map(|n| (t, n)))
    }
}

/// `HunterNPC.getIds()`, in its order.
pub fn hunter_npc_ids() -> Vec<i32> {
    TRAPS
        .iter()
        .flat_map(|t| t.nodes().iter().flat_map(|n| n.npc_ids.iter().copied()))
        .collect()
}

/// `HunterGear`: chance rate and equipment.
pub const GEAR: [(f64, &[i32]); 9] = [
    (3.0, &[10075]),
    (5.0, &[10071]),
    (5.0, &[10069]),
    (10.0, &[10045, 10043, 10041]),
    (10.0, &[12568, 10063, 10061]),
    (10.0, &[10051, 10047, 10049]),
    (10.0, &[10039, 10035, 10037]),
    (8.0, &[10059, 10057]),
    (8.0, &[10065, 10067]),
];

/// firemaking `Log.values()`' log ids.
pub const LOGS: [i32; 18] = [
    1511, 2862, 1521, 1519, 6333, 10810, 1517, 6332, 12581, 1515, 1513, 13567, 10329, 10328, 7406,
    7405, 7404, 3125,
];

/// The imps of `HunterNPC`'s teleport rolls (`NPCs.IMP_708`, `IMP_709`, `IMP_1531`).
pub const IMPS: [i32; 3] = [708, 709, 1531];
/// `IMP_TELEPORT_CHANCE_ON_TICK` and `IMP_TELEPORT_CHANCE_ON_HIT`.
pub const IMP_TICK_CHANCE: i32 = 1000;
pub const IMP_HIT_CHANCE: i32 = 10;
