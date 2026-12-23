// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! The plugins that `prowess.toml` lists for each agent.
//!
//! The file names them, and no more: which version there is, the marketplace
//! decides, and the agent itself installs it. So nothing is pinned, and
//! nothing that is not listed is removed.

use crate::context::{Engine, ScopeContext};
use crate::error::EngineError;
use crate::fsx::write_atomic;
use crate::manifest::Manifest;
use crate::plugins::{PluginOffer, PluginPlan};
use prowess_agents::find;
use prowess_plugins::{PluginError, Reach, for_projects};
use serde::Serialize;
use std::collections::BTreeMap;
use toml_edit::{Array, DocumentMut, Item, Table, TableLike, value};

/// A plugin of one agent, as the agent's commands call it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Listed {
    pub agent: &'static str,
    pub id: String,
}

/// The plugins to install, and those that cannot be.
#[derive(Debug, Default)]
pub struct WantedPlugins {
    pub plans: Vec<PluginPlan>,
    /// The plugin, and why not.
    pub left_out: Vec<String>,
}

/// `[plugins]`, with a list for each agent.
pub(crate) fn read(table: &dyn TableLike) -> Result<Vec<Listed>, String> {
    let mut all = Vec::new();
    for (name, item) in table.iter() {
        let shown = name.escape_debug();
        let agent = find(name).ok_or_else(|| format!("`{shown}` is not a supported agent"))?;
        let ids = item
            .as_array()
            .ok_or_else(|| format!("the plugins of `{shown}` are not a list"))?;
        for id in ids {
            let id = id.as_str().filter(|id| is_id(id));
            let id = id.ok_or_else(|| format!("a plugin of `{shown}` has no valid name"))?;
            all.push(Listed {
                agent: agent.id,
                id: id.into(),
            });
        }
    }
    all.sort();
    all.dedup();
    Ok(all)
}

/// It ends up in a command of the agent.
fn is_id(id: &str) -> bool {
    let usual = |c: char| c.is_ascii_alphanumeric() || "-_.@/:".contains(c);
    !id.is_empty() && !id.starts_with('-') && id.len() <= 200 && id.chars().all(usual)
}

pub(crate) fn write<'a>(plugins: impl IntoIterator<Item = &'a Listed>) -> Table {
    let mut lists: BTreeMap<&str, Array> = BTreeMap::new();
    for plugin in plugins {
        lists.entry(plugin.agent).or_default().push(&plugin.id);
    }
    let mut table = Table::new();
    for (agent, list) in lists {
        table.insert(agent, value(list));
    }
    table
}

impl Engine {
    /// What the lists call `id`, for one agent.
    pub fn plugin_offer(&self, agent: &str, id: &str) -> Option<PluginOffer> {
        let offers = self.plugin_offers(&[agent]).offers;
        offers.into_iter().find(|offer| offer.id() == id)
    }

    /// Plugins that everybody in the project has, by what the agents say.
    pub(crate) fn project_plugins(&self, context: &ScopeContext) -> Vec<Listed> {
        let all = self.plugins(context).plugins.into_iter();
        let shared = all.filter(|plugin| plugin.reach == Reach::Project && plugin.can_remove());
        let mut shared: Vec<_> = shared
            .map(|plugin| Listed {
                agent: plugin.agent,
                id: plugin.id,
            })
            .collect();
        shared.sort();
        shared.dedup();
        shared
    }

    /// Listed, for an agent that is on this computer and does not have it.
    pub fn missing_plugins(&self, context: &ScopeContext, wanted: &[Listed]) -> Vec<Listed> {
        if wanted.is_empty() {
            return Vec::new();
        }
        let here = self.plugins(context).plugins;
        let is_here = |one: &Listed| {
            let mut same = here.iter().filter(|plugin| plugin.agent == one.agent);
            same.any(|plugin| plugin.id == one.id)
        };
        let agents = self.detected_agents();
        let agent = |id| agents.iter().any(|agent| agent.id == id);
        let missing = wanted
            .iter()
            .filter(|one| agent(one.agent) && !is_here(one));
        missing.cloned().collect()
    }

    /// Installs for the project if the agent can, or else for the user.
    pub fn plan_wanted_plugins(
        &self,
        context: &ScopeContext,
        manifest: &Manifest,
    ) -> WantedPlugins {
        self.plan_listed_plugins(context, &manifest.plugins, true)
    }

    pub(crate) fn plan_listed_plugins(
        &self,
        context: &ScopeContext,
        listed: &[Listed],
        for_project: bool,
    ) -> WantedPlugins {
        let mut wanted = WantedPlugins::default();
        let missing = self.missing_plugins(context, listed);
        if missing.is_empty() {
            return wanted;
        }
        let mut agents: Vec<&str> = missing.iter().map(|one| one.agent).collect();
        agents.dedup();
        let offers = self.plugin_offers(&agents).offers;
        for one in missing {
            let mut fitting = offers.iter().filter(|offer| offer.agent == one.agent);
            let Some(offer) = fitting.find(|offer| offer.id() == one.id) else {
                let why = "no list that Prowess can read has it";
                wanted.left_out.push(format!("{}: {why}", one.id));
                continue;
            };
            let reach = if for_project && for_projects(one.agent) {
                Reach::Project
            } else {
                Reach::User
            };
            match self.plan_plugin_install(context, offer, reach) {
                Ok(plan) => wanted.plans.push(plan),
                Err(error) => wanted.left_out.push(format!("{}: {error}", one.id)),
            }
        }
        wanted
    }

    /// One plugin that the project's file lists.
    pub fn plan_listed_plugin(
        &self,
        context: &ScopeContext,
        agent: &str,
        id: &str,
    ) -> Result<PluginPlan, EngineError> {
        let mut listed = context.manifest()?.unwrap_or_default().plugins;
        listed.retain(|one| one.agent == agent && one.id == id);
        let mut found = self.plan_listed_plugins(context, &listed, true);
        found.plans.pop().ok_or_else(|| {
            let why = found.left_out.pop();
            let why = why.unwrap_or_else(|| format!("{id} is there already, or not in the file"));
            PluginError::Cannot(why).into()
        })
    }

    /// Carries a plugin that came or went over to the manifest, if there is
    /// one. Only what is for everybody in the project belongs there.
    pub(crate) fn note_plugin(
        &self,
        context: &ScopeContext,
        plugin: &Listed,
    ) -> Result<(), EngineError> {
        let Some((path, mut document)) = context.read_manifest()? else {
            return Ok(());
        };
        let mut listed = context.manifest()?.unwrap_or_default().plugins;
        let here = self.project_plugins(context).contains(plugin);
        if here == listed.contains(plugin) {
            return Ok(());
        }
        // One of the user's own can be what makes the file true.
        let all = self.plugins(context).plugins;
        let has = |one: &prowess_plugins::Plugin| one.agent == plugin.agent && one.id == plugin.id;
        if !here && all.iter().any(has) {
            return Ok(());
        }
        listed.retain(|one| one != plugin);
        if here {
            listed.push(plugin.clone());
            listed.sort();
        }
        put(&mut document, plugin.agent, &listed);
        write_atomic(&path, document.to_string().as_bytes())
    }
}

/// Writes the list of one agent, and leaves the others alone.
fn put(document: &mut DocumentMut, agent: &str, listed: &[Listed]) {
    let mine = listed.iter().filter(|one| one.agent == agent);
    let list = write(mine).remove(agent);
    let table = document
        .entry("plugins")
        .or_insert(Item::Table(Table::new()));
    let Some(table) = table.as_table_like_mut() else {
        return;
    };
    // The user may have written another name of the same agent.
    let is = |key: &str| find(key).is_some_and(|found| found.id == agent);
    let key = table.iter().map(|(key, _)| key.to_string()).find(|k| is(k));
    let key = key.unwrap_or_else(|| agent.into());
    match (list, table.get_mut(&key)) {
        // Not `insert`, which drops the comment above it.
        (Some(list), Some(item)) => *item = list,
        (Some(list), None) => drop(table.insert(&key, list)),
        (None, _) => drop(table.remove(&key)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn listed(text: &str) -> Result<Vec<Listed>, String> {
        let document: DocumentMut = text.parse().unwrap();
        read(document["plugins"].as_table_like().unwrap())
    }

    #[test]
    fn a_list_is_read_and_changed() {
        let text = "[plugins]\n# ours\nclaude = [\"b@m\", \"a@m\"]\ncodex = [\"c@n\"]\n";
        let mut all = listed(text).unwrap();
        assert_eq!(all.len(), 3);
        assert_eq!((all[0].agent, all[0].id.as_str()), ("claude-code", "a@m"));

        let mut document: DocumentMut = text.parse().unwrap();
        all.remove(0);
        put(&mut document, "claude-code", &all);
        let expected = text.replace("[\"b@m\", \"a@m\"]", "[\"b@m\"]");
        assert_eq!(document.to_string(), expected);
        put(&mut document, "codex", &all[..1]);
        assert!(!document.to_string().contains("codex"));
    }

    #[test]
    fn a_name_cannot_be_an_option() {
        for bad in [
            "nobody = []",
            "codex = 1",
            "codex = [1]",
            "codex = [\"--x\"]",
            "codex = [\"a b\"]",
        ] {
            assert!(listed(&format!("[plugins]\n{bad}\n")).is_err(), "{bad}");
        }
    }
}
