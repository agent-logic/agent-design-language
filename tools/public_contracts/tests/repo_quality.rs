//! PVF local_contract: deterministic native CLI diagnostic exits; tiny local subprocess.
use std::process::Command;
fn run(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_adl-public-contracts"))
        .arg("repo-quality-staleness")
        .args(args)
        .output()
        .unwrap()
}
#[test]
fn help_and_usage_exit_classes() {
    for help in ["--help", "-h"] {
        let out = run(&[help]);
        assert_eq!(out.status.code(), Some(0));
        assert!(String::from_utf8_lossy(&out.stdout).contains("usage:"));
    }
    for args in [
        vec![],
        vec!["--milestone"],
        vec!["--unknown", "value"],
        vec!["--milestone", "v0.1", "--mode", "unknown"],
    ] {
        let out = run(&args);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(String::from_utf8_lossy(&out.stderr).contains("usage:"));
    }
}
#[test]
fn equals_option_form_reaches_validation() {
    let out = run(&["--milestone=missing-fixture-milestone", "--mode=planned"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stdout)
        .contains("FAIL repo-quality-staleness milestone directory exists:"));
}
