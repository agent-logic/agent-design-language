//! Retained history audit only; never current Runtime or lifecycle acceptance.
use anyhow::{bail, Context, Result};
use serde_json::{json, Value};
use std::{fs, path::Path, process::Command};

pub const FIXTURE: &str = "docs/milestones/v0.93.1/repository-decomposition/rd07-1223/historical-fixtures/durable_conversation_history_integration.rs";
pub const MARKERS: &[&str] = &[
    "durable_history_parent_chain_survives_restart_and_deletion_coherently",
    "ConversationHistoryStore",
    "ConversationContinuityStore",
    "ConversationJournal",
    "record_retention",
    "record_deletion",
    "retention_by_conversation",
    "retention marker must persist across journal restart",
    "restore_observatory_transcript",
    "DuplicateCompleted",
];
fn git(root: &Path, args: &[&str]) -> Result<String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()?;
    if !out.status.success() {
        bail!(
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    Ok(String::from_utf8(out.stdout)?.trim().to_owned())
}
pub fn audit(root: &Path) -> Result<Value> {
    let common = git(root, &["rev-parse", "--git-common-dir"])?;
    let common = if Path::new(&common).is_absolute() {
        common.into()
    } else {
        root.join(common)
    };
    let mut terminals = serde_json::Map::new();
    for (issue, role) in [
        (276, "durable journal foundation"),
        (277, "watermark/idempotency/replay/receipt continuity"),
        (
            278,
            "re-authorized history API and Observatory transcript restoration",
        ),
    ] {
        let path = common.join(format!("csdlc-v2/derived-terminal/{issue}.json"));
        let terminal: Value = serde_json::from_str(
            &fs::read_to_string(&path).with_context(|| format!("missing {}", path.display()))?,
        )?;
        let object = terminal.as_object().context("json root is not object")?;
        for (field, expected) in [
            ("schema", json!("csdlc.derived_terminal.v1")),
            ("issue", json!(issue)),
            ("disposition", json!("merged")),
            ("issue_state", json!("closed_by_merged_pr")),
        ] {
            if object.get(field) != Some(&expected) {
                bail!("issue #{issue} invalid {field}");
            }
        }
        let merge = terminal["merge_sha"]
            .as_str()
            .filter(|v| !v.is_empty())
            .context("missing merge_sha")?;
        // Separate option parsing from the retained revision argument.
        git(root, &["merge-base", "--is-ancestor", "--", merge, "HEAD"])?;
        if terminal["canonical_generation"]
            .as_u64()
            .filter(|v| *v > 0)
            .is_none()
        {
            bail!("issue #{issue} invalid canonical_generation");
        }
        let digest = terminal["canonical_digest"]
            .as_str()
            .context("invalid canonical_digest")?;
        if digest.len() != 64 || !digest.bytes().all(|b| b.is_ascii_hexdigit()) {
            bail!("issue #{issue} invalid canonical_digest");
        }
        terminals.insert(issue.to_string(), json!({"role":role,"pull_request":terminal.get("pull_request").unwrap_or(&Value::Null),
            "merge_sha":merge,"canonical_generation":terminal["canonical_generation"],"canonical_digest":digest}));
    }
    let text = fs::read_to_string(root.join(FIXTURE))?;
    for marker in MARKERS {
        if !text.contains(marker) {
            bail!("missing integration test marker: {marker}");
        }
    }
    Ok(
        json!({"schema":"adl.v092.durable_history_parent_integration.v1","status":"passed","issue":114,
        "head":git(root,&["rev-parse","HEAD"] )?,"proof_boundary":"historical terminal child cache ancestry and retained test-fixture marker presence only, not current Runtime execution; historical lifecycle/card ownership validator is preserved at Git 7b6986179a0642d558f3ca6e1d8f547cb003b735: .csdlc/prepared/issues/114/validate_preparation_bundle.py",
        "terminals":terminals,"proof_test":FIXTURE}),
    )
}
pub fn cli(args: &[String]) -> i32 {
    let root = match args {
        [] => crate::root(),
        [flag, root] if flag == "--root" => root.into(),
        _ => {
            eprintln!("usage: durable-history-parent [--root REPOSITORY]");
            return 2;
        }
    };
    match audit(&root) {
        Ok(value) => {
            println!("{value}");
            0
        }
        Err(error) => {
            println!(
                "{}",
                json!({"schema":"adl.v092.durable_history_parent_integration.v1","status":"failed","message":format!("{error:#}")})
            );
            1
        }
    }
}
