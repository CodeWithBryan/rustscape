#[path = "../../../oracle/pest-control-reward/native.rs"]
mod native;
use serde_json::Value;
use sha2::{Digest, Sha256};

const CORPUS: &str = include_str!("../../../fixtures/pest-control-reward/oracle.jsonl");
const PROVENANCE: &str = include_str!("../../../fixtures/pest-control-reward/provenance.json");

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

/// Every original Pest Control reward case replayed over
/// `world::pest_control::reward` with the same declared state.
#[test]
fn native_pest_control_reward_matches_the_original_cases() {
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
            assert_eq!(
                e, a,
                "case {} operation {n} {}",
                case["name"], case["ops"][n]
            );
            operations += 1;
        }
    }
    assert!(operations > 2000, "{operations} operations compared");
}
