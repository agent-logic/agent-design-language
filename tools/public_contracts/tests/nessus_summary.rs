//! Staged summary correspondence; no remote executor or owner admission.
use adl_public_contracts::nessus_summary::{summary, transport_failure};
use serde_json::Value;
use std::{fs, process::Command};

fn fields() -> Vec<String> {
    [
        "run-fixture",
        "passed",
        "0",
        "start",
        "finish",
        "7",
        "https://example.invalid/repo.git",
        "origin/main",
        "abcdef",
        "printf 'λ'\r\nnext",
        "/root/remote",
        "work//./leaf/",
        "/home/example/repo",
        "/tmp/target",
        "/tmp/cache",
        "",
        "auto",
        "none",
        "missing",
        "true",
        "False",
        "/etc/apt/sources.list",
        "/etc/apt/sources.list.d/kubernetes.list",
        "",
        "true",
        "false",
    ]
    .into_iter()
    .map(String::from)
    .collect()
}
#[test]
fn summary_preserves_field_types_redaction_paths_and_string_newlines() {
    let p = summary(&fields(), None).unwrap();
    assert_eq!(p["schema_version"], "adl.remote_validation_run.v1");
    assert_eq!(p["runner"], "nessus");
    assert_eq!(p["run_id"], "run-fixture");
    assert_eq!(p["status"], "passed");
    assert_eq!(p["exit_code"], 0);
    assert_eq!(p["elapsed_seconds"], 7);
    assert_eq!(p["command"], "printf 'λ'\r\nnext");
    assert_eq!(p["remote_root"], "<machine-path-redacted>/remote");
    assert_eq!(p["repo_dir"], "<machine-path-redacted>/repo");
    assert_eq!(p["target_dir"], "<machine-path-redacted>/target");
    assert_eq!(p["builder_image_local_present"], true);
    assert_eq!(p["builder_image_pull_attempted"], false);
    assert_eq!(p["cleanup"]["attempted"], true);
    assert_eq!(p["cleanup"]["complete"], false);
    assert_eq!(
        p["cleanup"]["detail"],
        "remote command termination was not observed"
    );
    assert_eq!(
        p["cache_status"]["sccache_stats_log"],
        "work/leaf/sccache-stats.log"
    );
    assert_eq!(p["cache_status"].as_object().unwrap().len(), 3);
    assert_eq!(p["logs"]["host_facts"], "work//./leaf/host-facts.log");
    assert_eq!(p["logs"].as_object().unwrap().len(), 11);
    let mut complete = fields();
    complete[25] = "true".into();
    assert!(summary(&complete, None).unwrap()["cleanup"]["detail"].is_null());
}
#[test]
fn summary_retains_original_cache_prefix_precedence_and_whitespace_rules() {
    let stats = "Compile requests 10\r\nCompile requests executed\t7\u{1c}Cache hits 4\u{85}Cache hits rate 50%\nCache misses (Rust) 12\nCache misses\u{1f}3\nignored\u{fffd}";
    let p = summary(&fields(), Some(stats.as_bytes())).unwrap();
    assert_eq!(p["cache_status"]["compile_requests"], "7");
    assert!(p["cache_status"].get("compile_requests_executed").is_none());
    assert_eq!(p["cache_status"]["cache_hits"], "4");
    assert_eq!(p["cache_status"]["cache_misses"], "3");
}
#[test]
fn summary_cli_writes_json_only_to_requested_file_and_refuses_bad_fields() {
    let tmp = tempfile::tempdir().unwrap();
    let logs = tmp.path().join("logs");
    fs::create_dir(&logs).unwrap();
    let stats = b"Cache hits 3\n";
    fs::write(logs.join("sccache-stats.log"), stats).unwrap();
    let mut args = fields();
    args[11] = logs.to_str().unwrap().into();
    let out = tmp.path().join("summary.json");
    let result = Command::new(env!("CARGO_BIN_EXE_adl-public-contracts"))
        .args(["nessus-lane-data", "write-summary"])
        .arg(&out)
        .args(&args)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let written = fs::read(&out).unwrap();
    assert!(written.is_ascii());
    assert!(written.windows(6).any(|w| w == b"\\u03bb"));
    assert!(result.stdout.is_empty());
    assert!(result.stderr.is_empty());
    let bytes = fs::read(&out).unwrap();
    assert!(bytes.ends_with(b"\n"));
    assert_eq!(
        serde_json::from_slice::<Value>(&bytes).unwrap(),
        summary(&args, Some(stats)).unwrap()
    );
    fs::write(&out, "retained").unwrap();
    args[2] = "not an integer".into();
    let result = Command::new(env!("CARGO_BIN_EXE_adl-public-contracts"))
        .args(["nessus-lane-data", "write-summary"])
        .arg(&out)
        .args(&args)
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(2));
    assert!(result.stdout.is_empty());
    assert_eq!(fs::read_to_string(&out).unwrap(), "retained");
    assert!(summary(&args[..25], None).is_err());
}

#[test]
fn transport_failure_preserves_availability_schema_and_hides_entire_paths() {
    let args: Vec<String> = [
        "run",
        "7",
        "printf fixture\r\nnext",
        "ssh",
        "192.0.2.1",
        "fixture-user",
        "/root/remote",
        "/root/remote/logs/run/summary.json",
        "/root/remote/transient/run",
        "https://example.invalid/repo.git",
        "origin/main",
    ]
    .into_iter()
    .map(String::from)
    .collect();
    let p = transport_failure(&args).unwrap();
    assert_eq!(p["status"], "failed");
    assert_eq!(p["exit_code"], 7);
    assert_eq!(p["failure_class"], "provider_availability");
    assert_eq!(p["command"], "printf fixture\r\nnext");
    assert_eq!(p["remote_root"], "<machine-path-redacted>");
    assert_eq!(p["transport_failure"]["host"], "<ip-address-redacted>");
    assert_eq!(p["transport_failure"]["summary_fetch_failed"], true);
    assert_eq!(p["cleanup"]["attempted"], false);
    assert_eq!(p["cleanup"]["complete"], false);
    assert_eq!(p["elapsed_seconds"], 0);
    assert_eq!(p["started_at"], "unknown");
    assert_eq!(p["logs"].as_object().unwrap().len(), 11);
    assert!(p["logs"]
        .as_object()
        .unwrap()
        .values()
        .all(|v| v == "not_available"));
    assert!(p.get("builder_image").is_none());
    assert!(transport_failure(&args[..10]).is_err());
}
