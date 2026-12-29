//! Native bootstrap data operations. No SSH, Git, apt, provider or lifecycle action.
use anyhow::{ensure, Context, Result};
use std::{
    fs,
    io::{Read, Write},
    path::Path,
};

pub const PROTOCOL: &str = "adl.nessus.bootstrap_data.v1";

pub fn mask_apt_text(text: &str) -> String {
    // Python's read_text universal-newline conversion followed by splitlines.
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    let separator = |c: char| {
        matches!(
            c,
            '\n' | '\u{b}'
                | '\u{c}'
                | '\u{1c}'
                | '\u{1d}'
                | '\u{1e}'
                | '\u{85}'
                | '\u{2028}'
                | '\u{2029}'
        )
    };
    let mut lines: Vec<_> = text.split(separator).collect();
    if text.chars().next_back().is_some_and(separator) {
        lines.pop();
    }
    let lines: Vec<_> = lines
        .into_iter()
        .map(|line| {
            let trimmed = line.trim_start_matches(|c: char| {
                c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
            });
            if line.contains("apt.releases.hashicorp.com") && !trimmed.starts_with('#') {
                format!("# ADL-temporarily-masked {line}")
            } else {
                line.to_owned()
            }
        })
        .collect();
    format!("{}\n", lines.join("\n"))
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
pub fn memory_mib() -> Result<u64> {
    // SAFETY: sysconf reads platform configuration and accepts these fixed names.
    let size = unsafe { libc::sysconf(libc::_SC_PAGESIZE) };
    let pages = unsafe { libc::sysconf(libc::_SC_PHYS_PAGES) };
    ensure!(
        size > 0 && pages > 0,
        "native physical memory configuration unavailable"
    );
    u64::try_from((size as u128) * (pages as u128) / 1024 / 1024)
        .context("physical memory exceeds supported integer range")
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub fn memory_mib() -> Result<u64> {
    anyhow::bail!("Nessus physical memory fallback requires Linux or macOS");
}

/// An exclusively owned run directory, after command drain. No hostile same-UID
/// writers are admitted by this data-only contract. Preflight all files first.
#[cfg(unix)]
pub fn redact_logs(root: &Path) -> Result<()> {
    use std::os::unix::fs::MetadataExt;
    let metadata = fs::symlink_metadata(root)?;
    // SAFETY: geteuid has no arguments or side effects.
    let uid = unsafe { libc::geteuid() };
    ensure!(
        metadata.is_dir()
            && !metadata.file_type().is_symlink()
            && metadata.uid() == uid
            && metadata.mode() & 0o077 == 0,
        "remote log root must be private and current-user-owned"
    );
    let ownership = fs::File::open(root)?;
    ownership
        .try_lock()
        .context("remote log root is already owned")?;
    let mut pending = Vec::new();
    let mut total = 0usize;
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        if ["runner.pid", "cancel.request", "timeout.request"]
            .iter()
            .any(|name| entry.file_name() == *name)
        {
            continue;
        }
        let metadata = fs::symlink_metadata(entry.path())?;
        ensure!(
            !metadata.file_type().is_symlink(),
            "linked remote log requires review"
        );
        if !metadata.is_file() {
            continue;
        }
        ensure!(
            metadata.nlink() == 1 && metadata.uid() == uid,
            "aliased or foreign remote log requires review"
        );
        let mut bytes = Vec::new();
        fs::File::open(entry.path())?
            .take(64 * 1024 * 1024 + 1)
            .read_to_end(&mut bytes)?;
        total = total
            .checked_add(bytes.len())
            .context("remote log size overflow")?;
        ensure!(total <= 64 * 1024 * 1024, "remote log redaction byte limit");
        pending.push((entry.path(), crate::nessus_lane_data::redact_text(&bytes)));
    }
    for (path, text) in pending {
        fs::write(path, text)?;
    }
    Ok(())
}

#[cfg(not(unix))]
pub fn redact_logs(_root: &Path) -> Result<()> {
    anyhow::bail!("remote log custody requires Unix")
}

pub fn cli(args: &[String]) -> Result<()> {
    match args {
        [action] if action=="protocol" => println!("{PROTOCOL}"),
        [action] if action=="memory-mib" => println!("{}",memory_mib()?),
        [action] if action=="mask-apt-text" => {
            let mut bytes=Vec::new();std::io::stdin().take(8*1024*1024+1).read_to_end(&mut bytes)?;
            ensure!(bytes.len()<=8*1024*1024,"apt input byte limit");
            let text=std::str::from_utf8(&bytes).context("apt input must be UTF-8")?;
            std::io::stdout().write_all(mask_apt_text(text).as_bytes())?;
        }
        [action,root] if action=="redact-logs" => redact_logs(Path::new(root))?,
        _ => anyhow::bail!("usage: nessus-bootstrap protocol | memory-mib | mask-apt-text < INPUT | redact-logs PRIVATE_RUN_ROOT"),
    }
    Ok(())
}
