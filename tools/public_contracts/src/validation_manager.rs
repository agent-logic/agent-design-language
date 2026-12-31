//! Public validation profile planning. Routing advice never grants launch authority.
use anyhow::{ensure, Context, Result};
use serde_json::{json, Value};
use std::{collections::BTreeSet, fs, path::Path};
fn s<'a>(v: &'a Value, key: &str, default: &'a str) -> &'a str {
    v.get(key).and_then(Value::as_str).unwrap_or(default)
}
fn a(v: &Value, key: &str) -> Vec<Value> {
    v.get(key)
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}
fn get(v: &Value, key: &str, default: Value) -> Value {
    v.get(key).cloned().unwrap_or(default)
}
fn integer(v: Option<&Value>, field: &str, default: i64) -> Result<i64> {
    let Some(v) = v.filter(|v| !v.is_null()) else {
        return Ok(default);
    };
    if let Some(n) = v.as_i64() {
        return Ok(n);
    }
    if let Some(b) = v.as_bool() {
        return Ok(i64::from(b));
    }
    if let Some(n) = v.as_f64() {
        ensure!(
            n.is_finite() && n >= i64::MIN as f64 && n < i64::MAX as f64,
            "manager guardrail {field} must be an integer"
        );
        return Ok(n.trunc() as i64);
    }
    if let Some(s) = v.as_str() {
        return s
            .trim()
            .parse()
            .with_context(|| format!("manager guardrail {field} must be an integer"));
    }
    anyhow::bail!("manager guardrail {field} must be an integer")
}
pub fn load_manifest(path: &Path) -> Result<Value> {
    let m: Value = serde_json::from_slice(&fs::read(path)?)?;
    ensure!(
        m["schema_version"] == "adl.validation_lane_selector.v1",
        "validation manifest returned unsupported schema_version"
    );
    let surfaces = m["special_surfaces"]
        .as_object()
        .context("public validation manifest requires a special_surfaces object")?;
    for name in ["release_gate_review", "slow_proof_review", "rust_pr_fast"] {
        let row = surfaces
            .get(name)
            .filter(|v| v.is_object())
            .with_context(|| {
                format!("public validation manifest requires an explicit object for {name}")
            })?;
        ensure!(row["default_surface"]=="public" && (name!="rust_pr_fast" || row["planner"]=="manifest_command"),"retired private validation mode: {name}; use adl/config/validation_lane_selector.public.v1.json and product owner validation routes");
    }
    Ok(m)
}
pub fn guardrails(m: &Value, max: i64) -> Result<Value> {
    let c = &m["manager_guardrails"];
    let p = &c["pr_fast"];
    ensure!(
        m.get("manager_guardrails").is_none() || c.is_object(),
        "manager_guardrails must be an object"
    );
    ensure!(
        c.get("pr_fast").is_none() || p.is_object(),
        "manager_guardrails.pr_fast must be an object"
    );
    for (v, key) in [(c, "docs_only_forbidden_lane_ids"), (p, "blocked_modes")] {
        ensure!(
            v.get(key).is_none()
                || v[key]
                    .as_array()
                    .is_some_and(|a| a.iter().all(Value::is_string)),
            "manager guardrail {key} must be an array of strings"
        );
    }
    Ok(
        json!({"max_selected_lanes":integer(c.get("max_selected_lanes"),"max_selected_lanes",max)?,"docs_only_forbidden_lane_ids":get(c,"docs_only_forbidden_lane_ids",json!(["rust_pr_fast"])),"pr_fast":{"max_rust_surface_count":integer(p.get("max_rust_surface_count"),"pr_fast.max_rust_surface_count",4)?,"max_filter_token_count":integer(p.get("max_filter_token_count"),"pr_fast.max_filter_token_count",4)?,"max_family_token_count":integer(p.get("max_family_token_count"),"pr_fast.max_family_token_count",3)?,"blocked_modes":get(p,"blocked_modes",json!(["full","contract_only"]))}}),
    )
}
fn csv(v: &Value, key: &str) -> Vec<String> {
    s(v, key, "")
        .split(',')
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect()
}
fn behavior(id: &str, lane: &Value) -> Value {
    let role = s(lane, "proof_role", "").trim();
    let surface = s(lane, "default_surface", "").trim();
    let mode = s(lane, "mode", "").trim();
    let behavior_id = if id == "rust_pr_fast" {
        format!(
            "rust_{}_behavior",
            if mode.is_empty() { "unknown" } else { mode }
        )
    } else if !role.is_empty() {
        format!("{role}_{id}")
    } else if !surface.is_empty() {
        format!("{surface}_behavior")
    } else {
        id.into()
    };
    let mut requirements = a(lane, "requirement_ids")
        .into_iter()
        .filter(|v| v.as_str().is_some_and(|s| !s.is_empty()))
        .collect::<Vec<_>>();
    if id == "rust_pr_fast" {
        requirements.extend(csv(lane, "filter_tokens").into_iter().map(Value::String))
    }
    if requirements.is_empty() {
        requirements.push(json!(id))
    }
    let mut v = json!({"id":behavior_id,"source":"validation_lane_selector","lane_id":id,"requirement_ids":requirements,"matched_paths":a(lane,"matched_paths")});
    for k in [
        "owner",
        "default_surface",
        "proof_role",
        "resource_class",
        "determinism_posture",
        "escalation_rule",
        "risk_class",
    ] {
        v[k] = get(lane, k, json!("unknown"))
    }
    v
}
fn node(id: &str, lane: &Value, b: &Value) -> Value {
    let status = match s(lane, "status", "unknown") {
        "selected" => "runnable",
        "escalated" | "release_gate_required" => "blocked_for_escalation",
        _ => "not_selected",
    };
    let mut v = json!({"id":format!("node_{id}"),"lane_id":id,"behavior_surface":b["id"],"status":status,"command":command(lane),"depends_on":[]});
    for k in [
        "proof_role",
        "owner",
        "resource_class",
        "determinism_posture",
    ] {
        v[k] = get(lane, k, json!("unknown"))
    }
    v
}
fn command(lane: &Value) -> &str {
    lane.get("run_command")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| s(lane, "command", ""))
}
fn diagnostic(
    code: &str,
    id: &str,
    message: &str,
    paths: &[Value],
    rule: &str,
    hint: &str,
    trigger: bool,
) -> Value {
    let mut v = json!({"code":code,"severity":"error","lane_id":id,"message":message,"matched_paths":paths,"manifest_rule":rule,"remediation_hint":hint});
    if trigger {
        if let Some(p) = paths.first() {
            v["triggering_surface"] = p.clone()
        }
    }
    v
}
fn reason(
    id: &str,
    status: &str,
    message: &str,
    paths: &[Value],
    rule: &str,
    hint: &str,
    trigger: bool,
) -> Value {
    let mut v = diagnostic("", id, message, paths, rule, hint, trigger);
    let o = v.as_object_mut().unwrap();
    o.remove("code");
    o.remove("severity");
    o.remove("message");
    o.insert("status".into(), json!(status));
    o.insert("reason".into(), json!(message));
    v
}
pub fn build_profile(
    root: &Path,
    plan: &Value,
    g: &Value,
    manifest_path: &Path,
    families: &Value,
) -> Result<Value> {
    ensure!(
        families["schema_version"] == "adl.slow_proof_families.v1",
        "slow-proof families config returned unsupported schema_version"
    );
    ensure!(
        families["families"]
            .as_array()
            .context("slow-proof families config must expose a families array")?
            .is_empty(),
        "retired private slow-proof families; use product owner validation routes"
    );
    let lanes = plan["lanes"]
        .as_object()
        .context("selector lanes must be an object")?;
    let changed = a(plan, "changed_paths");
    let covered = lanes
        .values()
        .flat_map(|v| a(v, "matched_paths"))
        .filter_map(|v| v.as_str().map(str::to_owned))
        .collect::<BTreeSet<_>>();
    let uncovered = changed
        .iter()
        .filter(|p| !p.as_str().is_some_and(|p| covered.contains(p)))
        .cloned()
        .collect::<Vec<_>>();
    let selected = lanes
        .iter()
        .filter(|(_, v)| v["status"] == "selected")
        .collect::<Vec<_>>();
    let blocked = lanes
        .iter()
        .filter(|(_, v)| v["status"] == "escalated" || v["status"] == "release_gate_required")
        .collect::<Vec<_>>();
    let mut run = vec![];
    let mut behaviors = vec![];
    let mut nodes = vec![];
    let mut reasons = vec![];
    let mut diagnostics = vec![];
    for (id, lane) in &selected {
        let b = behavior(id, lane);
        nodes.push(node(id, lane, &b));
        behaviors.push(b);
        if !command(lane).is_empty() {
            run.push(json!({"lane_id":id,"command":command(lane),"reason":get(lane,"reason",json!("selector_selected_lane")),"matched_paths":a(lane,"matched_paths"),"vpp_record":lane.get("vpp_record")}))
        }
    }
    let not_run = if let Some(obligations) = plan.get("deferred_obligations") {
        obligations
            .as_object()
            .context("deferred obligations must be an object")?
            .iter()
            .map(|(k, v)| json!({"surface":k,"reason":v}))
            .collect::<Vec<_>>()
    } else {
        vec![
            json!({"surface":"full_workspace_nextest","reason":"not selected by validation profile"}),
            json!({"surface":"cargo_clippy_all_targets","reason":"reserved for broad shared changes or release gates"}),
            json!({"surface":"slow_proof","reason":"reserved for explicit proof-family selection"}),
            json!({"surface":"coverage_release_gate","reason":"reserved for coverage or release policy selection"}),
        ]
    };
    let limit = integer(g.get("max_selected_lanes"), "max_selected_lanes", 8)?;
    let mut escalation =
        !blocked.is_empty() || selected.len() as i64 > limit || !uncovered.is_empty();
    for (id, lane) in &blocked {
        let b = behavior(id, lane);
        nodes.push(node(id, lane, &b));
        behaviors.push(b);
        let rule = s(lane, "manifest_rule", "");
        let fallback = format!("lane:{}", s(lane, "lane_id", "unknown"));
        let rule = if rule.is_empty() {
            fallback.as_str()
        } else {
            rule
        };
        let paths = a(lane, "matched_paths");
        let why = s(lane, "reason", "selector_requires_escalation");
        let hint = match id.as_str() {
            "release_gate_review" => "Record a release-gate disposition before publication.",
            "slow_proof_review" => {
                "Record a slow-proof disposition before treating the change as ordinary PR proof."
            }
            "rust_pr_fast" => {
                "Split the Rust change further or route it to the appropriate broad proof lane."
            }
            _ => "Adjust the validation manifest or route the work to the correct owner lane.",
        };
        reasons.push(reason(
            id,
            s(lane, "status", "escalated"),
            why,
            &paths,
            rule,
            hint,
            true,
        ));
        diagnostics.push(diagnostic(
            &format!("{id}_requires_escalation"),
            id,
            &format!("{id} requires escalation because {why}"),
            &paths,
            rule,
            hint,
            true,
        ));
    }
    if selected.len() as i64 > limit {
        let hint="Split the change set or raise the threshold intentionally in the validation manager guardrails.";
        reasons.push(reason(
            "selected_lane_threshold",
            "escalated",
            &format!(
                "selected lane count {} exceeds limit {limit}",
                selected.len()
            ),
            &changed,
            "manager_guardrails.max_selected_lanes",
            hint,
            false,
        ));
        diagnostics.push(diagnostic(
            "selected_lane_threshold_exceeded",
            "selected_lane_threshold",
            &format!(
                "selected lane count {} exceeds configured limit {limit}",
                selected.len()
            ),
            &changed,
            "manager_guardrails.max_selected_lanes",
            hint,
            false,
        ));
    }
    if !uncovered.is_empty() {
        let rule = manifest_path
            .strip_prefix(root)
            .unwrap_or(manifest_path)
            .to_string_lossy();
        let why = "selector left changed paths without validation-lane coverage";
        let hint="Add or refine a path selector in the validation manifest so the changed surface maps to a proving lane.";
        reasons.push(reason(
            "unmapped_change_surface",
            "escalated",
            why,
            &uncovered,
            &rule,
            hint,
            false,
        ));
        diagnostics.push(diagnostic(
            "unmapped_change_surface",
            "unmapped_change_surface",
            why,
            &uncovered,
            &rule,
            hint,
            false,
        ));
    }
    if !changed.is_empty()
        && changed.iter().all(|p| {
            p.as_str()
                .is_some_and(|p| p.ends_with(".md") || p.starts_with("docs/"))
        })
    {
        let forbidden = a(g, "docs_only_forbidden_lane_ids");
        let mut ids = selected
            .iter()
            .chain(blocked.iter())
            .filter(|(id, _)| forbidden.contains(&json!(id)))
            .map(|(id, _)| id.as_str())
            .collect::<Vec<_>>();
        ids.sort();
        if !ids.is_empty() {
            escalation = true;
            let why = format!(
                "docs-only change selected forbidden lanes: {}",
                ids.join(", ")
            );
            let hint="Keep docs-only profiles mapped to docs proof only; route Rust-affecting docs through a separate non-docs issue if needed.";
            reasons.push(reason(
                "docs_only_rust_guardrail",
                "escalated",
                &why,
                &changed,
                "manager_guardrails.docs_only_forbidden_lane_ids",
                hint,
                false,
            ));
            diagnostics.push(diagnostic(
                "docs_only_rust_guardrail",
                "docs_only_rust_guardrail",
                &why,
                &changed,
                "manager_guardrails.docs_only_forbidden_lane_ids",
                hint,
                false,
            ));
        }
    }
    if let Some(rust) = lanes.get("rust_pr_fast").filter(|v| v.is_object()) {
        let p = &g["pr_fast"];
        let mode = s(rust, "mode", "").trim();
        let paths = a(rust, "matched_paths");
        if a(p, "blocked_modes").contains(&json!(mode)) {
            escalation = true;
            let msg = if mode == "contract_only" {
                "slow-proof contract-only planning cannot be run as an ordinary PR-fast profile"
            } else {
                "PR-fast planning expanded beyond the configured ordinary profile guardrails"
            };
            diagnostics.push(diagnostic(&format!("pr_fast_mode_{mode}"),"rust_pr_fast",msg,&paths,"manager_guardrails.pr_fast.blocked_modes","Use the named slow-proof or broad proof path instead of forcing ordinary PR-fast execution.",true));
        }
        let count = csv(rust, "filter_tokens").len() as i64;
        for (enabled,count,key,label,code,hint) in [
            (mode=="focused",count,"max_filter_token_count","focused filter","pr_fast_filter_threshold_exceeded","Split the change or raise the focused threshold intentionally in manager guardrails."),
            (mode=="family",count,"max_family_token_count","family filter","pr_fast_family_threshold_exceeded","Split the change or raise the family threshold intentionally in manager guardrails."),
            (true,integer(rust.get("rust_surface_count"),"rust_surface_count",0)?,"max_rust_surface_count","Rust surface","pr_fast_rust_surface_threshold_exceeded","Split the change or raise the Rust-surface threshold intentionally in manager guardrails.")]{
            let limit=integer(p.get(key),key,0)?;if enabled && count>limit{escalation=true;let rule=format!("manager_guardrails.pr_fast.{key}");reasons.push(reason("rust_pr_fast","escalated",&format!("{label} count {count} exceeds limit {limit}"),&paths,&rule,hint,true));diagnostics.push(diagnostic(code,"rust_pr_fast",&format!("{label} count {count} exceeds configured limit {limit}"),&paths,&rule,hint,true));}
        }
    }
    let status = if changed.is_empty() {
        "no_validation_needed"
    } else if escalation {
        "escalation_required"
    } else if plan["aggregate_status"] != "selected" {
        "not_runnable"
    } else {
        "ready_to_run"
    };
    let sufficient = plan["pr_publication_sufficient"].as_bool().unwrap_or(false)
        && uncovered.is_empty()
        && !escalation
        && status == "ready_to_run";
    let runtime = if !blocked.is_empty() {
        "escalated"
    } else if selected.is_empty() {
        "none"
    } else if selected.len() == 1 && selected[0].0.contains("docs") {
        "tiny"
    } else {
        "normal"
    };
    let aggregate = s(plan, "aggregate_status", "unknown");
    let profile = if lanes.is_empty() {
        "validation_none".into()
    } else if aggregate == "selected" && lanes.len() == 1 {
        format!("{}_profile", lanes.keys().next().unwrap())
    } else {
        format!("{aggregate}_{}_lane_profile", lanes.len())
    };
    Ok(
        json!({"schema_version":"adl.validation_profile.v1","selected_profile":profile,"status":status,"selector_aggregate_status":plan.get("aggregate_status"),"pr_publication_sufficient":sufficient,"changed_paths":changed,"run":run,"not_run":not_run,"deferred":[],"validation_split":{"schema_version":"adl.validation_split.v1","fast_lane":{"status":status,"selected_lanes":selected.iter().map(|(id,_)|id.as_str()).collect::<Vec<_>>(),"runnable":matches!(status,"ready_to_run"|"no_validation_needed"),"pr_publication_sufficient":sufficient,"execution_model":"local_fast_lane"},"slow_families":[],"fanout_policy":{"mode":"explicit_family_selection","missing_or_unmapped_proof":"fail_closed","release_gate_note":"Fast-lane proof does not replace required slow-proof or release-gate evidence."},"fail_closed":{"required":escalation,"reason_count":reasons.len()}},"behavior_surfaces":behaviors,"validation_dag":{"nodes":nodes,"edges":[],"compression_note":"profile validates behavior surfaces rather than enumerating every test-bearing module"},"slow_proof_families":[],"estimated_cost":{"runtime_class":runtime,"selected_lane_count":selected.len(),"blocked_lane_count":blocked.len(),"expected_test_scope":if blocked.is_empty(){"focused_or_family"}else{"requires_human_or_release_gate_decision"},"token_review_cost":if matches!(runtime,"none"|"tiny"){"low"}else{"medium"}},"escalation":{"required":escalation,"reasons":reasons},"diagnostics":diagnostics,"selector_plan":plan}),
    )
}
const NESSUS: &str = "bash adl/tools/run_nessus_remote_validation.sh";
pub fn shell_quote(s: &str) -> String {
    if !s.is_empty()
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || "_@%+=:,./-".contains(c))
    {
        s.into()
    } else {
        format!("'{}'", s.replace('\'', "'\"'\"'"))
    }
}
fn combined(p: &Value) -> String {
    a(p, "run")
        .iter()
        .map(|v| s(v, "command", "").trim())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" && ")
}
fn unsupported(p: &Value) -> Vec<String> {
    a(p, "behavior_surfaces")
        .iter()
        .map(|v| s(v, "determinism_posture", "unknown").to_owned())
        .filter(|s| !matches!(s.as_str(), "deterministic" | "evidence_bound"))
        .collect()
}
fn candidate(
    platform: &str,
    decision: &str,
    reason: &str,
    cache: &str,
    cost: &str,
    wrapper: Option<&str>,
) -> Value {
    let mut c = json!({"platform":platform,"decision":decision,"reason":reason,"cache_posture":cache,"cost_posture":cost,"launch_posture":"dry_run_only"});
    if let Some(w) = wrapper.filter(|w| !w.is_empty()) {
        c["wrapper"] = json!(w)
    }
    c
}
pub fn local_candidate(p: &Value) -> Value {
    let status = s(p, "status", "");
    let why = if !matches!(status, "ready_to_run" | "no_validation_needed") {
        Some(format!(
            "validation profile status {status} is not locally runnable"
        ))
    } else if p["escalation"]["required"] == true {
        Some("validation profile requires escalation before local routing".into())
    } else {
        None
    };
    let mut c = candidate(
        "local",
        if why.is_some() {
            "rejected"
        } else {
            "eligible"
        },
        why.as_deref().unwrap_or(
            "local platform can run the selected validation profile without cloud resources",
        ),
        "local_target_or_repo_configured",
        "no_cloud_cost",
        None,
    );
    if why.is_none() {
        let command = combined(p);
        c["command"] = json!(if command.is_empty() { "true" } else { &command })
    }
    c
}
pub fn nessus_candidate(p: &Value, override_command: Option<&str>) -> Value {
    let combined = combined(p);
    let command = override_command
        .filter(|s| !s.is_empty())
        .unwrap_or(&combined);
    let status = s(p, "status", "");
    let count = p["estimated_cost"]["selected_lane_count"]
        .as_u64()
        .unwrap_or(0);
    let runtime = s(&p["estimated_cost"], "runtime_class", "");
    let unsupported = unsupported(p);
    let why = if status != "ready_to_run" {
        Some(format!(
            "validation profile status {status} is not remote-runnable"
        ))
    } else if p["escalation"]["required"] == true {
        Some("validation profile already requires escalation".into())
    } else if count != 1 {
        Some(format!(
            "Nessus routing requires exactly 1 selected lane, observed {count}"
        ))
    } else if matches!(runtime, "none" | "tiny" | "escalated") {
        Some(format!(
            "runtime_class {runtime} is not eligible for Nessus remote execution"
        ))
    } else if !unsupported.is_empty() {
        Some("Nessus routing supports deterministic or evidence-bound lanes only".into())
    } else if command.is_empty() {
        Some("Nessus routing requires a validation command".into())
    } else {
        None
    };
    let mut c = candidate(
        "nessus",
        if why.is_some() {
            "rejected"
        } else {
            "eligible"
        },
        why.as_deref().unwrap_or(
            "single-lane non-tiny deterministic profile is eligible for Nessus remote execution",
        ),
        "remote_target_sccache_warm",
        "operator_host_no_cloud_cost",
        Some(NESSUS),
    );
    if why.as_deref() == Some("Nessus routing supports deterministic or evidence-bound lanes only")
    {
        c["caveats"] = json!([format!("unsupported_determinism={}", unsupported.join(","))])
    }
    if why.is_none() {
        c["command"] = json!(format!("{NESSUS} --command {}", shell_quote(command)))
    }
    c
}
fn executable(path: &Path) -> bool {
    if !path.is_absolute() || !path.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::metadata(path).is_ok_and(|m| m.permissions().mode() & 0o111 != 0)
    }
    #[cfg(not(unix))]
    {
        false
    }
}
pub fn spot_candidate(p: &Value, runner: Option<&Path>) -> Value {
    let valid = runner.filter(|p| executable(p));
    let wrapper = valid.map(|p| shell_quote(&p.to_string_lossy()));
    let status = s(p, "status", "");
    let runtime = s(&p["estimated_cost"], "runtime_class", "");
    let unsupported = unsupported(p);
    let command = combined(p);
    let why = if valid.is_none() {
        Some(
            "AWS Spot requires --aws-spot-owner-runner naming an absolute executable owner runner"
                .into(),
        )
    } else if status != "ready_to_run" {
        Some(format!(
            "validation profile status {status} is not remote-runnable"
        ))
    } else if p["escalation"]["required"] == true {
        Some("validation profile already requires escalation".into())
    } else if matches!(runtime, "none" | "tiny" | "escalated") {
        Some(format!(
            "runtime_class {runtime} is not cost-appropriate for AWS Spot"
        ))
    } else if !unsupported.is_empty() {
        Some("AWS Spot routing supports deterministic or evidence-bound lanes only".into())
    } else if command.is_empty() {
        Some("AWS Spot routing requires a validation command".into())
    } else {
        None
    };
    let mut c=candidate("aws_spot",if why.is_some(){"rejected"}else{"eligible"},why.as_deref().unwrap_or("non-tiny deterministic profile can use the warm-EBS AWS Spot lane when credentials and cache are available"),"warm_ebs_cache:/mnt/adl-cache","aws_spot_instance_plus_retained_ebs_storage",wrapper.as_deref());
    if why.as_deref()
        == Some("AWS Spot routing supports deterministic or evidence-bound lanes only")
    {
        c["caveats"] = json!([format!("unsupported_determinism={}", unsupported.join(","))])
    }
    if why.is_none() {
        c["command"] = json!(format!(
            "{} --command {} --instance-type m7a.2xlarge --print-command",
            wrapper.unwrap(),
            shell_quote(&command)
        ));
        c["caveats"] = json!([
            "requires Agent Logic AWS profile or GitHub OIDC role",
            "requires retained EBS cache attachment for warm-cache proof",
            "requires explicit --run outside validation-manager to launch paid resources"
        ])
    }
    c
}
pub fn routing(p: &Value, requested: &str, runner: Option<&Path>) -> Result<Value> {
    ensure!(
        ["auto", "local", "nessus", "aws_spot", "codebuild", "wuji"].contains(&requested),
        "unknown validation platform"
    );
    let mut codebuild=candidate("codebuild","rejected","CodeFriend CodeBuild source moved to agent-logic/codefriend and agent-logic/agent-logic-infrastructure; no ADL launcher is retained","not_applicable","no_launch",None);
    codebuild["launch_posture"] = json!("retired_in_adl");
    codebuild["caveats"] =
        json!(["successor cloud activation requires its separate authorization"]);
    let status = s(p, "status", "");
    let why = if !matches!(status, "ready_to_run" | "no_validation_needed") {
        format!("validation profile status {status} is not wuji-runnable")
    } else if p["escalation"]["required"] == true {
        "validation profile requires escalation before wuji routing".into()
    } else {
        "wuji is ARM and requires a separate arm64 builder image before scheduler routing can claim parity".into()
    };
    let mut wuji = candidate(
        "wuji",
        "rejected",
        &why,
        "linked_target_cache_warm_arm64",
        "operator_host_no_cloud_cost",
        None,
    );
    wuji["caveats"] = json!(["arm64_builder_image_gap", "do_not_claim_x86_64_parity"]);
    let candidates = vec![
        local_candidate(p),
        nessus_candidate(p, None),
        spot_candidate(p, runner),
        codebuild,
        wuji,
    ];
    let eligible = |i: usize| candidates[i]["decision"] == "eligible";
    let selected = if requested != "auto" {
        candidates
            .iter()
            .position(|v| v["platform"] == requested && v["decision"] == "eligible")
    } else {
        let runtime = s(&p["estimated_cost"], "runtime_class", "");
        if eligible(0) && matches!(runtime, "none" | "tiny") {
            Some(0)
        } else if a(p, "run")
            .iter()
            .any(|v| v["lane_id"] == "aws_remote_validation_tooling")
            && eligible(2)
        {
            Some(2)
        } else if p["estimated_cost"]["selected_lane_count"]
            .as_u64()
            .unwrap_or(0)
            > 1
            && eligible(3)
        {
            Some(3)
        } else {
            [1, 2, 0].into_iter().find(|i| eligible(*i))
        }
    };
    let why = if let Some(i) = selected {
        candidates[i]["reason"].clone()
    } else if requested != "auto" {
        candidates
            .iter()
            .find(|v| v["platform"] == requested)
            .unwrap()["reason"]
            .clone()
    } else {
        json!("no eligible validation platform candidate for this profile")
    };
    Ok(
        json!({"schema_version":"adl.validation_platform_routing.v1","requested_platform":requested,"decision":if selected.is_some(){"selected"}else{"rejected"},"selected_platform":selected.map(|i|candidates[i]["platform"].clone()),"reason":why,"no_launch":true,"launch_policy":"validation-manager only emits routing decisions and dry-run commands; live cloud runs require platform wrappers with explicit --run","candidates":candidates}),
    )
}
pub fn remote(p: &Value, command: &str, artifact: Option<&Path>) -> Value {
    let c = nessus_candidate(p, Some(command));
    if c["decision"] != "eligible" {
        let mut v = json!({"requested":"nessus","decision":"rejected","reason":c["reason"]});
        if let Some(caveats) = c.get("caveats") {
            v["caveats"] = caveats.clone()
        }
        return v;
    }
    let mut command = s(&c, "command", "").to_owned();
    if let Some(path) = artifact {
        command.push_str(&format!(
            " --local-artifact-dir {}",
            shell_quote(&path.to_string_lossy())
        ))
    }
    json!({"requested":"nessus","decision":"selected","reason":c["reason"],"command":command})
}
/// Text view preserves the public profile fields and dispositions.
pub fn text(p: &Value) -> String {
    use std::fmt::Write;
    fn value(v: &Value) -> String {
        match v {
            Value::String(s) => s.clone(),
            Value::Null => "None".into(),
            _ => v.to_string(),
        }
    }
    let mut out = String::from("Validation profile\n");
    for k in [
        "selected_profile",
        "status",
        "selector_aggregate_status",
        "pr_publication_sufficient",
    ] {
        writeln!(out, "  {k}={}", value(&p[k])).unwrap()
    }
    let run = a(p, "run");
    if run.is_empty() {
        out.push_str("  run: []\n")
    } else {
        out.push_str("  run:\n");
        for item in run {
            writeln!(
                out,
                "    - lane={} reason={}\n      command={}",
                value(&item["lane_id"]),
                value(&item["reason"]),
                value(&item["command"])
            )
            .unwrap()
        }
    }
    if let Some(remote) = p.get("remote_runner").filter(|v| !v.is_null()) {
        out.push_str("  remote_runner:\n");
        for k in ["requested", "decision", "reason"] {
            writeln!(out, "    {k}={}", value(&remote[k])).unwrap()
        }
        if let Some(c) = remote.get("command") {
            writeln!(out, "    command={}", value(c)).unwrap()
        }
    }
    if let Some(r) = p.get("platform_routing").filter(|v| !v.is_null()) {
        out.push_str("  platform_routing:\n");
        for k in [
            "requested_platform",
            "decision",
            "selected_platform",
            "reason",
        ] {
            writeln!(out, "    {k}={}", value(&r[k])).unwrap()
        }
        for c in a(r, "candidates") {
            writeln!(
                out,
                "    - platform={} decision={} cache={}",
                value(&c["platform"]),
                value(&c["decision"]),
                value(&c["cache_posture"])
            )
            .unwrap();
            if let Some(command) = c.get("command") {
                writeln!(out, "      command={}", value(command)).unwrap()
            }
        }
    }
    if p["escalation"]["required"] == true {
        out.push_str("  escalation:\n");
        for r in a(&p["escalation"], "reasons") {
            writeln!(
                out,
                "    - lane={} status={} reason={}",
                value(&r["lane_id"]),
                value(&r["status"]),
                value(&r["reason"])
            )
            .unwrap();
            for k in ["triggering_surface", "manifest_rule", "remediation_hint"] {
                if let Some(v) = r
                    .get(k)
                    .filter(|v| v.as_str().is_some_and(|s| !s.is_empty()))
                {
                    writeln!(out, "      {k}={}", value(v)).unwrap()
                }
            }
        }
    }
    if !a(p, "diagnostics").is_empty() {
        out.push_str("  diagnostics:\n");
        for r in a(p, "diagnostics") {
            writeln!(
                out,
                "    - code={} lane={}\n      message={}",
                value(&r["code"]),
                value(&r["lane_id"]),
                value(&r["message"])
            )
            .unwrap();
            for k in ["triggering_surface", "manifest_rule", "remediation_hint"] {
                if let Some(v) = r.get(k) {
                    writeln!(out, "      {k}={}", value(v)).unwrap()
                }
            }
        }
    }
    if !a(p, "behavior_surfaces").is_empty() {
        out.push_str("  behavior_surfaces:\n");
        for b in a(p, "behavior_surfaces") {
            writeln!(
                out,
                "    - id={} risk={} source={}",
                value(&b["id"]),
                value(&b["risk_class"]),
                value(&b["source"])
            )
            .unwrap()
        }
    }
    writeln!(
        out,
        "  estimated_cost={} lanes={}",
        value(&p["estimated_cost"]["runtime_class"]),
        value(&p["estimated_cost"]["selected_lane_count"])
    )
    .unwrap();
    out
}
fn utc_now() -> String {
    let t = time::OffsetDateTime::now_utc();
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z",
        t.year(),
        u8::from(t.month()),
        t.day(),
        t.hour(),
        t.minute(),
        t.second()
    )
}
fn write_json(path: &Path, value: &Value) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?
    }
    fs::write(path, format!("{}\n", serde_json::to_string_pretty(value)?))?;
    Ok(())
}
fn relative(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .into_owned()
}
pub fn runnable(p: &Value) -> Result<()> {
    if let Some(r) = p.get("platform_routing") {
        ensure!(
            r["decision"] == "selected",
            "refusing --run because the requested validation platform is not eligible"
        );
        ensure!(
            r["selected_platform"] == "local",
            "refusing --run because platform routing is dry-run only for non-local platforms"
        );
    }
    if let Some(r) = p.get("remote_runner") {
        ensure!(
            r["decision"] == "selected",
            "refusing --run because the requested remote runner is not eligible"
        )
    }
    ensure!(
        matches!(s(p, "status", ""), "ready_to_run" | "no_validation_needed"),
        "refusing --run for non-runnable profile"
    );
    Ok(())
}
pub fn run_profile(root: &Path, p: &mut Value, log_root: &Path, json_mode: bool) -> Result<i32> {
    use sha2::{Digest, Sha256};
    use std::{
        io::Write,
        process::{Command, Stdio},
        time::Instant,
    };
    if let Err(e) = runnable(p) {
        eprint!("{}", text(p));
        eprintln!("validation_manager: {e}");
        return Ok(1);
    }
    fs::create_dir_all(log_root)?;
    let mut packets = vec![];
    let mut failed = false;
    for (index, item) in p["run"]
        .as_array_mut()
        .context("profile run must be an array")?
        .iter_mut()
        .enumerate()
    {
        let id = s(item, "lane_id", "lane");
        let command = s(item, "command", "").to_owned();
        eprintln!("==> {id}: {command}");
        let sanitized = id
            .chars()
            .map(|c| {
                if c.is_alphanumeric() || matches!(c, '-' | '_') {
                    c
                } else {
                    '-'
                }
            })
            .collect::<String>();
        let sanitized = sanitized.trim_matches(['-', '_']);
        let sanitized = if sanitized.is_empty() {
            "lane"
        } else {
            sanitized
        };
        let stem = format!("{:02}-{sanitized}", index + 1);
        let stdout = log_root.join(format!("{stem}.stdout.log"));
        let stderr = log_root.join(format!("{stem}.stderr.log"));
        let packet_path = log_root.join(format!("{stem}.build-action-log.json"));
        let started_at = utc_now();
        let started = Instant::now();
        let result = Command::new("/bin/sh")
            .args(["-c", &command])
            .current_dir(root)
            .stdout(Stdio::from(fs::File::create(&stdout)?))
            .stderr(Stdio::from(fs::File::create(&stderr)?))
            .status()?;
        let elapsed = started.elapsed().as_millis();
        let ended_at = utc_now();
        let stdout_text = String::from_utf8_lossy(&fs::read(&stdout)?)
            .replace("\r\n", "\n")
            .replace('\r', "\n");
        let stderr_text = String::from_utf8_lossy(&fs::read(&stderr)?)
            .replace("\r\n", "\n")
            .replace('\r', "\n");
        if json_mode {
            std::io::stderr().write_all(stdout_text.as_bytes())?
        } else {
            std::io::stdout().write_all(stdout_text.as_bytes())?
        }
        std::io::stderr().write_all(stderr_text.as_bytes())?;
        #[cfg(unix)]
        let code = {
            use std::os::unix::process::ExitStatusExt;
            result
                .code()
                .unwrap_or_else(|| -result.signal().unwrap_or(1))
        };
        #[cfg(not(unix))]
        let code = result.code().unwrap_or(1);
        let status = if code == 0 { "passed" } else { "failed" };
        failed |= code != 0;
        let system = match std::env::consts::OS {
            "macos" => "Darwin",
            "linux" => "Linux",
            s => s,
        };
        let machine = Command::new("uname")
            .arg("-m")
            .output()
            .ok()
            .filter(|r| r.status.success())
            .map(|r| String::from_utf8_lossy(&r.stdout).trim().to_owned())
            .unwrap_or_else(|| std::env::consts::ARCH.into());
        let packet = json!({"schema_version":"adl.build_action_log.v1","runner":"validation_manager","lane_id":item.get("lane_id"),"reason":item.get("reason"),"command":command,"command_sha256":format!("{:x}",Sha256::digest(command.as_bytes())),"cwd":".","binary_path":"shell","cache_posture":"local_target_or_repo_configured","platform":{"system":system,"machine":machine,"collector":"native_rust"},"started_at":started_at,"ended_at":ended_at,"elapsed_ms":elapsed,"exit_code":code,"status":status,"stdout_ref":relative(root,&stdout),"stderr_ref":relative(root,&stderr),"packet_ref":relative(root,&packet_path),"redaction_status":"not_redacted_local_private_log","retention":"local_workflow_evidence"});
        write_json(&packet_path, &packet)?;
        packets.push(json!(relative(root, &packet_path)));
        item["run_status"] = json!(status);
        item["build_action_log"] = json!(relative(root, &packet_path));
    }
    let manifest = log_root.join("manifest.json");
    write_json(
        &manifest,
        &json!({"schema_version":"adl.build_action_log_manifest.v1","runner":"validation_manager","packet_count":packets.len(),"packets":packets,"created_at":utc_now()}),
    )?;
    p["build_action_logs"] = json!({"schema_version":"adl.build_action_log_manifest.v1","manifest_ref":relative(root,&manifest),"packet_count":packets.len(),"packets":packets});
    p["run_status"] = json!(if failed { "failed" } else { "passed" });
    Ok(i32::from(failed))
}
fn absolute(path: &Path) -> Result<std::path::PathBuf> {
    let path = if path.is_absolute() {
        path.to_owned()
    } else {
        std::env::current_dir()?.join(path)
    };
    if path.exists() {
        return Ok(path.canonicalize()?);
    }
    let parent = path.parent().context("path has no parent")?;
    let name = path.file_name().context("path has no name")?;
    Ok(absolute(parent)?.join(name))
}
pub fn cli(args: &[String]) -> Result<i32> {
    use std::path::PathBuf;
    let (root, args) = super::repository_context(args)?;
    let mut manifest = root.join("adl/config/validation_lane_selector.public.v1.json");
    let mut families = root.join("adl/config/slow_proof_families.public.v1.json");
    let mut changed = None;
    let mut worktree = false;
    let mut base = "origin/main".to_owned();
    let mut head = "HEAD".to_owned();
    let mut max_lanes = 8;
    let mut json_mode = false;
    let mut run = false;
    let mut report = None;
    let mut log_dir = None;
    let mut owner = None;
    let mut remote_runner = None;
    let mut remote_command = None;
    let mut artifact = None;
    let mut platform_routing = false;
    let mut platform = None;
    let mut normalized = Vec::new();
    for arg in args {
        if let Some((key, value)) = arg.split_once('=').filter(|(k, _)| k.starts_with("--")) {
            ensure!(
                ![
                    "--json",
                    "--run",
                    "--include-working-tree",
                    "--platform-routing",
                    "--help"
                ]
                .contains(&key),
                "{key} does not accept a value"
            );
            normalized.extend([key.to_owned(), value.to_owned()]);
        } else {
            normalized.push(arg.clone())
        }
    }
    let args = normalized;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--help" | "-h" => {
                println!("usage: validation-manager [--repo-root DIR] [--changed-files FILE | --include-working-tree] [--manifest JSON] [--slow-proof-families JSON] [--base REF] [--head REF] [--max-selected-lanes N] [--json] [--report-out JSON] [--run] [--build-action-log-dir DIR] [--aws-spot-owner-runner EXECUTABLE] [--remote-runner nessus --remote-command COMMAND] [--remote-artifact-dir DIR] [--platform-routing] [--validation-platform auto|local|nessus|aws_spot|codebuild|wuji]");
                return Ok(0);
            }
            "--include-working-tree" => worktree = true,
            "--json" => json_mode = true,
            "--run" => run = true,
            "--platform-routing" => platform_routing = true,
            key => {
                let value = args.get(i + 1).context("missing option value")?;
                match key {
                    "--manifest" => manifest = absolute(Path::new(value))?,
                    "--slow-proof-families" => families = PathBuf::from(value),
                    "--changed-files" => changed = Some(PathBuf::from(value)),
                    "--base" => base = value.clone(),
                    "--head" => head = value.clone(),
                    "--max-selected-lanes" => {
                        max_lanes = value
                            .parse()
                            .context("max-selected-lanes must be an integer")?
                    }
                    "--report-out" => report = Some(PathBuf::from(value)),
                    "--build-action-log-dir" => log_dir = Some(PathBuf::from(value)),
                    "--aws-spot-owner-runner" => owner = Some(PathBuf::from(value)),
                    "--remote-runner" => {
                        ensure!(value == "nessus", "unsupported remote runner: {value}");
                        remote_runner = Some(value.clone())
                    }
                    "--remote-command" => remote_command = Some(value.clone()),
                    "--remote-artifact-dir" => artifact = Some(absolute(Path::new(value))?),
                    "--validation-platform" => {
                        ensure!(
                            ["auto", "local", "nessus", "aws_spot", "codebuild", "wuji"]
                                .contains(&value.as_str()),
                            "unknown validation platform"
                        );
                        platform = Some(value.clone())
                    }
                    _ => anyhow::bail!("unknown option {key}"),
                };
                i += 1;
            }
        }
        i += 1
    }
    ensure!(
        !(changed.is_some() && worktree),
        "--changed-files and --include-working-tree are mutually exclusive"
    );
    let m = load_manifest(&manifest)?;
    let paths = if let Some(path) = changed {
        super::validation_selector::changed_file_rows(&fs::read_to_string(path)?)
    } else {
        super::validation_selector::changed_git(&root, &base, &head, worktree)?
    };
    let plan = super::validation_selector::select(&root, &manifest, &m, &paths)?.value;
    let g = guardrails(&m, max_lanes)?;
    let f: Value = serde_json::from_slice(&fs::read(&families)?)?;
    let mut profile = build_profile(&root, &plan, &g, &manifest, &f)?;
    profile["slow_proof_families_path"] = json!(families.to_string_lossy());
    if platform_routing || platform.is_some() {
        profile["platform_routing"] = routing(
            &profile,
            platform.as_deref().unwrap_or("auto"),
            owner.as_deref(),
        )?
    }
    if remote_runner.is_some() || remote_command.is_some() {
        ensure!(
            remote_runner.as_deref().is_some_and(|s| !s.is_empty())
                && remote_command.as_deref().is_some_and(|s| !s.is_empty()),
            "remote runner selection requires both --remote-runner and --remote-command"
        );
        let remote = remote(
            &profile,
            remote_command.as_deref().unwrap(),
            artifact.as_deref(),
        );
        if remote["decision"] == "selected" {
            profile["run"] = json!([{"lane_id":"nessus_remote_validation","command":remote["command"],"reason":remote["reason"],"matched_paths":profile["changed_paths"],"vpp_record":null,"local_run":profile["run"]}])
        }
        profile["remote_runner"] = remote;
    }
    let mut code = 0;
    if run {
        let log = log_dir
            .or_else(|| std::env::var_os("ADL_BUILD_ACTION_LOG_DIR").map(PathBuf::from))
            .unwrap_or_else(|| {
                root.join(".adl/logs/build-actions/validation-manager")
                    .join(format!(
                        "{}-{}",
                        utc_now().replace(['-', ':'], ""),
                        std::process::id()
                    ))
            });
        let log = if let Some(s) = log.to_str().and_then(|s| s.strip_prefix("~/")) {
            PathBuf::from(std::env::var_os("HOME").context("HOME unavailable for log expansion")?)
                .join(s)
        } else {
            log
        };
        code = run_profile(&root, &mut profile, &absolute(&log)?, json_mode)?
    }
    if let Some(report) = report {
        write_json(&report, &profile)?
    }
    if json_mode {
        println!("{}", serde_json::to_string_pretty(&profile)?)
    } else {
        print!("{}", text(&profile))
    }
    Ok(code)
}
