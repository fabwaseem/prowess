// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! What was found out about a folder, kept until something in it changes.
//!
//! Reading every file of every skill takes long after a start of the computer,
//! while names, sizes and times come with the list of a folder. Whoever sets
//! those back on purpose is not noticed, so only the app uses this, to show
//! things. The command line, and every change, read the files themselves.

use crate::context::Engine;
use crate::error::EngineError;
use crate::fsx::write_atomic;
use prowess_core::{is_ignored_component, sha256_hex};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs::{self, Metadata};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// A file could change again within the same tick of its clock.
const SETTLED: Duration = Duration::from_secs(2);
/// More than any skill or plugin that can be read at all.
const MOST: usize = 20_000;

#[derive(Debug, Default, Serialize, Deserialize)]
struct Kept {
    /// Rules and formats change with it.
    version: String,
    folders: BTreeMap<String, Facts>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Facts {
    stamp: String,
    facts: BTreeMap<String, Value>,
}

#[derive(Debug)]
pub(crate) struct Known {
    file: PathBuf,
    kept: Mutex<Kept>,
    changed: Mutex<bool>,
}

struct Stamp {
    text: String,
    settled: bool,
}

#[cfg(unix)]
fn times(meta: &Metadata) -> String {
    use std::os::unix::fs::MetadataExt;
    // The second one cannot be set by a program. The mode says what can run.
    let (at, part) = (meta.ctime(), meta.ctime_nsec());
    format!("{at}.{part} {} {}", meta.ino(), meta.mode())
}

#[cfg(windows)]
fn times(meta: &Metadata) -> String {
    use std::os::windows::fs::MetadataExt;
    format!("{} {}", meta.creation_time(), meta.file_attributes())
}

/// Stands for the state of every file below `root`. `None` if it cannot be
/// seen in full.
fn stamp(root: &Path) -> Option<Stamp> {
    let mut lines = Vec::new();
    let mut newest = UNIX_EPOCH;
    let mut open = vec![(root.to_path_buf(), String::new())];
    while let Some((dir, prefix)) = open.pop() {
        for entry in fs::read_dir(&dir).ok()? {
            let entry = entry.ok()?;
            let name = entry.file_name().into_string().ok()?;
            if is_ignored_component(&name) {
                continue;
            }
            let path = format!("{prefix}/{name}");
            let mut meta = entry.metadata().ok()?;
            if meta.is_dir() {
                open.push((entry.path(), path));
                continue;
            }
            let mut link = String::new();
            if meta.is_symlink() {
                link = fs::read_link(entry.path()).ok()?.to_str()?.into();
                meta = fs::metadata(entry.path()).ok()?;
            }
            let modified = meta.modified().ok()?;
            newest = newest.max(modified);
            let since = modified.duration_since(UNIX_EPOCH).ok()?.as_nanos();
            // No name can have the sign that separates them.
            let what = format!("{} {since} {}", meta.len(), times(&meta));
            lines.push(format!("{path}\0{link}\0{what}\0"));
            if lines.len() > MOST {
                return None;
            }
        }
    }
    lines.sort_unstable();
    let age = SystemTime::now().duration_since(newest);
    Some(Stamp {
        text: sha256_hex(lines.concat().as_bytes()),
        settled: age.is_ok_and(|age| age > SETTLED),
    })
}

fn open<T>(lock: &Mutex<T>) -> MutexGuard<'_, T> {
    // Nothing is half done in here after a panic elsewhere.
    lock.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Known {
    fn load(file: PathBuf) -> Self {
        let version = env!("CARGO_PKG_VERSION");
        // Whatever is wrong with it, it can be found out again.
        let kept = fs::read(&file)
            .ok()
            .and_then(|text| serde_json::from_slice::<Kept>(&text).ok())
            .filter(|kept| kept.version == version)
            .unwrap_or_else(|| Kept {
                version: version.into(),
                folders: BTreeMap::new(),
            });
        Self {
            file,
            kept: Mutex::new(kept),
            changed: Mutex::new(false),
        }
    }

    fn fact<T: Serialize + DeserializeOwned, E>(
        &self,
        folder: &Path,
        what: &str,
        find_out: impl FnOnce() -> Result<T, E>,
    ) -> Result<T, E> {
        let key = folder.to_string_lossy();
        let Some(before) = stamp(folder) else {
            return find_out();
        };
        let known = open(&self.kept)
            .folders
            .get(&*key)
            .filter(|known| known.stamp == before.text)
            .and_then(|known| known.facts.get(what).cloned())
            .and_then(|fact| serde_json::from_value(fact).ok());
        if let Some(known) = known {
            return Ok(known);
        }
        let found = find_out()?;
        // It may have been written to in the meantime.
        let same = before.settled && stamp(folder).is_some_and(|after| after.text == before.text);
        if let (true, Ok(fact)) = (same, serde_json::to_value(&found)) {
            let mut kept = open(&self.kept);
            let entry = kept.folders.entry(key.into_owned()).or_default();
            if entry.stamp != before.text {
                *entry = Facts {
                    stamp: before.text,
                    facts: BTreeMap::new(),
                };
            }
            entry.facts.insert(what.into(), fact);
            *open(&self.changed) = true;
        }
        Ok(found)
    }

    fn save(&self) -> Result<(), EngineError> {
        if !std::mem::take(&mut *open(&self.changed)) {
            return Ok(());
        }
        let mut kept = open(&self.kept);
        kept.folders.retain(|folder, _| Path::new(folder).is_dir());
        let text = serde_json::to_vec(&*kept).expect("text can always be written");
        if let Some(dir) = self.file.parent() {
            // Writing says it if this did not work.
            drop(fs::create_dir_all(dir));
        }
        write_atomic(&self.file, &text)
    }
}

impl Engine {
    /// From now on, folders in which nothing changed are not read again.
    pub fn remember_folders(&mut self) {
        let file = self.cache_path().join("folders.json");
        self.known = Some(Arc::new(Known::load(file)));
    }

    /// Something that follows from the files in `folder` alone, and from the
    /// version of Prowess. An error is not kept: it may be gone next time.
    pub fn fact<T: Serialize + DeserializeOwned, E>(
        &self,
        folder: &Path,
        what: &str,
        find_out: impl FnOnce() -> Result<T, E>,
    ) -> Result<T, E> {
        match &self.known {
            Some(known) => known.fact(folder, what, find_out),
            None => find_out(),
        }
    }

    /// Keeps what was found out for the next start.
    pub fn save_facts(&self) -> Result<(), EngineError> {
        self.known.as_ref().map_or(Ok(()), |known| known.save())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use prowess_agents::Environment;
    use std::cell::Cell;

    fn age(path: &Path) {
        let file = fs::File::options().write(true).open(path).unwrap();
        let before = SystemTime::now() - Duration::from_secs(60);
        file.set_modified(before).unwrap();
    }

    #[test]
    fn a_folder_is_read_again_only_after_a_change() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("skill");
        fs::create_dir_all(folder.join("deep")).unwrap();
        let (first, second) = (folder.join("SKILL.md"), folder.join("deep/b.txt"));
        fs::write(&first, "one").unwrap();
        fs::write(&second, "two").unwrap();
        let engine = || {
            let mut engine = Engine::new(dir.path().join("state"), Environment::default());
            engine.remember_folders();
            engine
        };
        let reads = Cell::new(0);
        let look = |engine: &Engine| {
            let read = || {
                reads.set(reads.get() + 1);
                fs::read_to_string(&second)
            };
            engine.fact(&folder, "text", read).unwrap()
        };
        let one = engine();
        // Too new to be sure that nothing more comes.
        look(&one);
        look(&one);
        assert_eq!(reads.take(), 2);
        age(&first);
        age(&second);
        look(&one);
        assert_eq!((look(&one), reads.take()), ("two".into(), 1));
        one.save_facts().unwrap();

        let next = engine();
        assert_eq!((look(&next), reads.take()), ("two".into(), 0));
        // The same length, and later put back to an old time.
        fs::write(&second, "six").unwrap();
        assert_eq!((look(&next), reads.take()), ("six".into(), 1));
        fs::write(folder.join("new"), "").unwrap();
        look(&next);
        assert_eq!(reads.take(), 1);

        fs::remove_dir_all(&folder).unwrap();
        *open(&next.known.as_ref().unwrap().changed) = true;
        next.save_facts().unwrap();
        let text = fs::read_to_string(next.cache_path().join("folders.json")).unwrap();
        assert!(
            !text.contains("skill"),
            "a folder that is gone is forgotten"
        );
    }

    #[test]
    fn a_damaged_file_is_no_problem() {
        let dir = tempfile::tempdir().unwrap();
        let mut engine = Engine::new(dir.path().into(), Environment::default());
        fs::create_dir_all(engine.cache_path()).unwrap();
        fs::write(engine.cache_path().join("folders.json"), "{\"version\":").unwrap();
        engine.remember_folders();
        let found = engine.fact(dir.path(), "x", || Ok::<_, ()>(7));
        assert_eq!(found, Ok(7));
    }
}
