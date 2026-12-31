//! PVF local_contract: deterministic retained outcome correspondence, small
//! CPU/filesystem, no signing/provider/remote effects; required #1352 port proof.
use adl_public_contracts::signed_remote_steps::verify;
use std::fs;

#[test]
fn both_original_outcomes_are_required_and_last_row_wins() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("steps.json");
    for (body, accepted) in [
        (
            r#"[{"step_id":"remote.mid","status":"success"},{"step_id":"local.last","status":"success"}]"#,
            true,
        ),
        (r#"[{"step_id":"remote.mid","status":"success"}]"#, false),
        (
            r#"[{"step_id":"remote.mid","status":"failed"},{"step_id":"local.last","status":"success"}]"#,
            false,
        ),
        (
            r#"[{"step_id":"remote.mid","status":"success"},{"step_id":"local.last","status":"success"},{"step_id":"remote.mid","status":"failed"}]"#,
            false,
        ),
        (
            r#"[{"step_id":"remote.mid","status":"failed"},{"step_id":"remote.mid","status":"success"},{"step_id":"local.last","status":"success"}]"#,
            true,
        ),
        (
            r#"[{"step_id":"remote.mid","status":true},{"step_id":"local.last","status":"success"}]"#,
            false,
        ),
        ("{}", false),
        (
            r#"[{"step_id":"remote.mid","status":"success"},{"step_id":"local.last","status":"success"},null]"#,
            false,
        ),
        (
            r#"[{"step_id":"remote.mid","status":"success"},{"step_id":"local.last","status":"success"},{"step_id":[]}]"#,
            false,
        ),
        ("not json", false),
    ] {
        fs::write(&path, body).unwrap();
        assert_eq!(verify(&path).is_ok(), accepted, "{body}");
    }
    fs::remove_file(&path).unwrap();
    assert!(verify(&path).is_err());
}
