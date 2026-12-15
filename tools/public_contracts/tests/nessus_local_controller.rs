//! Local controller only. Fake SSH consumes script bytes without executing them.
use adl_public_contracts::{executable, root};
use serde_json::{json, Value};
use std::{
    fs,
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

#[test]
fn helper_identity_is_checkout_bound_and_clock_uses_unix_milliseconds() {
    let binary = env!("CARGO_BIN_EXE_adl-public-contracts");
    let selected = Command::new(binary)
        .args(["nessus-lane-data", "self-executable"])
        .arg(root())
        .output()
        .unwrap();
    assert!(selected.status.success());
    assert_eq!(
        String::from_utf8(selected.stdout).unwrap().trim(),
        fs::canonicalize(binary).unwrap().to_str().unwrap()
    );
    let other = tempfile::tempdir().unwrap();
    let rejected = Command::new(binary)
        .args(["nessus-lane-data", "self-executable"])
        .arg(other.path())
        .output()
        .unwrap();
    assert_eq!(rejected.status.code(), Some(2));
    assert!(rejected.stdout.is_empty());
    let lower = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis();
    let clock = Command::new(binary)
        .args(["nessus-lane-data", "unix-ms"])
        .output()
        .unwrap();
    let upper = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis();
    assert!(clock.status.success());
    assert!(clock.stderr.is_empty());
    let text = String::from_utf8(clock.stdout).unwrap();
    assert!(text.ends_with('\n'));
    assert!(text.trim().bytes().all(|b| b.is_ascii_digit()));
    let millis: u128 = text.trim().parse().unwrap();
    assert!(millis >= lower.saturating_sub(1000) && millis <= upper + 1000);
}

#[test]
fn displayed_summary_preserves_ascii_sorted_pretty_json() {
    let tmp = tempfile::tempdir().unwrap();
    let input = tmp.path().join("summary.json");
    fs::write(&input, "{\"z\":\"λ😀\\u007f\",\"a\":1}").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_adl-public-contracts"))
        .args(["nessus-lane-data", "format-summary"])
        .arg(&input)
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    assert_eq!(
        output.stdout,
        b"{\n  \"a\": 1,\n  \"z\": \"\\u03bb\\ud83d\\ude00\\u007f\"\n}\n"
    );
    fs::write(&input, "not JSON").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_adl-public-contracts"))
        .args(["nessus-lane-data", "format-summary"])
        .arg(&input)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
}

#[cfg(unix)]
#[test]
fn actual_nonportable_controller_uses_one_native_bootstrap_without_remote_execution() {
    for (transport_exit, fetch_failure) in [("0", false), ("0", true), ("7", true)] {
        let tmp = tempfile::tempdir().unwrap();
        let bin = tmp.path().join("bin");
        fs::create_dir(&bin).unwrap();
        let home = tmp.path().join("home");
        fs::create_dir(&home).unwrap();
        let scratch = tmp.path().join("scratch");
        fs::create_dir(&scratch).unwrap();
        let bootstrap = tmp.path().join("bootstrap.count");
        let transport = tmp.path().join("transport.count");
        let fixture = tmp.path().join("remote-summary.json");
        let disposable_helper = bin.join("disposable-native-helper");
        fs::copy(
            env!("CARGO_BIN_EXE_adl-public-contracts"),
            &disposable_helper,
        )
        .unwrap();
        let expected = json!({"schema_version":"adl.remote_validation_run.v1","status":"passed","exit_code":0,"note":"λ"});
        fs::write(&fixture, serde_json::to_vec(&expected).unwrap()).unwrap();
        executable(
            &bin.join("cargo"),
            r#"#!/bin/sh
set -eu
[ "$1" = run ]; shift
while [ "$1" != -- ]; do
  case "$1" in
    --locked|--quiet) shift ;;
    --jobs) [ "$2" = 1 ]; shift 2 ;;
    --manifest-path) [ "$2" = "$EXPECTED_NATIVE_MANIFEST" ]; shift 2 ;;
    --bin) [ "$2" = adl-public-contracts ]; shift 2 ;;
    *) exit 92 ;;
  esac
done
shift
[ "$1" = nessus-lane-data ]
[ "$2" = self-executable ]
[ "$3" = "$EXPECTED_NATIVE_ROOT" ]
printf x >> "$BOOTSTRAP_COUNTER"
exec "$NATIVE_FIXTURE_HELPER" "$@"
"#,
        )
        .unwrap();
        executable(
        &bin.join("ssh-fixture"),
        r#"#!/bin/sh
set -eu
case "$*" in
  *"cat "*) if [ "$FETCH_FAILURE" = true ]; then exit 9; fi; cat "$SUMMARY_FIXTURE" ;;
  *) cat >/dev/null; printf x >> "$TRANSPORT_COUNTER"; rm "$DISPOSABLE_HELPER"; sleep 0.2; exit "$TRANSPORT_EXIT" ;;
esac
"#,
    )
    .unwrap();
        let repo = root().canonicalize().unwrap();
        let output = Command::new("/bin/bash")
            .arg(repo.join("adl/tools/run_nessus_remote_validation.sh"))
            .args([
                "--command",
                "printf fixture",
                "--executor",
                "ssh",
                "--host",
                "fixture.invalid",
                "--ssh-user",
                "fixture-user",
                "--run-id",
                "fixture-run",
            ])
            .env_clear()
            .env("HOME", &home)
            .env("TMPDIR", &scratch)
            .env(
                "PATH",
                format!("{}:/usr/bin:/bin:/usr/sbin:/sbin", bin.display()),
            )
            .env("SSH_BIN", bin.join("ssh-fixture"))
            .env(
                "EXPECTED_NATIVE_MANIFEST",
                repo.join("tools/public_contracts/Cargo.toml"),
            )
            .env("EXPECTED_NATIVE_ROOT", &repo)
            .env("NATIVE_FIXTURE_HELPER", &disposable_helper)
            .env("DISPOSABLE_HELPER", &disposable_helper)
            .env("BOOTSTRAP_COUNTER", &bootstrap)
            .env("TRANSPORT_COUNTER", &transport)
            .env("SUMMARY_FIXTURE", &fixture)
            .env("FETCH_FAILURE", fetch_failure.to_string())
            .env("TRANSPORT_EXIT", transport_exit)
            .output()
            .unwrap();
        if fetch_failure && transport_exit == "0" {
            assert_eq!(output.status.code(), Some(9));
            assert!(output.stdout.is_empty());
            assert!(
                String::from_utf8_lossy(&output.stderr).contains("failed to fetch remote summary")
            );
        } else if fetch_failure {
            let summary: Value = serde_json::from_slice(&output.stdout).unwrap();
            assert_eq!(output.status.code(), Some(7));
            assert_eq!(summary["status"], "failed");
            assert_eq!(summary["exit_code"], 7);
            assert_eq!(summary["failure_class"], "provider_availability");
            assert_eq!(summary["cleanup"]["complete"], false);
            assert!(String::from_utf8_lossy(&output.stderr)
                .contains("fallback summary written locally"));
        } else {
            let summary: Value = serde_json::from_slice(&output.stdout).unwrap();
            assert!(
                output.status.success(),
                "{}",
                String::from_utf8_lossy(&output.stderr)
            );
            assert!(output.stderr.is_empty());
            assert_eq!(summary, expected);
            assert!(String::from_utf8_lossy(&output.stdout).contains("\\u03bb"));
        }
        assert_eq!(fs::read(&bootstrap).unwrap(), b"x");
        assert_eq!(fs::read(&transport).unwrap(), b"x");
        assert!(!disposable_helper.exists());
        assert_eq!(fs::read_dir(&scratch).unwrap().count(), 0);
    }
}
