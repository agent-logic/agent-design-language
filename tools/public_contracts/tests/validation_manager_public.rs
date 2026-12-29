//! Current public-manifest successors to retained shell manager scenarios.
//! Planning only: no owner, provider, remote runner or release qualification.
use serde_json::{json, Value};
use std::{collections::BTreeSet, fs, path::Path, process::Command};

fn profile(paths: &[&str], cwd: &Path, extra: &[&str]) -> Value {
    let changed = cwd.join("changed.txt");
    fs::write(
        &changed,
        paths
            .iter()
            .map(|p| format!("M\t{p}\n"))
            .collect::<String>(),
    )
    .unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_adl-public-contracts"))
        .current_dir(cwd)
        .args([
            "validation-manager",
            "--json",
            "--changed-files",
            "changed.txt",
        ])
        .args(extra)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

fn lanes(p: &Value) -> BTreeSet<&str> {
    p["run"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["lane_id"].as_str().unwrap())
        .collect()
}

fn ready(p: &Value) {
    assert_eq!(p["schema_version"], "adl.validation_profile.v1");
    assert_eq!(p["status"], "ready_to_run");
    assert_eq!(p["pr_publication_sufficient"], true);
    assert_eq!(p["escalation"]["required"], false);
    assert_eq!(p["escalation"]["reasons"], json!([]));
    assert_eq!(p["diagnostics"], json!([]));
}

#[test]
fn current_inventory_owner_component_and_refusal_paths_keep_distinct_obligations() {
    let tmp = tempfile::tempdir().unwrap();
    let inventory = [
        "adl/tools/validation_inventory.sh",
        "tools/public_contracts/src/validation_inventory.rs",
    ];
    let p = profile(&inventory, tmp.path(), &[]);
    ready(&p);
    assert_eq!(lanes(&p), BTreeSet::from(["public_validation_inventory"]));
    assert_eq!(p["run"][0]["matched_paths"], json!(inventory));
    assert_eq!(
        p["behavior_surfaces"][0]["proof_role"],
        "inventory_generation_not_owner_test_qualification"
    );

    let owner = [
        "tools/sprint_contracts/run_owner_correspondence.py",
        "tools/sprint_contracts/owner_inputs.json",
        "adl/tools/test_install_adl_operational_skills.sh",
    ];
    let p = profile(&owner, tmp.path(), &[]);
    assert_eq!(p["pr_publication_sufficient"], false);
    assert_eq!(p["escalation"]["required"], true);
    assert!(!lanes(&p).contains("sprint_conductor_contracts"));
    let mut mixed = owner.to_vec();
    mixed.push("docs/milestones/v0.91.6/README.md");
    let p = profile(&mixed, tmp.path(), &[]);
    assert_eq!(p["pr_publication_sufficient"], false);
    assert_eq!(p["escalation"]["required"], true);
    assert!(lanes(&p).contains("public_docs"));
    assert!(!lanes(&p).contains("sprint_conductor_contracts"));
    mixed.push("csdlc-v2/src/retired-unmapped-contract.rs");
    let p = profile(&mixed, tmp.path(), &[]);
    assert_ne!(p["status"], "ready_to_run");
    assert_eq!(p["pr_publication_sufficient"], false);
    assert_eq!(p["escalation"]["required"], true);
    assert!(p["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .any(|v| v["code"] == "unmapped_review_requires_escalation"));

    let support = [
        "adl/tools/install_owner_binaries.sh",
        "adl/tools/owner_binary_resolution.sh",
        "adl/tools/test_owner_binary_install.sh",
        "adl/tools/ensure_csm_binary.sh",
        "adl/tools/test_ensure_csm_binary.sh",
    ];
    let p = profile(&support, tmp.path(), &[]);
    ready(&p);
    assert_eq!(
        lanes(&p),
        BTreeSet::from(["public_source", "csm_retired_route_diagnostics"])
    );
    for row in p["run"].as_array().unwrap() {
        assert_eq!(
            row["matched_paths"],
            if row["lane_id"] == "public_source" {
                json!(&support[..3])
            } else {
                json!(&support[3..])
            }
        );
    }
    for (rows, key) in [
        (&p["behavior_surfaces"], "id"),
        (&p["validation_dag"]["nodes"], "behavior_surface"),
    ] {
        let rows = rows.as_array().unwrap();
        let unique: BTreeSet<_> = rows.iter().map(|v| v[key].as_str().unwrap()).collect();
        assert_eq!(unique.len(), rows.len());
    }
}

#[test]
fn portable_relative_inputs_and_report_preserve_public_docs_contract() {
    let tmp = tempfile::tempdir().unwrap();
    let p = profile(
        &["docs/milestones/v0.91.6/README.md"],
        tmp.path(),
        &["--report-out", "report.json", "--platform-routing"],
    );
    ready(&p);
    assert_eq!(p["selected_profile"], "public_docs_profile");
    assert_eq!(lanes(&p), BTreeSet::from(["public_docs"]));
    let surface = &p["behavior_surfaces"][0];
    assert_eq!(surface["id"], "public_source_regression_public_docs");
    assert_eq!(surface["owner"], "adl");
    assert_eq!(surface["proof_role"], "public_source_regression");
    assert_eq!(surface["resource_class"], "normal");
    assert_eq!(p["validation_dag"]["nodes"][0]["status"], "runnable");
    assert_eq!(
        p["validation_dag"]["nodes"][0]["proof_role"],
        surface["proof_role"]
    );
    assert_eq!(p["estimated_cost"]["runtime_class"], "tiny");
    assert_eq!(
        p["validation_split"]["schema_version"],
        "adl.validation_split.v1"
    );
    assert_eq!(
        p["validation_split"]["fast_lane"]["selected_lanes"],
        json!(["public_docs"])
    );
    assert_eq!(p["validation_split"]["fast_lane"]["runnable"], true);
    assert_eq!(
        p["validation_split"]["fast_lane"]["pr_publication_sufficient"],
        true
    );
    assert_eq!(
        p["validation_split"]["fanout_policy"]["missing_or_unmapped_proof"],
        "fail_closed"
    );
    assert!(p["validation_dag"]["compression_note"]
        .as_str()
        .unwrap()
        .starts_with("profile validates behavior surfaces"));
    assert_eq!(
        p,
        serde_json::from_slice::<Value>(&fs::read(tmp.path().join("report.json")).unwrap())
            .unwrap()
    );
    let routing = &p["platform_routing"];
    assert_eq!(
        routing["schema_version"],
        "adl.validation_platform_routing.v1"
    );
    assert_eq!(routing["requested_platform"], "auto");
    assert_eq!(routing["decision"], "selected");
    assert_eq!(routing["selected_platform"], "local");
    assert_eq!(routing["no_launch"], true);
    let candidates = routing["candidates"].as_array().unwrap();
    let local = candidates
        .iter()
        .find(|v| v["platform"] == "local")
        .unwrap();
    assert_eq!(local["decision"], "eligible");
    assert_eq!(local["cache_posture"], "local_target_or_repo_configured");
    let codebuild = candidates
        .iter()
        .find(|v| v["platform"] == "codebuild")
        .unwrap();
    assert_eq!(codebuild["decision"], "rejected");
    assert_eq!(codebuild["launch_posture"], "retired_in_adl");
    assert!(codebuild.get("command").is_none());
    assert!(codebuild.get("wrapper").is_none());
}

#[test]
fn podcast_route_is_migration_preservation_and_private_sources_still_escalate() {
    let tmp = tempfile::tempdir().unwrap();
    let paths = [
        "demos/_preview/podcast/index.html",
        "demos/podcast/index.html",
        "tools/podcast_migration/packet.json",
        "tools/test_podcast_migration.mjs",
    ];
    let p = profile(&paths, tmp.path(), &[]);
    ready(&p);
    assert_eq!(lanes(&p), BTreeSet::from(["podcast_migration_contract"]));
    assert_eq!(p["run"][0]["matched_paths"], json!(paths));
    assert_eq!(
        p["behavior_surfaces"][0]["proof_role"],
        "migration_preservation_not_media_qualification"
    );
    assert_eq!(
        p["behavior_surfaces"][0]["requirement_ids"],
        json!(["podcast_migration_preservation"])
    );
    // No historical private planner, family or owner execution is reinstated.
    for paths in [
        vec![
            "infra/aws/modules/csm-runtime-alb/main.tf",
            "infra/aws/runtime/alb-origin/main.tf",
            "infra/aws/runtime/private-node/variables.tf",
            "docs/operations/cloud/aws/runtime-platform/README.md",
        ],
        vec![
            "adl/src/scheduler.rs",
            "adl/tests/fixtures/scheduler/cheapest_validated_outcome_inputs_v1.json",
        ],
        vec![
            "csdlc-v2/src/github.rs",
            "csdlc-v2/tests/gate_github_actions.rs",
        ],
        vec![
            "adl/src/runtime_v2/tests.rs",
            "adl/tools/test_slow_proof_lane_contract.sh",
            "docs/milestones/v0.91.4/features/PVF_INITIAL_LANE_INVENTORY_v0.91.4.md",
        ],
        vec![
            "adl/src/provider/profiles.rs",
            "adl/src/scheduler.rs",
            "docs/milestones/v0.91.7/review/provider/CHEAPEST_VALIDATED_OUTCOME_POLICY_4674.md",
        ],
    ] {
        let p = profile(&paths, tmp.path(), &[]);
        assert_eq!(p["status"], "escalation_required", "{paths:?}");
        assert_eq!(p["pr_publication_sufficient"], false);
        assert_eq!(p["validation_split"]["fast_lane"]["runnable"], false);
        assert_eq!(p["validation_split"]["fail_closed"]["required"], true);
        assert_eq!(p["slow_proof_families"], json!([]));
        assert!(p["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "unmapped_review_requires_escalation"));
        assert!(!lanes(&p).contains("rust_pr_fast"));
    }
}

#[test]
fn unmapped_and_release_inputs_keep_detailed_reasons_and_refuse_before_logs() {
    let tmp = tempfile::tempdir().unwrap();
    for paths in [
        vec!["totally/unmapped/path.txt"],
        vec!["docs/README.md", "totally/unmapped/path.txt"],
        vec![".github/workflows/ci.yaml"],
    ] {
        let p = profile(&paths, tmp.path(), &[]);
        assert_eq!(p["status"], "escalation_required");
        assert_eq!(p["pr_publication_sufficient"], false);
        assert_eq!(p["validation_split"]["fast_lane"]["runnable"], false);
        assert_eq!(p["validation_split"]["fail_closed"]["required"], true);
        let release = paths[0].starts_with(".github/");
        let id = if release {
            "release_gate_review"
        } else {
            "unmapped_review"
        };
        let reason = p["escalation"]["reasons"]
            .as_array()
            .unwrap()
            .iter()
            .find(|v| v["lane_id"] == id)
            .unwrap();
        let matched = if release {
            ".github/workflows/ci.yaml"
        } else {
            "totally/unmapped/path.txt"
        };
        assert_eq!(reason["matched_paths"], json!([matched]));
        assert_eq!(reason["triggering_surface"], matched);
        assert_eq!(
            reason["status"],
            if release {
                "release_gate_required"
            } else {
                "escalated"
            }
        );
        assert_eq!(reason["manifest_rule"], format!("special_surfaces.{id}"));
        assert!(!reason["remediation_hint"].as_str().unwrap().is_empty());
        assert!(p["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v["code"] == format!("{id}_requires_escalation")
                && v["matched_paths"] == json!([matched])));
        if paths.contains(&"docs/README.md") {
            assert_eq!(lanes(&p), BTreeSet::from(["public_docs"]));
        }
        let logs = tmp.path().join("must-not-exist");
        let output = Command::new(env!("CARGO_BIN_EXE_adl-public-contracts"))
            .current_dir(tmp.path())
            .args([
                "validation-manager",
                "--changed-files",
                "changed.txt",
                "--run",
                "--build-action-log-dir",
            ])
            .arg(&logs)
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(String::from_utf8_lossy(&output.stderr)
            .contains("refusing --run for non-runnable profile"));
        assert!(!logs.exists());
    }
}

#[test]
fn malformed_guardrail_cli_reports_exact_field_without_running_any_lane() {
    let tmp = tempfile::tempdir().unwrap();
    let mut manifest: Value = serde_json::from_slice(
        &fs::read(
            adl_public_contracts::root().join("adl/config/validation_lane_selector.public.v1.json"),
        )
        .unwrap(),
    )
    .unwrap();
    manifest["manager_guardrails"]["pr_fast"]["max_filter_token_count"] = json!("oops");
    fs::write(
        tmp.path().join("manifest.json"),
        serde_json::to_vec(&manifest).unwrap(),
    )
    .unwrap();
    fs::write(tmp.path().join("changed.txt"), "M\tdocs/README.md\n").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_adl-public-contracts"))
        .current_dir(tmp.path())
        .args([
            "validation-manager",
            "--manifest",
            "manifest.json",
            "--changed-files",
            "changed.txt",
            "--run",
            "--build-action-log-dir",
            "must-not-exist",
        ])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr)
        .contains("manager guardrail pr_fast.max_filter_token_count must be an integer"));
    assert!(output.stdout.is_empty());
    assert!(!tmp.path().join("must-not-exist").exists());
}

#[test]
fn tiny_docs_remote_request_is_rejected_before_execution_or_logs() {
    let tmp = tempfile::tempdir().unwrap();
    let extra = [
        "--remote-runner",
        "nessus",
        "--remote-command",
        "printf must-not-run",
    ];
    let p = profile(&["docs/README.md"], tmp.path(), &extra);
    let remote = &p["remote_runner"];
    assert_eq!(remote["decision"], "rejected");
    assert_eq!(
        remote["reason"],
        "runtime_class tiny is not eligible for Nessus remote execution"
    );
    let output = Command::new(env!("CARGO_BIN_EXE_adl-public-contracts"))
        .current_dir(tmp.path())
        .args([
            "validation-manager",
            "--changed-files",
            "changed.txt",
            "--run",
            "--build-action-log-dir",
            "must-not-exist",
        ])
        .args(extra)
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("requested remote runner is not eligible")
    );
    assert!(!tmp.path().join("must-not-exist").exists());
    assert!(!String::from_utf8_lossy(&output.stdout).contains("must-not-run"));
}

#[test]
fn exact_retained_private_and_fanout_vectors_cannot_reactivate_retired_planners() {
    let fixture: Value = serde_json::from_str(include_str!(
        "fixtures/validation_manager/public_refusals.json"
    ))
    .unwrap();
    assert_eq!(
        fixture["schema"],
        "adl.validation_manager.public_correspondence.v1"
    );
    let cases = fixture["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 12);
    let tmp = tempfile::tempdir().unwrap();
    for case in cases {
        let paths: Vec<_> = case["paths"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap())
            .collect();
        assert_eq!(
            case["current_contract"],
            "escalation_required_without_private_planner"
        );
        let p = profile(&paths, tmp.path(), &[]);
        assert_eq!(p["status"], "escalation_required", "{}", case["name"]);
        assert_eq!(p["pr_publication_sufficient"], false);
        assert_eq!(p["validation_split"]["fast_lane"]["runnable"], false);
        assert_eq!(p["validation_split"]["fail_closed"]["required"], true);
        assert_eq!(p["slow_proof_families"], json!([]));
        assert!(p["diagnostics"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["code"] == "unmapped_review_requires_escalation"
                || d["code"] == "release_gate_review_requires_escalation"));
        assert!(!lanes(&p).contains("rust_pr_fast"));
        assert!(!lanes(&p).contains("csdlc_v2_standalone"));
        assert!(!lanes(&p).contains("ci_path_policy_contracts"));
        assert!(p["validation_dag"]["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .all(|n| n["status"] != "disposition_recorded"));
    }
}
