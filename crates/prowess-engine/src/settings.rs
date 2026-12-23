// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! The user's settings, in `config.toml` in Prowess's own folder.

use crate::context::Engine;
use crate::error::{EngineError, IoContext};
use crate::fsx::write_atomic;
use prowess_agents::{Agent, find};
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
