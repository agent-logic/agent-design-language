//! Immutable-revision local measurement provenance, never behavioral qualification.
use anyhow::{bail, ensure, Context, Result};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
pub const SCHEMA: &str = "adl.revision_validation_inventory.v1";
pub const LEGACY_COLLECTOR: &str =
    "450debce0d1b24ee75a99e81378fbe5b91f823544b00e2dc0c8b25cee9b12ca7";
pub fn profile() -> Value {
    json!({"manifest":"adl/Cargo.toml","package":"adl","features":"default","toolchain":"1.92.0","selection":"tests","test_bodies":"not_run","environment":"configuration_free_allowlist_v1"})
}
pub fn collector_hash() -> String {
    crate::archive::sha(include_bytes!("revision_inventory.rs"))
}
fn at<'a>(v: &'a Value, key: &str) -> Result<&'a Value> {
    v.get(key).with_context(|| format!("missing {key}"))
}
fn text<'a>(v: &'a Value, key: &str) -> Result<&'a str> {
    at(v, key)?
        .as_str()
        .with_context(|| format!("invalid {key}"))
}
fn array<'a>(v: &'a Value, key: &str) -> Result<&'a Vec<Value>> {
    at(v, key)?
        .as_array()
        .with_context(|| format!("invalid {key}"))
}
fn string_set(v: &Value) -> Result<BTreeSet<String>> {
    v.as_array()
        .context("expected string array")?
        .iter()
        .map(|v| v.as_str().map(str::to_owned).context("expected string"))
        .collect()
}
fn git(root: &Path, args: &[&str]) -> Result<Vec<u8>> {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()?;
    ensure!(
        out.status.success(),
        "Git revision observation failed: {}",
        String::from_utf8_lossy(&out.stderr).trim()
    );
    Ok(out.stdout)
}
fn git_text(root: &Path, args: &[&str]) -> Result<String> {
    Ok(String::from_utf8(git(root, args)?)?.trim().into())
}
pub fn identity(repo: &Path, revision: &str) -> Result<Value> {
    ensure!(
        revision.len() == 40
            && revision
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)),
        "revision must be a full immutable commit"
    );
    ensure!(
        git_text(repo, &["rev-parse", &format!("{revision}^{{commit}}")])? == revision,
        "revision is not a commit"
    );
    Ok(
        json!({"commit":revision,"tree":git_text(repo,&["rev-parse",&format!("{revision}^{{tree}}")])?,"manifest_sha256":crate::archive::sha(&git(repo,&["show",&format!("{revision}:adl/Cargo.toml")])?),"lock_sha256":crate::archive::sha(&git(repo,&["show",&format!("{revision}:adl/Cargo.lock")])?)}),
    )
}
fn lines(text: &str) -> Vec<&str> {
    let mut rows = Vec::new();
    let mut start = 0;
    let mut cr = false;
    for (i, c) in text.char_indices() {
        if cr && c == '\n' {
            start = i + 1;
            cr = false;
            continue;
        }
        cr = false;
        if matches!(
            c,
            '\n' | '\r'
                | '\u{b}'
                | '\u{c}'
                | '\u{1c}'
                | '\u{1d}'
                | '\u{1e}'
                | '\u{85}'
                | '\u{2028}'
                | '\u{2029}'
        ) {
            rows.push(&text[start..i]);
            start = i + c.len_utf8();
            cr = c == '\r';
        }
    }
    if start < text.len() {
        rows.push(&text[start..]);
    }
    rows
}
pub fn cases(output: &str) -> Result<Vec<Value>> {
    let pattern = regex::Regex::new(r"^(.+): (test|benchmark)$")?;
    let mut rows = BTreeMap::new();
    for line in lines(output) {
        if let Some(c) = pattern.captures(line) {
            ensure!(
                rows.insert(
                    (c[1].to_owned(), c[2].to_owned()),
                    json!({"name":&c[1],"kind":&c[2]})
                )
                .is_none(),
                "duplicate enumerated case"
            );
        }
    }
    Ok(rows.into_values().collect())
}
fn target_key(target: &Value) -> Result<String> {
    Ok(format!(
        "{}:{}",
        array(target, "kind")?
            .iter()
            .map(|v| v.as_str().context("invalid target kind"))
            .collect::<Result<Vec<_>>>()?
            .join(":"),
        text(target, "name")?
    ))
}
fn package(metadata: &Value) -> Result<&Value> {
    let packages = array(metadata, "packages")?
        .iter()
        .filter(|p| {
            p.get("name") == Some(&json!("adl"))
                && p.get("manifest_path") == Some(&json!("SNAPSHOT/adl/Cargo.toml"))
        })
        .collect::<Vec<_>>();
    ensure!(packages.len() == 1, "wrong package or manifest in metadata");
    Ok(packages[0])
}
fn features(package: &Value) -> Result<BTreeSet<String>> {
    let features = at(package, "features")?
        .as_object()
        .context("invalid features")?;
    let mut enabled = BTreeSet::new();
    if features.contains_key("default") {
        enabled.insert("default".to_owned());
    }
    loop {
        let mut next = enabled.clone();
        for name in &enabled {
            if let Some(values) = features.get(name) {
                next.extend(string_set(values)?);
            }
        }
        if next == enabled {
            break;
        }
        enabled = next;
    }
    Ok(enabled
        .into_iter()
        .filter(|f| features.contains_key(f))
        .collect())
}
fn targets(metadata: &Value) -> Result<Vec<Value>> {
    let package = package(metadata)?;
    let enabled = features(package)?;
    let mut rows = BTreeMap::new();
    for target in array(package, "targets")? {
        let kinds = string_set(at(target, "kind")?)?;
        let required = target
            .get("required-features")
            .cloned()
            .unwrap_or(json!([]));
        let needed = string_set(&required)?;
        let selection = if !["lib", "bin", "test"].iter().any(|k| kinds.contains(*k))
            || at(target, "test")? != &json!(true)
        {
            "outside_tests_selection"
        } else if !needed.is_subset(&enabled) {
            "required_features_disabled"
        } else {
            "selected"
        };
        let key = target_key(target)?;
        let row = json!({"key":key,"name":at(target,"name")?,"kind":at(target,"kind")?,"source":at(target,"src_path")?,"required_features":required,"selection":selection});
        ensure!(
            rows.insert(key, row).is_none(),
            "empty or duplicate registered target set"
        );
    }
    ensure!(!rows.is_empty(), "empty or duplicate registered target set");
    Ok(rows.into_values().collect())
}
fn transcript(directory: &Path, record: &Value) -> Result<BTreeMap<String, String>> {
    let directory = fs::canonicalize(directory)?;
    let mut result = BTreeMap::new();
    for stream in ["stdout", "stderr"] {
        let stream_record = at(record, stream)?;
        let name = text(stream_record, "file")?;
        ensure!(
            crate::archive::safe_name(name) && Path::new(name).components().count() == 1,
            "transcript path escapes inventory directory"
        );
        let path = fs::canonicalize(directory.join(name))?;
        ensure!(
            path.starts_with(&directory),
            "transcript path escapes inventory directory"
        );
        let bytes = fs::read(path)?;
        ensure!(
            crate::archive::sha(&bytes) == text(stream_record, "sha256")?,
            "transcript digest mismatch"
        );
        result.insert(stream.into(), String::from_utf8(bytes)?);
    }
    Ok(result)
}
pub fn derive(directory: &Path, commands: &[Value]) -> Result<Value> {
    let mut records = BTreeMap::new();
    for command in commands {
        ensure!(
            records
                .insert(
                    text(command, "role")?.to_owned(),
                    (command, transcript(directory, command)?)
                )
                .is_none(),
            "duplicate command role"
        );
    }
    for role in ["rustc", "metadata", "build", "doctest"] {
        ensure!(
            records.contains_key(role),
            "missing required command: {role}"
        );
    }
    let expected = BTreeMap::from([
        ("rustc", json!(["rustc", "+1.92.0", "-vV"])),
        (
            "metadata",
            json!([
                "cargo",
                "+1.92.0",
                "metadata",
                "--manifest-path",
                "SNAPSHOT/adl/Cargo.toml",
                "--locked",
                "--no-deps",
                "--format-version",
                "1"
            ]),
        ),
        (
            "build",
            json!([
                "cargo",
                "+1.92.0",
                "test",
                "--manifest-path",
                "SNAPSHOT/adl/Cargo.toml",
                "--locked",
                "--package",
                "adl",
                "--tests",
                "--no-run",
                "--message-format=json"
            ]),
        ),
        (
            "doctest",
            json!([
                "cargo",
                "+1.92.0",
                "test",
                "--manifest-path",
                "SNAPSHOT/adl/Cargo.toml",
                "--locked",
                "--package",
                "adl",
                "--doc",
                "--",
                "--list"
            ]),
        ),
    ]);
    ensure!(
        at(records["metadata"].0, "exit_code")? == &json!(0),
        "metadata process failed; denominator unavailable"
    );
    for (role, argv) in expected {
        ensure!(
            at(records[role].0, "argv")? == &argv,
            "command/profile mismatch: {role}"
        );
    }
    let metadata: Value = serde_json::from_str(&records["metadata"].1["stdout"])?;
    let mut rows = targets(&metadata)?;
    let enabled = features(package(&metadata)?)?;
    let mut artifacts = BTreeMap::new();
    for line in records["build"].1["stdout"].lines() {
        let message: Value = serde_json::from_str(line)?;
        if message.get("reason") == Some(&json!("compiler-artifact"))
            && message.pointer("/profile/test") == Some(&json!(true))
            && message
                .get("executable")
                .and_then(Value::as_str)
                .is_some_and(|s| !s.is_empty())
        {
            ensure!(
                string_set(message.get("features").unwrap_or(&json!([])))? == enabled,
                "artifact feature scope mismatch"
            );
            let target = at(&message, "target")?;
            ensure!(
                artifacts
                    .insert(
                        target_key(target)?,
                        (
                            text(target, "src_path")?.to_owned(),
                            text(&message, "executable")?.to_owned()
                        )
                    )
                    .is_none(),
                "duplicate built harness"
            );
        }
    }
    let mut failures = Vec::new();
    if at(records["build"].0, "exit_code")? != &json!(0) {
        failures.push("build_failed".to_owned());
    }
    if at(records["rustc"].0, "exit_code")? != &json!(0) {
        failures.push("toolchain_failed".into());
    }
    let selected = rows
        .iter()
        .filter(|r| r["selection"] == "selected")
        .map(|r| text(r, "key").map(str::to_owned))
        .collect::<Result<BTreeSet<_>>>()?;
    ensure!(
        artifacts.keys().all(|k| selected.contains(k)),
        "unexpected test harness artifact"
    );
    let mut expected_roles: BTreeSet<String> = ["rustc", "metadata", "build", "doctest"]
        .into_iter()
        .map(str::to_owned)
        .collect();
    for row in &mut rows {
        row["cases"] = Value::Null;
        row["ignored_cases"] = Value::Null;
        row["execution"] = json!("not_run");
        if row["selection"] != "selected" {
            continue;
        }
        let key = text(row, "key")?.to_owned();
        let Some((source, executable)) = artifacts.get(&key) else {
            row["enumeration"] = json!("unavailable");
            failures.push(format!("missing_harness:{key}"));
            continue;
        };
        ensure!(
            source == text(row, "source")?,
            "artifact source differs from registered source"
        );
        row["enumeration"] = json!("listed");
        for (prefix, field, suffix) in [
            ("list:", "cases", vec!["--list", "--format", "terse"]),
            (
                "ignored:",
                "ignored_cases",
                vec!["--list", "--ignored", "--format", "terse"],
            ),
        ] {
            let role = format!("{prefix}{key}");
            expected_roles.insert(role.clone());
            if let Some((command, output)) = records
                .get(&role)
                .filter(|(c, _)| c.get("exit_code") == Some(&json!(0)))
            {
                let mut argv = vec![executable.as_str()];
                argv.extend(suffix);
                ensure!(
                    at(command, "argv")? == &json!(argv),
                    "harness listing command mismatch"
                );
                row[field] = json!(cases(&output["stdout"])?);
            } else {
                row["enumeration"] = json!("unavailable");
                failures.push(format!("listing_failed:{role}"));
            }
        }
        if let (Some(all), Some(ignored)) =
            (row["cases"].as_array(), row["ignored_cases"].as_array())
        {
            ensure!(
                ignored.iter().all(|c| all.contains(c)),
                "ignored case absent from all-case list"
            );
        }
    }
    ensure!(
        records.keys().cloned().collect::<BTreeSet<_>>() == expected_roles,
        "omitted or unexpected command records"
    );
    let doc_ok = records["doctest"].0["exit_code"] == 0;
    let docs = json!({"status":if doc_ok{"listed"}else{"unavailable"},"cases":if doc_ok{json!(cases(&records["doctest"].1["stdout"])?) }else{Value::Null},"execution":"not_run","ignored":"not separately classified by rustdoc list"});
    if !doc_ok {
        failures.push("doctest_list_failed".into());
    }
    let enumerated = rows
        .iter()
        .map(|r| r["cases"].as_array().map(Vec::len).unwrap_or(0))
        .sum::<usize>();
    let ignored = rows
        .iter()
        .map(|r| r["ignored_cases"].as_array().map(Vec::len).unwrap_or(0))
        .sum::<usize>();
    if enumerated == 0 {
        failures.push("no_executable_cases".into());
    }
    failures.sort();
    Ok(
        json!({"counts":{"registered_targets":rows.len(),"selected_targets":selected.len(),"listed_targets":rows.iter().filter(|r|r["enumeration"]=="listed").count(),"enumerated_cases":enumerated,"ignored_cases":ignored,"test_bodies_run":0},"targets":rows,"doctests":docs,"status":if failures.is_empty(){"complete"}else{"incomplete"},"failures":failures}),
    )
}
pub fn verify(repo: &Path, path: &Path, expected: Option<&str>) -> Result<Value> {
    let report: Value = serde_json::from_slice(&fs::read(path)?)?;
    ensure!(
        at(&report, "schema")? == &json!(SCHEMA) && at(&report, "profile")? == &profile(),
        "unsupported schema or mismatched manifest/features/profile"
    );
    let revision = text(at(&report, "identity")?, "commit")?;
    if let Some(expected) = expected {
        ensure!(revision == expected, "wrong revision");
    }
    ensure!(
        at(&report, "identity")? == &identity(repo, revision)?,
        "source identity mismatch"
    );
    let commands = array(&report, "commands")?;
    let rustc = commands
        .iter()
        .filter(|c| c.get("role") == Some(&json!("rustc")))
        .collect::<Vec<_>>();
    ensure!(
        rustc.len() == 1
            && at(&report, "rustc")?
                == &json!(
                    transcript(path.parent().context("inventory parent missing")?, rustc[0])?
                        ["stdout"]
                ),
        "toolchain transcript mismatch"
    );
    let derived = derive(path.parent().unwrap(), commands)?;
    let mut allowed: BTreeSet<&str> = [
        "schema",
        "identity",
        "profile",
        "rustc",
        "commands",
        "limitations",
        "collector_sha256",
    ]
    .into_iter()
    .collect();
    allowed.extend(derived.as_object().unwrap().keys().map(String::as_str));
    let collector = text(&report, "collector_sha256")?;
    ensure!(
        collector == collector_hash() || collector == LEGACY_COLLECTOR,
        "collector source differs from measured implementation"
    );
    ensure!(
        report
            .as_object()
            .context("invalid report")?
            .keys()
            .map(String::as_str)
            .collect::<BTreeSet<_>>()
            == allowed,
        "unsupported claim or missing report field"
    );
    for (key, value) in derived.as_object().unwrap() {
        ensure!(
            report.get(key) == Some(value),
            "derived inventory mismatch: {key}"
        );
    }
    ensure!(
        derived["status"] == "complete",
        "required measurement incomplete"
    );
    Ok(report)
}
pub fn build_environment(
    snapshot: &Path,
    target: &Path,
    jobs: u32,
    inherited: &BTreeMap<String, String>,
) -> Result<BTreeMap<String, String>> {
    let cargo_home = inherited
        .get("CARGO_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".cargo"));
    for directory in snapshot
        .ancestors()
        .map(|p| p.join(".cargo"))
        .chain(std::iter::once(cargo_home))
    {
        for name in ["config", "config.toml"] {
            ensure!(
                !directory.join(name).exists(),
                "undeclared Cargo configuration; select a configuration-free invocation root/home"
            );
        }
    }
    let allowed = [
        "PATH",
        "HOME",
        "USER",
        "TMPDIR",
        "TMP",
        "TEMP",
        "SYSTEMROOT",
        "RUSTUP_HOME",
        "CARGO_HOME",
        "SSL_CERT_FILE",
        "SSL_CERT_DIR",
    ];
    let mut env = inherited
        .iter()
        .filter(|(key, _)| allowed.contains(&key.as_str()))
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect::<BTreeMap<_, _>>();
    env.insert("CARGO_TARGET_DIR".into(), target.to_string_lossy().into());
    env.insert("CARGO_BUILD_JOBS".into(), jobs.to_string());
    env.insert("LC_ALL".into(), "C".into());
    Ok(env)
}
fn resolve(path: &Path) -> Result<PathBuf> {
    if path.exists() {
        return Ok(fs::canonicalize(path)?);
    }
    let absolute = if path.is_absolute() {
        path.to_owned()
    } else {
        std::env::current_dir()?.join(path)
    };
    let parent = absolute.parent().context("invalid path parent")?;
    Ok(resolve(parent)?.join(absolute.file_name().context("invalid path name")?))
}
pub fn verify_snapshot(repo: &Path, revision: &str, snapshot: &Path) -> Result<usize> {
    let entries = git(repo, &["ls-tree", "-rz", revision])?;
    let mut count = 0;
    for entry in entries.split(|b| *b == 0).filter(|e| !e.is_empty()) {
        let tab = entry
            .iter()
            .position(|b| *b == b'\t')
            .context("invalid Git tree entry")?;
        let header = std::str::from_utf8(&entry[..tab])?
            .split_whitespace()
            .collect::<Vec<_>>();
        ensure!(
            header.len() == 3 && header[1] == "blob",
            "non-blob snapshot entry needs explicit handling"
        );
        let path = snapshot.join(std::str::from_utf8(&entry[tab + 1..])?);
        let bytes = if header[0] == "120000" {
            let link = fs::read_link(path)?;
            #[cfg(unix)]
            {
                use std::os::unix::ffi::OsStrExt;
                link.as_os_str().as_bytes().to_vec()
            }
            #[cfg(not(unix))]
            {
                link.to_str()
                    .context("nonUTF8 symlink target")?
                    .as_bytes()
                    .to_vec()
            }
        } else {
            fs::read(path)?
        };
        let mut child = Command::new("git")
            .arg("-C")
            .arg(repo)
            .args(["hash-object", "--stdin"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        let written = child
            .stdin
            .take()
            .context("hash-object input missing")?
            .write_all(&bytes);
        if let Err(error) = written {
            let _ = child.kill();
            let _ = child.wait();
            return Err(error.into());
        }
        let output = child.wait_with_output()?;
        ensure!(
            output.status.success() && String::from_utf8(output.stdout)?.trim() == header[2],
            "snapshot differs from immutable Git blob"
        );
        count += 1;
    }
    Ok(count)
}
pub fn snapshot_link_target(root: &Path, parent: &Path, link: &Path) -> Result<PathBuf> {
    use std::{collections::VecDeque, ffi::OsString, path::Component};
    enum Part {
        Name(OsString),
        Parent,
    }
    fn parts(path: &Path) -> Result<VecDeque<Part>> {
        let mut parts = VecDeque::new();
        for component in path.components() {
            match component {
                Component::Normal(name) => parts.push_back(Part::Name(name.to_owned())),
                Component::ParentDir => parts.push_back(Part::Parent),
                Component::CurDir => {}
                _ => bail!("absolute snapshot symlink"),
            }
        }
        Ok(parts)
    }
    let root = fs::canonicalize(root)?;
    let mut selected = fs::canonicalize(parent)?;
    ensure!(
        selected.starts_with(&root),
        "snapshot link parent escapes root"
    );
    let mut pending = parts(link)?;
    let mut hops = 0;
    while let Some(part) = pending.pop_front() {
        match part {
            Part::Parent => {
                ensure!(
                    selected.pop() && selected.starts_with(&root),
                    "snapshot link escapes archive root"
                );
            }
            Part::Name(name) => {
                let candidate = selected.join(name);
                match fs::symlink_metadata(&candidate) {
                    Ok(metadata) if metadata.file_type().is_symlink() => {
                        hops += 1;
                        ensure!(hops <= 128, "snapshot symlink cycle or resolution bound");
                        let target = fs::read_link(candidate)?;
                        let mut expanded = parts(&target)?;
                        expanded.append(&mut pending);
                        pending = expanded;
                    }
                    Ok(_) => selected = candidate,
                    Err(error)
                        if matches!(
                            error.kind(),
                            std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
                        ) =>
                    {
                        selected = candidate
                    }
                    Err(error) => return Err(error.into()),
                }
            }
        }
    }
    ensure!(
        selected.starts_with(root),
        "snapshot link escapes archive root"
    );
    Ok(selected)
}
pub fn protect_snapshot(snapshot: &Path) -> Result<()> {
    fn protect(path: &Path) -> Result<()> {
        let metadata = fs::symlink_metadata(path)?;
        if metadata.file_type().is_symlink() {
            return Ok(());
        }
        if metadata.is_dir() {
            for entry in fs::read_dir(path)? {
                protect(&entry?.path())?;
            }
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = if metadata.is_dir() || metadata.permissions().mode() & 0o111 != 0 {
                0o555
            } else {
                0o444
            };
            fs::set_permissions(path, fs::Permissions::from_mode(mode))?;
        }
        #[cfg(not(unix))]
        {
            let mut permissions = metadata.permissions();
            permissions.set_readonly(true);
            fs::set_permissions(path, permissions)?;
        }
        Ok(())
    }
    protect(snapshot)
}
pub fn validate_snapshot_links(snapshot: &Path) -> Result<()> {
    fn visit(root: &Path, path: &Path) -> Result<()> {
        let metadata = fs::symlink_metadata(path)?;
        if metadata.file_type().is_symlink() {
            snapshot_link_target(
                root,
                path.parent().context("link parent missing")?,
                &fs::read_link(path)?,
            )?;
        } else if metadata.is_dir() {
            for entry in fs::read_dir(path)? {
                visit(root, &entry?.path())?;
            }
        }
        Ok(())
    }
    let root = fs::canonicalize(snapshot)?;
    visit(&root, &root)
}
pub fn extract_snapshot(repo: &Path, revision: &str, snapshot: &Path) -> Result<()> {
    let root = fs::canonicalize(snapshot)?;
    let bytes = git(repo, &["archive", revision])?;
    let mut archive = tar::Archive::new(bytes.as_slice());
    let mut seen = BTreeSet::new();
    for entry in archive.entries()? {
        let mut entry = entry?;
        if matches!(entry.header().entry_type().as_byte(), b'g' | b'x') {
            continue;
        }
        let name = entry.path()?.into_owned();
        let name_text = name.to_str().context("nonUTF8 snapshot path")?;
        ensure!(
            crate::archive::safe_name(name_text) && seen.insert(name.clone()),
            "unsafe or duplicate snapshot entry"
        );
        let destination = root.join(&name);
        snapshot_link_target(&root, &root, &name)?;
        let parent = destination.parent().context("snapshot parent missing")?;
        fs::create_dir_all(parent)?;
        ensure!(
            fs::canonicalize(parent)?.starts_with(&root),
            "snapshot parent escapes archive root"
        );
        let kind = entry.header().entry_type();
        if kind.is_dir() {
            fs::create_dir_all(destination)?;
        } else if kind.is_file() {
            let mut file = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&destination)?;
            std::io::copy(&mut entry, &mut file)?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                fs::set_permissions(
                    destination,
                    fs::Permissions::from_mode(entry.header().mode()? & 0o777),
                )?;
            }
        } else if kind.is_symlink() {
            let link = entry
                .link_name()?
                .context("symlink target missing")?
                .into_owned();
            ensure!(!link.is_absolute(), "absolute snapshot symlink");
            let _selected = snapshot_link_target(&root, parent, &link)?;
            #[cfg(unix)]
            std::os::unix::fs::symlink(link, destination)?;
            #[cfg(windows)]
            {
                if _selected.is_dir() {
                    std::os::windows::fs::symlink_dir(link, destination)?;
                } else {
                    std::os::windows::fs::symlink_file(link, destination)?;
                }
            }
            #[cfg(not(any(unix, windows)))]
            bail!("snapshot symlinks unsupported on this platform");
        } else {
            bail!("unsupported snapshot archive entry type {}", kind.as_byte());
        }
    }
    validate_snapshot_links(&root)
}
fn write_json(path: &Path, value: &Value) -> Result<()> {
    fs::write(path, serde_json::to_string_pretty(value)? + "\n")?;
    Ok(())
}
fn portable(text: &str, snapshot: &Path, target: &Path) -> String {
    let mut text = text
        .replace(snapshot.to_string_lossy().as_ref(), "SNAPSHOT")
        .replace(target.to_string_lossy().as_ref(), "TARGET");
    if let Ok(home) = std::env::var("HOME") {
        if !home.is_empty() {
            text = text.replace(&home, "HOME");
        }
    }
    text
}
pub fn measurement_text(path: &Path) -> Result<String> {
    Ok(fs::read_to_string(path)?
        .replace("\r\n", "\n")
        .replace('\r', "\n"))
}
fn run_measurement(
    directory: &Path,
    snapshot: &Path,
    target: &Path,
    env: &BTreeMap<String, String>,
    commands: &mut Vec<Value>,
    role: &str,
    argv: &[String],
) -> Result<(i32, String)> {
    ensure!(!argv.is_empty(), "measurement command missing");
    eprintln!("inventory: {role}");
    let index = commands.len();
    let stdout_path = directory.join(format!("{index:03}.stdout"));
    let stderr_path = directory.join(format!("{index:03}.stderr"));
    let stdout = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&stdout_path)?;
    let stderr = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&stderr_path)?;
    let status = Command::new(&argv[0])
        .args(&argv[1..])
        .current_dir(snapshot)
        .env_clear()
        .envs(env)
        .stdout(stdout)
        .stderr(stderr)
        .status()?;
    let raw = measurement_text(&stdout_path)?;
    let mut record = json!({"role":role,"argv":argv.iter().map(|a|portable(a,snapshot,target)).collect::<Vec<_>>(),"exit_code":status.code().unwrap_or(-1)});
    for (stream, path) in [("stdout", stdout_path), ("stderr", stderr_path)] {
        let bytes = portable(&measurement_text(&path)?, snapshot, target).into_bytes();
        fs::write(&path, &bytes)?;
        record[stream] = json!({"file":path.file_name().unwrap().to_str().context("nonUTF8 transcript path")?,"sha256":crate::archive::sha(&bytes)});
    }
    commands.push(record);
    write_json(&directory.join("commands.json"), &json!(commands))?;
    Ok((status.code().unwrap_or(-1), raw))
}
pub fn collect(
    repo: &Path,
    revision: &str,
    directory: &Path,
    target: &Path,
    jobs: u32,
) -> Result<i32> {
    let repo = fs::canonicalize(repo)?;
    let directory = resolve(directory)?;
    let target = resolve(target)?;
    let identity = identity(&repo, revision)?;
    if let Some(parent) = directory.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::create_dir(&directory)?;
    let snapshot = directory.join("snapshot");
    fs::create_dir(&snapshot)?;
    extract_snapshot(&repo, revision, &snapshot)?;
    let blobs = verify_snapshot(&repo, revision, &snapshot)?;
    protect_snapshot(&snapshot)?;
    let env = build_environment(&snapshot, &target, jobs, &std::env::vars().collect())?;
    let mut commands = Vec::new();
    let (_, rustc) = run_measurement(
        &directory,
        &snapshot,
        &target,
        &env,
        &mut commands,
        "rustc",
        &["rustc".into(), "+1.92.0".into(), "-vV".into()],
    )?;
    let manifest = snapshot
        .join("adl/Cargo.toml")
        .to_str()
        .context("nonUTF8 manifest path")?
        .to_owned();
    let metadata = vec![
        "cargo".into(),
        "+1.92.0".into(),
        "metadata".into(),
        "--manifest-path".into(),
        manifest.clone(),
        "--locked".into(),
        "--no-deps".into(),
        "--format-version".into(),
        "1".into(),
    ];
    let (code, _) = run_measurement(
        &directory,
        &snapshot,
        &target,
        &env,
        &mut commands,
        "metadata",
        &metadata,
    )?;
    if code != 0 {
        write_json(
            &directory.join("failure.json"),
            &json!({"status":"incomplete","reason":"metadata_failed","identity":identity}),
        )?;
        bail!("metadata failed; see retained transcript");
    }
    let cargo: toml::Value = toml::from_str(&fs::read_to_string(snapshot.join("adl/Cargo.toml"))?)?;
    for kind in ["lib", "bin", "test"] {
        if let Some(entries) = cargo.get(kind) {
            let entries = if let Some(entries) = entries.as_array() {
                entries.iter().collect::<Vec<_>>()
            } else {
                vec![entries]
            };
            ensure!(!entries.iter().any(|entry|entry.get("harness").and_then(toml::Value::as_bool)==Some(false)),"custom harness requires an explicit enumeration adapter");
        }
    }
    let build = vec![
        "cargo".into(),
        "+1.92.0".into(),
        "test".into(),
        "--manifest-path".into(),
        manifest.clone(),
        "--locked".into(),
        "--package".into(),
        "adl".into(),
        "--tests".into(),
        "--no-run".into(),
        "--message-format=json".into(),
    ];
    let (_, output) = run_measurement(
        &directory,
        &snapshot,
        &target,
        &env,
        &mut commands,
        "build",
        &build,
    )?;
    for line in output.lines() {
        let message: Value = serde_json::from_str(line)?;
        if message.get("reason") == Some(&json!("compiler-artifact"))
            && message.pointer("/profile/test") == Some(&json!(true))
        {
            if let Some(executable) = message
                .get("executable")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
            {
                let key = target_key(at(&message, "target")?)?;
                for (prefix, suffix) in [
                    ("list:", vec!["--list", "--format", "terse"]),
                    ("ignored:", vec!["--list", "--ignored", "--format", "terse"]),
                ] {
                    let mut argv = vec![executable.to_owned()];
                    argv.extend(suffix.into_iter().map(str::to_owned));
                    run_measurement(
                        &directory,
                        &snapshot,
                        &target,
                        &env,
                        &mut commands,
                        &format!("{prefix}{key}"),
                        &argv,
                    )?;
                }
            }
        }
    }
    run_measurement(
        &directory,
        &snapshot,
        &target,
        &env,
        &mut commands,
        "doctest",
        &[
            "cargo".into(),
            "+1.92.0".into(),
            "test".into(),
            "--manifest-path".into(),
            manifest,
            "--locked".into(),
            "--package".into(),
            "adl".into(),
            "--doc".into(),
            "--".into(),
            "--list".into(),
        ],
    )?;
    ensure!(
        verify_snapshot(&repo, revision, &snapshot)? == blobs,
        "snapshot inventory changed during measurement"
    );
    let derived = derive(&directory, &commands)?;
    let mut report = json!({"schema":SCHEMA,"identity":identity,"profile":profile(),"collector_sha256":collector_hash(),"rustc":rustc,"commands":commands,"limitations":["Other packages, benches and examples are outside the selected execution scope.","Default-feature-disabled cases are not enumerated; required-feature target exclusions are explicit.","Generated cases registered by selected harnesses are included. No test bodies run.","Retained transcripts are local measurements, not independent approval or authenticated execution."]});
    report
        .as_object_mut()
        .unwrap()
        .extend(derived.as_object().unwrap().clone());
    write_json(&directory.join("inventory.json"), &report)?;
    Ok(if report["status"] == "complete" { 0 } else { 2 })
}
pub fn compare(repo: &Path, baseline: &Path, candidate: &Path, out: &Path) -> Result<()> {
    let before = verify(
        repo,
        baseline,
        Some("a71d699d52831b32bb68ed9c7c7e837925949de4"),
    )?;
    let after = verify(
        repo,
        candidate,
        Some("e986de6d06aacd385de93dd033def77a718c1581"),
    )?;
    ensure!(
        before["rustc"] == after["rustc"],
        "toolchain/platform mismatch"
    );
    let identities = |report: &Value| -> Result<(BTreeSet<String>, BTreeSet<String>)> {
        let mut targets = BTreeSet::new();
        let mut cases = BTreeSet::new();
        for row in array(report, "targets")? {
            let key = text(row, "key")?;
            targets.insert(key.to_owned());
            if let Some(rows) = row["cases"].as_array() {
                for case in rows {
                    cases.insert(format!("{key}::{}", text(case, "name")?));
                }
            }
        }
        Ok((targets, cases))
    };
    let (old_targets, old_cases) = identities(&before)?;
    let (new_targets, new_cases) = identities(&after)?;
    write_json(
        out,
        &json!({"schema":"adl.revision_validation_comparison.v1","baseline":before["identity"],"candidate":after["identity"],"profile":profile(),"baseline_counts":before["counts"],"candidate_counts":after["counts"],"targets_added":new_targets.difference(&old_targets).collect::<Vec<_>>(),"targets_removed":old_targets.difference(&new_targets).collect::<Vec<_>>(),"cases_added":new_cases.difference(&old_cases).collect::<Vec<_>>(),"cases_removed":old_cases.difference(&new_cases).collect::<Vec<_>>(),"moves":"not inferred; changed target-qualified names appear as additions/removals","behavior_reduction":"not_claimed","runtime_qualification":"not_claimed"}),
    )
}
pub fn cli(args: &[String]) -> Result<i32> {
    let args: Vec<String> = args
        .iter()
        .flat_map(|a| match a.split_once('=') {
            Some((k, v)) if k.starts_with("--") => vec![k.into(), v.into()],
            _ => vec![a.clone()],
        })
        .collect();
    let usage = || {
        crate::pr_stack::Usage(
            "usage: revision-inventory collect|verify|compare --repo DIRECTORY [operation options]"
                .into(),
        )
    };
    if args.iter().any(|a| a == "-h" || a == "--help") {
        println!("{}", usage());
        return Ok(0);
    }
    let action = args.first().ok_or_else(usage)?;
    let mut options = BTreeMap::new();
    let mut i = 1;
    while i < args.len() {
        ensure!(args[i].starts_with("--"), "invalid option");
        let value = args.get(i + 1).ok_or_else(usage)?;
        options.insert(args[i].as_str(), value.as_str());
        i += 2;
    }
    let required =
        |key: &str| -> Result<&str> { options.get(key).copied().ok_or_else(|| usage().into()) };
    let repo = Path::new(required("--repo")?);
    let allowed = match action.as_str() {
        "collect" => vec!["--repo", "--revision", "--out", "--target-dir", "--jobs"],
        "verify" => vec!["--repo", "--inventory", "--expected-revision"],
        "compare" => vec!["--repo", "--baseline", "--candidate", "--out"],
        _ => return Err(usage().into()),
    };
    ensure!(
        options.keys().all(|key| allowed.contains(key)),
        "unknown option"
    );
    match action.as_str() {
        "collect" => collect(
            repo,
            required("--revision")?,
            Path::new(required("--out")?),
            Path::new(required("--target-dir")?),
            options.get("--jobs").copied().unwrap_or("2").parse()?,
        ),
        "verify" => {
            verify(
                repo,
                Path::new(required("--inventory")?),
                Some(required("--expected-revision")?),
            )?;
            println!(
                "{}",
                json!({"status":"verified","runtime_qualification":false})
            );
            Ok(0)
        }
        "compare" => {
            compare(
                repo,
                Path::new(required("--baseline")?),
                Path::new(required("--candidate")?),
                Path::new(required("--out")?),
            )?;
            Ok(0)
        }
        _ => unreachable!(),
    }
}
