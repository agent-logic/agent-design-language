//! Pure bounded PR-stack planning; no GitHub, Git writes, rebase, or merge.
use anyhow::{ensure, Context, Result};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::PathBuf,
};
fn issue(node: &Value) -> Result<Option<i64>> {
    match node.get("issue_number") {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Number(n)) => Ok(Some(n.as_i64().context("integer issue required")?)),
        Some(Value::String(s)) => Ok(Some(s.parse()?)),
        _ => anyhow::bail!("integer issue required"),
    }
}
fn shown(value: &Value) -> String {
    if value.is_null() {
        "None".into()
    } else if let Some(s) = value.as_str() {
        s.into()
    } else {
        value.to_string()
    }
}
fn cycle(graph: &BTreeMap<i64, Vec<i64>>) -> bool {
    let mut visited = BTreeSet::new();
    for start in graph.keys() {
        let mut active = BTreeSet::new();
        let mut stack = vec![(*start, false)];
        while let Some((node, exit)) = stack.pop() {
            if exit {
                active.remove(&node);
                visited.insert(node);
                continue;
            }
            if active.contains(&node) {
                return true;
            }
            if visited.contains(&node) {
                continue;
            }
            active.insert(node);
            stack.push((node, true));
            for dep in graph.get(&node).into_iter().flatten().rev() {
                if graph.contains_key(dep) {
                    stack.push((*dep, false));
                }
            }
        }
    }
    false
}
pub fn analyze(payload: &Value, path: &str) -> Result<Value> {
    ensure!(payload.is_object(), "stack packet must be an object");
    let empty = Vec::new();
    let nodes = match payload.get("nodes") {
        None => &empty,
        Some(v) => v.as_array().context("nodes must be an array")?,
    };
    let mut known = BTreeSet::new();
    for node in nodes {
        ensure!(node.is_object(), "stack node must be an object");
        for key in ["base_ref", "expected_base_ref"] {
            if let Some(value) = node.get(key) {
                ensure!(
                    value.is_null() || value.is_string(),
                    "base reference must be a string"
                );
            }
        }
        if let Some(i) = issue(node)? {
            known.insert(i);
        }
    }
    let mut findings = Vec::new();
    let mut edges = Vec::new();
    let mut actions = Vec::new();
    let mut graph = BTreeMap::new();
    for node in nodes {
        let id = issue(node)?;
        let id_json = json!(id);
        let id_label = id.map(|v| v.to_string()).unwrap_or_else(|| "None".into());
        let deps = node
            .get("depends_on")
            .map(|v| v.as_array().context("dependencies must be an array"))
            .transpose()?
            .cloned()
            .unwrap_or_default();
        ensure!(
            deps.iter().all(|d| d.as_i64().is_some()),
            "dependency identities must be integers; implicit Python coercion is not admitted"
        );
        if let Some(i) = id {
            graph.insert(i, deps.iter().map(|d| d.as_i64().unwrap()).collect());
        }
        for dep in deps {
            let exists = dep.as_i64().is_some_and(|d| known.contains(&d));
            edges.push(json!({"from_issue":id_json,"to_issue":dep,"edge_type":"requires","confidence":if exists{"high"}else{"medium"}}));
            if !exists {
                let dep = shown(&dep);
                findings.push(json!({"severity":"warning","area":"dependency_order","message":format!("Issue {id_label} depends on missing issue {dep}"),"evidence":{"summary":"Dependency is listed but no matching node exists in the stack packet.","files":[path],"refs":[format!("#{id_label}"),format!("#{dep}")]},"can_auto_fix":false}));
            }
        }
        let base = node.get("base_ref").and_then(Value::as_str).unwrap_or("");
        let expected = node
            .get("expected_base_ref")
            .and_then(Value::as_str)
            .unwrap_or("");
        if !base.is_empty() && !expected.is_empty() && base != expected {
            findings.push(json!({"severity":"blocking","area":"base_alignment","message":format!("Issue {id_label} base '{base}' does not match expected base '{expected}'"),"evidence":{"summary":"PR base drift would make merge order or review diff misleading.","files":[path],"refs":[node.get("branch").unwrap_or(&Value::Null),format!("PR {}",shown(&node["pr_number"]))]},"can_auto_fix":false}));
            actions.push(json!({"type":"plan","issue_number":id_json,"action":"retarget_or_rebase_base","command":null,"rationale":"Base alignment needs operator-confirmed stack maintenance.","safe":false,"preconditions":["operator confirms expected stack parent","working tree is clean"]}));
        }
    }
    let cycle_detected = cycle(&graph);
    if cycle_detected {
        findings.push(json!({"severity":"blocking","area":"stack_topology","message":"Dependency cycle detected in stack packet","evidence":{"summary":"A stack cycle prevents a deterministic merge order.","files":[path],"refs":[]},"can_auto_fix":false}));
    }
    let status = if findings.iter().any(|f| f["severity"] == "blocking") {
        "blocked"
    } else if findings.is_empty() {
        "clean"
    } else {
        "findings"
    };
    Ok(
        json!({"schema_version":"pr_stack_manager.analysis.v1","status":status,"target":payload.get("target").unwrap_or(&json!({})),"dependency_graph":{"root_issue":payload.get("root_issue").unwrap_or(&Value::Null),"nodes":nodes,"edges":edges,"cycle_detected":cycle_detected},"findings":findings,"planned_actions":actions,"validation_performed":["native pr-stack"],"handoff_state":{"ready_for_editor":!findings.is_empty(),"ready_for_execution":status=="clean","ready_for_follow_on_implementation":!actions.is_empty()}}),
    )
}
#[derive(Debug)]
pub struct Usage(pub String);
impl std::fmt::Display for Usage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "usage: pr-stack PAYLOAD [--out JSON]: {}", self.0)
    }
}
impl std::error::Error for Usage {}
pub fn cli(args: &[String]) -> Result<bool> {
    let args: Vec<String> = args
        .iter()
        .flat_map(|s| match s.split_once('=') {
            Some(("--out", value)) => vec!["--out".into(), value.into()],
            _ => vec![s.clone()],
        })
        .collect();
    let mut path = None;
    let mut out = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--help" | "-h" => {
                println!("usage: pr-stack PAYLOAD [--out JSON]");
                return Ok(true);
            }
            "--out" => {
                if i + 1 >= args.len() || args[i + 1].starts_with('-') {
                    return Err(Usage("missing output path".into()).into());
                }
                out = Some(PathBuf::from(&args[i + 1]));
                i += 2;
            }
            value => {
                if value.starts_with('-') || path.is_some() {
                    return Err(Usage("unexpected argument".into()).into());
                }
                path = Some(value.to_owned());
                i += 1;
            }
        }
    }
    let path = path.ok_or_else(|| Usage("payload required".into()))?;
    let payload = serde_json::from_slice(&fs::read(&path)?)?;
    let value = analyze(&payload, &path)?;
    let rendered = serde_json::to_string_pretty(&value)? + "\n";
    if let Some(out) = out {
        if let Some(parent) = out.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }
        fs::write(out, rendered)?;
    } else {
        print!("{rendered}");
    }
    Ok(value["status"] != "blocked")
}
