//! PVF: read-only local line-count metadata, no compilation or workload claim.
use adl_public_contracts::module_sizes::report;
use std::{fs, path::PathBuf, process::Command};
#[test]
fn universal_lines_thresholds_sorting_and_overlapping_roots() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    fs::create_dir(root.join("nested")).unwrap();
    fs::write(root.join("a.rs"), "a\r\nb\rc\nlast").unwrap();
    fs::write(root.join("b.rs"), "1\n2\n3\n").unwrap();
    fs::write(root.join("nested/c.rs"), "1\n2\n3\n").unwrap();
    fs::write(root.join("skip.txt"), "1\n2\n3\n").unwrap();
    fs::write(root.join("empty.rs"), "").unwrap();
    fs::write(root.join(".rs"), "").unwrap();
    let out = report(&[root.to_owned(), root.join("nested")], 3, 4, 8, true).unwrap();
    let rows = out.lines().collect::<Vec<_>>();
    assert_eq!(rows.len(), 4);
    assert!(rows[1].ends_with("a.rs\t4\tREVIEW"));
    assert!(rows[2].ends_with("b.rs\t3\tWATCH"));
    assert!(rows[3].ends_with("c.rs\t3\tWATCH"));
    let table = report(&[root.to_owned()], 100, 200, 300, false).unwrap();
    assert!(table.ends_with("No modules exceeded the configured watch threshold.\n"));
    assert_eq!(
        report(&[root.to_owned()], -1, 0, 0, true)
            .unwrap()
            .lines()
            .count(),
        6
    );
}
#[test]
#[cfg(unix)]
fn explicit_root_aliases_work_but_descendant_directory_aliases_do_not_recurse() {
    use std::os::unix::fs::symlink;
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("root");
    fs::create_dir(&root).unwrap();
    fs::write(root.join("a.rs"), "a\n").unwrap();
    symlink(&root, tmp.path().join("alias")).unwrap();
    symlink(&root, root.join("cycle")).unwrap();
    assert_eq!(
        report(&[tmp.path().join("alias")], 0, 1, 2, true)
            .unwrap()
            .lines()
            .count(),
        2
    );
    fs::write(tmp.path().join("outside.rs"), "x\n").unwrap();
    symlink(tmp.path().join("outside.rs"), root.join("external.rs")).unwrap();
    assert!(report(&[root], 0, 1, 2, true)
        .unwrap_err()
        .to_string()
        .contains("escapes"));
}
#[test]
fn cli_formats_current_directory_and_usage_refusals() {
    let binary = env!("CARGO_BIN_EXE_adl-public-contracts");
    let tmp = tempfile::tempdir().unwrap();
    fs::write(tmp.path().join("a.rs"), "first\nlast").unwrap();
    let args = [
        "report-large-rust-modules",
        "--root",
        ".",
        "--threshold-watch",
        "1",
        "--threshold-review",
        "2",
        "--threshold-rationale",
        "3",
    ];
    let out = Command::new(binary)
        .args(args)
        .args(["--format", "tsv"])
        .current_dir(tmp.path())
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        "path\tloc\tlevel\na.rs\t2\tREVIEW\n"
    );
    for args in [
        vec!["--format", "bad"],
        vec!["--root", "missing"],
        vec!["--threshold-watch", "bad"],
        vec!["--root"],
        vec!["--unknown"],
    ] {
        let out = Command::new(binary)
            .arg("report-large-rust-modules")
            .args(args)
            .current_dir(tmp.path())
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(2));
    }
    assert!(report(&[PathBuf::from("")], 0, 1, 2, true).is_err());
}
