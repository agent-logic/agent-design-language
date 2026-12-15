//! PVF: local legacy-reference fixtures; no command or lifecycle execution.
use adl_public_contracts::command_scan::{
    absence, classify, prohibition, render, rules, scan, self_test,
};
use std::{fs, process::Command};
#[test]
fn command_families_and_clause_local_prohibitions() {
    self_test().unwrap();
    let text = "workflow-conductor and pr.sh are historical v1 routes and must not be used";
    assert!(prohibition(text, 0).unwrap());
    for delimiter in [";", ".", ",", "—"] {
        let temp = tempfile::tempdir().unwrap();
        fs::write(
            temp.path().join("AGENTS.md"),
            format!("Do not use pr.sh{delimiter} invoke workflow-conductor for the next issue.\n"),
        )
        .unwrap();
        assert!(!scan(temp.path(), true).unwrap().rows.is_empty());
    }
    assert!(absence("[[ ! -e \"$ROOT/adl/tools/review_card_surface.sh\" ]]").unwrap());
}
#[test]
fn historical_and_unknown_references_remain_visible_and_unique() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    fs::create_dir_all(root.join("docs/milestones/v0.91.5")).unwrap();
    fs::create_dir_all(root.join(".adl/cards")).unwrap();
    fs::write(
        root.join("AGENTS.md"),
        "The workflow-conductor route is retired and must not be used.\n",
    )
    .unwrap();
    fs::write(
        root.join("docs/milestones/v0.91.5/history.md"),
        "workflow-conductor workflow-conductor\n",
    )
    .unwrap();
    fs::write(root.join(".adl/cards/old.md"), "workflow-conductor\n").unwrap();
    fs::write(root.join("binary.bin"), [0xff, 0xfe]).unwrap();
    let result = scan(root, true).unwrap();
    assert_eq!(result.rows.len(), 2);
    assert_eq!(result.rows[0].class, "historical");
    assert_eq!(result.rows[1].class, "unknown");
    let report = render(&result).unwrap();
    assert!(report.contains("- `historical`: 1"));
    assert!(report.contains("- `unknown`: 1"));
    let rules = rules().unwrap();
    assert_eq!(
        classify("docs/templates/prompts/1.0.2/card.md", &rules),
        "historical"
    );
    assert_eq!(classify("adl/tools/helper.sh", &rules), "active");
}
#[test]
fn cli_check_never_updates_report_and_unknown_references_block() {
    let temp = tempfile::tempdir().unwrap();
    fs::write(
        temp.path().join("AGENTS.md"),
        "owner_skill: workflow-conductor\n",
    )
    .unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_adl-public-contracts"))
        .args(["command-scan", "--check", "--fixture-root"])
        .arg(temp.path())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("blocking legacy references"));
    fs::write(
        temp.path().join("AGENTS.md"),
        "The workflow-conductor route is retired.\n",
    )
    .unwrap();
    let accepted = Command::new(env!("CARGO_BIN_EXE_adl-public-contracts"))
        .args(["command-scan", "--check", "--fixture-root"])
        .arg(temp.path())
        .output()
        .unwrap()
        .status
        .success();
    assert!(accepted);
}

#[cfg(unix)]
#[test]
fn symlinked_explicit_active_root_refuses_instead_of_skipping() {
    let temp = tempfile::tempdir().unwrap();
    let external = tempfile::tempdir().unwrap();
    fs::write(external.path().join("active.md"), "workflow-conductor\n").unwrap();
    fs::create_dir_all(temp.path().join("docs")).unwrap();
    std::os::unix::fs::symlink(external.path(), temp.path().join("docs/planning")).unwrap();
    assert!(scan(temp.path(), false)
        .err()
        .unwrap()
        .to_string()
        .contains("symlinked scan root"));
}
#[test]
fn unicode_boundaries_and_optional_prefix_retries_keep_python_semantics() {
    let temp = tempfile::tempdir().unwrap();
    fs::write(temp.path().join("AGENTS.md"),"badbash adl/tools/pr.sh create\nDo not use pr.sh, invoke\u{301} workflow-conductor\nworkflow-conductor\u{301}\n\u{1c}workflow-conductor\n").unwrap();
    let result = scan(temp.path(), true).unwrap();
    assert!(result
        .rows
        .iter()
        .any(|r| r.line == 1 && r.label.contains("sunset")));
    for line in [2, 3, 4] {
        assert!(
            result
                .rows
                .iter()
                .any(|r| r.line == line && r.label.contains("workflow-conductor")),
            "line {line}"
        );
    }
}

#[test]
fn long_nonmatching_prefix_keeps_the_retained_helper_finding() {
    let temp = tempfile::tempdir().unwrap();
    let text = "ordinary changed path\n".repeat(80_000) + "closeout_completed_issue_wave.sh\n";
    fs::write(temp.path().join("AGENTS.md"), text).unwrap();
    let result = scan(temp.path(), true).unwrap();
    assert_eq!(result.rows.len(), 1);
    assert_eq!(result.rows[0].line, 80_001);
}
