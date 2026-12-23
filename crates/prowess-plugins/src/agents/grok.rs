// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Grok Build: `registry.json`, and lists of names in its settings.
//! <https://docs.grok.com/build/features/skills-plugins-marketplaces>

use super::{Problem, plugin, settings, text};
use crate::{Plugin, PluginError};
use prowess_agents::Environment;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use toml_edit::DocumentMut;

const AGENT: &str = "grok";
const KNOWN: u32 = 1;

#[derive(Deserialize)]
struct Registry {
    version: u32,
    repos: BTreeMap<String, Repository>,
}

#[derive(Deserialize)]
struct Repository {
    path: PathBuf,
    plugins: BTreeMap<String, Entry>,
}

#[derive(Deserialize)]
struct Entry {
    subdir: Option<String>,
    version: Option<String>,
}

pub fn installed(env: &Environment, _: Option<&Path>) -> Result<Vec<Plugin>, Problem> {
    let moved = env.moved.get("GROK_HOME").cloned();
    let root = moved.unwrap_or_else(|| env.home.join(".grok"));
    let path = root.join("installed-plugins/registry.json");
    let list = settings(&path)?;
    if list.is_null() {
        return Ok(Vec::new());
    }
    let list: Registry = serde_json::from_value(list)
        .map_err(|_| (path.clone(), PluginError::Unreadable("a list of plugins")))?;
    if list.version != KNOWN {
        return Err((path, PluginError::Newer));
    }
    let off = turned_off(&root.join("config.toml"))?;
    let mut all = Vec::new();
    for repository in list.repos.into_values() {
        for (name, entry) in repository.plugins {
            // The folders of the repository stay as they are.
            let folder = match entry.subdir {
                Some(part) => repository.path.join(part),
                None => repository.path.clone(),
            };
            let known = plugin(AGENT, &name, Some(folder));
            all.push(Plugin {
                enabled: !off.contains(&name),
                version: entry.version.or(known.version.clone()),
                ..known
            });
        }
    }
    Ok(all)
}

fn turned_off(path: &Path) -> Result<Vec<String>, Problem> {
    let text = text(path)?.unwrap_or_default();
    let settings: DocumentMut = text
        .parse()
        .map_err(|_| (path.into(), PluginError::Unreadable("TOML")))?;
    let off = settings
        .get("plugins")
        .and_then(|plugins| plugins.get("disabled"));
    let names = off.and_then(|off| off.as_array()).into_iter().flatten();
    Ok(names
        .filter_map(|name| Some(name.as_str()?.into()))
        .collect())
}
