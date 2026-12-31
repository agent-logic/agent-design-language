//! PVF: syntax/safety metadata; no skill execution or owner package restoration.
use adl_ci_contracts::frontmatter::validate;
use serde_json::Value;
#[test]
fn original_thirty_five_case_oracle_matches() {
    let v: Value = serde_json::from_str(include_str!("fixtures/frontmatter.json")).unwrap();
    for c in v["cases"].as_array().unwrap() {
        let result = validate(c["text"].as_str().unwrap());
        assert_eq!(
            result.is_ok(),
            c["original_pass"].as_bool().unwrap(),
            "{}: {result:?}",
            c["name"]
        )
    }
}
#[test]
fn framing_resource_bounds_and_inert_text() {
    for text in [
        "name: fixture\n",
        "---\r\nname: fixture\r\n---\r\n",
        "---\nname: fixture\n---",
    ] {
        assert!(validate(text).is_err())
    }
    let nested = format!("---\nvalue: {}0{}\n---\n", "[".repeat(129), "]".repeat(129));
    assert!(validate(&nested).unwrap_err().contains("nesting"));
    let huge = format!("---\nname: {}\n---\n", "x".repeat(1024 * 1024));
    assert!(validate(&huge).unwrap_err().contains("1 MiB"));
    assert!(validate("---\nname: '*anchor !ruby/object:Object'\n---\n").is_ok());
}
#[test]
fn cli_checks_multiple_paths_and_propagates_failure() {
    use std::{fs, process::Command};
    let tmp = tempfile::tempdir().unwrap();
    let good = tmp.path().join("good.md");
    let bad = tmp.path().join("bad.md");
    fs::write(&good, "---\nname: fixture\n---\n").unwrap();
    fs::write(&bad, "---\nname: one\nname: two\n---\n").unwrap();
    let binary = env!("CARGO_BIN_EXE_adl-ci-contracts");
    let valid_status = Command::new(binary)
        .arg("skill-frontmatter")
        .arg(&good)
        .status()
        .unwrap()
        .success();
    assert!(valid_status);
    let out = Command::new(binary)
        .arg("skill-frontmatter")
        .arg(&good)
        .arg(&bad)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("duplicate frontmatter key"));
    let missing = Command::new(binary)
        .arg("skill-frontmatter")
        .output()
        .unwrap()
        .status
        .code();
    assert_eq!(missing, Some(1));
}
