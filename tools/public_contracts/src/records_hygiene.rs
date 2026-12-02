//! Bounded analysis only: never edits cards or grants lifecycle authority.
use anyhow::Result;
use regex::Regex;
use serde_json::{json, Value};
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
};
fn discover(path: &Path, files: &mut BTreeSet<PathBuf>) -> Result<()> {
    if path.is_file() {
        files.insert(path.to_owned());
    } else if path.is_dir() {
        for entry in fs::read_dir(path)? {
            let entry = entry?;
            let p = entry.path();
            let t = entry.file_type()?;
            if t.is_dir() {
                discover(&p, files)?;
            } else if p.extension().is_some_and(|x| x == "md") && p.is_file() {
                files.insert(p);
            }
        }
    }
    Ok(())
}
fn relative(path: &Path, root: Option<&Path>) -> String {
    if let Some(root) = root {
        if let (Ok(p), Ok(r)) = (path.canonicalize(), root.canonicalize()) {
            if let Ok(p) = p.strip_prefix(r) {
                return p.to_string_lossy().replace('\\', "/");
            }
        }
    }
    path.to_string_lossy().replace('\\', "/")
}
fn finding(severity: &str, area: &str, message: String, evidence: String, path: &str) -> Value {
    json!({"severity":severity,"area":area,"message":message,"evidence":evidence,"files":[path],"can_auto_fix":false})
}
pub fn analyze(paths: &[PathBuf], root: Option<&Path>) -> Result<Value> {
    let integration = Regex::new(r"(?m)^- Integration state:\s*(\S+)\s*$")?;
    let status = Regex::new(r"(?m)^Status:\s*([A-Z_]+)\s*$")?;
    let placeholder = Regex::new(r"\b(?:TODO|TBD)\b|<[^>\n]+>|\bN/A\b")?;
    let allowed = ["worktree_only", "pr_open", "merged", "closed_no_pr"];
    let mut files = BTreeSet::new();
    for path in paths {
        discover(path, &mut files)?;
    }
    let mut findings = Vec::new();
    let mut scanned = Vec::new();
    for file in files {
        let text = fs::read_to_string(&file)?;
        let path = relative(&file, root);
        scanned.push(path.clone());
        for capture in integration.captures_iter(&text) {
            let state = &capture[1];
            if !allowed.contains(&state) {
                findings.push(finding(
                    "blocking",
                    "integration_truth",
                    format!("Invalid integration state '{state}'"),
                    "Allowed values: closed_no_pr, merged, pr_open, worktree_only".into(),
                    &path,
                ));
            }
        }
        if let (Some(s), Some(i)) = (status.captures(&text), integration.captures(&text)) {
            if ["NOT_STARTED", "IN_PROGRESS"].contains(&&s[1])
                && ["pr_open", "merged", "closed_no_pr"].contains(&&i[1])
            {
                findings.push(finding("warning","status_drift",format!("Lifecycle status '{}' conflicts with integration state '{}'",&s[1],&i[1]),"A post-run or integrated record should not retain a pre-run status without explanation.".into(),&path));
            }
        }
        for (n, line) in text.lines().enumerate() {
            if placeholder.is_match(line) {
                findings.push(finding(
                    "warning",
                    "placeholder_drift",
                    "Placeholder-like text remains in a lifecycle record".into(),
                    format!("line {}: {}", n + 1, line.trim()),
                    &path,
                ));
            }
        }
    }
    let blocking = findings
        .iter()
        .filter(|v| v["severity"] == "blocking")
        .count();
    let warning = findings
        .iter()
        .filter(|v| v["severity"] == "warning")
        .count();
    Ok(
        json!({"schema_version":"records_hygiene.analysis.v1","status":if blocking>0{"blocked"}else if findings.is_empty(){"clean"}else{"findings"},"scanned_files":scanned,"counts":{"files":scanned.len(),"findings":findings.len(),"blocking":blocking,"warning":warning},"findings":findings,"safe_repairs_applied":[],"validation_performed":["native records-hygiene"],"handoff_state":{"ready_for_editor":!findings.is_empty(),"ready_for_execution":blocking==0,"ready_for_follow_on_implementation":blocking>0}}),
    )
}
#[derive(Debug)]
pub struct Usage(pub String);
impl std::fmt::Display for Usage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "usage: records-hygiene PATH... [--repo-root ROOT] [--out JSON]: {}",
            self.0
        )
    }
}
impl std::error::Error for Usage {}
pub fn cli(args: &[String]) -> Result<bool> {
    let args: Vec<String> = args
        .iter()
        .flat_map(|s| match s.split_once('=') {
            Some((key, value)) if key.starts_with("--") => vec![key.to_owned(), value.to_owned()],
            _ => vec![s.clone()],
        })
        .collect();
    let mut paths = Vec::new();
    let mut root = None;
    let mut out = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--repo-root" | "--out" => {
                if i + 1 >= args.len() || args[i + 1].starts_with("--") {
                    return Err(Usage("missing option value".into()).into());
                }
                if args[i] == "--repo-root" {
                    root = Some(PathBuf::from(&args[i + 1]));
                } else {
                    out = Some(PathBuf::from(&args[i + 1]));
                }
                i += 2;
            }
            "--help" | "-h" => {
                println!("usage: records-hygiene PATH... [--repo-root ROOT] [--out JSON]");
                return Ok(true);
            }
            value => {
                if value.starts_with('-') {
                    return Err(Usage("unknown option".into()).into());
                }
                paths.push(PathBuf::from(value));
                i += 1;
            }
        }
    }
    if paths.is_empty() {
        return Err(Usage("record paths required".into()).into());
    }
    let value = analyze(&paths, root.as_deref())?;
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
