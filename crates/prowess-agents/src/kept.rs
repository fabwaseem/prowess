// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Where agents keep what they write down by themselves: memories, and tasks
//! that start later. From the documentation of each agent, or its source, read
//! in December 2026. What is only on a server, or in a database, is not here.

use crate::{Environment, Scope, guide};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

const DEEPEST: usize = 3;
const MOST: usize = 1000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum KeptKind {
    Memory,
    /// Something the agent does later without being asked again.
    Task,
}

use KeptKind::{Memory, Task};

/// Files or folders. `*` stands for any one folder, mostly one per project.
struct Place {
    agent: &'static str,
    kind: KeptKind,
    user: &'static [&'static str],
    project: &'static [&'static str],
}

const fn place(
    agent: &'static str,
    kind: KeptKind,
    user: &'static [&'static str],
    project: &'static [&'static str],
) -> Place {
    Place {
        agent,
        kind,
        user,
        project,
    }
}

static PLACES: &[Place] = &[
    place(
        "claude-code",
        Memory,
        &[".claude/projects/*/memory", ".claude/agent-memory"],
        &[".claude/agent-memory", ".claude/agent-memory-local"],
    ),
    // One stays there after the task was deleted in the app.
    place(
        "claude-code",
        Task,
        &[".claude/scheduled-tasks"],
        &[".claude/scheduled_tasks.json"],
    ),
    place(
        "codex",
        Memory,
        &[".codex/memories", ".codex/memories_v2"],
        &[],
    ),
    place("gemini-cli", Memory, &[".gemini/tmp/*/memory"], &[]),
    place("windsurf", Memory, &[".codeium/windsurf/memories"], &[]),
    place(
        "qwen-code",
        Memory,
        &[".qwen/memories", ".qwen/projects/*/memory"],
        &[".qwen/team-memory"],
    ),
    place(
        "kiro",
        Memory,
        &[".kiro/memories", ".kiro/identities/*/memories"],
        &[],
    ),
    place(
        "qoder",
        Memory,
        &[".qoder/memory", ".qoder/projects/*/memory"],
        &[],
    ),
    place("qoder", Task, &[], &[".qoder/scheduled_tasks.json"]),
    place(
        "codebuddy",
        Memory,
        &[".codebuddy/memories", ".codebuddy/projects/*/memory"],
        &[],
    ),
    place("codebuddy", Task, &[], &[".codebuddy/scheduled_tasks.json"]),
    place("grok", Memory, &[".grok/memory", ".grok/memory-v2"], &[]),
    place(
        "hermes",
        Memory,
        if cfg!(windows) {
            &[
                "AppData/Local/hermes/memories",
                "AppData/Local/hermes/profiles/*/memories",
            ]
        } else {
            &[".hermes/memories", ".hermes/profiles/*/memories"]
        },
        &[],
    ),
    place(
        "hermes",
        Task,
        if cfg!(windows) {
            &["AppData/Local/hermes/cron/jobs.json"]
        } else {
            &[".hermes/cron/jobs.json"]
        },
        &[],
    ),
    place(
        "openclaw",
        Memory,
        &[
            ".openclaw/workspace/MEMORY.md",
            ".openclaw/workspace/USER.md",
            ".openclaw/workspace/memory",
        ],
        &[],
    ),
    place(
        "goose",
        Memory,
        &[".config/goose/memory"],
        &[".goose/memory"],
    ),
    place("kilo", Memory, &[".local/share/kilo/memory"], &[]),
    place("trae", Memory, &[".trae/memory"], &[]),
    place("cline", Memory, &[], &["memory-bank"]),
    place("cline", Task, &[".cline/cron"], &[]),
    place("droid", Task, &[".factory/automations"], &[]),
];

/// One file that an agent has written for itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeptFile {
    pub agent: &'static str,
    pub kind: KeptKind,
    pub path: PathBuf,
    /// Its path below the folder that is known.
    pub name: String,
    /// What the agent calls the project it is about, if it says so.
    pub of: Option<String>,
}

pub fn kept_files(env: &Environment, scope: Scope, project: &Path) -> Vec<KeptFile> {
    let mut found = Vec::new();
    for place in PLACES {
        let patterns = match scope {
            Scope::User => place.user,
            Scope::Project => place.project,
        };
        for pattern in patterns {
            let (start, rest) = match pattern.split_once("/*/") {
                Some((start, rest)) => (start, Some(rest)),
                None => (*pattern, None),
            };
            let start = match guide(place.agent) {
                Some(guide) => guide.place(env, scope, project, start),
                None => env.resolve(scope, project, start),
            };
            let mut add = |path: PathBuf, of: Option<String>| {
                for (name, path) in files(&path) {
                    if found.len() < MOST {
                        found.push(KeptFile {
                            agent: place.agent,
                            kind: place.kind,
                            path,
                            name,
                            of: of.clone(),
                        });
                    }
                }
            };
            let Some(rest) = rest else {
                add(start, None);
                continue;
            };
            for folder in sorted(&start) {
                let of = folder.file_name().map(|name| name.to_string_lossy().into());
                add(folder.join(rest), of);
            }
        }
    }
    found
}

fn sorted(folder: &Path) -> Vec<PathBuf> {
    let entries = fs::read_dir(folder).into_iter().flatten().flatten();
    let mut paths: Vec<_> = entries.map(|entry| entry.path()).collect();
    paths.sort();
    paths
}

/// The file itself, or all below a folder. Links are not followed: they could
/// lead anywhere.
fn files(start: &Path) -> Vec<(String, PathBuf)> {
    let name = |path: &Path| {
        path.file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned()
    };
    let Ok(about) = fs::symlink_metadata(start) else {
        return Vec::new();
    };
    if about.is_file() {
        return vec![(name(start), start.into())];
    }
    let mut found = Vec::new();
    let mut pending = vec![(start.to_path_buf(), String::new(), 0)];
    while let Some((folder, before, depth)) = pending.pop() {
        for path in sorted(&folder) {
            let rel = format!("{before}{}", name(&path));
            match fs::symlink_metadata(&path) {
                Ok(about) if about.is_dir() && depth < DEEPEST && !rel.contains(".git") => {
                    pending.push((path, format!("{rel}/"), depth + 1));
                }
                Ok(about) if about.is_file() && is_text(&path) => found.push((rel, path)),
                _ => {}
            }
        }
    }
    found.sort();
    found
}

fn is_text(path: &Path) -> bool {
    let end = path.extension().and_then(|end| end.to_str());
    end.is_none_or(|end| {
        ["md", "txt", "json", "jsonl", "toml", "yaml", "yml", "mdc"].contains(&end)
    }) && !path
        .file_name()
        .is_some_and(|name| name.to_string_lossy().starts_with('.'))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::find;

    #[test]
    fn memories_of_all_projects_are_found() {
        assert!(PLACES.iter().all(|place| find(place.agent).is_some()));
        let folder = tempfile::tempdir().unwrap();
        let home = folder.path();
        for path in [
            ".claude/projects/D--code-app/memory/MEMORY.md",
            ".claude/projects/D--code-app/memory/deep/note.md",
            ".claude/projects/D--code-app/chat.jsonl",
            ".claude/scheduled-tasks/tidy/SKILL.md",
            ".grok/memory/index.sqlite",
        ] {
            let path = home.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "x").unwrap();
        }
        let env = Environment {
            home: home.into(),
            ..Environment::default()
        };
        let found = kept_files(&env, Scope::User, home);
        let found: Vec<_> = found
            .iter()
            .map(|file| (file.kind, file.name.as_str(), file.of.as_deref()))
            .collect();
        assert_eq!(
            found,
            [
                (Memory, "MEMORY.md", Some("D--code-app")),
                (Memory, "deep/note.md", Some("D--code-app")),
                (Task, "tidy/SKILL.md", None),
            ]
        );
    }
}
