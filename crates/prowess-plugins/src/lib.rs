// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Plugins: bundles of skills, commands, hooks and MCP servers that an agent
//! installs as one. This crate reads what each agent has written down about
//! them, and knows the agent's own commands for changing it. What the agents
//! keep for themselves is only read, never written.

mod agents;
mod files;
mod hooks;
mod market;
mod orders;
mod parts;
mod signs;

pub use agents::{Found, find, looks_at, variables};
pub use files::Files;
pub use hooks::{Loose, loose_hooks};
pub use market::{
    Market, MarketPlace, Offer, Place, SHELVES, Shelf, counts, gallery, growth, markets, own_name,
    understand,
};
pub use orders::{Order, Orders, for_projects, program};
pub use parts::{Hook, Listing, Parts, listed, parts};
pub use signs::{Sign, signs};

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use thiserror::Error;

/// For whom a plugin is installed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Reach {
    User,
    /// Everybody who works on the project.
    Project,
    /// Only this user, and only in the project.
    Local,
}

impl Reach {
    pub fn word(self) -> &'static str {
        match self {
            Self::User => "user",
            Self::Project => "project",
            Self::Local => "local",
        }
    }
}

/// Who decides about a plugin, and so how it can be changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Keeper {
    /// The user, with the agent's commands.
    User,
    /// It belongs to the user's account on a website, and follows it to every
    /// computer.
    Account,
    /// It comes with the agent.
    Agent,
    /// The user, but by hand: the agent has no command that says enough.
    Hand,
}

/// One plugin of one agent.
#[derive(Debug, Clone, Serialize)]
pub struct Plugin {
    pub agent: &'static str,
    /// What the agent's commands call it.
    pub id: String,
    pub name: String,
    pub market: Option<String>,
    pub version: Option<String>,
    pub description: Option<String>,
    pub reach: Reach,
    pub enabled: bool,
    pub keeper: Keeper,
    /// Where its files are, if it has some here.
    pub path: Option<PathBuf>,
    pub parts: Parts,
}

impl Plugin {
    /// Whether Prowess can turn it on and off.
    pub fn can_switch(&self) -> bool {
        // Droid turns them on and off only inside a conversation.
        (self.keeper == Keeper::User && self.agent != "droid")
            || (self.agent == "codex" && self.keeper == Keeper::Agent)
    }

    pub fn can_remove(&self) -> bool {
        self.keeper == Keeper::User
    }
}

#[derive(Debug, Error)]
pub enum PluginError {
    /// Not what is wrong in detail: a parser's message can quote a password.
    #[error("it is not valid {0}")]
    Unreadable(&'static str),
    #[error("it is of a newer kind that Prowess does not know")]
    Newer,
    #[error("{0}")]
    Io(String),
    #[error("{0}")]
    Cannot(String),
}
