use crate::{AGENTS, Agent, Environment, Scope};
use serde::Serialize;
use std::collections::HashSet;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// Evidence that an agent is present. Both parts are shown to the user, since
/// neither proves the agent is in use.
#[derive(Debug, Clone, Serialize)]
pub struct Detection {
    pub agent: &'static Agent,
    pub executable: Option<PathBuf>,
    pub config: Option<PathBuf>,
}

impl Detection {
    pub fn found(&self) -> bool {
        self.executable.is_some() || self.config.is_some()
    }
}

/// Looks at the search path and home directory. Never runs an agent.
pub fn detect(env: &Environment) -> Vec<Detection> {
    let programs = Programs::of(env);
    AGENTS
        .iter()
        .map(|agent| Detection {
            agent,
            executable: agent
                .executables
                .iter()
                .find_map(|name| programs.find(name)),
            config: agent
                .config_dirs
                .iter()
                .map(|dir| env.resolve(Scope::User, Path::new(""), dir))
                .find(|dir| has_real_config(dir)),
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
