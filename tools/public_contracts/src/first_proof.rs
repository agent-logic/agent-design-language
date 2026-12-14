//! Reproduce retained WP-09 history. No new lifecycle or five-minute acceptance.
use anyhow::{bail, ensure, Context, Result};
use serde_json::{json, Value};
use std::{fs, path::Path};
use time::{format_description::well_known::Rfc3339, OffsetDateTime};
pub const PACKET: &str = "docs/milestones/v0.91.3/review/first_proof_demo";
pub const REPORT: &str = "ct_demo_001_first_proof_report.md";
pub const METRICS: &str = "ct_demo_001_first_proof_metrics.json";
const REVIEW: &str = "docs/milestones/v0.91.3/review";
fn read(path: &Path) -> Result<String> {
    Ok(fs::read_to_string(path)?
        .replace("\r\n", "\n")
        .replace('\r', "\n"))
}
pub fn required_paths() -> Result<Vec<String>> {
    Ok(serde_json::from_str(include_str!(
        "first_proof_paths.json"
    ))?)
}
fn text(v: &Value) -> Result<&str> {
    v.as_str().context("expected text field")
}
fn rounded(value: f64, digits: usize) -> Result<f64> {
    ensure!(value.is_finite(), "nonfinite timing");
    Ok(format!("{value:.digits$}").parse()?)
}
pub fn minutes(start: &str, end: &str) -> Result<f64> {
    let start = OffsetDateTime::parse(start, &Rfc3339)?;
    let end = OffsetDateTime::parse(end, &Rfc3339)?;
    rounded((end - start).as_seconds_f64() / 60.0, 2)
}
fn scalar(text: &str, label: &str) -> Option<String> {
    let prefix = format!("- {label}:");
    text.lines().find_map(|line| {
        line.trim().strip_prefix(&prefix).map(|v| {
            let v = v.trim();
            if v.starts_with('`') && v.ends_with('`') && v.len() >= 2 {
                v[1..v.len() - 1].into()
            } else {
                v.into()
            }
        })
    })
}
fn count_rows(text: &str, heading: &str) -> usize {
    let mut inside = false;
    let mut started = false;
    let mut rows = 0usize;
    for line in text.lines() {
        if line.starts_with("## ") {
            if inside {
                break;
            }
            inside = line.trim() == heading;
            continue;
        }
        if !inside {
            continue;
        }
        if line.starts_with("| ") {
            started = true;
            if !line.starts_with("| ---") {
                rows += 1;
            }
        } else if started && line.trim().is_empty() {
            break;
        }
    }
    rows.saturating_sub(1)
}
pub fn support(root: &Path) -> Result<Value> {
    let dag = read(&root.join(format!(
        "{REVIEW}/transition_dag/ct_demo_001_transition_dag.md"
    )))?;
    let shards = read(&root.join(format!("{REVIEW}/transition_dag/ct_demo_001_shard_plan.md")))?;
    let gate = read(&root.join(format!(
        "{REVIEW}/merge_readiness/ct_demo_001_merge_gate.md"
    )))?;
    let readiness = read(&root.join(format!(
        "{REVIEW}/first_proof_readiness/ct_demo_001_first_proof_readiness.md"
    )))?;
    let evidence = read(&root.join(format!(
        "{REVIEW}/evidence_bundle/ct_demo_001_evidence_bundle.md"
    )))?;
    let memory: Value = serde_json::from_str(&read(&root.join(format!(
        "{REVIEW}/obsmem_handoff/ct_demo_001_obsmem_handoff.json"
    )))?)?;
    Ok(
        json!({"serial_node_count":count_rows(&dag,"## Serial Nodes"),"barrier_count":count_rows(&dag,"## Barrier Nodes"),"shard_count":count_rows(&shards,"## Shards"),
    "merge_gate_outcome":scalar(&gate,"outcome"),"merge_gate_decision":scalar(&gate,"decision"),"merge_gate_pr_state":scalar(&gate,"PR state"),
    "merge_gate_checks_success":gate.contains("- `adl-ci`: `SUCCESS`")&&gate.contains("- `adl-coverage`: `SUCCESS`"),
    "merge_gate_zero_open_findings":gate.contains("no actionable bounded pre-PR review findings remained open at publication"),
    "readiness_outcome":scalar(&readiness,"readiness outcome"),"evidence_bundle_primary_disposition_present":evidence.contains("`F-001` -> `accepted_as_proven`"),
    "evidence_bundle_residual_disposition_present":evidence.contains("`F-002` -> `deferred_to_planned_follow_on`"),
    "obsmem_source_pr_state":memory.get("source_pr_state").unwrap_or(&Value::Null),"obsmem_integration_state":memory.pointer("/sor_memory_entry/integration_state").unwrap_or(&Value::Null),"obsmem_closeout_state":memory.pointer("/sor_memory_entry/closeout_state").unwrap_or(&Value::Null)}),
    )
}
pub fn build(snapshot: &Value, root: &Path) -> Result<Value> {
    let chain = snapshot["work_package_chain"]
        .as_array()
        .filter(|v| !v.is_empty())
        .context("nonempty work-package chain required")?;
    let mut per = Vec::new();
    let mut sequential = 0.0;
    let mut pr_cycles = 0.0;
    let mut created = Vec::new();
    let mut opened = Vec::new();
    let mut merged = Vec::new();
    for entry in chain {
        let issue = &entry["issue"];
        let pr = &entry["pr"];
        let start = text(&issue["createdAt"])?;
        let ready = text(&pr["createdAt"])?;
        let end = text(&pr["mergedAt"])?;
        let issue_to_pr = minutes(start, ready)?;
        let cycle = minutes(ready, end)?;
        let total = minutes(start, end)?;
        ensure!(
            OffsetDateTime::parse(start, &Rfc3339)? <= OffsetDateTime::parse(ready, &Rfc3339)?
                && OffsetDateTime::parse(ready, &Rfc3339)? <= OffsetDateTime::parse(end, &Rfc3339)?,
            "work-package timestamps out of order"
        );
        text(&entry["wp"])?;
        ensure!(
            issue["number"].is_u64() && pr["number"].is_u64(),
            "integer issue/PR identities required"
        );
        sequential += total;
        pr_cycles += cycle;
        created.push((
            OffsetDateTime::parse(start, &Rfc3339)?.unix_timestamp_nanos(),
            start,
        ));
        opened.push((
            OffsetDateTime::parse(ready, &Rfc3339)?.unix_timestamp_nanos(),
            ready,
        ));
        merged.push((
            OffsetDateTime::parse(end, &Rfc3339)?.unix_timestamp_nanos(),
            end,
        ));
        per.push(json!({"wp":entry["wp"],"issue_number":issue["number"],"pr_number":pr["number"],"issue_created_at":start,"pr_created_at":ready,"pr_merged_at":end,"issue_to_pr_minutes":issue_to_pr,"pr_cycle_minutes":cycle,"issue_to_merge_minutes":total}));
    }
    ensure!(sequential > 0.0, "positive sequential measurement required");
    // Compare instants so mixed offsets cannot understate the elapsed window.
    let start = created
        .iter()
        .min_by_key(|(instant, _)| *instant)
        .unwrap()
        .1;
    let elapsed = minutes(
        start,
        merged.iter().max_by_key(|(instant, _)| *instant).unwrap().1,
    )?;
    let ready = minutes(
        start,
        opened.iter().max_by_key(|(instant, _)| *instant).unwrap().1,
    )?;
    let serial = rounded(elapsed / sequential, 4)?;
    let parallel = rounded(1.0 - serial, 4)?;
    let support = support(root)?;
    let evidence = required_paths()?.iter().all(|p| root.join(p).is_file())
        && support["evidence_bundle_primary_disposition_present"] == true
        && support["evidence_bundle_residual_disposition_present"] == true;
    let governance = support["merge_gate_outcome"] == "merge_ready"
        && support["merge_gate_decision"] == "merge_ready"
        && support["merge_gate_pr_state"] == "MERGED"
        && support["merge_gate_checks_success"] == true
        && support["merge_gate_zero_open_findings"] == true
        && support["readiness_outcome"] == "ready_for_wp09"
        && support["obsmem_source_pr_state"] == "merged"
        && support["obsmem_integration_state"] == "merged"
        && support["obsmem_closeout_state"] == "closed_out";
    let mut result: Value = serde_json::from_str(include_str!("first_proof_base.json"))?;
    result["transition_id"] = snapshot
        .get("transition_id")
        .context("transition_id missing")?
        .clone();
    result["milestone_version"] = snapshot
        .get("milestone_version")
        .context("milestone_version missing")?
        .clone();
    text(&result["transition_id"])?;
    text(&result["milestone_version"])?;
    result["source_scope"] = json!({"start_wp":chain[0]["wp"],"end_wp":chain[chain.len()-1]["wp"],"issue_count":chain.len(),"pr_count":chain.len()});
    result["timing_metrics"] = json!({"baseline_sequential_estimate_minutes":rounded(sequential,2)?,"actual_transition_elapsed_minutes":elapsed,"review_ready_minutes":ready,"aggregate_pr_cycle_minutes":rounded(pr_cycles,2)?,"overlap_reduction_minutes":rounded(sequential-elapsed,2)?,"realized_serial_fraction_upper_bound":serial,"realized_parallelizable_fraction_lower_bound":parallel});
    result["coordination_metrics"] = json!({"serial_node_count":support["serial_node_count"],"parallel_shard_count":support["shard_count"],"synchronization_barrier_count":support["barrier_count"],"replan_count":0,"cross_shard_conflict_count":0});
    for key in [
        "unresolved_findings_at_pr_open",
        "unresolved_findings_at_merge",
    ] {
        result["governance_metrics"][key] = if governance { json!(0) } else { Value::Null };
    }
    result["evidence_quality"]["evidence_bundle_completeness"] =
        json!(if evidence { "complete" } else { "incomplete" });
    let mut truth = support.as_object().unwrap().clone();
    for key in ["serial_node_count", "barrier_count", "shard_count"] {
        truth.remove(key);
    }
    result["supporting_truth_checks"] = Value::Object(truth);
    let proof = |value| if value { "proving" } else { "non_proving" };
    result["classification"] = json!({"csdlc_first_proof":proof(governance&&evidence),"literal_five_minute_target":proof(elapsed<=5.0),"governance_preservation":proof(governance),"evidence_memory_chain":proof(evidence)});
    result["per_work_package"] = json!(per);
    let refs = snapshot["tracked_refs"]
        .as_array()
        .context("tracked refs array required")?;
    ensure!(
        refs.iter().all(Value::is_string),
        "tracked refs must be strings"
    );
    result["tracked_refs"] = json!(refs);
    Ok(result)
}
fn display(v: &Value) -> String {
    match v {
        Value::String(v) => v.clone(),
        Value::Bool(true) => "True".into(),
        Value::Bool(false) => "False".into(),
        Value::Null => "None".into(),
        v => v.to_string(),
    }
}
pub fn render(metrics: &Value) -> Result<String> {
    use std::fmt::Write;
    let mut timeline = String::new();
    let mut timing = String::new();
    for row in metrics["per_work_package"]
        .as_array()
        .context("work packages missing")?
    {
        let wp = text(&row["wp"])?;
        writeln!(
            timeline,
            "    {wp} :done, {}, {}, {}",
            wp.to_lowercase().replace('-', ""),
            display(&row["issue_created_at"]),
            display(&row["pr_merged_at"])
        )?;
        let issue = display(&row["issue_number"]);
        let pr = display(&row["pr_number"]);
        writeln!(timing,"| {wp} | [#{issue}](https://github.com/danielbaustin/agent-design-language/issues/{issue}) | [#{pr}](https://github.com/danielbaustin/agent-design-language/pull/{pr}) | {} | {} | {} |",display(&row["issue_to_pr_minutes"]),display(&row["pr_cycle_minutes"]),display(&row["issue_to_merge_minutes"]))?;
    }
    let refs = metrics["tracked_refs"]
        .as_array()
        .context("refs missing")?
        .iter()
        .map(|v| format!("- `{}`", display(v)))
        .collect::<Vec<_>>()
        .join("\n");
    let claims = metrics["non_claims"]
        .as_array()
        .context("nonclaims missing")?
        .iter()
        .map(|v| format!("- {}", display(v)))
        .collect::<Vec<_>>()
        .join("\n");
    let mut error = None;
    let result = regex::Regex::new(r"\{\{([^}]+)\}\}")?
        .replace_all(
            include_str!("first_proof.template.md"),
            |c: &regex::Captures| match &c[1] {
                "TIMELINE_ROWS" => timeline.trim_end_matches('\n').into(),
                "TIMING_ROWS" => timing.trim_end_matches('\n').into(),
                "REFERENCES" => refs.clone(),
                "NON_CLAIMS" => claims.clone(),
                key => {
                    let pointer = key
                        .strip_prefix("metrics.")
                        .unwrap_or(key)
                        .replace('.', "/");
                    match metrics.pointer(&format!("/{pointer}")) {
                        Some(v) => display(v),
                        None => {
                            error = Some(key.to_owned());
                            String::new()
                        }
                    }
                }
            },
        )
        .into_owned();
    ensure!(error.is_none(), "unknown report placeholder");
    Ok(result)
}
pub(crate) fn json_scalar(v: &Value) -> Result<String> {
    let encoded = serde_json::to_string(v)?;
    let mut result = String::new();
    for c in encoded.chars() {
        if c.is_ascii() && c != '\u{7f}' {
            result.push(c);
        } else {
            let mut buffer = [0; 2];
            for unit in c.encode_utf16(&mut buffer) {
                result += &format!("\\u{unit:04x}");
            }
        }
    }
    Ok(result)
}
pub fn metrics_json(value: &Value) -> Result<String> {
    fn encode(value: &Value, path: &str, depth: usize, order: &Value) -> Result<String> {
        let indent = "  ".repeat(depth);
        let child = "  ".repeat(depth + 1);
        match value {
            Value::Object(map) => {
                let keys = order
                    .get(path)
                    .and_then(Value::as_array)
                    .context("missing historical JSON order")?;
                ensure!(
                    keys.len() == map.len()
                        && keys
                            .iter()
                            .all(|key| map.contains_key(key.as_str().unwrap())),
                    "historical metric shape changed"
                );
                let mut rows = Vec::new();
                for key in keys {
                    let key = key.as_str().unwrap();
                    rows.push(format!(
                        "{child}{}: {}",
                        json_scalar(&json!(key))?,
                        encode(&map[key], &format!("{path}/{key}"), depth + 1, order)?
                    ));
                }
                Ok(if rows.is_empty() {
                    "{}".into()
                } else {
                    format!("{{\n{}\n{indent}}}", rows.join(",\n"))
                })
            }
            Value::Array(values) => {
                let rows = values
                    .iter()
                    .map(|v| {
                        Ok(format!(
                            "{child}{}",
                            encode(v, &format!("{path}/*"), depth + 1, order)?
                        ))
                    })
                    .collect::<Result<Vec<_>>>()?;
                Ok(if rows.is_empty() {
                    "[]".into()
                } else {
                    format!("[\n{}\n{indent}]", rows.join(",\n"))
                })
            }
            _ => json_scalar(value),
        }
    }
    let order: Value = serde_json::from_str(include_str!("first_proof_json_order.json"))?;
    Ok(encode(value, "", 0, &order)? + "\n")
}
pub fn generate(root: &Path, timeline: &Path, out: &Path) -> Result<()> {
    let metrics = build(&serde_json::from_str(&read(timeline)?)?, root)?;
    let json = metrics_json(&metrics)?;
    let report = render(&metrics)?;
    fs::create_dir_all(out)?;
    fs::write(out.join(METRICS), json)?;
    fs::write(out.join(REPORT), report)?;
    Ok(())
}
pub fn validate(root: &Path, packet: &Path) -> Result<()> {
    for file in [
        "README.md",
        "FIRST_PROOF_DEMO_PACKET_v0.91.3.md",
        "ct_demo_001_timeline_snapshot.json",
        METRICS,
        REPORT,
    ] {
        ensure!(packet.join(file).is_file(), "missing required file: {file}");
    }
    let packet_text = read(&packet.join("FIRST_PROOF_DEMO_PACKET_v0.91.3.md"))?;
    let report = read(&packet.join(REPORT))?;
    for marker in [
        "## Scope",
        "## Packet Contents",
        "## Demo Command",
        "## Focused Validation",
        "## Proof Boundary",
        "literal five-minute target",
    ] {
        ensure!(
            packet_text.contains(marker),
            "packet missing required snippets: {marker}"
        );
    }
    for marker in [
        "## Demo Identity",
        "## Executive Verdict",
        "## Key Metrics",
        "## Supporting Proof Checks",
        "## Transition Timeline",
        "## Per-WP Timing",
        "## Proof Classification",
        "`proving`",
        "`non_proving`",
    ] {
        ensure!(
            report.contains(marker),
            "report missing required snippets: {marker}"
        );
    }
    ensure!(
        !packet_text.contains(".adl/docs/TBD") && !report.contains(".adl/docs/TBD"),
        "packet depends on local-only notes"
    );
    // The historical validator explicitly checks this subset; missing cards
    // still change the generator's evidence classification and byte comparison.
    for path in required_paths()?
        .into_iter()
        .filter(|p| !p.contains("/cards/"))
    {
        ensure!(
            root.join(&path).is_file(),
            "missing supporting proof path: {path}"
        );
    }
    let support = support(root)?;
    for (key, expected) in [
        ("merge_gate_outcome", json!("merge_ready")),
        ("merge_gate_decision", json!("merge_ready")),
        ("merge_gate_pr_state", json!("MERGED")),
        ("merge_gate_checks_success", json!(true)),
        ("merge_gate_zero_open_findings", json!(true)),
        ("readiness_outcome", json!("ready_for_wp09")),
        ("evidence_bundle_primary_disposition_present", json!(true)),
        ("evidence_bundle_residual_disposition_present", json!(true)),
        ("obsmem_source_pr_state", json!("merged")),
        ("obsmem_integration_state", json!("merged")),
        ("obsmem_closeout_state", json!("closed_out")),
    ] {
        ensure!(
            support[key] == expected,
            "supporting proof truth error: {key}"
        );
    }
    let generated = build(
        &serde_json::from_str(&read(&packet.join("ct_demo_001_timeline_snapshot.json"))?)?,
        root,
    )?;
    ensure!(
        fs::read(packet.join(METRICS))? == metrics_json(&generated)?.as_bytes(),
        "tracked metrics drifted from deterministic generator output"
    );
    ensure!(
        fs::read(packet.join(REPORT))? == render(&generated)?.as_bytes(),
        "tracked report drifted from deterministic generator output"
    );
    Ok(())
}
pub fn cli(args: &[String], check: bool) -> Result<()> {
    let usage = || {
        crate::pr_stack::Usage("usage: first-proof-generate --timeline JSON --out DIRECTORY | first-proof-validate PACKET".into())
    };
    if check {
        if args.len() != 1 {
            bail!("{}", usage());
        }
        validate(&crate::root(), Path::new(&args[0]))?;
        println!("first_proof_demo_packet: PASS root={}", args[0]);
        return Ok(());
    }
    let args: Vec<String> = args
        .iter()
        .flat_map(|arg| match arg.split_once('=') {
            Some((key, value)) if key.starts_with("--") => vec![key.into(), value.into()],
            _ => vec![arg.clone()],
        })
        .collect();
    let mut timeline = None;
    let mut out = None;
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--help" || args[i] == "-h" {
            println!("{}", usage());
            return Ok(());
        }
        let value = args.get(i + 1).ok_or_else(usage)?;
        match args[i].as_str() {
            "--timeline" => timeline = Some(crate::root().join(value)),
            "--out" => out = Some(crate::root().join(value)),
            _ => return Err(usage().into()),
        };
        i += 2;
    }
    generate(
        &crate::root(),
        &timeline.ok_or_else(usage)?,
        &out.ok_or_else(usage)?,
    )?;
    println!("first_proof_demo: PASS");
    Ok(())
}
