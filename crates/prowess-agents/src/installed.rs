// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Where programs, desktop apps and extensions are on each system.

use crate::{Agent, Environment};
use std::path::{Path, PathBuf};

/// Programs that installers put here are not always on the search path. An
/// app that is started from the Dock on a Mac knows hardly any of it.
const PROGRAMS: &[&str] = &[
    ".local/bin",
    ".bun/bin",
    ".cargo/bin",
    ".npm-global/bin",
    ".volta/bin",
    ".asdf/shims",
    ".local/share/mise/shims",
    ".local/share/pnpm",
    "Library/pnpm",
    ".opencode/bin",
    ".amp/bin",
    ".grok/bin",
    "AppData/Roaming/npm",
    "AppData/Local/pnpm",
    "AppData/Local/agy/bin",
];

/// Editors that take the extensions of Visual Studio Code.
const EDITORS: &[&str] = &[
    ".vscode",
    ".vscode-insiders",
    ".vscode-oss",
    ".vscode-server",
    ".cursor",
    ".windsurf",
    ".antigravity",
    ".kiro",
    ".trae",
];

/// Folders to look for programs in, after those of the search path.
pub fn program_folders(home: &Path) -> Vec<PathBuf> {
    let mut all: Vec<PathBuf> = PROGRAMS.iter().map(|folder| home.join(folder)).collect();
    if cfg!(unix) {
        all.extend(["/opt/homebrew/bin", "/usr/local/bin"].map(PathBuf::from));
    }
    // One for each version of Node.js.
    let versions = std::fs::read_dir(home.join(".nvm/versions/node"));
    let versions = versions.into_iter().flatten().flatten();
    all.extend(versions.map(|version| version.path().join("bin")));
    all.retain(|folder| folder.is_dir());
    all
}

/// Folders that desktop apps are installed in.
pub fn app_folders(home: &Path) -> Vec<PathBuf> {
    if cfg!(windows) {
        let named = |name| std::env::var_os(name).map(PathBuf::from);
        let local = named("LOCALAPPDATA").unwrap_or_else(|| home.join("AppData/Local"));
        let mut all = vec![local.join("Programs"), local];
        all.extend(named("ProgramFiles"));
        all
    } else if cfg!(target_os = "macos") {
        vec!["/Applications".into(), home.join("Applications")]
    } else {
        ["/opt", "/usr/share", "/usr/lib"].map(PathBuf::from).into()
    }
}

/// The desktop app of an agent.
pub(crate) fn app(env: &Environment, agent: &Agent) -> Option<PathBuf> {
    let apps = agent
        .apps
        .iter()
        .flat_map(|name| env.apps.iter().map(move |folder| folder.join(name)));
    apps.into_iter().find(|app| is_app(app))
}

/// An uninstaller leaves folders behind, but no program.
fn is_app(path: &Path) -> bool {
    if path.extension().is_some_and(|end| end == "app") || !cfg!(windows) {
        return path.is_dir();
    }
    let has_program = |folder: &Path| {
        let files = std::fs::read_dir(folder).into_iter().flatten().flatten();
        let mut files = files.map(|file| file.path());
        files.any(|file| {
            let name = file.file_name().unwrap_or_default().to_string_lossy();
            let name = name.to_lowercase();
            name.ends_with(".exe") && !name.contains("uninst")
        })
    };
    let inside = || std::fs::read_dir(path).into_iter().flatten().flatten();
    // Codex has a folder for each build.
    has_program(path) || inside().any(|one| has_program(&one.path()))
}

/// The extension of an agent in some editor.
pub(crate) fn extension(env: &Environment, agent: &Agent) -> Option<PathBuf> {
    if agent.extensions.is_empty() {
        return None;
    }
    let folders = EDITORS
        .iter()
        .map(|editor| env.home.join(editor).join("extensions"));
    let all = folders
        .filter_map(|folder| std::fs::read_dir(folder).ok())
        .flatten()
        .flatten();
    let mut all = all.map(|entry| entry.path());
    all.find(|path| {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        // Such as `publisher.name-1.2.3`.
        let name = name.to_lowercase();
        agent.extensions.iter().any(|id| {
            let version = name
                .strip_prefix(id)
                .and_then(|rest| rest.strip_prefix('-'));
            version.is_some_and(|version| version.starts_with(|c: char| c.is_ascii_digit()))
        })
    })
}
