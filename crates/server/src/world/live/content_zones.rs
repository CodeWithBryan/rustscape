//! `ZoneMonitor.interact` for a scenery target, for the content zones the
//! original registers at start-up and this world does not install.
//!
//! The original asks every zone the player is in before a scenery option's
//! handler or listener runs (`InteractPlugin`'s walk, delayed and default
//! arrivals, `InteractionListeners.run`'s movement pulse), and a zone that
//! answers true takes the option. The live world installs only
//! ZoneBuilder.startup's zones in its monitors (super::region_zones), so a
//! player standing in Port Phasmatys was never asked of PhasmatysZone and
//! its scenery options reached their handlers directly (a door option
//! reached DoorManagingPlugin).
//!
//! Which zones are where comes from the booted original
//! (`world::zone_claims`, fixture `fixtures/zone-claims`). What each zone's
//! `interact` does with a scenery target is read from the pinned source,
//! class by class ([`RULES`]; docs/live-world-zones.md lists the reading):
//! it has no JVM corpus. A zone whose override can act on a scenery target
//! is a refusal by name for those targets, never a silent `false`; the one
//! ported branch is PhasmatysZone's bar trapdoor (7434 and 7435), which
//! swaps the trapdoor and still answers false, as the original does.
//!
//! Membership is the zone's recorded borders at the player's location
//! (`zone_claims::at`), not a monitor entry: the original's
//! `ZoneMonitor.updateLocation` enters a zone only when its `enter` answers
//! true, and the monitor keeps zones in the order the player entered them,
//! not the region's list order. Neither difference changes an answer
//! here: no zone in [`RULES`] answers true for a scenery target from a
//! ported branch, so the order only decides which refusal is named first.
use super::walk::Walk;
use crate::world::{
    doors::{Handle, Location},
    scenery::{self as builder, ReplaceMode},
    scenery_node, zone_claims,
};
use rs09_game_core::java_lower::lowercase_root;

/// What a zone's `interact` does with a scenery target.
#[derive(Clone, Copy, Debug)]
pub enum Scenery {
    /// Answers false, with no effect, for every scenery target.
    False,
    /// Acts (answers true or has an effect) on the first list's scenery
    /// ids under every option, and on the second list's ids only under the
    /// options their gate admits (the original's branch tests the option
    /// name; other options fall through to false). Ids match `getId()` or
    /// `getWrapper().getId()`; other ids answer false.
    Ids(&'static [i32], &'static [(i32, Gate)]),
    /// Answers true for every scenery target (DuelArea without a duel
    /// session; this world has no duels).
    Any,
    /// PhasmatysZone: the bar trapdoor is ported, these ids are refused.
    Phasmatys(&'static [i32]),
    /// MapClueScroll's crate: "Search" (case sensitive) of the zone's own
    /// crate id rewards or says "Nothing interesting happens.".
    MapClue,
    /// AlchemistZone: these ids (as [`Scenery::Ids`]), and any target named
    /// "Cupboard".
    Alchemist(&'static [i32], &'static [(i32, Gate)]),
    /// MiningCampZone: options "Equip" and "Wear" (case sensitive) submit
    /// its jail check pulse whatever the target.
    Options(&'static [&'static str]),
    /// VarrockGuardSignpost's zone: an option containing "pickpocket" on a
    /// target whose name contains "guard" counts a pickpocket
    /// (`GlobalStats.incrementGuardPickpockets`, a named skip), then false.
    Pickpocket,
    /// BountyHunterActivity: a ground item's "take" (case sensitive) is
    /// `actionButton(player, 192, 19, ...)`; its inventory "drop" branch is
    /// not an option target here.
    GroundTake,
    /// GnomeCopterActivity: these scenery ids, and any item target (a
    /// ground item is an Item) while the player's "gc:flying" attribute is
    /// true.
    GnomeCopter(&'static [i32]),
}

/// The option names an option-gated branch acts on.
#[derive(Clone, Copy, Debug)]
pub enum Gate {
    /// `option.getName().equals(name)` for one of these (case sensitive).
    Only(&'static [&'static str]),
    /// Every option but these (`!equals` for each, case sensitive).
    Except(&'static [&'static str]),
}
impl Gate {
    fn admits(self, option: &str) -> bool {
        match self {
            Gate::Only(names) => names.contains(&option),
            Gate::Except(names) => !names.contains(&option),
        }
    }
}

const TRAVEL: Gate = Gate::Only(&["Travel"]);

/// The kind of node an option targets (`target instanceof ...`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Scenery,
    Npc,
    Player,
    /// A GroundItem (which is also an `Item`).
    Ground,
    /// An inventory (or other container) Item: `InteractPlugin.handleItemOption`.
    Item,
}
impl Kind {
    /// `target instanceof Item` (a GroundItem is one).
    fn is_item(self) -> bool {
        matches!(self, Kind::Item | Kind::Ground)
    }
}

/// The overrides whose id branches all sit under `target instanceof
/// Scenery`: for any other target kind they fall through to their `false`.
/// Every other override tests `target.getId()` (or the option) whatever
/// the target is, so an NPC or ground item with a listed id is taken too.
/// GnomeCopterActivity is listed for its scenery ids; its item branch is
/// [`Scenery::GnomeCopter`].
const SCENERY_ONLY: [&str; 8] = [
    "content.global.skill.agility.brimhaven.BrimhavenArena",
    "content.global.skill.slayer.dungeon.FremennikDungeon",
    "content.minigame.barrows.BarrowsActivityPlugin",
    "content.minigame.clanwars.ClanWarsChallengeRoom",
    "content.minigame.pestcontrol.PCLanderZone",
    "content.region.asgarnia.trollheim.handlers.gwd.GodwarsMapzone",
    "content.region.karamja.tzhaar.handlers.TzhaarFightPitsPlugin",
    "content.region.misthalin.lumbridge.handlers.gnomecopter.GnomeCopterActivity",
];

/// The player state an override reads, sampled by the caller (the reads
/// have no effect, so sampling them before the zone walk is not
/// observable).
#[derive(Clone, Copy, Debug, Default)]
pub struct Facts {
    /// `PhasmatysZone.hasAmulet`: `getEquipment().contains(552, 1)`.
    pub ghostspeak: bool,
    /// `getAttribute("gc:flying", false)`.
    pub gc_flying: bool,
    /// `((Item) target).getValue()` (BountyHunterActivity's "drop"), when
    /// the caller could read it; `None` refuses that branch by name.
    pub item_value: Option<i64>,
    /// MageTrainingArenaPlugin is installed (super::items::mta): the
    /// Alchemists' Playground's, the Enchantment Chamber's and the Creature
    /// Graveyard's `interact` run instead of being refused.
    pub mta: bool,
}

/// The arena room a recorded zone class names, when its `interact` runs in
/// this world (the Telekinetic Theatre's stays refused).
fn mta_room(class: &str) -> Option<crate::world::mta::Room> {
    use crate::world::mta::{Room, alchemist, enchanting, graveyard};
    [
        (alchemist::CLASS, Room::Alchemist),
        (enchanting::CLASS, Room::Enchanting),
        (graveyard::CLASS, Room::Graveyard),
    ]
    .into_iter()
    .find(|(c, _)| *c == class)
    .map(|(_, r)| r)
}

/// The scenery ids BrimhavenArena.interact takes.
const ARENA_IDS: [i32; 3] = [3610, 3608, 3581];

/// `NPCs.GHOST_BANKER_1702`, for which PhasmatysZone answers false first.
const GHOST_BANKER: i32 = 1702;

/// The zones the monitors already hold (ZoneBuilder.startup's, answered by
/// `zones::Monitor`), which therefore are not asked again here.
const INSTALLED: [&str; 2] = [
    "core.game.world.map.zone.impl.WildernessZone",
    "core.game.world.map.zone.impl.DarkZone",
];

/// Every class that declares an interact override in the recorded table
/// (`fixtures/zone-claims/provenance.json` `interactOverrides`, by the
/// declaring class), with its scenery behaviour.
pub const RULES: &[(&str, Scenery)] = &[
    (
        "content.global.activity.ttrail.MapClueScroll",
        Scenery::MapClue,
    ),
    (
        "content.global.skill.agility.brimhaven.BrimhavenArena",
        Scenery::Ids(&[3610, 3608, 3581], &[]),
    ),
    (
        "content.global.skill.slayer.SlayerTowerZone",
        Scenery::Ids(&[9319, 10527, 10528], &[]),
    ),
    (
        "content.global.skill.slayer.dungeon.AncientCavern",
        Scenery::Ids(&[25216, 25362], &[]),
    ),
    (
        "content.global.skill.slayer.dungeon.FremennikDungeon",
        Scenery::Ids(&[9326, 9321], &[]),
    ),
    (
        "content.minigame.barrows.BarrowsActivityPlugin",
        Scenery::Ids(
            &[
                6702, 6703, 6704, 6705, 6706, 6707, 6708, 6709, 6710, 6711, 6712, 6727, 6724, 6746,
                6743, 6714, 6733, 6821, 6771, 6773, 6822, 6772, 6823, 6774, 6775,
            ],
            &[],
        ),
    ),
    (
        "content.minigame.bountyhunter.BountyHunterActivity",
        Scenery::GroundTake,
    ),
    (
        "content.minigame.clanwars.ClanWarsChallengeRoom",
        Scenery::Ids(&[28213], &[]),
    ),
    ("content.minigame.duel.DuelArea", Scenery::Any),
    (
        "content.minigame.duel.DuelArenaActivity",
        Scenery::Ids(&[3192], &[]),
    ),
    (
        "content.minigame.mta.impl.AlchemistZone",
        Scenery::Alchemist(
            &[10734, 10782],
            &[
                (6893, Gate::Except(&["drop", "take"])),
                (6894, Gate::Except(&["drop", "take"])),
                (6895, Gate::Except(&["drop", "take"])),
                (6896, Gate::Except(&["drop", "take"])),
                (6897, Gate::Except(&["drop", "take"])),
            ],
        ),
    ),
    (
        "content.minigame.mta.impl.EnchantingZone",
        Scenery::Ids(&[10799, 10800, 10801, 10802, 10803, 10782], &[]),
    ),
    (
        "content.minigame.mta.impl.GraveyardZone",
        Scenery::Ids(&[10735, 10725, 10726, 10727, 10728, 10782], &[]),
    ),
    (
        "content.minigame.mta.impl.TelekineticZone",
        Scenery::Ids(&[10782], &[]),
    ),
    (
        "content.minigame.pestcontrol.PCLanderZone",
        Scenery::Ids(&[14314, 25629, 25630], &[]),
    ),
    (
        "content.minigame.pestcontrol.PestControlActivityPlugin",
        Scenery::False,
    ),
    (
        "content.minigame.puropuro.PuroPuroPlugin",
        Scenery::Ids(&[25016, 25029, 25019, 25018, 25020, 25021], &[]),
    ),
    (
        "content.region.asgarnia.trollheim.handlers.gwd.GodwarsMapzone",
        Scenery::Ids(
            &[
                26439, 26384, 26303, 26293, 26295, 26297, 26299, 26296, 26300, 26286, 26287, 26288,
                26289, 26425, 26426, 26427, 26428,
            ],
            &[],
        ),
    ),
    (
        "content.region.desert.quest.thetouristrap.MiningCampZone",
        Scenery::Options(&["Equip", "Wear"]),
    ),
    (
        "content.region.fremennik.neitiznot.handlers.NeitiznotZone",
        Scenery::Ids(&[21301], &[(5506, Gate::Only(&["Craft-goods"]))]),
    ),
    (
        "content.region.fremennik.rellekka.handlers.RellekkaZone",
        Scenery::Ids(
            &[4306, 4310, 4309, 4304, 4308, 100],
            &[
                (2435, TRAVEL),
                (2436, TRAVEL),
                (2437, TRAVEL),
                (2438, TRAVEL),
            ],
        ),
    ),
    (
        "content.region.fremennik.waterbirth.handlers.WaterBirthDungeonZone",
        Scenery::Ids(&[8966, 10193, 10177, 10230, 10229], &[]),
    ),
    (
        "content.region.fremennik.waterbirth.handlers.WaterBirthIslandZone",
        Scenery::Ids(&[8929, 8930], &[(2438, TRAVEL)]),
    ),
    (
        "content.region.karamja.tzhaar.handlers.TzhaarFightPitsPlugin",
        Scenery::Ids(&[9369, 9368], &[]),
    ),
    (
        "content.region.misthalin.barbvillage.stronghold.StrongHoldSecurityPlugin",
        Scenery::Ids(
            &[
                16148, 16146, 16078, 16080, 16048, 16049, 16112, 16114, 16081, 16115, 16149, 16135,
                16118, 16077, 16047, 16152, 16150, 16082, 16116, 16050, 16123, 16124, 16126, 16127,
                16065, 16066, 16067, 16068, 16089, 16090, 16092, 16043, 16044, 16045, 16046,
            ],
            &[],
        ),
    ),
    (
        "content.region.misthalin.lumbridge.handlers.gnomecopter.GnomeCopterActivity",
        Scenery::GnomeCopter(&[30032, 30036]),
    ),
    (
        "content.region.misthalin.varrock.handlers.VarrockGuardSignpost$defineListeners$zone$1",
        Scenery::Pickpocket,
    ),
    (
        "content.region.morytania.phas.handlers.PhasmatysZone",
        Scenery::Phasmatys(&[5259, 5267, 5268, 9308, 9307, 5264, 5282]),
    ),
    (
        "content.region.wilderness.handlers.ChaosTunnelZone",
        Scenery::Ids(&[28779], &[]),
    ),
];

/// MapClueScroll's crate clues: the zone name and its crate's scenery id.
const MAP_CLUE_CRATES: [(&str, i32); 4] = [
    ("mc-grubber-crate", 357),
    ("ardy-crate", 354),
    ("wildy-crate", 354),
    ("goblin-crate", 18506),
];

pub fn rule(class: &str) -> Option<Scenery> {
    RULES.iter().find(|(c, _)| *c == class).map(|(_, s)| *s)
}

fn refusal(row: &zone_claims::Row, kind: Kind, id: i32, option: &str) -> String {
    let kind = match kind {
        Kind::Scenery => "scenery",
        Kind::Npc => "NPC",
        Kind::Player => "player",
        Kind::Ground => "ground item",
        Kind::Item => "item",
    };
    format!(
        "not ported in the live world: {}.interact for {kind} {id} \"{option}\" (zone {})",
        row.interact, row.name
    )
}

/// The scenery's `getWrapper().getId()`.
fn wrapper_id(object: &Handle) -> Option<i32> {
    let wrapper = crate::world::doors::wrapper(object);
    let id = wrapper.read().id;
    Some(id)
}

/// What the recorded zones at a location do with an option.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Decision {
    /// Every zone answers false with no effect: the handler runs.
    False,
    /// PhasmatysZone swaps its bar trapdoor to this id, then answers false.
    Swap(i32),
    /// A zone this world does not run would act: refused by this name.
    Refused(String),
    /// Every zone answers false after an effect this world does not keep
    /// (a named skip): the handler runs.
    Skipped(&'static str),
    /// BrimhavenArena takes the target (3610, 3608 or 3581, every option)
    /// and answers true: its `interact` runs with the whole world
    /// (super::items::agility), right after the caller.
    Arena,
    /// PuroPuroPlugin takes the wheat (its six ids, every option, by
    /// `getId()`): `pushThrough` runs with the whole world
    /// (super::items::puro), right after the caller.
    Puro,
    /// PhasmatysZone takes the Ectofuntus 5282 (every option): `worship`
    /// runs with the whole world (super::items::skill_items), right after
    /// the caller, and the zone answers true.
    Worship,
    /// PhasmatysZone takes a ghost NPC (every option) from a player without
    /// the amulet of ghostspeak: `getDialogueInterpreter().open(target.getId(),
    /// target)` and true. The caller opens it when the key has a dialogue
    /// plugin and refuses it by this name otherwise.
    Ghost(String),
    /// An arena room's `interact` takes the target (it answers true): run
    /// with the whole world (super::items::mta), right after the caller.
    Mta(crate::world::mta::Room),
    /// AncientCavern takes the log ride (25216) or a skeleton pile (25362),
    /// by `getId()`, every option: its `interact` runs with the whole world
    /// (super::items::agility::ancient_cavern), right after the caller.
    Cavern,
}

/// VarrockGuardSignpost's zone's effect, a named skip.
pub const GUARD_PICKPOCKET: &str = "GlobalStats.incrementGuardPickpockets from VarrockGuardSignpost's zone (statistics database not ported)";

/// The node being asked about: `getId()`, `getWrapper().getId()` (scenery
/// only) and `getName()`. A player's `getId()` is Node's -1.
pub struct Target<'a> {
    pub id: i32,
    pub wrapper: Option<i32>,
    pub name: Option<&'a str>,
}

/// A branch read `target.getName()` and the target has none: the original
/// throws (a NullPointerException on `getName().toLowerCase()`, `.equals`,
/// `.contains`), which the arrival catches and logs; refused here.
fn null_name(row: &zone_claims::Row, kind: Kind, id: i32, option: &str) -> Decision {
    Decision::Refused(format!(
        "{}: getName() is null (the original throws)",
        refusal(row, kind, id, option)
    ))
}

/// `ZoneMonitor.interact(scenery, option)` over the recorded content zones
/// at (x, y, z), in the region's list order, as far as this world answers
/// it. The installed zones are asked by the caller's monitor.
pub fn decide(x: i32, y: i32, z: i32, target: &Target, option: &str) -> Decision {
    decide_scenery(x, y, z, target, option, false)
}

/// [`decide`] with MageTrainingArenaPlugin installed or not
/// ([`Facts::mta`]).
pub fn decide_scenery(
    x: i32,
    y: i32,
    z: i32,
    target: &Target,
    option: &str,
    mta: bool,
) -> Decision {
    decide_for(
        x,
        y,
        z,
        Kind::Scenery,
        target,
        option,
        &Facts {
            mta,
            ..Facts::default()
        },
        true,
    )
}

/// `ZoneMonitor.interact(target, option)` over the recorded zones at
/// (x, y, z) for a target of this kind. With `installed_asked` false the
/// installed zones' overrides are read here too (the caller has no monitor
/// it asks): WildernessZone takes an NPC named like "Revenant", DarkZone a
/// light source's "drop" or "extinguish".
#[allow(clippy::too_many_arguments)]
pub fn decide_for(
    x: i32,
    y: i32,
    z: i32,
    kind: Kind,
    target: &Target,
    option: &str,
    facts: &Facts,
    installed_asked: bool,
) -> Decision {
    let mut swap = None;
    let mut skip = None;
    let scenery = kind == Kind::Scenery;
    for row in zone_claims::at(x, y, z) {
        if !row.overrides_interact() {
            continue;
        }
        if INSTALLED.contains(&row.interact) {
            if !installed_asked {
                match installed_takes(row, kind, target, option) {
                    Some(false) => {}
                    Some(true) => return Decision::Refused(refusal(row, kind, target.id, option)),
                    None => return null_name(row, kind, target.id, option),
                }
            }
            continue;
        }
        // BrimhavenArena is ported (super::items::agility): it answers true
        // for its three scenery ids under every option.
        if scenery
            && row.interact == crate::world::agility_brimhaven::ARENA_CLASS
            && ARENA_IDS
                .iter()
                .any(|&id| id == target.id || target.wrapper == Some(id))
        {
            return Decision::Arena;
        }
        // PuroPuroPlugin is ported (super::items::puro): a player's option
        // on the wheat pushes through it and answers true.
        // PhasmatysZone's `case 5282: worship(player)` is ported
        // (world::skill_items::ecto).
        if scenery
            && row.interact == crate::world::skill_items::ecto::ZONE_CLASS
            && target.id == crate::world::skill_items::ecto::ECTOFUNTUS
        {
            return Decision::Worship;
        }
        if scenery
            && row.interact == crate::world::ancient_cavern::CLASS
            && [
                crate::world::ancient_cavern::LOG,
                crate::world::ancient_cavern::SKELETON_PILE,
            ]
            .contains(&target.id)
        {
            return Decision::Cavern;
        }
        if scenery
            && row.interact == crate::world::hunter::puro::PLUGIN_CLASS
            && crate::world::hunter::puro::PUSH_IDS.contains(&target.id)
        {
            return Decision::Puro;
        }
        let Some(rule) = rule(row.interact) else {
            return Decision::Refused(format!(
                "not ported in the live world: {}.interact (zone {}, no reading of its override)",
                row.interact, row.name
            ));
        };
        if !scenery
            && SCENERY_ONLY.contains(&row.interact)
            && !matches!(rule, Scenery::GnomeCopter(_))
        {
            continue;
        }
        let matches = |id: i32| id == target.id || (scenery && target.wrapper == Some(id));
        let listed = |ids: &[i32]| ids.iter().any(|&id| matches(id));
        let gated = |ids: &[(i32, Gate)]| {
            ids.iter()
                .any(|&(id, gate)| matches(id) && gate.admits(option))
        };
        let refused = match rule {
            Scenery::False => false,
            Scenery::Ids(any, by_option) => listed(any) || gated(by_option),
            Scenery::Any => true,
            Scenery::MapClue => {
                option == "Search"
                    && MAP_CLUE_CRATES
                        .iter()
                        .any(|(zone, crate_id)| *zone == row.name && *crate_id == target.id)
            }
            Scenery::Alchemist(any, by_option) => {
                if listed(any) || gated(by_option) {
                    true
                } else {
                    match target.name {
                        Some(name) => name == "Cupboard",
                        None => return null_name(row, kind, target.id, option),
                    }
                }
            }
            Scenery::Options(names) => names.contains(&option),
            Scenery::Pickpocket => {
                if lowercase_root(option).contains("pickpocket") {
                    let Some(name) = target.name else {
                        return null_name(row, kind, target.id, option);
                    };
                    if lowercase_root(name).contains("guard") {
                        skip = Some(GUARD_PICKPOCKET);
                    }
                }
                false
            }
            // `target instanceof GroundItem && "take"`, then `target
            // instanceof Item && "drop"` with `getValue() > 1000`.
            Scenery::GroundTake => {
                if kind == Kind::Ground && option == "take" {
                    true
                } else if kind.is_item() && option == "drop" {
                    match facts.item_value {
                        Some(value) => value > 1000,
                        None => {
                            return Decision::Refused(format!(
                                "{}: the item's value could not be read",
                                refusal(row, kind, target.id, option)
                            ));
                        }
                    }
                } else {
                    false
                }
            }
            Scenery::GnomeCopter(ids) => {
                if scenery {
                    listed(ids)
                } else {
                    kind.is_item() && facts.gc_flying
                }
            }
            Scenery::Phasmatys(ids) => {
                if kind == Kind::Npc {
                    if target.id == GHOST_BANKER {
                        // The zone answers false for the ghost banker.
                        continue;
                    }
                    let Some(n) = target.name else {
                        return null_name(row, kind, target.id, option);
                    };
                    let ghost = lowercase_root(n).contains("ghost")
                        || n.eq_ignore_ascii_case("velorina")
                        || n.contains("husband");
                    if ghost && !facts.ghostspeak {
                        return Decision::Ghost(refusal(row, kind, target.id, option));
                    }
                }
                let trapdoor = match target.id {
                    7434 => option.eq_ignore_ascii_case("open").then_some(7435),
                    7435 => option.eq_ignore_ascii_case("close").then_some(7434),
                    _ => None,
                };
                if listed(ids) {
                    true
                } else if let Some(next) = trapdoor {
                    // `target.asScenery()` fails to cast any other kind:
                    // refused here.
                    if scenery {
                        swap = Some(next);
                    }
                    !scenery
                } else {
                    false
                }
            }
        };
        if refused {
            if facts.mta
                && let Some(room) = mta_room(row.interact)
            {
                return Decision::Mta(room);
            }
            return Decision::Refused(refusal(row, kind, target.id, option));
        }
    }
    match (swap, skip) {
        (Some(next), _) => Decision::Swap(next),
        (None, Some(what)) => Decision::Skipped(what),
        (None, None) => Decision::False,
    }
}

/// The installed zones' overrides (WildernessZone, DarkZone) for a target,
/// read from the pinned source, for a caller that asks no monitor.
/// `None`: the branch read a null name (the original throws).
fn installed_takes(
    row: &zone_claims::Row,
    kind: Kind,
    target: &Target,
    option: &str,
) -> Option<bool> {
    Some(match row.interact {
        // `target instanceof NPC && getName().contains("Revenant")`.
        "core.game.world.map.zone.impl.WildernessZone" => {
            kind == Kind::Npc && target.name?.contains("Revenant")
        }
        // `target instanceof Item` (a ground item is one), a light source's
        // product id, and the lowered option "drop" or "extinguish".
        "core.game.world.map.zone.impl.DarkZone" => {
            kind.is_item()
                && crate::world::dark_zone::LightSource::for_product_id(target.id).is_some()
                && matches!(lowercase_root(option).as_str(), "drop" | "extinguish")
        }
        _ => false,
    })
}

/// `player.getZoneMonitor().interact(scenery, option)` over the recorded
/// content zones at the player's location. `Ok(false)` lets the handler
/// run; `Err` names the zone whose override this world does not run.
pub fn scenery_interact(
    walk: &mut Walk,
    not_ported: &mut super::not_ported::NotPorted,
    player: &Location,
    object: &Handle,
    option: &str,
    arena: Option<(
        &mut Vec<super::walk::Deferred>,
        crate::world::player_walk::NodeHandle,
    )>,
) -> Result<bool, String> {
    let [x, y, z] = player.coordinates();
    let (id, name) = {
        let o = object.read();
        (o.id, o.name.clone())
    };
    let target = Target {
        id,
        wrapper: wrapper_id(object),
        name: name.as_deref(),
    };
    // A Telekinetic Theatre is a zone of its own dynamic region (no
    // recorded borders): MTAZone.interact takes its exit portal.
    let theatre = walk.mta_theatres.contains(&(((x >> 6) << 8) | (y >> 6)));
    let decision = if theatre && id == crate::world::mta::EXIT_PORTAL {
        Decision::Mta(crate::world::mta::Room::Telekinetic)
    } else {
        decide_scenery(x, y, z, &target, option, walk.mta_installed)
    };
    match decision {
        Decision::False => Ok(false),
        Decision::Swap(next) => {
            phasmatys_trapdoor(walk, object, next)?;
            Ok(false)
        }
        Decision::Refused(what) => Err(what),
        // VarrockGuardSignpost's count of a pickpocket of a "guard".
        Decision::Skipped(what) => {
            not_ported.skip(what);
            Ok(false)
        }
        Decision::Puro => match arena {
            Some((deferred, player)) => {
                deferred.push(super::walk::Deferred::PuroPush(player, object.clone()));
                Ok(true)
            }
            None => Err(
                "not ported in the live world: PuroPuroPlugin.interact from an InteractionListeners arrival"
                    .into(),
            ),
        },
        Decision::Ghost(what) => Err(what),
        Decision::Worship => match arena {
            Some((deferred, player)) => {
                deferred.push(super::walk::Deferred::EctoWorship(player));
                Ok(true)
            }
            None => Err(
                "not ported in the live world: PhasmatysZone.interact (worship) from an InteractionListeners arrival"
                    .into(),
            ),
        },
        Decision::Mta(room) => match arena {
            Some((deferred, player)) => {
                deferred.push(super::walk::Deferred::MtaInteract(
                    player,
                    object.clone(),
                    option.to_owned(),
                    room,
                ));
                Ok(true)
            }
            None => Err(format!(
                "not ported in the live world: {}.interact from an InteractionListeners arrival",
                room.name()
            )),
        },
        Decision::Cavern => match arena {
            Some((deferred, player)) => {
                deferred.push(super::walk::Deferred::CavernInteract(player, object.clone()));
                Ok(true)
            }
            None => Err(
                "not ported in the live world: AncientCavern.interact from an InteractionListeners arrival"
                    .into(),
            ),
        },
        Decision::Arena => match arena {
            Some((deferred, player)) => {
                deferred.push(super::walk::Deferred::BrimInteract(player, object.clone()));
                Ok(true)
            }
            None => Err(
                "not ported in the live world: BrimhavenArena.interact from an InteractionListeners arrival"
                    .into(),
            ),
        },
    }
}

/// PhasmatysZone.interact's bar trapdoor: `case 7434` with "open" and
/// `case 7435` with "close" (both `equalsIgnoreCase`) replace the trapdoor
/// with the other id (`SceneryBuilder.replace(target, target.transform(..))`:
/// clipped, not permanent, no restore) and `break` to `super.interact`,
/// so the zone answers false and the option's handler still runs.
fn phasmatys_trapdoor(walk: &mut Walk, object: &Handle, next: i32) -> Result<(), String> {
    let new = scenery_node::transform(&mut walk.scene.definitions, object, next, None, None, None)
        .map_err(|e| format!("{e:?}"))?;
    let mut world = walk.scene.context(&mut walk.maps);
    builder::replace(
        &mut world,
        Some(object),
        Some(&new),
        ReplaceMode::Swap {
            clip: true,
            permanent: false,
        },
    )
    .map_err(|e| format!("{e:?}"))?;
    Ok(())
}

/// `player.getZoneMonitor().interact(target, option)` over the recorded
/// zones at the player's location for an NPC, player or ground item
/// target. `Ok(false)` lets the handler run (after naming a skip); `Err`
/// names the zone whose override this world does not run.
#[allow(clippy::too_many_arguments)]
pub fn entity_interact(
    not_ported: &mut super::not_ported::NotPorted,
    player: &Location,
    kind: Kind,
    target: &Target,
    option: &str,
    facts: &Facts,
    installed_asked: bool,
) -> Result<bool, String> {
    let [x, y, z] = player.coordinates();
    match decide_for(x, y, z, kind, target, option, facts, installed_asked) {
        Decision::False => Ok(false),
        Decision::Skipped(what) => {
            not_ported.skip(what);
            Ok(false)
        }
        Decision::Refused(what) => Err(what),
        Decision::Swap(_) => Err(format!("unexpected trapdoor swap for a {kind:?} target")),
        Decision::Cavern => Err(format!(
            "unexpected AncientCavern take of a {kind:?} target"
        )),
        Decision::Arena => Err(format!(
            "unexpected BrimhavenArena take of a {kind:?} target"
        )),
        Decision::Puro => Err(format!(
            "unexpected PuroPuroPlugin take of a {kind:?} target"
        )),
        Decision::Worship => Err(format!(
            "unexpected PhasmatysZone worship of a {kind:?} target"
        )),
        // The callers that can open the ghost's dialogue ask `decide_for`
        // first (super::items, super::ground_items' legacy NPC path); here
        // it stays refused.
        Decision::Ghost(what) => Err(what),
        // The callers with the arena installed run it first
        // (super::items' zone check).
        Decision::Mta(room) => Err(format!(
            "unexpected {} take of a {kind:?} target",
            room.name()
        )),
    }
}

/// Whether any recorded zone at the location overrides `interact` (a
/// target this world cannot describe is refused only there).
pub fn any_override(player: &Location) -> bool {
    let [x, y, z] = player.coordinates();
    zone_claims::at(x, y, z)
        .iter()
        .any(|row| row.overrides_interact())
}
