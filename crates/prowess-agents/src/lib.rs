// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! What each AI agent reads, how to tell whether it is present, and where to
//! put a skill so that every requested agent finds it.

mod detect;
mod guides;
mod habit;
mod installed;
mod kept;
mod own;
mod placement;
mod registry;

pub use detect::{Detection, detect, find_program};
pub use guides::{GUIDES, Guide, guide, guide_variables};
pub use habit::{Habit, SkillList, ToolList, habit};
pub use installed::{app_folders, program_folders};
pub use kept::{KeptFile, KeptKind, kept_files};
pub use own::{OwnAgent, agents, own_agent, set_own_agents};
pub use placement::place;
pub use registry::{AGENTS, find};

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Scope {
    Project,
    User,
}

/// How we know what an agent reads. See COMPATIBILITY.md.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Evidence {
    Tested,
    Documented,
    Reported,
    /// The user has described it.
    Own,
}

/// Which copy an agent uses when both scopes hold the same skill name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Precedence {
    ProjectWins,
    UserWins,
    ShowsBoth,
    Unknown,
}

#[derive(Debug, Serialize)]
pub struct Agent {
    pub id: &'static str,
    pub name: &'static str,
    #[serde(skip)]
    pub aliases: &'static [&'static str],
    pub evidence: Evidence,
    pub reference: &'static str,
    /// Every directory the agent reads, its native one first. Empty if it
    /// reads skills from no folder at all.
    pub project_dirs: &'static [&'static str],
    pub user_dirs: &'static [&'static str],
    pub precedence: Precedence,
    #[serde(skip)]
    pub executables: &'static [&'static str],
    /// Relative to the home directory.
    #[serde(skip)]
    pub config_dirs: &'static [&'static str],
    /// Its desktop app, inside a folder of [`Environment::apps`].
    #[serde(skip)]
    pub apps: &'static [&'static str],
    /// Its extensions for editors, in small letters.
    #[serde(skip)]
    pub extensions: &'static [&'static str],
}

impl Agent {
    pub fn dirs(&self, scope: Scope) -> &'static [&'static str] {
        match scope {
            Scope::Project => self.project_dirs,
            Scope::User => self.user_dirs,
        }
    }

    /// Whether a skill on this computer can reach it.
    pub fn takes_skills(&self) -> bool {
        !self.user_dirs.is_empty()
    }
}

/// The parts of the user's environment that affect agent directories.
/// Passed in explicitly so tests never depend on the real machine.
#[derive(Debug, Clone, Default)]
pub struct Environment {
    pub home: PathBuf,
    pub claude_config_dir: Option<PathBuf>,
    /// Other variables that move an agent's files, if set.
    pub moved: BTreeMap<&'static str, PathBuf>,
    pub path: Vec<PathBuf>,
    /// Folders that desktop apps are installed in.
    pub apps: Vec<PathBuf>,
}

impl Environment {
    /// Turns a directory from the agent table into a real path.
    pub fn resolve(&self, scope: Scope, project: &Path, dir: &str) -> PathBuf {
        if scope == Scope::Project {
            return project.join(dir);
        }
        if let Some(config) = &self.claude_config_dir {
            if dir == ".claude" {
                return config.clone();
            }
            if let Some(rest) = dir.strip_prefix(".claude/") {
                return config.join(rest);
            }
        }
        self.home.join(dir)
    }
}
