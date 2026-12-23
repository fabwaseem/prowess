// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Which skills and MCP servers go together. Only what can be read from the
//! files counts; nothing is guessed from descriptions.

use crate::context::{Engine, ScopeContext};
use crate::error::EngineError;
use crate::links::copies;
use crate::plan::Plan;
use crate::servers::{ServerAction, ServerPlan, ServerRecord};
use prowess_agents::find;
use prowess_core::SKILL_FILE;
use prowess_servers::Link;
use regex::Regex;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::sync::LazyLock;

/// Longer ones are not read by agents either.
const LONGEST: u64 = 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Why {
    /// The server is a program inside the skill's folder.
    Inside,
    /// They have the same name.
    SameName,
    /// The skill tells the agent to call the server's tools.
    Calls,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Relation {
    pub skill: String,
    pub server: String,
    pub why: Why,
    /// The skill calls it, but no agent has it.
    pub missing: bool,
}

/// A server that goes with skills that are to be removed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Companion {
    #[serde(flatten)]
    pub relation: Relation,
    pub agents: Vec<String>,
    /// Skills that stay and go with it as well.
    pub needed_by: Vec<String>,
}

/// Agents write a server's tool as `mcp__server__tool`.
static TOOL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\bmcp__([A-Za-z0-9-]+(?:_[A-Za-z0-9-]+)*)__[A-Za-z0-9*]").expect("a valid pattern")
});
/// Words that stand for any server in explanations.
const ANY: &[&str] = &[
    "server",
    "server-name",
    "server_name",
    "servername",
    "name",
    "example",
    "my-server",
];

/// As agents write it in the name of a tool.
fn in_tool(name: &str) -> String {
    let usable = |c: char| {
        if c.is_ascii_alphanumeric() || c == '-' {
            c
        } else {
            '_'
        }
    };
    name.chars().map(usable).collect::<String>().to_lowercase()
}

/// `linear` for `linear-mcp-server`.
fn core(name: &str) -> String {
    let name = name.to_lowercase();
    let words = name.split(|c: char| !c.is_alphanumeric());
    let telling = words.filter(|word| !["", "mcp", "server", "skill", "skills"].contains(word));
    telling.collect::<Vec<_>>().join("-")
}

fn is_inside(link: &Link, skill: &str) -> bool {
    let Link::Local { command, args, .. } = link else {
        return false;
    };
    let part = format!("/skills/{skill}/");
    let mut words = args.iter().chain([command]);
    words.any(|word| format!("/{}/", word.replace('\\', "/")).contains(&part))
}

impl Engine {
    /// The relations of the skills and servers here. Servers of the whole
    /// account count in a project as well, because its skills can use them.
    pub fn relations(&self, context: &ScopeContext) -> Result<Vec<Relation>, EngineError> {
        let here = self.servers(context).servers;
        let account = self.servers(&self.user()).servers;
        let mut servers: BTreeMap<String, Vec<Link>> = BTreeMap::new();
        for copy in here.into_iter().chain(account) {
            let links = servers.entry(copy.entry.name).or_default();
            links.extend(copy.entry.link.ok());
        }
        let inventory = context.inventory()?;
        let managed = inventory
            .installed
            .into_iter()
            .map(|skill| skill.entry.name);
        let others = inventory.unmanaged.into_iter().map(|skill| skill.name);
        let mut found = Vec::new();
        for skill in managed.chain(others).collect::<BTreeSet<_>>() {
            let called = called(context, &skill);
            for (server, links) in &servers {
                let why = if links.iter().any(|link| is_inside(link, &skill)) {
                    Why::Inside
                } else if !core(server).is_empty() && core(server) == core(&skill) {
                    Why::SameName
                } else if called.contains(&in_tool(server)) {
                    Why::Calls
                } else {
                    continue;
                };
                found.push(Relation {
                    skill: skill.clone(),
                    server: server.clone(),
                    why,
                    missing: false,
                });
            }
            for name in called {
                if !servers.keys().any(|server| in_tool(server) == name) {
                    found.push(Relation {
                        skill: skill.clone(),
                        server: name,
                        why: Why::Calls,
                        missing: true,
                    });
                }
            }
        }
        found.sort();
        Ok(found)
    }
}

impl Engine {
    /// Removes skills, and `servers` from every agent that has them here. It
    /// is one step for the user: undoing the change to the skills brings the
    /// servers back too. Whatever can be checked is checked before anything
    /// is changed.
    pub fn remove_together(
        &self,
        context: &ScopeContext,
        skills: Option<Plan>,
        servers: &[String],
    ) -> Result<Option<u64>, EngineError> {
        for name in servers {
            self.plan_server_away(context, name)?;
        }
        let change = skills.map(|plan| plan.apply(context, false)).transpose()?;
        for name in servers {
            // Again, because the one before may have changed the same file.
            let plan = self.plan_server_away(context, name)?;
            if plan.is_empty() {
                continue;
            }
            let done = self.apply_server_with(context, &plan, false, change);
            done.map_err(|error| match change {
                Some(_) => EngineError::ServerLeft(name.clone(), Box::new(error)),
                None => error,
            })?;
        }
        Ok(change)
    }

    /// The servers that go with `skills`, as far as they are in this very
    /// place: one of the whole account is not taken away with a skill of a
    /// project.
    pub fn servers_with(
        &self,
        context: &ScopeContext,
        skills: &BTreeSet<&str>,
    ) -> Result<Vec<Companion>, EngineError> {
        let mut relations = self.relations(context)?;
        relations.retain(|relation| !relation.missing);
        let copies = self.servers(context).servers;
        let names: BTreeSet<&str> = copies.iter().map(|copy| copy.entry.name.as_str()).collect();
        let companion = |name: &str| {
            let uses = relations.iter().filter(|relation| relation.server == name);
            let (go, stay): (Vec<&Relation>, Vec<&Relation>) =
                uses.partition(|relation| skills.contains(relation.skill.as_str()));
            let first = go.into_iter().min_by_key(|relation| relation.why)?;
            let agents = copies.iter().filter(|copy| copy.entry.name == name);
            let agents: BTreeSet<_> = agents.map(|copy| copy.agent.to_string()).collect();
            Some(Companion {
                relation: first.clone(),
                agents: agents.into_iter().collect(),
                needed_by: stay.into_iter().map(|one| one.skill.clone()).collect(),
            })
        };
        Ok(names.into_iter().filter_map(companion).collect())
    }

    fn plan_server_away(
        &self,
        context: &ScopeContext,
        name: &str,
    ) -> Result<ServerPlan, EngineError> {
        let copies = self.servers(context).servers.into_iter();
        let ids = copies.filter(|copy| copy.entry.name == name);
        let ids: BTreeSet<&str> = ids.map(|copy| copy.agent).collect();
        let agents: Vec<_> = ids.into_iter().filter_map(find).collect();
        self.plan_server(context, name, ServerAction::Remove, &agents)
    }

    /// The servers that went together with the skills of `change`.
    pub fn servers_of(
        &self,
        context: &ScopeContext,
        change: u64,
    ) -> Result<Vec<ServerRecord>, EngineError> {
        let mut records = self.server_history(context)?;
        records.retain(|record| record.with == Some(change));
        Ok(records)
    }

    /// Brings those servers back, after the skills.
    pub fn put_back_servers(&self, context: &ScopeContext, change: u64) -> Result<(), EngineError> {
        for record in self.servers_of(context, change)? {
            self.undo_server(context, Some(record.id))?;
        }
        Ok(())
    }
}

/// Servers whose tools the instructions of a skill name.
fn called(context: &ScopeContext, skill: &str) -> BTreeSet<String> {
    let mut paths = copies(context, skill).into_iter();
    let text = paths.find_map(|(_, folder)| {
        let file = folder.join(SKILL_FILE);
        let is_short = fs::metadata(&file).is_ok_and(|meta| meta.len() <= LONGEST);
        is_short.then(|| fs::read_to_string(file).ok()).flatten()
    });
    let text = text.unwrap_or_default();
    let names = TOOL
        .captures_iter(&text)
        .map(|found| found[1].to_lowercase());
    names.filter(|name| !ANY.contains(&name.as_str())).collect()
}
