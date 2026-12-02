//! PVF local_contract: deterministic JSON topology and CLI refusal fixtures;
//! tiny CPU/disk, no GitHub access or repository changes.
use adl_public_contracts::pr_stack::analyze;
use serde_json::json;
#[test]
fn clean_dag_and_missing_dependencies() {
    let report = analyze(
        &json!({"nodes":[{"issue_number":1},{"issue_number":"2","depends_on":[1]}]}),
        "packet.json",
    )
    .unwrap();
    assert_eq!(report["status"], "clean");
    assert_eq!(report["dependency_graph"]["edges"][0]["confidence"], "high");
    let report = analyze(
        &json!({"nodes":[{"issue_number":1,"depends_on":[9]}]}),
        "packet.json",
    )
    .unwrap();
    assert_eq!(report["status"], "findings");
    assert_eq!(report["findings"][0]["area"], "dependency_order");
    assert_eq!(report["dependency_graph"]["cycle_detected"], false);
}
#[test]
fn cycle_and_base_drift_never_plan_automatic_execution() {
    let report=analyze(&json!({"root_issue":1,"nodes":[{"issue_number":1,"depends_on":[2],"base_ref":"wrong","expected_base_ref":"main"},{"issue_number":2,"depends_on":[1]}]}),"packet.json").unwrap();
    assert_eq!(report["status"], "blocked");
    assert_eq!(report["dependency_graph"]["cycle_detected"], true);
    assert_eq!(report["planned_actions"][0]["safe"], false);
    assert!(report["planned_actions"][0]["command"].is_null());
    assert_eq!(report["handoff_state"]["ready_for_execution"], false);
    assert_eq!(
        analyze(&json!({"nodes":[{"issue_number":1,"depends_on":[1]}]}), "p").unwrap()["status"],
        "blocked"
    );
}
#[test]
fn help_usage_and_blocked_output() {
    use std::{fs, process::Command};
    let binary = env!("CARGO_BIN_EXE_adl-public-contracts");
    let run = |args: &[&str]| {
        Command::new(binary)
            .arg("pr-stack")
            .args(args)
            .output()
            .unwrap()
    };
    assert!(run(&["--help"]).status.success());
    assert_eq!(run(&[]).status.code(), Some(2));
    assert_eq!(run(&["--unknown"]).status.code(), Some(2));
    let temp = tempfile::tempdir().unwrap();
    let input = temp.path().join("input.json");
    let out = temp.path().join("report/out.json");
    fs::write(&input, r#"{"nodes":[{"issue_number":1,"depends_on":[1]}]}"#).unwrap();
    let result = run(&[input.to_str().unwrap(), &format!("--out={}", out.display())]);
    assert_eq!(result.status.code(), Some(1));
    assert!(result.stdout.is_empty());
    assert!(out.is_file());
}

#[test]
fn malformed_topology_never_silently_becomes_clean() {
    for value in [
        json!([]),
        json!({"nodes":[null]}),
        json!({"nodes":[{"issue_number":true}]}),
        json!({"nodes":[{"issue_number":1.5}]}),
        json!({"nodes":[{"base_ref":42,"expected_base_ref":"main"}]}),
    ] {
        assert!(analyze(&value, "p").is_err());
    }
}

#[test]
fn dependency_coercion_is_explicitly_rejected() {
    for dep in [json!(1.0), json!(true), json!("1"), json!(null)] {
        assert!(analyze(
            &json!({"nodes":[{"issue_number":1,"depends_on":[dep]}]}),
            "p"
        )
        .is_err());
    }
}
