//! PVF: JSON response/payload transforms only. No GitHub connection or mutation.
use adl_public_contracts::merge_gate_data as gate;
use serde_json::{json, Value};
fn ruleset() -> Value {
    json!({"id":1,"name":"main-protection","target":"branch","enforcement":"active","conditions":{"ref_name":{"include":["~DEFAULT_BRANCH"],"exclude":[]}},"rules":[{"type":"required_status_checks","parameters":{"strict_required_status_checks_policy":false,"do_not_enforce_on_create":true,"required_status_checks":[{"context":"adl-ci","integration_id":15368}]}},{"type":"pull_request","parameters":{"required_approving_review_count":2}}],"bypass_actors":[{"actor_id":123,"actor_type":"Team","bypass_mode":"pull_request"}]})
}
#[test]
fn payload_preserves_existing_rules_checks_conditions_and_bypass() {
    let original = ruleset();
    let applied = gate::apply_payload(&original, "apply").unwrap();
    assert_eq!(applied["rules"][1], original["rules"][1]);
    assert_eq!(applied["conditions"], original["conditions"]);
    assert_eq!(applied["bypass_actors"], original["bypass_actors"]);
    assert_eq!(
        applied["rules"][0]["parameters"]["do_not_enforce_on_create"],
        true
    );
    assert_eq!(
        applied["rules"][0]["parameters"]["required_status_checks"][0],
        original["rules"][0]["parameters"]["required_status_checks"][0]
    );
    assert_eq!(
        applied["rules"][0]["parameters"]["required_status_checks"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(gate::apply_payload(&applied, "apply").unwrap(), applied);
    assert_eq!(
        gate::report(
            "owner/repo",
            "main",
            "apply",
            &applied,
            "repository_ruleset"
        )
        .unwrap()["compliant"],
        true
    );
    let rolled = gate::apply_payload(&applied, "rollback").unwrap();
    let report = gate::report(
        "owner/repo",
        "main",
        "rollback",
        &rolled,
        "repository_ruleset",
    )
    .unwrap();
    assert_eq!(report["strict"], false);
    assert_eq!(report["rollback_ready"], true);
    assert_eq!(report["compliant"], true);
    let added = gate::apply_payload(&json!({"name":"new","rules":[]}), "apply").unwrap();
    assert_eq!(
        added["conditions"]["ref_name"]["include"],
        json!(["~DEFAULT_BRANCH"])
    );
    assert_eq!(
        added["rules"][0]["parameters"]["do_not_enforce_on_create"],
        false
    );
}
#[test]
fn malformed_members_after_selected_rule_refuse_before_emission() {
    let mut payload = ruleset();
    payload["rules"].as_array_mut().unwrap().push(Value::Null);
    assert!(gate::apply_payload(&payload, "apply").is_err());
    for malformed in [
        Value::Null,
        json!(1),
        json!({"context":null}),
        json!({"context":""}),
    ] {
        let mut payload = ruleset();
        payload["rules"][0]["parameters"]["required_status_checks"]
            .as_array_mut()
            .unwrap()
            .push(malformed);
        assert!(gate::apply_payload(&payload, "apply").is_err());
    }
}
#[test]
fn exact_branch_conditions_and_active_ruleset_selection() {
    let mut p = ruleset();
    assert!(gate::matches_branch(&p, "main").unwrap());
    assert!(!gate::matches_branch(&p, "release/v1").unwrap());
    p["conditions"]["ref_name"]["include"] = json!(["refs/heads/release/*"]);
    assert!(!gate::matches_branch(&p, "release/v1").unwrap());
    p["conditions"]["ref_name"]["include"] = json!(["refs/heads/release/v1"]);
    assert!(gate::matches_branch(&p, "release/v1").unwrap());
    p["conditions"]["ref_name"]["exclude"] = json!(["release/v1"]);
    assert!(!gate::matches_branch(&p, "release/v1").unwrap());
    p["conditions"] = json!("malformed");
    assert!(gate::matches_branch(&p, "main").is_err());
    let rows = json!([null,{"target":"branch","enforcement":"disabled"},{"target":"branch","enforcement":"active","_links":{"self":{"href":"https://api.github.test/repos/owner/repo/rulesets/1"}}}]);
    assert_eq!(
        gate::urls(&rows).unwrap(),
        vec!["https://api.github.test/repos/owner/repo/rulesets/1"]
    );
    assert!(gate::urls(&json!({})).is_err());
    assert!(gate::urls(&json!([{"target":"branch","enforcement":"active","_links":{"self":{"href":"url\nsecond"}}}])).is_err());
}
#[test]
fn reports_fail_closed_for_missing_checks_and_malformed_values() {
    let p = gate::report(
        "owner/repo",
        "main",
        "inspect",
        &json!({"strict":false,"contexts":["adl-ci"]}),
        "required_status_checks_strict",
    )
    .unwrap();
    assert_eq!(p["compliant"], false);
    assert_eq!(p["missing_contexts"], json!(["adl-coverage"]));
    let p=gate::report("owner/repo","main","inspect",&json!({"strict":true,"checks":[{"context":"adl-coverage"},{"context":"adl-ci"},{"context":"adl-ci"}]}),"required_status_checks_strict").unwrap();
    assert_eq!(p["compliant"], true);
    assert_eq!(p["observed_contexts"], json!(["adl-ci", "adl-coverage"]));
    for bad in [
        json!({"strict":"false","contexts":["adl-ci","adl-coverage"]}),
        json!({"strict":true,"contexts":"adl-ci"}),
        json!({"rules":{}}),
    ] {
        assert!(gate::report(
            "o/r",
            "main",
            "inspect",
            &bad,
            if bad.get("rules").is_some() {
                "repository_ruleset"
            } else {
                "required_status_checks_strict"
            }
        )
        .is_err())
    }
}
#[test]
fn cli_report_exit_codes_and_unicode_encoding() {
    use std::{fs, process::Command};
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("input.json");
    fs::write(
        &path,
        serde_json::to_vec(&json!({"strict":false,"contexts":["adl-ci"]})).unwrap(),
    )
    .unwrap();
    let binary = env!("CARGO_BIN_EXE_adl-public-contracts");
    let out = Command::new(binary)
        .args([
            "final-merge-gate-data",
            "report",
            "owner/repo",
            "Gödel",
            "inspect",
        ])
        .arg(&path)
        .args(["1", "required_status_checks_strict"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    let value: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(value["branch"], "Gödel");
    assert!(String::from_utf8_lossy(&out.stdout).contains("G\\u00f6del"));
    assert_eq!(
        Command::new(binary)
            .args(["final-merge-gate-data", "unknown"])
            .output()
            .unwrap()
            .status
            .code(),
        Some(1)
    );
}
