// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

use crate::error::{EngineError, IoContext};
use crate::resolve::Requirement;
use prowess_agents::{Scope, agents};
use prowess_core::{check_relative_path, is_valid_name};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

const VERSION: u32 = 1;
const HEADER: &str = "# Written by Prowess. Commit this file; do not edit it by hand.\n";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LockEntry {
    pub name: String,
    /// `github:owner/repo`, `gitlab:…`, `git:<url>` or `path:<folder>`.
    pub source: String,
    /// Folder inside the source. Empty when the source is the skill.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub path: String,
    /// What was asked for: a tag, branch, range or commit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub requested: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision: Option<String>,
    /// The author's claim. Never used for trust.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    pub checksum: String,
    pub agents: Vec<String>,
    /// Folders that hold the skill now.
    pub targets: Vec<String>,
    /// Folders it goes back to when it is enabled. Empty unless disabled, and
    /// then `targets` is empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub disabled: Vec<String>,
    /// Here only because other skills need it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub dependency: bool,
    /// What other skills ask for, when that differs from `requested`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub constraint: Option<String>,
    /// The skills it needs, as its author wrote them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub requires: Vec<Requirement>,
}

impl LockEntry {
    /// The request that led to the installed revision.
    pub fn deciding(&self) -> Option<&str> {
        self.constraint.as_deref().or(self.requested.as_deref())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Lockfile {
    pub skills: BTreeMap<String, LockEntry>,
}

#[derive(Serialize, Deserialize)]
struct Document {
    version: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    skills: Vec<LockEntry>,
}

impl Lockfile {
    pub fn read(path: &Path, scope: Scope) -> Result<Self, EngineError> {
        match fs::read_to_string(path) {
            Ok(text) => Self::parse(&text, scope).map_err(|reason| EngineError::Lockfile {
                path: path.to_path_buf(),
                reason,
            }),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(error).at("read", path),
        }
    }

    /// A lockfile arrives with a cloned project, so every value that later
    /// becomes a path or a git argument is checked here.
    pub fn parse(text: &str, scope: Scope) -> Result<Self, String> {
        #[derive(Deserialize)]
        struct Head {
            version: u32,
        }
        let first_line = |error: toml::de::Error| error.message().to_string();
        let head: Head = toml::from_str(text).map_err(first_line)?;
        if head.version != VERSION {
            return Err(format!(
                "it has version {}, and this Prowess reads version {VERSION}",
                head.version
            ));
        }
        let document: Document = toml::from_str(text).map_err(first_line)?;
        let mut skills = BTreeMap::new();
        for entry in document.skills {
            check_entry(&entry, scope)
                .map_err(|why| format!("skill `{}`: {why}", entry.name.escape_debug()))?;
            let name = entry.name.clone();
            if skills.insert(name.clone(), entry).is_some() {
                return Err(format!("skill `{name}` is listed twice"));
            }
        }
        Ok(Self { skills })
    }

    pub fn render(&self) -> String {
        let document = Document {
            version: VERSION,
            skills: self.skills.values().cloned().collect(),
        };
        let body = toml::to_string(&document).expect("strings and lists always serialise");
        format!("{HEADER}{body}")
    }
}

fn check_entry(entry: &LockEntry, scope: Scope) -> Result<(), String> {
    if !is_valid_name(&entry.name) {
        return Err("the name is not valid".into());
    }
    if !entry.path.is_empty() {
        check_relative_path(&entry.path).map_err(|error| error.to_string())?;
    }
    for requirement in &entry.requires {
        requirement.check(entry)?;
    }
    let hex =
        |text: &str, length| text.len() == length && text.bytes().all(|b| b.is_ascii_hexdigit());
    if !entry
        .checksum
        .strip_prefix("sha256:")
        .is_some_and(|sum| hex(sum, 64))
    {
        return Err("the checksum is not valid".into());
    }
    if entry
        .revision
        .as_deref()
        .is_some_and(|revision| !hex(revision, 40) && !hex(revision, 64))
    {
        return Err("the revision is not a full commit ID".into());
    }
    // A folder or a website has no versions; the checksum has to do.
    let versioned = !["path:", "web:"]
        .iter()
        .any(|kind| entry.source.starts_with(kind));
    if entry.revision.is_none() && versioned {
        return Err("the revision is missing".into());
    }
    if !entry.disabled.is_empty() && !entry.targets.is_empty() {
        return Err("it is both enabled and disabled".into());
    }
    for target in entry.targets.iter().chain(&entry.disabled) {
        // Removing a skill deletes `target/name`, so only folders that belong
        // to a known agent are accepted.
        if !agents()
            .into_iter()
            .any(|agent| agent.dirs(scope).contains(&target.as_str()))
        {
            return Err(format!(
                "`{}` is not a skills folder of any known agent. If it belongs to a program of your own, describe that with `prowess agents add`",
                target.escape_debug()
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry() -> LockEntry {
        LockEntry {
            name: "pdf".into(),
            source: "github:o/r".into(),
            path: "skills/pdf".into(),
            requested: Some("^1".into()),
            revision: Some("a".repeat(40)),
            version: None,
            checksum: format!("sha256:{}", "0".repeat(64)),
            agents: vec!["claude-code".into()],
            targets: vec![".claude/skills".into()],
            ..LockEntry::default()
        }
    }

    fn render(entry: LockEntry) -> String {
        Lockfile {
            skills: [(entry.name.clone(), entry)].into(),
        }
        .render()
    }

    #[test]
    fn round_trips() {
        let text = render(entry());
        assert_eq!(
            Lockfile::parse(&text, Scope::Project).unwrap().render(),
            text
        );
        assert_eq!(
            Lockfile::parse(&Lockfile::default().render(), Scope::User).unwrap(),
            Lockfile::default()
        );
    }

    #[test]
    fn refuses_hostile_or_unknown_content() {
        let edits: [fn(&mut LockEntry); 8] = [
            |e| e.name = "../x".into(),
            |e| e.path = "../../x".into(),
            |e| e.targets = vec!["../../".into()],
            |e| e.targets = vec!["src".into()],
            |e| e.checksum = "md5:0".into(),
            |e| e.revision = Some("--upload-pack=x".into()),
            |e| e.revision = Some("main".into()),
            |e| e.revision = None,
        ];
        for (i, edit) in edits.iter().enumerate() {
            let mut bad = entry();
            edit(&mut bad);
            assert!(
                Lockfile::parse(&render(bad), Scope::Project).is_err(),
                "edit {i}"
            );
        }
        assert!(
            Lockfile::parse("version = 2", Scope::Project)
                .unwrap_err()
                .contains("version 2")
        );
        assert!(Lockfile::parse("nonsense", Scope::Project).is_err());
        let twice = render(entry()) + render(entry()).split_once("[[").unwrap().1;
        assert!(
            Lockfile::parse(
                &twice.replace("\n[skills]]", "\n[[skills]]"),
                Scope::Project
            )
            .is_err()
        );
    }
}
