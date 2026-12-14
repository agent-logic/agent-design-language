//! PVF local_contract: deterministic bounded fixture health and behavior parity;
//! tiny CPU/filesystem, no model quality, provider or product acceptance claim.
use adl_public_contracts::{repo_review_fixture, root};
use std::fs;
#[path = "../../../demos/fixtures/aptitude_atlas_repo_review/target_repo_validator.rs"]
mod target;
#[test]
fn target_preserves_string_composition_without_execution() {
    let dir = tempfile::tempdir().unwrap();
    let marker = dir.path().join("must-not-exist");
    let input = format!("$(touch {})", marker.display());
    assert_eq!(target::run_validation(&input), format!("sh -c {input}"));
    assert!(!marker.exists());
    assert_eq!(
        target::build_manifest(&serde_json::json!({"name":"a","items":[1,2]})).unwrap(),
        serde_json::json!({"name":"a","items":2})
    );
    assert_eq!(
        target::build_manifest(&serde_json::json!({"items":"éλ"})).unwrap()["items"],
        2
    );
    assert!(target::build_manifest(&serde_json::json!({"items":null})).is_err());
}
#[test]
fn fixture_health_and_negative_inputs() {
    let source = root().join("demos/fixtures/aptitude_atlas_repo_review");
    assert!(repo_review_fixture::check(&source).unwrap());
    let dir = tempfile::tempdir().unwrap();
    for name in [
        "subject_manifest_template.json",
        "test_manifest_template.json",
        "run_manifest_template.json",
        "scorecard_template.json",
    ] {
        fs::copy(source.join(name), dir.path().join(name)).unwrap();
    }
    fs::write(dir.path().join("fixture_definition.md"), "fixture").unwrap();
    assert!(repo_review_fixture::check(dir.path()).unwrap());
    fs::write(dir.path().join("subject_manifest_template.json"), "{").unwrap();
    assert!(!repo_review_fixture::check(dir.path()).unwrap());
    fs::copy(
        source.join("subject_manifest_template.json"),
        dir.path().join("subject_manifest_template.json"),
    )
    .unwrap();
    fs::remove_file(dir.path().join("fixture_definition.md")).unwrap();
    assert!(!repo_review_fixture::check(dir.path()).unwrap());
}

#[test]
fn native_generation_is_distinct_and_source_pinned() {
    use sha2::{Digest, Sha256};
    let dir = root().join("demos/fixtures/aptitude_atlas_repo_review");
    let generation: serde_json::Value =
        serde_json::from_slice(&fs::read(dir.join("native_generation.json")).unwrap()).unwrap();
    assert_eq!(generation["fixture_id"], "repo-review-v0.93.3-native-1352");
    assert_eq!(generation["score_transfer_allowed"], false);
    assert_eq!(generation["fresh_evaluation_required"], true);
    assert_eq!(
        generation["source"]["path"],
        "demos/fixtures/aptitude_atlas_repo_review/target_repo_validator.rs"
    );
    assert_eq!(
        generation["source"]["sha256"],
        format!(
            "{:x}",
            Sha256::digest(fs::read(dir.join("target_repo_validator.rs")).unwrap())
        )
    );
    let subject: serde_json::Value =
        serde_json::from_slice(&fs::read(dir.join("subject_manifest_template.json")).unwrap())
            .unwrap();
    let test: serde_json::Value =
        serde_json::from_slice(&fs::read(dir.join("test_manifest_template.json")).unwrap())
            .unwrap();
    assert_eq!(
        subject["run_context"]["fixture_id"],
        generation["fixture_id"]
    );
    assert_eq!(test["fixture_id"], generation["fixture_id"]);
}
