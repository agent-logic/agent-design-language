//! Staged remote summary encoding; not remote execution or platform acceptance.
use anyhow::{ensure, Context, Result};
use serde_json::{json, Value};
use std::{fs, path::Path};

fn join_posix(root: &str, name: &str) -> String {
    if root.is_empty() {
        name.into()
    } else if root.ends_with('/') {
        format!("{root}{name}")
    } else {
        format!("{root}/{name}")
    }
}
fn normalized_posix(root: &str, name: &str) -> String {
    let raw = join_posix(root, name);
    let prefix = if raw.starts_with("//") && !raw.starts_with("///") {
        "//"
    } else if raw.starts_with('/') {
        "/"
    } else {
        ""
    };
    format!(
        "{prefix}{}",
        raw.split('/')
            .filter(|p| !p.is_empty() && *p != ".")
            .collect::<Vec<_>>()
            .join("/")
    )
}
fn redact(value: Value) -> Value {
    match value {
        Value::String(text) => Value::String(crate::nessus_lane_data::redact_string(text)),
        Value::Array(items) => Value::Array(items.into_iter().map(redact).collect()),
        Value::Object(items) => Value::Object(
            items
                .into_iter()
                .map(|(key, value)| (key, redact(value)))
                .collect(),
        ),
        other => other,
    }
}
pub fn summary(fields: &[String], stats: Option<&[u8]>) -> Result<Value> {
    let [run_id, status, exit_code, started_at, finished_at, elapsed_seconds, repo_url, git_ref, resolved_commit, command, remote_root, run_root, repo_dir, target_dir, sccache_dir, builder_image, builder_runtime, resolved_builder_runtime, builder_pull_policy, builder_image_local_present, builder_image_pull_attempted, apt_sources_list, apt_kubernetes_list, failure_class, cleanup_attempted, cleanup_complete] =
        fields
    else {
        anyhow::bail!("remote summary requires exactly 26 fields");
    };
    let mut cache = json!({"target_dir":target_dir,"sccache_dir":sccache_dir,"sccache_stats_log":normalized_posix(run_root, "sccache-stats.log")});
    if let Some(stats) = stats {
        let text = String::from_utf8_lossy(stats);
        for line in text.split([
            '\n', '\r', '\u{b}', '\u{c}', '\u{1c}', '\u{1d}', '\u{1e}', '\u{85}', '\u{2028}',
            '\u{2029}',
        ]) {
            let normalized = line
                .split(|c: char| c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c))
                .filter(|p| !p.is_empty())
                .collect::<Vec<_>>()
                .join(" ");
            // Preserve the retained parser's prefix precedence: the first case
            // also consumes "Compile requests executed". This is not a count fix.
            let key = if normalized.starts_with("Compile requests ") {
                Some("compile_requests")
            } else if normalized.starts_with("Compile requests executed ") {
                Some("compile_requests_executed")
            } else if normalized.starts_with("Cache hits ")
                && !normalized.starts_with("Cache hits rate ")
            {
                Some("cache_hits")
            } else if normalized.starts_with("Cache misses ")
                && !normalized.starts_with("Cache misses (")
            {
                Some("cache_misses")
            } else {
                None
            };
            if let Some(key) = key {
                cache[key] = json!(normalized
                    .split(' ')
                    .next_back()
                    .expect("nonempty normalized statistic"));
            }
        }
    }
    let mut logs = serde_json::Map::new();
    for (key, filename) in [
        ("host_facts", "host-facts.log"),
        ("rustc_version", "rustc-version.log"),
        ("cargo_version", "cargo-version.log"),
        ("sccache_version", "sccache-version.log"),
        ("apt_update", "apt-update.log"),
        ("git_fetch", "git-fetch.log"),
        ("git_checkout", "git-checkout.log"),
        ("command", "command.log"),
        ("sccache_stats", "sccache-stats.log"),
        ("windows_identity", "windows-identity.txt"),
        ("wsl_identity", "wsl-identity.txt"),
    ] {
        logs.insert(key.into(), json!(join_posix(run_root, filename)));
    }
    Ok(redact(json!({
        "schema_version":"adl.remote_validation_run.v1","runner":"nessus",
        "run_id":run_id,"status":status,"exit_code":exit_code.trim().parse::<i64>().context("summary exit code must be an integer")?,
        "failure_class":failure_class,"cleanup":{"attempted":cleanup_attempted=="true","complete":cleanup_complete=="true","detail":if cleanup_complete=="true" {None} else {Some("remote command termination was not observed")}},
        "started_at":started_at,"finished_at":finished_at,"elapsed_seconds":elapsed_seconds.trim().parse::<i64>().context("summary elapsed seconds must be an integer")?,
        "repo_url":repo_url,"git_ref":git_ref,"resolved_commit":resolved_commit,"command":command,
        "remote_root":remote_root,"run_root":run_root,"repo_dir":repo_dir,"target_dir":target_dir,"sccache_dir":sccache_dir,
        "builder_image":builder_image,"builder_runtime":builder_runtime,"resolved_builder_runtime":resolved_builder_runtime,
        "builder_pull_policy":builder_pull_policy,"builder_image_local_present":builder_image_local_present=="true",
        "builder_image_pull_attempted":builder_image_pull_attempted=="true","cache_status":cache,
        "apt_sources_list":apt_sources_list,"apt_kubernetes_list":apt_kubernetes_list,"logs":logs
    })))
}
pub fn write_summary(path: &Path, fields: &[String]) -> Result<()> {
    ensure!(
        fields.len() == 26,
        "remote summary requires exactly 26 fields"
    );
    let stats_path = Path::new(&fields[11]).join("sccache-stats.log");
    let stats = if stats_path.exists() {
        Some(fs::read(stats_path)?)
    } else {
        None
    };
    let value = summary(fields, stats.as_deref())?;
    let mut bytes = serde_json::to_vec_pretty(&value)?;
    bytes.push(b'\n');
    fs::write(path, bytes)?;
    Ok(())
}
