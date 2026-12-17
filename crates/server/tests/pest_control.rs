#[path = "../../../oracle/pest-control/native.rs"]
mod native;
use serde_json::Value;
use sha2::{Digest, Sha256};

const CORPUS: &str = include_str!("../../../fixtures/pest-control/oracle.jsonl");
const PROVENANCE: &str = include_str!("../../../fixtures/pest-control/provenance.json");

#[test]
fn the_fixture_is_the_one_its_provenance_names() {
    let provenance: Value = serde_json::from_str(PROVENANCE).unwrap();
    let digest: String = Sha256::digest(CORPUS.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert_eq!(provenance["fixtureSha256"], digest);
    assert_eq!(
        provenance["caseCount"].as_u64().unwrap() as usize,
        CORPUS.lines().count()
    );
}

/// Every original Pest Control case replayed over
/// `world::pest_control` with the same declared state.
#[test]
fn native_pest_control_matches_the_original_cases() {
    let mut operations = 0;
    for line in CORPUS.lines() {
        let case: Value = serde_json::from_str(line).unwrap();
        let actual = native::replay(&case);
        let (expected, actual) = (
            case["expected"].as_array().unwrap(),
            actual.as_array().unwrap(),
        );
        assert_eq!(expected.len(), actual.len(), "case {}", case["name"]);
        for (n, (e, a)) in expected.iter().zip(actual).enumerate() {
            let at = format!("case {} operation {n} {}", case["name"], case["ops"][n]);
            let (et, at_) = (
                e["trace"].as_array().unwrap(),
                a["trace"].as_array().unwrap(),
            );
            for (i, (x, y)) in et.iter().zip(at_).enumerate() {
                assert_eq!(x, y, "{at}: trace row {i}");
            }
            assert_eq!(
                et.len(),
                at_.len(),
                "{at}: trace length; expected {et:?}, got {at_:?}"
            );
            assert_eq!(e["result"], a["result"], "{at}: result");
            assert_eq!(e["throws"], a["throws"], "{at}: throws");
            assert_eq!(e["state"], a["state"], "{at}: state");
            operations += 1;
        }
    }
    assert!(operations > 0, "{operations} operations compared");
}
