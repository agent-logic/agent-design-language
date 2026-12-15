//! Pure merge-gate response/payload handling. No credentials or HTTP operations.
use anyhow::{ensure, Context, Result};
use serde_json::{json, Value};
use std::{collections::BTreeSet, fs, path::Path};
const REQUIRED: [&str; 2] = ["adl-ci", "adl-coverage"];
fn object(v: &Value) -> Result<&serde_json::Map<String, Value>> {
    v.as_object().context("expected a JSON object")
}
fn array<'a>(v: &'a Value, key: &str) -> Result<&'a [Value]> {
    match v.get(key) {
        None | Some(Value::Null) => Ok(&[]),
        Some(Value::Array(a)) => Ok(a),
        _ => anyhow::bail!("{key} must be an array"),
    }
}
fn text<'a>(v: &'a Value, key: &str) -> Result<Option<&'a str>> {
    match v.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(s)) => Ok(Some(s)),
        _ => anyhow::bail!("{key} must be a string"),
    }
}
fn strict(v: &Value, key: &str) -> Result<bool> {
    match v.get(key) {
        None | Some(Value::Null) => Ok(false),
        Some(Value::Bool(b)) => Ok(*b),
        _ => anyhow::bail!("{key} must be a boolean"),
    }
}
fn mode(mode: &str) -> Result<()> {
    ensure!(
        ["inspect", "apply", "rollback"].contains(&mode),
        "unknown merge gate mode"
    );
    Ok(())
}
pub fn report(
    repo: &str,
    branch: &str,
    mode_name: &str,
    payload: &Value,
    gate: &str,
) -> Result<Value> {
    mode(mode_name)?;
    object(payload)?;
    let mut contexts = BTreeSet::new();
    let observed_strict;
    let mut ruleset = None;
    if gate == "repository_ruleset" {
        for rule in array(payload, "rules")? {
            object(rule)?;
        }
        let rule = array(payload, "rules")?
            .iter()
            .find(|v| v.get("type") == Some(&json!("required_status_checks")))
            .cloned()
            .unwrap_or_else(|| json!({}));
        let parameters = rule
            .get("parameters")
            .filter(|v| !v.is_null())
            .cloned()
            .unwrap_or_else(|| json!({}));
        object(&parameters)?;
        for check in array(&parameters, "required_status_checks")? {
            object(check)?;
            if let Some(context) = text(check, "context")?.filter(|s| !s.is_empty()) {
                contexts.insert(context.to_owned());
            }
        }
        observed_strict = strict(&parameters, "strict_required_status_checks_policy")?;
        ruleset = Some(
            json!({"id":payload.get("id"),"name":payload.get("name"),"enforcement":payload.get("enforcement")}),
        );
    } else {
        ensure!(
            gate == "required_status_checks_strict",
            "unknown merge gate report source"
        );
        if payload.get("contexts").is_some_and(|v| !v.is_null()) {
            for context in array(payload, "contexts")? {
                contexts.insert(
                    context
                        .as_str()
                        .context("context must be a string")?
                        .to_owned(),
                );
            }
        } else {
            for check in array(payload, "checks")? {
                object(check)?;
                if let Some(context) = text(check, "context")?.filter(|s| !s.is_empty()) {
                    contexts.insert(context.to_owned());
                }
            }
        }
        observed_strict = strict(payload, "strict")?;
    }
    let missing = REQUIRED
        .iter()
        .filter(|c| !contexts.contains(**c))
        .copied()
        .collect::<Vec<_>>();
    let compliant = missing.is_empty()
        && if mode_name == "rollback" {
            !observed_strict
        } else {
            observed_strict
        };
    let mut v = json!({"schema":"adl.final_merge_gate.v1","repo":repo,"branch":branch,"mode":mode_name,"gate":gate,"strict":observed_strict,"required_contexts":REQUIRED,"observed_contexts":contexts,"missing_contexts":missing,"compliant":compliant});
    if mode_name == "rollback" {
        v["rollback_ready"] = json!(!observed_strict)
    }
    if let Some(ruleset) = ruleset {
        v["ruleset"] = ruleset
    }
    Ok(v)
}
pub fn urls(payload: &Value) -> Result<Vec<String>> {
    let rows = payload
        .as_array()
        .context("ruleset list must be an array")?;
    let mut out = vec![];
    for row in rows {
        if !row.is_object() || row["target"] != "branch" || row["enforcement"] != "active" {
            continue;
        }
        if let Some(href) = row
            .get("_links")
            .and_then(|v| v.get("self"))
            .and_then(|v| v.get("href"))
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
        {
            ensure!(
                !href.contains(['\r', '\n']),
                "ruleset self link contains line framing"
            );
            out.push(href.to_owned())
        }
    }
    Ok(out)
}
pub fn matches_branch(payload: &Value, branch: &str) -> Result<bool> {
    object(payload)?;
    if payload["target"] != "branch" || payload["enforcement"] != "active" {
        return Ok(false);
    }
    if let Some(conditions) = payload.get("conditions").filter(|v| !v.is_null()) {
        object(conditions)?;
    }
    let ref_name = payload
        .get("conditions")
        .and_then(|v| v.get("ref_name"))
        .filter(|v| !v.is_null())
        .cloned()
        .unwrap_or_else(|| json!({}));
    object(&ref_name)?;
    let mut candidates = vec![branch.to_owned(), format!("refs/heads/{branch}")];
    if branch == "main" {
        candidates.push("~DEFAULT_BRANCH".into())
    }
    let includes = array(&ref_name, "include")?;
    let excludes = array(&ref_name, "exclude")?;
    for v in includes.iter().chain(excludes) {
        ensure!(v.is_string(), "branch condition must be a string")
    }
    if excludes.iter().any(|v| candidates.iter().any(|c| v == c)) {
        return Ok(false);
    }
    Ok(includes.is_empty() || includes.iter().any(|v| candidates.iter().any(|c| v == c)))
}
pub fn apply_payload(payload: &Value, mode_name: &str) -> Result<Value> {
    mode(mode_name)?;
    object(payload)?;
    if let Some(conditions) = payload.get("conditions").filter(|v| !v.is_null()) {
        object(conditions)?;
    }
    let mut rules = array(payload, "rules")?.to_vec();
    // Validate every collection member before the first matching rule can end
    // mutation. Preserve other rules, but never forward malformed members.
    for rule in &rules {
        object(rule)?;
        if rule["type"] == "required_status_checks" {
            if let Some(parameters) = rule.get("parameters") {
                object(parameters)?;
                if let Some(checks) = parameters.get("required_status_checks") {
                    for check in checks
                        .as_array()
                        .context("required_status_checks must be an array")?
                    {
                        object(check)?;
                        ensure!(
                            text(check, "context")?.is_some_and(|s| !s.is_empty()),
                            "status-check context must be a nonempty string"
                        );
                    }
                }
            }
        }
    }
    let mut found = false;
    for rule in &mut rules {
        object(rule)?;
        if rule["type"] != "required_status_checks" {
            continue;
        }
        found = true;
        if rule.get("parameters").is_none() {
            rule["parameters"] = json!({})
        }
        object(&rule["parameters"])?;
        rule["parameters"]["strict_required_status_checks_policy"] = json!(mode_name != "rollback");
        if rule["parameters"].get("required_status_checks").is_none() {
            rule["parameters"]["required_status_checks"] = json!([])
        }
        let checks = rule["parameters"]["required_status_checks"]
            .as_array_mut()
            .context("required_status_checks must be an array")?;
        let mut seen = BTreeSet::new();
        for check in checks.iter() {
            if check.is_object() {
                if let Some(context) = text(check, "context")? {
                    seen.insert(context.to_owned());
                }
            }
        }
        for context in REQUIRED {
            if !seen.contains(context) {
                checks.push(json!({"context":context}))
            }
        }
        break;
    }
    if !found {
        rules.push(json!({"type":"required_status_checks","parameters":{"strict_required_status_checks_policy":mode_name!="rollback","do_not_enforce_on_create":false,"required_status_checks":[{"context":"adl-ci"},{"context":"adl-coverage"}]}}))
    }
    let conditions = payload
        .get("conditions")
        .filter(|v| !v.is_null() && v.as_object().is_none_or(|m| !m.is_empty()))
        .cloned()
        .unwrap_or_else(|| json!({"ref_name":{"include":["~DEFAULT_BRANCH"],"exclude":[]}}));
    let bypass = array(payload, "bypass_actors")?;
    Ok(
        json!({"name":text(payload,"name")?.context("ruleset name missing")?,"target":payload.get("target").unwrap_or(&json!("branch")),"enforcement":payload.get("enforcement").unwrap_or(&json!("active")),"conditions":conditions,"rules":rules,"bypass_actors":bypass}),
    )
}
pub(crate) fn ascii_json(v: &Value, pretty: bool) -> Result<String> {
    let source = if pretty {
        serde_json::to_string_pretty(v)?
    } else {
        serde_json::to_string(v)?
    };
    let mut out = String::new();
    let mut string = false;
    let mut escape = false;
    for c in source.chars() {
        if c.is_ascii() && c != '\u{7f}' {
            out.push(c)
        } else {
            let mut buffer = [0; 2];
            for unit in c.encode_utf16(&mut buffer) {
                out.push_str(&format!("\\u{unit:04x}"))
            }
        }
        if !pretty && !string && matches!(c, ',' | ':') {
            out.push(' ')
        }
        if string {
            if escape {
                escape = false
            } else if c == '\\' {
                escape = true
            } else if c == '"' {
                string = false
            }
        } else if c == '"' {
            string = true
        }
    }
    Ok(out)
}
fn read(path: &str, empty: Value) -> Result<Value> {
    let bytes = fs::read(path)?;
    if bytes.is_empty() {
        Ok(empty)
    } else {
        Ok(serde_json::from_slice(&bytes)?)
    }
}
pub fn cli(args: &[String]) -> Result<i32> {
    let action = args
        .first()
        .map(String::as_str)
        .context("missing merge-gate data action")?;
    match action {
        "urls" => {
            ensure!(args.len() == 2, "usage: final-merge-gate-data urls JSON");
            for url in urls(&read(&args[1], json!([]))?)? {
                println!("{url}")
            }
            Ok(0)
        }
        "match" => {
            ensure!(
                args.len() == 3,
                "usage: final-merge-gate-data match JSON BRANCH"
            );
            Ok(i32::from(!matches_branch(
                &read(&args[1], json!({}))?,
                &args[2],
            )?))
        }
        "payload" => {
            ensure!(
                args.len() == 4,
                "usage: final-merge-gate-data payload SOURCE OUTPUT MODE"
            );
            let out = apply_payload(&read(&args[1], json!({}))?, &args[3])?;
            fs::write(Path::new(&args[2]), ascii_json(&out, false)?)?;
            Ok(0)
        }
        "report" => {
            ensure!(
                args.len() == 7,
                "usage: final-merge-gate-data report REPO BRANCH MODE JSON JSON_FLAG GATE"
            );
            let v = report(
                &args[1],
                &args[2],
                &args[3],
                &read(&args[4], json!({}))?,
                &args[6],
            )?;
            if args[5] == "1" {
                println!("{}", ascii_json(&v, true)?)
            } else {
                let missing = v["missing_contexts"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| v.as_str().unwrap())
                    .collect::<Vec<_>>()
                    .join(",");
                println!("final_merge_gate repo={} branch={} mode={} gate={} strict={} required=adl-ci,adl-coverage missing={} compliant={}",args[1],args[2],args[3],args[6],v["strict"],if missing.is_empty(){"none"}else{&missing},v["compliant"])
            }
            Ok(if v["compliant"] == true { 0 } else { 2 })
        }
        _ => anyhow::bail!("unknown merge-gate data action"),
    }
}
