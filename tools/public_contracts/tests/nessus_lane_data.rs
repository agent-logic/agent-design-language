use adl_public_contracts::nessus_lane_data::{portable_field, rewrite, selected};
use serde_json::json;
use std::fs;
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
