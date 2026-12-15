//! Read-only Rust line-count report; no compilation or test execution.
use anyhow::{ensure, Context, Result};
use std::{
    collections::BTreeSet,
    fs,
    path::{Component, Path, PathBuf},
};
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub path: String,
    pub lines: usize,
    pub level: &'static str,
}
pub(crate) fn normalized(path: &Path) -> PathBuf {
    let result: PathBuf = path
        .components()
        .filter(|c| !matches!(c, Component::CurDir))
        .collect();
    if result.as_os_str().is_empty() {
        PathBuf::from(".")
    } else {
        result
    }
}
fn walk(
    root: &Path,
    path: &Path,
    seen: &mut BTreeSet<PathBuf>,
    paths: &mut Vec<PathBuf>,
) -> Result<()> {
    let metadata = fs::symlink_metadata(path)?;
    if metadata.is_dir() || (path == root && path.is_dir()) {
        let mut entries = fs::read_dir(path)?
            .map(|e| e.map(|e| e.path()))
            .collect::<std::io::Result<Vec<_>>>()?;
        entries.sort();
        for entry in entries {
            walk(root, &entry, seen, paths)?
        }
    } else if path
        .file_name()
        .is_some_and(|s| s.to_string_lossy().ends_with(".rs"))
    {
        // Python's recursive glob never descends through directory aliases. Explicit
        // file aliases must stay inside their selected scan root.
        if metadata.file_type().is_symlink() {
            let target = path.canonicalize()?;
            if target.is_dir() {
                return Ok(());
            }
            ensure!(
                target.starts_with(root.canonicalize()?),
                "Rust source alias escapes selected scan root"
            )
        }
        ensure!(path.is_file(), "Rust source is not a regular file");
        if seen.insert(normalized(path)) {
            paths.push(normalized(path))
        }
    }
    Ok(())
}
pub(crate) fn collect_files(roots: &[PathBuf]) -> Result<Vec<(PathBuf, usize)>> {
    for root in roots {
        ensure!(
            root.is_dir(),
            "Scan root does not exist: {}",
            root.display()
        );
    }
    let roots = roots.iter().map(|p| normalized(p)).collect::<Vec<_>>();
    let mut paths = vec![];
    let mut seen = BTreeSet::new();
    for root in &roots {
        ensure!(
            root.is_dir(),
            "Scan root does not exist: {}",
            root.display()
        );
        walk(root, root, &mut seen, &mut paths)?
    }
    let mut rows = vec![];
    for path in paths {
        let text = fs::read_to_string(&path)?
            .replace("\r\n", "\n")
            .replace('\r', "\n");
        let lines = text.lines().count();
        rows.push((path, lines));
    }
    Ok(rows)
}
pub fn report(
    roots: &[PathBuf],
    watch: i64,
    review: i64,
    rationale: i64,
    tsv: bool,
) -> Result<String> {
    use std::fmt::Write;
    let files = collect_files(roots)?;
    let roots = roots.iter().map(|p| normalized(p)).collect::<Vec<_>>();
    let mut rows = vec![];
    for (path, lines) in files {
        if (lines as i128) < watch as i128 {
            continue;
        }
        rows.push(Row {
            path: path.to_string_lossy().into_owned(),
            lines,
            level: if lines as i128 >= rationale as i128 {
                "RATIONALE"
            } else if lines as i128 >= review as i128 {
                "REVIEW"
            } else {
                "WATCH"
            },
        })
    }
    rows.sort_by(|a, b| b.lines.cmp(&a.lines).then(a.path.cmp(&b.path)));
    let mut out = String::new();
    if tsv {
        out.push_str("path\tloc\tlevel\n");
        for row in rows {
            writeln!(out, "{}\t{}\t{}", row.path, row.lines, row.level)?
        }
        return Ok(out);
    }
    writeln!(out,"Rust module size watch report\nscan roots: {}\nthresholds: watch>={watch}, review>={review}, rationale>={rationale}\n",roots.iter().map(|r|r.to_string_lossy()).collect::<Vec<_>>().join(", "))?;
    if rows.is_empty() {
        out.push_str("No modules exceeded the configured watch threshold.\n");
        return Ok(out);
    }
    let path_width = rows
        .iter()
        .map(|r| r.path.chars().count())
        .max()
        .unwrap()
        .max(4);
    let loc_width = rows
        .iter()
        .map(|r| r.lines.to_string().len())
        .max()
        .unwrap()
        .max(3);
    let level_width = rows.iter().map(|r| r.level.len()).max().unwrap().max(5);
    writeln!(
        out,
        "{:<path_width$}  {:>loc_width$}  {:<level_width$}",
        "Path", "LoC", "Level"
    )?;
    writeln!(
        out,
        "{}  {}  {}",
        "-".repeat(path_width),
        "-".repeat(loc_width),
        "-".repeat(level_width)
    )?;
    for r in rows {
        writeln!(
            out,
            "{:<path_width$}  {:>loc_width$}  {:<level_width$}",
            r.path, r.lines, r.level
        )?
    }
    Ok(out)
}
pub fn cli(args: &[String]) -> Result<i32> {
    let mut roots = vec![];
    let mut watch = 800;
    let mut review = 1000;
    let mut rationale = 1500;
    let mut format = "table".to_owned();
    let mut i = 0;
    while i < args.len() {
        let key = &args[i];
        if matches!(key.as_str(), "-h" | "--help") {
            println!("usage: report-large-rust-modules [--root PATH] [--threshold-watch N] [--threshold-review N] [--threshold-rationale N] [--format table|tsv]\nRead-only module size report, not a CI size gate.");
            return Ok(0);
        }
        let value = args.get(i + 1).context("missing option value")?;
        match key.as_str() {
            "--root" => roots.push(PathBuf::from(value)),
            "--threshold-watch" => watch = value.parse().context("invalid watch threshold")?,
            "--threshold-review" => review = value.parse().context("invalid review threshold")?,
            "--threshold-rationale" => {
                rationale = value.parse().context("invalid rationale threshold")?
            }
            "--format" => format = value.clone(),
            _ => anyhow::bail!("Unknown argument: {key}"),
        };
        i += 2
    }
    if roots.is_empty() {
        roots = vec![PathBuf::from("adl/src"), PathBuf::from("adl/tests")]
    }
    ensure!(
        matches!(format.as_str(), "table" | "tsv"),
        "Unsupported format: {format}"
    );
    print!(
        "{}",
        report(&roots, watch, review, rationale, format == "tsv")?
    );
    Ok(0)
}
