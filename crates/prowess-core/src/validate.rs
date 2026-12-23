// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Checks a skill against the specification and against its own files.

use crate::files::FileSet;
use crate::skill::{SKILL_FILE, Skill, SkillError};
use regex::Regex;
use serde::Serialize;
use serde_json::Value;
use std::sync::LazyLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum IssueLevel {
    /// Breaks the specification.
    Error,
    /// Allowed, but likely to cause trouble.
    Warning,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Issue {
    pub level: IssueLevel,
    pub code: &'static str,
    pub message: String,
}

pub fn is_valid_name(name: &str) -> bool {
    (1..=64).contains(&name.len())
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        && !name.starts_with('-')
        && !name.ends_with('-')
        && !name.contains("--")
}

const KNOWN_FIELDS: [&str; 6] = [
    "name",
    "description",
    "license",
    "compatibility",
    "metadata",
    "allowed-tools",
];

/// `folder` is the directory name, when the skill has one.
pub fn validate(files: &FileSet, folder: Option<&str>) -> Vec<Issue> {
    let mut issues = Issues::default();
    let parsed = files
        .get(SKILL_FILE)
        .ok_or(SkillError::Missing)
        .and_then(|entry| Skill::parse(&entry.bytes));
    match parsed {
        Ok(skill) => check_skill(&skill, files, folder, &mut issues),
        Err(error) => issues.error("skill-file", error.to_string()),
    }
    issues.0
}

#[derive(Default)]
struct Issues(Vec<Issue>);

impl Issues {
    fn error(&mut self, code: &'static str, message: impl Into<String>) {
        self.push(IssueLevel::Error, code, message);
    }
    fn warn(&mut self, code: &'static str, message: impl Into<String>) {
        self.push(IssueLevel::Warning, code, message);
    }
    fn push(&mut self, level: IssueLevel, code: &'static str, message: impl Into<String>) {
        self.0.push(Issue {
            level,
            code,
            message: message.into(),
        });
    }
}

fn check_skill(skill: &Skill, files: &FileSet, folder: Option<&str>, issues: &mut Issues) {
    if skill.repaired {
        issues.error(
            "yaml",
            "the frontmatter is not valid YAML; quote values that contain `: `",
        );
    }
    if !is_valid_name(&skill.name) {
        issues.error(
            "name",
            format!(
                "`name` is `{}`; use 1 to 64 lowercase letters, digits and single hyphens",
                skill.name
            ),
        );
    }
    if let Some(folder) = folder.filter(|folder| *folder != skill.name) {
        issues.error(
            "name-folder",
            format!(
                "`name` is `{}` but the folder is `{folder}`; they must match",
                skill.name
            ),
        );
    }
    let length = skill.description.chars().count();
    if length > 1024 {
        issues.error(
            "description",
            format!("`description` has {length} characters; the limit is 1024"),
        );
    } else if length < 40 {
        issues.warn(
            "description-short",
            "`description` is short; say what the skill does and when to use it",
        );
    }
    if let Some(value) = skill.fields.get("compatibility") {
        match value.as_str().map(|text| text.chars().count()) {
            Some(1..=500) => {}
            _ => issues.error(
                "compatibility",
                "`compatibility` must be text of 1 to 500 characters",
            ),
        }
    }
    if skill
        .fields
        .get("allowed-tools")
        .is_some_and(|value| !value.is_string())
    {
        issues.error(
            "allowed-tools",
            "`allowed-tools` must be one space-separated string",
        );
    }
    match skill.fields.get("metadata") {
        None => {}
        Some(Value::Object(map)) => {
            for key in map.iter().filter(|(_, v)| !v.is_string()).map(|(k, _)| k) {
                issues.warn(
                    "metadata",
                    format!("`metadata.{key}` should be a quoted string"),
                );
            }
        }
        Some(_) => issues.error("metadata", "`metadata` must be a mapping"),
    }
    let extra: Vec<_> = skill
        .fields
        .keys()
        .filter(|key| !KNOWN_FIELDS.contains(&key.as_str()))
        .map(String::as_str)
        .collect();
    if !extra.is_empty() {
        issues.warn(
            "vendor-fields",
            format!(
                "not in the specification, so only some agents use them: {}",
                extra.join(", ")
            ),
        );
    }
    if skill.body.trim().is_empty() {
        issues.warn("body", "there are no instructions after the frontmatter");
    }
    let lines = skill.body.lines().count();
    if lines > 500 {
        issues.warn(
            "body-long",
            format!("the body has {lines} lines; move detail into other files past 500"),
        );
    }
    for target in broken_links(&skill.body, files) {
        issues.warn(
            "broken-link",
            format!("`{target}` is linked but not in the skill"),
        );
    }
}

fn broken_links(body: &str, files: &FileSet) -> Vec<String> {
    static LINK: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\]\(\s*<?([^)\s>]+)>?[^)]*\)").expect("valid pattern"));
    let prose = without_code(body);
    let mut broken: Vec<String> = LINK
        .captures_iter(&prose)
        .map(|capture| capture[1].to_string())
        .filter(|target| !target.contains(':') && !target.starts_with(['#', '/']))
        .filter(|target| {
            let path = target.split(['#', '?']).next().unwrap_or(target);
            let path = path.trim_start_matches("./").trim_end_matches('/');
            !path.is_empty() && !files.contains(&path.replace("%20", " "))
        })
        .collect();
    broken.sort();
    broken.dedup();
    broken
}

/// Links inside code are examples, not references.
fn without_code(body: &str) -> String {
    static INLINE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new("`[^`\n]*`").expect("valid pattern"));
    let mut out = String::with_capacity(body.len());
    let mut fence: Option<&str> = None;
    for line in body.lines() {
        let trimmed = line.trim_start();
        let marker = ["```", "~~~"].into_iter().find(|m| trimmed.starts_with(m));
        match (fence, marker) {
            (None, Some(open)) => fence = Some(open),
            (Some(open), Some(close)) if open == close => fence = None,
            (None, None) => {
                out.push_str(&INLINE.replace_all(line, ""));
                out.push('\n');
            }
            _ => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::Limits;

    const GOOD: &str = "Extracts text from PDF files. Use when the user mentions PDFs.";

    fn codes(skill_md: &str, folder: &str) -> Vec<&'static str> {
        let mut files = FileSet::new();
        let limits = Limits::default();
        files
            .insert(SKILL_FILE, skill_md.into(), false, &limits)
            .unwrap();
        files
            .insert("references/a b.md", vec![], false, &limits)
            .unwrap();
        validate(&files, Some(folder))
            .into_iter()
            .map(|issue| issue.code)
            .collect()
    }

    #[test]
    fn accepts_a_good_skill() {
        let text = format!(
            "---\nname: pdf\ndescription: {GOOD}\n---\nSee [a](references/a%20b.md#x), [dir](references/), [web](https://x.y), `[no](code.md)`\n```\n[no](fenced.md)\n```\n"
        );
        assert_eq!(codes(&text, "pdf"), Vec::<&str>::new());
    }

    #[test]
    fn finds_each_problem() {
        let head = format!("---\nname: pdf\ndescription: {GOOD}\n");
        for (text, folder, code) in [
            (format!("{head}---\nx"), "other", "name-folder"),
            (
                format!("---\nname: Pdf\ndescription: {GOOD}\n---\nx"),
                "Pdf",
                "name",
            ),
            (
                "---\nname: pdf\ndescription: Short\n---\nx".into(),
                "pdf",
                "description-short",
            ),
            (
                format!("{head}allowed-tools: [a]\n---\nx"),
                "pdf",
                "allowed-tools",
            ),
            (format!("{head}metadata: x\n---\nx"), "pdf", "metadata"),
            (
                format!("{head}metadata:\n  v: 1.0\n---\nx"),
                "pdf",
                "metadata",
            ),
            (
                format!("{head}compatibility: ''\n---\nx"),
                "pdf",
                "compatibility",
            ),
            (format!("{head}hooks: x\n---\nx"), "pdf", "vendor-fields"),
            (format!("{head}---\n"), "pdf", "body"),
            (
                format!("{head}---\n{}", "x\n".repeat(501)),
                "pdf",
                "body-long",
            ),
            (format!("{head}---\n[a](gone.md)"), "pdf", "broken-link"),
            ("nothing".into(), "pdf", "skill-file"),
        ] {
            assert_eq!(codes(&text, folder), [code], "{text}");
        }
        let long = format!("---\nname: pdf\ndescription: {}\n---\nx", "x".repeat(1025));
        assert_eq!(codes(&long, "pdf"), ["description"]);
    }

    #[test]
    fn name_rules() {
        for ok in ["a", "pdf-2", &"x".repeat(64)] {
            assert!(is_valid_name(ok));
        }
        for bad in ["", "-a", "a-", "a--b", "A", "a_b", "é", &"x".repeat(65)] {
            assert!(!is_valid_name(bad), "{bad}");
        }
    }
}
