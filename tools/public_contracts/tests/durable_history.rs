//! PVF: small isolated Git/JSON contract fixtures, no remote or Runtime execution.
use adl_public_contracts::durable_history::{audit, FIXTURE, MARKERS};
use serde_json::json;
use std::{fs, path::Path, process::Command};
fn git(root: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap().trim().into()
}
fn fixture() -> tempfile::TempDir {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    git(root, &["init", "-q"]);
    git(
        root,
        &[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "fixture",
        ],
    );
    let head = git(root, &["rev-parse", "HEAD"]);
    let dir = root.join(".git/csdlc-v2/derived-terminal");
    fs::create_dir_all(&dir).unwrap();
    for issue in [276, 277, 278] {
        fs::write(dir.join(format!("{issue}.json")),serde_json::to_vec(&json!({"schema":"csdlc.derived_terminal.v1","issue":issue,"disposition":"merged","issue_state":"closed_by_merged_pr","merge_sha":head,"canonical_generation":1,"canonical_digest":"a".repeat(64),"pull_request":900})).unwrap()).unwrap();
    }
    let path = root.join(FIXTURE);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, MARKERS.join("\n")).unwrap();
    tmp
}
#[test]
fn retained_ancestry_and_marker_proof_has_explicit_boundary() {
    let tmp = fixture();
    let value = audit(tmp.path()).unwrap();
    assert_eq!(value["status"], "passed");
    assert_eq!(value["terminals"].as_object().unwrap().len(), 3);
    assert!(value["proof_boundary"]
        .as_str()
        .unwrap()
        .contains("not current Runtime execution"));
    fs::write(tmp.path().join(FIXTURE), "ConversationHistoryStore").unwrap();
    assert!(audit(tmp.path())
        .unwrap_err()
        .to_string()
        .contains("marker"));
}
#[test]
fn malformed_cache_fields_and_nonancestor_refuse() {
    let tmp = fixture();
    let path = tmp.path().join(".git/csdlc-v2/derived-terminal/276.json");
    let valid: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    for (field, bad) in [
        ("schema", json!("other")),
        ("issue", json!(true)),
        ("disposition", json!("open")),
        ("canonical_generation", json!(true)),
        ("canonical_generation", json!(0)),
        ("canonical_digest", json!("g".repeat(64))),
        ("merge_sha", json!("--help")),
    ] {
        let mut value = valid.clone();
        value[field] = bad;
        fs::write(&path, serde_json::to_vec(&value).unwrap()).unwrap();
        assert!(audit(tmp.path()).is_err(), "{field}");
    }
    fs::write(&path, "[]").unwrap();
    assert!(audit(tmp.path()).is_err());
    fs::remove_file(path).unwrap();
    assert!(audit(tmp.path()).is_err());
}
#[test]
fn cli_failure_json_and_usage_status() {
    let tmp = tempfile::tempdir().unwrap();
    let binary = env!("CARGO_BIN_EXE_adl-public-contracts");
    let out = Command::new(binary)
        .args([
            "durable-history-parent",
            "--root",
            tmp.path().to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let value: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(value["status"], "failed");
    let out = Command::new(binary)
        .args(["durable-history-parent", "--unknown"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
}
