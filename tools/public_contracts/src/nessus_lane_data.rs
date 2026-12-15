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
    // Python's retained read_text(errors="replace") also normalizes newlines.
    let mut text = String::from_utf8_lossy(bytes)
        .replace("\r\n", "\n")
        .replace('\r', "\n");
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
                let name = capture[0]
                    .split('/')
                    .rfind(|v| !v.is_empty() && *v != ".")
                    .unwrap_or("");
                output.push_str(&format!("<machine-path-redacted>/{name}"));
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
pub fn cli(args: &[String]) -> Result<()> {
    match args {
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
            "usage: nessus-lane-data selected PROFILE | rewrite COMMAND CHANGED_FILES | portable-field FIELD < PLAN_JSON | redact-text < LOG_BYTES"
        ),
    }
    Ok(())
}
