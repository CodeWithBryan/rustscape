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
    /// target whose name contains "guard" counts a pickpocket.
    Pickpocket,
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
        Scenery::False,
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
        Scenery::Ids(&[30032, 30036], &[]),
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

fn refusal(row: &zone_claims::Row, id: i32, option: &str) -> String {
    format!(
        "not ported in the live world: {}.interact for scenery {id} \"{option}\" (zone {})",
        row.interact, row.name
    )
}

/// The scenery's `getWrapper().getId()`.
fn wrapper_id(object: &Handle) -> Option<i32> {
    let wrapper = crate::world::doors::wrapper(object);
    let id = wrapper.read().id;
    Some(id)
}

/// What the recorded zones at a location do with a scenery option.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Decision {
    /// Every zone answers false with no effect: the handler runs.
    False,
    /// PhasmatysZone swaps its bar trapdoor to this id, then answers false.
    Swap(i32),
    /// A zone this world does not run would act: refused by this name.
    Refused(String),
}

/// The scenery being asked about: `getId()`, `getWrapper().getId()` and
/// `getName()`.
pub struct Target<'a> {
    pub id: i32,
    pub wrapper: Option<i32>,
    pub name: Option<&'a str>,
}

/// `ZoneMonitor.interact(scenery, option)` over the recorded content zones
/// at (x, y, z), in the region's list order, as far as this world answers
/// it. The installed zones are asked by the caller's monitor.
pub fn decide(x: i32, y: i32, z: i32, target: &Target, option: &str) -> Decision {
    let mut swap = None;
    for row in zone_claims::at(x, y, z) {
        if !row.overrides_interact() || INSTALLED.contains(&row.interact) {
            continue;
        }
        let Some(rule) = rule(row.interact) else {
            return Decision::Refused(format!(
                "not ported in the live world: {}.interact (zone {}, no reading of its override)",
                row.interact, row.name
            ));
        };
        let matches = |id: i32| id == target.id || target.wrapper == Some(id);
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
                listed(any) || gated(by_option) || target.name == Some("Cupboard")
            }
            Scenery::Options(names) => names.contains(&option),
            Scenery::Pickpocket => {
                option.to_lowercase().contains("pickpocket")
                    && target
                        .name
                        .is_some_and(|n| n.to_lowercase().contains("guard"))
            }
            Scenery::Phasmatys(ids) => {
                if !listed(ids) {
                    swap = match target.id {
                        7434 if option.eq_ignore_ascii_case("open") => Some(7435),
                        7435 if option.eq_ignore_ascii_case("close") => Some(7434),
                        _ => swap,
                    };
                }
                listed(ids)
            }
        };
        if refused {
            return Decision::Refused(refusal(row, target.id, option));
        }
    }
    swap.map_or(Decision::False, Decision::Swap)
}

/// `player.getZoneMonitor().interact(scenery, option)` over the recorded
/// content zones at the player's location. `Ok(false)` lets the handler
/// run; `Err` names the zone whose override this world does not run.
pub fn scenery_interact(
    walk: &mut Walk,
    player: &Location,
    object: &Handle,
    option: &str,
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
    match decide(x, y, z, &target, option) {
        Decision::False => Ok(false),
        Decision::Swap(next) => {
            phasmatys_trapdoor(walk, object, next)?;
            Ok(false)
        }
        Decision::Refused(what) => Err(what),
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
