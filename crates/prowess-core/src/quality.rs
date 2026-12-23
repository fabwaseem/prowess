// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! How carefully a skill is made, by things that anyone can check in its
//! files. It says nothing about whether the skill helps, or is harmless.

use crate::files::FileSet;
use crate::skill::{SKILL_FILE, Skill};
use crate::validate::{IssueLevel, validate};
use regex::Regex;
use serde::Serialize;
use std::sync::LazyLock;

/// One thing that was checked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Trait {
    pub code: &'static str,
    pub good: bool,
    /// What is so, or is not so.
    pub text: &'static str,
}

/// `folder` is the directory name, when the skill has one.
pub fn quality(files: &FileSet, folder: Option<&str>) -> Vec<Trait> {
    static WHEN: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r"(?i)\b(when|whenever|before|after|use (this|it|for|to)|trigger)\b")
            .expect("valid pattern")
    });
    let issues = validate(files, folder);
    let has = |code: &str| issues.iter().any(|issue| issue.code == code);
    let skill = files
        .get(SKILL_FILE)
        .and_then(|file| Skill::parse(&file.bytes).ok());
    let description = skill.as_ref().map_or("", |skill| &skill.description);
    let one = |code, good, yes, no| Trait {
        code,
        good,
        text: if good { yes } else { no },
    };
    let is_license = |path: &str| {
        let path = path.to_ascii_lowercase();
        !path.contains('/') && (path.starts_with("license") || path.starts_with("licence"))
    };
    let licensed = skill
        .as_ref()
        .is_some_and(|skill| skill.text_field("license").is_some())
        || files.iter().any(|(path, _)| is_license(path));
    let is_read = skill.is_some();
    vec![
        one(
            "format",
            issues.iter().all(|issue| issue.level != IssueLevel::Error),
            "Follows the specification",
            "Does not follow the specification",
        ),
        one(
            "described",
            is_read && !has("description-short"),
            "Says what it does",
            "Says too little about what it does",
        ),
        one(
            "when",
            WHEN.is_match(description),
            "Says when to use it",
            "Does not say when to use it",
        ),
        one(
            "instructions",
            is_read && !has("body") && !has("body-long"),
            "Instructions of a good length",
            if has("body-long") {
                "Instructions of more than 500 lines"
            } else {
                "No instructions"
            },
        ),
        one(
            "links",
            is_read && !has("broken-link"),
            "Every file it names is there",
            "Names files that are not there",
        ),
        one(
            "portable",
            is_read && !has("vendor-fields"),
            "Nothing in it is for one agent only",
            "Has settings that only some agents know",
        ),
        one("license", licensed, "Names its licence", "Names no licence"),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::Limits;

    fn bad(text: &str, more: &[&str]) -> Vec<&'static str> {
        let mut files = FileSet::new();
        for (path, text) in more
            .iter()
            .map(|path| (*path, ""))
            .chain([(SKILL_FILE, text)])
        {
            files
                .insert(path, text.into(), false, &Limits::default())
                .unwrap();
        }
        let all = quality(&files, None).into_iter();
        all.filter(|one| !one.good).map(|one| one.code).collect()
    }

    #[test]
    fn tells_what_is_missing() {
        let good = "---\nname: pdf\ndescription: Extracts text from PDF files. Use when the user mentions PDFs.\n---\nRead [a](a.md).";
        assert_eq!(bad(good, &["a.md", "LICENSE.txt"]), Vec::<&str>::new());
        assert_eq!(bad(good, &["docs/license.md"]), ["links", "license"]);
        let poor = "---\nname: pdf\ndescription: PDFs\nmodel: x\nlicense: MIT\n---\n";
        assert_eq!(
            bad(poor, &[]),
            ["described", "when", "instructions", "portable"]
        );
        assert_eq!(bad("nothing", &[]).len(), 7);
    }
}
