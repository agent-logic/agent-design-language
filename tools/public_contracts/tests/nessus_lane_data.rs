use adl_public_contracts::nessus_lane_data::{portable_field, rewrite, selected};
use serde_json::json;
use std::fs;
#[cfg(unix)]
#[test]
fn staged_log_publication_keeps_file_bytes_exclusions_and_destination_modes() {
    use adl_public_contracts::nessus_lane_data::publish_logs;
    use std::os::unix::fs::PermissionsExt;
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("source");
    let dest = tmp.path().join("dest");
    fs::create_dir(&source).unwrap();
    fs::create_dir(&dest).unwrap();
    fs::write(source.join("visible.bin"), [0, 255, 10]).unwrap();
    fs::set_permissions(
        source.join("visible.bin"),
        fs::Permissions::from_mode(0o700),
    )
    .unwrap();
    fs::write(source.join(".hidden"), "hidden").unwrap();
    fs::write(source.join("existing"), "new bytes").unwrap();
    fs::write(dest.join("existing"), "old bytes").unwrap();
    fs::set_permissions(dest.join("existing"), fs::Permissions::from_mode(0o640)).unwrap();
    fs::write(dest.join("untouched"), "keep").unwrap();
    fs::create_dir(source.join("nested")).unwrap();
    fs::write(source.join("nested/ignored"), "nested").unwrap();
    for name in ["runner.pid", "cancel.request", "timeout.request"] {
        fs::write(source.join(name), "control").unwrap();
    }
    assert_eq!(publish_logs(&source, &dest).unwrap(), 3);
    assert_eq!(fs::read(dest.join("visible.bin")).unwrap(), [0, 255, 10]);
    assert_eq!(fs::read_to_string(dest.join(".hidden")).unwrap(), "hidden");
    assert_eq!(
        fs::read_to_string(dest.join("existing")).unwrap(),
        "new bytes"
    );
    assert_eq!(fs::read_to_string(dest.join("untouched")).unwrap(), "keep");
    assert_eq!(
        fs::metadata(dest.join("existing"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o640
    );
    assert_eq!(
        fs::metadata(dest.join("visible.bin"))
            .unwrap()
            .permissions()
            .mode()
            & 0o111,
        0
    );
    for name in ["runner.pid", "cancel.request", "timeout.request", "nested"] {
        assert!(!dest.join(name).exists());
    }
}

#[cfg(unix)]
#[test]
fn staged_log_publication_refuses_links_and_aliases_before_copying() {
    use adl_public_contracts::nessus_lane_data::publish_logs;
    use std::os::unix::fs::symlink;
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("source");
    let dest = tmp.path().join("dest");
    fs::create_dir(&source).unwrap();
    fs::create_dir(&dest).unwrap();
    fs::write(source.join("ordinary"), "source bytes").unwrap();
    let outside = tmp.path().join("outside");
    fs::write(&outside, "outside bytes").unwrap();
    symlink(&outside, source.join("linked")).unwrap();
    assert!(publish_logs(&source, &dest).is_err());
    assert_eq!(fs::read_dir(&dest).unwrap().count(), 0);
    fs::remove_file(source.join("linked")).unwrap();
    symlink(&outside, dest.join("ordinary")).unwrap();
    assert!(publish_logs(&source, &dest).is_err());
    assert_eq!(fs::read_to_string(&outside).unwrap(), "outside bytes");
    fs::remove_file(dest.join("ordinary")).unwrap();
    fs::hard_link(source.join("ordinary"), dest.join("ordinary")).unwrap();
    assert!(publish_logs(&source, &dest).is_err());
    assert!(publish_logs(&source, &source).is_err());
    assert_eq!(
        fs::read_to_string(source.join("ordinary")).unwrap(),
        "source bytes"
    );
    fs::remove_file(dest.join("ordinary")).unwrap();
    fs::write(source.join("second"), "second source").unwrap();
    fs::hard_link(source.join("second"), dest.join("ordinary")).unwrap();
    assert!(publish_logs(&source, &dest).is_err());
    assert_eq!(
        fs::read_to_string(source.join("second")).unwrap(),
        "second source"
    );
    fs::remove_file(dest.join("ordinary")).unwrap();
    fs::write(dest.join("ordinary"), "destination bytes").unwrap();
    fs::hard_link(dest.join("ordinary"), dest.join("second")).unwrap();
    assert!(publish_logs(&source, &dest).is_err());
    assert_eq!(
        fs::read_to_string(dest.join("ordinary")).unwrap(),
        "destination bytes"
    );
}

#[cfg(unix)]
#[test]
fn staged_log_publication_cli_does_not_emit_log_contents() {
    use std::process::Command;
    let tmp = tempfile::tempdir().unwrap();
    let source = tmp.path().join("source");
    let dest = tmp.path().join("dest");
    fs::create_dir(&source).unwrap();
    fs::create_dir(&dest).unwrap();
    fs::write(source.join("log"), "fixture bytes").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_adl-public-contracts"))
        .args(["nessus-lane-data", "publish-logs"])
        .arg(&source)
        .arg(&dest)
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(output.stdout.is_empty());
    assert!(output.stderr.is_empty());
    assert_eq!(
        fs::read_to_string(dest.join("log")).unwrap(),
        "fixture bytes"
    );
}
#[test]
fn remote_redaction_text_preserves_order_basename_and_newline_semantics() {
    use adl_public_contracts::nessus_lane_data::redact_text;
    let input = format!("/tmp/folder/log.txt arn:aws:fixture:region:123456789012:item 123456789012 i-deadbeef 192.0.2.1 AKIA{} bEaReR fixture.Token= ghp_{} GITHUB_TOKEN=fixture\r\n-----BEGIN TEST PRIVATE KEY-----\rfake\r-----END TEST PRIVATE KEY-----", "A".repeat(16), "x".repeat(20));
    assert_eq!(redact_text(input.as_bytes()), "<machine-path-redacted>/log.txt <aws-arn-redacted> <account-id-redacted> <instance-id-redacted> <ip-address-redacted> <aws-access-key-redacted> bEaReR <credential-redacted> <github-token-redacted> <secret-assignment-redacted>\n<private-key-redacted>");
    assert_eq!(
        redact_text(b"/tmp/a/.. /tmp/a/. /tmp/a//"),
        "<machine-path-redacted>/.. <machine-path-redacted>/a <machine-path-redacted>/a"
    );
    assert_eq!(
        redact_text(b"untouched\xff\r\nend\r"),
        "untouched\u{fffd}\nend\n"
    );
    assert_eq!(redact_text(b""), "");
}

#[test]
fn remote_redaction_keeps_retained_unicode_word_space_and_case_behavior() {
    use adl_public_contracts::nessus_lane_data::redact_text;
    assert_eq!(
        redact_text(b"xGITHUB_TOKEN=GITHUB_TOKEN=example"),
        "xGITHUB_TOKEN=<secret-assignment-redacted>"
    );
    assert_eq!(
        redact_text(b"xBasic Basic example"),
        "xBasic Basic <credential-redacted>"
    );
    assert_eq!(
        redact_text("\u{301}123456789012\u{301}".as_bytes()),
        "\u{301}<account-id-redacted>\u{301}"
    );
    for edge in ["²", "Ⅻ", "α", "_"] {
        let input = format!("{edge}123456789012{edge}");
        assert_eq!(redact_text(input.as_bytes()), input);
    }
    for prefix in ["Basic", "Basİc", "Basıc", "Baſic"] {
        assert_eq!(
            redact_text(format!("{prefix} fixtureİıſK").as_bytes()),
            format!("{prefix} <credential-redacted>")
        );
    }
    for key in [
        "GITHUB_TOKEN",
        "GİTHUB_TOKEN",
        "GıTHUB_TOKEN",
        "OPENAİ_APİ_KEY",
    ] {
        assert_eq!(
            redact_text(format!("{key}=fixture").as_bytes()),
            "<secret-assignment-redacted>"
        );
    }
    for space in ['\u{1c}', '\u{1d}', '\u{1e}', '\u{1f}'] {
        assert_eq!(
            redact_text(format!("/tmp/a{space}b").as_bytes()),
            format!("<machine-path-redacted>/a{space}b")
        );
        assert_eq!(
            redact_text(format!("Basic{space}fixture").as_bytes()),
            "Basic <credential-redacted>"
        );
    }
}

#[test]
fn remote_redaction_cli_writes_exact_transformed_bytes_without_extra_newline() {
    use std::{
        io::Write,
        process::{Command, Stdio},
    };
    let mut child = Command::new(env!("CARGO_BIN_EXE_adl-public-contracts"))
        .args(["nessus-lane-data", "redact-text"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"Basic fixture\r\nend\xff")
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    assert_eq!(
        output.stdout,
        "Basic <credential-redacted>\nend\u{fffd}".as_bytes()
    );
}
#[test]
fn selected_lane_cardinality_and_command_refusal() {
    assert_eq!(
        selected(&json!({"run":[{"command":"bash public.sh"}]})).unwrap(),
        "bash public.sh"
    );
    for value in [
        json!({}),
        json!({"run":[]}),
        json!({"run":[{},{}]}),
        json!({"run":[{}]}),
        json!({"run":[{"command":""}]}),
        json!({"run":null}),
        json!({"run":[{"command":5}]}),
    ] {
        assert!(selected(&value).is_err(), "{value}");
    }
}
#[test]
fn rewrite_preserves_bytes_quotes_repetition_and_refusal() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir
        .path()
        .canonicalize()
        .unwrap()
        .join("changed 'quoted'.txt");
    fs::write(&file, b"M\tfile\n\0\xff").unwrap();
    let quoted = adl_public_contracts::validation_manager::shell_quote(file.to_str().unwrap());
    let result = rewrite(&format!("run --changed {quoted} --again {quoted}"), &file).unwrap();
    assert!(result.contains("printf %s TQlmaWxlCgD/ | base64 -d"));
    assert_eq!(
        result
            .matches(".adl/tmp/validation-manager-nessus-changed-files.txt")
            .count(),
        3
    );
    assert!(!result.contains(dir.path().to_str().unwrap()));
    assert!(rewrite("run without path", &file).is_err());
    assert!(rewrite("run", &dir.path().join("missing")).is_err());
}
#[test]
fn empty_file_transfer_is_explicit_and_data_only() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().canonicalize().unwrap().join("changed.txt");
    fs::write(&file, []).unwrap();
    let result = rewrite(&format!("run {}", file.display()), &file).unwrap();
    assert!(result.contains("printf %s '' | base64 -d"));
}

#[test]
fn portable_plan_fields_preserve_values_and_refuse_untyped_inputs() {
    let plan = json!({"shell_command":"printf '%s' \"quoted\"\nnext λ", "source_ref":"refs/heads/a b", "revision":"abcdef", "resource_budget":{"cpu_cores":2,"memory_mib":4096,"timeout_seconds":72},"cancellation_file":null,"fallback":"disabled"});
    for (field, expected) in [
        ("shell_command", "printf '%s' \"quoted\"\nnext λ"),
        ("source_ref", "refs/heads/a b"),
        ("revision", "abcdef"),
        ("cpu_cores", "2"),
        ("memory_mib", "4096"),
        ("timeout_seconds", "72"),
        ("cancellation_file", ""),
        ("fallback", "disabled"),
    ] {
        assert_eq!(portable_field(&plan, field).unwrap(), expected);
    }
    assert_eq!(portable_field(&json!({}), "cancellation_file").unwrap(), "");
    assert_eq!(
        portable_field(
            &json!({"cancellation_file":"a 'quote'\nλ"}),
            "cancellation_file"
        )
        .unwrap(),
        "a 'quote'\nλ"
    );
    for bad in [json!(null), json!(true), json!(1), json!([]), json!({})] {
        assert!(portable_field(&json!({"shell_command":bad}), "shell_command").is_err());
    }
    for bad in [
        json!(0),
        json!(-1),
        json!(1.5),
        json!(true),
        json!("2"),
        json!(null),
    ] {
        assert!(
            portable_field(&json!({"resource_budget":{"cpu_cores":bad}}), "cpu_cores").is_err()
        );
    }
    assert!(portable_field(&json!({"cancellation_file":false}), "cancellation_file").is_err());
    assert!(portable_field(&plan, "resource_budget").is_err());
}

#[test]
fn portable_field_cli_reads_json_data_and_keeps_output_streams_separate() {
    use std::{
        io::Write,
        process::{Command, Stdio},
    };
    let call = |field: &str, input: &[u8]| {
        let mut child = Command::new(env!("CARGO_BIN_EXE_adl-public-contracts"))
            .args(["nessus-lane-data", "portable-field", field])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(input).unwrap();
        child.wait_with_output().unwrap()
    };
    let output = call(
        "shell_command",
        br#"{"shell_command":"printf 'ruby'; echo python3\nnext"}"#,
    );
    assert!(output.status.success());
    assert_eq!(output.stdout, b"printf 'ruby'; echo python3\nnext\n");
    assert!(output.stderr.is_empty());
    for (field, input) in [
        ("cpu_cores", b"{}".as_slice()),
        ("unknown", b"{}".as_slice()),
        ("shell_command", b"not json".as_slice()),
    ] {
        let output = call(field, input);
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
        assert!(!output.stderr.is_empty());
    }
}

#[test]
fn manager_consumer_contract_preserves_every_original_json_assertion() {
    use adl_public_contracts::nessus_lane_data::verify_manager_run;
    let profile = json!({"run_status":"passed","remote_runner":{"requested":"nessus","decision":"selected"},"run":[{"lane_id":"nessus_remote_validation","local_run":[{"lane_id":"public_source","command":"bash adl/tools/batched_checks.sh"}]}]});
    let summary = json!({"command":"bash adl/tools/batched_checks.sh","git_ref":"origin/main","runner":"nessus","status":"passed"});
    assert!(verify_manager_run(&profile, &summary, "/fixture/changed").is_ok());
    for pointer in [
        "/run_status",
        "/remote_runner/requested",
        "/remote_runner/decision",
        "/run/0/lane_id",
        "/run/0/local_run/0/lane_id",
        "/run/0/local_run/0/command",
    ] {
        let mut bad = profile.clone();
        *bad.pointer_mut(pointer).unwrap() = json!("wrong");
        assert!(verify_manager_run(&bad, &summary, "/fixture/changed").is_err());
    }
    for field in ["command", "git_ref", "runner", "status"] {
        let mut bad = summary.clone();
        bad.as_object_mut().unwrap().remove(field);
        assert!(verify_manager_run(&profile, &bad, "/fixture/changed").is_err());
        bad[field] = json!(true);
        assert!(verify_manager_run(&profile, &bad, "/fixture/changed").is_err());
    }
    let mut indexed_object = profile.clone();
    indexed_object["run"] = json!({"0":profile["run"][0]});
    assert!(verify_manager_run(&indexed_object, &summary, "/fixture/changed").is_err());
    let mut bad = profile.clone();
    bad["run"][0]["local_run"] = json!([]);
    assert!(verify_manager_run(&bad, &summary, "/fixture/changed").is_err());
    assert!(verify_manager_run(&profile, &summary, "batched_checks").is_err());
    assert!(verify_manager_run(&profile, &summary, "").is_err());
    let tmp = tempfile::tempdir().unwrap();
    let p = tmp.path().join("profile");
    let s = tmp.path().join("summary");
    fs::write(&p, serde_json::to_vec(&profile).unwrap()).unwrap();
    fs::write(&s, serde_json::to_vec(&summary).unwrap()).unwrap();
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_adl-public-contracts"))
        .args(["nessus-lane-data", "verify-manager-run"])
        .arg(&p)
        .arg(&s)
        .arg("/fixture/changed")
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(output.stdout.is_empty());
    assert!(output.stderr.is_empty());
    fs::write(&s, b"malformed").unwrap();
    let refused = std::process::Command::new(env!("CARGO_BIN_EXE_adl-public-contracts"))
        .args(["nessus-lane-data", "verify-manager-run"])
        .arg(&p)
        .arg(&s)
        .arg("/fixture/changed")
        .output()
        .unwrap();
    assert_eq!(refused.status.code(), Some(2));
    assert!(refused.stdout.is_empty());
    assert!(!String::from_utf8_lossy(&refused.stderr).contains(tmp.path().to_str().unwrap()));
}
