//! Native reviewer-facing staleness checks; never milestone acceptance.
use anyhow::{ensure, Result};
use regex::Regex;
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};
fn result(ok: bool, message: String, failures: &mut usize) {
    println!(
        "{} repo-quality-staleness {message}",
        if ok { "PASS" } else { "FAIL" }
    );
    if !ok {
        *failures += 1;
    }
}
fn read(p: &Path) -> Result<String> {
    Ok(fs::read_to_string(p)?)
}
fn links(s: &str) -> Result<Vec<String>> {
    Ok(Regex::new(r"\[[^\]]+\]\(([^)]+)\)")?
        .captures_iter(s)
        .map(|c| c[1].to_owned())
        .collect())
}
fn section(s: &str) -> String {
    let mut active = false;
    let mut lines = Vec::new();
    for line in s.lines() {
        if line == "## Document Map" {
            active = true;
            continue;
        }
        if active && line.starts_with("## ") {
            break;
        }
        if active {
            lines.push(line);
        }
    }
    lines.join("\n")
}
#[derive(Debug)]
pub struct Usage(pub String);
impl std::fmt::Display for Usage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f,"usage: repo-quality-staleness [--repo-root PATH] --milestone VALUE [--mode planned|active|release]: {}",self.0)
    }
}
impl std::error::Error for Usage {}
pub fn cli(args: &[String]) -> Result<bool> {
    if args.iter().any(|s| s == "--help" || s == "-h") {
        println!("usage: repo-quality-staleness [--repo-root PATH] --milestone VALUE [--mode planned|active|release]\nCheck reviewer-facing repository and milestone surfaces and tracked junk.");
        return Ok(true);
    }
    let args: Vec<String> = args
        .iter()
        .flat_map(|s| match s.split_once('=') {
            Some((key, value)) if key.starts_with("--") => vec![key.to_owned(), value.to_owned()],
            _ => vec![s.clone()],
        })
        .collect();
    let mut root = super::root();
    let mut milestone = None;
    let mut mode = "active".to_owned();
    let mut i = 0;
    while i < args.len() {
        if i + 1 >= args.len() || args[i + 1].starts_with("--") {
            return Err(Usage("missing option value".into()).into());
        }
        match args[i].as_str() {
            "--repo-root" => root = PathBuf::from(&args[i + 1]),
            "--milestone" => milestone = Some(args[i + 1].clone()),
            "--mode" => mode = args[i + 1].clone(),
            _ => return Err(Usage("unknown option".into()).into()),
        }
        i += 2;
    }
    if !["planned", "active", "release"].contains(&mode.as_str()) {
        return Err(Usage("invalid mode".into()).into());
    }
    let milestone = milestone.ok_or_else(|| Usage("--milestone required".into()))?;
    root = root.canonicalize()?;
    let dir = root.join("docs/milestones").join(&milestone);
    let readme = root.join("README.md");
    let changelog = root.join("CHANGELOG.md");
    let mr = dir.join("README.md");
    let plan = dir.join(format!("RELEASE_PLAN_{milestone}.md"));
    let notes = dir.join(format!("RELEASE_NOTES_{milestone}.md"));
    let checklist = dir.join(format!("MILESTONE_CHECKLIST_{milestone}.md"));
    let index = dir.join(format!("FEATURE_DOCS_{milestone}.md"));
    let features = dir.join("features/README.md");
    let mut failures = 0;
    for (path, label) in [
        (&readme, "root README"),
        (&changelog, "CHANGELOG"),
        (&dir, "milestone directory"),
        (&mr, "milestone README"),
        (&plan, "milestone release plan"),
        (&notes, "milestone release notes"),
        (&checklist, "milestone checklist"),
        (&features, "milestone feature directory index"),
    ] {
        result(
            path.exists(),
            format!("{label} exists: {}", path.display()),
            &mut failures,
        );
    }
    if index.exists() {
        result(
            true,
            format!("milestone feature index exists: {}", index.display()),
            &mut failures,
        );
    } else {
        result(
            true,
            format!(
                "milestone uses feature directory index: {}",
                features.display()
            ),
            &mut failures,
        );
    }
    if failures > 0 {
        return Ok(false);
    }
    if mode == "planned" {
        for message in [format!("root README active milestone line deferred until activation: {milestone}"),format!("root README current milestone link deferred until activation: docs/milestones/{milestone}/README.md"),format!("CHANGELOG current milestone heading deferred until activation: ## {milestone} (")]{println!("DEFER repo-quality-staleness {message}");}
    } else {
        for (path, needle, label) in [
            (
                &readme,
                format!("- Active milestone: {milestone}"),
                "root README active milestone line",
            ),
            (
                &readme,
                format!("docs/milestones/{milestone}/README.md"),
                "root README current milestone link",
            ),
            (
                &changelog,
                format!("## {milestone} ("),
                "CHANGELOG current milestone heading",
            ),
        ] {
            result(
                read(path)?.contains(&needle),
                format!("{label} in {}: {needle}", path.display()),
                &mut failures,
            );
        }
    }
    for path in [
        &mr,
        &plan,
        &notes,
        &checklist,
        if index.exists() { &index } else { &features },
    ] {
        result(
            read(path)?.contains(&milestone),
            format!(
                "milestone marker in {}: {milestone} or `{milestone}`",
                path.display()
            ),
            &mut failures,
        );
    }
    let map = section(&read(&mr)?);
    let mut required = vec![
        format!("RELEASE_PLAN_{milestone}.md"),
        format!("RELEASE_NOTES_{milestone}.md"),
        format!("MILESTONE_CHECKLIST_{milestone}.md"),
        "features/README.md".into(),
    ];
    if index.exists() {
        required.push(format!("FEATURE_DOCS_{milestone}.md"));
    }
    for name in required {
        result(
            map.contains(&name),
            format!("document-map link present: {name}"),
            &mut failures,
        );
    }
    for link in links(&map)? {
        result(
            dir.join(&link).exists(),
            format!("document-map target exists: {link}"),
            &mut failures,
        );
    }
    let mut feature_links: Vec<_> = links(&read(&features)?)?
        .into_iter()
        .filter(|l| l.ends_with(".md"))
        .collect();
    feature_links.sort();
    if index.exists() {
        let mut expected: Vec<_> = Regex::new(r"\(\s*(features/[^)]+\.md)\s*\)")?
            .captures_iter(&read(&index)?)
            .map(|c| c[1].to_owned())
            .collect();
        expected.sort();
        expected.dedup();
        let mut a: Vec<_> = expected
            .iter()
            .map(|s| Path::new(s).file_name().unwrap().to_owned())
            .collect();
        let mut b: Vec<_> = feature_links
            .iter()
            .map(|s| Path::new(s).file_name().unwrap().to_owned())
            .collect();
        a.sort();
        b.sort();
        result(
            a == b,
            "feature index and feature directory links match".into(),
            &mut failures,
        );
        for link in expected {
            result(
                dir.join(&link).exists(),
                format!("feature doc exists: {link}"),
                &mut failures,
            );
        }
    } else {
        for link in feature_links {
            result(
                features.parent().unwrap().join(&link).exists(),
                format!("feature doc exists: features/{link}"),
                &mut failures,
            );
        }
    }
    let output = Command::new("git")
        .arg("-C")
        .arg(&root)
        .args(["ls-files", "-z"])
        .output()?;
    ensure!(output.status.success(), "tracked file enumeration failed");
    let text = String::from_utf8(output.stdout)?;
    let junk: Vec<_> = text
        .split('\0')
        .filter(|s| !s.is_empty())
        .filter(|s| {
            s.split('/').any(|p| p == "__pycache__")
                || s.ends_with(".pyc")
                || s.ends_with(".pyo")
                || s.rsplit('/').next() == Some(".DS_Store")
        })
        .collect();
    result(
        junk.is_empty(),
        "tracked junk absent (__pycache__/.pyc/.pyo/.DS_Store)".into(),
        &mut failures,
    );
    for path in junk {
        println!("DETAIL tracked-junk {path}");
    }
    if failures > 0 {
        eprintln!("repo-quality-staleness summary: FAIL");
        Ok(false)
    } else {
        println!(
            "repo-quality-staleness summary: PASS milestone={milestone} mode={mode}{}",
            if mode == "planned" { " deferred=3" } else { "" }
        );
        Ok(true)
    }
}
