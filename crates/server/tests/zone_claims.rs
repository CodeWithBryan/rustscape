use rs09_server::world::zone_claims;
use serde_json::Value;
use sha2::{Digest, Sha256};

const FIXTURE: &str = include_str!("../../../fixtures/zone-claims/zones.txt");
const PROVENANCE: &str = include_str!("../../../fixtures/zone-claims/provenance.json");
const TABLE: &str = include_str!("../src/world/zone_claims.txt");

#[test]
fn the_fixture_is_the_one_its_provenance_names() {
    let provenance: Value = serde_json::from_str(PROVENANCE).unwrap();
    let digest: String = Sha256::digest(FIXTURE.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(provenance["fixtureSha256"], digest);
    let rows = FIXTURE
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .count();
    assert_eq!(provenance["rows"].as_u64().unwrap() as usize, rows);
}

/// The table the server reads is the booted original's record, byte for
/// byte, and every row of it parses.
#[test]
fn the_native_table_is_the_recorded_one() {
    assert_eq!(TABLE, FIXTURE);
    let provenance: Value = serde_json::from_str(PROVENANCE).unwrap();
    let rows = zone_claims::rows();
    assert_eq!(provenance["rows"].as_u64().unwrap() as usize, rows.len());
    let mut overriding: Vec<&str> = rows
        .iter()
        .filter(|r| r.overrides_interact())
        .map(|r| r.class)
        .collect();
    overriding.sort_unstable();
    overriding.dedup();
    let recorded: Vec<&str> = provenance["interactOverrides"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    assert_eq!(overriding, recorded);
    // Each row is in the region its index says, in list order.
    for pair in rows.windows(2) {
        assert!(
            (pair[0].region, pair[0].index) < (pair[1].region, pair[1].index),
            "{pair:?}"
        );
    }
}

/// The Port Phasmatys bar's trapdoor (7434 at 3681, 3498) is inside
/// PhasmatysZone, which overrides interact; Lumbridge's door of the gather
/// scenario (3234, 3207) is in no zone that does.
#[test]
fn lookups() {
    let phas = zone_claims::at(3681, 3498, 0);
    assert!(
        phas.iter().any(
            |r| r.class == "content.region.morytania.phas.handlers.PhasmatysZone"
                && r.overrides_interact()
        ),
        "{phas:?}"
    );
    assert!(
        zone_claims::at(3234, 3207, 0)
            .iter()
            .all(|r| !r.overrides_interact())
    );
    assert_eq!(zone_claims::region_id(3681, 3498), 14646);
}

/// Every class the original records as an interact override has a reading
/// in the live world's rules (or is one of the installed zones).
#[test]
fn every_override_has_a_reading() {
    use rs09_server::world::live::content_zones;
    let provenance: Value = serde_json::from_str(PROVENANCE).unwrap();
    for class in provenance["interactOverrides"].as_array().unwrap() {
        let class = class.as_str().unwrap();
        let declaring: Vec<&str> = zone_claims::rows()
            .iter()
            .filter(|r| r.class == class)
            .map(|r| r.interact)
            .collect();
        for d in declaring {
            assert!(
                content_zones::rule(d).is_some()
                    || d.ends_with(".WildernessZone")
                    || d.ends_with(".DarkZone"),
                "{class} ({d}) has no reading"
            );
        }
    }
}

#[test]
fn decisions() {
    use content_zones::{Decision, Target};
    use rs09_server::world::live::content_zones;
    let t = |id, name| Target {
        id,
        wrapper: None,
        name: Some(name),
    };
    // The Port Phasmatys bar trapdoor: swapped, then the handler runs.
    assert_eq!(
        content_zones::decide(3681, 3498, 0, &t(7434, "Trapdoor"), "Open"),
        Decision::Swap(7435)
    );
    assert_eq!(
        content_zones::decide(3681, 3498, 0, &t(7435, "Trapdoor"), "Close"),
        Decision::Swap(7434)
    );
    assert_eq!(
        content_zones::decide(3681, 3498, 0, &t(7435, "Trapdoor"), "Climb-down"),
        Decision::False
    );
    // The zone's other scenery branches are refused by name.
    let Decision::Refused(name) =
        content_zones::decide(3681, 3498, 0, &t(5259, "Energy Barrier"), "Pass")
    else {
        panic!("the energy barrier is not refused");
    };
    assert!(name.contains("PhasmatysZone"), "{name}");
    // Lumbridge is in no overriding zone; Varrock's guard zone only counts
    // pickpockets of guards.
    assert_eq!(
        content_zones::decide(3234, 3207, 0, &t(36846, "Door"), "Open"),
        Decision::False
    );
    assert_eq!(
        content_zones::decide(3210, 3450, 0, &t(11775, "Door"), "Open"),
        Decision::False
    );
    // BrimhavenArena takes its dispensers and its rope under every option
    // (its body runs with the whole world, super::items::agility).
    assert_eq!(
        content_zones::decide(2805, 9589, 3, &t(3608, "Ticket Dispenser"), "Tag"),
        Decision::Arena
    );
    assert_eq!(
        content_zones::decide(2805, 9589, 3, &t(3618, "Ladder"), "Climb-up"),
        Decision::False
    );
    // A duel area takes every scenery option.
    let duel = zone_claims::rows()
        .iter()
        .find(|r| r.class == "content.minigame.duel.DuelArea")
        .unwrap();
    let [x, y] = duel.rect.south_west;
    assert!(matches!(
        content_zones::decide(x, y, duel.rect.plane, &t(1, "Anything"), "Open"),
        Decision::Refused(_)
    ));
    // The arena rooms: refused without MageTrainingArenaPlugin, taken by
    // their `interact` with it (super::items::mta); the Telekinetic
    // Theatre's stays refused.
    use rs09_server::world::mta::Room;
    let cupboard = t(10795, "Cupboard");
    assert!(matches!(
        content_zones::decide(3369, 9636, 2, &cupboard, "Search"),
        Decision::Refused(_)
    ));
    assert_eq!(
        content_zones::decide_scenery(3369, 9636, 2, &cupboard, "Search", true),
        Decision::Mta(Room::Alchemist)
    );
    assert_eq!(
        content_zones::decide_scenery(3363, 9650, 0, &t(10782, "Exit Portal"), "Enter", true),
        Decision::Mta(Room::Enchanting)
    );
    assert_eq!(
        content_zones::decide_scenery(3354, 9639, 1, &t(10735, "Food chute"), "Deposit", true),
        Decision::Mta(Room::Graveyard)
    );
}

/// `at` against the recorded borders: inclusive corners, one tile outside,
/// a plane mismatch, zeroPlaneCheck and an exception rectangle.
#[test]
fn borders() {
    let has = |x, y, z, class: &str| {
        zone_claims::at(x, y, z)
            .iter()
            .any(|r| r.class.ends_with(class))
    };
    let phas = ".PhasmatysZone";
    // (x, y, z, class, inside): PhasmatysZone is 3583..=3701, 3456..=3552,
    // plane 0 without zeroPlaneCheck (any plane).
    let cases: &[(i32, i32, i32, &str, bool)] = &[
        (3583, 3456, 0, phas, true),
        (3701, 3552, 0, phas, true),
        (3583, 3552, 0, phas, true),
        (3701, 3456, 0, phas, true),
        (3582, 3456, 0, phas, false),
        (3583, 3455, 0, phas, false),
        (3702, 3552, 0, phas, false),
        (3701, 3553, 0, phas, false),
        (3600, 3500, 1, phas, true),
        // AlchemistZone: plane 2 without zeroPlaneCheck.
        (3350, 9630, 2, ".AlchemistZone", true),
        (3350, 9630, 0, ".AlchemistZone", false),
        (3350, 9630, 1, ".AlchemistZone", false),
        // EnchantingZone: plane 0 with zeroPlaneCheck (only plane 0);
        // GraveyardZone: plane 1 with zeroPlaneCheck.
        (3350, 9630, 0, ".EnchantingZone", true),
        (3350, 9630, 1, ".EnchantingZone", false),
        (3350, 9630, 1, ".GraveyardZone", true),
        (3350, 9630, 0, ".GraveyardZone", false),
        // IcePathZone: 2821..=2940, 3712..=3839 except 2821..=2838,
        // 3712..=3745.
        (2838, 3745, 0, ".IcePathZone", false),
        (2821, 3712, 0, ".IcePathZone", false),
        (2839, 3745, 0, ".IcePathZone", true),
        (2838, 3746, 0, ".IcePathZone", true),
        (2940, 3839, 0, ".IcePathZone", true),
    ];
    for &(x, y, z, class, inside) in cases {
        assert_eq!(has(x, y, z, class), inside, "{class} at {x}, {y}, {z}");
    }
}

/// No recorded exception has its own exceptions (the harness refuses
/// them: the row format is flat).
#[test]
fn exceptions_are_flat() {
    for row in zone_claims::rows() {
        assert!(row.rect.exceptions.iter().all(|e| e.exceptions.is_empty()));
    }
    assert!(
        zone_claims::rows()
            .iter()
            .any(|r| !r.rect.exceptions.is_empty()),
        "no row has an exception"
    );
}

/// `decide` for the rules with ids by wrapper, by option and by name.
#[test]
fn rule_cases() {
    use content_zones::{Decision, Target};
    use rs09_server::world::live::content_zones;
    let refused = |d: &Decision| matches!(d, Decision::Refused(_));
    // (x, y, z, id, wrapper, name, option, refused)
    type Case = (
        i32,
        i32,
        i32,
        i32,
        Option<i32>,
        &'static str,
        &'static str,
        bool,
    );
    let cases: &[Case] = &[
        // Barrows (3520..=3583, 9664..=9727): the puzzle door by its
        // wrapper id, the chest whatever the option.
        (3550, 9700, 0, 1, Some(6727), "Door", "Open", true),
        (3550, 9700, 0, 6727, None, "Door", "Open", true),
        (3550, 9700, 0, 1, Some(1), "Door", "Open", false),
        (3550, 9700, 0, 6775, None, "Chest", "Search", true),
        // A map clue crate: "Search" (case sensitive) of the zone's own
        // crate only.
        (2457, 3182, 0, 18506, None, "Crate", "Search", true),
        (2457, 3182, 0, 18506, None, "Crate", "search", false),
        (2457, 3182, 0, 18506, None, "Crate", "Open", false),
        (2457, 3182, 0, 357, None, "Crate", "Search", false),
        (2658, 3488, 0, 357, None, "Crate", "Search", true),
        // AlchemistZone: any "Cupboard", its two ids, and 6893..=6897 but
        // for "drop" and "take".
        (3350, 9630, 2, 1, None, "Cupboard", "Search", true),
        (3350, 9630, 2, 1, None, "cupboard", "Search", false),
        (
            3350,
            9630,
            2,
            10734,
            None,
            "Coin collector",
            "Deposit",
            true,
        ),
        (3350, 9630, 2, 6893, None, "Leather boots", "take", false),
        (3350, 9630, 2, 6893, None, "Leather boots", "drop", false),
        (3350, 9630, 2, 6893, None, "Leather boots", "Take", true),
        // RellekkaZone: 2435..=2438 only on "Travel"; 100 on anything.
        (2650, 3680, 0, 2435, None, "Boat", "Travel", true),
        (2650, 3680, 0, 2435, None, "Boat", "travel", false),
        (2650, 3680, 0, 2435, None, "Boat", "Talk-to", false),
        (2650, 3680, 0, 100, None, "Trapdoor", "Open", true),
        // NeitiznotZone: 5506 only on "Craft-goods"; 21301 on anything.
        (2340, 3800, 0, 5506, None, "Thakkrad", "Craft-goods", true),
        (2340, 3800, 0, 5506, None, "Thakkrad", "Talk-to", false),
        (2340, 3800, 0, 21301, None, "Bank booth", "Use", true),
        // The Varrock guard zone (3198..=3225, 3445..=3471) counts a
        // pickpocket of a "guard" (a named skip) and answers false.
        (3210, 3450, 0, 1, None, "Guard post", "Pickpocket", false),
        (3210, 3450, 0, 1, None, "Door", "Pickpocket", false),
        (3210, 3450, 0, 1, None, "Guard post", "Open", false),
    ];
    for &(x, y, z, id, wrapper, name, option, expected) in cases {
        let target = Target {
            id,
            wrapper,
            name: Some(name),
        };
        let d = content_zones::decide(x, y, z, &target, option);
        assert_eq!(
            refused(&d),
            expected,
            "{id} ({wrapper:?}, {name}) \"{option}\" at {x}, {y}, {z}: {d:?}"
        );
    }
}

/// `decide_for` for NPC, player and ground item targets: the overrides that
/// test `getId()` whatever the target is take an NPC or ground item with a
/// listed id; the `instanceof Scenery` ones do not.
#[test]
fn entity_cases() {
    use content_zones::{Decision, Facts, Kind, Target};
    use rs09_server::world::live::content_zones;
    let t = |id, name| Target {
        id,
        wrapper: None,
        name: Some(name),
    };
    let no = Facts::default();
    let d = |x, y, z, kind, target: &Target, option, facts: &Facts| {
        content_zones::decide_for(x, y, z, kind, target, option, facts, true)
    };
    let refused = |d: Decision| matches!(d, Decision::Refused(_));
    // Neitiznot: Thakkrad (NPC 5506) "Craft-goods" only.
    assert!(refused(d(
        2340,
        3800,
        0,
        Kind::Npc,
        &t(5506, "Thakkrad Sigmundson"),
        "Craft-goods",
        &no
    )));
    assert_eq!(
        d(
            2340,
            3800,
            0,
            Kind::Npc,
            &t(5506, "Thakkrad Sigmundson"),
            "Talk-to",
            &no
        ),
        Decision::False
    );
    // Rellekka: the sailors (NPCs 2435..=2438) "Travel" only.
    assert!(refused(d(
        2650,
        3680,
        0,
        Kind::Npc,
        &t(2436, "Sailor"),
        "Travel",
        &no
    )));
    assert_eq!(
        d(2650, 3680, 0, Kind::Npc, &t(2436, "Sailor"), "Talk-to", &no),
        Decision::False
    );
    // Barrows' ids sit under `instanceof Scenery`: an NPC with one of them
    // is not taken.
    assert_eq!(
        d(
            3550,
            9700,
            0,
            Kind::Npc,
            &t(6774, "Anything"),
            "Talk-to",
            &no
        ),
        Decision::False
    );
    // Port Phasmatys: a ghost without the amulet of ghostspeak is taken
    // (its dialogue opened by its id, else refused by the zone's name),
    // with it (or the ghost banker) not.
    let ghost = |d: Decision| matches!(d, Decision::Ghost(_));
    assert!(ghost(d(
        3660,
        3490,
        0,
        Kind::Npc,
        &t(1697, "Ghost villager"),
        "Talk-to",
        &no
    )));
    let amulet = Facts {
        ghostspeak: true,
        ..Facts::default()
    };
    assert_eq!(
        d(
            3660,
            3490,
            0,
            Kind::Npc,
            &t(1697, "Ghost villager"),
            "Talk-to",
            &amulet
        ),
        Decision::False
    );
    assert_eq!(
        d(
            3660,
            3490,
            0,
            Kind::Npc,
            &t(1702, "Ghost banker"),
            "Bank",
            &no
        ),
        Decision::False
    );
    assert!(ghost(d(
        3660,
        3490,
        0,
        Kind::Npc,
        &t(1, "Velorina"),
        "Talk-to",
        &no
    )));
    assert_eq!(
        d(
            3660,
            3490,
            0,
            Kind::Npc,
            &t(1, "Ghost disciple"),
            "Talk-to",
            &amulet
        ),
        Decision::False
    );
    // The Varrock guard zone: the count is a named skip, then false.
    assert_eq!(
        d(3210, 3450, 0, Kind::Npc, &t(9, "Guard"), "Pickpocket", &no),
        Decision::Skipped(content_zones::GUARD_PICKPOCKET)
    );
    assert_eq!(
        d(3210, 3450, 0, Kind::Npc, &t(9, "Guard"), "Attack", &no),
        Decision::False
    );
    // AlchemistZone: a ground item 6893..=6897 under "Take" (not "take").
    assert!(refused(d(
        3350,
        9630,
        2,
        Kind::Ground,
        &t(6893, "Leather boots"),
        "Take",
        &no
    )));
    assert_eq!(
        d(
            3350,
            9630,
            2,
            Kind::Ground,
            &t(6893, "Leather boots"),
            "take",
            &no
        ),
        Decision::False
    );
    // A duel area takes every option of every target (no duel session).
    let duel = zone_claims::rows()
        .iter()
        .find(|r| r.class == "content.minigame.duel.DuelArea")
        .unwrap();
    let [x, y] = duel.rect.south_west;
    assert!(refused(d(
        x,
        y,
        duel.rect.plane,
        Kind::Player,
        &t(-1, "someone"),
        "Trade with",
        &no
    )));
    // Lumbridge: nothing takes an NPC option.
    assert_eq!(
        d(3222, 3218, 0, Kind::Npc, &t(2, "Man"), "Pickpocket", &no),
        Decision::False
    );
}

/// `decide_for` for inventory items (`handleItemOption`), the installed
/// zones read when no monitor is asked, and a null name.
#[test]
fn item_and_null_cases() {
    use content_zones::{Decision, Facts, Kind, Target};
    use rs09_server::world::{dark_zone::LightSource, live::content_zones};
    let refused = |d: &Decision| matches!(d, Decision::Refused(_));
    let t = |id, name| Target {
        id,
        wrapper: None,
        name: Some(name),
    };
    let no = Facts::default();
    // A duel area takes an inventory "Drop" too.
    let duel = zone_claims::rows()
        .iter()
        .find(|r| r.class == "content.minigame.duel.DuelArea")
        .unwrap();
    let [x, y] = duel.rect.south_west;
    let z = duel.rect.plane;
    let d = content_zones::decide_for(x, y, z, Kind::Item, &t(1923, "Bowl"), "Drop", &no, false);
    assert!(refused(&d), "{d:?}");
    // Lumbridge: nothing takes an inventory option.
    assert_eq!(
        content_zones::decide_for(
            3222,
            3218,
            0,
            Kind::Item,
            &t(315, "Shrimps"),
            "Eat",
            &no,
            false
        ),
        Decision::False
    );
    // The Bounty Hunter crater: "drop" (case sensitive) of an item worth
    // more than 1000; "Drop" and cheap items pass; an unread value refuses.
    let bh = |option, value| {
        let facts = Facts {
            item_value: value,
            ..Facts::default()
        };
        content_zones::decide_for(
            1560,
            5780,
            0,
            Kind::Item,
            &t(1, "Item"),
            option,
            &facts,
            false,
        )
    };
    assert!(refused(&bh("drop", Some(1001))));
    assert_eq!(bh("drop", Some(1000)), Decision::False);
    assert_eq!(bh("Drop", Some(5000)), Decision::False);
    assert!(refused(&bh("drop", None)));
    // DarkZone (installed) read when no monitor is asked: a lit candle's
    // "Drop" (lowered) is taken; with the monitor asked it is left to it.
    let candle = LightSource::Candle.product();
    let dark = |asked| {
        content_zones::decide_for(
            1750,
            5150,
            0,
            Kind::Item,
            &t(candle, "Lit candle"),
            "Drop",
            &no,
            asked,
        )
    };
    assert!(refused(&dark(false)));
    assert_eq!(dark(true), Decision::False);
    // WildernessZone (installed): an NPC named like a Revenant, read
    // without a monitor.
    let rev = content_zones::decide_for(
        3100,
        3600,
        0,
        Kind::Npc,
        &t(6604, "Revenant imp"),
        "Talk-to",
        &no,
        false,
    );
    assert!(refused(&rev), "{rev:?}");
    // A null name where a branch reads it: the original throws.
    let unnamed = Target {
        id: 1,
        wrapper: None,
        name: None,
    };
    let Decision::Refused(why) =
        content_zones::decide_for(3660, 3490, 0, Kind::Npc, &unnamed, "Talk-to", &no, true)
    else {
        panic!("a nameless NPC in Port Phasmatys was not refused");
    };
    assert!(why.contains("getName() is null"), "{why}");
    // ... and where no branch reads it, nothing happens.
    assert_eq!(
        content_zones::decide_for(3222, 3218, 0, Kind::Npc, &unnamed, "Talk-to", &no, true),
        Decision::False
    );
}
