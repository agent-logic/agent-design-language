//! Legacy reference audit. References and historical findings are never executed.
use anyhow::{bail, ensure, Context, Result};
use regex::Regex;
use serde::Deserialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};
#[derive(Deserialize)]
struct Family {
    key: String,
    label: String,
    preferred_owner: String,
    required_action: String,
    pattern: String,
}
#[derive(Deserialize)]
pub struct Rules {
    active_path_prefixes: Vec<String>,
    historical_path_prefixes: Vec<String>,
    // Preserve the required wire field; unmatched paths also classify unknown.
    #[serde(rename = "unknown_path_prefixes")]
    _unknown_path_prefixes: Vec<String>,
    skip_path_substrings: Vec<String>,
    excluded_rel_paths: Vec<String>,
    historical_exact_paths: Vec<String>,
    include_roots: Vec<String>,
    families: Vec<Family>,
}
pub fn rules() -> Result<Rules> {
    Ok(serde_json::from_str(include_str!(
        "command_scan_rules.json"
    ))?)
}
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Row {
    pub label: String,
    pub path: String,
    pub line: usize,
    pub class: String,
    pub action: String,
    pub owner: String,
    pub excerpt: String,
}
pub struct Scan {
    pub rows: Vec<Row>,
    counts: BTreeMap<(String, String), usize>,
}
fn starts(path: &str, prefixes: &[String]) -> bool {
    prefixes.iter().any(|p| path.starts_with(p))
}
fn word(c: char) -> bool {
    static WORD: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    WORD.get_or_init(|| Regex::new(r"^[\p{L}\p{N}_]$").unwrap())
        .is_match(&c.to_string())
}
fn space(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}
fn verb_prefix(text: &str, verb: &str) -> bool {
    let mut chars = text.chars();
    for expected in verb.chars() {
        let Some(c) = chars.next() else {
            return false;
        };
        let folded = match c {
            'İ' | 'ı' => 'i',
            'ſ' => 's',
            'K' => 'k',
            c => c.to_ascii_lowercase(),
        };
        if folded != expected {
            return false;
        }
    }
    !chars.next().is_some_and(word)
}
/// Translate only the fixed legacy pattern vocabulary; no backtracking engine.
struct Matcher {
    regex: Regex,
    word_prefix: bool,
    test_prefix: bool,
    word_end: bool,
}
impl Matcher {
    fn new(pattern: &str) -> Result<Self> {
        let word_prefix = pattern.contains(r"(?<![\w/-])");
        let test_prefix = pattern.contains("(?<!test_)");
        let word_end = pattern.ends_with(r"\b");
        let mut pattern = pattern
            .replace(r"(?<![\w/-])", "")
            .replace("(?<!test_)", "")
            .replace(r"\b|", "|");
        if word_end {
            pattern.truncate(pattern.len() - 2);
        }
        ensure!(
            !pattern.contains(r"\b") && !pattern.contains("(?<"),
            "unsupported legacy boundary grammar"
        );
        let mut translated = String::new();
        let mut chars = pattern.chars();
        let mut class = false;
        while let Some(c) = chars.next() {
            match c {
                '[' => {
                    class = true;
                    translated.push(c);
                }
                ']' => {
                    class = false;
                    translated.push(c);
                }
                '\\' => {
                    let escaped = chars.next().context("dangling pattern escape")?;
                    match escaped {
                        's' => translated.push_str(if class {
                            r"\s\x1c-\x1f"
                        } else {
                            r"[\s\x1c-\x1f]"
                        }),
                        'S' => {
                            ensure!(!class, "unsupported inverted whitespace class");
                            translated.push_str(r"[^\s\x1c-\x1f]");
                        }
                        _ => {
                            translated.push('\\');
                            translated.push(escaped);
                        }
                    }
                }
                _ => translated.push(c),
            }
        }
        let regex = Regex::new(&translated)?;
        ensure!(!regex.is_match(""), "empty legacy reference pattern");
        Ok(Self {
            regex,
            word_prefix,
            test_prefix,
            word_end,
        })
    }
    fn starts(&self, text: &str) -> Vec<usize> {
        let mut cursor = 0;
        let mut starts = Vec::new();
        while let Some(m) = self.regex.find_at(text, cursor) {
            let prefix = &text[..m.start()];
            let before = self.word_prefix
                && prefix
                    .chars()
                    .next_back()
                    .is_some_and(|c| word(c) || c == '/' || c == '-')
                || self.test_prefix && prefix.ends_with("test_");
            let after = self.word_end && text[m.end()..].chars().next().is_some_and(word);
            if before || after {
                cursor = m.start() + text[m.start()..].chars().next().unwrap().len_utf8();
            } else {
                starts.push(m.start());
                cursor = m.end();
            }
            if cursor >= text.len() {
                break;
            }
        }
        starts
    }
}
pub fn classify(path: &str, rules: &Rules) -> String {
    if rules.historical_exact_paths.iter().any(|p| p == path)
        || [
            "docs/templates/prompts/1.0.0/",
            "docs/templates/prompts/1.0.1/",
            "docs/templates/prompts/1.0.2/",
        ]
        .iter()
        .any(|p| path.starts_with(p))
        || starts(path, &rules.historical_path_prefixes)
    {
        "historical"
    } else if starts(path, &rules.active_path_prefixes) {
        "active"
    } else {
        "unknown"
    }
    .into()
}
pub fn prohibition(excerpt: &str, offset: usize) -> Result<bool> {
    let mut start = 0;
    let mut end = excerpt.len();
    for (index, c) in excerpt.char_indices() {
        let rest = &excerpt[index + c.len_utf8()..];
        let comma = if c == ',' {
            let rest = rest.trim_start_matches(space);
            ["invoke", "run", "route", "execute", "call", "use"]
                .iter()
                .any(|verb| verb_prefix(rest, verb))
        } else {
            false
        };
        let boundary = c == ';'
            || c == '—'
            || comma
            || matches!(c, '.' | '!' | '?')
                && (rest.is_empty() || rest.chars().next().is_some_and(space));
        if !boundary {
            continue;
        }
        if index < offset {
            start = index + c.len_utf8();
        } else {
            end = index;
            break;
        }
    }
    let text = excerpt
        .get(start..end)
        .context("invalid clause offsets")?
        .to_lowercase();
    Ok([
        "historical v1",
        "retired",
        "sunset",
        "removed",
        "must not use",
        "do not use",
        "do not invoke",
        "forbidden",
    ]
    .iter()
    .any(|s| text.contains(s)))
}
pub fn absence(excerpt: &str) -> Result<bool> {
    Ok(Regex::new(
        &r"^\[\[\s+!\s+-[ef]\s+[^;|&]+\s+\]\](?:\s+\|\|\s+\{)?$".replace(r"\s", r"[\s\x1c-\x1f]"),
    )?
    .is_match(excerpt))
}
fn walk(root: &Path, files: &mut Vec<PathBuf>, explicit: bool) -> Result<()> {
    if root.is_file() {
        files.push(root.to_owned());
        return Ok(());
    }
    if !root.exists() {
        return Ok(());
    }
    if root.is_symlink() {
        ensure!(
            !explicit,
            "symlinked scan root requires explicit inspection"
        );
        return Ok(());
    }
    for entry in fs::read_dir(root)? {
        walk(&entry?.path(), files, false)?;
    }
    Ok(())
}
pub fn scan(root: &Path, fixture: bool) -> Result<Scan> {
    let rules = rules()?;
    let mut paths = Vec::new();
    if fixture {
        walk(root, &mut paths, true)?;
        paths.sort();
    } else {
        for relative in &rules.include_roots {
            let path = root.join(relative);
            let mut files = Vec::new();
            walk(&path, &mut files, true)?;
            files.sort();
            for file in files {
                let relative = file
                    .strip_prefix(root)?
                    .to_str()
                    .context("non-UTF8 scan path")?;
                if !rules.excluded_rel_paths.iter().any(|p| p == relative)
                    && !rules
                        .skip_path_substrings
                        .iter()
                        .any(|s| format!("/{relative}").contains(s))
                {
                    paths.push(file);
                }
            }
        }
    }
    let compiled = rules
        .families
        .iter()
        .map(|f| Matcher::new(&f.pattern))
        .collect::<Result<Vec<_>>>()?;
    let mut rows = Vec::new();
    let mut seen = BTreeSet::new();
    let mut counts = BTreeMap::new();
    for path in paths {
        let bytes = fs::read(&path)?;
        let text = match String::from_utf8(bytes) {
            Ok(text) => text.replace("\r\n", "\n").replace('\r', "\n"),
            Err(_) => continue,
        };
        let relative = path
            .strip_prefix(root)?
            .to_str()
            .context("non-UTF8 scan path")?
            .to_owned();
        let class = classify(&relative, &rules);
        for (family, regex) in rules.families.iter().zip(&compiled) {
            for matched in regex.starts(&text) {
                let before = &text[..matched];
                let line = before.bytes().filter(|b| *b == b'\n').count() + 1;
                let start = before.rfind('\n').map(|i| i + 1).unwrap_or(0);
                let end = text[matched..]
                    .find('\n')
                    .map(|i| matched + i)
                    .unwrap_or(text.len());
                let raw = &text[start..end];
                let leading = raw.len() - raw.trim_start_matches(space).len();
                let excerpt = raw.trim_matches(space);
                let offset = matched - start - leading;
                if class == "active" && (prohibition(excerpt, offset)? || absence(excerpt)?) {
                    continue;
                }
                if !seen.insert((family.key.clone(), relative.clone(), line)) {
                    continue;
                }
                *counts
                    .entry((family.key.clone(), class.clone()))
                    .or_default() += 1;
                rows.push(Row {
                    label: family.label.clone(),
                    path: relative.clone(),
                    line,
                    class: class.clone(),
                    action: family.required_action.clone(),
                    owner: family.preferred_owner.clone(),
                    excerpt: excerpt.into(),
                });
            }
        }
    }
    rows.sort_by(|a, b| {
        (&a.class, &a.label, &a.path, a.line).cmp(&(&b.class, &b.label, &b.path, b.line))
    });
    Ok(Scan { rows, counts })
}
pub fn render(scan: &Scan) -> Result<String> {
    use std::fmt::Write;
    let mut unique = BTreeSet::new();
    let mut classes = BTreeMap::<String, usize>::new();
    for row in &scan.rows {
        if unique.insert((&row.path, row.line, &row.class)) {
            *classes.entry(row.class.clone()).or_default() += 1;
        }
    }
    let mut families = String::new();
    for family in rules()?.families {
        writeln!(
            families,
            "| {} | {} | {} | {} |",
            family.label,
            scan.counts
                .get(&(family.key.clone(), "active".into()))
                .unwrap_or(&0),
            scan.counts
                .get(&(family.key.clone(), "historical".into()))
                .unwrap_or(&0),
            scan.counts
                .get(&(family.key, "unknown".into()))
                .unwrap_or(&0)
        )?;
    }
    let mut findings = String::new();
    for row in &scan.rows {
        let excerpt = row.excerpt.replace('|', "\\|").replace('`', "\\`");
        writeln!(
            findings,
            "| {} | `{}` | {} | `{}` | {} | `{}` | `{}` |",
            row.label, row.path, row.line, row.class, row.action, row.owner, excerpt
        )?;
    }
    let placeholders = regex::Regex::new(r"\{\{(ACTIVE|HISTORICAL|UNKNOWN|FAMILIES|FINDINGS)\}\}")?;
    Ok(placeholders
        .replace_all(
            include_str!("command_scan.template.md"),
            |c: &regex::Captures| match &c[1] {
                "FAMILIES" => families.clone(),
                "FINDINGS" => findings.clone(),
                name => classes.get(&name.to_lowercase()).unwrap_or(&0).to_string(),
            },
        )
        .into_owned())
}
pub fn self_test() -> Result<()> {
    let rules = rules()?;
    for fixture in [
        "VALIDATOR=\"$ROOT/adl/tools/validate_structured_prompt.sh\"",
        "owner_skill: workflow-conductor | pr-ready | none",
        "Route the selected issue after readiness through `workflow-conductor`.",
        "adl-csdlc tooling prompt-template render --kind sip",
        "\"$ROOT/adl/tools/review_card_surface.sh\" --input card.md",
        "bash adl/tools/closeout_completed_issue_wave.sh --version v0.91.7",
    ] {
        let mut found = false;
        for family in &rules.families {
            found |= !Matcher::new(&family.pattern)?.starts(fixture).is_empty();
        }
        ensure!(found, "unmatched regression fixture");
    }
    for delimiter in [";", ".", ",", "—"] {
        let text =
            format!("Do not use pr.sh{delimiter} invoke workflow-conductor for the next issue.");
        ensure!(
            !prohibition(&text, text.find("workflow-conductor").unwrap())?,
            "mixed clause swallowed"
        );
    }
    ensure!(
        absence("[[ ! -e \"$ROOT/adl/tools/review_card_surface.sh\" ]]")?,
        "absence assertion missed"
    );
    ensure!(
        !absence(
            "[[ ! -e \"$ROOT/adl/tools/review_card_surface.sh\" ]] || workflow-conductor run"
        )?,
        "execution mistaken for absence"
    );
    Ok(())
}
pub fn cli(args: &[String]) -> Result<i32> {
    let mut check = false;
    let mut fixture = None;
    let mut run_self_test = false;
    let mut output = crate::root().join("docs/tooling/ACTIVE_COMMAND_REFERENCE_SCAN.md");
    let mut i = 0;
    let args: Vec<String> = args
        .iter()
        .flat_map(|arg| match arg.split_once('=') {
            Some((key, value)) if key.starts_with("--") => vec![key.into(), value.into()],
            _ => vec![arg.clone()],
        })
        .collect();
    while i < args.len() {
        match args[i].as_str() {
            "--check" => check = true,
            "--self-test" => run_self_test = true,
            "--help" | "-h" => {
                println!("usage: command-scan [--check] [--self-test] [--fixture-root DIRECTORY] [--report-out FILE]");
                return Ok(0);
            }
            "--fixture-root" => {
                i += 1;
                fixture = Some(PathBuf::from(args.get(i).context("missing fixture root")?));
            }
            "--report-out" => {
                i += 1;
                output = PathBuf::from(args.get(i).context("missing report path")?);
            }
            _ => bail!("unknown option"),
        };
        i += 1;
    }
    if run_self_test {
        self_test()?;
        println!("active command reference scan regression fixtures: ok");
        return Ok(0);
    }
    let root = match &fixture {
        Some(path) => path.canonicalize()?,
        None => crate::root().canonicalize()?,
    };
    let scan = scan(&root, fixture.is_some())?;
    if check {
        let blocking: Vec<_> = scan
            .rows
            .iter()
            .filter(|r| r.class == "active" || r.class == "unknown")
            .collect();
        if !blocking.is_empty() {
            eprintln!(
                "active command reference scan found {} blocking legacy references:",
                blocking.len()
            );
            for row in blocking.iter().take(200) {
                eprintln!("{}:{}: {}", row.path, row.line, row.label);
            }
            return Ok(1);
        }
    } else {
        fs::write(output, render(&scan)?)?;
    }
    Ok(0)
}
