//! Desert Treasure in the live world (docs/desert-treasure.md, "The live
//! binding"): the quest's InteractionListener lambdas, MapAreas, NPC
//! behaviours, timers and queued scripts that no corpus checks, written
//! over the live world's services with the original's messages, ids,
//! checks and their order. Each original class and member here is named
//! at its function; what is left out is named in docs/desert-treasure.md.
//!
//! - The troll reunion (`ChatFatherAndMotherTrollDialogueFile`'s stage-13
//!   `queueScript(player, 0, SOFT)`): fade to black (component 120), six
//!   ticks, teleport to (2836, 3739, 0), one tick, fade from black (170),
//!   six ticks, close the overlay and open
//!   `ChatFatherAndMotherTrollAfterDialogueFile`.
//! - The bosses (Dessous, Fareed, Kamil, Damis) are NPCs made per player
//!   (`NPC.create`, no respawn, `target` the player), kept in
//!   [`DtWorld::bosses`] in place of the player's instance attribute and the
//!   NPC's `target` attribute; a logout clears the player's boss.
use super::{P, combat::Attr, host::Live};
use crate::scripts::Strength;
use crate::world::{
    activities::Host as _,
    combat_swing::{self as cs, BattleState, CombatStyle},
    content::{
        self, Actor, ApiContainer, ItemArg, Services,
        desert::{desert_treasure as q, dt, father_troll_dialogue as ft},
        listener::ListenerHost,
    },
    dialogue::{self as d, FacialExpression as F, File, FileBody, NodeHandle},
    dialogue_dsl::{Dialogue, api},
    doors::Location,
    interaction_listeners::{self as listeners, Function, FunctionKind},
    npc_behaviour as nb, zones,
};
use std::{collections::BTreeMap, sync::Arc};

/// A Desert Treasure script on a player's queue, or on an NPC's own
/// (`IceBlockFreed`, `DamisPower`).
#[derive(Clone, PartialEq, Eq)]
pub enum Script {
    /// The troll parents' fade back to their son.
    Reunion,
    /// The cave entrance's and exit's teleport after the crawl.
    Teleport([i32; 3]),
    /// DiamondOfBloodListeners' tomb script: Dessous made and attacking.
    Dessous,
    /// DiamondOfShadowListeners.pickAttempt's three locks.
    Lockpick,
    /// Father/MotherTrollBehavior.beforeDamageReceived's
    /// `queueScript(self, 1, NORMAL)` on the ice block: the freed troll's
    /// line, or with both freed the parents' chat, opened for the attacker:
    /// (the attacker, the father's block, both freed).
    IceBlockFreed(P, bool, bool),
    /// DamisBehavior.beforeDamageReceived's `queueScript(self, 2, NORMAL)`
    /// on the second form: its chat and attack speed 3.
    DamisPower,
}

impl Script {
    /// Whether the script runs on an NPC's own queue.
    pub fn on_npc(&self) -> bool {
        matches!(self, Script::IceBlockFreed(..) | Script::DamisPower)
    }
}

const LABEL: &str = "content.region.desert.quest.deserttreasure";
/// `Components.FADE_TO_BLACK_120`, `Components.FADE_FROM_BLACK_170`.
const FADE_TO_BLACK: i32 = 120;
const FADE_FROM_BLACK: i32 = 170;

fn bind(e: impl std::fmt::Debug) -> d::Error {
    d::Error::Binding(format!("{e:?}"))
}
fn serr(e: impl std::fmt::Debug) -> crate::scripts::Error {
    crate::scripts::Error::Binding(format!("Desert Treasure: {e:?}"))
}

impl Live {
    /// `queueScript(player, delay, strength) { ... }` of one of [`Script`].
    pub fn desert_treasure_queue(
        &mut self,
        p: &P,
        script: Script,
        delay: i32,
        strength: Strength,
    ) -> d::Result<()> {
        if script.on_npc() {
            let at = self.inner.ticks;
            self.content
                .desert_treasure
                .npc_scripts
                .push((p.clone(), at, delay, strength, script));
            return Ok(());
        }
        let body = super::scripts::Queued::DesertTreasure(script);
        let function = Function::new(FunctionKind::Void, LABEL, body);
        self.script_call(
            p,
            super::scripts::ScriptCall::Queue(function, delay, strength, false),
        )
        .map(|_| ())
        .map_err(bind)
    }

    fn dt_delay(&mut self, p: &P, ticks: i32) -> crate::scripts::Result<bool> {
        self.script_call(p, super::scripts::ScriptCall::Delay(ticks))
    }
    fn dt_stop(&mut self, p: &P) -> crate::scripts::Result<bool> {
        self.script_call(p, super::scripts::ScriptCall::Stop)
    }

    /// One stage of a queued [`Script`].
    pub fn desert_treasure_queued(
        &mut self,
        p: &P,
        script: Script,
        stage: i32,
    ) -> crate::scripts::Result<bool> {
        match script {
            Script::Reunion => self.reunion(p, stage),
            Script::Teleport(to) => {
                self.tele(p, to).map_err(serr)?;
                self.dt_stop(p)
            }
            Script::Dessous => self.rise_dessous(p),
            Script::Lockpick => self.lockpick(p, stage),
            Script::IceBlockFreed(attacker, father, chat) => {
                self.ice_block_freed(&attacker, father, chat)
                    .map_err(serr)?;
                self.dt_stop(p)
            }
            Script::DamisPower => {
                self.api_send_chat(Actor::Npc(p), "Now I show... you... my true power!", -1)
                    .map_err(serr)?;
                if let Some(row) = self.inner.npcs.rows.get_mut(&p.node()) {
                    row.properties.attack_speed = 3;
                }
                self.dt_stop(p)
            }
        }
    }

    /// Whether an NPC of the quest has its own queued script to run this
    /// tick (Entity.tick's preMovement): an ice block or Damis.
    pub fn desert_treasure_npc_queued(&mut self, npc: &P) -> bool {
        self.inner
            .npcs
            .rows
            .get(&npc.node())
            .is_some_and(|row| [FATHER_BLOCK, MOTHER_BLOCK, DAMIS_SECOND].contains(&row.id))
            && self
                .inner
                .state
                .scripts(&npc.0)
                .map(|s| !s.queue().is_empty())
                .unwrap_or(false)
    }

    /// [`Script::IceBlockFreed`]'s body.
    fn ice_block_freed(&mut self, attacker: &P, father: bool, chat: bool) -> d::Result<()> {
        if !self.inner.players.contains_key(&attacker.node()) {
            return Ok(());
        }
        if chat {
            let file = File::new(ft::Chat);
            return api::open_dialogue(self, &attacker.0, &Dialogue::File(file), &[]);
        }
        let (id, text) = if father {
            (ft::TROLL_FATHER, ft::FATHER_LINES.freed_alone)
        } else {
            (
                ft::TROLL_MOTHER,
                "Wow, thanks for breaking me out of that ice! But please, my husband is still trapped in there!",
            )
        };
        self.content_send_npc_dialogue(attacker, id, F::OldCalmTalk2, false, text)?;
        self.inner.drain(attacker);
        Ok(())
    }

    fn reunion(&mut self, p: &P, stage: i32) -> crate::scripts::Result<bool> {
        match stage {
            0 => {
                self.close_overlay(&p.0).map_err(serr)?;
                self.open_overlay(&p.0, FADE_TO_BLACK).map_err(serr)?;
                self.dt_delay(p, 6)
            }
            1 => {
                self.set_teleport_location_of(p.node(), [2836, 3739, 0])
                    .map_err(serr)?;
                self.dt_delay(p, 1)
            }
            2 => {
                self.open_overlay(&p.0, FADE_FROM_BLACK).map_err(serr)?;
                self.dt_delay(p, 6)
            }
            3 => {
                self.close_overlay(&p.0).map_err(serr)?;
                let file = File::new(ft::ChatAfter);
                api::open_dialogue(self, &p.0, &Dialogue::File(file), &[]).map_err(serr)?;
                self.dt_stop(p)
            }
            _ => self.dt_stop(p),
        }
    }
}

impl ft::Host for Live {
    fn troll_reunion_queue(&mut self, player: &NodeHandle) -> d::Result<()> {
        self.desert_treasure_queue(&P(player.clone()), Script::Reunion, 0, Strength::Soft)
    }
}

/// The four bosses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Boss {
    Dessous,
    Fareed,
    Kamil,
    Damis,
}

impl Boss {
    fn of(id: i32) -> Option<Boss> {
        match id {
            DESSOUS | DESSOUS_RANGED => Some(Boss::Dessous),
            FAREED => Some(Boss::Fareed),
            KAMIL => Some(Boss::Kamil),
            DAMIS | DAMIS_SECOND => Some(Boss::Damis),
            _ => None,
        }
    }
    /// The tick's farewell message (`disappearing`).
    fn farewell(self) -> &'static str {
        match self {
            Boss::Dessous => "Dessous returns to his grave, bored of toying with you.",
            Boss::Fareed => "Fareed has lost interest in you, and returned to his flames.",
            Boss::Kamil => "Kamil vanishes on an icy wind...",
            Boss::Damis => "Damis has vanished once more into the shadows...",
        }
    }
}

/// One boss made for a player.
#[derive(Clone)]
pub struct Spawned {
    pub boss: Boss,
    pub npc: P,
    pub target: P,
    pub spawn: [i32; 3],
    /// The walk radius the tick compares with (`walkRadius`, Kamil's
    /// `walkRadius * 1.5`).
    pub radius: i32,
    pub disappearing: bool,
}

/// Desert Treasure's live state.
#[derive(Default)]
pub struct DtWorld {
    /// The bosses by their NPC's node.
    pub bosses: BTreeMap<usize, Spawned>,
    /// The standing torches' timers: (player, the tick it runs at, the
    /// torch's index in [`TORCHES`]).
    pub torches: Vec<(P, i32, usize)>,
    /// The NPC scripts a behaviour queued during a player's tick (the
    /// canonical state is the script host's then): (the NPC, the tick it
    /// was asked for, delay, strength, the script), handed to the NPC's
    /// queue as the next tick starts with that tick (`ScriptCall::QueueFrom`).
    pub npc_scripts: Vec<(P, i32, i32, Strength, Script)>,
}

pub const DESSOUS: i32 = 1914;
pub const DESSOUS_RANGED: i32 = 1915;
pub const FAREED: i32 = 1977;
pub const KAMIL: i32 = 1913;
pub const DAMIS: i32 = 1974;
pub const DAMIS_SECOND: i32 = 1975;
/// The ice blocks' base NPCs (FatherTrollBehavior's `ICE_TROLL_1943`,
/// MotherTrollBehavior's `ICE_BLOCK_1945`).
pub const FATHER_BLOCK: i32 = 1943;
pub const MOTHER_BLOCK: i32 = 1945;

const BLOOD_DIAMOND: i32 = 4670;
const ICE_DIAMOND: i32 = 4671;
const SMOKE_DIAMOND: i32 = 4672;
const SHADOW_DIAMOND: i32 = 4673;
const SPICE: i32 = 2007;
const GARLIC_POWDER: i32 = 4668;
const GARLIC: i32 = 1550;
const TINDERBOX: i32 = 590;
const WARM_KEY: i32 = 4656;
const LOCKPICK: i32 = 1523;
const GILDED_CROSS: i32 = 4674;
const RING_OF_VISIBILITY: i32 = 4657;
const CHOCOLATE_CAKE: i32 = 1897;
const SPIKED_BOOTS: i32 = 3107;
const BLESSED_POT_FULL: i32 = 4667;
const MAGIC: i32 = 6;
const FIREMAKING: i32 = 11;
const THIEVING: i32 = 17;
use q::ATTR_UNLOCKED_GATE;
/// The diamonds' inserted attributes (`attribute*DiamondInserted`).
const INSERTED: [&str; 4] = [
    q::ATTR_BLOOD_INSERTED,
    q::ATTR_SMOKE_INSERTED,
    q::ATTR_ICE_INSERTED,
    q::ATTR_SHADOW_INSERTED,
];

/// The pot conversions of DiamondOfBloodListeners: (used, with, the
/// message, the pot made).
const POTS: [(i32, i32, &str, i32); 8] = [
    (4660, SPICE, "You add some spices to the pot.", 4664),
    (
        4660,
        GARLIC_POWDER,
        "You add some crushed garlic to the pot.",
        4662,
    ),
    (4662, SPICE, "You add some spices to the pot.", 4666),
    (
        4664,
        GARLIC_POWDER,
        "You add some crushed garlic to the pot.",
        4666,
    ),
    (4661, SPICE, "You add some spices to the pot.", 4665),
    (
        4661,
        GARLIC_POWDER,
        "You add some crushed garlic to the pot.",
        4663,
    ),
    (4663, SPICE, "You add some spices to the pot.", 4667),
    (
        4665,
        GARLIC_POWDER,
        "You add some crushed garlic to the pot.",
        4667,
    ),
];
const GARLIC_POTS: [i32; 8] = [4660, 4661, 4662, 4663, 4664, 4665, 4666, 4667];

/// The standing torches: (their two scenery ids, the varbit, the timer's
/// identifier, the burn-out message).
pub const TORCHES: [([i32; 2], i32, &str, &str); 4] = [
    (
        [6406, 6413],
        q::VARBIT_TORCH_NE,
        "deserttreasureNEtorch",
        "The North-east torch burns out...",
    ),
    (
        [6408, 6414],
        q::VARBIT_TORCH_SE,
        "deserttreasureSEtorch",
        "The South-east torch burns out...",
    ),
    (
        [6410, 6415],
        q::VARBIT_TORCH_SW,
        "deserttreasureSWtorch",
        "The South-west torch burns out...",
    ),
    (
        [6412, 6416],
        q::VARBIT_TORCH_NW,
        "deserttreasureNWtorch",
        "The North-west torch burns out...",
    ),
];
/// `secondsToTicks(150)`.
const TORCH_TICKS: i32 = 250;

/// The obelisks: (the scenery, its diamond, its varbit, the diamond's
/// index in [`INSERTED`]).
const OBELISKS: [(i32, i32, i32, usize); 4] = [
    (6483, BLOOD_DIAMOND, q::VARBIT_BLOOD_OBELISK, 0),
    (6486, SMOKE_DIAMOND, q::VARBIT_SMOKE_OBELISK, 1),
    (6489, ICE_DIAMOND, q::VARBIT_ICE_OBELISK, 2),
    (6492, SHADOW_DIAMOND, q::VARBIT_SHADOW_OBELISK, 3),
];

/// The pyramid's ladders: (scenery, option, destination).
const LADDERS: [(i32, &str, [i32; 3]); 8] = [
    (6497, "climb-down", [2913, 4954, 3]),
    (6504, "climb-up", [3233, 2898, 0]),
    (6498, "climb-down", [2846, 4964, 2]),
    (6503, "climb-up", [2909, 4963, 3]),
    (6499, "climb-down", [2782, 4972, 1]),
    (6502, "climb-up", [2845, 4973, 2]),
    (6500, "climb-down", [3233, 9293, 0]),
    (6501, "climb-up", [2783, 4941, 1]),
];

/// The lambdas this module registers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lambda {
    /// DiamondOfBloodListeners: a pot conversion (its index in [`POTS`]).
    Pot(usize),
    /// DiamondOfBloodListeners: garlic on a pot.
    Garlic,
    /// DiamondOfBloodListeners: the blessed pot of blood on the tomb.
    Tomb,
    /// DiamondOfSmokeListeners: the burnt chest's "open".
    BurntChest,
    /// DiamondOfSmokeListeners: the gates 6451, 6452.
    SmokeGate,
    /// DiamondOfSmokeListeners: the dark hole's "enter".
    DarkHole,
    /// DiamondOfSmokeListeners: a tinderbox on a standing torch.
    Torch(usize),
    /// DiamondOfIceListeners: the chocolate cake on the troll child.
    Cake,
    /// DiamondOfIceListeners: the ice gates 5043, 5044.
    IceGate,
    /// DiamondOfIceListeners: the cave entrance 6441 and exit 6447.
    Cave([i32; 3]),
    /// DiamondOfIceListeners: the iced-over entrance 6446.
    IcedCave,
    /// DiamondOfIceListeners: the ice ledge 6455.
    IceLedge,
    /// DiamondOfIceListeners: the ice gates 6461, 6462.
    UpperIceGate,
    /// DiamondOfIceListeners: an ice block's "talk-to".
    BlockTalk,
    /// DiamondOfIceListeners: an ice block's "smash-ice".
    BlockSmash,
    /// DiamondOfShadowListeners: the hidden ladder 6561.
    ShadowLadder,
    /// DiamondOfShadowListeners: the ring of visibility's equip and unequip.
    RingEquip,
    RingUnequip,
    /// DiamondOfShadowListeners: the secure chest's "open" and the
    /// lockpick on it.
    SecureChest,
    LockpickChest,
    /// DesertTreasureListeners: a wrong diamond on an obelisk.
    WrongDiamond,
    /// DesertTreasureListeners: the right diamond (its index in
    /// [`OBELISKS`]).
    Obelisk(usize),
    /// DesertTreasureListeners: the pyramid entrances 6545, 6547.
    PyramidDoor,
    /// DesertTreasureListeners: a ladder (its index in [`LADDERS`]).
    Ladder(usize),
    /// DesertTreasureListeners: a sarcophagus's "search".
    Sarcophagus,
    /// DesertTreasureListeners: the backdoor tunnel 6481.
    Tunnel,
    /// DesertTreasureListeners: the portal 6551.
    Portal,
    /// DesertTreasureListeners: a mystical mirror's "look-into" (the
    /// cutscenes, refused by name).
    Mirror,
    /// RasoloTradeListeners: Rasolo's "trade".
    RasoloTrade,
}

/// A registered lambda (the registry's value).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DtLambda(pub Lambda);
impl crate::world::component_objects::NativeObject for DtLambda {}

/// The scanned classes this module installs.
const LISTENER_CLASSES: [&str; 5] = [
    "content.region.desert.quest.deserttreasure.DesertTreasureListeners",
    "content.region.desert.quest.deserttreasure.DiamondOfBloodListeners",
    "content.region.desert.quest.deserttreasure.DiamondOfSmokeListeners",
    "content.region.desert.quest.deserttreasure.DiamondOfIceListeners",
    "content.region.desert.quest.deserttreasure.DiamondOfShadowListeners",
];
const RASOLO_TRADE_CLASS: &str = "content.region.desert.quest.deserttreasure.RasoloTradeListeners";

type R<T> = std::result::Result<T, String>;

fn s(e: impl std::fmt::Debug) -> String {
    format!("{e:?}")
}

/// `Location.withinDistance(other, dist)`: the same plane, each axis at most
/// `dist` apart.
fn within(a: [i32; 3], b: [i32; 3], dist: i32) -> bool {
    a[2] == b[2] && (a[0] - b[0]).abs() <= dist && (a[1] - b[1]).abs() <= dist
}

impl Live {
    /// The listeners of the scanned classes, the MapAreas and the bosses'
    /// behaviours (registered by id through [`behaviour_for`]).
    pub fn install_desert_treasure(&mut self) -> R<()> {
        let interfaces = crate::startup::scan::section("scan.contentInterfaces");
        let casing = super::global::RootCasing;
        let registry = self.item_actions.listeners.clone();
        let opts = |o: &[&str]| -> Vec<Vec<u16>> { o.iter().map(|o| d::text(o)).collect() };
        let f =
            |kind: FunctionKind, l: Lambda| Function::new(kind, LISTENER_CLASSES[0], DtLambda(l));
        let (item, scenery, npc) = (
            listeners::Kind::Item.ordinal(),
            listeners::Kind::Scenery.ordinal(),
            listeners::Kind::Npc.ordinal(),
        );
        let on = |ids: &[i32], kind: i32, o: &[&str], l: Lambda| {
            registry
                .add_ids(&casing, ids, kind, &opts(o), f(FunctionKind::On, l))
                .map_err(s)
        };
        let use_with = |kind: i32, used: i32, with: &[i32], l: Lambda| {
            registry
                .add_use_ids(kind, used, with, f(FunctionKind::UseWith, l))
                .map_err(s)
        };
        if interfaces.contains(&LISTENER_CLASSES[0]) {
            for id in [6423, 6425, 6427, 6429, 6431, 6433] {
                on(&[id], scenery, &["look-into"], Lambda::Mirror)?;
            }
            for (i, (obelisk, diamond, _, _)) in OBELISKS.iter().enumerate() {
                for other in [BLOOD_DIAMOND, ICE_DIAMOND, SMOKE_DIAMOND, SHADOW_DIAMOND] {
                    if other != *diamond {
                        use_with(scenery, other, &[*obelisk], Lambda::WrongDiamond)?;
                    }
                }
                use_with(scenery, *diamond, &[*obelisk], Lambda::Obelisk(i))?;
            }
            on(&[6545, 6547], scenery, &["open"], Lambda::PyramidDoor)?;
            for (i, (id, option, _)) in LADDERS.iter().enumerate() {
                on(&[*id], scenery, &[option], Lambda::Ladder(i))?;
            }
            on(
                &[6512, 6513, 6514, 6515, 6516, 6517],
                scenery,
                &["search"],
                Lambda::Sarcophagus,
            )?;
            on(&[6481], scenery, &["enter"], Lambda::Tunnel)?;
            on(&[6551], scenery, &["use"], Lambda::Portal)?;
        }
        if interfaces.contains(&LISTENER_CLASSES[1]) {
            for (i, (used, with, _, _)) in POTS.iter().enumerate() {
                use_with(item, *used, &[*with], Lambda::Pot(i))?;
            }
            for pot in GARLIC_POTS {
                use_with(item, pot, &[GARLIC], Lambda::Garlic)?;
            }
            use_with(scenery, BLESSED_POT_FULL, &[6437], Lambda::Tomb)?;
        }
        if interfaces.contains(&LISTENER_CLASSES[2]) {
            on(&[6420], scenery, &["open"], Lambda::BurntChest)?;
            on(&[6451, 6452], scenery, &["open"], Lambda::SmokeGate)?;
            on(&[31367], scenery, &["enter"], Lambda::DarkHole)?;
            for (i, (ids, _, _, _)) in TORCHES.iter().enumerate() {
                use_with(scenery, TINDERBOX, ids, Lambda::Torch(i))?;
            }
        }
        if interfaces.contains(&LISTENER_CLASSES[3]) {
            use_with(npc, CHOCOLATE_CAKE, &[1932], Lambda::Cake)?;
            on(&[5043, 5044], scenery, &["go-through"], Lambda::IceGate)?;
            on(&[6441], scenery, &["enter"], Lambda::Cave([2874, 3720, 0]))?;
            on(&[6446], scenery, &["enter"], Lambda::IcedCave)?;
            on(&[6447], scenery, &["enter"], Lambda::Cave([2867, 3719, 0]))?;
            on(&[6455], scenery, &["use"], Lambda::IceLedge)?;
            on(
                &[6461, 6462],
                scenery,
                &["go-through"],
                Lambda::UpperIceGate,
            )?;
            for block in [1944, 1946] {
                on(&[block], npc, &["talk-to"], Lambda::BlockTalk)?;
                on(&[block], npc, &["smash-ice"], Lambda::BlockSmash)?;
            }
        }
        if interfaces.contains(&LISTENER_CLASSES[4]) {
            on(&[6561], scenery, &["climb-down"], Lambda::ShadowLadder)?;
            registry
                .add_equip(
                    RING_OF_VISIBILITY,
                    f(FunctionKind::On, Lambda::RingEquip),
                    true,
                )
                .map_err(s)?;
            registry
                .add_equip(
                    RING_OF_VISIBILITY,
                    f(FunctionKind::On, Lambda::RingUnequip),
                    false,
                )
                .map_err(s)?;
            on(&[6448], scenery, &["open"], Lambda::SecureChest)?;
            use_with(scenery, LOCKPICK, &[6448], Lambda::LockpickChest)?;
        }
        if interfaces.contains(&RASOLO_TRADE_CLASS) {
            on(&[1972], npc, &["trade"], Lambda::RasoloTrade)?;
        }
        // IceAreaAttack, ShadowDungeonAttack and ShadowDungeonWarning (MapAreas).
        for (name, area, borders) in [
            (
                "content.region.desert.quest.deserttreasure.IceAreaAttack",
                Area::Ice,
                [2850, 3750, 2880, 3770],
            ),
            (
                "content.region.desert.quest.deserttreasure.ShadowDungeonAttack",
                Area::Shadow,
                [2731, 5085, 2748, 5097],
            ),
            (
                "content.region.desert.quest.deserttreasure.ShadowDungeonWarning",
                Area::ShadowWarning,
                [2726, 5072, 2728, 5072],
            ),
        ] {
            if !interfaces.contains(&name) {
                continue;
            }
            let zone = zones::Zone::new(Some(name), true, &[], AttackArea(area));
            let [a, b, c, dd] = borders;
            zone.register(self, &zones::Borders::new(a, b, c, dd))
                .map_err(s)?;
            zone.set_uid(zones::string_hash(name));
        }
        Ok(())
    }

    /// An `on` lambda `(player, node)` (or an equip listener's).
    pub fn desert_treasure_on(
        &mut self,
        lambda: Lambda,
        player: &super::items::Node,
        node: &super::items::Node,
    ) -> R<bool> {
        let super::items::Node::Player(player) = player else {
            return Err("Desert Treasure: a listener of a node that is not a player".into());
        };
        let p = P(player.clone());
        let result = self.dt_on(lambda, &p, node);
        self.inner.drain(&p);
        result.map_err(|e| format!("Desert Treasure {lambda:?}: {e:?}"))
    }

    /// An `onUseWith` lambda `(player, used, with)`.
    pub fn desert_treasure_use(
        &mut self,
        lambda: Lambda,
        player: &super::items::Node,
        used: &super::items::Node,
        with: &super::items::Node,
    ) -> R<bool> {
        let super::items::Node::Player(player) = player else {
            return Err("Desert Treasure: a use by a node that is not a player".into());
        };
        let p = P(player.clone());
        let result = self.dt_use(lambda, &p, used, with);
        self.inner.drain(&p);
        result.map_err(|e| format!("Desert Treasure {lambda:?}: {e:?}"))
    }

    fn msg(&mut self, p: &P, text: &str) -> d::Result<()> {
        self.inner.message(p, text).map_err(bind)
    }
    fn tele(&mut self, p: &P, at: [i32; 3]) -> d::Result<()> {
        self.set_teleport_location_of(p.node(), at).map_err(bind)
    }
    fn holds(&mut self, p: &P, id: i32) -> d::Result<bool> {
        self.api_in_inventory(&p.0, id, 1)
    }
    fn take(&mut self, p: &P, id: i32) -> d::Result<bool> {
        self.api_remove_item(&p.0, ItemArg::Id(id), ApiContainer::Inventory)
    }
    fn give(&mut self, p: &P, id: i32) -> d::Result<()> {
        self.api_add_item_or_drop(&p.0, id, 1)
    }
    fn lines(&mut self, p: &P, lines: &[&str]) -> d::Result<()> {
        // sendDialogueLines(player, *lines).
        let interpreter = self.interpreter_of(p);
        let l = content::java_plugin::lines(lines);
        interpreter.send_dialogue(self, Some(&l)).map(|_| ())
    }
    fn player_says(&mut self, p: &P, message: &str) -> d::Result<()> {
        // sendPlayerDialogue(player, msg, FRIENDLY):
        // dialogueInterpreter.sendDialogues(player, expr, *splitLines(msg)).
        let interpreter = self.interpreter_of(p);
        let split = crate::world::content_api::ui::split_lines(message, 54).map_err(bind)?;
        let lines = d::Lines::new(split.iter().map(|l| Some(d::text(l))).collect());
        interpreter
            .send_dialogues_for(
                self,
                Some(&d::Entity::Player(p.0.clone())),
                d::FacialExpression::or_unset(Some(F::Friendly)),
                &lines,
            )
            .map(|_| ())
    }
    fn stage_of(&mut self, p: &P) -> d::Result<i32> {
        dt::stage(self, &p.0)
    }
    fn sub(&mut self, p: &P, key: &str) -> d::Result<i32> {
        dt::sub_stage(self, &p.0, key)
    }
    fn set_sub(&mut self, p: &P, key: &str, value: i32) -> d::Result<()> {
        dt::set_sub_stage(self, &p.0, key, value)
    }
    fn scenery_of(node: &super::items::Node) -> d::Result<crate::world::doors::Handle> {
        match node {
            super::items::Node::Scenery(o) => Ok(o.clone()),
            _ => Err(d::Error::Null),
        }
    }
    fn location_of(&mut self, e: &P) -> d::Result<[i32; 3]> {
        let at = self.inner.state.node_location(e.node()).map_err(bind)?;
        Ok(at.ok_or(d::Error::Null)?.coordinates())
    }

    fn dt_on(&mut self, lambda: Lambda, p: &P, node: &super::items::Node) -> d::Result<bool> {
        match lambda {
            Lambda::Mirror => Err(content::refused(
                "the mystical mirrors' look-into cutscenes (DesertTreasureListeners' *MirrorLookCutscene)",
            )),
            Lambda::PyramidDoor => {
                if self.all_inserted(p)? {
                    let door = Self::scenery_of(node)?;
                    ListenerHost::handle_autowalk_door(self, &p.0, Some(&door))?;
                } else {
                    self.msg(p, "A mystical power has sealed this door...")?;
                }
                Ok(true)
            }
            Lambda::Ladder(i) => {
                self.tele(p, LADDERS[i].2)?;
                Ok(true)
            }
            Lambda::Sarcophagus => {
                self.msg(p, "You don't find anything interesting.")?;
                Ok(true)
            }
            Lambda::Tunnel => {
                if self.api_is_quest_complete(p)? {
                    self.tele(p, [3233, 9313, 0])?;
                } else {
                    self.msg(p, "This passage does not seem to lead anywhere...")?;
                }
                Ok(true)
            }
            Lambda::Portal => {
                self.tele(p, [3233, 2887, 0])?;
                Ok(true)
            }
            Lambda::BurntChest => {
                if self.torches_lit(p)? && self.sub(p, q::ATTR_SMOKE_STAGE)? == 0 {
                    self.set_sub(p, q::ATTR_SMOKE_STAGE, 1)?;
                }
                if self.sub(p, q::ATTR_SMOKE_STAGE)? >= 1 {
                    let chest = Self::scenery_of(node)?;
                    ListenerHost::replace_scenery(self, &chest, 6421, 2, None)?;
                    self.give(p, WARM_KEY)?;
                    self.msg(p, "You open the chest and take a key.")?;
                } else {
                    self.lines(
                        p,
                        &[
                            "There seems to be no way to open this chest. Engraved where the",
                            "keyhole should be is a message:",
                            "'Light the path, and find the key...'",
                        ],
                    )?;
                }
                Ok(true)
            }
            Lambda::SmokeGate => {
                self.smoke_gate(p, node)?;
                Ok(true)
            }
            Lambda::DarkHole => {
                self.lines(
                    p,
                    &[
                        "This hole leads to a maze of other passages. Without knowing where",
                        "you are headed, there's no chance of reaching anywhere interesting.",
                    ],
                )?;
                Ok(true)
            }
            Lambda::IceGate => {
                let stage = self.stage_of(p)?;
                if (stage == 9 && self.sub(p, q::ATTR_ICE_STAGE)? > 1) || stage >= 10 {
                    self.msg(p, "You squeeze through the large icy bars of the gate.")?;
                    let at = self.location_of(p)?;
                    self.tele(
                        p,
                        if at[0] > 2838 {
                            [2837, 3739, 0]
                        } else {
                            [2839, 3739, 0]
                        },
                    )?;
                } else {
                    self.lines(
                        p,
                        &[
                            "The bars are frozen tightly shut and a sturdy layer of ice prevents",
                            "you from slipping through.",
                        ],
                    )?;
                }
                Ok(true)
            }
            Lambda::Cave(to) => {
                // lock(player, 3), animate(player, 2796), then a SOFT script
                // after 3 ticks: the teleport. Here the teleport is queued as
                // that script.
                self.dt_lock(p, 3)?;
                self.dt_animate(p, 2796)?;
                self.desert_treasure_queue(p, Script::Teleport(to), 3, Strength::Soft)?;
                Ok(true)
            }
            Lambda::IcedCave => {
                self.msg(
                    p,
                    "The entrance to the cave is covered in too much ice to get through.",
                )?;
                Ok(true)
            }
            Lambda::IceLedge => {
                let stage = self.stage_of(p)?;
                if (stage == 9 && self.sub(p, q::ATTR_ICE_STAGE)? >= 3) || stage >= 10 {
                    if self.api_in_equipment(&p.0, SPIKED_BOOTS, 1)? {
                        self.tele(p, [2838, 3803, 1])?;
                    } else {
                        self.player_says(
                            p,
                            "I don't think I'll make much headway along that icy slope without some spiked boots...",
                        )?;
                    }
                } else {
                    self.msg(p, "You have not defeated Kamil yet.")?;
                }
                Ok(true)
            }
            Lambda::UpperIceGate => {
                self.tele(p, [2852, 3810, 2])?;
                Ok(true)
            }
            Lambda::BlockTalk => {
                self.lines(
                    p,
                    &[
                        "There is a thick layer of ice covering this troll.",
                        "You will have to find some way of shattering it.",
                    ],
                )?;
                Ok(true)
            }
            Lambda::BlockSmash => {
                // player.attack(node).
                let super::items::Node::Npc(n) = node else {
                    return Err(d::Error::Null);
                };
                self.combat_attack(p, &P(n.clone())).map_err(bind)?;
                Ok(true)
            }
            Lambda::ShadowLadder => {
                self.tele(p, [2630, 5072, 0])?;
                Ok(true)
            }
            Lambda::RingEquip => {
                let stage = self.stage_of(p)?;
                if (self.sub(p, q::ATTR_SHADOW_STAGE)? >= 3 && stage >= 9) || stage >= 10 {
                    self.set_varbit(&p.0, q::VARBIT_RING_OF_VISIBILITY, 1, false)?;
                    return Ok(true);
                }
                self.msg(
                    p,
                    "You need to complete part of Desert Treasure to equip this.",
                )?;
                Ok(false)
            }
            Lambda::RingUnequip => {
                self.set_varbit(&p.0, q::VARBIT_RING_OF_VISIBILITY, 0, false)?;
                Ok(true)
            }
            Lambda::SecureChest => {
                let sub = self.sub(p, q::ATTR_SHADOW_STAGE)?;
                if sub == 1 {
                    if self.holds(p, LOCKPICK)? {
                        let file = File::new(ChestDialogue);
                        api::open_dialogue(self, &p.0, &Dialogue::File(file), &[])?;
                    } else {
                        self.msg(p, "You need a lockpick in order to attempt this.")?;
                    }
                } else if (self.sub(p, q::ATTR_SHADOW_STAGE)? >= 2 && self.stage_of(p)? >= 9)
                    || self.stage_of(p)? >= 10
                {
                    if self.holds(p, GILDED_CROSS)? {
                        self.msg(p, "The chest is empty.")?;
                    } else {
                        let chest = Self::scenery_of(node)?;
                        ListenerHost::replace_scenery(self, &chest, 6449, 2, None)?;
                        self.msg(
                            p,
                            "Inside the chest, hidden under some rags, you find a Gilded Cross.",
                        )?;
                        self.give(p, GILDED_CROSS)?;
                    }
                } else {
                    self.player_says(
                        p,
                        "These bandits are hostile enough without me trying to rob them!",
                    )?;
                }
                Ok(true)
            }
            Lambda::RasoloTrade => {
                let super::items::Node::Npc(n) = node else {
                    return Err(d::Error::Null);
                };
                let id = d::Host::npc_id(self, &P(n.clone()))?;
                self.api_open_npc_shop(&p.0, id)?;
                Ok(true)
            }
            _ => Err(d::Error::Binding(format!(
                "{lambda:?} is a use-with lambda"
            ))),
        }
    }

    fn dt_use(
        &mut self,
        lambda: Lambda,
        p: &P,
        used: &super::items::Node,
        with: &super::items::Node,
    ) -> d::Result<bool> {
        match lambda {
            Lambda::Pot(i) => {
                let (pot, other, message, made) = POTS[i];
                self.msg(p, message)?;
                if self.take(p, pot)? && self.take(p, other)? {
                    self.give(p, made)?;
                }
                Ok(true)
            }
            Lambda::Garlic => {
                self.msg(
                    p,
                    "You need to crush the garlic before adding it to the pot.",
                )?;
                Ok(true)
            }
            Lambda::Tomb => {
                self.tomb(p, with)?;
                Ok(true)
            }
            Lambda::Torch(i) => {
                let (_, varbit, _, _) = TORCHES[i];
                if self.api_get_dyn_level(&p.0, FIREMAKING)? < 50 {
                    self.msg(p, "You need a firemaking level of 50 to light this torch.")?;
                    return Ok(true);
                }
                self.set_varbit(&p.0, varbit, 1, false)?;
                self.msg(p, "You light the torch.")?;
                if self.torches_lit(p)? {
                    self.msg(p, "The path is lit, now claim the key...")?;
                }
                // removeTimer, then registerTimer(StandingTorchTimer).
                let at = self.inner.ticks + TORCH_TICKS;
                let node = p.node();
                let torches = &mut self.content.desert_treasure.torches;
                torches.retain(|(o, _, t)| !(o.node() == node && *t == i));
                torches.push((p.clone(), at, i));
                Ok(true)
            }
            Lambda::Cake => {
                if self.take(p, CHOCOLATE_CAKE)? {
                    if self.sub(p, q::ATTR_ICE_STAGE)? == 0 {
                        self.set_sub(p, q::ATTR_ICE_STAGE, 1)?;
                    }
                    let super::items::Node::Npc(n) = with else {
                        return Err(d::Error::Null);
                    };
                    let file = File::new(CakeDialogue);
                    api::open_dialogue(
                        self,
                        &p.0,
                        &Dialogue::File(file),
                        &[d::Arg::Npc(P(n.clone()))],
                    )?;
                }
                Ok(true)
            }
            Lambda::WrongDiamond => {
                self.msg(p, "That doesn't appear to be the correct diamond...")?;
                Ok(true)
            }
            Lambda::Obelisk(i) => {
                let (_, diamond, varbit, index) = OBELISKS[i];
                if self.api_get_dyn_level(&p.0, MAGIC)? > 50 {
                    if self.take(p, diamond)? {
                        self.msg(p, "The diamond is absorbed into the pillar.")?;
                        self.set_varbit(&p.0, varbit, 1, false)?;
                        self.api_set_attribute(&p.0, INSERTED[index], content::Attr::Int(1))?;
                        if self.all_inserted(p)? {
                            self.msg(
                                p,
                                "The force preventing access to the Pyramid has now vanished.",
                            )?;
                            if self.stage_of(p)? == 9 {
                                dt::set_stage(self, &p.0, 10)?;
                            }
                        }
                    }
                } else {
                    self.msg(
                        p,
                        "You are not a powerful enough mage to breach the protective aura.",
                    )?;
                    self.msg(
                        p,
                        "You need a magic level of at least 50 to enter the Pyramid.",
                    )?;
                }
                Ok(true)
            }
            Lambda::LockpickChest => {
                let sub = self.sub(p, q::ATTR_SHADOW_STAGE)?;
                if sub == 1 {
                    let _ = used;
                    self.pick_attempt(p)?;
                } else if (self.sub(p, q::ATTR_SHADOW_STAGE)? >= 2 && self.stage_of(p)? >= 9)
                    || self.stage_of(p)? >= 10
                {
                    self.msg(p, "The chest is unlocked.")?;
                } else {
                    self.player_says(
                        p,
                        "These bandits are hostile enough without me trying to rob them!",
                    )?;
                }
                Ok(true)
            }
            _ => Err(d::Error::Binding(format!("{lambda:?} is an on lambda"))),
        }
    }

    fn all_inserted(&mut self, p: &P) -> d::Result<bool> {
        for key in INSERTED {
            if self.api_attribute_int_of(p, key, 0)? != 1 {
                return Ok(false);
            }
        }
        Ok(true)
    }
    fn dt_lock(&mut self, p: &P, ticks: i32) -> d::Result<()> {
        let state = &mut self.inner.state;
        let locks = state.locks(&p.0).map_err(bind)?;
        locks
            .lock(ticks, state, &mut crate::world::action_locks::Clock)
            .map(|_| ())
            .map_err(bind)
    }
    fn dt_animate(&mut self, p: &P, animation: i32) -> d::Result<()> {
        let animator = self.inner.canonical(p).animator.clone();
        animator
            .animate(
                &mut self.walk.animations,
                Some(crate::world::animation::Animation::new(animation)),
                None,
            )
            .map(|_| ())
            .map_err(bind)
    }
    fn set_npc_lifepoints(&mut self, npc: &P, value: i32) {
        if let Some(row) = self.inner.npcs.rows.get_mut(&npc.node()) {
            row.lifepoints = value;
        }
    }
    fn api_attribute_int_of(&mut self, p: &P, key: &str, default: i32) -> d::Result<i32> {
        match self.api_get_attribute(&p.0, key, None)? {
            Some(content::Attr::Int(v)) => Ok(v),
            _ => Ok(default),
        }
    }
    fn torches_lit(&mut self, p: &P) -> d::Result<bool> {
        for (_, varbit, _, _) in TORCHES {
            if self.get_varbit(&p.0, varbit)? != 1 {
                return Ok(false);
            }
        }
        Ok(true)
    }
    fn api_is_quest_complete(&mut self, p: &P) -> d::Result<bool> {
        use crate::world::content::lumbridge::rune_mysteries::{QuestCall, quest_value};
        Ok(quest_value(self, &p.0, q::DESERT_TREASURE, QuestCall::ApiIsComplete)? != 0)
    }

    /// The burnt-out torches (StandingTorchTimer.run) due this tick.
    pub fn desert_treasure_tick(&mut self) {
        let now = self.inner.ticks;
        let pending = std::mem::take(&mut self.content.desert_treasure.npc_scripts);
        for (npc, at, delay, strength, script) in pending {
            if !self.inner.node_active(npc.node()) {
                continue;
            }
            let body = super::scripts::Queued::DesertTreasure(script);
            let function = Function::new(FunctionKind::Void, LABEL, body);
            let call = super::scripts::ScriptCall::QueueFrom(at, function, delay, strength, false);
            if let Err(e) = self.script_call(&npc, call) {
                self.inner
                    .log_line(format!("Desert Treasure NPC queueScript: {e:?}"));
            }
        }
        let due: Vec<(P, usize)> = self
            .content
            .desert_treasure
            .torches
            .iter()
            .filter(|(_, at, _)| *at <= now)
            .map(|(p, _, i)| (p.clone(), *i))
            .collect();
        self.content
            .desert_treasure
            .torches
            .retain(|(_, at, _)| *at > now);
        for (p, i) in due {
            if !self.inner.players.contains_key(&p.node()) {
                continue;
            }
            let (_, varbit, _, message) = TORCHES[i];
            let _ = self.msg(&p, message);
            let _ = self.set_varbit(&p.0, varbit, 0, false);
            self.inner.drain(&p);
        }
    }

    /// A player left: its boss and its torch timers go.
    pub fn desert_treasure_logout(&mut self, node: usize) {
        self.content
            .desert_treasure
            .torches
            .retain(|(p, _, _)| p.node() != node);
        self.content.desert_treasure.npc_scripts.retain(
            |(_, _, _, _, s)| !matches!(s, Script::IceBlockFreed(a, ..) if a.node() == node),
        );
        let gone: Vec<P> = self
            .content
            .desert_treasure
            .bosses
            .values()
            .filter(|b| b.target.node() == node)
            .map(|b| b.npc.clone())
            .collect();
        for npc in gone {
            self.content.desert_treasure.bosses.remove(&npc.node());
            let _ = self.npc_clear(&npc.0);
        }
    }

    /// The player's boss of a kind (its instance attribute).
    fn boss_of(&self, p: &P, boss: Boss) -> Option<P> {
        self.content
            .desert_treasure
            .bosses
            .values()
            .find(|b| b.boss == boss && b.target.node() == p.node())
            .map(|b| b.npc.clone())
    }

    /// `NPC.create(id, at)`, `target = player`, `isRespawn = false`,
    /// `init()`, `attack(player)`, then the chat.
    fn spawn_boss(
        &mut self,
        p: &P,
        boss: Boss,
        id: i32,
        at: [i32; 3],
        radius: Option<i32>,
        chat: Option<&str>,
    ) -> d::Result<P> {
        let [x, y, z] = at;
        let npc = P(self
            .npc_construct_transient(id, Some(Location::new(x, y, z)), None)
            .map_err(bind)?);
        self.inner
            .set_attribute(npc.node(), "npc:no-respawn", Attr::Bool(true));
        if let Some(r) = radius
            && let Some(row) = self.inner.npcs.rows.get(&npc.node())
        {
            row.brain.fields.write().radius = r;
        }
        let walk_radius = self
            .inner
            .npcs
            .rows
            .get(&npc.node())
            .map_or(radius.unwrap_or(5), |row| row.brain.fields.read().radius);
        let walk_radius = if boss == Boss::Kamil {
            (f64::from(walk_radius) * 1.5) as i32
        } else {
            walk_radius
        };
        self.content.desert_treasure.bosses.insert(
            npc.node(),
            Spawned {
                boss,
                npc: npc.clone(),
                target: p.clone(),
                spawn: at,
                radius: walk_radius,
                disappearing: false,
            },
        );
        self.npc_init(npc.node()).map_err(bind)?;
        self.combat_attack(&npc, p).map_err(bind)?;
        if let Some(text) = chat {
            self.api_send_chat(Actor::Npc(&npc), text, -1)?;
        }
        Ok(npc)
    }

    /// DiamondOfBloodListeners' tomb lambda. The tomb's split
    /// (`replaceScenery` to 6438 for the animation's duration,
    /// `animateScenery` 1915), the eight bat projectiles and the jump-out
    /// projectile are not sent; the one-tick SOFT script's second stage
    /// (Dessous made at (3570, 3405, 0) facing north, not walking) runs as
    /// [`Script::Dessous`].
    fn tomb(&mut self, p: &P, _: &super::items::Node) -> d::Result<()> {
        if let Some(previous) = self.boss_of(p, Boss::Dessous) {
            self.content.desert_treasure.bosses.remove(&previous.node());
            self.npc_clear(&previous.0).map_err(bind)?;
        }
        self.msg(p, "You pour the blood from the pot onto the tomb.")?;
        self.take(p, BLESSED_POT_FULL)?;
        self.desert_treasure_queue(p, Script::Dessous, 1, Strength::Soft)
    }

    /// DiamondOfSmokeListeners' gate lambda.
    fn smoke_gate(&mut self, p: &P, node: &super::items::Node) -> d::Result<()> {
        let stage = self.stage_of(p)?;
        if stage == 9 {
            let unlocked = |live: &mut Live| -> d::Result<bool> {
                Ok(matches!(
                    live.api_get_attribute(&p.0, ATTR_UNLOCKED_GATE, None)?,
                    Some(content::Attr::Bool(true))
                ))
            };
            if !unlocked(self)? && self.holds(p, WARM_KEY)? && self.take(p, WARM_KEY)? {
                self.msg(p, "You unlock the gate and enter the room.")?;
                self.api_set_attribute(&p.0, ATTR_UNLOCKED_GATE, content::Attr::Bool(true))?;
            }
            if unlocked(self)? {
                let door = Self::scenery_of(node)?;
                let smoke = self.sub(p, q::ATTR_SMOKE_STAGE)?;
                if smoke == 1 && self.boss_of(p, Boss::Fareed).is_none() {
                    ListenerHost::handle_autowalk_door(self, &p.0, Some(&door))?;
                    self.spawn_boss(
                        p,
                        Boss::Fareed,
                        FAREED,
                        [3315, 9376, 0],
                        None,
                        Some("You dare trespass in my realm?"),
                    )?;
                } else if self.sub(p, q::ATTR_SMOKE_STAGE)? >= 100 {
                    ListenerHost::handle_autowalk_door(self, &p.0, Some(&door))?;
                    if !self.holds(p, SMOKE_DIAMOND)?
                        && !self.api_in_bank(&p.0, SMOKE_DIAMOND, 1)?
                    {
                        self.msg(p, "The Diamond of Smoke seems to have mystically found its way back here...")?;
                        self.ground_drop(p, SMOKE_DIAMOND, [3315, 9376, 0])?;
                    }
                }
            } else {
                self.msg(p, "The gate is locked.")?;
            }
        } else if (9..=100).contains(&stage) {
            let door = Self::scenery_of(node)?;
            ListenerHost::handle_autowalk_door(self, &p.0, Some(&door))?;
        } else {
            self.msg(p, "The gate is locked.")?;
        }
        Ok(())
    }

    /// `GroundItemManager.create(Item(id), at, player)`.
    fn ground_drop(&mut self, p: &P, id: i32, at: [i32; 3]) -> d::Result<()> {
        let item = d::Host::new_item(self, id)?;
        ListenerHost::ground_create(self, Some(&p.0), &item, at)
    }

    /// DiamondOfShadowListeners.pickAttempt: its SOFT script.
    fn pick_attempt(&mut self, p: &P) -> d::Result<()> {
        self.desert_treasure_queue(p, Script::Lockpick, 0, Strength::Soft)
    }

    /// `roll(player)`: `randomDouble(1.0, 100.0) <
    /// getSkillSuccessChance(52.0, 128.0, thieving)`.
    fn pick_roll(&mut self, p: &P) -> d::Result<bool> {
        let v = self.inner.generators.shared_next_double();
        let chance = 1.0 + (100.0 - 1.0) * v;
        let level = self.api_get_dyn_level(&p.0, THIEVING)?;
        Ok(chance < crate::world::gathering::random::skill_success_chance(52.0, 128.0, level))
    }

    fn lockpick(&mut self, p: &P, stage: i32) -> crate::scripts::Result<bool> {
        let fail = |live: &mut Live| -> d::Result<()> {
            live.take(p, LOCKPICK)?;
            live.msg(p, "...and fail. The locking mechanism has reset itself.")?;
            live.msg(
                p,
                "Your lock pick snapped while attempting to pick the lock.",
            )?;
            crate::world::combat_pulse::impact::manual_hit(
                live,
                p,
                Some(p),
                3,
                Some(crate::world::combat_pulse::HitsplatType::Normal),
            )
            .map_err(bind)?;
            super::combat::death::apply_poison(live, p, p, 6).map_err(bind)
        };
        let step = |live: &mut Live, text: &str| -> crate::scripts::Result<bool> {
            live.msg(p, text).map_err(serr)?;
            live.dt_delay(p, 1)
        };
        match stage {
            0 => step(self, "You attempt to pick the first lock..."),
            2 => step(self, "You attempt to pick the second lock..."),
            4 => step(self, "You attempt to pick the final lock..."),
            1 | 3 | 5 => {
                if self.pick_roll(p).map_err(serr)? {
                    let text = match stage {
                        1 => "...You successfully picked the first lock!",
                        3 => "...You successfully picked the second lock!",
                        _ => "You managed to pick the final lock.",
                    };
                    step(self, text)
                } else {
                    fail(self).map_err(serr)?;
                    self.dt_stop(p)
                }
            }
            6 => {
                if self.sub(p, q::ATTR_SHADOW_STAGE).map_err(serr)? == 1 {
                    self.set_sub(p, q::ATTR_SHADOW_STAGE, 2).map_err(serr)?;
                }
                self.dt_stop(p)
            }
            _ => self.dt_stop(p),
        }
    }

    fn rise_dessous(&mut self, p: &P) -> crate::scripts::Result<bool> {
        let npc = self
            .spawn_boss(p, Boss::Dessous, DESSOUS, [3570, 3405, 0], None, None)
            .map_err(serr)?;
        if let Some(row) = self.inner.npcs.rows.get(&npc.node()) {
            row.brain.fields.write().walks = false;
        }
        self.dt_stop(p)
    }

    /// The area's spawn (`areaEnter`).
    fn area_enter(&mut self, p: &P, area: Area) -> d::Result<()> {
        if area == Area::ShadowWarning {
            return self.shadow_warning_enter(p);
        }
        if self.stage_of(p)? != 9 {
            if area == Area::Shadow && self.sub(p, q::ATTR_SHADOW_STAGE)? >= 100 {
                self.shadow_diamond_back(p)?;
            }
            return Ok(());
        }
        match area {
            Area::Ice => {
                if self.sub(p, q::ATTR_ICE_STAGE)? == 2 && self.boss_of(p, Boss::Kamil).is_none() {
                    self.msg(p, "You can feel an evil presence nearby...")?;
                    self.spawn_boss(p, Boss::Kamil, KAMIL, [2857, 3754, 0], None, None)?;
                }
            }
            Area::ShadowWarning => {}
            Area::Shadow => {
                if self.sub(p, q::ATTR_SHADOW_STAGE)? == 3 && self.boss_of(p, Boss::Damis).is_none()
                {
                    self.spawn_boss(
                        p,
                        Boss::Damis,
                        DAMIS,
                        [2739, 5088, 0],
                        Some(30),
                        Some("You should have listened to me!"),
                    )?;
                }
            }
        }
        Ok(())
    }

    /// ShadowDungeonWarning.areaEnter: the walls' warning (only when the
    /// warning attribute is already true: the original's
    /// `getAttribute(entity, attributeDamisWarning, true)` reads it and sets
    /// nothing), and the Diamond of Shadow returned at stage 9 after Damis
    /// (shadow sub-stage 100), which ShadowDungeonAttack leaves to this area.
    fn shadow_warning_enter(&mut self, p: &P) -> d::Result<()> {
        if self.stage_of(p)? != 9 {
            return Ok(());
        }
        let shadow = self.sub(p, q::ATTR_SHADOW_STAGE)?;
        if shadow == 3
            && matches!(
                self.api_get_attribute(&p.0, q::ATTR_DAMIS_WARNING, None)?,
                Some(content::Attr::Bool(true))
            )
        {
            self.msg(p, "A voice seems to come from the walls around you;")?;
            self.msg(p, "'You... do not be... long in this... place")?;
            self.msg(
                p,
                "Turn... back now, or... prepare... to meet your... doom'",
            )?;
        } else if shadow == 100 {
            self.shadow_diamond_back(p)?;
        }
        Ok(())
    }

    fn shadow_diamond_back(&mut self, p: &P) -> d::Result<()> {
        if !self.holds(p, SHADOW_DIAMOND)? && !self.api_in_bank(&p.0, SHADOW_DIAMOND, 1)? {
            self.msg(
                p,
                "The Diamond of Shadow seems to have mystically found its way back here...",
            )?;
            self.ground_drop(p, SHADOW_DIAMOND, [2739, 5088, 0])?;
        }
        Ok(())
    }

    /// A boss behaviour's `tick` from `NPC.tick` (super::npcs).
    pub fn desert_treasure_boss_tick(&mut self, npc: &P) -> d::Result<bool> {
        self.boss_tick(npc)
    }

    /// A boss's `tick`: gone when its player is, or when it strays past its
    /// walk radius from its spawn (`poofClear`).
    fn boss_tick(&mut self, npc: &P) -> d::Result<bool> {
        let Some(spawned) = self
            .content
            .desert_treasure
            .bosses
            .get(&npc.node())
            .cloned()
        else {
            return Ok(true);
        };
        if spawned.disappearing {
            return Ok(true);
        }
        let player_here = self.inner.players.contains_key(&spawned.target.node());
        let at = self.location_of(npc)?;
        if !player_here || !within(at, spawned.spawn, spawned.radius) {
            if player_here {
                if let Some(b) = self.content.desert_treasure.bosses.get_mut(&npc.node()) {
                    b.disappearing = true;
                }
                self.msg(&spawned.target, spawned.boss.farewell())?;
                self.inner.drain(&spawned.target);
            }
            self.content.desert_treasure.bosses.remove(&npc.node());
            self.npc_clear(&npc.0).map_err(bind)?;
        }
        Ok(true)
    }

    fn boss_attackable(&mut self, npc: &P, attacker: &P) -> d::Result<bool> {
        if !self.inner.is_player_node(attacker.node()) {
            return Ok(false);
        }
        let target = self
            .content
            .desert_treasure
            .bosses
            .get(&npc.node())
            .map(|b| b.target.clone());
        if target.as_ref().is_some_and(|t| t.node() == attacker.node()) {
            return Ok(true);
        }
        self.msg(attacker, "It's not after you...")?;
        self.inner.drain(attacker);
        Ok(false)
    }

    fn boss_death(&mut self, npc: &P, killer: &P) -> d::Result<()> {
        let id = self.inner.npcs.rows.get(&npc.node()).map(|row| row.id);
        let spawned = self.content.desert_treasure.bosses.remove(&npc.node());
        if !self.inner.is_player_node(killer.node()) {
            return Ok(());
        }
        let p = killer;
        let Some(boss) = spawned.map(|b| b.boss).or_else(|| id.and_then(Boss::of)) else {
            return Ok(());
        };
        match boss {
            Boss::Dessous => {
                if self.sub(p, q::ATTR_BLOOD_STAGE)? == 2 {
                    self.set_sub(p, q::ATTR_BLOOD_STAGE, 3)?;
                }
                let file = File::new(DessousDead);
                api::open_dialogue(self, &p.0, &Dialogue::File(file), &[])?;
            }
            Boss::Kamil => {
                if self.sub(p, q::ATTR_ICE_STAGE)? == 2 {
                    self.set_sub(p, q::ATTR_ICE_STAGE, 3)?;
                    self.player_says(
                        p,
                        "Well, that must have been the 'bad man' that the troll kid was on about... His parents must be up ahead somewhere.",
                    )?;
                }
            }
            Boss::Fareed => {
                self.give(p, SMOKE_DIAMOND)?;
                self.msg(
                    p,
                    "You take the Diamond of Smoke from the ashes of the warrior.",
                )?;
                if self.sub(p, q::ATTR_SMOKE_STAGE)? == 1 {
                    self.set_sub(p, q::ATTR_SMOKE_STAGE, 100)?;
                }
            }
            Boss::Damis => {
                if id == Some(DAMIS_SECOND) && self.sub(p, q::ATTR_SHADOW_STAGE)? == 3 {
                    let at = self.location_of(npc)?;
                    self.ground_drop(p, SHADOW_DIAMOND, at)?;
                    self.set_sub(p, q::ATTR_SHADOW_STAGE, 100)?;
                }
            }
        }
        self.inner.drain(p);
        Ok(())
    }

    /// DamisBehavior.beforeDamageReceived: the first form's killing blow
    /// becomes the second form (1975) at full lifepoints.
    fn damis_damage(
        &mut self,
        npc: &P,
        attacker: &P,
        state: &mut BattleState<Live>,
    ) -> cs::Result<()> {
        use cs::Host as _;
        if !self.inner.is_player_node(attacker.node()) {
            return Ok(());
        }
        let id = self.inner.npcs.rows.get(&npc.node()).map(|row| row.id);
        let lifepoints = self.lifepoints(npc)?;
        if state.estimated_hit + state.secondary_hit.max(0) >= lifepoints && id == Some(DAMIS) {
            state.estimated_hit = lifepoints + 1;
            state.secondary_hit = -1;
            self.npc_transform(npc.node(), DAMIS_SECOND)
                .map_err(|e| cs::Error::Binding(format!("{e:?}")))?;
            let maximum = self.maximum_lifepoints(npc)?;
            self.set_npc_lifepoints(npc, maximum);
            self.api_send_chat(
                Actor::Npc(npc),
                "Armour... is for restraint, not... protection...",
                -1,
            )
            .map_err(|e| cs::Error::Binding(format!("{e:?}")))?;
            self.desert_treasure_queue(npc, Script::DamisPower, 2, Strength::Normal)
                .map_err(|e| cs::Error::Binding(format!("{e:?}")))?;
        }
        Ok(())
    }

    /// FatherTrollBehavior / MotherTrollBehavior.beforeDamageReceived.
    fn ice_block_damage(
        &mut self,
        npc: &P,
        attacker: &P,
        state: &mut BattleState<Live>,
        father: bool,
    ) -> cs::Result<()> {
        use cs::Host as _;
        if !self.inner.is_player_node(attacker.node()) {
            return Ok(());
        }
        let e = |e: d::Error| cs::Error::Binding(format!("{e:?}"));
        self.combat_stop_of(npc.node())?;
        self.combat_stop_of(attacker.node())?;
        let lifepoints = self.lifepoints(npc)?;
        if state.estimated_hit + state.secondary_hit.max(0) >= lifepoints {
            state.estimated_hit = lifepoints + 1;
            state.secondary_hit = -1;
            let maximum = self.maximum_lifepoints(npc)?;
            self.set_npc_lifepoints(npc, maximum);
            let (mine, other) = if father {
                (q::VARBIT_FROZEN_FATHER, q::VARBIT_FROZEN_MOTHER)
            } else {
                (q::VARBIT_FROZEN_MOTHER, q::VARBIT_FROZEN_FATHER)
            };
            self.set_varbit(&attacker.0, mine, 1, false).map_err(e)?;
            let chat = self.get_varbit(&attacker.0, other).map_err(e)? == 1;
            if chat {
                self.set_varbit(&attacker.0, q::VARBIT_CHILD_REUNITE, 4, false)
                    .map_err(e)?;
            }
            // queueScript(self, 1, NORMAL): the dialogue a tick later, from
            // the block's own queue.
            let script = Script::IceBlockFreed(attacker.clone(), father, chat);
            self.desert_treasure_queue(npc, script, 1, Strength::Normal)
                .map_err(e)?;
            self.inner.drain(attacker);
        }
        Ok(())
    }
}

/// Whether an entity's script queue holds a Desert Treasure script that runs
/// on an NPC's own queue ([`Script::on_npc`]).
pub fn holds_npc_script(state: &crate::world::player_walk::State, owner: &NodeHandle) -> bool {
    state.scripts(owner).is_ok_and(|processor| {
        processor.queue().iter().any(|script| {
            script.read().execution.as_ref().is_some_and(|f| {
                matches!(
                    f.value::<super::scripts::Queued>().as_deref(),
                    Some(super::scripts::Queued::DesertTreasure(s)) if s.on_npc()
                )
            })
        })
    })
}

fn cerr(e: d::Error) -> cs::Error {
    match e {
        d::Error::Null => cs::Error::Null,
        other => cs::Error::Binding(format!("{other:?}")),
    }
}

/// The quest's MapAreas: the two attack areas and the shadow dungeon's
/// warning.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Area {
    Ice,
    Shadow,
    ShadowWarning,
}

/// IceAreaAttack's, ShadowDungeonAttack's or ShadowDungeonWarning's MapArea
/// zone.
pub struct AttackArea(Area);
impl zones::Behavior<Live> for AttackArea {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn enter(
        &self,
        zone: &zones::Zone<Live>,
        host: &mut Live,
        entity: &crate::world::player_walk::NodeHandle,
    ) -> zones::Result<bool> {
        if host.inner.players.contains_key(&entity.node) {
            let p = P(entity.clone());
            let result = host.area_enter(&p, self.0);
            host.inner.drain(&p);
            result.map_err(|e| zones::Error::Binding(format!("{:?}.areaEnter: {e:?}", self.0)))?;
        }
        zones::base_enter(zone, host, entity)
    }
}

/// The bosses' and the ice blocks' behaviours.
pub struct LiveBoss(i32);
impl nb::Behaviour<Live> for LiveBoss {
    fn can_be_attacked_by(
        &self,
        h: &mut Live,
        npc: &P,
        attacker: &P,
        _: CombatStyle,
        _: bool,
    ) -> cs::Result<bool> {
        if matches!(self.0, FATHER_BLOCK | MOTHER_BLOCK) {
            return Ok(h.inner.is_player_node(attacker.node()));
        }
        h.boss_attackable(npc, attacker).map_err(cerr)
    }
    fn before_damage_received(
        &self,
        h: &mut Live,
        npc: &P,
        attacker: &P,
        state: &mut BattleState<Live>,
    ) -> cs::Result<()> {
        match self.0 {
            DAMIS | DAMIS_SECOND => h.damis_damage(npc, attacker, state),
            FATHER_BLOCK => h.ice_block_damage(npc, attacker, state, true),
            MOTHER_BLOCK => h.ice_block_damage(npc, attacker, state, false),
            _ => Ok(()),
        }
    }
    fn before_attack_finalized(
        &self,
        h: &mut Live,
        npc: &P,
        victim: &P,
        _: &mut BattleState<Live>,
    ) -> cs::Result<()> {
        // DamisBehavior: the second form drains 5 prayer points.
        let id = h.inner.npcs.rows.get(&npc.node()).map(|row| row.id);
        if id == Some(DAMIS_SECOND) {
            crate::world::combat_pulse::Host::decrement_prayer_points(h, victim, 5.0)?;
        }
        Ok(())
    }
    fn on_death_finished(&self, h: &mut Live, npc: &P, killer: &P) -> cs::Result<()> {
        if matches!(self.0, FATHER_BLOCK | MOTHER_BLOCK) {
            return Ok(());
        }
        h.boss_death(npc, killer).map_err(cerr)
    }
}

/// `IceTrollBehavior`'s ids (`ICE_TROLL_1936` to `ICE_TROLL_1942`).
pub const ICE_TROLLS: std::ops::RangeInclusive<i32> = 1936..=1942;

/// IceTrollBehavior.
pub struct IceTroll;
impl nb::Behaviour<Live> for IceTroll {
    fn on_death_finished(&self, h: &mut Live, _: &P, killer: &P) -> cs::Result<()> {
        h.ice_troll_killed(killer).map_err(cerr)
    }
}

impl Live {
    /// IceTrollBehavior.onDeathFinished: from stage 9 the first five kills
    /// each set the kill count and the cave entrance's varbit (378) to it.
    fn ice_troll_killed(&mut self, killer: &P) -> d::Result<()> {
        if !self.inner.is_player_node(killer.node()) || self.stage_of(killer)? < 9 {
            return Ok(());
        }
        let kills = self.api_attribute_int_of(killer, q::ATTR_TROLL_KILL_COUNT, 0)?;
        if kills < 5 {
            self.api_set_attribute(
                &killer.0,
                q::ATTR_TROLL_KILL_COUNT,
                content::Attr::Int(kills + 1),
            )?;
            let kills = self.api_attribute_int_of(killer, q::ATTR_TROLL_KILL_COUNT, 0)?;
            self.set_varbit(&killer.0, q::VARBIT_CAVE_ENTRANCE, kills, false)?;
            self.msg(
                killer,
                "A chunk of ice falls away from the cave entrance...",
            )?;
            self.inner.drain(killer);
        }
        Ok(())
    }
}

/// The behaviour `NPCBehavior.forId` answers for these ids.
pub fn behaviour_for(id: i32) -> Option<Arc<dyn nb::Behaviour<Live>>> {
    if ICE_TROLLS.contains(&id) {
        return Some(Arc::new(IceTroll));
    }
    matches!(
        id,
        DESSOUS
            | DESSOUS_RANGED
            | FAREED
            | KAMIL
            | DAMIS
            | DAMIS_SECOND
            | FATHER_BLOCK
            | MOTHER_BLOCK
    )
    .then(|| Arc::new(LiveBoss(id)) as Arc<dyn nb::Behaviour<Live>>)
}

fn file_player<H: d::Host>(host: &mut H, this: &File<H>, x: F, lines: &[&str]) -> d::Result<()> {
    this.player_expr(host, Some(x), &content::java_plugin::lines(lines))?;
    Ok(())
}

/// DessousMeleeBehavior.onDeathFinished's anonymous DialogueFile.
pub struct DessousDead;
impl FileBody<Live> for DessousDead {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn class_name(&self) -> &str {
        ""
    }
    fn handle(&self, host: &mut Live, this: &File<Live>, _: i32, _: i32) -> d::Result<()> {
        match this.stage(host)? {
            0 => {
                file_player(
                    host,
                    this,
                    F::Angry,
                    &[
                        "Well that's Dessous dead, but where is the Diamond he",
                        "was supposed to have?",
                    ],
                )?;
                this.set_stage(host, 1)
            }
            1 => {
                this.playerl(
                    host,
                    Some(F::Angry),
                    Some(&d::text(
                        "If Malak lied to me about it, he is going to pay!",
                    )),
                )?;
                this.set_stage(host, d::END_DIALOGUE)
            }
            _ => Ok(()),
        }
    }
}

/// DiamondOfIceListeners' cake lambda's anonymous DialogueFile.
pub struct CakeDialogue;
impl FileBody<Live> for CakeDialogue {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn class_name(&self) -> &str {
        ""
    }
    fn handle(&self, host: &mut Live, this: &File<Live>, _: i32, _: i32) -> d::Result<()> {
        match this.stage(host)? {
            0 => {
                file_player(
                    host,
                    this,
                    F::Friendly,
                    &[
                        "Hey there little troll...",
                        "Take this and dry those tears...",
                    ],
                )?;
                this.set_stage(host, 1)
            }
            1 => {
                this.npc_expr(
                    host,
                    Some(F::OldNearlyCrying),
                    &content::java_plugin::lines(&["(sniff)"]),
                )?;
                this.set_stage(host, d::END_DIALOGUE)
            }
            _ => Ok(()),
        }
    }
}

/// The secure chest's anonymous DialogueFile (DiamondOfShadowListeners).
pub struct ChestDialogue;
impl FileBody<Live> for ChestDialogue {
    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
    fn class_name(&self) -> &str {
        ""
    }
    fn handle(&self, host: &mut Live, this: &File<Live>, _: i32, button: i32) -> d::Result<()> {
        match this.stage(host)? {
            0 => {
                let l = content::java_plugin::lines(&[
                    "Your skill as a thief allows you to see some kind of elaborate booby",
                    "trapped locking mechanism on this chest.",
                ]);
                this.interpreter()
                    .ok_or(d::Error::Null)?
                    .send_dialogue(host, Some(&l))?;
                this.set_stage(host, 1)
            }
            1 => {
                let options = content::java_plugin::lines(&["Yes", "No"]);
                this.interpreter().ok_or(d::Error::Null)?.send_options(
                    host,
                    Some(d::text("Try to open the chest?")),
                    &options,
                )?;
                this.set_stage(host, 2)
            }
            2 => {
                this.end(host)?;
                if button == 1 {
                    let p = P(this.player().ok_or(d::Error::Null)?);
                    if host.holds(&p, LOCKPICK)? {
                        host.pick_attempt(&p)?;
                    } else {
                        host.msg(&p, "You need a lockpick in order to attempt this.")?;
                    }
                }
                Ok(())
            }
            _ => Ok(()),
        }
    }
}
