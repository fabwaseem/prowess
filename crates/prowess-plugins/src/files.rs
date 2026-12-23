// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! The files of a plugin, on disk or not yet installed.

use prowess_core::FileSet;
use std::fs;
use std::path::PathBuf;

/// Larger than any list of settings, and small enough to be read at once.
const LARGEST: u64 = 2 * 1024 * 1024;

/// Paths are relative, with `/`.
pub trait Files {
    fn read(&self, path: &str) -> Option<Vec<u8>>;
    /// The names in a folder, sorted. A folder's name ends with `/`.
    fn names(&self, folder: &str) -> Vec<String>;

    fn text(&self, path: &str) -> Option<String> {
        String::from_utf8(self.read(path)?).ok()
    }
}

/// A folder. What is not needed is not read, so large plugins cost nothing.
pub(crate) struct Folder(pub PathBuf);

impl Files for Folder {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        let path = self.0.join(path);
        let size = fs::metadata(&path).ok()?.len();
        (size <= LARGEST).then(|| fs::read(path).ok()).flatten()
    }

    fn names(&self, folder: &str) -> Vec<String> {
        let entries = fs::read_dir(self.0.join(folder)).into_iter().flatten();
        let name = |entry: fs::DirEntry| {
            let name = entry.file_name().into_string().ok()?;
            Some(if entry.path().is_dir() {
                name + "/"
            } else {
                name
            })
        };
        let mut names: Vec<String> = entries.flatten().filter_map(name).collect();
        names.sort();
        names
    }
}

impl Files for FileSet {
    fn read(&self, path: &str) -> Option<Vec<u8>> {
        self.get(path).map(|file| file.bytes.clone())
    }

    fn names(&self, folder: &str) -> Vec<String> {
        let prefix = match folder {
            "" => String::new(),
            folder => format!("{folder}/"),
        };
        let inside = self
            .iter()
            .filter_map(|(path, _)| path.strip_prefix(&prefix));
        let mut names: Vec<String> = inside
            .map(|rest| match rest.split_once('/') {
                Some((name, _)) => format!("{name}/"),
                None => rest.to_string(),
            })
            .collect();
        names.sort();
        names.dedup();
        names
    }
}
