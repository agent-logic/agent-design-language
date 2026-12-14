//! Retained v0.92 WP-20 coverage audit, never current execution qualification.
use anyhow::{bail, ensure, Context, Result};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Component, Path},
};
pub const DEMO: &str = "docs/milestones/v0.92/DEMO_MATRIX_v0.92.md";
pub const COVERAGE: &str = "docs/milestones/v0.92/FEATURE_PROOF_COVERAGE_v0.92.md";
pub const LEDGER: &str = "docs/milestones/v0.92/V092_ACTIVATION_BRIDGE_LEDGER_v0.92.md";
pub const INDEX: &str = "docs/milestones/v0.92/review/V092_DEMO_AEE_ARTIFACT_INDEX.md";
pub const BASE: &str = ".csdlc/evidence/308/exact-base-revisions.txt";
pub fn predecessors() -> Result<Value> {
    Ok(serde_json::from_str(include_str!(
        "demo_coverage_predecessors.json"
    ))?)
}
type Row = BTreeMap<String, String>;
fn read(root: &Path, path: &str) -> Result<String> {
    Ok(fs::read_to_string(root.join(path))
        .with_context(|| format!("missing required file: {path}"))?
        .replace("\r\n", "\n")
        .replace('\r', "\n"))
}
fn cells(line: &str) -> Vec<String> {
    line.trim()
        .trim_matches('|')
        .split('|')
        .map(|s| s.trim().into())
        .collect()
}
pub fn tables(text: &str) -> Result<Vec<Vec<Row>>> {
    let lines: Vec<_> = text.lines().collect();
    let mut tables = Vec::new();
    let mut i = 0;
    let separator = regex::Regex::new(r"^:?-{3,}:?$")?;
    while i + 1 < lines.len() {
        if !lines[i].trim_start().starts_with('|') {
            i += 1;
            continue;
        }
        let header = cells(lines[i]);
        if !cells(lines[i + 1]).iter().all(|c| separator.is_match(c)) {
            i += 1;
            continue;
        }
        i += 2;
        let mut rows = Vec::new();
        while i < lines.len() && lines[i].trim_start().starts_with('|') {
            let values = cells(lines[i]);
            ensure!(
                values.len() == header.len(),
                "table row width differs from header"
            );
            rows.push(header.iter().cloned().zip(values).collect());
            i += 1;
        }
        tables.push(rows);
    }
    Ok(tables)
}
fn table(root: &Path, path: &str, required: &[&str]) -> Result<Vec<Row>> {
    tables(&read(root, path)?)?
        .into_iter()
        .find(|table| {
            table
                .first()
                .is_some_and(|row| required.iter().all(|key| row.contains_key(*key)))
        })
        .context(format!("missing required table: {path}"))
}
fn status(value: &str) -> Result<String> {
    let status = value.trim_matches(['`', ' ']).to_lowercase();
    ensure!(
        [
            "accepted",
            "blocked_with_evidence",
            "deferred_non_claim",
            "planned"
        ]
        .contains(&status.as_str()),
        "unsupported status"
    );
    Ok(status)
}
fn claims(text: &str) -> Result<()> {
    let text = text.to_lowercase();
    for phrase in [
        "synthetic proof",
        "synthetic success",
        "provider substitution",
        "unsupported platform claim",
        "unsupported platform claims",
        "planned as passed",
    ] {
        if let Some(index) = text.find(phrase) {
            let start = text[..index]
                .char_indices()
                .rev()
                .nth(159)
                .map(|(i, _)| i)
                .unwrap_or(0);
            let context = &text[start..index];
            ensure!(
                [
                    "reject",
                    "fail",
                    "must not",
                    "non-claim",
                    "non-accepted",
                    "without",
                    "lacks",
                    "relies on"
                ]
                .iter()
                .any(|s| context.contains(s)),
                "unguarded forbidden claim: {phrase}"
            );
        }
    }
    Ok(())
}
pub fn artifact(root: &Path, cell: &str) -> Result<()> {
    for raw in cell.split(';') {
        let value = raw.trim().trim_matches('`');
        ensure!(
            !value.is_empty() && !value.starts_with("pending-"),
            "non-concrete artifact"
        );
        if value.starts_with("https://") || value.starts_with("http://") {
            continue;
        }
        ensure!(
            value.starts_with(".csdlc/evidence/")
                && !Path::new(value).components().any(|c| matches!(
                    c,
                    Component::ParentDir | Component::RootDir | Component::Prefix(_)
                )),
            "artifact must cite retained evidence"
        );
        ensure!(
            root.join(value).exists(),
            "missing retained artifact: {value}"
        );
    }
    Ok(())
}
pub fn predecessor_gate(root: &Path) -> Result<()> {
    let evidence = read(root, BASE)?;
    let pins = predecessors()?;
    for (issue, fields) in pins.as_object().unwrap() {
        let header = format!("issue: {issue}");
        let section = evidence
            .split_once(&header)
            .context("missing predecessor label")?
            .1
            .split("\n\n")
            .next()
            .unwrap();
        for (field, expected) in fields.as_object().unwrap() {
            let expected = expected.as_str().unwrap();
            ensure!(
                section.contains(&format!("{field}: {expected}")),
                "predecessor field mismatch: {issue} {field}"
            );
        }
        for marker in [
            "disposition: merged",
            "terminal_state: closed_by_merged_pr",
            "reconciled_state: typed_derived_terminal_reconciled",
            "ancestor_of_308_base: true",
        ] {
            ensure!(section.contains(marker), "predecessor state mismatch");
        }
        let retained = read(root, fields["retained_evidence_ref"].as_str().unwrap())?;
        let mut markers = vec![
            "\"schema\": \"csdlc.derived_terminal.v1\"".to_owned(),
            format!("\"issue\": {}", issue.trim_start_matches('#')),
            "\"disposition\": \"merged\"".into(),
            "\"issue_state\": \"closed_by_merged_pr\"".into(),
        ];
        for key in ["repository", "canonical_digest", "merge_sha"] {
            markers.push(format!("\"{key}\": \"{}\"", fields[key].as_str().unwrap()));
        }
        for key in ["canonical_generation", "pull_request"] {
            markers.push(format!("\"{key}\": {}", fields[key].as_str().unwrap()));
        }
        for marker in markers {
            ensure!(
                retained.contains(&marker),
                "retained predecessor field mismatch: {issue}"
            );
        }
    }
    Ok(())
}
fn command(value: &str) -> String {
    value
        .trim_matches(['`', ' '])
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
pub fn audit(root: &Path) -> Result<()> {
    for path in [DEMO, COVERAGE, LEDGER, INDEX] {
        claims(&read(root, path)?)?;
    }
    predecessor_gate(root)?;
    let index = table(
        root,
        INDEX,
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
    )?;
    let mut by_row = BTreeMap::new();
    let mut accepted = BTreeSet::new();
    for row in &index {
        let id = &row["Row"];
        ensure!(
            by_row.insert(id, row).is_none(),
            "duplicate artifact index row"
        );
        let state = status(&row["Status"])?;
        if state == "accepted" {
            ensure!(
                accepted.insert((&row["Owner"], &row["Surface"])),
                "duplicate accepted owner/surface"
            );
            for column in [
                "Exact revision",
                "Positive artifact",
                "Negative artifact",
                "Review state",
                "Command",
            ] {
                let value = row[column].trim();
                ensure!(
                    !value.is_empty() && !value.starts_with("pending-"),
                    "accepted row lacks concrete {column}"
                );
            }
            let revision = row["Exact revision"].trim().trim_matches('`');
            ensure!(
                revision.len() == 40
                    && revision
                        .bytes()
                        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)),
                "accepted revision must be immutable40hex"
            );
            ensure!(
                row["Review state"].trim_matches(['`', ' ']).to_lowercase() == "reviewed_pass",
                "accepted row lacks review"
            );
            artifact(root, &row["Positive artifact"])?;
            artifact(root, &row["Negative artifact"])?;
        }
    }
    for row in table(
        root,
        COVERAGE,
        &[
            "Outcome",
            "Owner",
            "Proof route",
            "Status",
            "Artifact index row",
        ],
    )? {
        let reference = by_row
            .get(&row["Artifact index row"])
            .context("coverage references missing artifact row")?;
        ensure!(
            status(&row["Status"])? == status(&reference["Status"])?
                && row["Owner"] == reference["Owner"],
            "coverage owner/status mismatch"
        );
    }
    let mut demo_ids = BTreeSet::new();
    for row in table(
        root,
        DEMO,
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
    )? {
        ensure!(demo_ids.insert(row["Demo ID"].clone()), "duplicate demo ID");
        let reference = by_row
            .get(&row["Artifact index row"])
            .context("demo references missing artifact row")?;
        let state = status(&row["Status"])?;
        let indexed = status(&reference["Status"])?;
        ensure!(
            !(state == "accepted" && indexed != "accepted")
                && !(state != "accepted" && indexed == "accepted" && row["Demo ID"] != "D9"),
            "demo/index acceptance mismatch"
        );
        ensure!(
            row["Owner"] == reference["Owner"]
                && row["Exact revision"] == reference["Exact revision"]
                && command(&row["Command"]) == command(&reference["Command"]),
            "demo owner/revision/command mismatch"
        );
    }
    let mut ledger_ids = BTreeSet::new();
    for row in table(
        root,
        LEDGER,
        &[
            "Artifact index row",
            "Owner",
            "Status",
            "Exact revision",
            "Command",
        ],
    )? {
        let id = &row["Artifact index row"];
        ensure!(ledger_ids.insert(id.clone()), "duplicate ledger row");
        let reference = by_row
            .get(id)
            .context("ledger references missing artifact row")?;
        ensure!(
            status(&row["Status"])? == status(&reference["Status"])?
                && row["Owner"] == reference["Owner"]
                && row["Exact revision"] == reference["Exact revision"]
                && command(&row["Command"]) == command(&reference["Command"]),
            "ledger owner/status/revision/command mismatch"
        );
    }
    for path in [DEMO, INDEX] {
        ensure!(
            read(root, path)?.contains("agent-logic/agent-design-language#308"),
            "missing historical issue binding"
        );
    }
    ensure!(
        ledger_ids.contains("AEE-018"),
        "missing WP20 artifact binding"
    );
    Ok(())
}
pub fn cli(args: &[String]) -> Result<()> {
    let args: Vec<String> = args
        .iter()
        .flat_map(|arg| match arg.split_once('=') {
            Some((key, value)) if key.starts_with("--") => vec![key.into(), value.into()],
            _ => vec![arg.clone()],
        })
        .collect();
    let root = match args.as_slice() {
        [] => std::path::PathBuf::from("."),
        [flag, root] if flag == "--root" => root.into(),
        [flag] if flag == "--help" || flag == "-h" => {
            println!("usage: demo-proof-coverage [--root REPOSITORY]");
            return Ok(());
        }
        _ => bail!(crate::pr_stack::Usage(
            "usage: demo-proof-coverage [--root REPOSITORY]".into()
        )),
    };
    audit(&root)?;
    println!("v0.92 demo proof coverage validation: PASS");
    Ok(())
}
