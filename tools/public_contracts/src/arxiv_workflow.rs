//! Retained D9 publication-review packet reproduction. No drafting or submission.
use anyhow::{ensure, Context, Result};
use serde_json::Value;
use std::{
    fs,
    io::Write,
    path::{Component, Path},
};
include!("arxiv_files.rs");
pub fn generate(out: &Path) -> Result<()> {
    if let Some(parent) = out.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent)?
    }
    fs::create_dir(out)
        .with_context(|| format!("demo output must be a new directory: {}", out.display()))?;
    for (relative, bytes) in FILES {
        let path = out.join(relative);
        fs::create_dir_all(path.parent().unwrap())?;
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)?
            .write_all(bytes)?
    }
    Ok(())
}
pub fn audit(root: &Path, out: &Path) -> Result<()> {
    let root = root.canonicalize()?;
    let out = out.canonicalize()?;
    for (relative, expected) in FILES {
        let path = out.join(relative);
        let metadata = fs::symlink_metadata(&path)?;
        ensure!(
            metadata.is_file() && !metadata.file_type().is_symlink(),
            "packet resource is not a regular file: {relative}"
        );
        ensure!(
            path.canonicalize()?.starts_with(&out),
            "packet path escapes output"
        );
        let bytes = fs::read(&path)?;
        ensure!(
            bytes == *expected,
            "retained packet content changed: {relative}"
        );
        let text = std::str::from_utf8(&bytes)?;
        for forbidden in [
            "/Users/",
            "/private/tmp",
            "/tmp/",
            "Bearer ",
            "OPENAI_API_KEY",
            "ANTHROPIC_API_KEY",
            ".adl/",
        ] {
            ensure!(
                !text.contains(forbidden),
                "private/control-plane marker in packet: {relative}"
            )
        }
    }
    let sources: Value = serde_json::from_slice(&fs::read(
        out.join("source_packets/source_packet_manifest.json"),
    )?)?;
    for packet in sources["packets"]
        .as_array()
        .context("source packet array missing")?
    {
        for source in packet["source_refs"]
            .as_array()
            .context("source references missing")?
        {
            let reference = Path::new(source.as_str().context("invalid source reference")?);
            ensure!(
                !reference.is_absolute()
                    && !reference
                        .components()
                        .any(|c| matches!(c, Component::ParentDir)),
                "source reference escapes repository"
            );
            let selected = root.join(reference).canonicalize().with_context(|| {
                format!("missing retained source reference: {}", reference.display())
            })?;
            ensure!(
                selected.starts_with(&root),
                "source reference alias escapes repository"
            );
        }
    }
    Ok(())
}
pub fn cli(args: &[String]) -> Result<i32> {
    ensure!(
        args.len() <= 1,
        "usage: arxiv-workflow [NEW_OUTPUT_DIRECTORY]"
    );
    if args
        .first()
        .is_some_and(|s| matches!(s.as_str(), "--help" | "-h"))
    {
        println!("usage: arxiv-workflow [NEW_OUTPUT_DIRECTORY]\nReproduce the retained publication-review packet; no drafting or submission.");
        return Ok(0);
    }
    let out = args
        .first()
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| super::root().join("artifacts/v0891/arxiv_manuscript_workflow"));
    generate(&out)?;
    println!("arxiv_manuscript_workflow: wrote {}", out.display());
    println!("ArXiv manuscript workflow proof surface under the output directory:\n  demo_manifest.json\n  writer_skill_packet/writer_skill_status.json\n  source_packets/source_packet_manifest.json\n  manuscript_status/three_paper_status.json\n  review/review_gates.json\n  review/claim_boundaries.md");
    Ok(0)
}
