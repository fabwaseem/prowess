use crate::{AGENTS, Agent, Environment, Scope};
use serde::Serialize;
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
    AGENTS
        .iter()
        .map(|agent| Detection {
            agent,
            executable: agent
                .executables
                .iter()
                .find_map(|name| find_program(env, name)),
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

/// Where a program is that is started by name alone.
pub fn find_program(env: &Environment, name: &str) -> Option<PathBuf> {
    let suffixes: &[&str] = if cfg!(windows) {
        &[".exe", ".cmd", ".bat", ".ps1"]
    } else {
        &[""]
    };
    env.path
        .iter()
        .flat_map(|dir| {
            suffixes
                .iter()
                .map(move |ext| dir.join(format!("{name}{ext}")))
        })
        .find(|candidate| candidate.is_file())
}
