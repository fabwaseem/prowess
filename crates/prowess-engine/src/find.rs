// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! One search over everything that is installed, also inside the files.

use crate::context::{Engine, ScopeContext};
use crate::error::EngineError;
use crate::labels::{Label, Labels};
use crate::ops::parallel;
use crate::sets::Member;
use prowess_agents::KeptKind;
use prowess_audit::excerpt;
use prowess_core::{FileSet, Limits};
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::PathBuf;

/// Lines shown of one thing. Whoever wants more opens it.
const MOST_LINES: usize = 3;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum Place {
    Thing(Member),
    /// A file such as `AGENTS.md`.
    Instructions {
        instructions: String,
    },
    /// Something that an agent has written for itself.
    Kept {
        kept: KeptKind,
        agent: String,
        path: PathBuf,
    },
    /// A command that an agent runs by itself, and when.
    Hook {
        hook: String,
        agent: String,
        path: PathBuf,
    },
    /// Something that starts with the computer or a terminal.
    StartUp {
        start_up: PathBuf,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FoundLine {
    /// Within the skill or plugin. Empty for what is not from a file.
    pub file: String,
    /// The first line is 1. 0 for what is not from a file.
    pub line: usize,
    /// A part of the line, without keys.
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Found {
    #[serde(flatten)]
    pub place: Place,
    /// Its name has all the words.
    pub named: bool,
    pub lines: Vec<FoundLine>,
    /// How many lines there are that are not shown.
    pub more: usize,
}

/// Something to look through.
pub(crate) struct Heap {
    pub place: Place,
    pub name: String,
    /// Texts about it that are not in its files.
    pub about: Vec<String>,
    /// A folder, or one file.
    pub path: Option<PathBuf>,
}

impl Heap {
    pub fn look(&self, words: &[String]) -> Option<Found> {
        let name = self.name.to_lowercase();
        let named = words.iter().all(|word| name.contains(word));
        let mut lines = Vec::new();
        let mut more = 0;
        let mut see = |file: &str, text: &str, numbered: bool| {
            for (at, line) in text.lines().enumerate() {
                let Some(text) = excerpt(line, words) else {
                    continue;
                };
                if lines.len() == MOST_LINES {
                    more += 1;
                    continue;
                }
                lines.push(FoundLine {
                    file: file.into(),
                    line: if numbered { at + 1 } else { 0 },
                    text,
                });
            }
        };
        for text in &self.about {
            see("", text, false);
        }
        match &self.path {
            Some(path) if path.is_dir() => {
                // One that is too large or cannot be read is found by its name.
                let files = FileSet::from_dir(path, &Limits::default()).unwrap_or_default();
                for (file, entry) in files.iter() {
                    if let Ok(text) = std::str::from_utf8(&entry.bytes) {
                        see(file, text, true);
                    }
                }
            }
            Some(path) => {
                let small = std::fs::metadata(path).is_ok_and(|meta| meta.len() < 1 << 20);
                if let Some(text) = small.then(|| std::fs::read_to_string(path).ok()).flatten() {
                    see("", &text, true);
                }
            }
            None => {}
        }
        (named || !lines.is_empty()).then(|| Found {
            place: self.place.clone(),
            named,
            lines,
            more,
        })
    }
}

fn said(labels: &Labels, member: &Member) -> Vec<String> {
    let Some(Label { tags, note, .. }) = labels.get(member) else {
        return Vec::new();
    };
    let tags = (!tags.is_empty()).then(|| format!("Tags: {}", tags.join(", ")));
    let note = (!note.is_empty()).then(|| note.clone());
    tags.into_iter().chain(note).collect()
}

impl Engine {
    /// What has all of these words, in its name or in one line. Upper and
    /// lower case are the same. What is found by its name comes first.
    pub fn search_installed(
        &self,
        context: &ScopeContext,
        words: &[String],
    ) -> Result<Vec<Found>, EngineError> {
        let words = words.iter().flat_map(|word| word.split_whitespace());
        let words: Vec<String> = words.map(str::to_lowercase).collect();
        if words.is_empty() {
            return Ok(Vec::new());
        }
        let mut found: Vec<Found> = parallel(self.heaps(context)?, |heap| heap.look(&words))
            .into_iter()
            .filter_map(|(_, found)| found)
            .collect();
        found.sort_by_key(|one| !one.named);
        Ok(found)
    }

    fn heaps(&self, context: &ScopeContext) -> Result<Vec<Heap>, EngineError> {
        let labels = self.labels()?;
        let inventory = context.inventory()?;
        let mut skills: BTreeMap<String, Option<PathBuf>> = BTreeMap::new();
        for skill in inventory.installed {
            let entry = skill.entry;
            let folders = entry.targets.iter().map(|dir| {
                let skills = self
                    .environment()
                    .resolve(context.scope, &context.base, dir);
                skills.join(&entry.name)
            });
            let folder = { folders }.find(|path| path.is_dir());
            skills.insert(entry.name, folder);
        }
        for skill in inventory.unmanaged {
            skills.entry(skill.name).or_insert(Some(skill.path));
        }
        let mut heaps = Vec::new();
        let mut add = |member: Member, mut about: Vec<String>, path: Option<PathBuf>| {
            about.extend(said(&labels, &member));
            heaps.push(Heap {
                name: member.name().into(),
                place: Place::Thing(member),
                about,
                path,
            });
        };
        for (name, folder) in skills {
            add(Member::Skill { name }, Vec::new(), folder);
        }
        let mut servers: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for copy in self.servers(context).servers {
            let about = servers.entry(copy.entry.name).or_default();
            if let Ok(link) = copy.entry.link {
                let what = link.shown();
                if !about.contains(&what) {
                    about.push(what);
                }
            }
        }
        for (name, about) in servers {
            add(Member::Server { name }, about, None);
        }
        for plugin in self.plugins(context).plugins {
            let member = Member::Plugin {
                name: plugin.id,
                agent: plugin.agent.into(),
            };
            add(
                member,
                plugin.description.into_iter().collect(),
                plugin.path,
            );
        }
        for file in self.instructions(context).files {
            heaps.push(Heap {
                place: Place::Instructions {
                    instructions: file.name.clone(),
                },
                name: file.name,
                about: Vec::new(),
                path: Some(file.path),
            });
        }
        Ok(heaps)
    }
}
