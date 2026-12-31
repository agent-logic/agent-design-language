pub mod adapter_evidence;
pub mod archive;
pub mod bridge_proof;
pub mod ccc;
pub mod codefriend;
pub mod command_scan;
pub mod compatibility;
pub mod demo_coverage;
pub mod distribution;
pub mod document_packets;
pub mod durable_history;
pub mod first_proof;
pub mod gcp_diagram;
pub mod ghb_contract;
pub mod ghb_distribution;
pub mod ghb_spec;
pub mod install;
pub mod install_validator;
pub mod merge_packet;
pub mod packet_truth;
pub mod planning_template;
pub mod portable;
pub mod pr_stack;
pub mod prompt_schemas;
pub mod public_docs;
pub mod pvf_manifest;
pub mod pvf_runner;
pub mod quality_surfaces;
pub mod records_hygiene;
pub mod release_version;
pub mod repo_quality;
pub mod repo_review_fixture;
pub mod retained_packets;
pub mod revision_inventory;
pub mod runtime_owner;
pub mod runtime_qualification;
pub mod session;
pub mod signed_remote_steps;
pub mod tool_registry;
pub mod transpiler;
pub mod uts_install;
pub mod validation_inventory;
pub mod validation_selector;
pub mod warm_cache;
// Native public consumer contracts. Synthetic owner fixtures never imply qualification.
use anyhow::{bail, Context, Result};
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};
pub mod dispatch;
pub fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}
/// Public validator source context; this does not admit lifecycle authority.
/// The prefix is parsed before local options so option values remain data.
pub(crate) fn repository_context(args: &[String]) -> Result<(PathBuf, &[String])> {
    let (path, remaining) = if args.first().is_some_and(|a| a == "--repo-root") {
        let value = args.get(1).context("--repo-root requires a directory")?;
        anyhow::ensure!(
            !value.is_empty() && !value.starts_with("--"),
            "--repo-root requires a directory"
        );
        (PathBuf::from(value), &args[2..])
    } else if let Some(value) = args.first().and_then(|a| a.strip_prefix("--repo-root=")) {
        anyhow::ensure!(!value.is_empty(), "--repo-root requires a directory");
        (PathBuf::from(value), &args[1..])
    } else {
        (root(), args)
    };
    let path = path
        .canonicalize()
        .context("repository context unavailable")?;
    anyhow::ensure!(path.is_dir(), "repository context must be a directory");
    Ok((path, remaining))
}
pub fn env() -> BTreeMap<String, String> {
    std::env::vars()
        .filter(|(k, _)| !k.starts_with("ADL_"))
        .collect()
}
pub fn text(o: &Output) -> (String, String) {
    (
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
    )
}
pub fn invoke(
    binary: &Path,
    cwd: &Path,
    args: &[&str],
    env: &BTreeMap<String, String>,
) -> Result<Output> {
    Command::new(binary)
        .args(args)
        .current_dir(cwd)
        .env_clear()
        .envs(env)
        .output()
        .context("invoke public CLI")
}
pub fn executable(path: &Path, text: &str) -> Result<()> {
    fs::write(path, text)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o755))?;
    }
    Ok(())
}
pub fn host() -> Result<String> {
    let o = Command::new("rustc").arg("-vV").output()?;
    if !o.status.success() {
        bail!("rustc host observation failed");
    }
    String::from_utf8(o.stdout)?
        .lines()
        .find_map(|s| s.strip_prefix("host: ").map(str::to_owned))
        .context("host target missing")
}
pub struct RuntimeFixture {
    pub _temp: tempfile::TempDir,
    pub root: PathBuf,
    pub prefix: PathBuf,
    pub package: PathBuf,
    pub executable: PathBuf,
    pub identity: String,
    pub manifest: Value,
}
impl RuntimeFixture {
    pub fn new() -> Result<Self> {
        let tmp = tempfile::tempdir()?;
        let root = fs::canonicalize(tmp.path())?;
        let prefix = root.join("installed");
        let identity = "a".repeat(64);
        let package = prefix.join("versions").join(&identity);
        fs::create_dir_all(package.join("bin"))?;
        let executable_path = package.join("bin/adl-runtime");
        executable(
            &executable_path,
            "#!/bin/sh\nprintf '%s\\n' \"$@\"\nprintf 'fixture-stderr\\n' >&2\nexit 17\n",
        )?;
        fs::write(package.join("archive.sha256"), format!("{identity}\n"))?;
        fs::write(
            package.join("archive.tar"),
            b"synthetic unqualified test receipt",
        )?;
        let manifest = json!({"schema":"runtime.local-package.v1","target":host()?,"files":{"bin/adl-runtime":{"mode":493,"sha256":"b".repeat(64)}}});
        #[cfg(unix)]
        std::os::unix::fs::symlink(format!("versions/{identity}"), prefix.join("current"))?;
        let f = Self {
            _temp: tmp,
            root,
            prefix,
            package,
            executable: executable_path,
            identity,
            manifest,
        };
        f.write()?;
        Ok(f)
    }
    pub fn write(&self) -> Result<()> {
        fs::write(
            self.package.join("manifest.json"),
            self.manifest.to_string(),
        )?;
        Ok(())
    }
    pub fn selected(&self) -> BTreeMap<String, String> {
        let mut e = env();
        e.insert(
            "ADL_RUNTIME_INSTALL_PREFIX".into(),
            self.prefix.to_string_lossy().into_owned(),
        );
        e.insert("ADL_RUNTIME_ARCHIVE_SHA256".into(), self.identity.clone());
        e
    }
}

pub mod validation_manager;

pub mod module_sizes;

pub mod arxiv_workflow;

pub mod polis_status;

pub mod merge_gate_data;

pub mod module_navigability;

pub mod quality_gate_status;

pub mod demo_server;
pub mod nessus_bootstrap;
pub mod nessus_lane_data;
pub mod nessus_portable_data;
pub mod nessus_summary;
pub mod worktree_issue_states;

#[cfg(test)]
mod repository_context_tests {
    use super::*;
    #[test]
    fn explicit_context_preserves_option_values_and_refuses_missing_directories() {
        let dir = tempfile::tempdir().unwrap();
        let selected = dir.path().join("source with space=field");
        fs::create_dir(&selected).unwrap();
        let args = vec![
            "--repo-root".into(),
            selected.to_string_lossy().into_owned(),
            "--changed-files".into(),
            "--repo-root".into(),
            "--json".into(),
        ];
        let (root, remaining) = repository_context(&args).unwrap();
        assert_eq!(root, selected.canonicalize().unwrap());
        assert_eq!(remaining, &args[2..]);
        let attached = vec![
            format!("--repo-root={}", selected.display()),
            "--json".into(),
        ];
        assert_eq!(repository_context(&attached).unwrap().1, &attached[1..]);
        for bad in [
            vec!["--repo-root".into()],
            vec!["--repo-root".into(), "--run".into()],
            vec!["--repo-root=".into()],
        ] {
            assert!(repository_context(&bad).is_err());
        }
        let file = dir.path().join("file");
        fs::write(&file, []).unwrap();
        assert!(
            repository_context(&["--repo-root".into(), file.to_string_lossy().into_owned()])
                .is_err()
        );
    }
}

pub mod nessus_fixture;
