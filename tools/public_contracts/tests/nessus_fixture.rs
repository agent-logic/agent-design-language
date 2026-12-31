//! PVF local_contract: deterministic regression-data generation/checking only;
//! bounded ephemeral CPU/disk; no SSH, APT, Docker, provider or lifecycle work.
use adl_public_contracts::nessus_fixture::{check, check_portable, request, variant};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{fs, process::Command};

#[test]
fn requests_preserve_profile_order_digest_and_each_variant() {
    let original = request("fixture-revision").unwrap();
    let expected_profile=b"{\"argv\":[\"printf\",\"portable-ok\"],\"working_directory\":\".\",\"environment_allowlist\":[\"PATH\"]}";
    assert_eq!(
        original["command_profile_digest"],
        json!(format!("{:x}", Sha256::digest(expected_profile)))
    );
    assert_eq!(original["revision"], "fixture-revision");
    for name in [
        "validation",
        "timeout",
        "cancel-after-start",
        "cancel-before-start",
    ] {
        let changed = variant(name, &original).unwrap();
        let mut unchanged = changed.clone();
        unchanged["command_profile"] = original["command_profile"].clone();
        unchanged["command_profile_digest"] = original["command_profile_digest"].clone();
        unchanged["resource_budget"] = original["resource_budget"].clone();
        unchanged["cancellation_file"] = original["cancellation_file"].clone();
        assert_eq!(unchanged, original);
        match name {
            "validation" => assert_eq!(changed["command_profile"]["argv"], json!(["false"])),
            "timeout" => {
                assert_eq!(changed["command_profile"]["argv"], json!(["sleep", "5"]));
                assert_eq!(changed["resource_budget"]["timeout_seconds"], 1);
            }
            "cancel-after-start" => {
                assert_eq!(changed["command_profile"]["argv"], json!(["sleep", "5"]));
                assert_eq!(
                    changed["cancellation_file"],
                    "wp5823-nessus-cancel-after-start.signal"
                );
            }
            _ => {
                assert_eq!(changed["command_profile"], original["command_profile"]);
                assert_eq!(changed["cancellation_file"], "wp5823-nessus-cancel.signal");
            }
        }
    }
    assert!(variant("unknown", &original).is_err());
    let mut foreign = original.clone();
    foreign["command_profile"]["extra"] = json!(true);
    assert!(variant("timeout", &foreign).is_err());
    assert_eq!(original, request("fixture-revision").unwrap());
}
fn samples() -> Vec<(&'static str, Value)> {
    vec![
        (
            "passed",
            json!({"schema_version":"adl.remote_validation_run.v1","runner":"nessus","status":"passed","resolved_commit":"fixture","command":"printf remote-ok","logs":{"command":"root/command.log"}}),
        ),
        (
            "builder",
            json!({"status":"passed","builder_image":"example.invalid/adl-builder:test","builder_runtime":"auto","builder_pull_policy":"never","builder_image_local_present":true,"builder_image_pull_attempted":false,"resolved_builder_runtime":"docker","cache_status":{"cache_hits":"4"}}),
        ),
        (
            "builder-pull",
            json!({"status":"passed","builder_pull_policy":"missing","builder_image_local_present":true,"builder_image_pull_attempted":true}),
        ),
        (
            "failed",
            json!({"status":"failed","exit_code":7,"command":"printf should-not-run"}),
        ),
        (
            "transport",
            json!({"status":"failed","transport_failure":{"summary_fetch_failed":true,"executor":"ssh"},"command":"printf no-transport","cleanup":{"attempted":false,"complete":false},"failure_class":"provider_availability"}),
        ),
        (
            "execution-provider",
            json!({"outcome":"provider_unavailable","cleanup":{"attempted":false,"complete":false,"detail":"transport failed before remote process cleanup could be observed"},"fallback":{"offered":false}}),
        ),
        (
            "execution-failed",
            json!({"outcome":"failed","cleanup":{"complete":true},"fallback":{"offered":false}}),
        ),
        (
            "execution-timeout",
            json!({"outcome":"timed_out","cleanup":{"complete":true},"fallback":{"offered":false}}),
        ),
        (
            "execution-cancel",
            json!({"outcome":"cancelled","cleanup":{"attempted":true,"complete":true},"fallback":{"offered":false}}),
        ),
    ]
}
#[test]
fn fixed_summary_and_execution_cases_reject_missing_fields_and_wrong_outcomes() {
    for (name, value) in samples() {
        assert!(check(name, &value).is_ok(), "{name}");
        for key in value.as_object().unwrap().keys() {
            let mut missing = value.clone();
            missing.as_object_mut().unwrap().remove(key);
            assert!(check(name, &missing).is_err(), "{name}:{key}");
        }
        let mut wrong = value.clone();
        wrong["status"] = json!("wrong");
        wrong["outcome"] = json!("wrong");
        assert!(check(name, &wrong).is_err(), "{name}");
    }
    for zero in [json!(0), json!(0.0), json!(false)] {
        assert!(check(
            "failed",
            &json!({"status":"failed","exit_code":zero,"command":"printf should-not-run"})
        )
        .is_err());
    }
    assert!(check("builder-pull",&json!({"status":"passed","builder_pull_policy":"missing","builder_image_local_present":1,"builder_image_pull_attempted":true})).is_err());
    assert!(check("unknown", &json!({})).is_err());
}
#[test]
fn portable_result_retains_full_platform_and_first_artifact_contract() {
    let summary = json!({"status":"passed","resolved_commit":"revision","command":"cd -- '.' && env -i PATH=\"${PATH-}\" 'printf' 'portable-ok'"});
    let result = json!({"revision":"revision","platform":{"os":"windows","architecture":"x86_64","native":false,"qualification":"fixture"},"resource_budget":{"cpu_cores":4},"artifact_policy":{"paths":["summary.json"]},"fallback":{"policy":"offer_local"},"artifact_digests":[{"path":"summary.json"}]});
    assert!(check_portable(&summary, &result, "revision").is_ok());
    for key in result.as_object().unwrap().keys() {
        let mut bad = result.clone();
        bad.as_object_mut().unwrap().remove(key);
        assert!(check_portable(&summary, &bad, "revision").is_err(), "{key}");
    }
    for key in summary.as_object().unwrap().keys() {
        let mut bad = summary.clone();
        bad.as_object_mut().unwrap().remove(key);
        assert!(check_portable(&bad, &result, "revision").is_err(), "{key}");
    }
    let mut bad = result.clone();
    bad["platform"]["extra"] = json!(true);
    assert!(check_portable(&summary, &bad, "revision").is_err());
    let mut numeric = result.clone();
    numeric["platform"]["native"] = json!(0);
    numeric["resource_budget"]["cpu_cores"] = json!(4.0);
    assert!(check_portable(&summary, &numeric, "revision").is_ok());
    let mut bad = result.clone();
    bad["artifact_digests"] = json!({"0":{"path":"summary.json"}});
    assert!(check_portable(&summary, &bad, "revision").is_err());
}
#[test]
fn cli_creates_private_data_without_overwrite_or_stdout_and_refuses_unknown_action() {
    let tmp = tempfile::tempdir().unwrap();
    let output = tmp.path().join("request");
    let binary = env!("CARGO_BIN_EXE_adl-public-contracts");
    let first = Command::new(binary)
        .args(["nessus-fixture", "request"])
        .arg(&output)
        .arg("revision")
        .output()
        .unwrap();
    assert!(first.status.success());
    assert!(first.stdout.is_empty());
    assert!(first.stderr.is_empty());
    let bytes = fs::read(&output).unwrap();
    assert!(bytes.is_ascii());
    assert!(String::from_utf8_lossy(&bytes).contains(r#""command_profile":{"argv":["printf","portable-ok"],"working_directory":".","environment_allowlist":["PATH"]}"#));
    assert_eq!(
        serde_json::from_slice::<Value>(&bytes).unwrap(),
        request("revision").unwrap()
    );
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            fs::metadata(&output).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }
    let repeated = Command::new(binary)
        .args(["nessus-fixture", "request"])
        .arg(&output)
        .arg("other")
        .output()
        .unwrap();
    assert!(!repeated.status.success());
    assert!(repeated.stdout.is_empty());
    assert_eq!(fs::read(&output).unwrap(), bytes);
    let unknown = Command::new(binary)
        .args(["nessus-fixture", "execute"])
        .output()
        .unwrap();
    assert!(!unknown.status.success());
    assert!(unknown.stdout.is_empty());
}

#[cfg(unix)]
#[test]
fn shell_fakes_require_exact_native_selection_and_protocol_tuple() {
    use adl_public_contracts::{executable, root};
    let binary = env!("CARGO_BIN_EXE_adl-public-contracts");
    for name in [
        "test_run_nessus_remote_validation.sh",
        "test_run_validation_manager_nessus_lane.sh",
    ] {
        let script = fs::read_to_string(root().join("adl/tools").join(name)).unwrap();
        let tmp = tempfile::tempdir().unwrap();
        let fake = tmp.path().join("cargo");
        let cargo = script
            .split("cat >\"$fake_bin/cargo\" <<'EOF'\n")
            .nth(1)
            .unwrap()
            .split("\nEOF\n")
            .next()
            .unwrap();
        executable(&fake, cargo).unwrap();
        for (args, code) in [
            (
                vec![
                    "run",
                    "--manifest-path",
                    "fixture-manifest",
                    "--bin",
                    "adl-public-contracts",
                    "--",
                    "nessus-lane-data",
                    "unix-ms",
                ],
                0,
            ),
            (vec!["run", "--", "nessus-lane-data", "unix-ms"], 92),
            (
                vec![
                    "run",
                    "--manifest-path",
                    "fixture-manifest",
                    "--",
                    "nessus-lane-data",
                    "unix-ms",
                ],
                92,
            ),
            (
                vec![
                    "run",
                    "--manifest-path",
                    "wrong",
                    "--bin",
                    "adl-public-contracts",
                    "--",
                    "nessus-lane-data",
                    "unix-ms",
                ],
                92,
            ),
            (
                vec![
                    "run",
                    "--manifest-path",
                    "fixture-manifest",
                    "--bin",
                    "adl-public-contracts",
                    "--",
                    "execute",
                ],
                92,
            ),
        ] {
            let output = Command::new("/bin/bash")
                .arg(&fake)
                .args(args)
                .env("ADL_NESSUS_FIXTURE_NATIVE_MANIFEST", "fixture-manifest")
                .env("ADL_NESSUS_FIXTURE_NATIVE_HELPER", binary)
                .output()
                .unwrap();
            assert_eq!(output.status.code(), Some(code));
            if code != 0 {
                assert!(output.stdout.is_empty());
            }
        }
        let timeout = script
            .split("cat >\"$fake_bin/timeout\" <<'EOF'\n")
            .nth(1)
            .unwrap()
            .split("\nEOF\n")
            .next()
            .unwrap();
        let fake = tmp.path().join("timeout");
        executable(&fake, timeout).unwrap();
        for (args, code) in [
            (vec!["5", binary, "nessus-bootstrap", "protocol"], 0),
            (vec!["5", "/bin/echo", "unexpected"], 92),
            (
                vec!["5", binary, "nessus-bootstrap", "protocol", "extra"],
                92,
            ),
            (vec!["6", binary, "nessus-bootstrap", "protocol"], 92),
        ] {
            let output = Command::new("/bin/bash")
                .arg(&fake)
                .args(args)
                .env("ADL_NESSUS_FIXTURE_NATIVE_HELPER", binary)
                .output()
                .unwrap();
            assert_eq!(output.status.code(), Some(code));
            if code == 0 {
                assert_eq!(output.stdout, b"adl.nessus.bootstrap_data.v1\n");
            } else {
                assert!(output.stdout.is_empty());
            }
        }
    }
}
