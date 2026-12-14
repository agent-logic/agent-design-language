//! Read-only declaration/surface inventory. Lexical markers are not executed cases.
use anyhow::{bail, ensure, Context, Result};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
    process::Command,
};
fn rules() -> Result<Value> {
    Ok(serde_json::from_str(include_str!(
        "validation_inventory_rules.json"
    ))?)
}
fn array<'a>(v: &'a Value, key: &str) -> Result<&'a Vec<Value>> {
    v.get(key)
        .and_then(Value::as_array)
        .with_context(|| format!("invalid array:{key}"))
}
fn text<'a>(v: &'a Value, key: &str) -> Result<&'a str> {
    v.get(key)
        .and_then(Value::as_str)
        .with_context(|| format!("invalid string:{key}"))
}
fn read(root: &Path, path: &str) -> Result<String> {
    let selected = fs::canonicalize(root.join(path))?;
    ensure!(
        selected.starts_with(fs::canonicalize(root)?),
        "source path escapes repository"
    );
    Ok(fs::read_to_string(selected)?
        .replace("\r\n", "\n")
        .replace('\r', "\n"))
}
pub fn git_files(root: &Path) -> Result<Vec<String>> {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["ls-files", "-z"])
        .output()?;
    ensure!(out.status.success(), "git ls-files failed");
    let mut files = out
        .stdout
        .split(|b| *b == 0)
        .filter(|s| !s.is_empty())
        .map(|v| Ok(std::str::from_utf8(v)?.to_owned()))
        .collect::<Result<Vec<_>>>()?;
    files.sort();
    Ok(files)
}
pub fn load_manifest(path: &Path) -> Result<Value> {
    let v: Value = serde_json::from_slice(&fs::read(path)?)?;
    ensure!(
        v["schema_version"] == "adl.validation_lane_selector.v1",
        "unsupported schema_version"
    );
    if let Some(overrides) = v.get("ownership_overrides") {
        for row in overrides
            .as_array()
            .context("ownership_overrides must be an array")?
        {
            let object = row
                .as_object()
                .context("invalid explicit ownership override")?;
            ensure!(
                object.len() == 2
                    && object.contains_key("owner")
                    && object.contains_key("paths")
                    && !text(row, "owner")?.is_empty()
                    && !array(row, "paths")?.is_empty()
                    && array(row, "paths")?
                        .iter()
                        .all(|p| p.as_str().is_some_and(|s| !s.is_empty())),
                "invalid explicit ownership override"
            );
        }
    }
    Ok(v)
}
pub fn load_features(path: &Path) -> Result<Value> {
    let cargo: toml::Value = toml::from_str(&fs::read_to_string(path)?)?;
    let mut result = serde_json::Map::new();
    if let Some(features) = cargo.get("features") {
        for (name, value) in features.as_table().context("invalid features table")? {
            let mut members = if let Some(values) = value.as_array() {
                values
                    .iter()
                    .map(|v| {
                        v.as_str()
                            .map(str::to_owned)
                            .context("invalid feature member")
                    })
                    .collect::<Result<Vec<_>>>()?
            } else {
                Vec::new()
            };
            members.sort();
            result.insert(name.clone(), json!(members));
        }
    }
    Ok(Value::Object(result))
}
#[derive(Default)]
struct Globs {
    compiled: BTreeMap<String, regex::Regex>,
}
impl Globs {
    fn matches(&mut self, path: &str, patterns: &[Value]) -> Result<bool> {
        let mut matched = false;
        for pattern in patterns {
            let pattern = pattern.as_str().context("glob must be text")?;
            if !self.compiled.contains_key(pattern) {
                self.compiled.insert(
                    pattern.into(),
                    super::validation_selector::compile_selector(pattern)?,
                );
            }
            matched |= path == pattern || self.compiled[pattern].is_match(path);
        }
        Ok(matched)
    }
}
pub fn classify_owner(path: &str, packages: &[Value]) -> Option<String> {
    let owner = if packages
        .iter()
        .skip(1)
        .any(|p| path.starts_with(&format!("{}/", p.as_str().unwrap_or(""))))
    {
        "adl"
    } else if ["adl/Cargo.toml", "adl/Cargo.lock"].contains(&path) {
        "runtime"
    } else if path.starts_with("docs/") || path.ends_with(".md") {
        "docs"
    } else if path.starts_with(".github/workflows/") || path.starts_with("adl/src/bin/adl_issue") {
        "github"
    } else if path.starts_with("adl/src/bin/adl_pr_")
        || [
            "adl/src/bin/csdlc.rs",
            "adl/src/bin/adl_csdlc.rs",
            "adl/src/bin/adl_prompt_template.rs",
            "adl/src/bin/adl_validate_structured_prompt.rs",
            "adl/src/bin/adl_lint_prompt_spec.rs",
        ]
        .contains(&path)
    {
        "csdlc"
    } else if path.starts_with("adl/src/runtime_v2/") || path.starts_with("adl/src/bin/adl_runtime")
    {
        "runtime"
    } else if path.starts_with("adl/src/provider") || path.starts_with("adl/src/bin/adl_provider") {
        "provider"
    } else if path.starts_with("adl/src/review") || path.starts_with("adl/src/bin/adl_review") {
        "review"
    } else if path.starts_with("adl/src/bin/") {
        "tools"
    } else if path.starts_with("adl/src/cli/pr_cmd") || path == "adl/tools/pr.sh" {
        "csdlc"
    } else if path.starts_with("adl/src/cli/") || path.starts_with("adl/tools/") {
        "tools"
    } else if path.starts_with("adl/src/") || path.starts_with("adl/tests/") {
        "runtime"
    } else {
        return None;
    };
    Some(owner.into())
}
fn owner(path: &str, manifest: &Value, rules: &Value, globs: &mut Globs) -> Result<Option<String>> {
    if let Some(overrides) = manifest.get("ownership_overrides") {
        for row in overrides.as_array().context("invalid overrides")? {
            if globs.matches(path, array(row, "paths")?)? {
                return Ok(Some(text(row, "owner")?.into()));
            }
        }
    }
    Ok(classify_owner(path, array(rules, "public_package_roots")?))
}
fn category(path: &str, rules: &Value) -> Result<Option<&'static str>> {
    if !path.ends_with(".rs") {
        return Ok(None);
    }
    for root in array(rules, "public_package_roots")? {
        let root = root.as_str().context("invalid package root")?;
        for (suffix, category) in [
            ("src/bin/", "rust_bin_tests"),
            ("tests/", "rust_integration_tests"),
            ("src/", "rust_lib_unit_tests"),
        ] {
            if path.starts_with(&format!("{root}/{suffix}")) {
                return Ok(Some(category));
            }
        }
    }
    Ok(None)
}
fn resource(lane: &str) -> Option<&'static str> {
    match lane {
        "docs" => Some("tiny"),
        "cli_workflow" | "contract_schema_card" | "fast_unit" => Some("normal"),
        "integration_worktree" | "release_gate" => Some("expensive"),
        "provider_live" => Some("external"),
        _ => None,
    }
}
// These fixed lexical patterns came from Python: whitespace includes U+001C–1F,
// and a word character is a Unicode letter/number or underscore, not a mark.
fn lexical_pattern(pattern: &str) -> Result<regex::Regex> {
    let body = pattern
        .strip_suffix(r"\b")
        .context("missing lexical end boundary")?;
    Ok(regex::RegexBuilder::new(&format!(
        "{}(?P<lexical_end>[^\\p{{L}}\\p{{N}}_]|$)",
        body.replace(r"\s", r"[\s\x1c-\x1f]")
    ))
    .multi_line(true)
    .build()?)
}
fn lexical_count(pattern: &regex::Regex, source: &str) -> usize {
    let mut offset = 0;
    let mut count = 0;
    while let Some(captures) = pattern.captures_at(source, offset) {
        count += 1;
        // The boundary participates in matching, so a greedy prefix can choose
        // an earlier valid fence. Leave its delimiter for the next marker.
        offset = captures
            .name("lexical_end")
            .expect("fixed boundary")
            .start();
    }
    count
}
fn rust_inventory(
    root: &Path,
    files: &[String],
    manifest: &Value,
    rules: &Value,
    globs: &mut Globs,
) -> Result<Value> {
    let test = lexical_pattern(text(rules, "test_attribute")?)?;
    let docs = lexical_pattern(text(rules, "doc_fence")?)?;
    let mut categories: BTreeMap<&str, (Vec<String>, usize, usize)> = [
        "rust_lib_unit_tests",
        "rust_bin_tests",
        "rust_integration_tests",
    ]
    .into_iter()
    .map(|k| (k, (vec![], 0, 0)))
    .collect();
    let mut doc_paths = Vec::new();
    let mut owners = BTreeMap::<String, usize>::new();
    for path in files {
        let Some(kind) = category(path, rules)? else {
            continue;
        };
        let text = read(root, path)?;
        let tests = lexical_count(&test, &text);
        let doc = lexical_count(&docs, &text);
        if tests == 0 && doc == 0 {
            continue;
        }
        let row = categories.get_mut(kind).unwrap();
        row.0.push(path.clone());
        row.1 += tests;
        row.2 += doc;
        if let Some(owner) = owner(path, manifest, rules, globs)? {
            *owners.entry(owner).or_default() += 1;
        }
        if doc > 0 {
            doc_paths.push(path.clone());
        }
    }
    let mut result = serde_json::Map::new();
    let mut candidates = BTreeSet::new();
    let mut doc_count = 0;
    for (kind, (paths, tests, docs)) in categories {
        candidates.extend(paths.clone());
        doc_count += docs;
        result.insert(kind.into(),json!({"file_count":paths.len(),"test_entry_count":tests,"doc_test_block_count":docs,"sample_paths":paths.iter().take(12).collect::<Vec<_>>()}));
    }
    doc_paths.sort();
    result.insert("rust_doc_tests".into(),json!({"file_count":doc_paths.len(),"doc_test_block_count":doc_count,"sample_paths":doc_paths.iter().take(12).collect::<Vec<_>>()}));
    result.insert("owner_summary".into(), json!(owners));
    result.insert("candidate_paths".into(), json!(candidates));
    Ok(Value::Object(result))
}
fn record(
    path: &str,
    kind: &str,
    lane: Option<&str>,
    owner: Option<String>,
    resource: Option<&str>,
    role: &str,
    mut features: Vec<String>,
    mut families: Vec<String>,
) -> Value {
    features.sort();
    families.sort();
    json!({"path":path,"surface_kind":kind,"lane_class":lane,"owner":owner,"resource_class":resource,"proof_role":role,"feature_requirements":features,"slow_proof_families":families})
}
fn module_families(
    root: &Path,
    families: &BTreeMap<String, String>,
    rules: &Value,
) -> Result<BTreeMap<String, Vec<String>>> {
    let mut result = BTreeMap::new();
    if families.is_empty() {
        return Ok(result);
    }
    ensure!(root.join("adl/src/runtime_v2/tests.rs").is_file(),"Historical Runtime source inventory is unavailable after #1223; use the public inventory configuration or the Runtime owner inventory.");
    let module = regex::Regex::new(text(rules, "runtime_module")?)?;
    let mut cfg = String::new();
    for raw in read(root, "adl/src/runtime_v2/tests.rs")?.lines() {
        let line = raw.trim();
        if line.starts_with("#[cfg(") {
            cfg = line.into();
            continue;
        }
        if let Some(c) = module.captures(line) {
            let matches = families
                .iter()
                .filter(|(_, feature)| cfg.contains(feature.as_str()))
                .map(|(id, _)| id.clone())
                .collect::<Vec<_>>();
            if !matches.is_empty() {
                result.insert(c[1].into(), matches);
            }
            cfg.clear();
        } else if !line.is_empty() && !line.starts_with("#[") {
            cfg.clear();
        }
    }
    Ok(result)
}
fn memberships(
    root: &Path,
    path: &str,
    families: &BTreeMap<String, String>,
    modules: &BTreeMap<String, Vec<String>>,
) -> Result<Vec<String>> {
    if [
        "adl/Cargo.toml",
        "adl/config/slow_proof_families.v0.91.6.json",
        "adl/tools/run_slow_proof_family.sh",
        "adl/tools/test_slow_proof_lane_contract.sh",
        ".github/workflows/ci.yaml",
    ]
    .contains(&path)
    {
        return Ok(families.keys().cloned().collect());
    }
    if !path.starts_with("adl/src/runtime_v2/tests") {
        return Ok(vec![]);
    }
    let body = read(root, path)?;
    let mut result = families
        .iter()
        .filter(|(_, feature)| body.contains(feature.as_str()))
        .map(|(id, _)| id.clone())
        .collect::<BTreeSet<_>>();
    if let Some(module) = Path::new(path)
        .file_stem()
        .and_then(|v| v.to_str())
        .and_then(|m| modules.get(m))
    {
        result.extend(module.iter().cloned());
    }
    Ok(result.into_iter().collect())
}
fn surfaces(
    root: &Path,
    files: &[String],
    manifest: &Value,
    rust_paths: &[Value],
    families: &[Value],
    rules: &Value,
    globs: &mut Globs,
) -> Result<Vec<Value>> {
    let mut records = Vec::new();
    let mut known = BTreeSet::new();
    let mut feature_map = BTreeMap::new();
    for family in families {
        ensure!(family.is_object(), "invalid slow-proof family");
        if let (Some(id), Some(feature)) = (
            family.get("id").and_then(Value::as_str),
            family.get("feature").and_then(Value::as_str),
        ) {
            feature_map.insert(id.into(), feature.into());
        }
    }
    let modules = module_families(root, &feature_map, rules)?;
    if let Some(lanes) = manifest.get("lanes") {
        for lane in lanes.as_array().context("invalid lanes")? {
            let class = text(lane, "lane_class")?;
            for path in files {
                if globs.matches(path, array(lane, "path_hints")?)? {
                    records.push(record(
                        path,
                        "manifest_surface",
                        Some(class),
                        owner(path, manifest, rules, globs)?,
                        resource(class),
                        "ordinary_pr",
                        vec![],
                        vec![],
                    ));
                    known.insert(path.clone());
                }
            }
        }
    }
    let empty = vec![];
    let rust_hints = manifest
        .get("rust_path_hints")
        .map(|v| v.as_array().context("invalid Rust hints"))
        .transpose()?
        .unwrap_or(&empty);
    for path in rust_paths {
        let path = path.as_str().context("invalid Rust path")?;
        if globs.matches(path, rust_hints)? {
            records.push(record(
                path,
                "rust_validation_surface",
                Some("fast_unit"),
                owner(path, manifest, rules, globs)?,
                Some("normal"),
                "ordinary_pr",
                vec![],
                vec![],
            ));
            known.insert(path.into());
        }
    }
    for path in files {
        if !path.starts_with("adl/tools/") || known.contains(path) {
            continue;
        }
        let name = Path::new(path)
            .file_name()
            .and_then(|n| n.to_str())
            .context("invalid source path")?;
        if name.starts_with("demo_") && (path.ends_with(".sh") || path.ends_with(".py")) {
            records.push(record(
                path,
                "demo_proof_surface",
                Some("integration_worktree"),
                owner(path, manifest, rules, globs)?,
                Some("expensive"),
                "integration_demo",
                vec![],
                vec![],
            ));
        }
        for (extension, kind, tokens) in [
            (
                ".sh",
                "shell_validator",
                vec![
                    "validation",
                    "coverage",
                    "proof",
                    "lane",
                    "benchmark",
                    "family",
                ],
            ),
            (
                ".py",
                "python_validator",
                vec!["validation", "coverage", "proof", "benchmark", "family"],
            ),
        ] {
            if path.ends_with(extension)
                && (["test_", "check_", "validate_"]
                    .iter()
                    .any(|p| name.starts_with(p))
                    || name.starts_with("run_") && tokens.iter().any(|token| name.contains(token)))
            {
                records.push(record(
                    path,
                    kind,
                    None,
                    owner(path, manifest, rules, globs)?,
                    Some("normal"),
                    "ordinary_pr",
                    vec![],
                    vec![],
                ));
            }
        }
    }
    let mut release = manifest
        .get("release_gate_hints")
        .map(|v| v.as_array().cloned().context("invalid release hints"))
        .transpose()?
        .unwrap_or_default();
    release.extend(array(rules, "release_gate_extra_patterns")?.clone());
    for path in files {
        if globs.matches(path, array(rules, "slow_proof_patterns")?)? {
            let memberships = memberships(root, path, &feature_map, &modules)?;
            let mut features = vec!["slow-proof-tests".into()];
            features.extend(
                memberships
                    .iter()
                    .filter_map(|id| feature_map.get(id).cloned()),
            );
            records.push(record(
                path,
                "slow_proof_surface",
                Some("release_gate"),
                owner(path, manifest, rules, globs)?,
                Some("expensive"),
                "slow_proof",
                features,
                memberships,
            ));
        }
        if globs.matches(path, array(rules, "coverage_only_patterns")?)? {
            records.push(record(
                path,
                "coverage_only_surface",
                Some("release_gate"),
                owner(path, manifest, rules, globs)?,
                Some("expensive"),
                "coverage_only",
                vec![],
                vec![],
            ));
        }
        if globs.matches(path, &release)? {
            records.push(record(
                path,
                "release_gate_surface",
                Some("release_gate"),
                owner(path, manifest, rules, globs)?,
                Some("expensive"),
                "release_gate",
                if path == "adl/Cargo.toml" {
                    vec!["slow-proof-tests".into()]
                } else {
                    vec![]
                },
                vec![],
            ));
        }
    }
    let mut unique = BTreeMap::new();
    for row in records {
        unique.insert(
            (
                text(&row, "path")?.to_owned(),
                text(&row, "surface_kind")?.to_owned(),
                row["lane_class"].as_str().map(str::to_owned),
                text(&row, "proof_role")?.to_owned(),
            ),
            row,
        );
    }
    Ok(unique.into_values().collect())
}
pub fn build(
    root: &Path,
    files: &[String],
    manifest: &Value,
    features: &Value,
    manifest_path: &Path,
    families_path: &Path,
) -> Result<Value> {
    let rules = rules()?;
    let family_data: Value = serde_json::from_slice(&fs::read(families_path)?)?;
    ensure!(
        family_data["schema_version"] == "adl.slow_proof_families.v1",
        "unsupported slow-proof schema_version"
    );
    let families = array(&family_data, "families")?;
    let mut globs = Globs::default();
    let mut rust = rust_inventory(root, files, manifest, &rules, &mut globs)?;
    let rust_paths = array(&rust, "candidate_paths")?.clone();
    let records = surfaces(
        root,
        files,
        manifest,
        &rust_paths,
        families,
        &rules,
        &mut globs,
    )?;
    let known = records
        .iter()
        .map(|r| text(r, "path").map(str::to_owned))
        .collect::<Result<BTreeSet<_>>>()?;
    let mut candidates = rust_paths
        .iter()
        .map(|v| {
            v.as_str()
                .map(str::to_owned)
                .context("invalid Rust candidate")
        })
        .collect::<Result<BTreeSet<_>>>()?;
    for path in files {
        let name = Path::new(path)
            .file_name()
            .and_then(|n| n.to_str())
            .context("invalid path")?;
        if path.starts_with(".github/workflows/")
            || path.starts_with("adl/tools/")
                && (path.ends_with(".sh") || path.ends_with(".py"))
                && (["test_", "check_", "validate_", "demo_"]
                    .iter()
                    .any(|prefix| name.starts_with(prefix))
                    || name.starts_with("run_")
                        && [
                            "validation",
                            "coverage",
                            "proof",
                            "lane",
                            "benchmark",
                            "family",
                        ]
                        .iter()
                        .any(|token| name.contains(token)))
        {
            candidates.insert(path.clone());
        }
    }
    let mut remediation = BTreeMap::new();
    for path in candidates.difference(&known) {
        remediation.insert((path.clone(),"unmatched".to_owned()),json!({"path":path,"classification_status":"unmatched","missing_fields":["lane_class","owner","resource_class"],"surface_kind":"unmatched_candidate"}));
    }
    let mut summaries: BTreeMap<&str, BTreeMap<String, usize>> = [
        "lane_class",
        "owner",
        "resource_class",
        "proof_role",
        "surface_kind",
    ]
    .into_iter()
    .map(|key| (key, BTreeMap::new()))
    .collect();
    for row in &records {
        let missing = ["lane_class", "owner", "resource_class"]
            .into_iter()
            .filter(|field| row[*field].is_null())
            .collect::<Vec<_>>();
        if !missing.is_empty() {
            remediation.insert((text(row,"path")?.to_owned(),"partial".to_owned()),json!({"path":row["path"],"classification_status":"partial","missing_fields":missing,"surface_kind":row["surface_kind"]}));
        }
        for (field, values) in &mut summaries {
            if let Some(value) = row[*field].as_str().filter(|s| !s.is_empty()) {
                *values.entry(value.into()).or_default() += 1;
            }
        }
    }
    let mut interesting = serde_json::Map::new();
    for (name, members) in features.as_object().context("invalid feature inventory")? {
        if ["slow-proof", "proof", "coverage"]
            .iter()
            .any(|token| name.contains(token))
        {
            interesting.insert(name.clone(),json!({"member_count":members.as_array().context("invalid feature members")?.len(),"members":members}));
        }
    }
    let display = |path: &Path| {
        path.strip_prefix(root)
            .unwrap_or(path)
            .to_string_lossy()
            .into_owned()
    };
    rust.as_object_mut().unwrap().remove("candidate_paths");
    let mut result = json!({"schema_version":"adl.validation_inventory.v1","repo_root":".","repo_name":root.file_name().and_then(|n|n.to_str()).context("invalid repository name")?,"manifest_path":display(manifest_path),"slow_proof_families_path":display(families_path),"tracked_file_count":files.len(),"rust":rust,"surface_summary":{"by_surface_kind":summaries["surface_kind"],"by_lane_class":summaries["lane_class"],"by_owner":summaries["owner"],"by_resource_class":summaries["resource_class"],"by_proof_role":summaries["proof_role"]},"feature_inventory":interesting,"slow_proof_family_inventory":families.iter().map(|f|json!({"id":f["id"],"feature":f["feature"],"sample_tests":f.get("sample_tests").cloned().unwrap_or(json!([]))})).collect::<Vec<_>>(),"all_surface_records":records,"unknown_or_unclassified_surfaces":remediation.into_values().collect::<Vec<_>>()});
    for (field, kind) in [
        ("shell_validators", "shell_validator"),
        ("python_validators", "python_validator"),
        ("demo_proof_surfaces", "demo_proof_surface"),
        ("slow_proof_surfaces", "slow_proof_surface"),
        ("coverage_only_surfaces", "coverage_only_surface"),
        ("release_gate_surfaces", "release_gate_surface"),
        ("manifest_backed_surfaces", "manifest_surface"),
    ] {
        result[field] = json!(records
            .iter()
            .filter(|r| r["surface_kind"] == kind)
            .collect::<Vec<_>>());
    }
    Ok(result)
}
pub fn markdown(inventory: &Value) -> Result<String> {
    let mut lines = vec![
        "# Validation Inventory".into(),
        "".into(),
        "## Rust test-bearing surfaces".into(),
        "".into(),
        "| Category | Files | Test entries | Doc-test blocks |".into(),
        "| --- | ---: | ---: | ---: |".into(),
    ];
    for (label, key) in [
        ("Rust lib unit tests", "rust_lib_unit_tests"),
        ("Rust bin tests", "rust_bin_tests"),
        ("Rust integration tests", "rust_integration_tests"),
        ("Rust doc tests", "rust_doc_tests"),
    ] {
        let row = &inventory["rust"][key];
        lines.push(format!(
            "| {label} | {} | {} | {} |",
            row["file_count"],
            row.get("test_entry_count").unwrap_or(&json!(0)),
            row.get("doc_test_block_count").unwrap_or(&json!(0))
        ));
    }
    lines.extend(["".into(), "## Surface summaries".into(), "".into()]);
    for (heading, key) in [
        ("Lane class", "by_lane_class"),
        ("Owner", "by_owner"),
        ("Resource class", "by_resource_class"),
        ("Proof role", "by_proof_role"),
        ("Surface kind", "by_surface_kind"),
    ] {
        lines.extend([format!("### {heading}"), "".into()]);
        let values = inventory["surface_summary"][key]
            .as_object()
            .context("invalid summary")?;
        if values.is_empty() {
            lines.push("- none".into());
        } else {
            for (key, count) in values {
                lines.push(format!("- `{key}`: {count}"));
            }
        }
        lines.push("".into());
    }
    lines.extend(["## Feature expansions".into(), "".into()]);
    let features = inventory["feature_inventory"]
        .as_object()
        .context("invalid feature inventory")?;
    if features.is_empty() {
        lines.push("- none".into());
    } else {
        for (name, details) in features {
            let members = array(details, "members")?
                .iter()
                .map(|v| v.as_str().context("invalid feature member"))
                .collect::<Result<Vec<_>>>()?;
            lines.push(format!(
                "- `{name}`: members={} ({})",
                details["member_count"],
                if members.is_empty() {
                    "none".into()
                } else {
                    members.join(", ")
                }
            ));
        }
    }
    lines.push("".into());
    lines.extend(["## Slow-proof families".into(), "".into()]);
    let families = array(inventory, "slow_proof_family_inventory")?;
    if families.is_empty() {
        lines.push("- none".into());
    } else {
        for family in families {
            let samples = array(family, "sample_tests")?
                .iter()
                .map(|v| v.as_str().context("invalid sample"))
                .collect::<Result<Vec<_>>>()?;
            lines.push(format!(
                "- `{}` feature=`{}` samples={}",
                text(family, "id")?,
                text(family, "feature")?,
                if samples.is_empty() {
                    "none".into()
                } else {
                    samples.join(", ")
                }
            ));
        }
    }
    lines.push("".into());
    let display = |value: &Value| {
        value
            .as_str()
            .filter(|s| !s.is_empty())
            .unwrap_or("unknown")
            .to_owned()
    };
    for (heading, key, with_count) in [
        ("Shell validators", "shell_validators", true),
        ("Python validators", "python_validators", true),
        ("Demo proof surfaces", "demo_proof_surfaces", true),
        ("Slow-proof surfaces", "slow_proof_surfaces", false),
        ("Coverage-only surfaces", "coverage_only_surfaces", false),
        ("Release-gate surfaces", "release_gate_surfaces", false),
    ] {
        lines.extend([format!("## {heading}"), "".into()]);
        let records = array(inventory, key)?;
        if records.is_empty() {
            lines.push("- none".into());
        } else {
            if with_count {
                lines.push(format!("- count: {}", records.len()));
            }
            for row in records.iter().take(20) {
                let mut line = format!(
                    "- `{}` owner={} lane={} resource={}",
                    text(row, "path")?,
                    display(&row["owner"]),
                    display(&row["lane_class"]),
                    display(&row["resource_class"])
                );
                if with_count {
                    let families = array(row, "slow_proof_families")?
                        .iter()
                        .map(|v| v.as_str().context("invalid family"))
                        .collect::<Result<Vec<_>>>()?;
                    line += &format!(
                        " families={}",
                        if families.is_empty() {
                            "none".into()
                        } else {
                            families.join(",")
                        }
                    );
                }
                lines.push(line);
            }
        }
        lines.push("".into());
    }
    lines.extend(["## Unknown or unclassified surfaces".into(), "".into()]);
    let unknown = array(inventory, "unknown_or_unclassified_surfaces")?;
    if unknown.is_empty() {
        lines.push("- none".into());
    } else {
        for row in unknown.iter().take(40) {
            let missing = array(row, "missing_fields")?
                .iter()
                .map(|v| v.as_str().context("invalid missing field"))
                .collect::<Result<Vec<_>>>()?;
            lines.push(format!(
                "- `{}` status={} missing={}",
                text(row, "path")?,
                text(row, "classification_status")?,
                missing.join(",")
            ));
        }
    }
    lines.push("".into());
    Ok(lines.join("\n"))
}
pub fn cli(args: &[String]) -> Result<()> {
    let root = crate::root().canonicalize()?;
    let mut manifest = root.join("adl/config/validation_lane_selector.public.v1.json");
    let mut families = root.join("adl/config/slow_proof_families.public.v1.json");
    let mut format = "both".to_owned();
    let mut json_out = None;
    let mut markdown_out = None;
    let args: Vec<String> = args
        .iter()
        .flat_map(|a| match a.split_once('=') {
            Some((key, value)) if key.starts_with("--") => vec![key.into(), value.into()],
            _ => vec![a.clone()],
        })
        .collect();
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--help" || args[i] == "-h" {
            println!("usage: validation-inventory [--format json|markdown|both] [--manifest JSON] [--slow-proof-families JSON] [--json-out JSON] [--markdown-out MARKDOWN]");
            return Ok(());
        }
        let value = args.get(i + 1).context("missing option value")?;
        match args[i].as_str() {
            "--format" => format = value.clone(),
            "--manifest" => manifest = value.into(),
            "--slow-proof-families" => families = value.into(),
            "--json-out" => json_out = Some(std::path::PathBuf::from(value)),
            "--markdown-out" => markdown_out = Some(std::path::PathBuf::from(value)),
            _ => bail!("unknown option"),
        };
        i += 2;
    }
    ensure!(
        ["json", "markdown", "both"].contains(&format.as_str()),
        "unsupported format"
    );
    let inventory = build(
        &root,
        &git_files(&root)?,
        &load_manifest(&manifest)?,
        &load_features(&root.join("adl/Cargo.toml"))?,
        &manifest,
        &families,
    )?;
    let json = serde_json::to_string_pretty(&inventory)?;
    let markdown = markdown(&inventory)?;
    for (path, content) in [
        (json_out, json.clone() + "\n"),
        (markdown_out, markdown.clone() + "\n"),
    ] {
        if let Some(path) = path {
            if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
                fs::create_dir_all(parent)?;
            }
            fs::write(path, content)?;
        }
    }
    match format.as_str() {
        "json" => println!("{json}"),
        "markdown" => println!("{markdown}"),
        _ => println!("{json}\n\n{markdown}"),
    };
    Ok(())
}
