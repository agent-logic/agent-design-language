//! Native proposed-packet consistency only; never runtime conformance.
use anyhow::{ensure, Context, Result};
use serde_json::Value;
use std::{collections::BTreeSet, fs, path::Path};
fn set(v: &Value) -> Result<BTreeSet<&str>> {
    v.as_array()
        .context("expected array")?
        .iter()
        .map(|x| x.as_str().context("expected string"))
        .collect()
}
pub fn check(root: &Path) -> Result<()> {
    let packet = root.join("docs/milestones/v0.93.2/ghb");
    let p: Value = serde_json::from_slice(&fs::read(packet.join("CONTRACT_PROFILE_1414.json"))?)?;
    let spec = fs::read_to_string(packet.join("NORMATIVE_SPEC_1414.md"))?;
    let migration = fs::read_to_string(packet.join("MIGRATION_1414.md"))?;
    let expected = [
        "observe",
        "hypothesize",
        "propose_candidate",
        "admit_experiment",
        "execute_experiment",
        "measure",
        "update_belief",
        "disposition",
        "admit_task_action",
        "execute_task_action",
        "authorize_activation",
        "reconcile_activation",
        "retain_lineage",
    ];
    ensure!(
        p["canonical_transitions"] == serde_json::json!(expected),
        "canonical transitions"
    );
    for transition in expected {
        ensure!(
            spec.contains(&format!("| `{transition}` |")),
            "missing transition {transition}"
        );
    }
    ensure!(p["status"] == "proposed_unexecuted", "proposed status");
    let f = &p["first_profile"];
    ensure!(
        f["mutable"] == serde_json::json!(["task_policy_parameters", "reasoning_guidance"]),
        "mutable surfaces"
    );
    ensure!(
        f["execution_admissible"] == false,
        "execution must not be admitted"
    );
    for key in ["corpus_digest", "split_seed", "accepted_thresholds"] {
        ensure!(f.get(key).is_some_and(Value::is_null), "unset {key}");
    }
    ensure!(
        f["max_candidates_per_attempt"] == 1 && f["max_parallel_experiments"] == 1,
        "single candidate bound"
    );
    let mut tasks = set(&f["development_tasks"])?;
    tasks.extend(set(&f["heldout_tasks"])?);
    ensure!(tasks.len() == 8, "task denominator");
    for key in [
        "evaluator_rubric",
        "authority_credentials",
        "system_control_templates",
        "source",
        "persistent_resident_state",
    ] {
        ensure!(set(&f["protected"])?.contains(key), "protected {key}");
    }
    for key in ["denied", "deferred", "interrupted", "recovery_required"] {
        ensure!(
            set(&p["operation_outcomes"])?.contains(key),
            "outcome {key}"
        );
    }
    let dispositions = set(&p["dispositions"])?;
    ensure!(
        dispositions.contains("recommend_activation")
            && dispositions.contains("recommend_task_action")
            && !dispositions.contains("adopt"),
        "dispositions"
    );
    ensure!(
        set(&p["artifact_families"])?.contains("task_result"),
        "task result artifact"
    );
    ensure!(
        set(&p["task_result_required"])?
            == [
                "disposition_ref",
                "admission_receipt_ref",
                "owner_result_ref",
                "invocation_ids",
                "outcome"
            ]
            .into_iter()
            .collect(),
        "task result fields"
    );
    ensure!(
        set(&p["belief_modes"])?
            == ["quantitative", "qualitative", "unmodeled"]
                .into_iter()
                .collect(),
        "belief modes"
    );
    let revision = regex::Regex::new("^[0-9a-f]{40}$")?;
    for value in p["sources"].as_object().context("source map")?.values() {
        let value = value.as_str().context("source revision")?;
        ensure!(
            revision.is_match(value) && spec.contains(value),
            "source revision"
        );
    }
    let leak = regex::Regex::new(r"/Users/|/Volumes/|BEGIN .*PRIVATE KEY")?;
    let links = regex::Regex::new(r"\]\(([^)]+)\)")?;
    let canonical = root.canonicalize()?;
    for content in [&spec, &migration] {
        ensure!(!leak.is_match(content), "private data in proposed packet");
        for link in links.captures_iter(content) {
            let link = &link[1];
            if link.starts_with("https://") || link.starts_with('#') {
                continue;
            }
            let target = packet
                .join(link.split('#').next().unwrap())
                .canonicalize()?;
            ensure!(
                target.starts_with(&canonical) && target.is_file(),
                "invalid local link"
            );
        }
    }
    ensure!(
        spec.contains("no cross-store atomic transaction"),
        "atomicity limitation"
    );
    ensure!(
        spec.split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .contains("MUST NOT be treated as a failed operation eligible for blind replay"),
        "replay limitation"
    );
    ensure!(
        migration.contains("not automatically load a new GHB v1")
            && migration.contains("not an accepted architecture decision"),
        "migration limits"
    );
    Ok(())
}
