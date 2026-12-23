// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Links that other tools make from one agent's folder to a skill in another.
//!
//! When that skill is removed, its links lead nowhere, so they go as well. A
//! link holds no data: if moving one fails, nothing is lost, and `doctor`
//! offers to delete it. So none of this is part of the transaction.

use crate::context::{Engine, ScopeContext};
use crate::error::{EngineError, IoContext};
use crate::fsx::{exists, is_link};
use crate::inventory::all_dirs;
use crate::transaction::backup_path;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

const LIST: &str = "links.json";

/// The folder as agents name it, such as `.claude/skills`, and the full path
/// of a skill in it.
pub(crate) type Place = (&'static str, PathBuf);

/// A link that was put away together with a change.
#[derive(Debug, Serialize, Deserialize)]
struct Kept {
    /// Where it was.
    path: PathBuf,
    /// Its name inside the history entry.
    kept: String,
}

/// Links in any agent's folder that lead to one of `folders`.
pub(crate) fn leading_to(context: &ScopeContext, name: &str, folders: &[PathBuf]) -> Vec<Place> {
    let real = |path: &Path| fs::canonicalize(path).ok();
    let folders: Vec<_> = folders.iter().filter_map(|folder| real(folder)).collect();
    let mut links = copies(context, name);
    links.retain(|(_, path)| is_link(path) && real(path).is_some_and(|to| folders.contains(&to)));
    links
}

/// Every place where an agent finds something called `name`, links included.
/// Folders that are the same one are named once, and written like those of
/// [`ScopeContext::skills_dir`], so that paths can be compared.
pub(crate) fn copies(context: &ScopeContext, name: &str) -> Vec<Place> {
    let mut seen = BTreeSet::new();
    let mut paths = Vec::new();
    for dir in all_dirs(context.scope) {
        let folder = context.env.resolve(context.scope, &context.base, dir);
        let Ok(real) = fs::canonicalize(&folder) else {
            continue;
        };
        let path = real.join(name);
        if seen.insert(real) && exists(&path) {
            paths.push((dir, path));
        }
    }
    paths
}

/// Moves links into the history of change `id`.
pub(crate) fn put_away(context: &ScopeContext, id: u64, links: &[PathBuf]) {
    let mut list = Vec::new();
    for (index, path) in links.iter().enumerate() {
        if !is_link(path) {
            continue;
        }
        let kept = format!("link-{index}");
        // Fails if the history is on another drive. Then only undoing loses it.
        match fs::rename(path, backup_path(context, id, &kept)) {
            Ok(()) => list.push(Kept {
                path: path.clone(),
                kept,
            }),
            Err(_) => drop(delete(path)),
        }
    }
    if !list.is_empty() {
        let json = serde_json::to_vec_pretty(&list).expect("a list of plain text");
        drop(fs::write(backup_path(context, id, LIST), json));
    }
}

/// Puts the links of change `id` back, where nothing else is now.
pub(crate) fn put_back(context: &ScopeContext, id: u64) {
    let text = fs::read(backup_path(context, id, LIST)).unwrap_or_default();
    let list: Vec<Kept> = serde_json::from_slice(&text).unwrap_or_default();
    for link in list {
        if !exists(&link.path) {
            drop(fs::rename(backup_path(context, id, &link.kept), &link.path));
        }
    }
}

pub(crate) fn is_dead(path: &Path) -> bool {
    is_link(path) && !path.exists()
}

/// Deletes a link and never what it leads to.
fn delete(path: &Path) -> std::io::Result<()> {
    // Windows has links that count as folders. On a real folder with something
    // in it this fails.
    fs::remove_dir(path).or_else(|_| fs::remove_file(path))
}

impl Engine {
    /// Deletes a link that [`Engine::doctor`] found to lead nowhere. Anything
    /// else is refused.
    pub fn delete_dead_link(
        &self,
        contexts: &[ScopeContext],
        path: &Path,
    ) -> Result<(), EngineError> {
        let known = contexts.iter().any(|context| {
            let mut dirs = all_dirs(context.scope).into_iter();
            dirs.any(|dir| {
                let folder = context.env.resolve(context.scope, &context.base, dir);
                path.parent() == Some(&folder)
            })
        });
        if !known || !is_dead(path) {
            return Err(EngineError::Stale(path.display().to_string()));
        }
        delete(path).at("delete", path)
    }
}
