// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! From one agent to another: the skills and MCP servers that the second one
//! lacks. The first keeps everything it has.

use crate::LockEntry;
use crate::context::{Engine, ScopeContext};
use crate::error::EngineError;
use crate::ops::{Selection, new_entry, usable};
use crate::plan::{Folder, Plan, Planner, read_folder};
use crate::resolve::{Sources, requirements};
use crate::servers::{ServerAction, ServerPlan};
use prowess_agents::{Agent, find, place};
use prowess_core::FileSet;
use prowess_servers::Link;
use prowess_source::{Origin, Requested, SourceSpec};
use std::collections::BTreeSet;
use std::path::Path;

/// What would happen. Nothing has been written yet.
#[derive(Debug)]
pub struct Migration {
    pub skills: Plan,
    pub servers: Vec<ServerPlan>,
    /// What cannot come along, and why.
    pub left_out: Vec<String>,
    /// Plugins of the first agent. They are made for it, so they stay.
    pub plugins: Vec<String>,
}

impl Engine {
    /// One skill or server that cannot come along does not stop the others.
    pub fn plan_migration(
        &self,
        context: &ScopeContext,
        from: &'static Agent,
        to: &'static Agent,
    ) -> Result<Migration, EngineError> {
        let mut left_out = Vec::new();
        let skills = self.skills_to_bring(context, from, to, &mut left_out)?;
        let servers = self.servers_to_bring(context, from, to, &mut left_out)?;
        let plugins = self.plugins(context).plugins.into_iter();
        let plugins = plugins.filter(|plugin| plugin.agent == from.id);
        Ok(Migration {
            skills,
            servers,
            left_out,
            plugins: plugins.map(|plugin| plugin.name).collect(),
        })
    }

    /// Gives installed skills to more agents. Also returns what is left out,
    /// and why.
    pub fn plan_give(
        &self,
        context: &ScopeContext,
        names: &[String],
        to: &[&'static Agent],
    ) -> Result<(Plan, Vec<String>), EngineError> {
        let mut left_out = Vec::new();
        let ids: Vec<&str> = to.iter().map(|agent| agent.id).collect();
        let command = format!("give {} to {}", names.join(", "), ids.join(", "));
        let mut planner = Planner::new(context, command, false)?;
        let mut installed = context.inventory()?.installed;
        for name in names.iter().collect::<BTreeSet<_>>() {
            let at = installed.iter().position(|skill| skill.entry.name == *name);
            let at = at.ok_or_else(|| EngineError::NotInstalled(name.clone()))?;
            let skill = installed.swap_remove(at);
            let entry = skill.entry;
            let mut leave = |reason: &str| left_out.push(format!("{name}: {reason}"));
            if entry.dependency {
                leave("it goes wherever the skills go that need it");
                continue;
            }
            if !entry.disabled.is_empty() {
                leave("it is turned off");
                continue;
            }
            let mut takers = Vec::new();
            for agent in to {
                if skill.visible_to.contains(&agent.id) {
                    leave(&format!("{} can use it already", agent.name));
                } else if !agent.takes_skills() {
                    leave(&format!("{} takes no skills from here", agent.name));
                } else {
                    takers.push(*agent);
                }
            }
            if takers.is_empty() {
                continue;
            }
            match installed_files(context, &entry, |_| true) {
                Ok(files) => extend(context, &mut planner, entry, &files, &takers)?,
                Err(reason) => leave(reason),
            }
        }
        self.complete(context, &mut planner, &mut Sources::default())?;
        Ok((planner.finish(), left_out))
    }

    fn skills_to_bring(
        &self,
        context: &ScopeContext,
        from: &Agent,
        to: &'static Agent,
        left_out: &mut Vec<String>,
    ) -> Result<Plan, EngineError> {
        let command = format!("bring what {} has to {}", from.id, to.id);
        let mut planner = Planner::new(context, command, false)?;
        let inventory = context.inventory()?;
        let reads = |agent: &Agent, dir: &str| agent.dirs(context.scope).contains(&dir);
        let mut has: BTreeSet<String> = BTreeSet::new();
        for skill in &inventory.installed {
            if skill.visible_to.contains(&to.id) || !skill.entry.disabled.is_empty() {
                has.insert(skill.entry.name.clone());
            }
        }
        let others = inventory.unmanaged.iter();
        has.extend(
            others
                .filter(|found| reads(to, &found.dir))
                .map(|found| found.name.clone()),
        );

        for skill in inventory.installed {
            let entry = skill.entry;
            let is_new = skill.visible_to.contains(&from.id) && !has.contains(&entry.name);
            // One that others need goes wherever they go.
            if !is_new || entry.dependency {
                continue;
            }
            let name = entry.name.clone();
            has.insert(name.clone());
            if !to.takes_skills() {
                left_out.push(format!("{name}: {} takes no skills from here", to.name));
                continue;
            }
            match installed_files(context, &entry, |dir| reads(from, dir)) {
                Ok(files) => extend(context, &mut planner, entry, &files, &[to])?,
                Err(reason) => left_out.push(format!("{name}: {reason}")),
            }
        }

        for found in inventory.unmanaged {
            if !reads(from, &found.dir) || !has.insert(found.name.clone()) {
                continue;
            }
            if !to.takes_skills() {
                let reason = format!("{} takes no skills from here", to.name);
                left_out.push(format!("{}: {reason}", found.name));
                continue;
            }
            if let Err(error) = self.copy_folder(context, &mut planner, &found.path, to) {
                left_out.push(format!("{}: {error}", found.name));
            }
        }
        self.complete(context, &mut planner, &mut Sources::default())?;
        Ok(planner.finish())
    }

    /// A skill that Prowess did not install. Its folder becomes the source.
    fn copy_folder(
        &self,
        context: &ScopeContext,
        planner: &mut Planner<'_>,
        path: &Path,
        to: &Agent,
    ) -> Result<(), EngineError> {
        let spec = SourceSpec {
            origin: Origin::Local(path.into()),
            skill: None,
            requested: Requested::Default,
        };
        let fetched = self.fetch(&spec, &context.base)?;
        let chosen = fetched.select(&Selection::Only)?;
        let files = fetched.snapshot.load(&chosen[0].path)?;
        let skill = usable(&chosen[0].path, &files)?;
        let mut entry = new_entry(&fetched, &chosen[0].path, &skill, &files, context);
        entry.agents = vec![to.id.into()];
        entry.targets = place(&[to], context.scope, &[]);
        entry.requires = requirements(&skill, &entry)?;
        planner.put(entry, &files)
    }

    fn servers_to_bring(
        &self,
        context: &ScopeContext,
        from: &Agent,
        to: &'static Agent,
        left_out: &mut Vec<String>,
    ) -> Result<Vec<ServerPlan>, EngineError> {
        let copies = self.servers(context).servers;
        let mut plans = Vec::new();
        for copy in copies.iter().filter(|copy| copy.agent == from.id) {
            let name = &copy.entry.name;
            let mut leave = |reason: &str| left_out.push(format!("{name}: {reason}"));
            let mut theirs = copies
                .iter()
                .filter(|other| other.agent == to.id && other.entry.name == *name);
            if let Some(same) = theirs.next() {
                if same.entry.link != copy.entry.link {
                    leave(&format!("{} has another server with this name", to.name));
                }
                continue;
            }
            if copy.private {
                leave("it is yours alone, and the file of the project is shared");
                continue;
            }
            if !copy.entry.enabled {
                leave("it is turned off");
                continue;
            }
            let link = match &copy.entry.link {
                Ok(link) => as_meant(link.clone()),
                Err(reason) => {
                    leave(reason);
                    continue;
                }
            };
            let action = ServerAction::Put {
                link,
                replace: false,
            };
            match self.plan_server(context, name, action, &[to]) {
                Ok(plan) if plan.is_empty() => {}
                Ok(plan) => plans.push(plan),
                Err(EngineError::NoTakers(reasons)) => leave(&reasons.join("; ")),
                Err(error @ EngineError::BadServerName(_)) => leave(&error.to_string()),
                Err(error) => return Err(error),
            }
        }
        Ok(plans)
    }
}

/// What is there, so that nothing is updated or downloaded by the way.
fn installed_files(
    context: &ScopeContext,
    entry: &LockEntry,
    fits: impl Fn(&str) -> bool,
) -> Result<FileSet, &'static str> {
    const GONE: &str = "its folder is missing or cannot be read";
    let dir = entry.targets.iter().find(|dir| fits(dir)).ok_or(GONE)?;
    let folder = context.skills_dir(dir).map_err(|_| GONE)?.join(&entry.name);
    match read_folder(&folder) {
        Folder::Files(files) if files.checksum() == entry.checksum => Ok(files),
        Folder::Files(_) => Err("its files were edited; update it or undo that first"),
        _ => Err(GONE),
    }
}

fn extend(
    context: &ScopeContext,
    planner: &mut Planner<'_>,
    mut entry: LockEntry,
    files: &FileSet,
    to: &[&Agent],
) -> Result<(), EngineError> {
    let mut agents: Vec<&Agent> = entry.agents.iter().filter_map(|id| find(id)).collect();
    agents.extend(to);
    entry.agents = agents.iter().map(|agent| agent.id.into()).collect();
    entry.targets = place(&agents, context.scope, &entry.targets);
    planner.put(entry, files)
}

/// Some agents write `url` for both protocols and try them in turn. The usual
/// end of an address for the older one tells them apart.
fn as_meant(link: Link) -> Link {
    match link {
        Link::Http { url, headers } if url.trim_end_matches('/').ends_with("/sse") => {
            Link::Sse { url, headers }
        }
        other => other,
    }
}
