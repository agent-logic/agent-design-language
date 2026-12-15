//! Native JavaScript syntax-tree inspection. Inert strings, regular expressions
//! and template text are not recursively interpreted as executable source.
use std::collections::{BTreeMap, BTreeSet};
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
fn process_options(node: Node<'_>, bytes: &[u8], findings: &mut Vec<String>) {
    if node.kind() != "object" {
        findings.push("dynamic JavaScript process options require review".into());
        return;
    }
    let mut cursor = node.walk();
    for property in node.named_children(&mut cursor) {
        if property.kind() == "comment" {
            continue;
        }
        let key = property.child_by_field_name("key");
        let name = key.and_then(|n| match n.kind() {
            "property_identifier" => Some(text(n, bytes).to_owned()),
            "string" => literal(n, bytes),
            _ => None,
        });
        if name.is_none()
            || (name.as_deref() == Some("shell")
                && property
                    .child_by_field_name("value")
                    .is_none_or(|v| v.kind() != "false"))
        {
            findings.push("JavaScript process shell/options boundary requires review".into());
        }
    }
}
fn evaluator(node: Node<'_>, bytes: &[u8], known: &BTreeMap<String, u8>) -> Option<u8> {
    match node.kind() {
        "identifier" => known.get(text(node, bytes)).copied(),
        "parenthesized_expression" => evaluator(node.named_child(0)?, bytes, known),
        "sequence_expression" => evaluator(
            node.named_child(node.named_child_count().checked_sub(1)?)?,
            bytes,
            known,
        ),
        "member_expression" | "subscript_expression" => {
            let object = node.child_by_field_name("object")?;
            if !["globalThis", "window", "global"].contains(&text(object, bytes)) {
                return None;
            }
            let name = if node.kind() == "member_expression" {
                text(node.child_by_field_name("property")?, bytes).to_owned()
            } else {
                literal(node.child_by_field_name("index")?, bytes)?
            };
            match name.as_str() {
                "eval" => Some(1),
                "Function" => Some(2),
                _ => None,
            }
        }
        _ => None,
    }
}
fn evaluator_aliases(root: Node<'_>, bytes: &[u8]) -> Result<BTreeMap<String, u8>, ()> {
    let mut known = BTreeMap::from([("eval".into(), 1u8), ("Function".into(), 2u8)]);
    for _ in 0..16 {
        let before = known.clone();
        let mut pending = vec![root];
        while let Some(node) = pending.pop() {
            let pair = match node.kind() {
                "variable_declarator" => (
                    node.child_by_field_name("name"),
                    node.child_by_field_name("value"),
                ),
                "assignment_expression" => (
                    node.child_by_field_name("left"),
                    node.child_by_field_name("right"),
                ),
                _ => (None, None),
            };
            if let (Some(name), Some(value)) = pair {
                if name.kind() == "identifier" {
                    if let Some(kind) = evaluator(value, bytes, &known) {
                        known
                            .entry(text(name, bytes).into())
                            .and_modify(|v| *v |= kind)
                            .or_insert(kind);
                    }
                }
            }
            let mut cursor = node.walk();
            pending.extend(node.named_children(&mut cursor));
        }
        if before == known {
            return Ok(known);
        }
    }
    Err(())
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
fn process_require(node: Node<'_>, bytes: &[u8]) -> bool {
    node.kind() == "call_expression"
        && node
            .child_by_field_name("function")
            .is_some_and(|n| text(n, bytes) == "require")
        && node
            .child_by_field_name("arguments")
            .and_then(|n| {
                let mut cursor = n.walk();
                let value = n
                    .named_children(&mut cursor)
                    .find(|n| n.kind() != "comment");
                value
            })
            .and_then(|n| literal(n, bytes))
            .is_some_and(|s| ["child_process", "node:child_process"].contains(&s.as_str()))
}
fn process_reference(
    node: Node<'_>,
    bytes: &[u8],
    names: &BTreeSet<String>,
    namespaces: &BTreeSet<String>,
) -> Option<String> {
    match node.kind() {
        "identifier" => names
            .contains(text(node, bytes))
            .then(|| text(node, bytes).to_owned()),
        "parenthesized_expression" => {
            process_reference(node.named_child(0)?, bytes, names, namespaces)
        }
        "member_expression" | "subscript_expression" => {
            let object = node.child_by_field_name("object")?;
            if !namespaces.contains(text(object, bytes)) && !process_require(object, bytes) {
                return None;
            }
            let name = if node.kind() == "member_expression" {
                text(node.child_by_field_name("property")?, bytes).to_owned()
            } else {
                literal(node.child_by_field_name("index")?, bytes)?
            };
            names.contains(&name).then_some(name)
        }
        _ => None,
    }
}
fn bindings(
    node: Node<'_>,
    bytes: &[u8],
    names: &mut BTreeSet<String>,
    namespaces: &mut BTreeSet<String>,
) {
    if ["variable_declarator", "assignment_expression"].contains(&node.kind()) {
        if let (Some(name), Some(value)) = (
            node.child_by_field_name("name")
                .or_else(|| node.child_by_field_name("left")),
            node.child_by_field_name("value")
                .or_else(|| node.child_by_field_name("right")),
        ) {
            if name.kind() == "identifier" {
                if process_reference(value, bytes, names, namespaces).is_some() {
                    names.insert(text(name, bytes).to_owned());
                }
                if namespaces.contains(text(value, bytes)) {
                    namespaces.insert(text(name, bytes).to_owned());
                }
            }
            if process_require(value, bytes) || namespaces.contains(text(value, bytes)) {
                if name.kind() == "identifier" {
                    namespaces.insert(text(name, bytes).to_owned());
                } else if name.kind() == "object_pattern" {
                    let mut cursor = name.walk();
                    for child in name.named_children(&mut cursor) {
                        if let (Some(key), Some(alias)) = (
                            child.child_by_field_name("key"),
                            child.child_by_field_name("value"),
                        ) {
                            let alias = if alias.kind() == "assignment_pattern" {
                                alias.child_by_field_name("left").unwrap_or(alias)
                            } else {
                                alias
                            };
                            if names.contains(text(key, bytes)) && alias.kind() == "identifier" {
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
struct ProcessBindings<'a> {
    names: &'a BTreeSet<String>,
    shell_names: &'a BTreeSet<String>,
    namespaces: &'a BTreeSet<String>,
}
fn inspect_node(
    node: Node<'_>,
    bytes: &[u8],
    processes: &ProcessBindings<'_>,
    findings: &mut Vec<String>,
    evaluators: &BTreeMap<String, u8>,
    embedded: usize,
) {
    let names = processes.names;
    let shell_names = processes.shell_names;
    let namespaces = processes.namespaces;
    if ["member_expression", "subscript_expression"].contains(&node.kind()) {
        if let Some(object) = node.child_by_field_name("object") {
            let property = if node.kind() == "member_expression" {
                node.child_by_field_name("property")
                    .map(|n| text(n, bytes).to_owned())
            } else {
                node.child_by_field_name("index")
                    .and_then(|n| literal(n, bytes))
            };
            if property.is_none()
                && (namespaces.contains(text(object, bytes)) || process_require(object, bytes))
            {
                findings.push("dynamic child-process reference requires review".into());
            }
            if property
                .as_deref()
                .is_some_and(|p| ["call", "apply", "bind"].contains(&p))
                && process_reference(object, bytes, names, namespaces).is_some()
            {
                findings.push("JavaScript process method dispatch requires review".into());
            }
        }
    }
    if ["member_expression", "subscript_expression"].contains(&node.kind()) {
        let property = if node.kind() == "member_expression" {
            node.child_by_field_name("property")
                .map(|n| text(n, bytes).to_owned())
        } else {
            node.child_by_field_name("index")
                .and_then(|n| literal(n, bytes))
        };
        if property
            .as_deref()
            .is_some_and(|s| ["call", "apply", "bind"].contains(&s))
            && node
                .child_by_field_name("object")
                .is_some_and(|n| evaluator(n, bytes, evaluators).is_some())
        {
            findings.push("JavaScript evaluator method dispatch requires review".into());
        }
    }
    if ["call_expression", "new_expression"].contains(&node.kind()) {
        let function = node.child_by_field_name(if node.kind() == "new_expression" {
            "constructor"
        } else {
            "function"
        });
        if let (Some(function), Some(args)) = (function, node.child_by_field_name("arguments")) {
            if let Some(kinds) = evaluator(function, bytes, evaluators) {
                let mut indexes = BTreeSet::new();
                if args.named_child_count() > 0 {
                    if kinds & 1 != 0 {
                        indexes.insert(0);
                    }
                    if kinds & 2 != 0 {
                        indexes.insert(args.named_child_count() - 1);
                    }
                }
                for index in indexes {
                    let argument = args.named_child(index).expect("bounded evaluator argument");
                    if kinds == 1
                        && [
                            "number",
                            "true",
                            "false",
                            "null",
                            "object",
                            "array",
                            "function_expression",
                            "arrow_function",
                            "regex",
                        ]
                        .contains(&argument.kind())
                    {
                        continue;
                    }
                    match literal(argument, bytes) {
                        Some(source) => findings.extend(inspect_at(&source, embedded + 1)),
                        None => findings
                            .push("dynamic JavaScript evaluation payload requires review".into()),
                    }
                }
            }
        }
    }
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
            let resolved = process_reference(function, bytes, names, namespaces);
            let name = if let Some(name) = resolved.as_deref() {
                name
            } else if function.kind() == "member_expression" {
                function
                    .child_by_field_name("property")
                    .map(|n| text(n, bytes))
                    .unwrap_or("")
            } else if let Some(value) = computed.as_deref() {
                value
            } else {
                text(function, bytes)
            };
            let regex_exec = resolved.is_none()
                && name == "exec"
                && (function.kind() == "member_expression"
                    || function.kind() == "subscript_expression")
                && !namespaces.contains(receiver)
                && !function
                    .child_by_field_name("object")
                    .is_some_and(|n| process_require(n, bytes));
            if names.contains(name) && !regex_exec {
                let first = args.named_child(0);
                if let Some(program) = first.and_then(|n| literal(n, bytes)) {
                    if shell_names.contains(name) {
                        findings.extend(crate::language_shell::inspect(&program));
                    } else {
                        let mut argv = vec![Some(program)];
                        if let Some(array) = args.named_child(1) {
                            if array.kind() == "array" {
                                let mut cursor = array.walk();
                                argv.extend(
                                    array.named_children(&mut cursor).map(|n| literal(n, bytes)),
                                );
                                if let Some(options) = args.named_child(2) {
                                    process_options(options, bytes, findings);
                                }
                            } else {
                                process_options(array, bytes, findings);
                                if array.kind() != "object" {
                                    argv.push(None);
                                }
                            }
                        }
                        findings.extend(crate::language_shell::inspect_process(&argv));
                    }
                } else {
                    findings.push("dynamic JavaScript process target requires review".into());
                }
            }
        }
    }
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        inspect_node(child, bytes, processes, findings, evaluators, embedded);
    }
}
fn inspect_at(source: &str, embedded: usize) -> Vec<String> {
    if embedded > 16 || source.len() > 8 * 1024 * 1024 {
        return vec!["JavaScript evaluation/source bound exceeded".into()];
    }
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
    let mut pending = vec![(tree.root_node(), 0usize)];
    let mut nodes = 0;
    while let Some((node, depth)) = pending.pop() {
        nodes += 1;
        if depth > 256 || nodes > 500_000 {
            return vec!["JavaScript syntax inspection bound exceeded".into()];
        }
        let mut cursor = node.walk();
        pending.extend(node.named_children(&mut cursor).map(|n| (n, depth + 1)));
    }
    let Ok(evaluators) = evaluator_aliases(tree.root_node(), source.as_bytes()) else {
        return vec!["JavaScript evaluator alias bound exceeded".into()];
    };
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
    let mut shell_names = BTreeSet::from(["exec".into(), "execSync".into()]);
    aliases(tree.root_node(), source.as_bytes(), &mut shell_names);
    let mut stable = false;
    for _ in 0..16 {
        let before = (names.clone(), namespaces.clone(), shell_names.clone());
        bindings(
            tree.root_node(),
            source.as_bytes(),
            &mut names,
            &mut namespaces,
        );
        bindings(
            tree.root_node(),
            source.as_bytes(),
            &mut shell_names,
            &mut namespaces.clone(),
        );
        if before == (names.clone(), namespaces.clone(), shell_names.clone()) {
            stable = true;
            break;
        }
    }
    if !stable {
        return vec!["JavaScript process alias bound exceeded".into()];
    }
    inspect_node(
        tree.root_node(),
        source.as_bytes(),
        &ProcessBindings {
            names: &names,
            shell_names: &shell_names,
            namespaces: &namespaces,
        },
        &mut findings,
        &evaluators,
        embedded,
    );
    findings
}
pub fn inspect(source: &str) -> Vec<String> {
    inspect_at(source, 0)
}
