//! PVF local_contract: deterministic bootstrap data fixtures and ephemeral files;
//! no guest, SSH, apt, provider or lifecycle execution; bounded local CPU/disk.
use adl_public_contracts::nessus_bootstrap::{mask_apt_text, PROTOCOL};
use std::{
    fs,
    io::Write,
    process::{Command, Stdio},
};

#[test]
fn apt_masking_preserves_original_line_split_comment_and_final_newline_contract() {
    for (input, expected) in [
        ("", "\n"),
        ("\r\n", "\n"),
        ("keep\n\n", "keep\n\n"),
        (
            "deb https://apt.releases.hashicorp.com main\r\n",
            "# ADL-temporarily-masked deb https://apt.releases.hashicorp.com main\n",
        ),
        (
            "  # apt.releases.hashicorp.com\rkeep",
            "  # apt.releases.hashicorp.com\nkeep\n",
        ),
        (
            "\u{1f}# apt.releases.hashicorp.com",
            "\u{1f}# apt.releases.hashicorp.com\n",
        ),
        (
            "keep\u{85}apt.releases.hashicorp.com\u{2028}",
            "keep\n# ADL-temporarily-masked apt.releases.hashicorp.com\n",
        ),
    ] {
        assert_eq!(mask_apt_text(input), expected);
    }
}

#[test]
fn compatibility_probe_is_constant_and_mask_cli_is_data_only() {
    let binary = env!("CARGO_BIN_EXE_adl-public-contracts");
    let probe = Command::new(binary)
        .args(["nessus-bootstrap", "protocol"])
        .env_clear()
        .output()
        .unwrap();
    assert!(probe.status.success());
    assert_eq!(probe.stdout, format!("{PROTOCOL}\n").as_bytes());
    assert!(probe.stderr.is_empty());
    let mut child = Command::new(binary)
        .args(["nessus-bootstrap", "mask-apt-text"])
        .env_clear()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"apt.releases.hashicorp.com\r\n")
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    assert_eq!(
        output.stdout,
        b"# ADL-temporarily-masked apt.releases.hashicorp.com\n"
    );
    assert!(output.stderr.is_empty());
    let rejected = Command::new(binary)
        .args(["nessus-bootstrap", "install"])
        .env_clear()
        .output()
        .unwrap();
    assert_eq!(rejected.status.code(), Some(2));
    assert!(rejected.stdout.is_empty());
}

#[cfg(unix)]
#[test]
fn log_redaction_preserves_controls_modes_and_refuses_aliases_before_writes() {
    use adl_public_contracts::nessus_bootstrap::redact_logs;
    use std::os::unix::fs::PermissionsExt;
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("logs");
    fs::create_dir(&root).unwrap();
    fs::set_permissions(&root, fs::Permissions::from_mode(0o700)).unwrap();
    let log = root.join("command.log");
    fs::write(
        &log,
        b"Bearer\x1csynthetic-credential\r\n/root/private/log\r",
    )
    .unwrap();
    fs::set_permissions(&log, fs::Permissions::from_mode(0o600)).unwrap();
    for control in ["runner.pid", "cancel.request", "timeout.request"] {
        fs::write(root.join(control), b"unchanged").unwrap();
    }
    let external = tmp.path().join("outside");
    fs::write(&external, b"unchanged").unwrap();
    std::os::unix::fs::symlink(&external, root.join("alias")).unwrap();
    assert!(redact_logs(&root).is_err());
    assert_eq!(fs::read(&external).unwrap(), b"unchanged");
    assert_eq!(
        fs::read(&log).unwrap(),
        b"Bearer\x1csynthetic-credential\r\n/root/private/log\r"
    );
    fs::remove_file(root.join("alias")).unwrap();
    fs::hard_link(&external, root.join("hardlink")).unwrap();
    assert!(redact_logs(&root).is_err());
    fs::remove_file(root.join("hardlink")).unwrap();
    redact_logs(&root).unwrap();
    assert_eq!(
        fs::read(&log).unwrap(),
        b"Bearer <credential-redacted>\n<machine-path-redacted>/log\n"
    );
    assert_eq!(
        fs::metadata(&log).unwrap().permissions().mode() & 0o777,
        0o600
    );
    for control in ["runner.pid", "cancel.request", "timeout.request"] {
        assert_eq!(fs::read(root.join(control)).unwrap(), b"unchanged");
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn posix_memory_fallback_retains_sysconf_mib_units() {
    let value = adl_public_contracts::nessus_bootstrap::memory_mib().unwrap();
    assert!(value > 0);
    let output = Command::new(env!("CARGO_BIN_EXE_adl-public-contracts"))
        .args(["nessus-bootstrap", "memory-mib"])
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap().trim(),
        value.to_string()
    );
}

/// Generated script executes only against private local fixtures. Fake toolchain
/// fails before APT/Git; this is not Linux, SSH or provider qualification.
#[cfg(unix)]
#[test]
fn generated_guest_checks_pin_and_ancestor_custody_before_toolchain() {
    use adl_public_contracts::{executable, root};
    use sha2::{Digest, Sha256};
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    let tmp = tempfile::tempdir().unwrap();
    let base = tmp.path().canonicalize().unwrap();
    fs::set_permissions(&base, fs::Permissions::from_mode(0o700)).unwrap();
    let helper = base.join("native");
    fs::copy(env!("CARGO_BIN_EXE_adl-public-contracts"), &helper).unwrap();
    fs::set_permissions(&helper, fs::Permissions::from_mode(0o700)).unwrap();
    let digest = format!("{:x}", Sha256::digest(fs::read(&helper).unwrap()));
    // Native validators may place TMPDIR below a writable volume mount. Do not
    // weaken the real guard or escape their custody just to reach tool execution.
    // SAFETY: geteuid reads the current effective identity.
    let uid = unsafe { libc::geteuid() };
    let trusted_ancestors = helper.ancestors().all(|p| {
        let m = fs::symlink_metadata(p).unwrap();
        !m.file_type().is_symlink()
            && (m.uid() == 0 || m.uid() == uid)
            && (m.mode() & 0o022 == 0 || (m.uid() == 0 && m.mode() & 0o1000 != 0))
    });
    let wrapper =
        fs::read_to_string(root().join("adl/tools/run_nessus_remote_validation.sh")).unwrap();
    let script = wrapper
        .split("cat >\"$REMOTE_SCRIPT\" <<'EOF'\n")
        .nth(1)
        .unwrap()
        .split("\nEOF\n")
        .next()
        .unwrap();
    let script_path = base.join("guest.sh");
    fs::write(&script_path, script).unwrap();
    let bin = base.join("bin");
    fs::create_dir(&bin).unwrap();
    executable(&bin.join("timeout"), "#!/bin/sh\nshift\nexec \"$@\"\n").unwrap();
    executable(
        &bin.join("rustc"),
        "#!/bin/sh\nprintf 'synthetic toolchain failure\\n' >&2\nexit 23\n",
    )
    .unwrap();
    for name in ["git", "cargo", "sccache", "apt-get"] {
        executable(&bin.join(name), "#!/bin/sh\nexit 0\n").unwrap();
    }
    let home = base.join("home");
    fs::create_dir(&home).unwrap();
    for (name, pin, expected) in [
        ("bad", "0".repeat(64), 2),
        ("good", digest, if trusted_ancestors { 23 } else { 2 }),
    ] {
        let remote = base.join(name);
        let output = Command::new("/bin/bash")
            .arg(&script_path)
            .arg(&remote)
            .args([
                "fixture.invalid/repo",
                "main",
                "run",
                "dHJ1ZQ==",
                "summary.json",
                "",
                "auto",
                "missing",
                "",
                "",
                "",
                "",
            ])
            .arg(&helper)
            .arg(pin)
            .arg("local")
            .env_clear()
            .env("HOME", &home)
            .env(
                "PATH",
                format!("{}:/usr/bin:/bin:/usr/sbin:/sbin", bin.display()),
            )
            .env("ADL_NESSUS_APT_SOURCES_LIST", base.join("absent-sources"))
            .env(
                "ADL_NESSUS_APT_KUBERNETES_LIST",
                base.join("absent-kubernetes"),
            )
            .output()
            .unwrap();
        assert_eq!(
            output.status.code(),
            Some(expected),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        if expected == 2 {
            assert!(!remote.exists());
        } else {
            let summary: serde_json::Value =
                serde_json::from_slice(&fs::read(remote.join("logs/run/summary.json")).unwrap())
                    .unwrap();
            assert_eq!(summary["exit_code"], 23);
            assert_eq!(summary["status"], "failed");
            assert!(!remote.join("transient/run").exists());
            assert!(!remote.join("agent-design-language").exists());
        }
    }
}

#[cfg(unix)]
#[test]
fn generated_finish_retains_primary_failures_and_failed_restoration_custody() {
    use adl_public_contracts::root;
    let wrapper =
        fs::read_to_string(root().join("adl/tools/run_nessus_remote_validation.sh")).unwrap();
    let finish = wrapper
        .split("finish() {\n")
        .nth(1)
        .unwrap()
        .split("\nverify_native_helper()")
        .next()
        .unwrap();
    for (failure, primary, expected) in [
        ("directory", 0, 1),
        ("restore", 0, 1),
        ("directory", 23, 23),
        ("restore", 23, 23),
    ] {
        let tmp = tempfile::tempdir().unwrap();
        let marker = tmp.path().join("removed");
        let script = format!(
            r#"
RUN_ROOT_OWNED=true
BUILDER_IMAGE=fixture
RUN_ROOT=fixture
PUBLISH_ROOT=fixture
COMMAND_PID=
COMMAND_CLEANUP_COMPLETE=true
REMOTE_NATIVE_HELPER=/usr/bin/true
STATUS=passed
FAILURE_CLASS=
restore_apt_sources() {{ [ '{failure}' != restore ]; }}
redact_retained_logs() {{ [ '{failure}' != restore ] || printf 'unexpected-redaction\n'; return 0; }}
mkdir() {{ [ '{failure}' != directory ]; }}
write_summary() {{ printf '%s:%s:%s\n' "$1" "$STATUS" "$FAILURE_CLASS"; }}
rm() {{ touch '{marker}'; }}
finish() {{
{finish}
finish {primary}
"#,
            marker = marker.display()
        );
        let output = Command::new("/bin/bash")
            .args(["-c", &script])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(expected));
        assert!(!marker.exists());
        assert!(!String::from_utf8_lossy(&output.stdout).contains("unexpected-redaction"));
        if primary == 0 {
            assert!(String::from_utf8_lossy(&output.stdout).contains("1:failed:"));
        }
    }
    let restore = wrapper
        .split("restore_apt_sources() {\n")
        .nth(1)
        .unwrap()
        .split("\nwrite_summary()")
        .next()
        .unwrap();
    let tmp = tempfile::tempdir().unwrap();
    let first = tmp.path().join("first");
    let second = tmp.path().join("second");
    fs::write(&first, b"old1").unwrap();
    fs::write(&second, b"old2").unwrap();
    let script=format!("KUBERNETES_BACKUP='{}'\nSOURCES_BACKUP='{}'\nAPT_KUBERNETES_LIST=first\nAPT_SOURCES_LIST=second\nmv() {{ [ \"$2\" != first ]; }}\nrestore_apt_sources() {{\n{}\nrestore_apt_sources\n",first.display(),second.display(),restore);
    let output = Command::new("/bin/bash")
        .args(["-c", &script])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(fs::read(first).unwrap(), b"old1");
}
