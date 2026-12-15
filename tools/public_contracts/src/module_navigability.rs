//! Read-only file and directory-cluster line counts; no refactor safety claim.
use anyhow::{ensure, Context, Result};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};
fn take_len(len: usize, top: i64) -> usize {
    if top >= 0 {
        (top as u64).min(len as u64) as usize
    } else {
        len - (top.unsigned_abs().min(len as u64) as usize)
    }
}
pub fn report(root: &Path, top: i64, tsv: bool) -> Result<String> {
    use super::module_sizes::{collect_files, normalized};
    use std::fmt::Write;
    let files = collect_files(&[root.to_owned()])?;
    let root = normalized(root);
    let total_files = files.len();
    let total_loc = files.iter().map(|(_, n)| n).sum::<usize>();
    let mut clusters = BTreeMap::<PathBuf, (usize, usize)>::new();
    for (path, loc) in &files {
        let parent = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let cluster = if parent == root {
            root.clone()
        } else {
            let relative = if root == Path::new(".") {
                parent
            } else {
                parent.strip_prefix(&root)?
            };
            let first = relative
                .components()
                .next()
                .context("cluster parent missing")?;
            normalized(&root.join(first))
        };
        let entry = clusters.entry(cluster).or_default();
        entry.0 += 1;
        entry.1 += loc;
    }
    let mut files = files
        .into_iter()
        .map(|(p, n)| (p.to_string_lossy().into_owned(), n))
        .collect::<Vec<_>>();
    files.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    files.truncate(take_len(files.len(), top));
    let mut clusters = clusters
        .into_iter()
        .map(|(p, (count, loc))| (p.to_string_lossy().into_owned(), count, loc))
        .collect::<Vec<_>>();
    clusters.sort_by(|a, b| b.2.cmp(&a.2).then(b.1.cmp(&a.1)).then(a.0.cmp(&b.0)));
    clusters.truncate(take_len(clusters.len(), top));
    let mut out = String::new();
    let root = root.to_string_lossy();
    if tsv {
        writeln!(out,"schema\tadl.module_navigability_report.v1\nroot\t{root}\ntotal_rust_files\t{total_files}\ntotal_rust_loc\t{total_loc}\nsection\tpath\tloc")?;
        for (path, loc) in files {
            writeln!(out, "top_file\t{path}\t{loc}")?
        }
        out.push_str("section\tpath\tfiles\tloc\n");
        for (path, count, loc) in clusters {
            writeln!(out, "top_cluster\t{path}\t{count}\t{loc}")?
        }
        return Ok(out);
    }
    writeln!(out,"Rust module navigability report\nschema: adl.module_navigability_report.v1\nroot: {root}\ntotal_rust_files: {total_files}\ntotal_rust_loc: {total_loc}\n\nTop file hotspots")?;
    let width = files
        .iter()
        .map(|(p, _)| p.chars().count())
        .max()
        .unwrap_or(0)
        .max(4);
    let lines = files
        .iter()
        .map(|(_, n)| n.to_string().len())
        .max()
        .unwrap_or(0)
        .max(3);
    writeln!(out, "{:<width$}  {:>lines$}", "Path", "LoC")?;
    writeln!(out, "{}  {}", "-".repeat(width), "-".repeat(lines))?;
    for (path, loc) in files {
        writeln!(out, "{path:<width$}  {loc:>lines$}")?
    }
    out.push_str("\nTop directory clusters\n");
    let width = clusters
        .iter()
        .map(|(p, _, _)| p.chars().count())
        .max()
        .unwrap_or(0)
        .max(4);
    let counts = clusters
        .iter()
        .map(|(_, c, _)| c.to_string().len())
        .max()
        .unwrap_or(0)
        .max(5);
    let lines = clusters
        .iter()
        .map(|(_, _, n)| n.to_string().len())
        .max()
        .unwrap_or(0)
        .max(3);
    writeln!(
        out,
        "{:<width$}  {:>counts$}  {:>lines$}",
        "Path", "Files", "LoC"
    )?;
    writeln!(
        out,
        "{}  {}  {}",
        "-".repeat(width),
        "-".repeat(counts),
        "-".repeat(lines)
    )?;
    for (path, count, loc) in clusters {
        writeln!(out, "{path:<width$}  {count:>counts$}  {loc:>lines$}")?
    }
    Ok(out)
}
pub fn cli(args: &[String]) -> Result<i32> {
    let mut root = PathBuf::from("adl/src");
    let mut top = 25;
    let mut format = "table".to_owned();
    let mut i = 0;
    while i < args.len() {
        let key = &args[i];
        if matches!(key.as_str(), "-h" | "--help") {
            println!("usage: report-module-navigability [--root PATH] [--top N] [--format table|tsv]\nRead-only size/cluster signals; does not decide refactor safety.");
            return Ok(0);
        }
        let value = args.get(i + 1).context("missing option value")?;
        match key.as_str() {
            "--root" => root = PathBuf::from(value),
            "--top" => top = value.parse().context("invalid top count")?,
            "--format" => format = value.clone(),
            _ => anyhow::bail!("Unknown argument: {key}"),
        };
        i += 2
    }
    ensure!(
        matches!(format.as_str(), "table" | "tsv"),
        "Unsupported format: {format}"
    );
    print!("{}", report(&root, top, format == "tsv")?);
    Ok(0)
}
