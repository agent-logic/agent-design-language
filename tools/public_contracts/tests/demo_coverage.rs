//! PVF: synthetic retained-proof metadata; never real acceptance or execution.
use adl_public_contracts::demo_coverage::{
    artifact, audit, predecessors, tables, BASE, COVERAGE, DEMO, INDEX, LEDGER,
};
use serde_json::json;
use std::{fs, path::Path};
fn write(root: &Path, path: &str, text: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}
fn table(header: &[&str], row: &[&str]) -> String {
    format!(
        "| {} |\n| {} |\n| {} |\n",
        header.join(" | "),
        vec!["---"; header.len()].join(" | "),
        row.join(" | ")
    )
}
fn fixture(accepted: bool) -> tempfile::TempDir {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let mut bases = String::new();
    for (issue, fields) in predecessors().unwrap().as_object().unwrap() {
        bases += &format!("issue: {issue}\n");
        for (key, value) in fields.as_object().unwrap() {
            bases += &format!("{key}: {}\n", value.as_str().unwrap());
        }
        bases+="disposition: merged\nterminal_state: closed_by_merged_pr\nreconciled_state: typed_derived_terminal_reconciled\nancestor_of_308_base: true\n\n";
        let terminal = json!({"schema":"csdlc.derived_terminal.v1","issue":issue.trim_start_matches('#').parse::<u64>().unwrap(),"repository":fields["repository"],"canonical_generation":fields["canonical_generation"].as_str().unwrap().parse::<u64>().unwrap(),"canonical_digest":fields["canonical_digest"],"pull_request":fields["pull_request"].as_str().unwrap().parse::<u64>().unwrap(),"disposition":"merged","merge_sha":fields["merge_sha"],"issue_state":"closed_by_merged_pr"});
        write(
            root,
            fields["retained_evidence_ref"].as_str().unwrap(),
            &serde_json::to_string_pretty(&terminal).unwrap(),
        );
    }
    write(root, BASE, &bases);
    let state = if accepted {
        "accepted"
    } else {
        "blocked_with_evidence"
    };
    let revision = "a".repeat(40);
    let revision = if accepted {
        revision.as_str()
    } else {
        "pending-review"
    };
    let positive = ".csdlc/evidence/308/positive.log";
    let negative = ".csdlc/evidence/308/negative.log";
    write(root, positive, "synthetic local fixture\n");
    write(root, negative, "synthetic local fixture\n");
    write(
        root,
        INDEX,
        &("agent-logic/agent-design-language#308\n".to_owned()
            + &table(
                &[
                    "Row",
                    "Owner",
                    "Surface",
                    "Status",
                    "Exact revision",
                    "Positive artifact",
                    "Negative artifact",
                    "Review state",
                    "Command",
                ],
                &[
                    "AEE-018",
                    "WP-20",
                    "Demo",
                    state,
                    revision,
                    positive,
                    negative,
                    if accepted {
                        "reviewed_pass"
                    } else {
                        "pending-review"
                    },
                    "audit-command",
                ],
            )),
    );
    write(
        root,
        COVERAGE,
        &table(
            &[
                "Outcome",
                "Owner",
                "Proof route",
                "Status",
                "Artifact index row",
            ],
            &["fixture", "WP-20", "fixture", state, "AEE-018"],
        ),
    );
    write(
        root,
        DEMO,
        &("agent-logic/agent-design-language#308\n".to_owned()
            + &table(
                &[
                    "Demo ID",
                    "Demo / proof surface",
                    "Milestone claim",
                    "Primary proof surface",
                    "Owner",
                    "Status",
                    "Exact revision",
                    "Command",
                    "Artifact index row",
                ],
                &[
                    "D1",
                    "Demo",
                    "fixture",
                    "fixture",
                    "WP-20",
                    state,
                    revision,
                    "audit-command",
                    "AEE-018",
                ],
            )),
    );
    write(
        root,
        LEDGER,
        &table(
            &[
                "Artifact index row",
                "Owner",
                "Status",
                "Exact revision",
                "Command",
            ],
            &["AEE-018", "WP-20", state, revision, "audit-command"],
        ),
    );
    tmp
}
#[test]
fn blocked_and_accepted_reference_fixtures_preserve_boundaries() {
    for accepted in [false, true] {
        let tmp = fixture(accepted);
        audit(tmp.path()).unwrap();
    }
}
#[test]
fn predecessor_claim_revision_review_and_reference_mutations_refuse() {
    for (path, from, to) in [
        (
            BASE,
            "terminal_state: closed_by_merged_pr",
            "terminal_state: open",
        ),
        (INDEX, "reviewed_pass", "pre-pr-review-required"),
        (
            INDEX,
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "current-issue-head",
        ),
        (COVERAGE, "WP-20", "WP-99"),
        (LEDGER, "WP-20", "WP-99"),
        (DEMO, "audit-command", "different-command"),
        (
            INDEX,
            ".csdlc/evidence/308/negative.log",
            ".csdlc/evidence/308/missing.log",
        ),
    ] {
        let tmp = fixture(true);
        let text = fs::read_to_string(tmp.path().join(path)).unwrap();
        assert!(text.contains(from));
        write(tmp.path(), path, &text.replacen(from, to, 1));
        assert!(audit(tmp.path()).is_err(), "{path} {from}");
    }
    for phrase in [
        "Synthetic proof accepted",
        "Unsupported platform claims accepted",
        "Provider substitution accepted",
    ] {
        let tmp = fixture(false);
        let text = fs::read_to_string(tmp.path().join(INDEX)).unwrap();
        write(tmp.path(), INDEX, &(phrase.to_owned() + "\n" + &text));
        assert!(audit(tmp.path()).is_err());
    }
    let tmp = fixture(false);
    fs::remove_file(tmp.path().join(COVERAGE)).unwrap();
    assert!(audit(tmp.path()).is_err());
}
#[test]
fn malformed_tables_and_artifact_escape_refuse() {
    assert!(tables("| A | B |\n| --- | --- |\n| short |\n").is_err());
    let tmp = tempfile::tempdir().unwrap();
    for path in [
        "pending-proof",
        "docs/source.md",
        ".csdlc/evidence/../../../outside",
    ] {
        assert!(artifact(tmp.path(), path).is_err());
    }
}

#[test]
fn crlf_sections_cannot_borrow_another_predecessors_state() {
    let tmp = fixture(false);
    let text = fs::read_to_string(tmp.path().join(BASE)).unwrap();
    write(tmp.path(), BASE, &text.replace('\n', "\r\n"));
    audit(tmp.path()).unwrap();
    write(
        tmp.path(),
        BASE,
        &text
            .replacen("terminal_state: closed_by_merged_pr\n", "", 1)
            .replace('\n', "\r\n"),
    );
    assert!(audit(tmp.path()).is_err());
}
#[test]
fn duplicate_acceptance_planned_as_passed_and_d9_exception() {
    for (path, from, to) in [
        (DEMO, "blocked_with_evidence", "accepted"),
        (INDEX, "AEE-018", "missing-row"),
        (COVERAGE, "blocked_with_evidence", "unknown"),
    ] {
        let tmp = fixture(false);
        let text = fs::read_to_string(tmp.path().join(path)).unwrap();
        write(tmp.path(), path, &text.replacen(from, to, 1));
        assert!(audit(tmp.path()).is_err());
    }
    for path in [INDEX, DEMO, LEDGER] {
        let tmp = fixture(true);
        let text = fs::read_to_string(tmp.path().join(path)).unwrap();
        let row = text.lines().last().unwrap();
        write(tmp.path(), path, &(text.clone() + row + "\n"));
        assert!(audit(tmp.path()).is_err());
    }
    let tmp = fixture(true);
    let text = fs::read_to_string(tmp.path().join(INDEX)).unwrap();
    let extra = text.lines().last().unwrap().replace("AEE-018", "AEE-019");
    write(tmp.path(), INDEX, &(text + &extra + "\n"));
    assert!(audit(tmp.path()).is_err());
    let tmp = fixture(true);
    let text = fs::read_to_string(tmp.path().join(DEMO)).unwrap();
    write(
        tmp.path(),
        DEMO,
        &text
            .replace("D1", "D9")
            .replace("accepted", "blocked_with_evidence"),
    );
    audit(tmp.path()).unwrap();
    fs::remove_file(
        tmp.path()
            .join(".csdlc/evidence/308/predecessors/340-derived-terminal.json"),
    )
    .unwrap();
    assert!(audit(tmp.path()).is_err());
}
