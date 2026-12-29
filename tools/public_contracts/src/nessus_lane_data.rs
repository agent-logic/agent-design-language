//! Local command metadata only; never launches a remote runner.
use anyhow::{ensure, Context, Result};
use serde_json::Value;
use std::{
    fs,
    io::{Read, Write},
    path::Path,
};

/// Retained remote log transformation only; no file traversal or remote launch.
pub fn redact_text(bytes: &[u8]) -> String {
    // Retained read_text(errors="replace") normalizes file newlines.
    redact_string(
        String::from_utf8_lossy(bytes)
            .replace("\r\n", "\n")
            .replace('\r', "\n"),
    )
}

pub(crate) fn redact_string(text: String) -> String {
    redact_string_with_paths(text, true)
}

pub(crate) fn redact_string_with_paths(mut text: String, keep_basename: bool) -> String {
    use regex::Regex;
    static WORD: std::sync::LazyLock<Regex> =
        std::sync::LazyLock::new(|| Regex::new(r"^[\p{L}\p{N}_]$").expect("word category regex"));
    let word =
        |value: Option<char>| value.is_some_and(|c| WORD.is_match(c.encode_utf8(&mut [0; 4])));
    static PATTERNS: std::sync::LazyLock<Vec<(Regex, &'static str, bool, bool)>> =
        std::sync::LazyLock::new(|| {
            [
            (r#"/(?:Users|Volumes|private|tmp|root|home|var/folders)/[^\s,\"]*"#, "<machine-path-redacted>"),
            (r#"arn:aws:[^\s,\"]*"#, "<aws-arn-redacted>"),
            (r"\b\d{12}\b", "<account-id-redacted>"),
            (r"\bi-[0-9a-f]{8,17}\b", "<instance-id-redacted>"),
            (r"\b(?:\d{1,3}\.){3}\d{1,3}\b", "<ip-address-redacted>"),
            (r"\b(?:AKIA|ASIA)[0-9A-Z]{16}\b", "<aws-access-key-redacted>"),
            (r"(?i)\b(?P<auth>Bearer|Basic)\s+[A-Za-z0-9._~+/=-]+", "${auth} <credential-redacted>"),
            (r"\b(?:gh[pousr]_[A-Za-z0-9_]{20,}|github_pat_[A-Za-z0-9_]{20,})\b", "<github-token-redacted>"),
            (r#"(?i)\b(?:AWS_SECRET_ACCESS_KEY|GITHUB_TOKEN|OPENAI_API_KEY|ANTHROPIC_API_KEY|GEMINI_API_KEY|GOOGLE_API_KEY)\s*[:=]\s*[^\s,\"']+"#, "<secret-assignment-redacted>"),
            (r"(?s)-----BEGIN [A-Z ]*PRIVATE KEY-----.*?-----END [A-Z ]*PRIVATE KEY-----", "<private-key-redacted>"),
        ].into_iter().map(|(pattern, replacement)| {
            let start = pattern.starts_with(r"\b") || pattern.starts_with(r"(?i)\b");
            let end = pattern.ends_with(r"\b");
            // Retain Python's word/space categories and the additional letters
            // matched by its ASCII ranges under IGNORECASE.
            let mut compiled = pattern.replace(r"\b", "").replace(r"\s", r"[\s\x1c-\x1f]");
            if pattern.starts_with("(?i)") {
                compiled = compiled.replace("Basic", "Bas[iİı]c").replace("[A-Za-z", "[A-Za-zİıſK").replace('I', "[Iİı]");
            }
            if start {
                // Match only valid leading boundaries, retaining the prefix as
                // data. This avoids repeatedly scanning a long rejected value.
                compiled = format!(r"(?P<prefix>^|[^\p{{L}}\p{{N}}_]){compiled}");
            }
            (Regex::new(&compiled).expect("static redaction regex"), replacement, start, end)
        }).collect()
        });
    for (pattern, replacement, start_boundary, end_boundary) in PATTERNS.iter() {
        let mut output = String::with_capacity(text.len());
        let mut copied = 0;
        let mut search = 0;
        while let Some(capture) = pattern.captures_at(&text, search) {
            let whole = capture.get(0).expect("whole regex match");
            let payload_start = if *start_boundary {
                capture
                    .name("prefix")
                    .expect("leading boundary prefix")
                    .end()
            } else {
                whole.start()
            };
            if *end_boundary
                && word(whole.as_str().chars().next_back())
                    == word(text[whole.end()..].chars().next())
            {
                // A rejected candidate may contain a later boundary-valid one.
                // Retry one Unicode character after its start, not after its end.
                let first = text[payload_start..whole.end()]
                    .chars()
                    .next()
                    .expect("nonempty redaction pattern");
                search = payload_start + first.len_utf8();
                continue;
            }
            output.push_str(&text[copied..payload_start]);
            if *replacement == "<machine-path-redacted>" {
                output.push_str("<machine-path-redacted>");
                if keep_basename {
                    let name = capture[0]
                        .split('/')
                        .rfind(|v| !v.is_empty() && *v != ".")
                        .unwrap_or("");
                    output.push('/');
                    output.push_str(name);
                }
            } else {
                capture.expand(replacement, &mut output);
            }
            copied = whole.end();
            search = whole.end();
        }
        output.push_str(&text[copied..]);
        text = output;
    }
    text
}

/// Staged successor to the retained one-directory log copy; no remote effects.
#[cfg(unix)]
pub fn publish_logs(source: &Path, destination: &Path) -> Result<usize> {
    use std::collections::BTreeSet;
    use std::os::unix::fs::MetadataExt;
    for root in [source, destination] {
        let metadata = fs::symlink_metadata(root)?;
        ensure!(
            metadata.is_dir() && !metadata.file_type().is_symlink(),
            "log root must be a real directory"
        );
    }
    ensure!(
        source.canonicalize()? != destination.canonicalize()?,
        "source and destination log roots must differ"
    );
    let mut files = Vec::new();
    let mut source_ids = BTreeSet::new();
    let mut destination_ids = Vec::new();
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        let name = entry.file_name();
        let metadata = fs::symlink_metadata(entry.path())?;
        if metadata.is_file() {
            source_ids.insert((metadata.dev(), metadata.ino()));
        }
        if ["runner.pid", "cancel.request", "timeout.request"]
            .iter()
            .any(|v| name == *v)
        {
            continue;
        }
        ensure!(
            !metadata.file_type().is_symlink(),
            "linked log input requires review"
        );
        if !metadata.is_file() {
            continue;
        }
        let output = destination.join(name);
        match fs::symlink_metadata(&output) {
            Ok(existing) => {
                ensure!(
                    existing.is_file() && !existing.file_type().is_symlink(),
                    "log destination must be an ordinary file"
                );
                ensure!(
                    existing.nlink() == 1,
                    "hardlinked log destination requires review"
                );
                destination_ids.push((existing.dev(), existing.ino()));
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.into()),
        }
        files.push((entry.path(), output));
    }
    let mut seen_destinations = BTreeSet::new();
    for identity in destination_ids {
        ensure!(
            !source_ids.contains(&identity) && seen_destinations.insert(identity),
            "log destination aliases another input or output"
        );
    }
    for (input, output) in &files {
        // copyfile preserves existing destination mode and uses default creation
        // permissions for new files; fs::copy would copy source permissions.
        std::io::copy(&mut fs::File::open(input)?, &mut fs::File::create(output)?)?;
    }
    Ok(files.len())
}

#[cfg(not(unix))]
pub fn publish_logs(_source: &Path, _destination: &Path) -> Result<usize> {
    anyhow::bail!("native remote log publishing requires Unix")
}
pub fn portable_field(plan: &Value, field: &str) -> Result<String> {
    match field {
        "shell_command" | "source_ref" | "revision" | "fallback" => Ok(plan[field]
            .as_str()
            .context("portable plan field must be a string")?
            .into()),
        "cancellation_file" => match plan.get(field) {
            None | Some(Value::Null) => Ok(String::new()),
            Some(Value::String(value)) => Ok(value.clone()),
            _ => anyhow::bail!("portable cancellation file must be a string or null"),
        },
        "cpu_cores" | "memory_mib" | "timeout_seconds" => {
            let value = plan["resource_budget"][field]
                .as_u64()
                .filter(|v| *v > 0)
                .context("portable resource budget must be a positive integer")?;
            Ok(value.to_string())
        }
        _ => anyhow::bail!("unknown portable plan field"),
    }
}
pub fn selected(profile: &Value) -> Result<String> {
    let empty = Vec::new();
    let run = match profile.get("run") {
        None => &empty,
        Some(value) => value
            .as_array()
            .context("selected local lanes must be an array")?,
    };
    ensure!(
        run.len() == 1,
        "expected exactly one selected local lane, observed {}",
        run.len()
    );
    let command = run[0].get("command").and_then(Value::as_str).unwrap_or("");
    ensure!(!command.is_empty(), "selected local lane has no command");
    Ok(command.into())
}
pub fn rewrite(command: &str, changed: &Path) -> Result<String> {
    let changed = changed.canonicalize()?;
    let local = changed
        .to_str()
        .context("changed-files path is not UTF-8")?;
    let remote = ".adl/tmp/validation-manager-nessus-changed-files.txt";
    let quoted = crate::validation_manager::shell_quote(local);
    let rewritten = [local, quoted.as_str()]
        .into_iter()
        .find(|token| command.contains(token))
        .map(|token| command.replace(token, remote))
        .context("selected command did not include the changed-files path")?;
    let payload = crate::gcp_diagram::base64(&fs::read(&changed)?);
    Ok(format!(
        "mkdir -p .adl/tmp && printf %s {} | base64 -d > {remote} && {rewritten}",
        crate::validation_manager::shell_quote(&payload)
    ))
}
/// Fixed public Nessus-manager consumer contract. Reads data only and emits no
/// packet contents or host paths. This does not execute or qualify a remote run.
pub fn verify_manager_run(profile: &Value, summary: &Value, changed: &str) -> Result<()> {
    let run = profile
        .get("run")
        .and_then(Value::as_array)
        .context("Nessus run must be an array")?;
    let first = run.first().context("Nessus run must not be empty")?;
    ensure!(
        first
            .get("local_run")
            .and_then(Value::as_array)
            .is_some_and(|v| !v.is_empty()),
        "Nessus local run must be a nonempty array"
    );
    for (pointer, expected) in [
        ("/run_status", "passed"),
        ("/remote_runner/requested", "nessus"),
        ("/remote_runner/decision", "selected"),
        ("/run/0/lane_id", "nessus_remote_validation"),
        ("/run/0/local_run/0/lane_id", "public_source"),
        (
            "/run/0/local_run/0/command",
            "bash adl/tools/batched_checks.sh",
        ),
    ] {
        ensure!(
            profile.pointer(pointer).and_then(Value::as_str) == Some(expected),
            "Nessus manager profile contract mismatch at {pointer}"
        );
    }
    // The retained indexed checks already require a nonempty local_run array.
    for (field, expected) in [
        ("command", "bash adl/tools/batched_checks.sh"),
        ("git_ref", "origin/main"),
        ("runner", "nessus"),
        ("status", "passed"),
    ] {
        ensure!(
            summary.get(field).and_then(Value::as_str) == Some(expected),
            "Nessus summary contract mismatch at {field}"
        );
    }
    let command = summary["command"]
        .as_str()
        .context("Nessus command is not text")?;
    ensure!(
        !command.contains(".adl/tmp/validation-manager-nessus-changed-files.txt")
            && !command.contains(changed),
        "Nessus command retained local changed-file input"
    );
    Ok(())
}

pub fn cli(args: &[String]) -> Result<()> {
    match args {
        [action, path, fields @ ..] if action == "write-portable-execution-after-log-fetch-failure" => {
            crate::nessus_portable_data::write_execution_after_log_fetch_failure(Path::new(path), fields)?;
        }
        [action, profile, summary, changed] if action == "verify-manager-run" => {
            verify_manager_run(&serde_json::from_slice(&fs::read(profile)?)?,
                &serde_json::from_slice(&fs::read(summary)?)?, changed)?;
        }
        [action, request, summary, root] if action == "write-portable-artifact" => {
            crate::nessus_portable_data::write_artifact(Path::new(request), Path::new(summary), Path::new(root))?;
        }
        [action, path, fields @ ..] if action == "write-portable-execution" => {
            crate::nessus_portable_data::write_execution(Path::new(path), fields)?;
        }
        [action, path, fields @ ..] if action == "write-transport-failure" => {
            crate::nessus_summary::write_transport_failure(Path::new(path), fields)?;
        }
        [action, root] if action == "self-executable" => {
            ensure!(crate::root().canonicalize()? == Path::new(root).canonicalize()?, "native data helper belongs to a different source checkout");
            println!("{}", std::env::current_exe()?.canonicalize()?.to_str().context("native data helper path is not UTF-8")?);
        }
        [action] if action == "unix-ms" => {
            println!("{}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).context("clock precedes Unix epoch")?.as_millis());
        }
        [action, path] if action == "format-summary" => {
            let value: Value = serde_json::from_slice(&fs::read(path)?)?;
            println!("{}", crate::merge_gate_data::ascii_json(&value, true)?);
        }
        [action, path, fields @ ..] if action == "write-summary" => {
            crate::nessus_summary::write_summary(Path::new(path), fields)?;
        }
        [action, source, destination] if action == "publish-logs" => {
            publish_logs(Path::new(source), Path::new(destination))?;
        }
        [action] if action == "redact-text" => {
            let mut bytes = Vec::new();
            std::io::stdin().read_to_end(&mut bytes)?;
            std::io::stdout().write_all(redact_text(&bytes).as_bytes())?;
        }
        [action, field] if action == "portable-field" => {
            let mut input = String::new();
            std::io::stdin().read_to_string(&mut input)?;
            println!("{}", portable_field(&serde_json::from_str(&input)?, field)?);
        }
        [action, path] if action == "selected" => {
            println!("{}", selected(&serde_json::from_slice(&fs::read(path)?)?)?)
        }
        [action, command, path] if action == "rewrite" => {
            println!("{}", rewrite(command, Path::new(path))?)
        }
        _ => anyhow::bail!(
            "usage: nessus-lane-data verify-manager-run PROFILE SUMMARY CHANGED_FILES | selected PROFILE | rewrite COMMAND CHANGED_FILES | portable-field FIELD < PLAN_JSON | redact-text < LOG_BYTES | publish-logs SOURCE DESTINATION | write-summary OUTPUT 26_FIELDS | write-transport-failure OUTPUT 11_FIELDS | write-portable-artifact REQUEST SUMMARY PRIVATE_ROOT | write-portable-execution OUTPUT 9_FIELDS | write-portable-execution-after-log-fetch-failure OUTPUT 9_FIELDS | self-executable ROOT | unix-ms | format-summary FILE"
        ),
    }
    Ok(())
}
