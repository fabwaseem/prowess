// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Every server of the official MCP registry, to look for one: a list that the
//! project makes once a day (see `scripts/catalogue/servers.mjs`). It is one
//! file, the same for everybody, so a search tells nobody what is looked for.
//! What it takes to use a server is asked of the registry itself.

use crate::context::Engine;
use crate::download::copy_of;
use crate::error::EngineError;
use serde::{Deserialize, Serialize};

const ADDRESS: &str = "https://raw.githubusercontent.com/fabwaseem/prowess/catalogue/servers.json";
/// The same with only those that have the most stars, which is there in seconds.
const FIRST: &str =
    "https://raw.githubusercontent.com/fabwaseem/prowess/catalogue/servers-first.json";
const VERSION: u32 = 1;
/// Three times what it is now, with more than 100,000 servers.
const LARGEST: u64 = 128 * 1024 * 1024;

/// Those with the most stars first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServerListing {
    version: u32,
    /// The day it was made, such as 2026-12-23.
    pub made: String,
    pub servers: Vec<ListedServer>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ListedServer {
    /// As the registry has it, such as `io.github.owner/server`.
    pub name: String,
    pub title: Option<String>,
    pub description: String,
    /// `remote`, `npm`, `pypi`, `nuget` or `docker`. Empty if Prowess cannot
    /// set it up.
    pub runs: Vec<String>,
    /// It does nothing without a key or password.
    pub key: bool,
    /// The day of its newest version.
    pub updated: String,
    /// `owner/name` on GitHub.
    pub repository: Option<String>,
    /// Of that repository, if it is proven to be the publisher's own.
    pub stars: Option<u64>,
    /// New ones of the last week counted, if there are any and that is known.
    #[serde(default)]
    pub week: Option<u64>,
    /// GitHub has checked who the publisher is.
    pub verified: bool,
}

impl ListedServer {
    /// Everything that is searched, in lower case.
    pub fn text(&self) -> String {
        let title = self.title.as_deref().unwrap_or_default();
        format!("{} {title} {}", self.name, self.description).to_lowercase()
    }
}

fn understand(text: &[u8]) -> Result<ServerListing, String> {
    let list: ServerListing = serde_json::from_slice(text).map_err(|error| error.to_string())?;
    if list.version != VERSION {
        return Err("this version of Prowess is too old for it".into());
    }
    Ok(list)
}

impl Engine {
    /// The list from today, or an older copy if there is no connection.
    pub fn listed_servers(&self) -> Result<ServerListing, EngineError> {
        let address = self.server_list.as_deref().unwrap_or(ADDRESS);
        let copy = self.cache_path().join("servers.json");
        self.newest(address, &copy, LARGEST, understand)
            .map_err(EngineError::ServerList)
    }

    /// What can be shown at once, until `listed_servers` has an answer: the
    /// last list, or else only the best known servers.
    pub fn listed_servers_at_once(&self) -> Result<ServerListing, EngineError> {
        if let Some(last) = copy_of(&self.cache_path().join("servers.json"), understand) {
            return Ok(last);
        }
        if self.server_list.is_some() {
            return self.listed_servers();
        }
        let copy = self.cache_path().join("servers-first.json");
        self.newest(FIRST, &copy, LARGEST, understand)
            .or_else(|_| self.listed_servers())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_says_what_a_server_needs() {
        let text = r#"{"version":1,"made":"2026-12-23","servers":[
            {"name":"io.github.o/s","title":null,"description":"Reads Mail.","runs":["npm"],"key":true,
             "updated":"2026-12-01","repository":"o/s","stars":5,"verified":false}]}"#;
        let list = understand(text.as_bytes()).unwrap();
        assert!(list.servers[0].key);
        assert!(list.servers[0].text().contains("reads mail"));
        let newer = text.replace("\"version\":1", "\"version\":2");
        assert!(understand(newer.as_bytes()).is_err());
    }
}
