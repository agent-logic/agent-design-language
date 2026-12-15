//! PVF: local line/cluster metadata only, no refactor or project execution proof.
use adl_public_contracts::{module_navigability::report, root};
use std::{fs, path::Path, process::Command};
fn write(root: &Path, path: &str, text: &str) {
    let p = root.join(path);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, text).unwrap()
}
#[test]
fn clusters_totals_ties_hidden_files_and_python_slice_semantics() {
    let tmp = tempfile::tempdir().unwrap();
    let r = tmp.path();
    write(r, "a.rs", "a\r\nb\rc\nlast");
    write(r, "b.rs", "1\n2\n");
    write(r, "one/c.rs", "1\n2\n");
    write(r, "one/deep/d.rs", "1\n");
    write(r, "two/e.rs", "1\n2\n3\n");
    write(r, ".rs", "");
    let text = report(r, 25, true).unwrap();
    assert!(text.contains("total_rust_files\t6\n"));
    assert!(text.contains("total_rust_loc\t12\n"));
    let files = text
        .lines()
        .filter(|s| s.starts_with("top_file\t"))
        .collect::<Vec<_>>();
    assert_eq!(files.len(), 6);
    assert!(files[0].ends_with("a.rs\t4"));
    assert!(files[2].ends_with("b.rs\t2"));
    let clusters = text
        .lines()
        .filter(|s| s.starts_with("top_cluster\t"))
        .collect::<Vec<_>>();
    assert_eq!(clusters.len(), 3);
    assert!(clusters[0].ends_with("\t3\t6"));
    assert!(clusters[1].contains("/one\t2\t3"));
    assert_eq!(
        report(r, -1, true)
            .unwrap()
            .lines()
            .filter(|s| s.starts_with("top_file\t"))
            .count(),
        5
    );
    assert_eq!(
        report(r, 0, true)
            .unwrap()
            .lines()
            .filter(|s| s.starts_with("top_"))
            .count(),
        0
    );
    assert_eq!(
        report(r, i64::MIN, true)
            .unwrap()
            .lines()
            .filter(|s| s.starts_with("top_"))
            .count(),
        0
    );
}
#[test]
fn retained_actual_source_test_obligations_hold() {
    let text = report(&root().join("adl/src"), 5, true).unwrap();
    let rows = text.lines().collect::<Vec<_>>();
    assert!(rows.contains(&"schema\tadl.module_navigability_report.v1"));
    let total = |key: &str| {
        rows.iter()
            .find_map(|line| line.strip_prefix(&format!("{key}\t")))
            .unwrap()
            .parse::<usize>()
            .unwrap()
    };
    let files = total("total_rust_files");
    assert!(files > 0);
    assert!(total("total_rust_loc") > files);
    assert!(rows.iter().any(|r| r.starts_with("top_file\t")));
    assert!(rows.iter().any(|r| r.starts_with("top_cluster\t")));
}
#[test]
fn cli_relative_dot_root_unicode_table_and_usage() {
    let binary = env!("CARGO_BIN_EXE_adl-public-contracts");
    let tmp = tempfile::tempdir().unwrap();
    write(tmp.path(), "é.rs", "a\nb");
    write(tmp.path(), "nested/x.rs", "a\n");
    let out = Command::new(binary)
        .args([
            "report-module-navigability",
            "--root",
            ".",
            "--top",
            "2",
            "--format",
            "tsv",
        ])
        .current_dir(tmp.path())
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains("root\t.\n"));
    assert!(text.contains("top_file\té.rs\t2\n"));
    assert!(text.contains("top_cluster\t.\t1\t2\n"));
    assert!(text.contains("top_cluster\tnested\t1\t1\n"));
    let table = report(tmp.path(), 0, false).unwrap();
    assert!(table.contains("Top file hotspots\nPath  LoC\n----  ---\n\nTop directory clusters\nPath  Files  LoC\n----  -----  ---\n"));
    for args in [
        vec!["--format", "bad"],
        vec!["--top", "bad"],
        vec!["--root", "missing"],
        vec!["--top"],
        vec!["--unknown"],
    ] {
        assert_eq!(
            Command::new(binary)
                .arg("report-module-navigability")
                .args(args)
                .current_dir(tmp.path())
                .output()
                .unwrap()
                .status
                .code(),
            Some(2)
        );
    }
}
