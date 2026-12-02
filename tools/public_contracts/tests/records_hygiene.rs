//! PVF local_contract: deterministic bounded record fixtures, tiny CPU/disk;
//! no lifecycle writes, providers, private owner sources, or execution authority.
use adl_public_contracts::records_hygiene::analyze;
use std::fs;
#[test]
fn blocking_truth_drift_and_placeholder_findings() {
    let temp = tempfile::tempdir().unwrap();
    let file = temp.path().join("record.md");
    fs::write(
        &file,
        "Status: IN_PROGRESS\n- Integration state: merged\nTODO: finish <packet>\n",
    )
    .unwrap();
    let report = analyze(&[temp.path().to_owned(), file.clone()], Some(temp.path())).unwrap();
    assert_eq!(report["counts"]["files"], 1);
    assert_eq!(report["counts"]["warning"], 2);
    assert_eq!(report["status"], "findings");
    assert_eq!(report["scanned_files"][0], "record.md");
    assert_eq!(report["handoff_state"]["ready_for_execution"], true);
    fs::write(&file, "- Integration state: invented\n").unwrap();
    let report = analyze(&[file], Some(temp.path())).unwrap();
    assert_eq!(report["status"], "blocked");
    assert_eq!(report["counts"]["blocking"], 1);
    assert_eq!(report["handoff_state"]["ready_for_execution"], false);
    assert_eq!(report["safe_repairs_applied"], serde_json::json!([]));
}
#[test]
fn deterministic_selection_and_clean_records() {
    let temp = tempfile::tempdir().unwrap();
    fs::write(
        temp.path().join("b.md"),
        "Status: COMPLETED\n- Integration state: merged\n",
    )
    .unwrap();
    fs::write(
        temp.path().join("a.md"),
        "Status: NOT_STARTED\n- Integration state: worktree_only\n",
    )
    .unwrap();
    fs::write(temp.path().join("ignore.txt"), "TODO").unwrap();
    let report = analyze(&[temp.path().to_owned()], Some(temp.path())).unwrap();
    assert_eq!(report["status"], "clean");
    assert_eq!(report["scanned_files"], serde_json::json!(["a.md", "b.md"]));
    assert_eq!(report["counts"]["findings"], 0);
}

#[test]
fn cli_diagnostic_classes_and_output_file() {
    use std::process::Command;
    let binary = env!("CARGO_BIN_EXE_adl-public-contracts");
    let run = |args: &[&str]| {
        Command::new(binary)
            .arg("records-hygiene")
            .args(args)
            .output()
            .unwrap()
    };
    for help in ["--help", "-h"] {
        assert!(run(&[help]).status.success());
    }
    for args in [vec![], vec!["--out"], vec!["--unknown"]] {
        assert_eq!(run(&args).status.code(), Some(2));
    }
    let temp = tempfile::tempdir().unwrap();
    let input = temp.path().join("record.md");
    let output = temp.path().join("reports/record.json");
    fs::write(&input, "- Integration state: unknown\n").unwrap();
    let out = run(&[
        input.to_str().unwrap(),
        &format!("--out={}", output.display()),
    ]);
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    let report: serde_json::Value = serde_json::from_slice(&fs::read(output).unwrap()).unwrap();
    assert_eq!(report["status"], "blocked");
}
