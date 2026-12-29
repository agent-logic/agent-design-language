//! Native recurrence tripwire. Lexical evidence is a refusal, never platform proof.
use regex::Regex;
use std::{fs, path::Path, process::Command};
fn executable_mode(metadata: &fs::Metadata) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        metadata.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        let _ = metadata;
        false
    }
}
fn opaque_executable(data: &[u8]) -> bool {
    data.starts_with(b"\x7fELF")
        || [
            [0xfe, 0xed, 0xfa, 0xce],
            [0xce, 0xfa, 0xed, 0xfe],
            [0xfe, 0xed, 0xfa, 0xcf],
            [0xcf, 0xfa, 0xed, 0xfe],
            [0xca, 0xfe, 0xba, 0xbe],
            [0xbe, 0xba, 0xfe, 0xca],
            [0xca, 0xfe, 0xba, 0xbf],
            [0xbf, 0xba, 0xfe, 0xca],
        ]
        .iter()
        .any(|magic| data.starts_with(magic))
        || (data.starts_with(b"MZ")
            && data.get(0x3c..0x40).is_some_and(|offset| {
                let offset = u32::from_le_bytes(offset.try_into().unwrap()) as usize;
                offset.checked_add(4).and_then(|end| data.get(offset..end)) == Some(b"PE\0\0")
            }))
}
pub(crate) fn interpreter_program(program: &str) -> bool {
    let name = program
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(program)
        .to_ascii_lowercase();
    let name = name.strip_suffix(".exe").unwrap_or(&name);
    static NAME: std::sync::LazyLock<Regex> = std::sync::LazyLock::new(|| {
        Regex::new(r"^(?:pythonw?(?:-?[0-9]+(?:\.[0-9]+)*t?)?|pypy[0-9.]*|j?ruby(?:-?[0-9]+(?:\.[0-9]+)*)?|pip[0-9.]*|pipenv|poetry|ipython[0-9.]*|jupyter|gem|bundle|bundler|irb)$").unwrap()
    });
    NAME.is_match(name)
}
pub(crate) fn interpreter_header(line: &str) -> bool {
    static TOKEN: std::sync::LazyLock<Regex> = std::sync::LazyLock::new(|| {
        Regex::new(r#"(?i)(?:^|[/\s"'])(?:pythonw?(?:-?[0-9]+(?:\.[0-9]+)*t?)?|pypy[0-9.]*|j?ruby(?:-?[0-9]+(?:\.[0-9]+)*)?|pip[0-9.]*|pipenv|poetry|ipython[0-9.]*|jupyter|gem|bundle|bundler|irb)(?:\.exe)?(?:$|[\s"']|\\[nr])"#).unwrap()
    });
    line.starts_with("#!") && TOKEN.is_match(line)
}
/// Detect executable language entrypoints without interpreting documentary prose.
pub fn violations(path: &str, executable: bool, bytes: &[u8]) -> Vec<String> {
    violations_with_cargo(path, executable, bytes, None)
}
fn violations_with_cargo(
    path: &str,
    executable: bool,
    bytes: &[u8],
    cargo: Option<&crate::language_cargo::DeclaredBins>,
) -> Vec<String> {
    let mut out = Vec::new();
    let lower = path.to_ascii_lowercase();
    if lower.ends_with(".rb") || lower.ends_with(".py") {
        out.push("unapproved interpreter source".into());
    }
    if opaque_executable(bytes) {
        out.push("opaque executable requires inspection".into());
        return out;
    }
    let text = String::from_utf8_lossy(bytes);
    if text.lines().next().is_some_and(interpreter_header) {
        out.push("interpreter shebang".into());
    }
    if [".cmd", ".bat", ".ps1"].iter().any(|e| lower.ends_with(e)) {
        out.push("unsupported executable script syntax requires review".into());
        return out;
    }
    // Markdown and data records do not execute merely by naming an interpreter.
    // A shebang above still fails, even on a renamed documentary file.
    let source = executable
        || [
            ".sh", ".bash", ".zsh", ".rs", ".js", ".mjs", ".cjs", ".yaml", ".yml", ".toml",
        ]
        .iter()
        .any(|e| lower.ends_with(e))
        || lower.ends_with("makefile");
    if !source {
        return out;
    }
    if lower.contains(".github/workflows/") && (lower.ends_with(".yml") || lower.ends_with(".yaml"))
    {
        out.extend(crate::language_workflow::inspect(&text));
        return out;
    }
    if lower.ends_with(".rs") {
        out.extend(if cargo.is_some() {
            crate::language_rust::inspect_with_cargo(&text, cargo)
        } else {
            crate::language_rust::inspect(&text)
        });
        return out;
    }
    if lower.ends_with(".js") || lower.ends_with(".mjs") || lower.ends_with(".cjs") {
        out.extend(crate::language_js::inspect(&text));
        return out;
    }
    let shell_shebang = text.lines().next().is_some_and(|line| {
        line.starts_with("#!")
            && Regex::new(r"(?:^|[/\s])(?:sh|bash|dash|zsh|ksh)(?:$|\s)")
                .unwrap()
                .is_match(line)
    });
    if [".sh", ".bash", ".zsh"].iter().any(|e| lower.ends_with(e)) || shell_shebang {
        out.extend(crate::language_shell::inspect(&text));
        return out;
    }
    let launch = Regex::new(r#"(?i)(?:Command\s*::\s*new|(?:exec|spawn|execFile)(?:Sync)?\s*\()\s*\(?\s*["'](?:[^"']*/)?(?:python[0-9.]*|ruby|jruby|pypy[23]?)(?:\.exe)?["']"#).unwrap();
    let shell = Regex::new(r#"(?im)(?:^|[;&|`$()]|\brun:\s*|\b(?:env|exec|sudo|command|timeout|xargs)\s+)(?:\s|["'])*(?:/[^\s"']*/)?(?:python[0-9.]*|ruby|jruby|pypy[23]?)(?:\.exe)?(?:\s|$|["'])"#).unwrap();
    let shell_source = executable
        || [".sh", ".bash", ".zsh"].iter().any(|e| lower.ends_with(e))
        || lower.ends_with("makefile")
        || (lower.contains(".github/workflows/")
            && (lower.ends_with(".yaml") || lower.ends_with(".yml")));
    for (i, line) in text.lines().enumerate() {
        let trimmed = line.trim_start();
        if trimmed.starts_with('#') || trimmed.starts_with("//") {
            continue;
        }
        if launch.is_match(line) || (shell_source && shell.is_match(line)) {
            out.push(format!("interpreter launch at line {}", i + 1));
        }
    }
    out
}
pub fn check(root: &Path) -> Result<(), String> {
    let canonical_root = fs::canonicalize(root).map_err(|e| e.to_string())?;
    let root = canonical_root.as_path();
    let git = Command::new("git")
        .args(["ls-files", "--stage", "-z"])
        .current_dir(root)
        .output()
        .map_err(|e| e.to_string())?;
    if !git.status.success() {
        return Err("tracked source enumeration failed".into());
    }
    let tracked = git
        .stdout
        .split(|b| *b == 0)
        .filter(|r| !r.is_empty())
        .map(|r| {
            let row = std::str::from_utf8(r).map_err(|_| "non-UTF8 Git path")?;
            let (_, path) = row.split_once('\t').ok_or("invalid Git entry")?;
            Ok(root.join(path))
        })
        .collect::<Result<std::collections::BTreeSet<_>, String>>()?;
    let mut cargo_models = crate::language_cargo::Models::new(root, tracked);
    let mut failures = Vec::new();
    for row in git.stdout.split(|b| *b == 0).filter(|r| !r.is_empty()) {
        let row = std::str::from_utf8(row).map_err(|_| "non-UTF8 Git path")?;
        let (identity, path) = row.split_once('\t').ok_or("invalid Git entry")?;
        if identity.starts_with("160000") {
            return Err(format!("uninspected submodule: {path}"));
        }
        let file = root.join(path);
        let metadata = fs::symlink_metadata(&file).map_err(|e| format!("{path}: {e}"))?;
        if metadata.file_type().is_symlink() {
            let target =
                fs::canonicalize(&file).map_err(|e| format!("unresolved symlink {path}: {e}"))?;
            let canonical_root = fs::canonicalize(root).map_err(|e| e.to_string())?;
            if !target.starts_with(&canonical_root) {
                failures.push(format!(
                    "{path}: external symlink requires package inspection"
                ));
                continue;
            }
            let target_name = target
                .strip_prefix(&canonical_root)
                .map_err(|e| e.to_string())?
                .to_str()
                .ok_or("non-UTF8 link target")?;
            let tracked = Command::new("git")
                .args(["ls-files", "--error-unmatch", "--", target_name])
                .current_dir(root)
                .output()
                .map_err(|e| e.to_string())?;
            if !tracked.status.success() {
                failures.push(format!("{path}: untracked symlink target"));
                continue;
            }
            let bytes = fs::read(&target).map_err(|e| e.to_string())?;
            for finding in violations(path, true, &bytes).into_iter().chain(violations(
                target_name,
                true,
                &bytes,
            )) {
                failures.push(format!("{path}: {finding}"));
            }
            continue;
        }
        let bytes = fs::read(&file).map_err(|e| format!("{path}: {e}"))?;
        let cargo = if path.ends_with(".rs")
            && bytes
                .windows(b"CARGO_BIN_EXE_".len())
                .any(|v| v == b"CARGO_BIN_EXE_")
        {
            cargo_models.for_source(&file)
        } else {
            None
        };
        for finding in
            violations_with_cargo(path, identity.starts_with("100755"), &bytes, cargo.as_ref())
        {
            failures.push(format!("{path}: {finding}"));
        }
    }
    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures.join("\n"))
    }
}

/// Validate a fresh, unpacked maintained distribution. Archives must first pass
/// their normal integrity/extraction owner; this route never extracts payloads.
pub fn check_package(root: &Path) -> Result<(), String> {
    let canonical = fs::canonicalize(root).map_err(|e| e.to_string())?;
    if !canonical.is_dir() {
        return Err("package root must be a directory".into());
    }
    let mut pending = vec![canonical.clone()];
    let mut failures = Vec::new();
    let mut members = 0usize;
    while let Some(dir) = pending.pop() {
        for entry in fs::read_dir(dir).map_err(|e| e.to_string())? {
            let path = entry.map_err(|e| e.to_string())?.path();
            members += 1;
            if members > 100_000 {
                return Err("package member bound exceeded".into());
            }
            let relative = path
                .strip_prefix(&canonical)
                .map_err(|e| e.to_string())?
                .to_str()
                .ok_or("non-UTF8 package member")?;
            let metadata = fs::symlink_metadata(&path).map_err(|e| e.to_string())?;
            if metadata.file_type().is_symlink() {
                let target = fs::canonicalize(&path)
                    .map_err(|e| format!("unresolved package link {relative}: {e}"))?;
                if !target.starts_with(&canonical) || !target.is_file() {
                    return Err(format!("unsafe package link: {relative}"));
                }
                let name = target
                    .strip_prefix(&canonical)
                    .unwrap()
                    .to_str()
                    .ok_or("non-UTF8 link target")?;
                let data = fs::read(&target).map_err(|e| e.to_string())?;
                for finding in violations(
                    name,
                    executable_mode(&fs::metadata(&target).map_err(|e| e.to_string())?),
                    &data,
                )
                .into_iter()
                .chain(violations(
                    relative,
                    executable_mode(&fs::metadata(&target).map_err(|e| e.to_string())?),
                    &data,
                )) {
                    failures.push(format!("{relative}: {finding}"));
                }
            } else if metadata.is_dir() {
                pending.push(path);
            } else if metadata.is_file() {
                if metadata.len() > 512 * 1024 * 1024 {
                    return Err(format!("package member too large: {relative}"));
                }
                let lower = relative.to_ascii_lowercase();
                if [".zip", ".tar", ".gz", ".tgz", ".xz", ".zst", ".crate"]
                    .iter()
                    .any(|e| lower.ends_with(e))
                {
                    failures.push(format!(
                        "{relative}: opaque nested archive requires inspection"
                    ));
                    continue;
                }
                let data = fs::read(&path).map_err(|e| e.to_string())?;
                if data.starts_with(b"PK\x03\x04")
                    || data.starts_with(&[0x1f, 0x8b])
                    || data.starts_with(b"\xfd7zXZ\0")
                    || data.starts_with(&[0x28, 0xb5, 0x2f, 0xfd])
                    || data.get(257..262) == Some(b"ustar")
                {
                    failures.push(format!(
                        "{relative}: opaque archive signature requires inspection"
                    ));
                    continue;
                }
                let executable = executable_mode(&metadata);
                // Headers and source extensions are checked in all members;
                // ordinary documentation retains its data context.
                for finding in violations(relative, executable, &data) {
                    failures.push(format!("{relative}: {finding}"));
                }
            } else {
                return Err(format!("unsupported package member type: {relative}"));
            }
        }
    }
    if members == 0 {
        return Err("empty package is not delivery proof".into());
    }
    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures.join("\n"))
    }
}
