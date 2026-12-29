//! Local portable Nessus metadata only; never submits or resumes remote work.
use anyhow::{ensure, Context, Result};
use serde_json::{json, Value};
use std::{
    fs,
    io::Read,
    path::{Component, Path},
};

fn read_json(path: &Path) -> Result<Value> {
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}

pub(crate) fn ascii_compact(value: &Value, sorted: bool) -> Result<String> {
    let mut value = value.clone();
    if sorted {
        value.sort_all_objects();
    }
    let mut output = String::new();
    for c in serde_json::to_string(&value)?.chars() {
        if c.is_ascii() && c != '\u{7f}' {
            output.push(c);
        } else {
            for unit in c.encode_utf16(&mut [0; 2]) {
                output.push_str(&format!("\\u{unit:04x}"));
            }
        }
    }
    Ok(output)
}

fn redact(value: Value) -> Value {
    match value {
        Value::String(s) => {
            Value::String(crate::nessus_lane_data::redact_string_with_paths(s, false))
        }
        Value::Array(items) => Value::Array(items.into_iter().map(redact).collect()),
        Value::Object(items) => {
            Value::Object(items.into_iter().map(|(k, v)| (k, redact(v))).collect())
        }
        other => other,
    }
}

/// The controller owns this private workspace exclusively. The directory lock
/// excludes cooperating metadata writers; hostile same-UID writers are outside
/// this local-file contract. Resolve the caller-selected root once.
#[cfg(unix)]
fn owned_root(root: &Path) -> Result<(std::path::PathBuf, fs::File)> {
    use std::os::unix::fs::MetadataExt;
    ensure!(
        !fs::symlink_metadata(root)?.file_type().is_symlink(),
        "portable artifact root must not be a symlink"
    );
    let canonical = root.canonicalize()?;
    let directory = fs::File::open(&canonical)?;
    let metadata = directory.metadata()?;
    // SAFETY: geteuid has no arguments, memory access or state mutation.
    let uid = unsafe { libc::geteuid() };
    ensure!(
        metadata.is_dir() && metadata.uid() == uid && metadata.mode() & 0o077 == 0,
        "portable artifact root must be current-user-owned and private"
    );
    directory
        .try_lock()
        .context("portable artifact root is already owned")?;
    Ok((canonical, directory))
}

#[cfg(not(unix))]
fn owned_root(_root: &Path) -> Result<(std::path::PathBuf, fs::File)> {
    anyhow::bail!("portable Nessus artifact ownership requires Unix");
}

pub fn write_artifact(request: &Path, summary: &Path, root: &Path) -> Result<()> {
    let request = read_json(request)?;
    let summary = redact(read_json(summary)?);
    let paths = request
        .pointer("/artifact_policy/paths")
        .and_then(Value::as_array)
        .context("portable artifact paths must be an array")?;
    for relative in paths {
        let relative = relative
            .as_str()
            .context("portable artifact path must be a string")?;
        ensure!(
            !relative.is_empty()
                && !relative.contains('\\')
                && Path::new(relative)
                    .components()
                    .all(|c| matches!(c, Component::Normal(_))),
            "portable artifact path must be contained"
        );
    }
    let (root, _ownership) = owned_root(root)?;
    for (index, relative) in paths.iter().enumerate() {
        let mut destination = root.clone();
        for part in Path::new(relative.as_str().unwrap()).components() {
            destination.push(part.as_os_str());
            if let Ok(metadata) = fs::symlink_metadata(&destination) {
                ensure!(
                    !metadata.file_type().is_symlink(),
                    "portable artifact path must not contain symlinks"
                );
            }
        }
        let parent = destination
            .parent()
            .context("portable artifact parent missing")?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            fs::DirBuilder::new()
                .recursive(true)
                .mode(0o700)
                .create(parent)?;
        }
        #[cfg(not(unix))]
        fs::create_dir_all(parent)?;
        if index == 0 {
            use std::io::Write;
            let mut options = fs::OpenOptions::new();
            options.write(true).create_new(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.mode(0o600);
            }
            let mut output = options.open(destination)?;
            writeln!(output, "{}", ascii_compact(&summary, true)?)?;
        }
    }
    Ok(())
}

fn sensitive(text: &str) -> bool {
    // Share the retained Python-compatible Unicode boundary handling with the
    // redactor. A BEGIN marker alone is sensitive even without an END marker.
    static PRIVATE_BEGIN: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(r"-----BEGIN [A-Z ]*PRIVATE KEY-----").expect("static key marker")
    });
    crate::nessus_lane_data::redact_string_with_paths(text.to_owned(), false) != text
        || PRIVATE_BEGIN.is_match(text)
}

pub fn write_execution(path: &Path, fields: &[String]) -> Result<()> {
    write_execution_inner(path, fields, false)
}
/// Preserve a receipt after a known nonzero log-fetch result. Partial bytes are
/// never decoded or accepted as completed logs; redaction and fallback are false.
pub fn write_execution_after_log_fetch_failure(path: &Path, fields: &[String]) -> Result<()> {
    write_execution_inner(path, fields, true)
}
fn write_execution_inner(path: &Path, fields: &[String], failed_log_fetch: bool) -> Result<()> {
    let [request, revision, started, finished, exit_code, fetched, executor, summary, archive] =
        fields
    else {
        anyhow::bail!("portable execution requires exactly nine fields");
    };
    let request = read_json(Path::new(request))?;
    let summary = read_json(Path::new(summary))?;
    let exit_code: i64 = exit_code
        .parse()
        .context("portable exit code must be an integer")?;
    ensure!(
        !failed_log_fetch || exit_code != 0,
        "failed log fetch receipt requires an already failed run"
    );
    let outcome = if exit_code == 0 && fetched == "true" {
        "passed"
    } else if exit_code == 130 || summary["failure_class"] == "cancelled" {
        "cancelled"
    } else if exit_code == 124 || summary["failure_class"] == "timeout" {
        "timed_out"
    } else if ["provider_availability", "authentication", "capacity"]
        .iter()
        .any(|c| summary["failure_class"] == *c)
    {
        "provider_unavailable"
    } else {
        "failed"
    };
    let cleanup = summary.get("cleanup").filter(|v| !v.is_null() && v.as_object().is_none_or(|v| !v.is_empty()))
        .cloned().unwrap_or_else(|| json!({"attempted":false,"complete":false,"detail":"provider cleanup was not observed"}));
    ensure!(cleanup.is_object(), "portable cleanup must be an object");
    let platform = request
        .get("requested_platform")
        .context("portable requested platform missing")?;
    let fallback = request
        .get("fallback")
        .context("portable fallback missing")?;
    let mut redaction_passed =
        !failed_log_fetch && !sensitive(&crate::merge_gate_data::ascii_json(&summary, false)?);
    if !failed_log_fetch && Path::new(archive).is_file() {
        let file = fs::File::open(archive)?;
        ensure!(
            file.metadata()?.len() <= 64 * 1024 * 1024,
            "portable compressed archive byte limit"
        );
        let mut decoded = Vec::new();
        flate2::read::GzDecoder::new(file)
            .take(64 * 1024 * 1024 + 1)
            .read_to_end(&mut decoded)?;
        ensure!(
            decoded.len() <= 64 * 1024 * 1024,
            "portable decompressed archive byte limit"
        );
        let mut tar = tar::Archive::new(std::io::Cursor::new(decoded));
        for (count, entry) in tar.entries()?.enumerate() {
            ensure!(count < 100_000, "portable log archive member limit");
            let mut entry = entry?;
            if entry.header().entry_type().is_file() {
                let mut bytes = Vec::new();
                entry
                    .by_ref()
                    .take(64 * 1024 * 1024 + 1)
                    .read_to_end(&mut bytes)?;
                redaction_passed &= !sensitive(&String::from_utf8_lossy(&bytes));
            }
        }
    }
    let value = json!({"schema":"adl.remote_validation.adapter_execution.v1","adapter":"nessus",
        "platform":{"os":platform,"architecture":"x86_64","native":executor=="ssh","qualification":if executor=="ssh" {"live"} else {"fixture"}},
        "revision":revision,"started_unix_ms":started.parse::<i64>()?,"finished_unix_ms":finished.parse::<i64>()?,
        "exit_code":exit_code,"outcome":outcome,"redaction_passed":redaction_passed,"cleanup":cleanup,
        "fallback":{"policy":fallback,"offered":!failed_log_fetch && outcome=="provider_unavailable" && cleanup["complete"]==true && fallback!="disabled","ran":false,"local_profile_digest":null}});
    fs::write(path, ascii_compact(&value, false)?)?;
    Ok(())
}
