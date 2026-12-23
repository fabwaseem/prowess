// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

use crate::installed;
use crate::{Agent, Environment, Evidence, Scope, agents};
use serde::Serialize;
use std::collections::HashSet;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// Evidence that an agent is present.
#[derive(Debug, Clone, Serialize)]
pub struct Detection {
    pub agent: &'static Agent,
    /// Its program, desktop app or extension.
    pub executable: Option<PathBuf>,
    pub config: Option<PathBuf>,
}

impl Detection {
    /// Whether it is installed. Settings alone prove nothing: they stay when an
    /// agent is removed, and other tools write some for agents nobody has.
    /// One that the user has described is there because they say so.
    pub fn found(&self) -> bool {
        self.executable.is_some() || self.agent.evidence == Evidence::Own
    }
}

/// Looks at the search path and home directory. Never runs an agent.
pub fn detect(env: &Environment) -> Vec<Detection> {
    let programs = Programs::of(env);
    agents()
        .into_iter()
        .map(|agent| {
            let config = agent
                .config_dirs
                .iter()
                .map(|dir| env.resolve(Scope::User, Path::new(""), dir))
                .find(|dir| has_real_config(dir));
            let mut names = agent.executables.iter();
            let program = names.find_map(|name| programs.find(name));
            // `goose` is also a tool for databases.
            let program = program.filter(|_| agent.id != "goose" || config.is_some());
            // The Claude app is also for those who only chat.
            let app = || {
                let app = installed::app(env, agent);
                let app = app.filter(|_| agent.id != "claude-code" || config.is_some());
                app.or_else(|| installed::extension(env, agent))
            };
            Detection {
                agent,
                executable: program.or_else(app),
                config,
            }
        })
        .collect()
}

/// Skill installers create `~/.cursor/skills` and the like for agents nobody
/// uses, so a directory that holds only skills is not evidence.
fn has_real_config(dir: &Path) -> bool {
    std::fs::read_dir(dir).is_ok_and(|entries| {
        entries
            .flatten()
            .any(|entry| entry.file_name() != "skills" && entry.file_name() != ".prowess-tmp")
    })
}

const SUFFIXES: &[&str] = if cfg!(windows) {
    &[".exe", ".cmd", ".bat", ".ps1"]
} else {
    &[""]
};

/// The names in every folder of the search path. To list a folder once is much
/// faster than to ask for each name that could be in it.
struct Programs<'a>(Vec<(&'a Path, HashSet<OsString>)>);

/// Windows does not tell large letters from small ones.
fn folded(name: OsString) -> OsString {
    if cfg!(windows) {
        name.to_ascii_lowercase()
    } else {
        name
    }
}

impl<'a> Programs<'a> {
    fn of(env: &'a Environment) -> Self {
        let mut seen = HashSet::new();
        let dirs = env.path.iter().filter(|dir| seen.insert(dir.as_path()));
        let list = |dir: &'a PathBuf| {
            let entries = std::fs::read_dir(dir).ok()?.flatten();
            let names = entries.map(|entry| folded(entry.file_name())).collect();
            Some((dir.as_path(), names))
        };
        Self(dirs.filter_map(list).collect())
    }

    fn find(&self, name: &str) -> Option<PathBuf> {
        let names = SUFFIXES.iter().map(|ext| format!("{name}{ext}"));
        let names: Vec<_> = names.collect();
        self.0
            .iter()
            .flat_map(|(dir, known)| {
                let there = |name: &&String| known.contains(&folded(OsString::from(name)));
                names.iter().filter(there).map(|name| dir.join(name))
            })
            .find(|candidate| candidate.is_file())
    }
}

/// Where a program is that is started by name alone.
pub fn find_program(env: &Environment, name: &str) -> Option<PathBuf> {
    env.path
        .iter()
        .flat_map(|dir| {
            SUFFIXES
                .iter()
                .map(move |ext| dir.join(format!("{name}{ext}")))
        })
        .find(|candidate| candidate.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_is_installed_counts() {
        let dir = tempfile::tempdir().expect("a folder");
        let at = |path: &str| dir.path().join(path);
        let write = |path: &str| {
            std::fs::create_dir_all(at(path).parent().expect("a parent")).expect("a folder");
            std::fs::write(at(path), "x").expect("written");
        };
        let env = Environment {
            home: at("home"),
            path: vec![at("bin")],
            apps: vec![at("apps")],
            ..Environment::default()
        };
        let found = || {
            let all = detect(&env).into_iter().filter(Detection::found);
            all.map(|one| one.agent.id).collect::<Vec<_>>()
        };
        for left in [".factory", ".cursor", ".config/opencode", ".claude"] {
            write(&format!("home/{left}/settings.json"));
        }
        assert_eq!(found(), Vec::<&str>::new());

        let end = SUFFIXES[0];
        write(&format!("bin/droid{end}"));
        write(&format!("bin/goose{end}"));
        write("home/.vscode/extensions/saoudrizwan.claude-dev-3.4.0/package.json");
        write("home/.vscode/extensions/github.copilot-theme-1.0.0/package.json");
        if cfg!(windows) {
            write("apps/cursor/Cursor.exe");
            write("apps/Windsurf/Uninstall Windsurf.exe");
        } else {
            write("apps/Cursor.app/Contents/Info.plist");
        }
        assert_eq!(found(), ["cursor", "cline", "droid"]);
        write("home/.config/goose/config.yaml");
        assert_eq!(found(), ["cursor", "cline", "goose", "droid"]);
    }
}
