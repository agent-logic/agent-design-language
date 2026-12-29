//! Declared Cargo target context, not executable-byte or compiler authentication.
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Read,
    path::{Path, PathBuf},
};
use syn::{ext::IdentExt, visit::Visit};
use toml::Value;

#[derive(Clone, Default)]
pub(crate) struct DeclaredBins {
    names: BTreeSet<String>,
}
impl DeclaredBins {
    pub(crate) fn contains(&self, name: &str) -> bool {
        self.names.contains(name)
    }
}
#[derive(Clone)]
struct Model {
    bins: DeclaredBins,
    tests: BTreeSet<PathBuf>,
}
pub(crate) struct Models<'a> {
    root: &'a Path,
    tracked: BTreeSet<PathBuf>,
    cache: BTreeMap<PathBuf, Result<Model, String>>,
}
impl<'a> Models<'a> {
    pub(crate) fn new(root: &'a Path, tracked: BTreeSet<PathBuf>) -> Self {
        Self {
            root,
            tracked,
            cache: BTreeMap::new(),
        }
    }
    pub(crate) fn for_source(&mut self, path: &Path) -> Option<DeclaredBins> {
        let mut parent = path.parent()?;
        let manifest = loop {
            let m = parent.join("Cargo.toml");
            if self.tracked.contains(&m) {
                break m;
            }
            if parent == self.root {
                return None;
            }
            parent = parent.parent()?;
            if !parent.starts_with(self.root) {
                return None;
            }
        };
        if !self.cache.contains_key(&manifest) {
            let model = self.load(&manifest);
            self.cache.insert(manifest.clone(), model);
        }
        let model = self.cache.get(&manifest)?.as_ref().ok()?;
        model.tests.contains(path).then(|| model.bins.clone())
    }
    fn owned_rust(&self, path: &Path, package: &Path) -> Result<PathBuf, String> {
        let m = fs::symlink_metadata(path).map_err(|_| "missing declared Rust target")?;
        let canonical = path
            .canonicalize()
            .map_err(|_| "unresolved declared Rust target")?;
        if !m.is_file()
            || m.file_type().is_symlink()
            || canonical != path
            || !path.starts_with(package)
            || !self.tracked.contains(path)
            || path.extension().is_none_or(|x| x != "rs")
        {
            return Err("unowned declared Rust target".into());
        }
        Ok(canonical)
    }
    fn load(&self, manifest: &Path) -> Result<Model, String> {
        let package = manifest.parent().ok_or("manifest parent missing")?;
        if fs::symlink_metadata(manifest)
            .map_err(|_| "manifest missing")?
            .file_type()
            .is_symlink()
        {
            return Err("linked Cargo manifest".into());
        }
        let mut bytes = Vec::new();
        fs::File::open(manifest)
            .map_err(|_| "Cargo manifest unavailable")?
            .take(1024 * 1024 + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| "Cargo manifest read failed")?;
        if bytes.len() > 1024 * 1024 {
            return Err("Cargo manifest byte bound".into());
        }
        let source = std::str::from_utf8(&bytes).map_err(|_| "non UTF-8 Cargo manifest")?;
        let manifest: Value = source
            .parse()
            .map_err(|_| "Cargo manifest syntax refused")?;
        let config = manifest
            .get("package")
            .and_then(Value::as_table)
            .ok_or("Cargo package missing")?;
        for field in ["name", "version", "edition"] {
            if config.get(field).and_then(Value::as_str).is_none() {
                return Err("inherited or missing package identity".into());
            }
        }
        if !matches!(
            config.get("edition").and_then(Value::as_str),
            Some("2018" | "2021" | "2024")
        ) || config.get("workspace").is_some()
            || manifest
                .get("workspace")
                .is_some_and(|v| v.as_table().is_none_or(|t| !t.is_empty()))
        {
            return Err("unsupported Cargo package context".into());
        }
        // This first source-classification form is deliberately explicit. No
        // process runs, Cargo configuration/environment is not trusted, and
        // unsupported discovery remains unknown rather than guessed.
        if config.get("autobins").and_then(Value::as_bool) != Some(false)
            || config.get("autotests").and_then(Value::as_bool) != Some(false)
        {
            return Err("Cargo target discovery requires explicit declarations".into());
        }
        match config.get("build") {
            Some(Value::Boolean(false)) => {}
            None => match fs::symlink_metadata(package.join("build.rs")) {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                _ => return Err("build-script presence is not proven absent".into()),
            },
            _ => return Err("package has an unsupported build-script contract".into()),
        }
        if ["lib", "example", "bench"]
            .iter()
            .any(|key| manifest.get(key).is_some())
        {
            return Err("unsupported explicit target kind".into());
        }
        let mut roots = BTreeSet::new();
        let autolib = match config.get("autolib") {
            None => true,
            Some(Value::Boolean(v)) => *v,
            _ => return Err("invalid library discovery flag".into()),
        };
        let lib = package.join("src/lib.rs");
        if autolib {
            match fs::symlink_metadata(&lib) {
                Ok(_) => {
                    roots.insert(self.owned_rust(&lib, package)?);
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(_) => return Err("library presence unavailable".into()),
            }
        }
        let mut bins = BTreeSet::new();
        let mut normalized = BTreeSet::new();
        let mut tests = BTreeSet::new();
        let mut names = BTreeSet::new();
        for kind in ["bin", "test"] {
            let targets = manifest
                .get(kind)
                .and_then(Value::as_array)
                .ok_or("explicit Cargo target list missing")?;
            if targets.is_empty() || targets.len() > 4096 {
                return Err("Cargo target count bound".into());
            }
            for target in targets {
                let target = target.as_table().ok_or("invalid target declaration")?;
                if target.keys().any(|k| {
                    !["name", "path", "harness", "required-features"].contains(&k.as_str())
                }) || target
                    .get("harness")
                    .is_some_and(|v| v.as_bool() != Some(true))
                    || target
                        .get("required-features")
                        .is_some_and(|v| v.as_array().is_none_or(|a| !a.is_empty()))
                {
                    return Err("unsupported or conditional Cargo target".into());
                }
                let name = target
                    .get("name")
                    .and_then(Value::as_str)
                    .ok_or("Cargo target name missing")?;
                if name.is_empty()
                    || !name
                        .bytes()
                        .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_')
                    || !names.insert((kind, name.to_owned()))
                {
                    return Err("ambiguous Cargo target name".into());
                }
                let relative = target
                    .get("path")
                    .and_then(Value::as_str)
                    .ok_or("explicit Cargo source missing")?;
                if relative.is_empty()
                    || relative.contains('\\')
                    || !Path::new(relative)
                        .components()
                        .all(|c| matches!(c, std::path::Component::Normal(_)))
                {
                    return Err("Cargo source path is not contained".into());
                }
                let path = package.join(relative);
                let expected = package.join(if kind == "bin" { "src" } else { "tests" });
                if !path.starts_with(expected) {
                    return Err("unsupported Cargo source role".into());
                }
                let path = self.owned_rust(&path, package)?;
                if !roots.insert(path.clone()) {
                    return Err("shared Cargo target source".into());
                }
                if kind == "bin" {
                    if !bins.insert(name.to_owned()) || !normalized.insert(name.replace('-', "_")) {
                        return Err("ambiguous Cargo binary normalization".into());
                    }
                } else {
                    tests.insert(path);
                }
            }
        }
        // Disabling discovery must not silently drop a newly added direct test
        // or binary source. Helper submodules remain subject to role checking.
        for path in &self.tracked {
            if let Ok(relative) = path.strip_prefix(package) {
                let parts: Vec<_> = relative.components().collect();
                let file = path.file_name().and_then(|v| v.to_str()).unwrap_or("");
                let direct_test = relative.starts_with("tests")
                    && ((parts.len() == 2 && path.extension().is_some_and(|x| x == "rs"))
                        || (parts.len() == 3 && file == "main.rs"));
                let direct_bin = relative == Path::new("src/main.rs")
                    || (relative.starts_with("src/bin")
                        && ((parts.len() == 3 && path.extension().is_some_and(|x| x == "rs"))
                            || (parts.len() == 4 && file == "main.rs")));
                if (direct_test || direct_bin) && !roots.contains(path) {
                    return Err("undeclared direct Cargo target source".into());
                }
            }
        }
        // Initially refuse explicit path/include/definition contexts. Ordinary
        // modules are checked for reuse of a direct integration-test source.
        for path in self
            .tracked
            .iter()
            .filter(|p| p.starts_with(package) && p.extension().is_some_and(|x| x == "rs"))
        {
            let mut bytes = Vec::new();
            fs::File::open(path)
                .map_err(|_| "Rust source unavailable")?
                .take(8 * 1024 * 1024 + 1)
                .read_to_end(&mut bytes)
                .map_err(|_| "Rust source read failed")?;
            if bytes.len() > 8 * 1024 * 1024 {
                return Err("Cargo context source bound".into());
            }
            let source = std::str::from_utf8(&bytes).map_err(|_| "non UTF-8 Rust source")?;
            let file = syn::parse_file(source).map_err(|_| "unparsed Cargo context source")?;
            let mut uses = ModuleUses::default();
            uses.visit_file(&file);
            if uses.unknown {
                return Err("unsupported Cargo module context".into());
            }
            for name in uses.modules {
                let parent = path.parent().ok_or("Rust parent missing")?;
                let stem = path.file_stem().ok_or("Rust stem missing")?;
                for base in [parent.to_owned(), parent.join(stem)] {
                    if tests.contains(&base.join(format!("{name}.rs")))
                        || tests.contains(&base.join(&name).join("mod.rs"))
                    {
                        return Err("integration test source also used as a module".into());
                    }
                }
            }
        }
        Ok(Model {
            bins: DeclaredBins { names: bins },
            tests,
        })
    }
}
#[derive(Default)]
struct ModuleUses {
    unknown: bool,
    modules: Vec<String>,
    inline_depth: usize,
}
impl<'ast> Visit<'ast> for ModuleUses {
    fn visit_attribute(&mut self, a: &'ast syn::Attribute) {
        if a.path().is_ident("path") || a.path().is_ident("cfg_attr") {
            self.unknown = true;
        }
        syn::visit::visit_attribute(self, a);
    }
    fn visit_item_mod(&mut self, m: &'ast syn::ItemMod) {
        if m.content.is_none() {
            if self.inline_depth > 0 {
                self.unknown = true;
            }
            self.modules.push(m.ident.unraw().to_string());
        }
        let inline = m.content.is_some();
        if inline {
            self.inline_depth += 1;
        }
        syn::visit::visit_item_mod(self, m);
        if inline {
            self.inline_depth -= 1;
        }
    }
    fn visit_macro(&mut self, m: &'ast syn::Macro) {
        if m.path.segments.last().is_some_and(|s| s.ident == "include")
            || m.path.is_ident("macro_rules")
        {
            self.unknown = true;
        }
        syn::visit::visit_macro(self, m);
    }
}
