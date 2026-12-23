// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! The MCP servers that `prowess.toml` lists, and what the agents have.
//!
//! There is no lockfile for them: the file says all there is to say about a
//! server, and the agents' own files are the truth. A change to either is
//! carried over to the other.

use crate::context::{Engine, ScopeContext};
use crate::error::EngineError;
use crate::fsx::write_atomic;
use crate::manifest::Manifest;
use crate::plan::Plan;
use crate::policy::Violation;
use crate::servers::{ServerAction, ServerCopy, ServerPlan};
use prowess_agents::find;
use prowess_servers::Link;
use serde::Serialize;
use std::collections::BTreeSet;
use toml_edit::{Item, Table};

/// How the agents differ from the manifest.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize)]
pub struct ServerDrift {
    /// Listed, but no agent has it here.
    pub missing: Vec<String>,
    /// An agent has something else under that name.
    pub changed: Vec<String>,
    /// Shared with the project, but not listed.
    pub extra: Vec<String>,
}

impl ServerDrift {
    pub fn is_empty(&self) -> bool {
        self.missing.is_empty() && self.changed.is_empty()
    }
}

/// What `prowess.toml` asks for beyond the skills.
#[derive(Debug, Default)]
pub struct WantedServers {
    pub plans: Vec<ServerPlan>,
    /// Servers that no agent here can have, and why.
    pub left_out: Vec<String>,
}

impl Engine {
    /// Those that everyone in the project gets, unlike the private ones.
    fn shared_servers(&self, context: &ScopeContext) -> Vec<ServerCopy> {
        let mut copies = self.servers(context).servers;
        copies.retain(|copy| !copy.private);
        copies
    }

    pub fn server_drift(&self, context: &ScopeContext, manifest: &Manifest) -> ServerDrift {
        let copies = self.shared_servers(context);
        let mut drift = ServerDrift::default();
        for (name, link) in &manifest.servers {
            let mut same = copies.iter().filter(|copy| copy.entry.name == *name);
            if same.clone().next().is_none() {
                drift.missing.push(name.clone());
            } else if same.any(|copy| copy.entry.link.as_ref() != Ok(link)) {
                drift.changed.push(name.clone());
            }
        }
        let names: BTreeSet<_> = copies.into_iter().map(|copy| copy.entry.name).collect();
        let listed = |name: &String| manifest.servers.contains_key(name);
        drift.extra = names.into_iter().filter(|name| !listed(name)).collect();
        drift
    }

    /// Gives every agent of the project the servers that are listed. One that
    /// was turned off stays off. With `prune`, others go, unless the file has
    /// no list of servers at all.
    pub fn plan_wanted_servers(
        &self,
        context: &ScopeContext,
        manifest: &Manifest,
        prune: bool,
    ) -> Result<WantedServers, EngineError> {
        let mut wanted = WantedServers::default();
        let copies = self.shared_servers(context);
        let agents = self.agents_for(context)?;
        for (name, link) in &manifest.servers {
            let is_off = |id: &str| {
                let mut mine = copies.iter().filter(|copy| {
                    let entry = &copy.entry;
                    copy.agent == id && entry.name == *name && entry.link.as_ref() == Ok(link)
                });
                mine.any(|copy| !copy.entry.enabled)
            };
            let takers = agents.iter().copied().filter(|agent| !is_off(agent.id));
            let takers: Vec<_> = takers.collect();
            let action = ServerAction::Put {
                link: link.clone(),
                replace: true,
            };
            match self.plan_server(context, name, action, &takers) {
                Ok(plan) if plan.is_empty() => {}
                Ok(plan) => wanted.plans.push(plan),
                Err(EngineError::NoTakers(reasons)) => {
                    let reasons = reasons.join("; ");
                    wanted.left_out.push(format!("{name}: {reasons}"));
                }
                Err(error) => return Err(error),
            }
        }
        if prune && manifest.lists_servers {
            for name in self.server_drift(context, manifest).extra {
                let holders = copies.iter().filter(|copy| copy.entry.name == name);
                let holders: BTreeSet<&str> = holders.map(|copy| copy.agent).collect();
                let holders: Vec<_> = holders.into_iter().filter_map(find).collect();
                let mut plan = self.plan_server(context, &name, ServerAction::Remove, &holders)?;
                plan.keep_private();
                wanted.plans.push(plan);
            }
        }
        Ok(wanted)
    }

    /// Changes the skills, and then the servers. For the user it is one step:
    /// rolling back the change to the skills takes the servers along.
    /// Whatever can be refused is refused before anything is changed.
    pub fn install_together(
        &self,
        context: &ScopeContext,
        skills: Option<Plan>,
        servers: &[ServerPlan],
        allow_critical: bool,
    ) -> Result<Option<u64>, EngineError> {
        for plan in servers {
            plan.permit(allow_critical)?;
        }
        let skills = skills.filter(|plan| !plan.is_empty());
        let change = skills
            .map(|plan| plan.apply(context, allow_critical))
            .transpose()?;
        for plan in servers {
            let done = self.apply_server_with(context, plan, allow_critical, change);
            done.map_err(|error| match change {
                Some(_) => EngineError::ServerFailed(plan.name.clone(), Box::new(error)),
                None => error,
            })?;
        }
        Ok(change)
    }

    /// What the policies say about the servers that are there.
    pub fn server_violations(&self, context: &ScopeContext) -> Result<Vec<Violation>, EngineError> {
        let policies = context.policies()?;
        let mut found = Vec::new();
        for copy in self.servers(context).servers {
            let Ok(link) = &copy.entry.link else { continue };
            if !copy.entry.enabled {
                continue;
            }
            for violation in policies.check_server(&copy.entry.name, link, &copy.findings) {
                if !found.contains(&violation) {
                    found.push(violation);
                }
            }
        }
        Ok(found)
    }

    /// Carries a change of one server over to the manifest, if there is one.
    pub(crate) fn note_server(
        &self,
        context: &ScopeContext,
        name: &str,
    ) -> Result<(), EngineError> {
        let Some((path, mut document)) = context.read_manifest()? else {
            return Ok(());
        };
        let listed = context.manifest()?.unwrap_or_default().servers;
        let mut copies = self.shared_servers(context);
        copies.retain(|copy| copy.entry.name == name);
        let links: Vec<&Link> = copies
            .iter()
            .filter_map(|copy| copy.entry.link.as_ref().ok())
            .collect();
        let known = listed.get(name);
        if copies.is_empty() {
            if known.is_none() {
                return Ok(());
            }
            if let Some(table) = document["servers"].as_table_like_mut() {
                table.remove(name);
            }
        } else {
            // Leave the user's own wording if an agent has just that.
            if known.is_some_and(|link| links.contains(&link)) {
                return Ok(());
            }
            let Some(item) = links.first().and_then(|link| link.to_toml()) else {
                return Ok(());
            };
            let table = document
                .entry("servers")
                .or_insert(Item::Table(Table::new()));
            if let Some(table) = table.as_table_like_mut() {
                table.insert(name, item);
            }
        }
        write_atomic(&path, document.to_string().as_bytes())
    }

    /// The list for a new manifest, and the names that cannot be on it.
    pub(crate) fn servers_to_list(&self, context: &ScopeContext) -> (Table, Vec<String>) {
        let mut table = Table::new();
        let mut left_out = Vec::new();
        for copy in self.shared_servers(context) {
            let name = copy.entry.name;
            if table.contains_key(&name) || left_out.contains(&name) {
                continue;
            }
            let item = copy.entry.link.ok().and_then(|link| link.to_toml());
            match item.filter(|_| prowess_servers::is_server_name(&name)) {
                Some(item) => drop(table.insert(&name, item)),
                None => left_out.push(name),
            }
        }
        (table, left_out)
    }
}
