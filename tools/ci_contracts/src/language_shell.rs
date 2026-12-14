//! Native Bash syntax inspection. Quoted arguments and here-documents are data
//! unless an execution boundary consumes them as shell source.
use tree_sitter::Node;
fn raw<'a>(node: Node<'_>, bytes: &'a [u8]) -> &'a str {
    node.utf8_text(bytes).unwrap_or("")
}
fn literal(node: Node<'_>, bytes: &[u8]) -> Option<String> {
    match node.kind() {
        "command_name" => literal(node.named_child(0)?, bytes),
        "word" | "number" | "raw_string" => {
            let text = raw(node, bytes);
            if node.kind() == "word" && text.contains(['*', '?', '[', '~']) {
                return None;
            }
            let words = shell_words::split(text).ok()?;
            if words.len() == 1 && !words[0].contains("__adl_github_expression__") {
                Some(words[0].clone())
            } else {
                None
            }
        }
        "string" => {
            let mut cursor = node.walk();
            if node
                .named_children(&mut cursor)
                .any(|n| n.kind() != "string_content")
            {
                return None;
            }
            let words = shell_words::split(raw(node, bytes)).ok()?;
            if words.len() == 1 && !words[0].contains("__adl_github_expression__") {
                Some(words[0].clone())
            } else {
                None
            }
        }
        "concatenation" => {
            let mut out = String::new();
            let mut cursor = node.walk();
            for child in node.named_children(&mut cursor) {
                out.push_str(&literal(child, bytes)?)
            }
            Some(out)
        }
        _ => None,
    }
}
fn basename(program: &str) -> String {
    program
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(program)
        .to_ascii_lowercase()
        .trim_end_matches(".exe")
        .to_owned()
}
fn interpreter(program: &str) -> bool {
    static NAME: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(r"^(?:pythonw?(?:[0-9]+(?:\.[0-9]+)*t?)?|pypy[0-9.]*|j?ruby[0-9.]*)$")
            .unwrap()
    });
    NAME.is_match(&basename(program))
}
fn shell(name: &str) -> bool {
    ["sh", "bash", "dash", "zsh", "ksh"].contains(&name)
}
struct Program {
    stdin_shell: bool,
}
fn argv(node: Node<'_>, bytes: &[u8]) -> Vec<Option<String>> {
    let mut out = vec![node
        .child_by_field_name("name")
        .and_then(|n| literal(n, bytes))];
    let mut cursor = node.walk();
    out.extend(
        node.children_by_field_name("argument", &mut cursor)
            .map(|n| literal(n, bytes)),
    );
    out
}
fn inspect_argv(args: &[Option<String>], depth: usize, out: &mut Vec<String>) -> Option<Program> {
    if depth > 32 {
        out.push("nested shell wrapper bound exceeded".into());
        return None;
    }
    let Some(Some(program)) = args.first() else {
        out.push("dynamic shell process target requires review".into());
        return None;
    };
    let name = basename(program);
    if interpreter(program) {
        out.push("shell interpreter launch".into());
        return None;
    }
    let rest = &args[1..];
    if name == "alias" {
        for arg in rest {
            match arg {
                Some(value) => {
                    if let Some((_, source)) = value.split_once('=') {
                        out.extend(inspect_at(source, depth + 1));
                    }
                }
                None => out.push("dynamic shell alias definition requires review".into()),
            }
        }
        return None;
    }
    if name == "hash" {
        for (i, arg) in rest.iter().enumerate() {
            if arg.as_deref() == Some("-p") {
                match rest.get(i + 1) {
                    Some(Some(target)) if interpreter(target) => {
                        out.push("shell interpreter path binding".into())
                    }
                    Some(None) => out.push("dynamic shell path binding requires review".into()),
                    _ => {}
                }
            }
        }
    }
    if name == "find" {
        if rest.iter().any(Option::is_none) {
            out.push("dynamic find expression operands require review".into());
        }
        for (index, arg) in rest.iter().enumerate() {
            if arg
                .as_deref()
                .is_some_and(|s| ["-exec", "-execdir", "-ok", "-okdir"].contains(&s))
            {
                let command = rest[index + 1..]
                    .iter()
                    .take_while(|v| !matches!(v.as_deref(), Some(";" | "+")))
                    .cloned()
                    .collect::<Vec<_>>();
                if command
                    .first()
                    .and_then(Option::as_ref)
                    .is_some_and(|s| s.contains("{}"))
                {
                    out.push("dynamic find executable replacement requires review".into());
                } else {
                    inspect_argv(&command, depth + 1, out);
                }
            }
        }
    }
    if name == "base64"
        && rest.iter().any(|arg| {
            arg.as_deref().is_some_and(|s| {
                s == "--decode"
                    || (s.starts_with('-') && !s.starts_with("--") && s[1..].contains(['d', 'D']))
            })
        })
    {
        out.push("decoded shell payload requires review".into());
    }
    if name == "eval" {
        let Some(parts) = rest.iter().cloned().collect::<Option<Vec<_>>>() else {
            out.push("dynamic shell eval payload requires review".into());
            return None;
        };
        out.extend(inspect_at(&parts.join(" "), depth + 1));
        return None;
    }
    if ["source", "."].contains(&name.as_str()) {
        if rest.first().is_some_and(|v| v.is_none()) {
            out.push("dynamic sourced shell payload requires review".into())
        }
        return None;
    }
    if shell(&name) {
        let mut stdin_mode = false;
        let mut i = 0;
        while i < rest.len() {
            let Some(arg) = &rest[i] else {
                out.push("dynamic shell execution arguments require review".into());
                return None;
            };
            if arg == "-" {
                return Some(Program { stdin_shell: true });
            }
            if arg == "--" {
                return Some(Program {
                    stdin_shell: stdin_mode
                        || i + 1 == rest.len()
                        || rest.get(i + 1).and_then(Option::as_deref) == Some("-"),
                });
            }
            if arg.starts_with('-') && arg != "-" {
                if !arg.starts_with("--") && arg[1..].contains('s') {
                    stdin_mode = true;
                }
                if !arg.starts_with("--") && arg[1..].contains('c') {
                    if let Some(Some(source)) = rest.get(i + 1) {
                        out.extend(inspect_at(source, depth + 1))
                    } else {
                        out.push("dynamic shell command payload requires review".into())
                    }
                    return Some(Program { stdin_shell: false });
                }
                if ["--rcfile", "--init-file", "-o", "-O"].contains(&arg.as_str()) {
                    i += 1;
                    if rest.get(i).is_none_or(|v| v.is_none()) {
                        out.push("dynamic shell execution option requires review".into());
                        return None;
                    }
                }
                i += 1;
                continue;
            }
            return Some(Program {
                stdin_shell: stdin_mode,
            });
        }
        return Some(Program { stdin_shell: true });
    }
    if [
        "env", "exec", "command", "builtin", "nohup", "sudo", "timeout", "nice", "stdbuf", "xargs",
        "setsid",
    ]
    .contains(&name.as_str())
    {
        let mut i = 0;
        let mut duration = name != "timeout";
        let mut replacement = None;
        while i < rest.len() {
            let Some(arg) = &rest[i] else {
                out.push("dynamic shell wrapper arguments require review".into());
                return None;
            };
            if name == "command" && ["-v", "-V"].contains(&arg.as_str()) {
                return None;
            }
            if arg == "--" {
                i += 1;
                break;
            }
            if name == "env" && (arg == "-S" || arg == "--split-string") {
                let Some(Some(value)) = rest.get(i + 1) else {
                    out.push("dynamic env split-string payload requires review".into());
                    return None;
                };
                let Ok(words) = shell_words::split(value) else {
                    out.push("env split-string payload could not be classified".into());
                    return None;
                };
                let mut split = vec![Some("env".into())];
                split.extend(words.into_iter().map(Some));
                split.extend_from_slice(&rest[i + 2..]);
                return inspect_argv(&split, depth + 1, out);
            }
            if name == "env" && arg.starts_with("--split-string=") {
                let Ok(words) = shell_words::split(&arg[15..]) else {
                    out.push("env split-string payload could not be classified".into());
                    return None;
                };
                let mut split = vec![Some("env".into())];
                split.extend(words.into_iter().map(Some));
                split.extend_from_slice(&rest[i + 1..]);
                return inspect_argv(&split, depth + 1, out);
            }
            if matches!(name.as_str(), "env" | "sudo") && arg.contains('=') && !arg.starts_with('-')
            {
                i += 1;
                continue;
            }
            if arg.starts_with('-') {
                let takes_value = match name.as_str() {
                    "env" => ["-u", "--unset", "-C", "--chdir"].contains(&arg.as_str()),
                    "exec" => arg == "-a",
                    "sudo" => [
                        "-u", "-g", "-h", "-p", "-C", "-T", "--user", "--group", "--host",
                        "--prompt", "--chdir",
                    ]
                    .contains(&arg.as_str()),
                    "timeout" => ["-s", "--signal", "-k", "--kill-after"].contains(&arg.as_str()),
                    "nice" => ["-n", "--adjustment"].contains(&arg.as_str()),
                    "stdbuf" => ["-i", "-o", "-e"].contains(&arg.as_str()),
                    "xargs" => [
                        "-I",
                        "-a",
                        "-E",
                        "-d",
                        "-L",
                        "-n",
                        "-P",
                        "-s",
                        "--arg-file",
                        "--delimiter",
                        "--max-lines",
                        "--max-args",
                        "--max-procs",
                        "--max-chars",
                    ]
                    .contains(&arg.as_str()),
                    _ => false,
                };
                if takes_value {
                    let Some(Some(value)) = rest.get(i + 1) else {
                        out.push("dynamic shell wrapper option requires review".into());
                        return None;
                    };
                    if name == "xargs" && arg == "-I" {
                        replacement = Some(value.clone())
                    }
                    i += 2;
                    continue;
                }
                let allowed = match name.as_str() {
                    "env" => {
                        ["-i", "--ignore-environment", "-0", "--null"].contains(&arg.as_str())
                            || arg.starts_with("--unset=")
                            || arg.starts_with("--chdir=")
                    }
                    "exec" => ["-c", "-l"].contains(&arg.as_str()),
                    "command" => arg == "-p",
                    "sudo" => ["-n", "-E", "-H", "-S", "-k", "-K", "-b"].contains(&arg.as_str()),
                    "timeout" => {
                        ["-v", "--verbose", "--foreground", "--preserve-status"]
                            .contains(&arg.as_str())
                            || arg.starts_with("--signal=")
                            || arg.starts_with("--kill-after=")
                    }
                    "nice" => arg.starts_with("--adjustment="),
                    "stdbuf" => {
                        arg.starts_with("-i") || arg.starts_with("-o") || arg.starts_with("-e")
                    }
                    "xargs" => [
                        "-0",
                        "-r",
                        "-t",
                        "-p",
                        "--null",
                        "--no-run-if-empty",
                        "--verbose",
                        "--interactive",
                    ]
                    .contains(&arg.as_str()),
                    "setsid" => {
                        ["-f", "-w", "-c", "--fork", "--wait", "--ctty"].contains(&arg.as_str())
                    }
                    _ => false,
                };
                if !allowed {
                    out.push("shell wrapper option requires review".into());
                    return None;
                }
                i += 1;
                continue;
            }
            if !duration {
                duration = true;
                i += 1;
                continue;
            }
            break;
        }
        if !duration {
            if rest.get(i).is_some_and(|v| v.is_none()) {
                out.push("dynamic timeout duration requires review".into());
                return None;
            }
            i += 1;
        }
        if name == "env" {
            while rest
                .get(i)
                .and_then(Option::as_ref)
                .is_some_and(|arg| arg.contains('=') && !arg.starts_with('-'))
            {
                i += 1;
            }
        }
        if i < rest.len() {
            if replacement
                .as_ref()
                .is_some_and(|r| rest[i].as_ref().is_some_and(|p| p.contains(r)))
            {
                out.push("dynamic xargs executable replacement requires review".into());
                return None;
            }
            return inspect_argv(&rest[i..], depth + 1, out);
        }
        return None;
    }
    Some(Program { stdin_shell: false })
}
fn quoted_heredoc(node: Node<'_>, bytes: &[u8]) -> bool {
    let mut cursor = node.walk();
    let delimiter = node
        .named_children(&mut cursor)
        .find(|n| n.kind() == "heredoc_start");
    delimiter.is_some_and(|n| raw(n, bytes).contains(['\'', '"', '\\']))
}
fn inspect_at(source: &str, depth: usize) -> Vec<String> {
    if depth > 16 {
        return vec!["nested shell payload classification bound exceeded".into()];
    }
    if source.len() > 8 * 1024 * 1024 {
        return vec!["shell source classification bound exceeded".into()];
    }
    let mut parser = tree_sitter::Parser::new();
    if parser
        .set_language(&tree_sitter_bash::LANGUAGE.into())
        .is_err()
    {
        return vec!["Bash grammar unavailable".into()];
    }
    let Some(tree) = parser.parse(source, None) else {
        return vec!["shell source could not be classified".into()];
    };
    let bytes = source.as_bytes();
    let mut out = vec![];
    if tree.root_node().has_error() {
        out.push("shell syntax could not be classified".into())
    }
    let mut pending = vec![(tree.root_node(), 0usize)];
    while let Some((node, nesting)) = pending.pop() {
        if nesting > 256 {
            out.push("shell syntax nesting bound exceeded".into());
            continue;
        }
        if node.kind() == "heredoc_body" {
            if raw(node, bytes).lines().next().is_some_and(|line| {
                line.starts_with("#!") && line.split_whitespace().any(|word| interpreter(word))
            }) {
                out.push("embedded interpreter shebang payload".into());
            }
        }
        if node.kind() == "heredoc_body" && node.parent().is_some_and(|p| quoted_heredoc(p, bytes))
        {
            continue;
        }
        if node.kind() == "command" {
            if let Some(program) = inspect_argv(&argv(node, bytes), depth, &mut out) {
                if program.stdin_shell {
                    let mut parent = node.parent();
                    let mut boundary = false;
                    while let Some(p) = parent {
                        if p.kind() == "pipeline" {
                            boundary = true;
                            break;
                        }
                        if p.kind() == "redirected_statement" {
                            let mut c = p.walk();
                            for redirect in p.children_by_field_name("redirect", &mut c) {
                                if redirect.kind() == "heredoc_redirect" {
                                    let mut h = redirect.walk();
                                    let body = redirect
                                        .named_children(&mut h)
                                        .find(|n| n.kind() == "heredoc_body");
                                    if let Some(body) = body {
                                        out.extend(inspect_at(raw(body, bytes), depth + 1));
                                        boundary = false;
                                        break;
                                    }
                                } else {
                                    boundary = true
                                }
                            }
                            break;
                        }
                        if [
                            "program",
                            "compound_statement",
                            "command_substitution",
                            "function_definition",
                        ]
                        .contains(&p.kind())
                        {
                            break;
                        }
                        parent = p.parent()
                    }
                    if boundary {
                        out.push("dynamic shell stdin payload requires review".into())
                    }
                }
            }
        }
        let mut cursor = node.walk();
        let children = node.named_children(&mut cursor).collect::<Vec<_>>();
        pending.extend(children.into_iter().rev().map(|n| (n, nesting + 1)));
    }
    out
}
pub fn inspect(source: &str) -> Vec<String> {
    inspect_at(source, 0)
}
