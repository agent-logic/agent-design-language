//! PVF local_contract: deterministic declared-target source/refusal fixtures;
//! bounded local manifest/Git only, offline; never builds/runs candidate targets.
use adl_ci_contracts::languages::{check, violations};
use std::{fs, path::Path, process::Command};
struct Fixture {
    _temp: tempfile::TempDir,
    root: std::path::PathBuf,
}
impl Fixture {
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        let f = Self { _temp: temp, root };
        f.put(
            "pkg/Cargo.toml",
            "[package]\nname='fixture'\nversion='0.1.0'\nedition='2021'\nautobins=false\nautotests=false\n[[bin]]\nname='fixture'\npath='src/main.rs'\n[[test]]\nname='check'\npath='tests/check.rs'\n[workspace]\n",
        );
        f.put(
            "pkg/Cargo.lock",
            "version = 4\n[[package]]\nname = 'fixture'\nversion = '0.1.0'\n",
        );
        f.put("pkg/src/main.rs", "fn main() {}\n");
        f.put("pkg/tests/check.rs", &launch("fixture"));
        let init = Command::new("git")
            .args(["init", "-q"])
            .arg(&f.root)
            .status()
            .unwrap();
        assert!(init.success());
        f
    }
    fn put(&self, p: &str, s: &str) {
        let p = self.root.join(p);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, s).unwrap();
    }
    fn manifest(&self, s: &str) {
        self.put("pkg/Cargo.toml", s);
    }
    fn check(&self) -> Result<(), String> {
        let added = Command::new("git")
            .args(["add", "."])
            .current_dir(&self.root)
            .status()
            .unwrap();
        assert!(added.success());
        check(&self.root)
    }
}
fn launch(name: &str) -> String {
    format!("use std::process::Command;\n#[test] fn check() {{ let output=Command::new(::std::env!(\"CARGO_BIN_EXE_{name}\")).output(); }}\n")
}
#[test]
fn direct_integration_target_is_declared_not_an_authenticated_executable() {
    let f = Fixture::new();
    assert!(f.check().is_ok());
    // No candidate binary was compiled or executed by manifest discovery.
    assert!(!f.root.join("pkg/target/debug/fixture").exists());
    assert!(!violations("check.rs", false, launch("fixture").as_bytes()).is_empty());
    f.put("pkg/tests/check.rs", &launch("missing"));
    assert!(f.check().is_err());
    f.put(
        "pkg/tests/check.rs",
        &launch("fixture").replace("::std::env!", "env!"),
    );
    assert!(f.check().is_err());
    f.put(
        "pkg/tests/check.rs",
        &launch("fixture").replace("::std::env!", "std::env!"),
    );
    assert!(f.check().is_err());
}
#[test]
fn cargo_discovery_flags_explicit_paths_and_target_names_are_respected() {
    let f = Fixture::new();
    f.manifest(
        "[package]\nname='fixture'\nversion='0.1.0'\nedition='2021'\nautobins=false\n[workspace]\n",
    );
    assert!(f.check().is_err());
    f.manifest("[package]\nname='fixture'\nversion='0.1.0'\nedition='2021'\nautotests=false\n[workspace]\n");
    assert!(f.check().is_err());
    f.manifest("[package]\nname='fixture'\nversion='0.1.0'\nedition='2021'\nautobins=false\nautotests=false\n[[bin]]\nname='specific-bin'\npath='src/main.rs'\n[[test]]\nname='specific-test'\npath='tests/check.rs'\n[workspace]\n");
    f.put("pkg/tests/check.rs", &launch("specific-bin"));
    assert!(f.check().is_ok());
    f.put("pkg/tests/check.rs", &launch("specific_bin"));
    assert!(f.check().is_err());
}
#[test]
fn build_scripts_conditional_targets_and_foreign_sources_keep_unknown_context() {
    let f = Fixture::new();
    f.put("pkg/build.rs", "fn main() {}\n");
    assert!(f.check().is_err());
    f.manifest(
        "[package]\nname='fixture'\nversion='0.1.0'\nedition='2021'\nbuild=false\nautobins=false\nautotests=false\n[[bin]]\nname='fixture'\npath='src/main.rs'\n[[test]]\nname='check'\npath='tests/check.rs'\n[workspace]\n",
    );
    assert!(f.check().is_ok());
    f.manifest("[package]\nname='fixture'\nversion='0.1.0'\nedition='2021'\nbuild='custom.rs'\n[workspace]\n");
    f.put("pkg/custom.rs", "fn main() {}\n");
    assert!(f.check().is_err());
    f.manifest("[package]\nname='fixture'\nversion='0.1.0'\nedition='2021'\nbuild=false\nautobins=false\n[[bin]]\nname='fixture'\npath='src/main.rs'\nrequired-features=['optional']\n[features]\noptional=[]\n[workspace]\n");
    assert!(f.check().is_err());
    f.manifest("[package]\nname='fixture'\nversion='0.1.0'\nedition='2021'\nbuild=false\nautobins=false\n[[bin]]\nname='fixture'\npath='../outside.rs'\n[workspace]\n");
    f.put("outside.rs", "fn main() {}\n");
    assert!(f.check().is_err());
}
#[test]
fn included_helpers_shadowed_names_and_builder_escapes_are_not_blessed() {
    for prefix in [
        "mod std {}\n",
        "use crate::other as std;\n",
        "use crate::other::*;\n",
    ] {
        let f = Fixture::new();
        f.put(
            "pkg/tests/check.rs",
            &(prefix.to_owned() + &launch("fixture")),
        );
        assert!(f.check().is_err());
    }
    for extra in [
        "include!(\"more.rs\");\n",
        "::std::include!(\"more.rs\");\n",
        "std::include!(\"more.rs\");\n",
        "#[path=\"more.rs\"] mod extra;\n",
        "macro_rules! generated { () => {} }\n",
    ] {
        let f = Fixture::new();
        f.put("pkg/src/lib.rs", extra);
        f.put("pkg/src/more.rs", "pub fn data() {}\n");
        assert!(f.check().is_err());
    }
    let f = Fixture::new();
    f.put("pkg/tests/other.rs", "mod r#check;\n");
    assert!(f.check().is_err());
    let f = Fixture::new();
    f.put("pkg/tests/check.rs","use std::process::Command; fn main(){let mut c=Command::new(::std::env!(\"CARGO_BIN_EXE_fixture\"));c.arg(\"data\").status();}");
    assert!(f
        .check()
        .unwrap_err()
        .contains("stored Rust process builder"));
}
#[test]
fn declared_targets_do_not_erase_interpreter_shell_or_nested_launch_findings() {
    let f = Fixture::new();
    f.put(
        "pkg/src/main.rs",
        "fn main(){std::process::Command::new(\"ruby\").status();}",
    );
    assert!(f.check().unwrap_err().contains("shell interpreter launch"));
    let f = Fixture::new();
    f.manifest("[package]\nname='fixture'\nversion='0.1.0'\nedition='2021'\nautobins=false\nautotests=false\n[[bin]]\nname='python3'\npath='src/main.rs'\n[[test]]\nname='check'\npath='tests/check.rs'\n[workspace]\n");
    f.put("pkg/tests/check.rs", &launch("python3"));
    assert!(f.check().unwrap_err().contains("shell interpreter launch"));
    let f = Fixture::new();
    f.put("pkg/tests/check.rs","fn main(){std::process::Command::new(::std::env!(\"CARGO_BIN_EXE_fixture\")).arg(std::process::Command::new(\"ruby\").output().unwrap().status.to_string()).status();}");
    assert!(f.check().unwrap_err().contains("shell interpreter launch"));
    let f = Fixture::new();
    f.put("pkg/tests/check.rs","fn main(){std::process::Command::new(\"bash\").args([\"-c\",::std::env!(\"CARGO_BIN_EXE_fixture\")]).status();}");
    assert!(f.check().is_err());
}
#[test]
fn ambiguous_binary_normalization_and_symlinked_sources_refuse() {
    let f = Fixture::new();
    f.manifest("[package]\nname='fixture'\nversion='0.1.0'\nedition='2021'\nautobins=false\n[[bin]]\nname='same-name'\npath='src/main.rs'\n[[bin]]\nname='same_name'\npath='src/other.rs'\n[workspace]\n");
    f.put("pkg/src/other.rs", "fn main(){}\n");
    f.put("pkg/tests/check.rs", &launch("same-name"));
    assert!(f.check().is_err());
    #[cfg(unix)]
    {
        let f = Fixture::new();
        fs::rename(
            f.root.join("pkg/src/main.rs"),
            f.root.join("pkg/src/real.rs"),
        )
        .unwrap();
        std::os::unix::fs::symlink(Path::new("real.rs"), f.root.join("pkg/src/main.rs")).unwrap();
        assert!(f.check().is_err());
    }
}

#[test]
fn nested_inline_module_cannot_reuse_an_explicit_integration_target() {
    let f = Fixture::new();
    fs::remove_file(f.root.join("pkg/tests/check.rs")).unwrap();
    f.manifest("[package]\nname='fixture'\nversion='0.1.0'\nedition='2021'\nautobins=false\nautotests=false\n[[bin]]\nname='fixture'\npath='src/main.rs'\n[[test]]\nname='check'\npath='tests/nested/check.rs'\n[[test]]\nname='other'\npath='tests/other.rs'\n[workspace]\n");
    f.put("pkg/tests/nested/check.rs", &launch("fixture"));
    f.put("pkg/tests/other.rs", "fn main() {}\n");
    assert!(f.check().is_ok());
    f.put("pkg/tests/other.rs", "mod nested { mod check; }\n");
    assert!(f.check().is_err());
}

#[test]
fn undeclared_direct_sources_and_inherited_identity_refuse_context() {
    for source in ["pkg/tests/new.rs", "pkg/src/bin/new.rs"] {
        let f = Fixture::new();
        assert!(f.check().is_ok());
        f.put(source, "fn main() {}\n");
        assert!(f.check().is_err());
    }
    let f = Fixture::new();
    assert!(f.check().is_ok());
    let manifest = fs::read_to_string(f.root.join("pkg/Cargo.toml")).unwrap();
    f.manifest(&manifest.replace("version='0.1.0'", "version.workspace=true"));
    assert!(f.check().is_err());
}
