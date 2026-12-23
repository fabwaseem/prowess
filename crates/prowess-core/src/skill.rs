// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! `SKILL.md` parsing, following the Agent Skills specification.

use serde_json::{Map, Value};
use thiserror::Error;

pub const SKILL_FILE: &str = "SKILL.md";

/// Larger than any real `SKILL.md`, small enough to parse quickly.
const MAX_SKILL_FILE: usize = 1024 * 1024;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum SkillError {
    #[error("SKILL.md is missing")]
    Missing,
    #[error("SKILL.md is not valid UTF-8")]
    NotUtf8,
    #[error("SKILL.md is larger than 1 MiB")]
    TooLarge,
    #[error("SKILL.md must start with a `---` line, followed by YAML and a closing `---` line")]
    NoFrontmatter,
    #[error("the YAML frontmatter is invalid: {0}")]
    Yaml(String),
    #[error("the YAML frontmatter must be a list of `key: value` fields")]
    NotAMapping,
    #[error("the `{0}` field is missing or empty")]
    MissingField(&'static str),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Skill {
    pub name: String,
    pub description: String,
    /// Every field, including vendor extensions we do not interpret.
    pub fields: Map<String, Value>,
    pub body: String,
    /// The YAML was invalid and only parsed after quoting plain values.
    pub repaired: bool,
}

/// What an agent can say about a skill, command or subagent without reading
/// all of it. Sizes are in characters.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listed {
    pub name: String,
    /// The description, and when to use it.
    pub described: usize,
    /// Only a person may start it.
    pub hidden: bool,
    /// The whole file.
    pub size: usize,
}

impl Listed {
    /// Forgives what [`Skill::parse`] does not: agents do so as well.
    pub fn read(bytes: &[u8], name: &str) -> Self {
        let text = String::from_utf8_lossy(bytes);
        let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
        let (yaml, body) = split_frontmatter(text).unwrap_or(("", text));
        let fields = parse_yaml(yaml).or_else(|_| parse_yaml(&quote_plain_values(yaml)));
        let fields = fields.unwrap_or_default();
        let field = |name: &str| fields.get(name).and_then(scalar).unwrap_or_default();
        let length = |text: &str| text.trim().chars().count();
        let described = match length(&field("description")) {
            0 => {
                let lines = body.lines().map(str::trim);
                lines.filter(|line| !line.is_empty()).map(length).next()
            }
            some => Some(some),
        };
        let own = field("name");
        Self {
            name: if own.is_empty() { name.into() } else { own },
            described: described.unwrap_or(0) + length(&field("when_to_use")),
            hidden: fields.get("disable-model-invocation") == Some(&Value::Bool(true)),
            size: text.chars().count(),
        }
    }
}

impl Skill {
    pub fn parse(bytes: &[u8]) -> Result<Self, SkillError> {
        if bytes.len() > MAX_SKILL_FILE {
            return Err(SkillError::TooLarge);
        }
        let text = std::str::from_utf8(bytes).map_err(|_| SkillError::NotUtf8)?;
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        let (yaml, body) = split_frontmatter(text).ok_or(SkillError::NoFrontmatter)?;

        let (value, repaired) = match parse_yaml(yaml) {
            Ok(value) => (value, false),
            Err(first) => match parse_yaml(&quote_plain_values(yaml)) {
                Ok(value) => (value, true),
                Err(_) => return Err(SkillError::Yaml(first)),
            },
        };
        let Value::Object(fields) = value else {
            return Err(SkillError::NotAMapping);
        };
        Ok(Self {
            name: required(&fields, "name")?,
            description: required(&fields, "description")?,
            fields,
            body: body.to_string(),
            repaired,
        })
    }

    /// The author's own version claim. Informational only.
    pub fn version(&self) -> Option<String> {
        scalar(self.fields.get("metadata")?.get("version")?)
    }

    pub fn text_field(&self, name: &str) -> Option<String> {
        scalar(self.fields.get(name)?)
    }
}

fn scalar(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.trim().to_string()),
        Value::Number(number) => Some(number.to_string()),
        _ => None,
    }
}

fn required(fields: &Map<String, Value>, name: &'static str) -> Result<String, SkillError> {
    fields
        .get(name)
        .and_then(scalar)
        .filter(|text| !text.is_empty())
        .ok_or(SkillError::MissingField(name))
}

fn parse_yaml(yaml: &str) -> Result<Value, String> {
    serde_saphyr::from_str(yaml).map_err(|error| {
        let text = error.to_string();
        text.lines().next().unwrap_or("unknown error").to_string()
    })
}

fn split_frontmatter(text: &str) -> Option<(&str, &str)> {
    let first_end = text.find('\n')?;
    if text[..first_end].trim_end() != "---" {
        return None;
    }
    let start = first_end + 1;
    let mut offset = start;
    for line in text[start..].split_inclusive('\n') {
        if line.trim_end() == "---" {
            return Some((&text[start..offset], &text[offset + line.len()..]));
        }
        offset += line.len();
    }
    None
}

/// Other clients accept `description: Use when: …`, which YAML does not.
/// Quoting top-level plain values recovers those files.
fn quote_plain_values(yaml: &str) -> String {
    let mut out = String::with_capacity(yaml.len() + 16);
    for line in yaml.lines() {
        match line.split_once(": ") {
            Some((key, value))
                if !line.starts_with([' ', '\t', '#', '-'])
                    && !value.trim().is_empty()
                    && !value
                        .trim_start()
                        .starts_with(['"', '\'', '|', '>', '[', '{', '&', '*', '!']) =>
            {
                out.push_str(key);
                out.push_str(": '");
                out.push_str(&value.trim().replace('\'', "''"));
                out.push('\'');
            }
            _ => out.push_str(line),
        }
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_fields_and_body() {
        let skill = Skill::parse(
            b"---\r\nname: pdf\r\ndescription: Read PDFs.\r\nmetadata:\r\n  version: 1.2\r\nhooks: [a]\r\n---\r\n# Body\r\n",
        )
        .unwrap();
        assert_eq!(
            (skill.name.as_str(), skill.description.as_str()),
            ("pdf", "Read PDFs.")
        );
        assert_eq!(skill.version().as_deref(), Some("1.2"));
        assert!(skill.fields.contains_key("hooks"));
        assert_eq!(skill.body, "# Body\r\n");
        assert!(!skill.repaired);
    }

    #[test]
    fn repairs_unquoted_colons() {
        let skill =
            Skill::parse(b"---\nname: x\ndescription: Use when: it's needed\n---\n").unwrap();
        assert_eq!(skill.description, "Use when: it's needed");
        assert!(skill.repaired);
    }

    #[test]
    fn reports_what_is_wrong() {
        let parse = |text: &str| Skill::parse(text.as_bytes()).unwrap_err();
        assert_eq!(parse("# no frontmatter"), SkillError::NoFrontmatter);
        assert_eq!(parse("---\nname: x\n"), SkillError::NoFrontmatter);
        assert_eq!(
            parse("---\nname: x\n---\n"),
            SkillError::MissingField("description")
        );
        assert_eq!(
            parse("---\nname: ''\ndescription: y\n---\n"),
            SkillError::MissingField("name")
        );
        assert_eq!(parse("---\n- a\n---\n"), SkillError::NotAMapping);
        assert!(matches!(parse("---\nname: [\n---\n"), SkillError::Yaml(_)));
        assert_eq!(Skill::parse(b"---\n\xff").unwrap_err(), SkillError::NotUtf8);
    }

    #[test]
    fn alias_bombs_do_not_expand() {
        let mut yaml = String::from("---\nname: x\ndescription: y\na0: &a0 [x,x,x,x,x,x,x,x,x]\n");
        for i in 1..12 {
            let previous = format!("*a{}", i - 1);
            yaml.push_str(&format!("a{i}: &a{i} [{}]\n", vec![previous; 9].join(",")));
        }
        yaml.push_str("---\n");
        assert!(Skill::parse(yaml.as_bytes()).is_err());
    }
}
