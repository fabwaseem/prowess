// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Filesystem steps with the durability and retry behaviour transactions need.

use crate::error::{EngineError, IoContext};
use std::fs;
use std::io::{self, Write};
use std::path::Path;
use std::thread::sleep;
use std::time::Duration;

/// Replaces `path` in one step: readers see the old or the new content.
pub(crate) fn write_atomic(path: &Path, content: &[u8]) -> Result<(), EngineError> {
    write_as(path, content, None)
}

/// What a new file with passwords gets. On Windows it is as private as the
/// folder it is in.
pub(crate) fn private() -> Option<fs::Permissions> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        Some(fs::Permissions::from_mode(0o600))
    }
    #[cfg(not(unix))]
    None
}

/// Like [`write_atomic`]. The file gets `permissions` before its content.
pub(crate) fn write_as(
    path: &Path,
    content: &[u8],
    permissions: Option<fs::Permissions>,
) -> Result<(), EngineError> {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(format!(".{}.tmp", std::process::id()));
    let temp = path.with_file_name(name);
    let written = (|| {
        let mut file = fs::File::create(&temp)?;
        if let Some(permissions) = permissions {
            fs::set_permissions(&temp, permissions)?;
        }
        file.write_all(content)?;
        file.sync_all()
    })();
    let result = written
        .at("write", &temp)
        .and_then(|()| rename(&temp, path));
    if result.is_err() {
        // Best effort: the original error is the one worth reporting.
        drop(fs::remove_file(&temp));
    }
    result
}

/// Renames, retrying for about a second. On Windows, virus scanners and
/// editors hold files open for short moments.
pub(crate) fn rename(from: &Path, to: &Path) -> Result<(), EngineError> {
    let mut wait = Duration::from_millis(10);
    loop {
        match fs::rename(from, to) {
            Err(error) if cfg!(windows) && is_transient(&error) && wait.as_millis() < 700 => {
                sleep(wait);
                wait *= 2;
            }
            result => return result.at("replace", to),
        }
    }
}

fn is_transient(error: &io::Error) -> bool {
    // Access denied, sharing violation, lock violation.
    matches!(error.raw_os_error(), Some(5 | 32 | 33))
}

pub(crate) fn exists(path: &Path) -> bool {
    path.symlink_metadata().is_ok()
}

pub(crate) fn is_link(path: &Path) -> bool {
    path.symlink_metadata()
        .is_ok_and(|meta| meta.file_type().is_symlink())
}

/// Deletes a folder that may already be gone. Never follows links.
pub(crate) fn remove_tree(path: &Path) -> Result<(), EngineError> {
    match fs::remove_dir_all(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error).at("delete", path),
        _ => Ok(()),
    }
}

/// Moves a folder, copying when the destination is on another volume.
pub(crate) fn move_tree(from: &Path, to: &Path) -> Result<(), EngineError> {
    if fs::rename(from, to).is_ok() {
        return Ok(());
    }
    remove_tree(to)?;
    copy_tree(from, to)?;
    remove_tree(from)
}

fn copy_tree(from: &Path, to: &Path) -> Result<(), EngineError> {
    fs::create_dir(to).at("create", to)?;
    for entry in fs::read_dir(from).at("read", from)? {
        let entry = entry.at("read", from)?;
        let (source, target) = (entry.path(), to.join(entry.file_name()));
        if entry.file_type().at("read", &source)?.is_dir() {
            copy_tree(&source, &target)?;
        } else {
            fs::copy(&source, &target).at("copy", &source)?;
        }
    }
    Ok(())
}
