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
fn redact(value: Value, keep_basename: bool) -> Value {
    match value {
        Value::String(text) => Value::String(crate::nessus_lane_data::redact_string_with_paths(
            text,
            keep_basename,
        )),
        Value::Array(items) => Value::Array(
            items
                .into_iter()
                .map(|v| redact(v, keep_basename))
                .collect(),
        ),
        Value::Object(items) => Value::Object(
            items
                .into_iter()
                .map(|(key, value)| (key, redact(value, keep_basename)))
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
    Ok(redact(
        json!({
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
        }),
        true,
    ))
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
    let mut value = summary(fields, stats.as_deref())?;
    value.sort_all_objects();
    fs::write(
        path,
        format!("{}\n", crate::merge_gate_data::ascii_json(&value, true)?),
    )?;
    Ok(())
}

pub fn transport_failure(fields: &[String]) -> Result<Value> {
    let [run_id, exit_code, command, executor, host, ssh_user, remote_root, remote_summary_path, remote_run_root, repo_url, git_ref] =
        fields
    else {
        anyhow::bail!("transport failure summary requires exactly 11 fields");
    };
    let mut logs = serde_json::Map::new();
    for key in [
        "host_facts",
        "rustc_version",
        "cargo_version",
        "sccache_version",
        "apt_update",
        "git_fetch",
        "git_checkout",
        "command",
        "sccache_stats",
        "windows_identity",
        "wsl_identity",
    ] {
        logs.insert(key.into(), json!("not_available"));
    }
    let target = format!("{remote_root}/cache/target");
    let cache = format!("{remote_root}/cache/sccache");
    Ok(redact(
        json!({
            "schema_version":"adl.remote_validation_run.v1","runner":"nessus","run_id":run_id,
            "status":"failed","exit_code":exit_code.parse::<i64>().context("transport exit code must be an integer")?,
            "failure_class":"provider_availability","cleanup":{"attempted":false,"complete":false,"detail":"transport failed before remote process cleanup could be observed"},
            "command":command,"repo_url":repo_url,"git_ref":git_ref,"resolved_commit":"unknown",
            "remote_root":remote_root,"run_root":remote_run_root,"repo_dir":format!("{remote_root}/agent-design-language"),
            "target_dir":target,"sccache_dir":cache,"started_at":"unknown","finished_at":"unknown","elapsed_seconds":0,
            "transport_failure":{"executor":executor,"host":host,"ssh_user":ssh_user,"summary_fetch_failed":true,"expected_remote_summary_path":remote_summary_path},
            "logs":logs,"cache_status":{"target_dir":target,"sccache_dir":cache,"sccache_stats_log":"not_available"},
            "apt_sources_list":"unknown","apt_kubernetes_list":"unknown"
        }),
        false,
    ))
}
pub fn write_transport_failure(path: &Path, fields: &[String]) -> Result<()> {
    let value = transport_failure(fields)?;
    let text = crate::merge_gate_data::ascii_json(&value, true)?;
    fs::write(path, format!("{text}\n"))?;
    Ok(())
}
