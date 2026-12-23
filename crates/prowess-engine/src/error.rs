// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

use crate::plan::Problem;
use crate::policy::Violation;
use prowess_core::FileSetError;
use prowess_plugins::PluginError;
use prowess_servers::ServerError;
use prowess_source::{SourceError, SpecError};
use std::io;
use std::path::{Path, PathBuf};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum EngineError {
    #[error(transparent)]
    Source(#[from] SourceError),
    #[error(transparent)]
    Spec(#[from] SpecError),
    #[error("cannot use the skill `{name}`: {source}")]
    Files { name: String, source: FileSetError },
    #[error("could not {action} {}: {source}", path.display())]
    Io {
        action: &'static str,
        path: PathBuf,
        source: io::Error,
    },
    #[error("{} is not a valid lockfile: {reason}", path.display())]
    Lockfile { path: PathBuf, reason: String },
    #[error("another Prowess process is changing this {0}")]
    Busy(&'static str),
    #[error("the home folder is not a project")]
    ProjectIsHome,
    #[error("{} leads outside the project", .0.display())]
    EscapesProject(PathBuf),
    #[error("no skills found in {0}")]
    NoSkills(String),
    #[error("{source_id} has no skill called `{wanted}`")]
    NoSuchSkill {
        source_id: String,
        wanted: String,
        available: Vec<String>,
    },
    #[error("{source_id} has more than one `{name}`")]
    Ambiguous {
        source_id: String,
        name: String,
        paths: Vec<String>,
    },
    #[error("{source_id} contains {} skills; choose which to install", available.len())]
    ChoiceNeeded {
        source_id: String,
        available: Vec<String>,
    },
    #[error("the skill at `{path}` cannot be used: {reason}")]
    InvalidSkill { path: String, reason: String },
    #[error("no supported agent was found on this computer")]
    NoAgents,
    #[error("{0} keeps its skills in your account, so none can be installed for it from here")]
    NoSkillFolder(&'static str),
    #[error("`{0}` is not installed here")]
    NotInstalled(String),
    #[error("`{name}` is needed by {}", by.join(", "))]
    Needed { name: String, by: Vec<String> },
    #[error("no version of `{name}` suits everyone:\n  {}", reasons.join("\n  "))]
    NoCommonVersion { name: String, reasons: Vec<String> },
    #[error("`{name}` asks for a skill that cannot be used, `{item}`: {reason}")]
    BadRequirement {
        name: String,
        item: String,
        reason: String,
    },
    #[error("the versions that these skills ask for keep changing each other")]
    TooManyRounds,
    #[error("{}: {reason}", path.display())]
    Manifest { path: PathBuf, reason: String },
    #[error("{} is not a valid policy: {reason}", path.display())]
    Policy { path: PathBuf, reason: String },
    #[error("not allowed:\n  {}", lines(.0).join("\n  "))]
    NotAllowed(Vec<Violation>),
    #[error("prowess.lock does not match prowess.toml: {}", .0.join(", "))]
    OutOfDate(Vec<String>),
    #[error("`{0}` is disabled")]
    Disabled(String),
    #[error("{} is not valid: {reason}", path.display())]
    Settings { path: PathBuf, reason: String },
    #[error("{}", describe(.0))]
    Problems(Vec<Problem>),
    #[error("blocked: critical security findings in {}", .0.join(", "))]
    Blocked(Vec<String>),
    #[error(
        "the content of `{name}` does not match the lockfile (expected {expected}, got {actual})"
    )]
    ChecksumMismatch {
        name: String,
        expected: String,
        actual: String,
    },
    #[error("something changed while you were deciding: {0}")]
    Stale(String),
    #[error("there is nothing to roll back")]
    NoHistory,
    #[error("change {0} is not in the history")]
    NoSuchChange(u64),
    #[error("cannot undo change {id}: `{name}` was changed again later")]
    ChangedSince { id: u64, name: String },
    #[error("the search catalogue {} failed: {source}", path.display())]
    Catalog {
        path: PathBuf,
        source: rusqlite::Error,
    },
    #[error("the search catalogue {} was made by a newer Prowess", .0.display())]
    CatalogTooNew(PathBuf),
    #[error("{0} is not in your source list")]
    NoSuchSource(String),
    #[error("{} already exists", .0.display())]
    Exists(PathBuf),
    #[error("`{0}` is not a valid name; use 1 to 64 lowercase letters, digits and single hyphens")]
    BadName(String),
    #[error("cannot read {}: {reason}", .path.display())]
    Foreign { path: PathBuf, reason: String },
    #[error("there is no {0} in this folder")]
    NothingForeign(String),
    #[error("not ready to be published:\n  {}", .0.join("\n  "))]
    NotReady(Vec<String>),
    #[error("{} holds files that Prowess did not make", .0.display())]
    NotOurs(PathBuf),
    #[error("{0} suggestions are already waiting for an answer")]
    TooManySuggestions(usize),
    #[error("there is no suggestion `{0}`")]
    NoSuchSuggestion(String),
    #[error("`{0}` is already installed from there")]
    AlreadyInstalled(String),
    #[error("there is no set called `{0}` here")]
    NoSuchSet(String),
    #[error("no agent reads a file called `{0}` here")]
    NoInstructions(String),
    #[error("{0} was changed by someone else meanwhile; look at it again")]
    InstructionsChanged(String),
    #[error("{0} is a link that leads out of the project, so Prowess leaves it alone")]
    OutsideProject(String),
    #[error("this is not a setup that Prowess can read: {0}")]
    BadSetup(String),
    #[error("{0}")]
    BadAgent(String),
    #[error("{0}")]
    BadLabel(String),
    #[error("there is already a set called `{0}` here")]
    SetExists(String),
    #[error("`{0}` is not a name for a set; use 1 to 40 characters")]
    BadSetName(String),
    #[error(transparent)]
    Plugin(#[from] PluginError),
    #[error(transparent)]
    Server(#[from] ServerError),
    #[error("{}: {source}", path.display())]
    ServerFile { path: PathBuf, source: ServerError },
    #[error("no agent has an MCP server called `{0}` here")]
    NoSuchServer(String),
    #[error("{} have different servers called `{name}`", agents.join(" and "))]
    ServersDiffer { name: String, agents: Vec<String> },
    #[error("`{name}` cannot be tried: {reason}")]
    ServerUnclear { name: String, reason: String },
    #[error("`{0}` is not a name for a server; use up to 64 letters, digits, `-`, `_` and `.`")]
    BadServerName(String),
    #[error("the skills were removed, but the server {0} was not: {1}")]
    ServerLeft(String, Box<EngineError>),
    #[error("the skills are installed, but the server {0} is not: {1}")]
    ServerFailed(String, Box<EngineError>),
    #[error("could not get the list of popular skills: {0}")]
    Popular(String),
    #[error("could not get the list of MCP servers: {0}")]
    ServerList(String),
    #[error("none of these agents can take it:\n  {}", .0.join("\n  "))]
    NoTakers(Vec<String>),
    #[error("{} is being changed by another program", .0.display())]
    FileBusy(PathBuf),
    #[error("the system's safe for passwords cannot be used: {0}")]
    Safe(String),
    #[error("the system's safe has no `{0}` from Prowess")]
    KeyGone(String),
    #[error("no opinion: {0}")]
    Opinion(String),
    #[error("cannot be published: {0}")]
    Publish(String),
    #[error("the skill cannot be tested: {0}")]
    SkillTest(String),
    #[error("{0} comes from {1}; the next update would undo what you write")]
    NotYours(String, String),
    #[error("there is no `prowess` command that an agent could start")]
    NoStarter,
    #[error("`{0}` is not installed")]
    NoProgram(String),
    #[error("{0}, and undoing it also failed: {1}")]
    RollbackFailed(Box<EngineError>, Box<EngineError>),
    #[cfg(test)]
    #[error("injected failure")]
    Injected { crash: bool },
}

fn describe(problems: &[Problem]) -> String {
    lines(problems).join("\n")
}

fn lines(items: &[impl ToString]) -> Vec<String> {
    items.iter().map(ToString::to_string).collect()
}

pub(crate) trait IoContext<T> {
    fn at(self, action: &'static str, path: &Path) -> Result<T, EngineError>;
}

impl<T> IoContext<T> for io::Result<T> {
    fn at(self, action: &'static str, path: &Path) -> Result<T, EngineError> {
        self.map_err(|source| EngineError::Io {
            action,
            path: path.to_path_buf(),
            source,
        })
    }
}

impl EngineError {
    /// Stable identifier for `--json`.
    pub fn code(&self) -> &'static str {
        match self {
            Self::Source(_) => "source",
            Self::Spec(_) => "invalid-source",
            Self::Files { .. } | Self::InvalidSkill { .. } => "invalid-skill",
            Self::Io { .. } => "io",
            Self::Lockfile { .. } => "lockfile",
            Self::Busy(_) => "busy",
            Self::ProjectIsHome | Self::EscapesProject(_) => "project",
            Self::NoSkills(_) | Self::NoSuchSkill { .. } | Self::NoSuchSource(_) => "not-found",
            Self::Ambiguous { .. } | Self::ChoiceNeeded { .. } => "choice-needed",
            Self::NoAgents | Self::NoSkillFolder(_) => "no-agents",
            Self::NotInstalled(_) => "not-installed",
            Self::Disabled(_) => "disabled",
            Self::Needed { .. } => "needed",
            Self::NoCommonVersion { .. } | Self::TooManyRounds => "no-common-version",
            Self::BadRequirement { .. } => "invalid-skill",
            Self::Manifest { .. } => "manifest",
            Self::Policy { .. } | Self::NotAllowed(_) => "policy",
            Self::OutOfDate(_) => "out-of-date",
            Self::Settings { .. } => "settings",
            Self::Problems(_) => "conflict",
            Self::Blocked(_) => "blocked",
            Self::ChecksumMismatch { .. } => "checksum",
            Self::Stale(_) => "stale",
            Self::NoHistory | Self::NoSuchChange(_) | Self::ChangedSince { .. } => "history",
            Self::Catalog { .. } | Self::CatalogTooNew(_) => "catalog",
            Self::Exists(_) | Self::NotOurs(_) | Self::SetExists(_) => "exists",
            Self::BadName(_) | Self::BadSetName(_) | Self::BadLabel(_) => "usage",
            Self::Foreign { .. } => "manifest",
            Self::NothingForeign(_) => "not-found",
            Self::NotReady(_) => "invalid-skill",
            Self::TooManySuggestions(_) => "too-many",
            Self::NoSuchSuggestion(_) | Self::NoSuchSet(_) | Self::NoInstructions(_) => "not-found",
            Self::BadSetup(_) => "setup",
            Self::BadAgent(_) => "agent",
            Self::InstructionsChanged(_) => "changed",
            Self::OutsideProject(_) => "refused",
            Self::AlreadyInstalled(_) => "installed",
            Self::Server(ServerError::NotFound(_)) | Self::NoSuchServer(_) => "not-found",
            Self::Server(ServerError::Missing(_) | ServerError::NotAChoice { .. })
            | Self::BadServerName(_) => "usage",
            Self::ServersDiffer { .. } => "choice-needed",
            Self::ServerUnclear { .. } => "server-file",
            Self::Server(ServerError::Registry(_)) => "registry",
            Self::Server(_) | Self::ServerFile { .. } => "server-file",
            Self::Popular(_) => "popular",
            Self::ServerList(_) => "registry",
            Self::Plugin(_) => "plugin",
            Self::ServerLeft(..) | Self::ServerFailed(..) => "server-left",
            Self::NoTakers(_) => "conflict",
            Self::FileBusy(_) => "busy",
            Self::Safe(_) | Self::KeyGone(_) => "safe",
            Self::Opinion(_) => "opinion",
            Self::Publish(_) => "publish",
            Self::SkillTest(_) => "skill-test",
            Self::NotYours(..) => "not-yours",
            Self::NoStarter | Self::NoProgram(_) => "no-program",
            Self::RollbackFailed(..) => "rollback-failed",
            #[cfg(test)]
            Self::Injected { .. } => "injected",
        }
    }

    /// The next step, when there is a useful one.
    pub fn hint(&self) -> Option<String> {
        let list = |items: &[String]| {
            let shown: Vec<_> = items.iter().take(20).map(String::as_str).collect();
            let more = items.len().saturating_sub(shown.len());
            let tail = if more > 0 {
                format!(", and {more} more")
            } else {
                String::new()
            };
            format!("{}{tail}", shown.join(", "))
        };
        Some(match self {
            Self::ProjectIsHome => "use --global, or run this inside a project".into(),
            Self::NoSuchSkill { available, .. } => format!("available: {}", list(available)),
            Self::Ambiguous { paths, .. } => format!("use one of these paths: {}", list(paths)),
            Self::ChoiceNeeded {
                source_id,
                available,
            } => format!(
                "add a name, as in {}/{}, or use --all. Available: {}",
                source_id.strip_prefix("github:").unwrap_or(source_id),
                available.first().map_or("name", String::as_str),
                list(available)
            ),
            Self::Needed { .. } => "remove those first, or together with it".into(),
            Self::NoCommonVersion { .. } => "ask for other versions of the skills listed".into(),
            Self::OutOfDate(_) => "run `prowess install` and commit prowess.lock".into(),
            Self::Disabled(name) => format!("`prowess enable {name}` puts it back"),
            Self::Settings { .. } => "correct the file or delete it".into(),
            Self::NoSkillFolder(_) => {
                "add it in the settings of that app, or name another agent".into()
            }
            Self::NoAgents => "name one with --agent; `prowess agents` lists them".into(),
            Self::Problems(problems) if problems.iter().all(|p| p.kind.can_force()) => {
                "use --force to replace; a backup is kept for `prowess rollback`".into()
            }
            Self::Blocked(_) => "read the findings; --allow-critical installs anyway".into(),
            Self::ChecksumMismatch { .. } => {
                "the source changed or was tampered with; compare it before trusting it".into()
            }
            Self::Stale(_) | Self::Busy(_) | Self::FileBusy(_) => "run the command again".into(),
            Self::NoStarter => "install the command line of Prowess first".into(),
            Self::NoTakers(_) => "name other agents, or use --force to replace".into(),
            Self::ChangedSince { .. } => "undo the later change first".into(),
            Self::Catalog { path, .. } => {
                format!(
                    "{} only holds search data and is safe to delete",
                    path.display()
                )
            }
            Self::CatalogTooNew(_) => "update Prowess".into(),
            Self::NotReady(_) => "`prowess validate` and `prowess audit` show more".into(),
            Self::ServersDiffer { .. } => "name one with --agent".into(),
            Self::NotOurs(_) => "choose an empty folder".into(),
            Self::RollbackFailed(..) => "run `prowess doctor`".into(),
            _ => return None,
        })
    }
}
