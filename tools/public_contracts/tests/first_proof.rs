//! PVF: tracked historical reproduction and isolated tamper fixtures; no runtime.
use adl_public_contracts::{
    first_proof::{
        build, generate, metrics_json, minutes, render, required_paths, validate, METRICS, PACKET,
        REPORT,
    },
    root,
};
use serde_json::{json, Value};
use std::{fs, path::Path};
fn snapshot() -> Value {
    serde_json::from_slice(
        &fs::read(
            root()
                .join(PACKET)
                .join("ct_demo_001_timeline_snapshot.json"),
        )
        .unwrap(),
    )
    .unwrap()
}
#[test]
fn exact_tracked_metrics_and_report_reproduction() {
    let root = root();
    let packet = root.join(PACKET);
    let tmp = tempfile::tempdir().unwrap();
    generate(
        &root,
        &packet.join("ct_demo_001_timeline_snapshot.json"),
        tmp.path(),
    )
    .unwrap();
    for name in [METRICS, REPORT] {
        assert_eq!(
            fs::read(packet.join(name)).unwrap(),
            fs::read(tmp.path().join(name)).unwrap(),
            "{name}"
        );
    }
    validate(&root, &packet).unwrap();
}
fn copy_packet(out: &Path) {
    for name in [
        "README.md",
        "FIRST_PROOF_DEMO_PACKET_v0.91.3.md",
        "ct_demo_001_timeline_snapshot.json",
        METRICS,
        REPORT,
    ] {
        fs::copy(root().join(PACKET).join(name), out.join(name)).unwrap();
    }
}
#[test]
fn missing_classification_and_metric_tamper_refuse() {
    let tmp = tempfile::tempdir().unwrap();
    copy_packet(tmp.path());
    let report = fs::read_to_string(tmp.path().join(REPORT)).unwrap();
    fs::write(
        tmp.path().join(REPORT),
        report.replace("## Proof Classification", "## Classification"),
    )
    .unwrap();
    assert!(validate(&root(), tmp.path())
        .unwrap_err()
        .to_string()
        .contains("report missing required snippets"));
    fs::write(tmp.path().join(REPORT), report).unwrap();
    fs::write(tmp.path().join(METRICS), "{}").unwrap();
    assert!(validate(&root(), tmp.path())
        .unwrap_err()
        .to_string()
        .contains("drifted"));
}
#[test]
fn missing_card_changes_evidence_classification_without_invented_proof() {
    let tmp = tempfile::tempdir().unwrap();
    for path in required_paths().unwrap() {
        let to = tmp.path().join(&path);
        fs::create_dir_all(to.parent().unwrap()).unwrap();
        fs::copy(root().join(path), to).unwrap();
    }
    let card = required_paths()
        .unwrap()
        .into_iter()
        .find(|p| p.ends_with("/cards/sip.md"))
        .unwrap();
    fs::remove_file(tmp.path().join(card)).unwrap();
    let metrics = build(&snapshot(), tmp.path()).unwrap();
    assert_eq!(
        metrics["classification"]["csdlc_first_proof"],
        "non_proving"
    );
    assert_eq!(
        metrics["evidence_quality"]["evidence_bundle_completeness"],
        "incomplete"
    );
}
#[test]
fn timestamp_rounding_and_invalid_windows() {
    assert_eq!(
        minutes("2026-01-01T00:00:00Z", "2026-01-01T00:02:40.5Z").unwrap(),
        2.67
    );
    assert_eq!(
        minutes("2026-01-01T01:00:00+01:00", "2026-01-01T00:05:00Z").unwrap(),
        5.0
    );
    assert!(minutes("2026-01-01T00:00:00", "2026-01-01T00:05:00Z").is_err());
    let mut value = snapshot();
    value["work_package_chain"][0]["pr"]["mergedAt"] = json!("2000-01-01T00:00:00Z");
    assert!(build(&value, &root()).is_err());
    value["work_package_chain"] = json!([]);
    assert!(build(&value, &root()).is_err());
}
#[test]
fn literal_placeholder_text_and_ascii_json_custody() {
    let mut metrics = build(&snapshot(), &root()).unwrap();
    metrics["transition_id"] = json!("{{TIMING_ROWS}} é𝛑");
    assert!(render(&metrics).unwrap().contains("`{{TIMING_ROWS}} é𝛑`"));
    let serialized = metrics_json(&metrics).unwrap();
    assert!(serialized.is_ascii());
    assert!(serialized.contains("\\u00e9"));
    assert_eq!(serde_json::from_str::<Value>(&serialized).unwrap(), metrics);
}

#[test]
fn mixed_timezone_windows_cannot_make_a_negative_elapsed_target_prove() {
    let mut value = snapshot();
    value["work_package_chain"]
        .as_array_mut()
        .unwrap()
        .truncate(2);
    for (i, start, ready, end) in [
        (
            0,
            "2026-01-01T10:00:00+14:00",
            "2026-01-01T10:00:30+14:00",
            "2026-01-01T10:01:00+14:00",
        ),
        (
            1,
            "2026-01-01T09:59:00-12:00",
            "2026-01-01T09:59:30-12:00",
            "2026-01-01T10:00:00-12:00",
        ),
    ] {
        value["work_package_chain"][i]["issue"]["createdAt"] = json!(start);
        value["work_package_chain"][i]["pr"]["createdAt"] = json!(ready);
        value["work_package_chain"][i]["pr"]["mergedAt"] = json!(end);
    }
    let metrics = build(&value, &root()).unwrap();
    assert_eq!(
        metrics["timing_metrics"]["actual_transition_elapsed_minutes"],
        json!(1560.0)
    );
    assert_eq!(
        metrics["classification"]["literal_five_minute_target"],
        "non_proving"
    );
}
