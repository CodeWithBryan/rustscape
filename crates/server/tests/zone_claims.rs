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
}
