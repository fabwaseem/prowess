// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! What agents keep by themselves, and what may be left of something after it
//! was removed: in memories, tasks, hooks, instructions, and in what starts
//! with the computer. Only looks.

use crate::context::{Engine, ScopeContext};
use crate::find::{Found, Heap, Place};
use crate::ops::parallel;
use prowess_agents::{KeptKind, Scope, kept_files};
use prowess_audit::{Finding, audit};
use prowess_core::{FileSet, Limits};
use prowess_servers::covered;
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

const LARGEST: u64 = 1024 * 1024;

/// A file that an agent has written for itself.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Kept {
    pub agent: &'static str,
    pub kind: KeptKind,
    pub scope: Scope,
    pub path: PathBuf,
    pub name: String,
    /// What the agent calls the project it is about.
    pub of: Option<String>,
    pub size: u64,
    /// In seconds since 1970.
    pub changed: Option<u64>,
    pub findings: Vec<Finding>,
}

/// Something that starts with the computer or with a terminal.
struct StartUp {
    path: PathBuf,
    /// If it is not a file.
    text: Option<String>,
}

impl Engine {
    /// The newest first.
    pub fn kept(&self, context: &ScopeContext) -> Vec<Kept> {
        let files = kept_files(&self.env, context.scope, &context.base);
        let looked = parallel(files, |file| {
            let about = fs::metadata(&file.path).ok();
            let changed = about.as_ref().and_then(|about| about.modified().ok());
            let changed = changed.and_then(|time| time.duration_since(UNIX_EPOCH).ok());
            Kept {
                agent: file.agent,
                kind: file.kind,
                scope: context.scope,
                path: file.path.clone(),
                name: file.name.clone(),
                of: file.of.clone(),
                size: about.map_or(0, |about| about.len()),
                changed: changed.map(|time| time.as_secs()),
                findings: look(&file.name, &file.path),
            }
        });
        let mut kept: Vec<Kept> = looked.into_iter().map(|(_, kept)| kept).collect();
        kept.sort_by_key(|one| std::cmp::Reverse(one.changed));
        kept
    }

    /// The text of one of them, without known shapes of keys. `None` for any
    /// other file.
    pub fn kept_text(&self, context: &ScopeContext, path: &Path) -> Option<String> {
        let files = kept_files(&self.env, context.scope, &context.base);
        files.iter().find(|file| file.path == path)?;
        Some(covered(&read(path)?))
    }

    /// Where any of these is still spoken of, outside of what is installed.
    pub fn traces(&self, contexts: &[ScopeContext], names: &[String]) -> Vec<Found> {
        let names: Vec<Vec<String>> = names
            .iter()
            .map(|name| name.split_whitespace().map(str::to_lowercase).collect())
            .filter(|words: &Vec<String>| !words.is_empty())
            .collect();
        let mut heaps = Vec::new();
        let mut add = |place, name: String, about: Vec<String>, path: Option<PathBuf>| {
            heaps.push(Heap {
                place,
                name,
                about,
                path,
            });
        };
        for context in contexts {
            for file in kept_files(&self.env, context.scope, &context.base) {
                let place = Place::Kept {
                    kept: file.kind,
                    agent: file.agent.into(),
                    path: file.path.clone(),
                };
                add(place, file.name, Vec::new(), Some(file.path));
            }
            for hook in self.hooks(context).hooks {
                let place = Place::Hook {
                    hook: hook.event,
                    agent: hook.agent.into(),
                    path: hook.path,
                };
                add(place, String::new(), vec![hook.what], None);
            }
            for file in self.instructions(context).files {
                let place = Place::Instructions {
                    instructions: file.name.clone(),
                };
                add(place, file.name, Vec::new(), Some(file.path));
            }
        }
        for one in start_ups(&self.env.home) {
            let name = one.path.file_name().unwrap_or_default().to_string_lossy();
            let name = name.into_owned();
            let place = Place::StartUp {
                start_up: one.path.clone(),
            };
            match one.text {
                Some(text) => add(place, name, vec![text], None),
                None => add(place, name, Vec::new(), Some(one.path)),
            }
        }
        let found = parallel(heaps, |heap| {
            names.iter().find_map(|words| heap.look(words))
        });
        found.into_iter().filter_map(|(_, found)| found).collect()
    }

    /// What starts with the computer or a terminal and has danger signs. The
    /// rest of it is nobody's business.
    pub fn risky_start_ups(&self) -> Vec<(PathBuf, Vec<Finding>)> {
        let found = start_ups(&self.env.home).into_iter().map(|one| {
            let findings = match one.text {
                Some(text) => look_at("start.sh", text.into_bytes()),
                None => look("start.sh", &one.path),
            };
            (one.path, findings)
        });
        found.filter(|(_, findings)| !findings.is_empty()).collect()
    }
}

fn read(path: &Path) -> Option<String> {
    let small = fs::metadata(path).is_ok_and(|about| about.len() <= LARGEST);
    small.then(|| fs::read_to_string(path).ok()).flatten()
}

fn look(name: &str, path: &Path) -> Vec<Finding> {
    read(path).map_or_else(Vec::new, |text| look_at(name, text.into_bytes()))
}

fn look_at(name: &str, bytes: Vec<u8>) -> Vec<Finding> {
    let mut files = FileSet::new();
    match files.insert(name, bytes, false, &Limits::default()) {
        Ok(()) => audit(&files),
        Err(_) => Vec::new(),
    }
}

/// Only what a program can add without more rights than the user has.
/// Scheduled tasks of Windows and `crontab` are not among them: they can only
/// be read by starting another program.
fn start_ups(home: &Path) -> Vec<StartUp> {
    let files = [
        ".bashrc",
        ".bash_profile",
        ".bash_login",
        ".profile",
        ".zshrc",
        ".zshenv",
        ".zprofile",
        ".zlogin",
        ".config/fish/config.fish",
        ".config/powershell/profile.ps1",
        ".config/powershell/Microsoft.PowerShell_profile.ps1",
        "Documents/PowerShell/profile.ps1",
        "Documents/PowerShell/Microsoft.PowerShell_profile.ps1",
        "Documents/WindowsPowerShell/profile.ps1",
        "Documents/WindowsPowerShell/Microsoft.PowerShell_profile.ps1",
    ];
    let folders = [
        "Library/LaunchAgents",
        ".config/autostart",
        ".config/systemd/user",
        ".config/fish/conf.d",
        "AppData/Roaming/Microsoft/Windows/Start Menu/Programs/Startup",
    ];
    let files = files.iter().map(|name| home.join(name));
    let inside = folders.iter().flat_map(|name| {
        let entries = fs::read_dir(home.join(name))
            .into_iter()
            .flatten()
            .flatten();
        entries.map(|entry| entry.path())
    });
    let mut found: Vec<StartUp> = files
        .chain(inside)
        .filter(|path| path.is_file())
        .map(|path| StartUp { path, text: None })
        .collect();
    found.extend(registered(home));
    found
}

/// Programs that Windows starts when the user signs in.
#[cfg(windows)]
fn registered(home: &Path) -> Vec<StartUp> {
    // Someone else's folder, as in a test, has nothing to do with this account.
    if std::env::home_dir().as_deref() != Some(home) {
        return Vec::new();
    }
    let run = r"Software\Microsoft\Windows\CurrentVersion\Run";
    let user = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER);
    let mut found = Vec::new();
    for key in [run.to_string(), format!("{run}Once")] {
        let Ok(values) = user.open_subkey(&key) else {
            continue;
        };
        for (name, _) in values.enum_values().flatten() {
            if let Ok(text) = values.get_value::<String, _>(&name) {
                let path = PathBuf::from(format!(r"HKEY_CURRENT_USER\{key}\{name}"));
                let text = Some(covered(&text));
                found.push(StartUp { path, text });
            }
        }
    }
    found
}

#[cfg(not(windows))]
fn registered(_: &Path) -> Vec<StartUp> {
    Vec::new()
}
