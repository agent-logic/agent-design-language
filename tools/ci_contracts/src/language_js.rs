//! Bounded lexical call inspection: strings/comments remain data, including
//! quoted historical call examples. Dynamic process targets refuse classification.
#[derive(Debug)]
enum Token {
    Name(String),
    Text(String),
    Punct(char),
}
fn tokens(source: &str) -> Result<Vec<Token>, ()> {
    let b: Vec<char> = source.chars().collect();
    let mut i = 0;
    let mut out = Vec::new();
    while i < b.len() {
        if b[i].is_whitespace() {
            i += 1;
            continue;
        }
        if b[i] == '/' && b.get(i + 1) == Some(&'/') {
            while i < b.len() && b[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if b[i] == '/' && b.get(i + 1) == Some(&'*') {
            i += 2;
            while i + 1 < b.len() && !(b[i] == '*' && b[i + 1] == '/') {
                i += 1;
            }
            if i + 1 >= b.len() {
                return Err(());
            }
            i += 2;
            continue;
        }
        if ['\'', '"', '`'].contains(&b[i]) {
            let quote = b[i];
            i += 1;
            let mut value = String::new();
            while i < b.len() && b[i] != quote {
                if quote == '`' && b[i] == '$' && b.get(i + 1) == Some(&'{') {
                    return Err(());
                }
                if b[i] == '\\' {
                    i += 1;
                    if i >= b.len() {
                        return Err(());
                    }
                    match b[i] {
                        'x' | 'u' => {
                            let n = if b[i] == 'x' { 2 } else { 4 };
                            if i + n >= b.len() {
                                return Err(());
                            }
                            let h: String = b[i + 1..=i + n].iter().collect();
                            let c = u32::from_str_radix(&h, 16).map_err(|_| ())?;
                            value.push(char::from_u32(c).ok_or(())?);
                            i += n;
                        }
                        'n' => value.push('\n'),
                        'r' => value.push('\r'),
                        't' => value.push('\t'),
                        '\n' => {}
                        c => value.push(c),
                    }
                } else {
                    value.push(b[i]);
                }
                i += 1;
            }
            if i >= b.len() {
                return Err(());
            }
            i += 1;
            out.push(Token::Text(value));
            continue;
        }
        if b[i].is_alphabetic() || b[i] == '_' || b[i] == '$' {
            let start = i;
            i += 1;
            while i < b.len() && (b[i].is_alphanumeric() || b[i] == '_' || b[i] == '$') {
                i += 1;
            }
            out.push(Token::Name(b[start..i].iter().collect()));
        } else {
            out.push(Token::Punct(b[i]));
            i += 1;
        }
    }
    Ok(out)
}
pub fn inspect(source: &str) -> Vec<String> {
    let Ok(tokens) = tokens(source) else {
        return vec!["JavaScript lexical classification refused".into()];
    };
    let mut findings = Vec::new();
    for i in 0..tokens.len().saturating_sub(2) {
        let Token::Name(name) = &tokens[i] else {
            continue;
        };
        if ![
            "spawn",
            "spawnSync",
            "exec",
            "execSync",
            "execFile",
            "execFileSync",
        ]
        .contains(&name.as_str())
            || !matches!(tokens[i + 1], Token::Punct('('))
        {
            continue;
        }
        let Token::Text(program) = &tokens[i + 2] else {
            findings.push("dynamic JavaScript process target requires review".into());
            continue;
        };
        if !matches!(tokens.get(i + 3), Some(Token::Punct(',' | ')'))) {
            findings.push("compound JavaScript process target requires review".into());
            continue;
        }
        if !crate::languages::violations("process.sh", false, program.as_bytes()).is_empty() {
            findings.push("JavaScript interpreter subprocess".into());
        }
        if ["env", "sudo", "sh", "bash", "zsh"]
            .contains(&program.rsplit('/').next().unwrap_or(program))
        {
            let mut depth = 1;
            for t in &tokens[i + 3..] {
                match t {
                    Token::Punct('(') => depth += 1,
                    Token::Punct(')') => {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    Token::Text(s) => {
                        if !crate::languages::violations("process.sh", false, s.as_bytes())
                            .is_empty()
                        {
                            findings.push("JavaScript wrapped interpreter subprocess".into());
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    findings
}
