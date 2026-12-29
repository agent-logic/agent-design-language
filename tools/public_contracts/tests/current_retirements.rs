//! PVF local_contract: exact historical Git custody for current source retirement;
//! deterministic bounded local Git/files, no interpreter or old gate execution.
use adl_public_contracts::root;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, fs, process::Command};

#[test]
fn retired_one_time_gates_and_orphan_adapter_keep_exact_original_git_custody() {
    let root = root();
    let manifest: Value = serde_json::from_slice(
        &fs::read(root.join("docs/language-cleanup/current-retirements.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(
        manifest["schema"],
        "adl.language_cleanup.current_retirements.v1"
    );
    assert_eq!(manifest["issue"], 1352);
    assert_eq!(manifest["qualification_or_launch_claimed"], false);
    let expected: BTreeSet<_> = [
        "closeout",
        "external_deferral",
        "findings",
        "handoff",
        "internal_review",
        "planning_proposal",
        "planning_review",
        "publication",
        "release_record",
    ]
    .map(|name| format!("tools/check_v0932_{name}.py"))
    .into_iter()
    .chain([
        "tools/csm_contracts/validate_visibility.py".into(),
        "adl/tools/run_v0914_multi_agent_workcell_proof.sh".into(),
        "tools/sprint_contracts/run_owner_correspondence.py".into(),
        "adl/tools/install_adl_operational_skills.sh".into(),
        "adl/tools/test_install_adl_operational_skills.sh".into(),
        "adl/tools/demo_v087_operational_skills.sh".into(),
        "adl/tools/test_multi_agent_repo_review_skill_suite_contracts.sh".into(),
        "adl/tools/test_documentation_specialist_skill_contracts.sh".into(),
        "adl/tools/test_records_hygiene_skill_contracts.sh".into(),
        "adl/tools/test_use_case_writer_skill_contracts.sh".into(),
    ])
    .collect();
    let rows = manifest["retired_sources"].as_array().unwrap();
    let actual: BTreeSet<_> = rows
        .iter()
        .map(|r| r["path"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(rows.len(), expected.len());
    assert_eq!(actual, expected);
    for row in rows {
        let path = row["path"].as_str().unwrap();
        assert!(!root.join(path).exists());
        let revision = row["preservation"]["revision"].as_str().unwrap();
        assert_eq!(row["preservation"]["path"], path);
        let output = Command::new("git")
            .args(["show", &format!("{revision}:{path}")])
            .current_dir(&root)
            .output()
            .unwrap();
        assert!(output.status.success());
        assert_eq!(output.stdout.len() as u64, row["bytes"].as_u64().unwrap());
        assert_eq!(
            format!("{:x}", Sha256::digest(&output.stdout)),
            row["sha256"].as_str().unwrap()
        );
        let tree = Command::new("git")
            .args(["ls-tree", revision, "--", path])
            .current_dir(&root)
            .output()
            .unwrap();
        assert!(tree.status.success());
        let expected = format!(
            "{} blob {}\t{}\n",
            row["mode"].as_str().unwrap(),
            row["blob"].as_str().unwrap(),
            path
        );
        assert_eq!(tree.stdout, expected.as_bytes());
    }
    // Historical owner-resource correspondence remains evidence, not an executable adapter.
    assert!(root
        .join("tools/sprint_contracts/owner_inputs.json")
        .is_file());
}
