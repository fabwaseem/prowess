// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! What is installed, and whether it is still what was installed.

use crate::context::{Engine, ScopeContext};
use crate::error::EngineError;
use crate::fsx::is_link;
use crate::lockfile::LockEntry;
use crate::ops::parallel;
use crate::plan::{Folder, read_folder};
use prowess_agents::{Scope, agents};
use prowess_core::{FileSet, SKILL_FILE};
use serde::Serialize;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize)]
pub struct Installed {
    #[serde(flatten)]
    pub entry: LockEntry,
    /// Agents that read at least one of the folders, requested or not.
    pub visible_to: Vec<&'static str>,
    /// Folders the skill should be in but is not.
    pub missing: Vec<String>,
}

/// A skill folder that is not in the lockfile.
#[derive(Debug, Clone, Serialize)]
pub struct Unmanaged {
    pub name: String,
    pub dir: String,
    pub path: PathBuf,
    pub link: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct Inventory {
    pub scope: Scope,
    pub base: PathBuf,
    pub installed: Vec<Installed>,
    pub unmanaged: Vec<Unmanaged>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum TargetState {
    Ok,
    Edited,
    Missing,
    Link,
    Unreadable,
}

#[derive(Debug, Clone, Serialize)]
pub struct TargetStatus {
    pub name: String,
    pub dir: String,
    pub path: PathBuf,
    pub state: TargetState,
}

pub(crate) fn all_dirs(scope: Scope) -> BTreeSet<&'static str> {
    agents()
        .into_iter()
        .flat_map(|agent| agent.dirs(scope))
        .copied()
        .collect()
}

fn checksum_of(path: &Path) -> Result<String, TargetState> {
    match read_folder(path) {
        Folder::Absent => Err(TargetState::Missing),
        Folder::Link => Err(TargetState::Link),
        Folder::Unreadable(_) => Err(TargetState::Unreadable),
        Folder::Files(files) => Ok(files.checksum()),
    }
}

impl Engine {
    /// Of everything in a folder. Not read again if that was asked for with
    /// [`Engine::remember_folders`] and nothing changed.
    pub(crate) fn checksum(&self, path: &Path) -> Result<String, TargetState> {
        if is_link(path) {
            return Err(TargetState::Link);
        }
        self.fact(path, "checksum", || checksum_of(path))
    }

    /// Like [`ScopeContext::status`], but may go by what is known.
    pub fn status(&self, context: &ScopeContext) -> Result<Vec<TargetStatus>, EngineError> {
        context.status_by(|path| self.checksum(path))
    }
}

impl ScopeContext {
    /// Reads folder names only, so it stays fast with thousands of skills.
    pub fn inventory(&self) -> Result<Inventory, EngineError> {
        let lock = self.lockfile()?;
        let mut present: BTreeSet<(&str, String)> = BTreeSet::new();
        let mut unmanaged = Vec::new();
        for dir in all_dirs(self.scope) {
            let path = self.env.resolve(self.scope, &self.base, dir);
            let Ok(entries) = std::fs::read_dir(&path) else {
                continue;
            };
            for entry in entries.flatten() {
                let Ok(name) = entry.file_name().into_string() else {
                    continue;
                };
                let managed = lock
                    .skills
                    .get(&name)
                    .is_some_and(|e| e.targets.iter().any(|t| t == dir));
                if managed {
                    present.insert((dir, name));
                } else if !name.starts_with('.') && entry.path().join(SKILL_FILE).is_file() {
                    let path = entry.path();
                    unmanaged.push(Unmanaged {
                        name,
                        dir: dir.into(),
                        link: is_link(&path),
                        path,
                    });
                }
            }
        }
        let installed = lock
            .skills
            .into_values()
            .map(|entry| Installed {
                visible_to: agents()
                    .into_iter()
                    .filter(|agent| {
                        agent
                            .dirs(self.scope)
                            .iter()
                            .any(|dir| entry.targets.iter().any(|t| t == dir))
                    })
                    .map(|agent| agent.id)
                    .collect(),
                missing: entry
                    .targets
                    .iter()
                    .filter(|dir| !present.contains(&(dir.as_str(), entry.name.clone())))
                    .cloned()
                    .collect(),
                entry,
            })
            .collect();
        unmanaged.sort_by(|a, b| (&a.name, &a.dir).cmp(&(&b.name, &b.dir)));
        Ok(Inventory {
            scope: self.scope,
            base: self.base.clone(),
            installed,
            unmanaged,
        })
    }

    /// Compares every installed file with the lockfile.
    pub fn status(&self) -> Result<Vec<TargetStatus>, EngineError> {
        self.status_by(checksum_of)
    }

    fn status_by(
        &self,
        look: impl Fn(&Path) -> Result<String, TargetState> + Sync,
    ) -> Result<Vec<TargetStatus>, EngineError> {
        let mut targets = Vec::new();
        for entry in self.lockfile()?.skills.into_values() {
            for dir in &entry.targets {
                let path = self.skills_dir(dir)?.join(&entry.name);
                targets.push((
                    entry.name.clone(),
                    dir.clone(),
                    path,
                    entry.checksum.clone(),
                ));
            }
        }
        let checked = parallel(targets, |(_, _, path, checksum)| match look(path) {
            Ok(found) if found == *checksum => TargetState::Ok,
            Ok(_) => TargetState::Edited,
            Err(state) => state,
        });
        Ok(checked
            .into_iter()
            .map(|((name, dir, path, _), state)| TargetStatus {
                name,
                dir,
                path,
                state,
            })
            .collect())
    }

    /// The files of an installed skill, from the first folder that has it.
    /// Also finds skills that Prowess does not manage.
    pub fn installed_files(&self, name: &str) -> Result<(PathBuf, FileSet), EngineError> {
        let inventory = self.inventory()?;
        let managed = inventory
            .installed
            .iter()
            .find(|skill| skill.entry.name == name);
        let mut paths = Vec::new();
        for dir in managed.iter().flat_map(|skill| &skill.entry.targets) {
            paths.push(self.skills_dir(dir)?.join(name));
        }
        paths.extend(
            inventory
                .unmanaged
                .into_iter()
                .filter(|u| u.name == name)
                .map(|u| u.path),
        );
        let path = paths
            .into_iter()
            .find(|path| path.is_dir())
            .ok_or_else(|| match managed {
                Some(skill) if !skill.entry.disabled.is_empty() => {
                    EngineError::Disabled(name.into())
                }
                _ => EngineError::NotInstalled(name.into()),
            })?;
        let files =
            FileSet::from_dir(&path, &prowess_core::Limits::default()).map_err(|source| {
                EngineError::Files {
                    name: name.into(),
                    source,
                }
            })?;
        Ok((path, files))
    }
}
