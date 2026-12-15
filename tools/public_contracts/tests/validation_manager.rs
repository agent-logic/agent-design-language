//! PVF: public planning parity and fail-closed routing; no owner or remote workloads.
use adl_public_contracts::validation_manager as manager;
use serde_json::{json, Value};
use std::path::Path;
#[test]
fn retained_planning_snapshots_and_all_platform_routes_match() {
    let fixture: Value =
        serde_json::from_str(include_str!("fixtures/validation_manager/planning.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let g = manager::guardrails(
            &case["manifest"],
            case["max_selected_lanes"].as_i64().unwrap(),
        )
        .unwrap();
        assert_eq!(g, case["guardrails"], "{name} guardrails");
        let p = manager::build_profile(
            Path::new("/fixture"),
            &case["plan"],
            &g,
            Path::new("/fixture/manifest.json"),
            &fixture["families"],
        )
        .unwrap();
        assert_eq!(p, case["profile"], "{name} profile");
        for platform in ["auto", "local", "nessus", "aws_spot", "codebuild", "wuji"] {
            assert_eq!(
                manager::routing(&p, platform, None).unwrap(),
                case["routing"][platform],
                "{name} {platform}"
            )
        }
        assert_eq!(
            manager::remote(&p, "printf '%s' remote", None),
            case["remote"],
            "{name} remote"
        );
    }
}
#[test]
fn retired_families_guardrail_errors_and_shell_argument_boundaries() {
    let g = manager::guardrails(&json!({}), 8).unwrap();
    assert!(manager::build_profile(
        Path::new("/fixture"),
        &json!({}),
        &g,
        Path::new("manifest.json"),
        &json!({"schema_version":"adl.slow_proof_families.v1","families":[{"id":"private"}]})
    )
    .unwrap_err()
    .to_string()
    .contains("retired private"));
    assert!(
        manager::guardrails(&json!({"manager_guardrails":{"max_selected_lanes":{}}}), 8).is_err()
    );
    for malformed in [
        json!(null),
        json!({"rust_pr_fast":true}),
        json!("rust_pr_fast"),
        json!([1]),
    ] {
        assert!(manager::guardrails(
            &json!({"manager_guardrails":{"docs_only_forbidden_lane_ids":malformed}}),
            8
        )
        .is_err());
    }
    assert_eq!(manager::shell_quote("a' b"), "'a'\"'\"' b'");
    assert_eq!(manager::shell_quote(""), "''");
    assert_eq!(manager::shell_quote("a/b-1"), "a/b-1");
}
#[test]
fn local_logs_capture_both_streams_failure_and_empty_runs() {
    use sha2::{Digest, Sha256};
    use std::fs;
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let logs = root.join("logs");
    let cmd = "printf 'stdout fixture'; printf 'stderr fixture' >&2; exit 7";
    let mut profile = json!({"status":"ready_to_run","run":[{"lane_id":"../unsafe lane","reason":"test_fixture","command":cmd},{"lane_id":"second","command":"printf second"}]});
    assert_eq!(
        manager::run_profile(&root, &mut profile, &logs, true).unwrap(),
        1
    );
    assert_eq!(profile["run_status"], "failed");
    assert_eq!(profile["run"][1]["run_status"], "passed");
    let packet: Value = serde_json::from_slice(
        &fs::read(root.join(profile["run"][0]["build_action_log"].as_str().unwrap())).unwrap(),
    )
    .unwrap();
    assert_eq!(packet["exit_code"], 7);
    assert_eq!(packet["status"], "failed");
    assert_eq!(packet["schema_version"], "adl.build_action_log.v1");
    assert_eq!(packet["runner"], "validation_manager");
    assert_eq!(packet["lane_id"], "../unsafe lane");
    assert_eq!(packet["command"], cmd);
    assert_eq!(packet["cwd"], ".");
    assert_eq!(packet["binary_path"], "shell");
    assert_eq!(packet["cache_posture"], "local_target_or_repo_configured");
    for field in ["started_at", "ended_at"] {
        let stamp = packet[field].as_str().unwrap();
        assert!(stamp.ends_with('Z'), "{field}: {stamp}");
        assert_eq!(stamp.len(), 20);
    }
    assert!(packet["elapsed_ms"].as_u64().is_some());
    for field in ["stdout_ref", "stderr_ref", "packet_ref"] {
        let reference = Path::new(packet[field].as_str().unwrap());
        assert!(reference.is_relative(), "{field}: {reference:?}");
        let resolved = root.join(reference).canonicalize().unwrap();
        assert!(resolved.starts_with(&root));
        assert!(resolved.is_file());
    }
    assert_eq!(
        packet["command_sha256"],
        format!("{:x}", Sha256::digest(cmd.as_bytes()))
    );
    assert_eq!(packet["platform"]["collector"], "native_rust");
    assert!(packet["platform"].get("python").is_none());
    assert_eq!(
        fs::read_to_string(root.join(packet["stdout_ref"].as_str().unwrap())).unwrap(),
        "stdout fixture"
    );
    assert_eq!(
        fs::read_to_string(root.join(packet["stderr_ref"].as_str().unwrap())).unwrap(),
        "stderr fixture"
    );
    let manifest: Value =
        serde_json::from_slice(&fs::read(logs.join("manifest.json")).unwrap()).unwrap();
    assert_eq!(manifest["packet_count"], 2);
    assert_eq!(
        manifest["schema_version"],
        "adl.build_action_log_manifest.v1"
    );
    assert_eq!(manifest["runner"], "validation_manager");
    assert_eq!(
        manifest["packets"],
        json!([
            profile["run"][0]["build_action_log"],
            profile["run"][1]["build_action_log"]
        ])
    );
    assert_eq!(manifest["packets"][0], packet["packet_ref"]);
    let mut empty = json!({"status":"no_validation_needed","run":[]});
    assert_eq!(
        manager::run_profile(&root, &mut empty, &root.join("empty"), true).unwrap(),
        0
    );
    assert_eq!(empty["build_action_logs"]["packet_count"], 0);
}
#[test]
fn every_nonlocal_or_ineligible_route_refuses_before_logs() {
    let tmp = tempfile::tempdir().unwrap();
    for route in [
        json!({"decision":"rejected","selected_platform":null}),
        json!({"decision":"selected","selected_platform":"nessus"}),
        json!({"decision":"selected","selected_platform":"aws_spot"}),
    ] {
        let mut p = json!({"status":"ready_to_run","platform_routing":route,"run":[],"escalation":{"required":false},"estimated_cost":{"runtime_class":"normal","selected_lane_count":1}});
        assert_eq!(
            manager::run_profile(tmp.path(), &mut p, &tmp.path().join("refused"), true).unwrap(),
            1
        );
        assert!(!tmp.path().join("refused").exists());
    }
    let mut p = json!({"status":"ready_to_run","remote_runner":{"decision":"rejected"},"run":[]});
    assert!(manager::runnable(&p).is_err());
    p.as_object_mut().unwrap().remove("remote_runner");
    p["status"] = json!("escalation_required");
    assert!(manager::runnable(&p).is_err());
}
#[test]
fn cli_json_text_report_usage_and_local_run_are_consistent() {
    use std::{fs, process::Command};
    let tmp = tempfile::tempdir().unwrap();
    let root = adl_public_contracts::root();
    let changed = tmp.path().join("changed.txt");
    fs::write(&changed, "M\tdocs/README.md\n").unwrap();
    let mut manifest: Value = serde_json::from_slice(
        &fs::read(root.join("adl/config/validation_lane_selector.public.v1.json")).unwrap(),
    )
    .unwrap();
    for lane in manifest["lanes"].as_array_mut().unwrap() {
        if lane["id"] == "public_docs" {
            lane["run_command"] = json!("printf noisy-json-safe-stdout");
            lane["command"] = lane["run_command"].clone()
        }
    }
    let path = tmp.path().join("manifest.json");
    fs::write(&path, serde_json::to_vec(&manifest).unwrap()).unwrap();
    let report = tmp.path().join("report.json");
    let logs = tmp.path().join("logs");
    let binary = env!("CARGO_BIN_EXE_adl-public-contracts");
    let output = Command::new(binary)
        .args(["validation-manager", "--json", "--run", "--changed-files"])
        .arg(&changed)
        .arg("--manifest")
        .arg(&path)
        .arg("--report-out")
        .arg(&report)
        .arg("--build-action-log-dir")
        .arg(&logs)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let v: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(
        v,
        serde_json::from_slice::<Value>(&fs::read(report).unwrap()).unwrap()
    );
    assert_eq!(v["run_status"], "passed");
    assert!(String::from_utf8_lossy(&output.stderr).contains("noisy-json-safe-stdout"));
    let output = Command::new(binary)
        .args(["validation-manager", "--changed-files"])
        .arg(&changed)
        .arg("--manifest")
        .arg(&path)
        .output()
        .unwrap();
    assert!(output.status.success());
    let mut expected = v.clone();
    for k in ["run_status", "build_action_logs"] {
        expected.as_object_mut().unwrap().remove(k);
    }
    for row in expected["run"].as_array_mut().unwrap() {
        row.as_object_mut().unwrap().remove("run_status");
        row.as_object_mut().unwrap().remove("build_action_log");
    }
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        manager::text(&expected)
    );
    for args in [
        vec!["--json=--run"],
        vec!["--run=--json"],
        vec!["--help=--run"],
        vec!["--unknown"],
        vec!["--manifest"],
        vec!["--remote-runner", "bad"],
        vec!["--validation-platform", "bad"],
        vec!["--max-selected-lanes", "bad"],
    ] {
        let out = Command::new(binary)
            .arg("validation-manager")
            .args(args)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(2));
    }
    let out = Command::new(binary)
        .args(["validation-manager", "--changed-files"])
        .arg(&changed)
        .args(["--include-working-tree"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
}
