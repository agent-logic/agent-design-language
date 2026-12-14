//! PVF: local metadata encoding only; no host mutation or SSM/cloud connection.
use adl_public_contracts::polis_status::render;
use serde_json::{json, Value};
use std::{collections::BTreeMap, process::Command};
fn fields() -> BTreeMap<String, String> {
    [
        ("HOST_LABEL", "Quoted \"host\"\nGödel 😀\u{7f}"),
        ("OS_NAME", "fixture"),
        ("OS_VERSION", "1"),
        ("REPO_NAME", "fixture-repo"),
        ("REPO_PRESENT", "true"),
        ("GIT_BRANCH", "main"),
        ("GIT_COMMIT_SHORT", "abc123"),
        ("SSM_AGENT_INSTALLED", "false"),
    ]
    .into_iter()
    .map(|(k, v)| (k.into(), v.into()))
    .collect()
}
#[test]
fn original_field_order_escaping_and_boolean_semantics_hold() {
    let env = fields();
    let text = render(&env, "2026-12-14T00:00:00Z").unwrap();
    let v: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(v["host_label"], env["HOST_LABEL"]);
    assert_eq!(v["repo_present"], true);
    assert_eq!(v["ssm_agent_installed"], false);
    assert_eq!(v["schema_version"], "adl.local_polis_status.v1");
    assert!(text.contains("G\\u00f6del \\ud83d\\ude00\\u007f"));
    assert!(text.find("\"schema_version\"").unwrap() < text.find("\"generated_at_utc\"").unwrap());
    let mut env = env;
    env.insert("REPO_PRESENT".into(), "TRUE".into());
    assert_eq!(
        serde_json::from_str::<Value>(&render(&env, "stamp").unwrap()).unwrap()["repo_present"],
        false
    );
    env.remove("HOST_LABEL");
    assert!(render(&env, "stamp").is_err());
}
#[test]
fn cli_uses_only_allowlisted_fields_and_no_credentials() {
    let binary = env!("CARGO_BIN_EXE_adl-public-contracts");
    let mut command = Command::new(binary);
    command.arg("polis-status-env");
    for (k, v) in fields() {
        command.env(k, v);
    }
    command.env("UNRELATED_SECRET", "must-not-appear");
    let out = command.output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let v: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v.as_object().unwrap().len(), 10);
    assert!(!String::from_utf8_lossy(&out.stdout).contains("must-not-appear"));
    assert!(v["generated_at_utc"].as_str().unwrap().ends_with('Z'));
    assert_eq!(v["os_name"], json!("fixture"));
    assert_eq!(
        Command::new(binary)
            .args(["polis-status-env", "unexpected"])
            .output()
            .unwrap()
            .status
            .code(),
        Some(2)
    );
}
