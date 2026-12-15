//! PVF: failure/status metadata, filtered doc fixture only; historical all-surface
//! refusal remains in the shell entry point and is not relabeled as acceptance.
use adl_public_contracts::{quality_gate_status::failed, root};
use serde_json::{json, Value};
use std::{fs, path::Path, process::Command};
#[test]
fn failure_order_and_malformed_records_refuse() {
    assert_eq!(failed(&json!({"checks":{"z":{"status":"FAIL"},"a":{"status":"FAIL"},"skip":{"status":"SKIP"}}})).unwrap(),vec!["a","z"]);
    assert!(failed(&json!({"checks":[]})).is_err());
    assert!(failed(&json!({"checks":{"bad":null}})).is_err());
}
#[test]
#[cfg(unix)]
fn synthetic_validator_success_preserves_generated_filtered_record_contract() {
    use std::os::unix::fs::PermissionsExt;
    let tmp = tempfile::tempdir().unwrap();
    let bin = tmp.path().join("bin");
    fs::create_dir(&bin).unwrap();
    let cargo = bin.join("cargo");
    fs::write(
        &cargo,
        r#"#!/usr/bin/env bash
set -euo pipefail
while [[ $# -gt 0 ]]; do
  if [[ "$1" == -- ]]; then
    shift
    case "${1:-}" in
      quality-review-surfaces) exit 0 ;;
      quality-gate-status) exec "${ADL_QUALITY_STATUS_TEST_BINARY:?}" "$@" ;;
      *) exit 77 ;;
    esac
  fi
  shift
done
exit 77
"#,
    )
    .unwrap();
    fs::set_permissions(&cargo, fs::Permissions::from_mode(0o755)).unwrap();
    let out = tmp.path().join("packet");
    let result=Command::new("bash").arg(root().join("adl/tools/demo_v0913_quality_gate.sh")).arg(&out)
      .env("PATH",format!("{}:{}",bin.display(),std::env::var("PATH").unwrap_or_default()))
      .env("ADL_QUALITY_STATUS_TEST_BINARY",env!("CARGO_BIN_EXE_adl-public-contracts"))
      .env("ADL_V0913_QUALITY_GATE_ONLY_CHECKS","quality_gate_doc_surface,quality_gate_packet_surface,demo_coverage_surface,demo_matrix_wp11_row")
      .env("ADL_V0913_QUALITY_GATE_RUN_HEAVY","0").env("ADL_V0913_QUALITY_GATE_INSPECT_ONLY","0").env("ADL_V0913_QUALITY_GATE_FORCE_FAIL_CHECKS","").output().unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let manifest: Value =
        serde_json::from_slice(&fs::read(out.join("quality_gate_record.json")).unwrap()).unwrap();
    assert_eq!(manifest["demo_id"], "D19");
    assert_eq!(manifest["manifest_version"], "adl.v0913.quality_gate.v1");
    assert_eq!(manifest["mode"], "filtered");
    for key in [
        "quality_gate_doc_surface",
        "quality_gate_packet_surface",
        "demo_coverage_surface",
        "demo_matrix_wp11_row",
    ] {
        assert_eq!(manifest["checks"][key]["status"], "PASS")
    }
    for key in ["fmt", "clippy"] {
        assert_eq!(manifest["checks"][key]["status"], "SKIP")
    }
    assert!(failed(&manifest).unwrap().is_empty());
}
#[test]
fn actual_filtered_doc_failure_inspection_and_portable_logs() {
    let tmp = tempfile::tempdir().unwrap();
    let script = root().join("adl/tools/demo_v0913_quality_gate.sh");
    for (name, inspect, force, success) in [
        ("pass", "0", false, true),
        ("fail", "0", true, false),
        ("inspect", "1", true, true),
    ] {
        let out = tmp.path().join(name);
        let result = Command::new("bash")
            .arg(&script)
            .arg(&out)
            .env(
                "ADL_V0913_QUALITY_GATE_ONLY_CHECKS",
                "quality_gate_doc_surface",
            )
            .env("ADL_V0913_QUALITY_GATE_RUN_HEAVY", "0")
            .env("ADL_V0913_QUALITY_GATE_INSPECT_ONLY", inspect)
            .env(
                "ADL_V0913_QUALITY_GATE_FORCE_FAIL_CHECKS",
                if force {
                    "quality_gate_doc_surface"
                } else {
                    ""
                },
            )
            .output()
            .unwrap();
        assert_eq!(
            result.status.success(),
            success,
            "{name}: {}",
            String::from_utf8_lossy(&result.stderr)
        );
        let manifest: Value =
            serde_json::from_slice(&fs::read(out.join("quality_gate_record.json")).unwrap())
                .unwrap();
        let check = &manifest["checks"]["quality_gate_doc_surface"];
        assert_eq!(check["status"], if force { "FAIL" } else { "PASS" });
        if force {
            assert_eq!(check["reason"], "forced_failure");
            assert!(String::from_utf8_lossy(&result.stderr)
                .contains("quality gate failed checks: quality_gate_doc_surface"));
        }
        if inspect == "1" {
            assert_eq!(manifest["mode"], "inspect_only")
        }
        for row in manifest["checks"].as_object().unwrap().values() {
            assert!(!Path::new(row["log"].as_str().unwrap()).is_absolute())
        }
        let readme = fs::read_to_string(out.join("README.md")).unwrap();
        assert!(readme.contains("does not by itself declare `v0.91.3` docs-reviewed, internally reviewed, externally reviewed, or release-ready"));
    }
}
#[test]
fn cli_preserves_failure_exit_and_inspect_only_diagnostics() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("manifest.json");
    fs::write(
        &path,
        r#"{"checks":{"z":{"status":"FAIL"},"a":{"status":"FAIL"}}}"#,
    )
    .unwrap();
    let binary = env!("CARGO_BIN_EXE_adl-public-contracts");
    for (inspect, code) in [("0", 1), ("1", 0), ("garbage", 1)] {
        let out = Command::new(binary)
            .arg("quality-gate-status")
            .arg(&path)
            .arg(inspect)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(code));
        assert!(out.stdout.is_empty());
        assert_eq!(
            String::from_utf8(out.stderr).unwrap(),
            format!(
                "quality gate failed checks: a, z\nquality gate manifest preserved at {}\n",
                path.display()
            )
        );
    }
}
