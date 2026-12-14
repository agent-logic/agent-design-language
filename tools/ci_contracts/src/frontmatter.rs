//! YAML syntax and raw duplicate-key guard. No tags instantiate host objects.
use std::{collections::BTreeSet, fs, path::Path};
use yaml_rust::{
    parser::{Event, EventReceiver, Parser},
    scanner::{Scanner, TScalarStyle, TokenType},
};
#[derive(Default)]
struct Guard {
    stack: Vec<Frame>,
    error: Option<String>,
    document: bool,
}
enum Frame {
    Mapping { keys: BTreeSet<String>, key: bool },
    Sequence,
}
impl Guard {
    fn reject(&mut self, message: impl Into<String>) {
        if self.error.is_none() {
            self.error = Some(message.into())
        }
    }
    fn node(&mut self, scalar: Option<&str>) {
        let mut error = None;
        if let Some(Frame::Mapping { keys, key }) = self.stack.last_mut() {
            if *key {
                if let Some(s) = scalar {
                    if !keys.insert(s.into()) {
                        error = Some(format!("duplicate frontmatter key {s:?}"))
                    }
                }
            }
            *key = !*key;
        }
        if let Some(e) = error {
            self.reject(e)
        }
    }
}
impl EventReceiver for Guard {
    fn on_event(&mut self, event: Event) {
        match event {
            Event::DocumentStart => self.document = true,
            Event::Alias(_) => {
                self.reject("YAML aliases are not permitted");
                self.node(None)
            }
            Event::Scalar(value, style, _, tag) => {
                if matches!(tag, Some(TokenType::Tag(ref handle,ref suffix)) if handle=="!!" && suffix=="float")
                {
                    static FLOAT: std::sync::LazyLock<regex::Regex> =
                        std::sync::LazyLock::new(|| {
                            regex::Regex::new(
                                r"^[+-]?(?:[0-9]+(?:\.[0-9]*)?|\.[0-9]+)(?:[eE][+-]?[0-9]+)?$",
                            )
                            .unwrap()
                        });
                    let number = value.trim().replace(['_', ','], "");
                    if !FLOAT.is_match(&number)
                        && ![".inf", "+.inf", "-.inf", ".nan"]
                            .contains(&number.to_lowercase().as_str())
                    {
                        self.reject(
                            "invalid or unsupported explicit YAML float; use decimal notation",
                        );
                    }
                }
                if style == TScalarStyle::Plain {
                    // Psych safe_load rejects implicit Date/Time and Symbol classes. Native
                    // validation deliberately refuses their lexical forms instead of creating
                    // objects; callers can quote these strings.
                    static DATE: std::sync::LazyLock<regex::Regex> =
                        std::sync::LazyLock::new(|| {
                            regex::Regex::new(r"^\d{4}-\d{1,2}-\d{1,2}(?:$|[Tt \t])").unwrap()
                        });
                    let date = &*DATE;
                    if date.is_match(&value) || value.starts_with(':') {
                        self.reject("quote date/time or symbol-like frontmatter values")
                    }
                }
                self.node(Some(&value));
            }
            Event::MappingStart(_) => {
                self.node(None);
                self.stack.push(Frame::Mapping {
                    keys: BTreeSet::new(),
                    key: true,
                })
            }
            Event::SequenceStart(_) => {
                self.node(None);
                self.stack.push(Frame::Sequence)
            }
            Event::MappingEnd | Event::SequenceEnd => {
                self.stack.pop();
            }
            _ => {}
        }
        if self.stack.len() > 128 {
            self.reject("frontmatter nesting exceeds 128 levels")
        }
    }
}
pub fn validate(text: &str) -> Result<(), String> {
    if text.len() > 1024 * 1024 {
        return Err("frontmatter document exceeds 1 MiB".into());
    }
    let rest = text
        .strip_prefix("---\n")
        .ok_or("missing YAML frontmatter block")?;
    let end = rest
        .find("\n---\n")
        .ok_or("missing YAML frontmatter block")?;
    let yaml = &rest[..end];
    // Reject class/custom tags and tag directives before the parser discards
    // collection tag metadata. Quoted text and comments are separate token kinds.
    let mut depth = 0usize;
    for token in Scanner::new(yaml.chars()) {
        match token.1 {
            TokenType::BlockMappingStart
            | TokenType::BlockSequenceStart
            | TokenType::FlowMappingStart
            | TokenType::FlowSequenceStart => {
                depth += 1;
                if depth > 128 {
                    return Err("frontmatter nesting exceeds 128 levels".into());
                }
            }
            TokenType::BlockEnd | TokenType::FlowMappingEnd | TokenType::FlowSequenceEnd => {
                depth = depth.saturating_sub(1);
            }
            TokenType::DocumentEnd => break,
            TokenType::TagDirective(..) => {
                return Err(
                    "YAML tag directives are outside the supported frontmatter contract".into(),
                )
            }
            TokenType::Tag(handle, suffix) => {
                if !(handle == "!!"
                    && [
                        "str", "int", "float", "bool", "null", "binary", "map", "seq",
                    ]
                    .contains(&suffix.as_str()))
                {
                    return Err("custom or class YAML tags are not permitted".into());
                }
            }
            _ => {}
        }
    }
    let mut guard = Guard::default();
    Parser::new(yaml.chars())
        .load(&mut guard, false)
        .map_err(|e| format!("invalid YAML frontmatter: {e}"))?;
    if let Some(error) = guard.error {
        return Err(error);
    }
    Ok(())
}
pub fn check(path: &Path) -> Result<(), String> {
    let text = fs::read_to_string(path).map_err(|e| e.to_string())?;
    validate(&text)
}
pub fn cli(paths: &[String]) -> Result<(), String> {
    if paths.is_empty() {
        return Err("usage: validate_skill_frontmatter.sh <SKILL.md> [<SKILL.md> ...]".into());
    }
    for path in paths {
        check(Path::new(path)).map_err(|e| format!("{path}: {e}"))?
    }
    Ok(())
}
