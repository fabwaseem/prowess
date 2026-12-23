// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! GitHub Copilot: `enabledPlugins` in its settings, and `installed-plugins`.
//! <https://docs.github.com/en/copilot/reference/copilot-cli-reference/cli-plugin-reference>

use super::{Problem, folders, plugin, settings, switches};
use crate::{Plugin, Reach};
use prowess_agents::Environment;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

const AGENT: &str = "github-copilot";
/// The folder of plugins that came from no marketplace.
const DIRECT: &str = "_direct";

fn root(env: &Environment) -> PathBuf {
    env.moved
        .get("COPILOT_HOME")
        .cloned()
        .unwrap_or_else(|| env.home.join(".copilot"))
}

pub fn installed(env: &Environment, project: Option<&Path>) -> Result<Vec<Plugin>, Problem> {
    let root = root(env);
    let own = root.join("settings.json");
    let users = switches(std::slice::from_ref(&own))?;
    let mut projects = Vec::new();
    if let Some(project) = project {
        projects = [
            ".github/copilot/settings.json",
            ".github/copilot/settings.local.json",
        ]
        .map(|file| project.join(file))
        .to_vec();
    }
    let projects = switches(&projects)?;
    let mut all = Vec::new();
    let mut seen = BTreeSet::new();
    let mut add = |id: String, path: PathBuf| {
        if !seen.insert(id.clone()) {
            return;
        }
        let known = plugin(AGENT, &id, Some(path));
        all.push(Plugin {
            enabled: projects
                .get(&id)
                .or(users.get(&id))
                .copied()
                .unwrap_or(true),
            reach: if projects.contains_key(&id) && !users.contains_key(&id) {
                Reach::Project
            } else {
                Reach::User
            },
            ..known
        });
    };
    for (market, folder) in folders(&root.join("installed-plugins")) {
        for (name, path) in folders(&folder) {
            add(
                if market == DIRECT {
                    name
                } else {
                    format!("{name}@{market}")
                },
                path,
            );
        }
    }
    // Plugins of a marketplace in a folder stay where they are. One that was
    // removed is only turned off, and looks the same.
    let settings = settings(&own)?;
    let markets = settings.get("extraKnownMarketplaces");
    for id in users.iter().filter(|(_, on)| **on).map(|(id, _)| id) {
        let path = id.rsplit_once('@').and_then(|(name, market)| {
            let source = markets?.get(market)?.get("source")?;
            let folder = Path::new(source.get("path")?.as_str()?);
            crate::market::folder_of(folder, name)
        });
        if let Some(path) = path {
            add(id.clone(), path);
        }
    }
    Ok(all)
}
