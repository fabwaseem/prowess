// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! All-or-nothing changes to skill folders and the lockfile.
//!
//! Order of events: write the journal, stage new content, add the steps to the
//! journal, swap folders, write the lockfile, mark the journal committed, move
//! backups into history.
//! Whatever step is reached, [`recover`] can finish or undo the rest.

use crate::context::ScopeContext;
use crate::error::{EngineError, IoContext};
use crate::fsx::{exists, move_tree, remove_tree, rename, write_atomic};
use crate::lockfile::{LockEntry, Lockfile};
use prowess_core::FileSet;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const WORK_DIR: &str = ".prowess-tmp";
/// Older changes can no longer be rolled back.
const KEEP_HISTORY: usize = 30;

/// Replace (`Some`) or remove (`None`) one skill folder.
#[derive(Debug, Clone)]
pub(crate) struct Change {
    pub name: String,
    /// As written in the lockfile, such as `.claude/skills`.
    pub dir: String,
    pub path: PathBuf,
    pub new: Option<FileSet>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Phase {
    Prepared,
    Committed,
}

#[derive(Debug, Serialize, Deserialize)]
struct Step {
    name: String,
    dir: String,
    target: PathBuf,
    staged: Option<PathBuf>,
    backup: PathBuf,
    had_old: bool,
    new_checksum: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Journal {
    id: u64,
    command: String,
    phase: Phase,
    lock_before: Option<String>,
    lock_after: String,
    steps: Vec<Step>,
    work_dirs: Vec<PathBuf>,
    entries_before: BTreeMap<String, Option<LockEntry>>,
    entries_after: BTreeMap<String, Option<LockEntry>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryItem {
    pub name: String,
    pub dir: String,
    /// Folder with the previous content, inside the history entry.
    pub backup: Option<String>,
    /// Content after the change, `None` if the skill was removed.
    pub checksum: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryRecord {
    pub id: u64,
    pub command: String,
    /// Seconds since 1970.
    pub time: u64,
    pub items: Vec<HistoryItem>,
    pub before: BTreeMap<String, Option<LockEntry>>,
    pub after: BTreeMap<String, Option<LockEntry>>,
}

/// Lets tests stop at every step. Compiles to nothing otherwise.
fn checkpoint() -> Result<(), EngineError> {
    #[cfg(test)]
    return crate::tests::checkpoint();
    #[cfg(not(test))]
    Ok(())
}

fn journal_path(context: &ScopeContext) -> PathBuf {
    context.state.join("journal.json")
}

fn history_dir(context: &ScopeContext) -> PathBuf {
    context.state.join("history")
}

/// The caller must hold the scope lock and have run [`recover`].
pub(crate) fn run(
    context: &ScopeContext,
    command: &str,
    changes: Vec<Change>,
    after: &Lockfile,
) -> Result<u64, EngineError> {
    let before = context.lockfile()?;
    let lock_before = match fs::read_to_string(&context.lock_path) {
        Ok(text) => Some(text),
        Err(error) if error.kind() == ErrorKind::NotFound => None,
        Err(error) => return Err(error).at("read", &context.lock_path),
    };
    let names: BTreeSet<&String> = before.skills.keys().chain(after.skills.keys()).collect();
    let changed: Vec<&String> = names
        .into_iter()
        .filter(|name| {
            before.skills.get(*name) != after.skills.get(*name)
                || changes.iter().any(|change| change.name == **name)
        })
        .collect();
    let entries = |lock: &Lockfile| {
        changed
            .iter()
            .map(|name| ((*name).clone(), lock.skills.get(*name).cloned()))
            .collect()
    };
    let mut journal = Journal {
        id: next_id(context)?,
        command: command.into(),
        phase: Phase::Prepared,
        lock_before,
        lock_after: after.render(),
        steps: Vec::new(),
        work_dirs: Vec::new(),
        entries_before: entries(&before),
        entries_after: entries(after),
    };

    let result = prepare(context, &mut journal, changes).and_then(|()| swap(context, &mut journal));
    if let Err(error) = result {
        #[cfg(test)]
        if matches!(error, EngineError::Injected { crash: true }) {
            return Err(error);
        }
        return Err(match undo(context, &journal) {
            Ok(()) => error,
            Err(second) => EngineError::RollbackFailed(Box::new(error), Box::new(second)),
        });
    }
    // The change has happened. If tidying up fails, the journal stays and the
    // next run finishes the job.
    let id = journal.id;
    match finish(context, &journal) {
        #[cfg(test)]
        Err(error @ EngineError::Injected { .. }) => Err(error),
        _ => Ok(id),
    }
}

fn prepare(
    context: &ScopeContext,
    journal: &mut Journal,
    changes: Vec<Change>,
) -> Result<(), EngineError> {
    // Journal the working folders before creating them, so that a crash while
    // staging leaves nothing behind.
    let name = format!("{}-{}", journal.id, context.state_name());
    for change in &changes {
        let work = work_dir(&change.path, &name);
        if !journal.work_dirs.contains(&work) {
            journal.work_dirs.push(work);
        }
    }
    save(context, journal)?;
    for work in &journal.work_dirs {
        remove_tree(work)?;
        fs::create_dir_all(work).at("create", work)?;
    }
    for (index, change) in changes.into_iter().enumerate() {
        checkpoint()?;
        let skills = change.path.parent().unwrap_or(&change.path);
        fs::create_dir_all(skills).at("create", skills)?;
        let work = work_dir(&change.path, &name);
        let mut new_checksum = None;
        let staged = match &change.new {
            None => None,
            Some(files) => {
                let staged = work.join(format!("{index}-new"));
                let in_skill = |source| EngineError::Files {
                    name: change.name.clone(),
                    source,
                };
                files.write_to(&staged).map_err(in_skill)?;
                let (expected, actual) = (files.checksum(), read_back(&staged).map_err(in_skill)?);
                if expected != actual {
                    return Err(EngineError::ChecksumMismatch {
                        name: change.name,
                        expected,
                        actual,
                    });
                }
                new_checksum = Some(expected);
                Some(staged)
            }
        };
        journal.steps.push(Step {
            had_old: exists(&change.path),
            backup: work.join(format!("{index}-old")),
            name: change.name,
            dir: change.dir,
            target: change.path,
            staged,
            new_checksum,
        });
    }
    checkpoint()?;
    save(context, journal)?;
    checkpoint()
}

/// Beside the skills folder: the same volume, so renames work, but not a
/// place where agents look for skills.
fn work_dir(target: &Path, name: &str) -> PathBuf {
    let skills = target.parent().unwrap_or(target);
    skills.parent().unwrap_or(skills).join(WORK_DIR).join(name)
}

fn read_back(path: &Path) -> Result<String, prowess_core::FileSetError> {
    // The content already passed the limits once.
    FileSet::from_dir(path, &prowess_core::Limits::default()).map(|files| files.checksum())
}

fn swap(context: &ScopeContext, journal: &mut Journal) -> Result<(), EngineError> {
    for step in &journal.steps {
        if step.had_old {
            rename(&step.target, &step.backup)?;
            checkpoint()?;
        }
        if let Some(staged) = &step.staged {
            rename(staged, &step.target)?;
            checkpoint()?;
        }
    }
    // Removing what another tool installed is no reason to start a lockfile.
    let is_needed =
        journal.lock_before.is_some() || journal.entries_after.values().any(Option::is_some);
    if is_needed {
        write_atomic(&context.lock_path, journal.lock_after.as_bytes())?;
    }
    checkpoint()?;
    journal.phase = Phase::Committed;
    if let Err(error) = save(context, journal) {
        journal.phase = Phase::Prepared;
        return Err(error);
    }
    Ok(())
}

fn save(context: &ScopeContext, journal: &Journal) -> Result<(), EngineError> {
    let json = serde_json::to_vec_pretty(journal).expect("journal has only string keys");
    write_atomic(&journal_path(context), &json)
}

fn undo(context: &ScopeContext, journal: &Journal) -> Result<(), EngineError> {
    for step in journal.steps.iter().rev() {
        let moved_in = step.staged.as_ref().is_some_and(|staged| !exists(staged));
        let old_is_safe = exists(&step.backup);
        // Undoing may itself have been interrupted. Without the backup, the
        // folder at the target is the old one, already put back.
        if moved_in && (old_is_safe || !step.had_old) {
            checkpoint()?;
            remove_tree(&step.target)?;
        }
        if old_is_safe {
            checkpoint()?;
            rename(&step.backup, &step.target)?;
            checkpoint()?;
        }
    }
    // If the lockfile is not ours, the swap never got that far.
    if fs::read_to_string(&context.lock_path).is_ok_and(|text| text == journal.lock_after) {
        match &journal.lock_before {
            Some(text) => write_atomic(&context.lock_path, text.as_bytes())?,
            None => fs::remove_file(&context.lock_path).at("delete", &context.lock_path)?,
        }
    }
    clear(context, journal)
}

fn finish(context: &ScopeContext, journal: &Journal) -> Result<(), EngineError> {
    checkpoint()?;
    let entry = history_dir(context).join(journal.id.to_string());
    fs::create_dir_all(&entry).at("create", &entry)?;
    let mut items = Vec::new();
    for (index, step) in journal.steps.iter().enumerate() {
        let name = index.to_string();
        // Already moved if an earlier attempt was interrupted.
        if step.had_old && exists(&step.backup) {
            move_tree(&step.backup, &entry.join(&name))?;
        }
        checkpoint()?;
        items.push(HistoryItem {
            name: step.name.clone(),
            dir: step.dir.clone(),
            backup: step.had_old.then_some(name),
            checksum: step.new_checksum.clone(),
        });
    }
    let record = HistoryRecord {
        id: journal.id,
        command: journal.command.clone(),
        time: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |time| time.as_secs()),
        items,
        before: journal.entries_before.clone(),
        after: journal.entries_after.clone(),
    };
    let json = serde_json::to_vec_pretty(&record).expect("record has only string keys");
    write_atomic(&entry.join("record.json"), &json)?;
    checkpoint()?;
    clear(context, journal)?;
    prune(context, KEEP_HISTORY).map(drop)
}

/// Removes working folders, then the journal. In this order, so a failure
/// leaves the journal to try again.
fn clear(context: &ScopeContext, journal: &Journal) -> Result<(), EngineError> {
    for work in &journal.work_dirs {
        remove_tree(work)?;
        if let Some(parent) = work.parent() {
            // Fails when another scope is using it, which is fine.
            drop(fs::remove_dir(parent));
        }
    }
    match fs::remove_file(journal_path(context)) {
        Err(error) if error.kind() != ErrorKind::NotFound => {
            Err(error).at("delete", &journal_path(context))
        }
        _ => Ok(()),
    }
}

pub(crate) fn is_interrupted(context: &ScopeContext) -> bool {
    journal_path(context).exists()
}

/// Finishes or undoes an interrupted change. Returns whether there was one.
/// The caller must hold the scope lock.
pub(crate) fn recover(context: &ScopeContext) -> Result<bool, EngineError> {
    let path = journal_path(context);
    let text = match fs::read(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(error).at("read", &path),
    };
    let journal: Journal = serde_json::from_slice(&text)
        .map_err(std::io::Error::from)
        .at("understand", &path)?;
    match journal.phase {
        Phase::Prepared => undo(context, &journal)?,
        Phase::Committed => finish(context, &journal)?,
    }
    Ok(true)
}

/// Newest first.
pub(crate) fn history(context: &ScopeContext) -> Result<Vec<HistoryRecord>, EngineError> {
    let mut records = Vec::new();
    for id in history_ids(context)? {
        let path = history_dir(context)
            .join(id.to_string())
            .join("record.json");
        // Without a record the entry was never completed.
        if let Ok(text) = fs::read(&path) {
            let record = serde_json::from_slice(&text)
                .map_err(std::io::Error::from)
                .at("understand", &path)?;
            records.push(record);
        }
    }
    Ok(records)
}

fn history_ids(context: &ScopeContext) -> Result<Vec<u64>, EngineError> {
    let dir = history_dir(context);
    let entries = match fs::read_dir(&dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error).at("read", &dir),
    };
    let mut ids: Vec<u64> = entries
        .flatten()
        .filter_map(|entry| entry.file_name().to_str()?.parse().ok())
        .collect();
    ids.sort_unstable_by(|a, b| b.cmp(a));
    Ok(ids)
}

fn next_id(context: &ScopeContext) -> Result<u64, EngineError> {
    Ok(history_ids(context)?.first().map_or(1, |last| last + 1))
}

pub(crate) fn backup_path(context: &ScopeContext, id: u64, backup: &str) -> PathBuf {
    history_dir(context).join(id.to_string()).join(backup)
}

/// Deletes all but the newest `keep` entries and returns how many went.
/// The newest always stays, because it also carries the last used number.
pub(crate) fn prune(context: &ScopeContext, keep: usize) -> Result<usize, EngineError> {
    let old: Vec<u64> = history_ids(context)?
        .into_iter()
        .skip(keep.max(1))
        .collect();
    for id in &old {
        remove_tree(&history_dir(context).join(id.to_string()))?;
    }
    Ok(old.len())
}

impl ScopeContext {
    fn state_name(&self) -> String {
        self.state
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned()
    }

    /// True if an earlier change stopped half way and is not repaired yet.
    pub fn is_interrupted(&self) -> bool {
        is_interrupted(self)
    }

    pub fn history(&self) -> Result<Vec<HistoryRecord>, EngineError> {
        history(self)
    }
}
