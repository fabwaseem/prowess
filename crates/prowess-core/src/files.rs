// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! The complete, validated contents of one skill, held in memory.

use crate::path::{PathError, check_relative_path};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use thiserror::Error;

/// Upper bounds that keep a hostile source from exhausting memory or disk.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub max_files: usize,
    pub max_file_bytes: u64,
    pub max_total_bytes: u64,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_files: 10_000,
            max_file_bytes: 20 * 1024 * 1024,
            max_total_bytes: 250 * 1024 * 1024,
        }
    }
}

const WRITERS: usize = 8;

#[derive(Debug, Error)]
pub enum FileSetError {
    #[error(transparent)]
    Path(#[from] PathError),
    #[error("`{0}` and `{1}` are the same path on Windows and macOS")]
    CaseCollision(String, String),
    #[error(
        "`{path}` is a link to `{target}`; only links to files inside the same skill are allowed"
    )]
    UnsafeLink { path: String, target: String },
    #[error("`{0}` is not a regular file")]
    SpecialFile(String),
    #[error("the skill has more than {0} files")]
    TooManyFiles(usize),
    #[error("`{0}` is larger than {1} bytes")]
    FileTooLarge(String, u64),
    #[error("the skill is larger than {0} bytes in total")]
    TooLarge(u64),
    #[error("could not access {}: {source}", path.display())]
    Io { path: PathBuf, source: io::Error },
}

fn write(path: &Path, entry: &FileEntry) -> Result<(), FileSetError> {
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(io_err(path))?;
    file.write_all(&entry.bytes).map_err(io_err(path))?;
    set_executable(&file, entry.executable).map_err(io_err(path))?;
    file.sync_all().map_err(io_err(path))
}

fn io_err(path: &Path) -> impl FnOnce(io::Error) -> FileSetError + '_ {
    move |source| FileSetError::Io {
        path: path.to_path_buf(),
        source,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileEntry {
    pub bytes: Vec<u8>,
    pub executable: bool,
}

/// Files keyed by `/`-separated relative path. Every key has passed
/// [`check_relative_path`], so joining one to a directory stays inside it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FileSet {
    files: BTreeMap<String, FileEntry>,
    /// Lowercased path of every file and directory, for collision checks.
    folded: HashMap<String, String>,
    total: u64,
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    bytes.iter().fold(String::new(), |mut out, byte| {
        // Writing to a string cannot fail.
        let _ = write!(out, "{byte:02x}");
        out
    })
}

/// SHA-256 of `bytes` in lowercase hexadecimal.
pub fn sha256_hex(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}

/// Version-control data and interpreter caches are never part of a skill.
pub fn is_ignored_component(name: &str) -> bool {
    name.eq_ignore_ascii_case(".git") || name == "__pycache__"
}

impl FileSet {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(
        &mut self,
        path: &str,
        bytes: Vec<u8>,
        executable: bool,
        limits: &Limits,
    ) -> Result<(), FileSetError> {
        check_relative_path(path)?;
        if self.files.len() >= limits.max_files {
            return Err(FileSetError::TooManyFiles(limits.max_files));
        }
        let size = bytes.len() as u64;
        if size > limits.max_file_bytes {
            return Err(FileSetError::FileTooLarge(
                path.into(),
                limits.max_file_bytes,
            ));
        }
        if self.total + size > limits.max_total_bytes {
            return Err(FileSetError::TooLarge(limits.max_total_bytes));
        }
        self.check_collisions(path)?;
        self.total += size;
        self.files
            .insert(path.into(), FileEntry { bytes, executable });
        Ok(())
    }

    fn check_collisions(&mut self, path: &str) -> Result<(), FileSetError> {
        if let Some(seen) = self.folded.get(&path.to_lowercase()) {
            return Err(FileSetError::CaseCollision(seen.clone(), path.into()));
        }
        let ends = path
            .match_indices('/')
            .map(|(i, _)| i)
            .chain(std::iter::once(path.len()));
        for end in ends {
            let prefix = &path[..end];
            let seen = self
                .folded
                .entry(prefix.to_lowercase())
                .or_insert_with(|| prefix.to_string());
            let is_whole_path = end == path.len();
            if seen != prefix || (!is_whole_path && self.files.contains_key(prefix)) {
                return Err(FileSetError::CaseCollision(seen.clone(), path.into()));
            }
        }
        Ok(())
    }

    pub fn from_dir(root: &Path, limits: &Limits) -> Result<Self, FileSetError> {
        let mut set = Self::new();
        let real_root = fs::canonicalize(root).map_err(io_err(root))?;
        let mut pending = vec![(root.to_path_buf(), String::new())];
        while let Some((dir, prefix)) = pending.pop() {
            for entry in fs::read_dir(&dir).map_err(io_err(&dir))? {
                let entry = entry.map_err(io_err(&dir))?;
                let path = entry.path();
                let name = entry.file_name();
                let Some(name) = name.to_str() else {
                    return Err(PathError {
                        path: path.display().to_string(),
                        reason: "its name is not valid Unicode",
                    }
                    .into());
                };
                if is_ignored_component(name) {
                    continue;
                }
                let rel = if prefix.is_empty() {
                    name.to_string()
                } else {
                    format!("{prefix}/{name}")
                };
                let kind = entry.file_type().map_err(io_err(&path))?;
                if kind.is_dir() {
                    check_relative_path(&rel)?;
                    pending.push((path, rel));
                    continue;
                }
                if kind.is_symlink() {
                    let inside = fs::canonicalize(&path)
                        .is_ok_and(|real| real.starts_with(&real_root) && real.is_file());
                    if !inside {
                        return Err(FileSetError::UnsafeLink {
                            path: rel,
                            target: fs::read_link(&path)
                                .map(|t| t.display().to_string())
                                .unwrap_or_default(),
                        });
                    }
                } else if !kind.is_file() {
                    return Err(FileSetError::SpecialFile(rel));
                }
                let meta = fs::metadata(&path).map_err(io_err(&path))?;
                if meta.len() > limits.max_file_bytes {
                    return Err(FileSetError::FileTooLarge(rel, limits.max_file_bytes));
                }
                let bytes = fs::read(&path).map_err(io_err(&path))?;
                set.insert(&rel, bytes, is_executable(&meta), limits)?;
            }
        }
        Ok(set)
    }

    /// Writes every file into `root`, which must not exist yet, and flushes
    /// them to disk.
    pub fn write_to(&self, root: &Path) -> Result<(), FileSetError> {
        fs::create_dir(root).map_err(io_err(root))?;
        let mut files = Vec::with_capacity(self.files.len());
        for (rel, entry) in &self.files {
            let path = root.join(rel);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).map_err(io_err(parent))?;
            }
            files.push((path, entry));
        }
        // Flushing is mostly waiting, and some skills have thousands of files.
        let share = files.len().div_ceil(WRITERS).max(1);
        std::thread::scope(|scope| {
            let parts: Vec<_> = files
                .chunks(share)
                .map(|part| {
                    scope.spawn(|| part.iter().try_for_each(|(path, entry)| write(path, entry)))
                })
                .collect();
            // All are waited for, so nothing is written after an error.
            let done: Vec<_> = parts
                .into_iter()
                .map(|part| part.join().unwrap_or_else(|e| std::panic::resume_unwind(e)))
                .collect();
            done.into_iter().collect()
        })
    }

    /// `sha256:<hex>` over the sorted files. See ARCHITECTURE.md, "Checksum".
    pub fn checksum(&self) -> String {
        let mut hasher = Sha256::new();
        for (path, entry) in &self.files {
            let normalised;
            let content = if entry.bytes.contains(&0) || !entry.bytes.contains(&b'\r') {
                &entry.bytes
            } else {
                normalised = crlf_to_lf(&entry.bytes);
                &normalised
            };
            hasher.update(path.as_bytes());
            hasher.update([0]);
            hasher.update(content.len().to_string().as_bytes());
            hasher.update([0]);
            hasher.update(content);
        }
        format!("sha256:{}", hex(&hasher.finalize()))
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &FileEntry)> {
        self.files
            .iter()
            .map(|(path, entry)| (path.as_str(), entry))
    }

    pub fn get(&self, path: &str) -> Option<&FileEntry> {
        self.files.get(path)
    }

    /// True if `path` names a file or a directory in the set.
    pub fn contains(&self, path: &str) -> bool {
        self.files.contains_key(path) || {
            let prefix = format!("{path}/");
            self.files
                .range(prefix.clone()..)
                .next()
                .is_some_and(|(key, _)| key.starts_with(&prefix))
        }
    }

    pub fn len(&self) -> usize {
        self.files.len()
    }

    pub fn is_empty(&self) -> bool {
        self.files.is_empty()
    }

    pub fn total_bytes(&self) -> u64 {
        self.total
    }
}

fn crlf_to_lf(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len());
    for (i, &byte) in bytes.iter().enumerate() {
        if byte != b'\r' || bytes.get(i + 1) != Some(&b'\n') {
            out.push(byte);
        }
    }
    out
}

#[cfg(unix)]
fn is_executable(meta: &fs::Metadata) -> bool {
    use std::os::unix::fs::PermissionsExt;
    meta.permissions().mode() & 0o111 != 0
}

#[cfg(not(unix))]
fn is_executable(_: &fs::Metadata) -> bool {
    false
}

#[cfg(unix)]
fn set_executable(file: &fs::File, executable: bool) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let mode = if executable { 0o755 } else { 0o644 };
    file.set_permissions(fs::Permissions::from_mode(mode))
}

#[cfg(not(unix))]
fn set_executable(_: &fs::File, _: bool) -> io::Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn set(files: &[(&str, &str)]) -> FileSet {
        let mut out = FileSet::new();
        for (path, body) in files {
            out.insert(path, body.as_bytes().to_vec(), false, &Limits::default())
                .unwrap();
        }
        out
    }

    /// Vectors published in the README of vercel-labs/skills.
    #[test]
    fn matches_published_checksum_vectors() {
        for (files, hash) in [
            (
                vec![],
                "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
            ),
            (
                vec![("SKILL.md", "# hi\n")],
                "93c36952d8843b33e68ae970ebabcc03e1687c9bb0dd1ecaf357060318952f55",
            ),
            (
                vec![("SKILL.md", "a\n"), ("docs/b.md", "b\n")],
                "b22c4d22aa319d2924312fa18fcbfedc88fa89c74dbd8f298c683e1caf7b7f24",
            ),
        ] {
            assert_eq!(set(&files).checksum(), format!("sha256:{hash}"));
        }
    }

    #[test]
    fn checksum_ignores_line_endings_in_text_only() {
        assert_eq!(
            set(&[("a", "x\r\ny")]).checksum(),
            set(&[("a", "x\ny")]).checksum()
        );
        assert_ne!(
            set(&[("a", "x\ry")]).checksum(),
            set(&[("a", "xy")]).checksum()
        );
        assert_ne!(
            set(&[("a", "\0\r\n")]).checksum(),
            set(&[("a", "\0\n")]).checksum()
        );
    }

    #[test]
    fn rejects_collisions() {
        let limits = Limits::default();
        for (first, second) in [
            ("a.md", "A.md"),
            ("Docs/a", "docs/b"),
            ("a", "a/b"),
            ("a/b", "a"),
        ] {
            let mut files = set(&[(first, "")]);
            assert!(
                files.insert(second, vec![], false, &limits).is_err(),
                "{first} {second}"
            );
        }
    }

    #[test]
    fn enforces_limits() {
        let limits = Limits {
            max_files: 2,
            max_file_bytes: 4,
            max_total_bytes: 6,
        };
        let mut files = FileSet::new();
        assert!(files.insert("big", vec![0; 5], false, &limits).is_err());
        files.insert("a", vec![0; 4], false, &limits).unwrap();
        assert!(files.insert("b", vec![0; 3], false, &limits).is_err());
        files.insert("b", vec![0; 2], false, &limits).unwrap();
        assert!(files.insert("c", vec![], false, &limits).is_err());
    }

    #[test]
    fn round_trips_through_disk_and_skips_ignored() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("skill");
        let files = set(&[("SKILL.md", "x"), ("a/b/c.txt", "y")]);
        files.write_to(&root).unwrap();
        fs::create_dir(root.join("__pycache__")).unwrap();
        fs::write(root.join("__pycache__/m.pyc"), "z").unwrap();
        assert_eq!(FileSet::from_dir(&root, &Limits::default()).unwrap(), files);
        assert!(
            files.write_to(&root).is_err(),
            "must not write over a directory"
        );
    }

    #[cfg(unix)]
    #[test]
    fn links_may_not_leave_the_skill() {
        use std::os::unix::fs::symlink;
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("secret"), "s").unwrap();
        let root = dir.path().join("skill");
        fs::create_dir(&root).unwrap();
        fs::write(root.join("a"), "x").unwrap();
        symlink("a", root.join("ok")).unwrap();
        assert_eq!(
            FileSet::from_dir(&root, &Limits::default()).unwrap().len(),
            2
        );
        symlink("../secret", root.join("bad")).unwrap();
        assert!(matches!(
            FileSet::from_dir(&root, &Limits::default()),
            Err(FileSetError::UnsafeLink { .. })
        ));
    }

    proptest! {
        #[test]
        fn checksum_does_not_depend_on_insertion_order(
            // The `f` avoids names such as `nul`, which are refused on purpose.
            files in proptest::collection::btree_map("f[a-z]{0,5}", "[a-z\r\n]{0,12}", 0..8)
        ) {
            let forward: Vec<_> = files.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
            let backward: Vec<_> = forward.iter().rev().copied().collect();
            prop_assert_eq!(set(&forward).checksum(), set(&backward).checksum());
        }
    }
}
