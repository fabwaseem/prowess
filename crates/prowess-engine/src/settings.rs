// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! The user's settings, in `config.toml` in Prowess's own folder.

use crate::context::Engine;
use crate::error::{EngineError, IoContext};
use crate::fsx::write_atomic;
use prowess_agents::{Agent, OwnAgent, Scope, agents, find, set_own_agents};
use serde::Deserialize;
use std::io::ErrorKind;
use std::path::PathBuf;

impl Engine {
    pub fn settings_path(&self) -> PathBuf {
        self.home.join("config.toml")
    }

    /// The agents to install for when none is named: those the user chose, or
    /// else those found on this computer.
    pub fn default_agents(&self) -> Result<Vec<&'static Agent>, EngineError> {
        Ok(self
            .chosen_agents()?
            .unwrap_or_else(|| self.detected_agents()))
    }

    /// `None` if the user has not chosen any.
    pub fn chosen_agents(&self) -> Result<Option<Vec<&'static Agent>>, EngineError> {
        let settings = self.settings()?;
        let Some(value) = settings.get("agents") else {
            return Ok(None);
        };
        let agents: Option<Vec<_>> = value
            .as_array()
            .and_then(|list| list.iter().map(|id| find(id.as_str()?)).collect());
        agents
            .map(Some)
            .ok_or_else(|| self.bad_settings("`agents` is not a list of supported agents".into()))
    }

    /// An empty list goes back to the agents found on this computer.
    pub fn choose_agents(&self, agents: &[&'static Agent]) -> Result<(), EngineError> {
        let mut settings = self.settings()?;
        if agents.is_empty() {
            settings.remove("agents");
        } else {
            let ids: Vec<&str> = agents.iter().map(|agent| agent.id).collect();
            settings.insert("agents".into(), ids.into());
        }
        self.write_settings(&settings)
    }

    /// The agents that the user has described.
    pub fn own_agents(&self) -> Result<Vec<OwnAgent>, EngineError> {
        let Some(value) = self.settings()?.remove("own-agents") else {
            return Ok(Vec::new());
        };
        let bad = |reason: String| self.bad_settings(format!("`own-agents`: {reason}"));
        let list = Vec::<OwnAgent>::deserialize(value);
        let list = list.map_err(|error| bad(error.message().into()))?;
        let list: Result<Vec<_>, _> = list.into_iter().map(OwnAgent::check).collect();
        let list = list.map_err(&bad)?;
        for (at, own) in list.iter().enumerate() {
            if list[..at].iter().any(|before| before.id == own.id) {
                return Err(bad(format!("`{}` is there twice", own.id)));
            }
        }
        Ok(list)
    }

    /// From now on it is an agent like those that Prowess knows. Nothing is
    /// put into its folders yet.
    pub fn add_own_agent(&self, own: OwnAgent) -> Result<&'static Agent, EngineError> {
        let own = own.check().map_err(EngineError::BadAgent)?;
        let mut list = self.own_agents()?;
        if list.iter().any(|known| known.id == own.id) {
            return Err(EngineError::BadAgent(format!(
                "there is one with the ID `{}` already",
                own.id
            )));
        }
        let id = own.id.clone();
        list.push(own);
        let mut settings = self.settings()?;
        // Whoever has chosen agents wants this one as well.
        if let Some(chosen) = settings.get_mut("agents").and_then(|v| v.as_array_mut()) {
            chosen.push(id.clone().into());
        }
        self.keep_own_agents(settings, list)?;
        Ok(find(&id).expect("just added"))
    }

    /// Forgets it. Its folders stay as they are.
    pub fn remove_own_agent(&self, id: &str) -> Result<(), EngineError> {
        let mut list = self.own_agents()?;
        let Some(at) = list.iter().position(|own| own.id == id) else {
            return Err(EngineError::BadAgent(format!(
                "you have not described an agent `{id}`"
            )));
        };
        // Nobody else would know the folder, and so the skills in it could
        // not be updated or removed any more.
        let alone = |dir: &&String| {
            let mut readers = agents().into_iter();
            let known = readers.any(|a| a.id != id && a.dirs(Scope::User).contains(&dir.as_str()));
            !known
        };
        for (name, entry) in self.user().lockfile()?.skills {
            let mut dirs = entry.targets.iter().chain(&entry.disabled);
            if let Some(dir) = dirs.find(alone) {
                return Err(EngineError::BadAgent(format!(
                    "`{name}` is still installed in ~/{dir}. Remove it there first, with `prowess remove {name} -g`"
                )));
            }
        }
        list.remove(at);
        let mut settings = self.settings()?;
        if let Some(chosen) = settings.get_mut("agents").and_then(|v| v.as_array_mut()) {
            chosen.retain(|chosen| chosen.as_str() != Some(id));
            if chosen.is_empty() {
                settings.remove("agents");
            }
        }
        self.keep_own_agents(settings, list)
    }

    fn keep_own_agents(
        &self,
        mut settings: toml::Table,
        list: Vec<OwnAgent>,
    ) -> Result<(), EngineError> {
        if list.is_empty() {
            settings.remove("own-agents");
        } else {
            let value = toml::Value::try_from(&list).expect("only text and yes or no");
            settings.insert("own-agents".into(), value);
        }
        self.write_settings(&settings)?;
        set_own_agents(list);
        Ok(())
    }

    fn write_settings(&self, settings: &toml::Table) -> Result<(), EngineError> {
        std::fs::create_dir_all(&self.home).at("create", &self.home)?;
        write_atomic(&self.settings_path(), settings.to_string().as_bytes())
    }

    fn settings(&self) -> Result<toml::Table, EngineError> {
        let path = self.settings_path();
        match std::fs::read_to_string(&path) {
            Ok(text) => text
                .parse()
                .map_err(|error: toml::de::Error| self.bad_settings(error.message().into())),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(toml::Table::new()),
            Err(error) => Err(error).at("read", &path),
        }
    }

    fn bad_settings(&self, reason: String) -> EngineError {
        EngineError::Settings {
            path: self.settings_path(),
            reason,
        }
    }
}
