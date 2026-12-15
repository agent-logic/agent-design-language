//! PVF: retained static review packet, claim/source integrity and create-only output.
use adl_public_contracts::arxiv_workflow::{audit, generate};
use serde_json::{json, Value};
use std::{fs, path::Path, process::Command};
fn load(out: &Path, path: &str) -> Value {
    serde_json::from_slice(&fs::read(out.join(path)).unwrap()).unwrap()
}
#[test]
fn original_packet_claims_roles_three_papers_and_public_sources_hold() {
    let tmp = tempfile::tempdir().unwrap();
    let out = tmp.path().join("packet");
    generate(&out).unwrap();
    audit(&adl_public_contracts::root(), &out).unwrap();
    let manifest = load(&out, "demo_manifest.json");
    let writer = load(&out, "writer_skill_packet/writer_skill_status.json");
    let sources = load(&out, "source_packets/source_packet_manifest.json");
    let status = load(&out, "manuscript_status/three_paper_status.json");
    let gates = load(&out, "review/review_gates.json");
    assert_eq!(
        manifest["schema_version"],
        "adl.v0891.arxiv_manuscript_workflow_demo.v1"
    );
    assert_eq!(manifest["demo_id"], "D9");
    assert_eq!(manifest["disposition"], "proving_packet_only");
    assert_eq!(
        manifest["dependency_truth"]["writer_skill_status"],
        "wp08_contract_defined_packet_only"
    );
    assert_eq!(manifest["security_privacy"]["submits_to_arxiv"], false);
    assert_eq!(writer["skill_status"], "wp08_contract_defined_packet_only");
    assert_eq!(writer["runnable_in_this_demo"], false);
    assert_eq!(
        writer["role_order"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["order"].clone())
            .collect::<Vec<_>>(),
        vec![json!(1), json!(2), json!(3), json!(4), json!(5)]
    );
    assert_eq!(sources["packet_count"], 3);
    assert_eq!(status["papers"].as_array().unwrap().len(), 3);
    let titles = status["papers"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| p["title"].as_str().unwrap())
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(
        titles,
        [
            "What Is ADL?",
            "Gödel Agents and ADL",
            "Cognitive Spacetime Manifold"
        ]
        .into_iter()
        .collect()
    );
    for id in ["wp08_writer_contract_defined", "wp13_manuscript_packet"] {
        assert!(gates["gates"]
            .as_array()
            .unwrap()
            .iter()
            .any(|g| g["gate_id"] == id && g["status"] == "pass"))
    }
    assert!(fs::read_to_string(out.join("review/reviewer_brief.md"))
        .unwrap()
        .contains("Review this packet in the following order"));
    assert!(fs::read_to_string(out.join("review/claim_boundaries.md"))
        .unwrap()
        .contains("Review-ready manuscript packets are not final arXiv submissions"));
}
#[test]
fn existing_output_and_dangling_aliases_are_preserved() {
    let tmp = tempfile::tempdir().unwrap();
    let out = tmp.path().join("packet");
    generate(&out).unwrap();
    fs::write(out.join("sentinel"), "preserve me").unwrap();
    assert!(generate(&out).is_err());
    assert_eq!(
        fs::read_to_string(out.join("sentinel")).unwrap(),
        "preserve me"
    );
    let file = tmp.path().join("file");
    fs::write(&file, "preserve file").unwrap();
    assert!(generate(&file).is_err());
    assert_eq!(fs::read_to_string(file).unwrap(), "preserve file");
    #[cfg(unix)]
    {
        let dangling = tmp.path().join("dangling");
        let target = tmp.path().join("missing");
        std::os::unix::fs::symlink(&target, &dangling).unwrap();
        assert!(generate(&dangling).is_err());
        assert!(fs::symlink_metadata(dangling)
            .unwrap()
            .file_type()
            .is_symlink());
        assert!(!target.exists());
    }
}
#[test]
fn tamper_missing_sources_and_external_aliases_refuse() {
    let tmp = tempfile::tempdir().unwrap();
    let out = tmp.path().join("packet");
    generate(&out).unwrap();
    let root = tmp.path().join("root");
    fs::create_dir(&root).unwrap();
    assert!(audit(&root, &out)
        .unwrap_err()
        .to_string()
        .contains("missing retained source"));
    let sources = load(&out, "source_packets/source_packet_manifest.json");
    for packet in sources["packets"].as_array().unwrap() {
        for source in packet["source_refs"].as_array().unwrap() {
            let path = root.join(source.as_str().unwrap());
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "synthetic source-presence fixture only").unwrap();
        }
    }
    audit(&root, &out).unwrap();
    #[cfg(unix)]
    {
        let first = root.join(sources["packets"][0]["source_refs"][0].as_str().unwrap());
        fs::remove_file(&first).unwrap();
        let external = tmp.path().join("external");
        fs::write(&external, "outside").unwrap();
        std::os::unix::fs::symlink(external, &first).unwrap();
        assert!(audit(&root, &out)
            .unwrap_err()
            .to_string()
            .contains("alias escapes"));
        fs::remove_file(&first).unwrap();
        fs::write(first, "synthetic source-presence fixture only").unwrap();
    }
    fs::write(out.join("demo_manifest.json"), b"{}").unwrap();
    assert!(audit(&root, &out)
        .unwrap_err()
        .to_string()
        .contains("content changed"));
}
#[test]
fn cli_generates_only_new_output_and_rejects_extra_arguments() {
    let tmp = tempfile::tempdir().unwrap();
    let out = tmp.path().join("packet");
    let binary = env!("CARGO_BIN_EXE_adl-public-contracts");
    let result = Command::new(binary)
        .arg("arxiv-workflow")
        .arg(&out)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    audit(&adl_public_contracts::root(), &out).unwrap();
    let existing_status = Command::new(binary)
        .arg("arxiv-workflow")
        .arg(&out)
        .status()
        .unwrap()
        .success();
    assert!(!existing_status);
    let invalid_status = Command::new(binary)
        .args(["arxiv-workflow", "a", "b"])
        .status()
        .unwrap()
        .success();
    assert!(!invalid_status);
}
