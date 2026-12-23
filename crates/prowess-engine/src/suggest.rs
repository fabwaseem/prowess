// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Skills, servers and plugins that an agent would like to have. A suggestion is a note and nothing
//! more: it is only ever installed through the usual plan, by a person.

use crate::catalog::Hit;
use crate::context::{Engine, ScopeContext};
use crate::error::{EngineError, IoContext};
use crate::fsx::write_atomic;
use prowess_agents::Scope;
use prowess_core::sha256_hex;
use prowess_servers::short_name;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

/// Enough for a person to read, and too few to bury them.
const MOST: usize = 20;
const LONGEST_REASON: usize = 300;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WishKind {
    #[default]
    Skill,
    Server,
    Plugin,
}

/// What an agent may ask for. It comes from a list, never from the agent.
#[derive(Debug, Clone, Default)]
pub struct Wanted {
    pub kind: WishKind,
    pub name: String,
    pub description: String,
    pub source: String,
    pub path: String,
    /// Whose plugin it is.
    pub agent: Option<String>,
}

impl From<Hit> for Wanted {
    fn from(skill: Hit) -> Self {
        Self {
            kind: WishKind::Skill,
            name: skill.name,
            description: skill.description,
            source: skill.source,
            path: skill.path,
            agent: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Suggestion {
    pub id: String,
    #[serde(default)]
    pub kind: WishKind,
    /// For a plugin, the agent it is for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent: Option<String>,
    pub name: String,
    pub description: String,
    pub source: String,
    /// Where in the source it is.
    pub path: String,
    /// In the agent's own words.
    pub reason: String,
    /// `None` for the whole user account.
    pub project: Option<PathBuf>,
    pub made_at: u64,
}

impl Suggestion {
    /// What to pick within the source.
    pub fn place(&self) -> &str {
        if self.path.is_empty() {
            &self.name
        } else {
            &self.path
        }
    }
}

impl Engine {
    fn suggestions_dir(&self) -> PathBuf {
        self.home.join("suggestions")
    }

    /// Notes that an agent asks for something from a list. Asking twice
    /// changes the reason.
    pub fn suggest(
        &self,
        context: &ScopeContext,
        wanted: impl Into<Wanted>,
        reason: &str,
    ) -> Result<Suggestion, EngineError> {
        let wanted = wanted.into();
        let project = (context.scope == Scope::Project).then(|| context.base.clone());
        let place = project.as_deref().map(|path| path.to_string_lossy());
        let key = [
            &place.unwrap_or_default(),
            wanted.source.as_str(),
            &wanted.path,
            &wanted.name,
            wanted.agent.as_deref().unwrap_or_default(),
        ];
        let suggestion = Suggestion {
            id: sha256_hex(key.join("\n").as_bytes())[..12].into(),
            kind: wanted.kind,
            agent: wanted.agent,
            name: wanted.name,
            description: wanted.description,
            source: wanted.source,
            path: wanted.path,
            reason: reason.trim().chars().take(LONGEST_REASON).collect(),
            project,
            made_at: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |time| time.as_secs()),
        };
        if self.is_settled(&suggestion) {
            return Err(EngineError::AlreadyInstalled(suggestion.name));
        }
        let waiting = self.suggestions()?;
        if waiting.len() >= MOST && !waiting.iter().any(|other| other.id == suggestion.id) {
            return Err(EngineError::TooManySuggestions(waiting.len()));
        }
        let dir = self.suggestions_dir();
        fs::create_dir_all(&dir).at("create", &dir)?;
        let file = dir.join(format!("{}.json", suggestion.id));
        let text = serde_json::to_vec_pretty(&suggestion).map_err(std::io::Error::from);
        write_atomic(&file, &text.at("write", &file)?)?;
        Ok(suggestion)
    }

    /// Those that wait for an answer, the oldest first. What has been
    /// installed in the meantime is answered.
    pub fn suggestions(&self) -> Result<Vec<Suggestion>, EngineError> {
        let dir = self.suggestions_dir();
        let entries = match fs::read_dir(&dir) {
            Ok(entries) => entries,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(error).at("read", &dir),
        };
        let mut waiting = Vec::new();
        for entry in entries {
            let path = entry.at("read", &dir)?.path();
            if path.extension().is_none_or(|kind| kind != "json") {
                continue;
            }
            // Deleted by another process, or not one of ours: nothing to show.
            let Ok(bytes) = fs::read(&path) else { continue };
            let Ok(suggestion) = serde_json::from_slice::<Suggestion>(&bytes) else {
                continue;
            };
            if path.file_stem().is_none_or(|stem| *stem != *suggestion.id) {
                continue;
            }
            if self.is_settled(&suggestion) {
                self.dismiss(&suggestion.id)?;
            } else {
                waiting.push(suggestion);
            }
        }
        waiting.sort_by(|a, b| (a.made_at, &a.id).cmp(&(b.made_at, &b.id)));
        Ok(waiting)
    }

    pub fn suggestion(&self, id: &str) -> Result<Suggestion, EngineError> {
        let mut waiting = self.suggestions()?.into_iter();
        waiting
            .find(|suggestion| suggestion.id == id)
            .ok_or_else(|| EngineError::NoSuchSuggestion(id.into()))
    }

    pub fn dismiss(&self, id: &str) -> Result<(), EngineError> {
        // The ID becomes a file name.
        let known = id.len() == 12 && id.bytes().all(|b| b.is_ascii_hexdigit());
        let file = self.suggestions_dir().join(format!("{id}.json"));
        if !known || !file.is_file() {
            return Err(EngineError::NoSuchSuggestion(id.into()));
        }
        match fs::remove_file(&file) {
            Err(error) if error.kind() != ErrorKind::NotFound => Err(error).at("delete", &file),
            _ => Ok(()),
        }
    }

    /// The place a suggestion is for.
    pub fn place_of(&self, suggestion: &Suggestion) -> Result<ScopeContext, EngineError> {
        match &suggestion.project {
            Some(root) => self.project(root),
            None => Ok(self.user()),
        }
    }

    /// Installed by now, or for a project that is gone.
    fn is_settled(&self, suggestion: &Suggestion) -> bool {
        if suggestion
            .project
            .as_ref()
            .is_some_and(|root| !root.is_dir())
        {
            return true;
        }
        // One project that cannot be read should not hide the others.
        let place = self.place_of(suggestion);
        match (suggestion.kind, &place) {
            (WishKind::Skill, _) => {}
            (WishKind::Server, Ok(place)) => {
                let name = short_name(&suggestion.name);
                let list = self.servers(place).servers;
                return list.iter().any(|copy| copy.entry.name == name);
            }
            (WishKind::Plugin, Ok(place)) => {
                let list = self.plugins(place).plugins;
                return list.iter().any(|plugin| {
                    suggestion.agent.as_deref() == Some(plugin.agent)
                        && plugin.id == suggestion.name
                });
            }
            (_, Err(_)) => return false,
        }
        let lock = place.and_then(|context| context.lockfile());
        lock.is_ok_and(|lock| {
            let entry = lock.skills.get(&suggestion.name);
            entry.is_some_and(|entry| entry.source == suggestion.source)
        })
    }
}
