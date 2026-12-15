use adl_public_contracts::nessus_lane_data::{rewrite, selected};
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
