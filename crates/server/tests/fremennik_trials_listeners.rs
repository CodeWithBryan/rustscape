#[path = "../../../oracle/fremennik-trials/native.rs"]
mod native;
use serde_json::Value;
use sha2::{Digest, Sha256};

const CORPUS: &str = include_str!("../../../fixtures/fremennik-trials/oracle.jsonl");
const PROVENANCE: &str = include_str!("../../../fixtures/fremennik-trials/provenance.json");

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

/// Every original Fremennik Trials case replayed over
/// `trials_listeners` and `seers_house` with the same declared state.
#[test]
fn native_fremennik_trials_listeners_match_the_original_cases() {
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
    assert!(operations > 3000, "{operations} operations compared");
}
