//! Reproduce the proposed diagram from exact official icon archives; no deployment.
use anyhow::{bail, ensure, Context, Result};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{fs, path::Path, process::Command};
pub const DIRECTORY: &str = "docs/planning/codefriend-persistent-environments/gcp";
pub const ICONS: &[&str] = &[
    "cloud_load_balancing",
    "cloud_nat",
    "cloud_router",
    "firestore",
    "pubsub",
    "secret_manager",
    "cloud_dns",
    "cloud_build",
    "cloud_logging",
    "cloud_cdn",
    "cloud_run",
    "cloud_storage",
    "compute_engine",
];
pub fn validate_inventory(spec: &Value) -> Result<()> {
    let icons = spec["icons"]
        .as_object()
        .context("icon inventory missing")?;
    ensure!(
        icons.len() == ICONS.len() && ICONS.iter().all(|key| icons.contains_key(*key)),
        "exact 13-icon inventory required"
    );
    ensure!(
        spec["source"] == "https://cloud.google.com/icons"
            && spec["unmodified"] == true
            && spec["layout"] == "custom SVG derived from PLAN.md",
        "invalid diagram provenance"
    );
    for name in ["core", "legacy"] {
        let expected = if name == "core" {
            "https://services.google.com/fh/files/misc/core-products-icons.zip"
        } else {
            "https://services.google.com/fh/files/misc/google-cloud-legacy-icons.zip"
        };
        ensure!(
            spec["archives"][name]["url"] == expected,
            "unexpected archive origin"
        );
        let sha = spec["archives"][name]["sha256"]
            .as_str()
            .context("archive hash missing")?;
        ensure!(
            sha.len() == 64 && sha.bytes().all(|b| b.is_ascii_hexdigit()),
            "invalid archive hash"
        );
    }
    Ok(())
}
fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
pub(crate) fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let n = (u32::from(chunk[0]) << 16)
            | (u32::from(*chunk.get(1).unwrap_or(&0)) << 8)
            | u32::from(*chunk.get(2).unwrap_or(&0));
        out.push(ALPHABET[((n >> 18) & 63) as usize] as char);
        out.push(ALPHABET[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 {
            ALPHABET[((n >> 6) & 63) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            ALPHABET[(n & 63) as usize] as char
        } else {
            '='
        });
    }
    out
}
pub fn render(core: &Path, legacy: &Path, out: &Path, layout: &str, spec: &Value) -> Result<()> {
    validate_inventory(spec)?;
    // Authenticate whole archives before launching the native archive reader.
    for (name, path) in [("core", core), ("legacy", legacy)] {
        ensure!(path.is_file(), "missing {name} archive");
        ensure!(
            digest(&fs::read(path)?)
                == spec["archives"][name]["sha256"]
                    .as_str()
                    .context("archive hash missing")?,
            "{name} archive differs from reviewed provenance"
        );
    }
    let mut svg = layout.to_owned();
    for (key, row) in spec["icons"]
        .as_object()
        .context("icon inventory missing")?
    {
        let archive = match row["collection"].as_str() {
            Some("core") => core,
            Some("official legacy") => legacy,
            _ => bail!("unknown icon collection"),
        };
        let member = row["member"].as_str().context("icon member missing")?;
        ensure!(
            !member.is_empty()
                && !member.starts_with('-')
                && !member.contains(['*', '?', '[', ']', '\n', '\r', '\0']),
            "unsafe archive member selection"
        );
        // Stream one exact member; never extract paths or interpret SVG contents.
        let archive = fs::canonicalize(archive)?;
        let result = Command::new("/usr/bin/unzip")
            .arg("-p")
            .arg(archive)
            .arg(member)
            .output()?;
        ensure!(
            result.status.success(),
            "native ZIP member read failed: {key}"
        );
        ensure!(
            digest(&result.stdout) == row["sha256"].as_str().context("icon hash missing")?,
            "icon differs from reviewed provenance: {key}"
        );
        svg = svg.replace(
            &format!("{{{{ICON:{key}}}}}"),
            &format!("data:image/svg+xml;base64,{}", base64(&result.stdout)),
        );
    }
    ensure!(!svg.contains("{{ICON:"), "unresolved icon placeholder");
    fs::create_dir_all(out)?;
    fs::write(out.join("GCP_ARCHITECTURE.svg"), svg)?;
    fs::write(
        out.join("ICON_PROVENANCE.json"),
        serde_json::to_string_pretty(spec)? + "\n",
    )?;
    Ok(())
}
pub fn cli(args: &[String]) -> Result<()> {
    let usage = || {
        crate::pr_stack::Usage(
            "usage: gcp-diagram --core-icons ZIP --legacy-icons ZIP [--out DIRECTORY]".into(),
        )
    };
    let args: Vec<String> = args
        .iter()
        .flat_map(|arg| match arg.split_once('=') {
            Some((key, value)) if key.starts_with("--") => vec![key.into(), value.into()],
            _ => vec![arg.clone()],
        })
        .collect();
    let mut core = None;
    let mut legacy = None;
    let mut output = crate::root().join(DIRECTORY);
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--help" || args[i] == "-h" {
            println!("usage: gcp-diagram --core-icons ZIP --legacy-icons ZIP [--out DIRECTORY]");
            return Ok(());
        }
        let value = args.get(i + 1).ok_or_else(usage)?;
        match args[i].as_str() {
            "--core-icons" => core = Some(std::path::PathBuf::from(value)),
            "--legacy-icons" => legacy = Some(std::path::PathBuf::from(value)),
            "--out" => output = value.into(),
            _ => return Err(usage().into()),
        };
        i += 2;
    }
    let root = crate::root().join(DIRECTORY);
    let spec: Value =
        serde_json::from_str(&fs::read_to_string(root.join("ICON_PROVENANCE.json"))?)?;
    render(
        &core.ok_or_else(usage)?,
        &legacy.ok_or_else(usage)?,
        &output,
        &fs::read_to_string(root.join("GCP_ARCHITECTURE.template.svg"))?,
        &spec,
    )
}
