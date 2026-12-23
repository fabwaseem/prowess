// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Factory Droid: a file for each plugin, and `enabledPlugins` in the settings.
//! <https://docs.factory.com/harness/plugins>

use super::{Problem, plugin, settings, switches};
use crate::{MarketPlace, Plugin, PluginError, Reach};
use prowess_agents::Environment;
use serde::Deserialize;
use serde_json::Value;
use std::path::{Path, PathBuf};

const AGENT: &str = "droid";
const KNOWN: u32 = 1;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Installed {
    schema_version: u32,
    plugin_id: String,
    entry: Copy,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Copy {
    scope: String,
    install_path: PathBuf,
    version: Option<String>,
}

fn root(env: &Environment) -> PathBuf {
    env.home.join(".factory")
}

/// Every JSON file in a folder.
fn files(folder: &Path) -> Result<Vec<(PathBuf, Value)>, Problem> {
    let names = std::fs::read_dir(folder).into_iter().flatten().flatten();
    let mut paths: Vec<PathBuf> = names
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|end| end == "json"))
        .collect();
    paths.sort();
    let read = |path: PathBuf| settings(&path).map(|value| (path, value));
    paths.into_iter().map(read).collect()
}

pub fn installed(env: &Environment, project: Option<&Path>) -> Result<Vec<Plugin>, Problem> {
    let root = root(env);
    let users = switches(&[root.join("settings.json")])?;
    let project = project.map(|project| project.join(".factory/settings.json"));
    let projects = switches(project.as_slice())?;
    let mut all = Vec::new();
    for (path, file) in files(&root.join("plugins/installed_plugins"))? {
        let odd = |_| (path.clone(), PluginError::Unreadable("a plugin"));
        let one: Installed = serde_json::from_value(file).map_err(odd)?;
        if one.schema_version != KNOWN {
            return Err((path, PluginError::Newer));
        }
        let id = one.plugin_id;
        let reach = match one.entry.scope.as_str() {
            // It does not say which project, but that one names it.
            "project" if projects.contains_key(&id) => Reach::Project,
            "project" => continue,
            _ => Reach::User,
        };
        let known = plugin(AGENT, &id, Some(one.entry.install_path));
        all.push(Plugin {
            reach,
            enabled: *projects.get(&id).or(users.get(&id)).unwrap_or(&false),
            version: known.parts.version.clone().or(one.entry.version),
            ..known
        });
    }
    Ok(all)
}

pub fn markets(env: &Environment) -> Vec<MarketPlace> {
    let known = files(&root(env).join("plugins/known_marketplaces")).unwrap_or_default();
    let market = |(_, file): (PathBuf, Value)| {
        Some(MarketPlace {
            agent: AGENT,
            name: file.get("name")?.as_str()?.into(),
            folder: file.get("entry")?.get("installLocation")?.as_str()?.into(),
        })
    };
    known.into_iter().filter_map(market).collect()
}
