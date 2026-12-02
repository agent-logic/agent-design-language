//! Native JavaScript syntax-tree inspection. Inert strings, regular expressions
//! and template text are not recursively interpreted as executable source.
use std::collections::BTreeSet;
use tree_sitter::Node;
fn literal(node: Node<'_>, bytes: &[u8]) -> Option<String> {
    if node.kind() != "string" {
        return None;
    }
    let raw = node.utf8_text(bytes).ok()?;
    if raw.starts_with('"') {
        return serde_json::from_str(raw).ok();
    }
    let mut chars = raw[1..raw.len() - 1].chars();
    let mut value = String::new();
    while let Some(c) = chars.next() {
        if c != '\\' {
            value.push(c);
            continue;
        }
        match chars.next()? {
            'x' | 'u' => {
                return None;
            } // Refuse targets whose decoding is not established.
            'n' => value.push('\n'),
            'r' => value.push('\r'),
            't' => value.push('\t'),
            '\n' => {}
            c => value.push(c),
        }
    }
    Some(value)
}
fn text<'a>(n: Node<'_>, b: &'a [u8]) -> &'a str {
    n.utf8_text(b).unwrap_or("")
}
fn child_process_import(mut node: Node<'_>, bytes: &[u8]) -> bool {
    loop {
        if node.kind() == "import_statement" {
            return node
                .child_by_field_name("source")
                .and_then(|n| literal(n, bytes))
                .is_some_and(|v| ["child_process", "node:child_process"].contains(&v.as_str()));
        }
        let Some(parent) = node.parent() else {
            return false;
        };
        node = parent;
    }
}
fn aliases(node: Node<'_>, bytes: &[u8], names: &mut BTreeSet<String>) {
    if node.kind() == "import_specifier" && child_process_import(node, bytes) {
        if let Some(name) = node.child_by_field_name("name") {
            if names.contains(text(name, bytes)) {
                if let Some(alias) = node.child_by_field_name("alias") {
                    names.insert(text(alias, bytes).to_owned());
                }
            }
        }
    }
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        aliases(child, bytes, names);
    }
}
fn bindings(
    node: Node<'_>,
    bytes: &[u8],
    names: &mut BTreeSet<String>,
    namespaces: &mut BTreeSet<String>,
) {
    if node.kind() == "variable_declarator" {
        if let (Some(name), Some(value)) = (
            node.child_by_field_name("name"),
            node.child_by_field_name("value"),
        ) {
            let raw = text(value, bytes);
            if value.kind() == "call_expression"
                && raw.starts_with("require(")
                && (raw.contains("'node:child_process'")
                    || raw.contains("\"node:child_process\"")
                    || raw.contains("'child_process'")
                    || raw.contains("\"child_process\""))
            {
                if name.kind() == "identifier" {
                    namespaces.insert(text(name, bytes).to_owned());
                } else if name.kind() == "object_pattern" {
                    let mut cursor = name.walk();
                    for child in name.named_children(&mut cursor) {
                        if let (Some(key), Some(alias)) = (
                            child.child_by_field_name("key"),
                            child.child_by_field_name("value"),
                        ) {
                            if names.contains(text(key, bytes)) {
                                names.insert(text(alias, bytes).to_owned());
                            }
                        }
                    }
                }
            }
        }
    }
    if (node.kind() == "namespace_import"
        || (node.kind() == "identifier"
            && node.parent().is_some_and(|p| p.kind() == "import_clause")))
        && child_process_import(node, bytes)
    {
        let name = if node.kind() == "identifier" {
            Some(node)
        } else {
            node.named_child(0)
        };
        if let Some(name) = name {
            namespaces.insert(text(name, bytes).to_owned());
        }
    }
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        bindings(child, bytes, names, namespaces);
    }
}
fn inspect_node(
    node: Node<'_>,
    bytes: &[u8],
    names: &BTreeSet<String>,
    findings: &mut Vec<String>,
    namespaces: &BTreeSet<String>,
) {
    if node.kind() == "call_expression" {
        if let (Some(function), Some(args)) = (
            node.child_by_field_name("function"),
            node.child_by_field_name("arguments"),
        ) {
            let computed = if function.kind() == "subscript_expression" {
                function
                    .child_by_field_name("index")
                    .and_then(|n| literal(n, bytes))
            } else {
                None
            };
            let receiver = function
                .child_by_field_name("object")
                .map(|n| text(n, bytes))
                .unwrap_or("");
            if function.kind() == "subscript_expression"
                && computed.is_none()
                && namespaces.contains(receiver)
            {
                findings.push("dynamic child-process property requires review".into());
            }
            let name = if function.kind() == "member_expression" {
                function
                    .child_by_field_name("property")
                    .map(|n| text(n, bytes))
                    .unwrap_or("")
            } else if let Some(value) = computed.as_deref() {
                value
            } else {
                text(function, bytes)
            };
            let regex_exec = name == "exec"
                && (function.kind() == "member_expression"
                    || function.kind() == "subscript_expression")
                && !namespaces.contains(receiver);
            if names.contains(name) && !regex_exec {
                let first = args.named_child(0);
                if let Some(program) = first.and_then(|n| literal(n, bytes)) {
                    if !crate::languages::violations("process.sh", false, program.as_bytes())
                        .is_empty()
                    {
                        findings.push("JavaScript interpreter subprocess".into());
                    }
                    if ["env", "sudo", "sh", "bash", "zsh"]
                        .contains(&program.rsplit('/').next().unwrap_or(&program))
                    {
                        if let Some(array) = args.named_child(1) {
                            if array.kind() == "array" {
                                let mut cursor = array.walk();
                                for arg in array.named_children(&mut cursor) {
                                    match literal(arg, bytes) {
                                        Some(s) => {
                                            if !crate::languages::violations(
                                                "process.sh",
                                                false,
                                                s.as_bytes(),
                                            )
                                            .is_empty()
                                            {
                                                findings.push(
                                                    "JavaScript wrapped interpreter subprocess"
                                                        .into(),
                                                );
                                            }
                                        }
                                        None => findings.push(
                                            "dynamic JavaScript wrapper arguments require review"
                                                .into(),
                                        ),
                                    }
                                }
                            } else {
                                findings.push(
                                    "dynamic JavaScript wrapper arguments require review".into(),
                                );
                            }
                        }
                    }
                } else {
                    findings.push("dynamic JavaScript process target requires review".into());
                }
            }
        }
    }
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        inspect_node(child, bytes, names, findings, namespaces);
    }
}
pub fn inspect(source: &str) -> Vec<String> {
    let mut parser = tree_sitter::Parser::new();
    if parser
        .set_language(&tree_sitter_javascript::LANGUAGE.into())
        .is_err()
    {
        return vec!["JavaScript grammar unavailable".into()];
    }
    let Some(tree) = parser.parse(source, None) else {
        return vec!["JavaScript syntax classification refused".into()];
    };
    if tree.root_node().has_error() {
        return vec!["JavaScript syntax classification refused".into()];
    }
    let mut names: BTreeSet<String> = [
        "spawn",
        "spawnSync",
        "exec",
        "execSync",
        "execFile",
        "execFileSync",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    aliases(tree.root_node(), source.as_bytes(), &mut names);
    let mut findings = Vec::new();
    let mut namespaces = BTreeSet::new();
    bindings(
        tree.root_node(),
        source.as_bytes(),
        &mut names,
        &mut namespaces,
    );
    inspect_node(
        tree.root_node(),
        source.as_bytes(),
        &names,
        &mut findings,
        &namespaces,
    );
    findings
}
