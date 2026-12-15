//! Native public lane-plan data contract. Planning is not proof or publication.
use anyhow::{ensure, Context, Result};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};
const METADATA: [&str; 6] = [
    "owner",
    "resource_class",
    "determinism_posture",
    "proof_role",
    "risk_class",
    "escalation_rule",
];
fn nonempty(v: &Value) -> bool {
    v.as_str().is_some_and(|s| !s.is_empty())
}
pub fn selectors(entry: &Value) -> Result<&Vec<Value>> {
    let value = entry
        .get("path_selectors")
        .filter(|v| match v {
            Value::Null => false,
            Value::Bool(b) => *b,
            Value::Number(n) => n.as_f64() != Some(0.0),
            Value::String(s) => !s.is_empty(),
            Value::Array(a) => !a.is_empty(),
            Value::Object(o) => !o.is_empty(),
        })
        .or_else(|| entry.get("path_hints"))
        .context("manifest selectors missing")?;
    let rows = value.as_array().context("selectors must be an array")?;
    ensure!(
        !rows.is_empty() && rows.iter().all(nonempty),
        "selectors must be non-empty strings"
    );
    Ok(rows)
}
pub fn normalized(manifest: &Value, entry: &Value) -> Result<Value> {
    let surface = entry["default_surface"]
        .as_str()
        .filter(|s| !s.is_empty())
        .context("default_surface required")?;
    let mut merged = manifest["surface_defaults"][surface]
        .as_object()
        .context("unknown default_surface")?
        .clone();
    merged.extend(
        entry
            .as_object()
            .context("entry must be an object")?
            .clone(),
    );
    let patterns = selectors(entry)?;
    for pattern in patterns {
        compile_selector(pattern.as_str().context("selector must be a string")?)?;
    }
    merged.insert("path_selectors".into(), json!(patterns));
    let value = Value::Object(merged);
    for key in METADATA {
        ensure!(
            nonempty(&value[key]),
            "missing required surface metadata: {key}"
        );
    }
    if let Some(record) = value.get("vpp_record").filter(|v| !v.is_null()) {
        ensure!(record.is_object(), "vpp_record must be an object");
        for key in [
            "contract_version",
            "expected_runtime_class",
            "parallel_group",
            "cache_equivalence_group",
            "failure_semantics",
        ] {
            ensure!(nonempty(&record[key]), "missing vpp_record field: {key}");
        }
        ensure!(
            record["artifacts"]
                .as_array()
                .is_some_and(|a| !a.is_empty() && a.iter().all(nonempty)),
            "vpp_record artifacts must be non-empty strings"
        );
    }
    Ok(value)
}
pub fn validate_manifest(manifest: &Value) -> Result<()> {
    ensure!(
        manifest["schema_version"] == "adl.validation_lane_selector.v1",
        "unsupported schema_version"
    );
    let surfaces = manifest["special_surfaces"]
        .as_object()
        .context("public validation manifest requires a special_surfaces object")?;
    for name in ["release_gate_review", "slow_proof_review", "rust_pr_fast"] {
        let entry = surfaces
            .get(name)
            .context("required public surface absent")?;
        ensure!(entry.is_object()&&entry["default_surface"]=="public"&&(name!="rust_pr_fast"||entry["planner"]=="manifest_command"),"retired private validation mode: {name}; use the public manifest and product owner validation routes");
    }
    ensure!(
        manifest["surface_defaults"]
            .as_object()
            .is_some_and(|v| !v.is_empty()),
        "surface_defaults must be a non-empty object"
    );
    let lanes = manifest["lanes"]
        .as_array()
        .context("lanes must be an array")?;
    let mut ids = BTreeSet::new();
    for entry in lanes.iter().chain(surfaces.values()) {
        ensure!(entry.is_object(), "lane must be an object");
        for key in ["id", "lane_class", "command", "reason", "default_surface"] {
            ensure!(
                entry.get(key).is_some(),
                "entry missing required key: {key}"
            );
        }
        let id = entry["id"].as_str().context("lane id must be a string")?;
        if lanes.iter().any(|v| std::ptr::eq(v, entry)) {
            ensure!(ids.insert(id), "duplicate lane id: {id}");
        }
        if let Some(command) = entry.get("run_command") {
            ensure!(command.is_string(), "run_command must be a string");
        }
        normalized(manifest, entry)?;
    }
    for key in ["release_gate_hints", "rust_path_hints"] {
        ensure!(manifest[key].is_array(), "{key} must be an array");
    }
    ensure!(
        surfaces["rust_pr_fast"]["run_command"]
            .as_str()
            .is_some_and(|s| !s.trim().is_empty()),
        "manifest Rust planner requires a run_command"
    );
    Ok(())
}
pub fn load_manifest(path: &Path) -> Result<Value> {
    let value = serde_json::from_slice(&fs::read(path)?)?;
    validate_manifest(&value)?;
    Ok(value)
}
/// Python fnmatch-style selectors: `*` crosses slash boundaries and matching is
/// anchored. Newlines in Git paths remain part of the literal selected path.
pub fn matches(path: &str, hints: &[Value]) -> Result<bool> {
    let mut matched = false;
    for hint in hints {
        let hint = hint.as_str().context("selector must be a string")?;
        let pattern = compile_selector(hint)?;
        matched |= path == hint || pattern.is_match(path);
    }
    Ok(matched)
}
pub(crate) fn compile_selector(hint: &str) -> Result<regex::Regex> {
    let chars: Vec<_> = hint.chars().collect();
    let mut i = 0;
    let mut pattern = "(?s)^".to_owned();
    while i < chars.len() {
        match chars[i] {
            '*' => pattern.push_str(".*"),
            '?' => pattern.push('.'),
            '[' => {
                let start = i;
                let mut end = i + 1;
                if end < chars.len() && chars[end] == '!' {
                    end += 1;
                }
                if end < chars.len() && chars[end] == ']' {
                    end += 1;
                }
                while end < chars.len() && chars[end] != ']' {
                    end += 1;
                }
                if end == chars.len() {
                    pattern.push_str("\\[");
                } else {
                    let class: String = chars[start + 1..end].iter().collect();
                    ensure!(
                        !["&&", "~~", "--", "||"].iter().any(|op| class.contains(op)),
                        "selector character class requires explicit classification"
                    );
                    pattern.push('[');
                    let mut j = start + 1;
                    if chars[j] == '!' {
                        pattern.push('^');
                        j += 1;
                    } else if chars[j] == '^' {
                        pattern.push('\\');
                    }
                    for c in &chars[j..end] {
                        if *c == '\\' {
                            pattern.push_str("\\\\");
                        } else {
                            pattern.push(*c);
                        }
                    }
                    pattern.push(']');
                    i = end;
                }
            }
            c => pattern.push_str(&regex::escape(&c.to_string())),
        }
        i += 1;
    }
    pattern.push('$');
    Ok(regex::Regex::new(&pattern)?)
}
fn entry(
    manifest: &Value,
    source: &Value,
    rule: &str,
    status: &str,
    paths: Vec<String>,
) -> Result<Value> {
    let n = normalized(manifest, source)?;
    let mut out = serde_json::Map::new();
    for key in [
        "lane_class",
        "reason",
        "command",
        "owner",
        "resource_class",
        "determinism_posture",
        "proof_role",
        "risk_class",
        "escalation_rule",
        "default_surface",
        "path_selectors",
    ] {
        out.insert(key.into(), n[key].clone());
    }
    out.insert(
        "run_command".into(),
        n.get("run_command").unwrap_or(&n["command"]).clone(),
    );
    out.insert(
        "requirement_ids".into(),
        n.get("requirement_ids")
            .cloned()
            .unwrap_or_else(|| json!([])),
    );
    for key in ["vpp_record", "broad_lane_reason"] {
        if let Some(value) = n.get(key) {
            if key == "vpp_record" || value.as_str().is_some_and(|s| !s.is_empty()) {
                out.insert(key.into(), value.clone());
            }
        }
    }
    out.insert("manifest_rule".into(), json!(rule));
    out.insert("status".into(), json!(status));
    out.insert("matched_paths".into(), json!(paths));
    Ok(Value::Object(out))
}
pub struct Plan {
    pub value: Value,
    pub order: Vec<String>,
}
pub fn select(
    root: &Path,
    manifest_path: &Path,
    manifest: &Value,
    paths: &[String],
) -> Result<Plan> {
    validate_manifest(manifest)?;
    let mut compiled = BTreeMap::new();
    for source in manifest["lanes"]
        .as_array()
        .unwrap()
        .iter()
        .chain(manifest["special_surfaces"].as_object().unwrap().values())
    {
        for pattern in selectors(source)? {
            let pattern = pattern.as_str().context("selector must be a string")?;
            if !compiled.contains_key(pattern) {
                compiled.insert(pattern.to_owned(), compile_selector(pattern)?);
            }
        }
    }
    let matches = |path: &str, hints: &[Value]| -> Result<bool> {
        for hint in hints {
            let hint = hint.as_str().context("selector must be a string")?;
            let pattern = compiled.get(hint).context("selector not compiled")?;
            if path == hint || pattern.is_match(path) {
                return Ok(true);
            }
        }
        Ok(false)
    };
    let mut selected = BTreeMap::<String, Value>::new();
    let mut order = Vec::new();
    for path in paths {
        for lane in manifest["lanes"].as_array().unwrap() {
            if matches(path, selectors(lane)?)? {
                let id = lane["id"].as_str().unwrap();
                if !selected.contains_key(id) {
                    selected.insert(
                        id.into(),
                        entry(
                            manifest,
                            lane,
                            &format!("lanes.{id}"),
                            "selected",
                            Vec::new(),
                        )?,
                    );
                    order.push(id.into());
                }
                selected.get_mut(id).unwrap()["matched_paths"]
                    .as_array_mut()
                    .unwrap()
                    .push(json!(path));
                break;
            }
        }
    }
    for (name, status) in [
        ("rust_pr_fast", "selected"),
        ("release_gate_review", "release_gate_required"),
        ("slow_proof_review", "escalated"),
    ] {
        let source = &manifest["special_surfaces"][name];
        let mut matched = Vec::new();
        for path in paths {
            if matches(path,selectors(source)?)?&&(name!="rust_pr_fast"||(!path.ends_with(".md")&&path!="adl/tests/fixtures/scheduler/local_agent_delegation_readiness_inputs_v1.json")){matched.push(path.clone());}
        }
        if !matched.is_empty() {
            let id = if name == "rust_pr_fast" {
                source["id"].as_str().unwrap()
            } else {
                name
            };
            if !selected.contains_key(id) {
                order.push(id.into());
            }
            selected.insert(
                id.into(),
                entry(
                    manifest,
                    source,
                    &format!("special_surfaces.{name}"),
                    status,
                    matched,
                )?,
            );
        }
    }
    let uncovered: Vec<_> = paths
        .iter()
        .filter(|p| {
            !selected
                .values()
                .any(|v| v["matched_paths"].as_array().unwrap().contains(&json!(p)))
        })
        .cloned()
        .collect();
    if !uncovered.is_empty() {
        if let Some(source) = manifest["special_surfaces"].get("unmapped_review") {
            if !selected.contains_key("unmapped_review") {
                order.push("unmapped_review".into());
            }
            selected.insert(
                "unmapped_review".into(),
                entry(
                    manifest,
                    source,
                    "special_surfaces.unmapped_review",
                    "escalated",
                    uncovered,
                )?,
            );
        }
    }
    let aggregate = if selected.values().any(|v| v["status"] == "escalated") {
        "escalated"
    } else if selected
        .values()
        .any(|v| v["status"] == "release_gate_required")
    {
        "release_gate_required"
    } else if selected.is_empty() {
        "skipped"
    } else {
        "selected"
    };
    let path = manifest_path
        .strip_prefix(root)
        .unwrap_or(manifest_path)
        .to_string_lossy();
    let mut value = json!({"schema_version":"adl.validation_lane_plan.v1","manifest_path":path,"changed_paths":paths,"aggregate_status":aggregate,"pr_publication_sufficient":aggregate=="selected","lanes":selected});
    if let Some(deferred) = manifest.get("deferred_obligations") {
        value["deferred_obligations"] = deferred.clone();
    }
    Ok(Plan { value, order })
}

fn git(root: &Path, args: &[&str]) -> Result<Vec<u8>> {
    let output = std::process::Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()?;
    ensure!(
        output.status.success(),
        "Git changed-path observation failed; no empty success plan produced"
    );
    Ok(output.stdout)
}
pub fn changed_file_rows(text: &str) -> Vec<String> {
    let mut paths = BTreeSet::new();
    for row in text.lines() {
        let parts: Vec<_> = row.trim().split('\t').collect();
        if parts.len() >= 3 && parts[0].starts_with('R') {
            paths.insert(parts[1].to_owned());
            paths.insert(parts[2].to_owned());
        } else if parts.len() >= 2 {
            paths.insert(parts[1].to_owned());
        } else if !parts[0].is_empty() {
            paths.insert(parts[0].to_owned());
        }
    }
    paths.into_iter().collect()
}
pub fn changed_git(root: &Path, base: &str, head: &str, worktree: bool) -> Result<Vec<String>> {
    let commit = |reference: &str| -> Result<String> {
        Ok(String::from_utf8(git(
            root,
            &[
                "rev-parse",
                "--verify",
                "--end-of-options",
                &format!("{reference}^{{commit}}"),
            ],
        )?)?
        .trim()
        .to_owned())
    };
    let base = commit(base)?;
    let mut raw = if worktree {
        git(
            root,
            &["diff", "--name-only", "-z", "--no-renames", &base, "--"],
        )?
    } else {
        let head = commit(head)?;
        let merge = std::process::Command::new("git")
            .arg("-C")
            .arg(root)
            .args(["merge-base", &base, &head])
            .output()?;
        let start = if merge.status.success() {
            String::from_utf8(merge.stdout)?.trim().to_owned()
        } else {
            ensure!(
                merge.status.code() == Some(1),
                "Git merge-base observation failed"
            );
            base.clone()
        };
        git(
            root,
            &[
                "diff",
                "--name-only",
                "-z",
                "--no-renames",
                &start,
                &head,
                "--",
            ],
        )?
    };
    if worktree {
        raw.extend(git(
            root,
            &["ls-files", "--others", "--exclude-standard", "-z"],
        )?);
    }
    let mut paths = BTreeSet::new();
    for path in raw.split(|b| *b == 0).filter(|p| !p.is_empty()) {
        paths.insert(
            std::str::from_utf8(path)
                .context("Git path is not UTF-8; explicit classification required")?
                .to_owned(),
        );
    }
    Ok(paths.into_iter().collect())
}
fn text(plan: &Plan) -> String {
    use std::fmt::Write;
    let mut out = format!(
        "Validation lane plan\n  aggregate_status={}\n  pr_publication_sufficient={}\n",
        plan.value["aggregate_status"].as_str().unwrap(),
        plan.value["pr_publication_sufficient"].as_bool().unwrap()
    );
    if plan.order.is_empty() {
        out.push_str("  - no lanes selected\n");
        return out;
    }
    for id in &plan.order {
        let lane = &plan.value["lanes"][id];
        let s = |k: &str| lane[k].as_str().unwrap_or("");
        writeln!(
            out,
            "  - {id} status={} class={} reason={}",
            s("status"),
            s("lane_class"),
            s("reason")
        )
        .unwrap();
        for key in ["mode", "filter_expression"] {
            if !s(key).is_empty() {
                writeln!(out, "    {key}={}", s(key)).unwrap();
            }
        }
        writeln!(out, "    command={}", s("command")).unwrap();
        if !s("run_command").is_empty() && s("run_command") != s("command") {
            writeln!(out, "    run_command={}", s("run_command")).unwrap();
        }
        if let Some(record) = lane.get("vpp_record").filter(|v| v.is_object()) {
            writeln!(
                out,
                "    vpp_record=contract={} runtime={} parallel={} cache={} failure={}",
                record["contract_version"].as_str().unwrap_or(""),
                record["expected_runtime_class"].as_str().unwrap_or(""),
                record["parallel_group"].as_str().unwrap_or(""),
                record["cache_equivalence_group"].as_str().unwrap_or(""),
                record["failure_semantics"].as_str().unwrap_or("")
            )
            .unwrap();
            writeln!(
                out,
                "    artifacts={}",
                record["artifacts"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| v.as_str().unwrap())
                    .collect::<Vec<_>>()
                    .join(",")
            )
            .unwrap();
        }
        for path in lane["matched_paths"].as_array().unwrap() {
            writeln!(out, "    path={}", path.as_str().unwrap()).unwrap();
        }
    }
    out
}
pub fn cli(args: &[String]) -> Result<i32> {
    let (root, args) = super::repository_context(args)?;
    let mut manifest = root.join("adl/config/validation_lane_selector.public.v1.json");
    let mut changed = None;
    let mut base = "origin/main".to_owned();
    let mut head = "HEAD".to_owned();
    let mut worktree = false;
    let mut json_output = false;
    let mut run = false;
    let mut report = None;
    let mut i = 0;
    let args: Vec<String> = args
        .iter()
        .flat_map(|s| match s.split_once('=') {
            Some((key, value)) if key.starts_with("--") => vec![key.to_owned(), value.to_owned()],
            _ => vec![s.clone()],
        })
        .collect();
    while i < args.len() {
        match args[i].as_str() {
            "--help" | "-h" => {
                println!("usage: validation-selector [--repo-root DIR] [--manifest JSON] [--changed-files FILE | --base REF --head REF] [--include-working-tree] [--json] [--run] [--report-out JSON]");
                return Ok(0);
            }
            "--include-working-tree" => worktree = true,
            "--json" => json_output = true,
            "--run" => run = true,
            key => {
                ensure!(i + 1 < args.len(), "missing option value");
                let value = &args[i + 1];
                match key {
                    "--manifest" => manifest = root.join(value),
                    "--changed-files" => changed = Some(std::path::PathBuf::from(value)),
                    "--base" => base = value.clone(),
                    "--head" => head = value.clone(),
                    "--report-out" => report = Some(std::path::PathBuf::from(value)),
                    _ => anyhow::bail!("unknown option {key}"),
                };
                i += 1;
            }
        }
        i += 1;
    }
    let manifest_value = load_manifest(&manifest)?;
    let paths = if let Some(changed) = changed {
        changed_file_rows(&fs::read_to_string(changed)?)
    } else {
        changed_git(&root, &base, &head, worktree)?
    };
    let mut plan = select(&root, &manifest, &manifest_value, &paths)?;
    let mut code = 0;
    if run {
        if plan.value["aggregate_status"] != "selected" {
            eprint!("{}", text(&plan));
            eprintln!(
                "select_validation_lanes: refusing --run because the plan is not fully selected"
            );
            code = 1;
        } else {
            let mut failed = false;
            for id in &plan.order {
                let lane = &mut plan.value["lanes"][id];
                let command = lane["run_command"]
                    .as_str()
                    .filter(|s| !s.is_empty())
                    .or_else(|| lane["command"].as_str())
                    .unwrap_or("")
                    .to_owned();
                if command.is_empty() {
                    lane["run_status"] = json!("skipped");
                    lane["run_reason"] = json!("no_run_command");
                    continue;
                }
                eprintln!("==> {id}: {command}");
                let status = std::process::Command::new("/bin/sh")
                    .args(["-c", &command])
                    .current_dir(&root)
                    .stdout(std::process::Stdio::from(std::io::stderr()))
                    .stderr(std::process::Stdio::inherit())
                    .status()?;
                if status.success() {
                    lane["run_status"] = json!("passed");
                    lane["run_reason"] = json!("command_succeeded");
                } else {
                    failed = true;
                    lane["run_status"] = json!("failed");
                    lane["run_reason"] =
                        json!(format!("exit_code_{}", status.code().unwrap_or(-1)));
                }
            }
            plan.value["run_status"] = json!(if failed { "failed" } else { "passed" });
            code = i32::from(failed);
        }
    }
    let rendered = serde_json::to_string_pretty(&plan.value)? + "\n";
    if let Some(report) = report {
        if let Some(parent) = report.parent().filter(|p| !p.as_os_str().is_empty()) {
            fs::create_dir_all(parent)?;
        }
        fs::write(report, &rendered)?;
    }
    if json_output {
        print!("{rendered}");
    } else {
        print!("{}", text(&plan));
    }
    Ok(code)
}
