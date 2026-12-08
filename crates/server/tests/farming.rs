#[path = "../../../oracle/farming/native.rs"]
mod native;
use serde_json::Value;
use sha2::{Digest, Sha256};

const CORPUS: &str = include_str!("../../../fixtures/farming/oracle.jsonl");
const PROVENANCE: &str = include_str!("../../../fixtures/farming/provenance.json");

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

/// Every original farming case replayed over the native library with the
/// same declared state.
#[test]
fn native_farming_matches_the_original_cases() {
    let mut operations = 0;
    let mut defs = None;
    for line in CORPUS.lines() {
        let case: Value = serde_json::from_str(line).unwrap();
        let defs = defs.get_or_insert_with(|| native::Defs::new(&case["defs"]));
        for (n, (expected, actual)) in native::replay(&case, defs).into_iter().enumerate() {
            assert_eq!(
                expected, actual,
                "case {} operation {n} {}",
                case["id"], case["ops"][n]
            );
            operations += 1;
        }
    }
    assert!(operations > 12000, "{operations} operations compared");
}
