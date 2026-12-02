//! PVF local_contract: deterministic offline schema byte/reference/manifest proof;
//! small CPU/filesystem, required public package gate; no network or owner tools.
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{fs, path::PathBuf};
fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}
fn enumerate(base: &std::path::Path) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    for dir in fs::read_dir(base).unwrap() {
        let dir = dir.unwrap().path();
        if dir.is_dir() {
            for file in fs::read_dir(dir).unwrap() {
                let file = file.unwrap().path();
                if file.extension().is_some_and(|x| x == "json") {
                    paths.push(file);
                }
            }
        }
    }
    paths.sort();
    assert_eq!(paths.len(), 3);
    paths
}
fn decode_fragment(s: &str) -> String {
    let mut out = Vec::new();
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' {
            assert!(i + 2 < b.len());
            out.push(u8::from_str_radix(&s[i + 1..i + 3], 16).unwrap());
            i += 3;
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8(out).unwrap()
}
fn references(value: &Value, document: &Value) {
    match value {
        Value::Object(map) => {
            if let Some(reference) = map.get("$ref") {
                let reference = reference.as_str().unwrap();
                assert!(
                    reference.starts_with("#/"),
                    "external reference: {reference}"
                );
                let decoded = decode_fragment(&reference[1..]);
                assert!(
                    document.pointer(&decoded).is_some(),
                    "unresolved reference: {reference}"
                );
            }
            for child in map.values() {
                references(child, document);
            }
        }
        Value::Array(items) => {
            for child in items {
                references(child, document);
            }
        }
        _ => {}
    }
}
#[test]
fn public_ids_bytes_embeds_and_references() {
    let root = root();
    let source = fs::read_to_string(root.join("adl-uts/src/lib.rs")).unwrap();
    assert!(!root.join("adl-uts/schemas").exists());
    let public = enumerate(&root.join("adl-spec/schemas/uts"));
    let embedded = enumerate(&root.join("adl-uts/resources/schemas/uts"));
    assert_eq!(
        public
            .iter()
            .map(|p| p.strip_prefix(root.join("adl-spec/schemas/uts")).unwrap())
            .collect::<Vec<_>>(),
        embedded
            .iter()
            .map(|p| p
                .strip_prefix(root.join("adl-uts/resources/schemas/uts"))
                .unwrap())
            .collect::<Vec<_>>()
    );
    for schema in public {
        let data = fs::read(&schema).unwrap();
        let document: Value = serde_json::from_slice(&data).unwrap();
        let relative = schema.strip_prefix(&root).unwrap().to_str().unwrap();
        assert_eq!(document["$id"], format!("https://raw.githubusercontent.com/agent-logic/agent-design-language/main/{relative}"));
        let suffix = schema
            .strip_prefix(root.join("adl-spec/schemas/uts"))
            .unwrap();
        let resource = root.join("adl-uts/resources/schemas/uts").join(suffix);
        assert_eq!(data, fs::read(&resource).unwrap());
        let embedded = resource
            .strip_prefix(root.join("adl-uts"))
            .unwrap()
            .to_str()
            .unwrap();
        assert!(source.contains(&format!("include_str!(\"../{embedded}\")")));
        references(&document, &document);
    }
}
#[test]
fn pinned_resource_manifest() {
    let resources = root().join("adl-uts/resources");
    let manifest: Value =
        serde_json::from_slice(&fs::read(resources.join("RESOURCE_MANIFEST.json")).unwrap())
            .unwrap();
    let pin: Value =
        serde_json::from_slice(&fs::read(root().join("adl-uts/resources-pin.json")).unwrap())
            .unwrap();
    for field in ["source_repository", "source_revision", "resource_version"] {
        let expected = pin
            .get(field)
            .and_then(Value::as_str)
            .expect("required pin identity");
        let actual = manifest
            .get(field)
            .and_then(Value::as_str)
            .expect("required manifest identity");
        assert_eq!(expected, actual);
    }
    for member in manifest["files"].as_array().unwrap() {
        let path = member["path"].as_str().unwrap();
        let data = fs::read(resources.join(path)).unwrap();
        assert_eq!(member["size"].as_u64().unwrap(), data.len() as u64);
        assert_eq!(member["sha256"], format!("{:x}", Sha256::digest(data)));
    }
}
