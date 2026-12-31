//! PVF: fixture arithmetic, report parity and malformed input; no workloads.
use adl_public_contracts::{
    ccc::{compute, markdown, report, COUNTERS},
    root,
};
use serde_json::{json, Value};
use std::fs;
#[test]
fn tracked_fixture_report_parity_and_determinism() {
    let root = root();
    let actual = report(&root.join("demos/fixtures/ccc_v0")).unwrap();
    let expected: Value = serde_json::from_str(
        &fs::read_to_string(root.join("demos/v0.90.3/ccc_v0/ccc_v0_report.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(actual, expected);
    let expected = fs::read_to_string(root.join("demos/v0.90.3/ccc_v0/ccc_v0_report.md"))
        .unwrap()
        .replace(
            "`adl/tools/compute_ccc_v0.py`",
            "`adl-public-contracts ccc-v0`",
        );
    assert_eq!(markdown(&actual).unwrap(), expected);
    let again = report(&root.join("demos/fixtures/ccc_v0")).unwrap();
    assert_eq!(
        serde_json::to_vec_pretty(&actual).unwrap(),
        serde_json::to_vec_pretty(&again).unwrap()
    );
    assert_eq!(
        markdown(&actual).unwrap().as_bytes(),
        markdown(&again).unwrap().as_bytes()
    );
    for forbidden in [
        "is a moral worth score",
        "is an absolute intelligence score",
        "is a pricing score",
        "is a productivity ranking",
    ] {
        assert!(!markdown(&actual)
            .unwrap()
            .to_lowercase()
            .contains(forbidden));
    }
    assert_eq!(actual, report(&root.join("demos/fixtures/ccc_v0")).unwrap());
}
fn fixture() -> Value {
    json!({"schema_version":"adl.ccc.v0.fixture.v1","run_id":"fixture","task_label":"fixture","trace_family":"fixture","source_note":"fixture","termination_reason":"success","counters":COUNTERS.iter().map(|k|((*k).into(),json!(0))).collect::<serde_json::Map<String,Value>>()})
}
#[test]
fn tie_order_half_steps_termination_and_input_restrictions() {
    let mut v = fixture();
    assert_eq!(
        compute(&v).unwrap()["ccc_metric"]["dominant_cost_driver"],
        "framing"
    );
    v["counters"]["num_steps"] = json!(1);
    assert_eq!(compute(&v).unwrap()["ccc_metric"]["total"], json!(0.5));
    v["termination_reason"] = json!("no_progress");
    assert_eq!(compute(&v).unwrap()["ccc_metric"]["total"], json!(5.5));
    for bad in [
        json!(true),
        json!(-1),
        json!(1.5),
        json!(1_000_000_000_001_u64),
        json!(null),
    ] {
        v["counters"]["num_steps"] = bad;
        assert!(compute(&v).is_err());
    }
    for raw in [
        "/Users/example",
        "/private/example",
        "/tmp/example",
        r"C:\\example",
    ] {
        let mut v = fixture();
        v["source_note"] = json!(raw);
        assert!(compute(&v).is_err(), "{raw}");
    }
    let mut v = fixture();
    v["counters"].as_object_mut().unwrap().remove("num_steps");
    assert!(compute(&v).is_err());
    assert!(compute(&json!([])).is_err());
    assert!(report(tempfile::tempdir().unwrap().path()).is_err());
}

#[test]
fn fixture_text_is_never_reinterpreted_as_template_syntax() {
    let mut value = report(&root().join("demos/fixtures/ccc_v0")).unwrap();
    value["runs"][0]["run_id"] = json!("{{COMPARISON}}");
    value["runs"][0]["task_label"] = json!("{{INTERPRETATIONS}}");
    assert!(markdown(&value)
        .unwrap()
        .contains("| {{COMPARISON}} | {{INTERPRETATIONS}} |"));
}
#[test]
fn cli_help_equal_options_and_input_refusals() {
    use std::process::Command;
    let binary = env!("CARGO_BIN_EXE_adl-public-contracts");
    for args in [
        vec!["--unknown"],
        vec!["--fixtures-dir"],
        vec!["--fixtures-dir=missing-ccc-fixtures"],
    ] {
        let rejected = Command::new(binary)
            .arg("ccc-v0")
            .args(args)
            .output()
            .unwrap()
            .status
            .code();
        assert_eq!(rejected, Some(2));
    }
    for flag in ["--help", "-h"] {
        let help_status = Command::new(binary)
            .args(["ccc-v0", flag])
            .output()
            .unwrap()
            .status
            .success();
        assert!(help_status);
    }
    let out = Command::new(binary)
        .args(["ccc-v0", "--fixtures-dir"])
        .arg(root().join("demos/fixtures/ccc_v0_invalid"))
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("missing required counter 'num_model_calls'")
    );
}
