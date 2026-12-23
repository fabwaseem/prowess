// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! How much every skill, server and plugin adds to what an agent reads before
//! anyone has asked it something. Counted in characters: how many tokens that
//! is depends on the model, so that is only an estimate.

use crate::context::{Engine, ScopeContext};
use crate::error::EngineError;
use crate::ops::parallel;
use prowess_agents::{Agent, Precedence, Scope, SkillList, ToolList, habit};
use prowess_core::{Listed, SKILL_FILE};
use prowess_plugins::{Plugin, listed};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// A usual estimate for English.
const PER_TOKEN: usize = 4;
/// Claude Code cuts what a server tells every agent.
const MOST_INSTRUCTIONS: usize = 4096;
/// The smallest window that current models of these agents have.
const WINDOW: usize = 200_000;

pub fn tokens(characters: usize) -> usize {
    characters.div_ceil(PER_TOKEN)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PartKind {
    Skill,
    Server,
    Plugin,
}

/// One thing that an agent has. Sizes are in tokens.
#[derive(Debug, Clone, Serialize)]
pub struct Part {
    pub kind: PartKind,
    pub name: String,
    /// What the agent knows a plugin by.
    pub id: Option<String>,
    pub scope: Scope,
    /// At the start of every conversation. `None` if it is not known.
    pub start: Option<usize>,
    /// If the agent reads all of it.
    pub whole: Option<usize>,
    /// Tools of a server.
    pub tools: Option<usize>,
    /// Skills, commands and subagents of a plugin.
    pub inside: usize,
    /// Servers of a plugin. They are not counted.
    pub servers: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct AgentCost {
    pub agent: &'static str,
    /// The largest at the start first.
    pub parts: Vec<Part>,
    pub start: usize,
    /// It can be less: the agent does not say how it lists things, or it
    /// leaves out what is too much.
    pub at_most: bool,
    /// Where it says so.
    pub sources: Vec<&'static str>,
    /// How large the list of skills may be. What is too much is left out, so
    /// the agent does not find these skills as well.
    pub skill_limit: Option<usize>,
    /// The list of skills, with those of plugins.
    pub skill_list: usize,
}

/// What a test found out about a server, in characters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Measured {
    pub tools: usize,
    pub names: usize,
    pub whole: usize,
    pub instructions: usize,
}

/// A skill in a folder that some agents read.
struct Found {
    path: PathBuf,
    folder: String,
}

fn in_folder(dir: &Path) -> Vec<Found> {
    let entries = std::fs::read_dir(dir).into_iter().flatten().flatten();
    let found = |entry: std::fs::DirEntry| {
        let folder = entry.file_name().into_string().ok()?;
        let path = entry.path().join(SKILL_FILE);
        (!folder.starts_with('.') && path.is_file()).then_some(Found { path, folder })
    };
    entries.filter_map(found).collect()
}

/// `skillOverrides` in the settings of Claude Code, the strongest last.
fn overrides(contexts: &[&ScopeContext]) -> BTreeMap<String, String> {
    let mut all = BTreeMap::new();
    for context in contexts {
        let dir = context.env.resolve(context.scope, &context.base, ".claude");
        for file in ["settings.json", "settings.local.json"] {
            // If it cannot be read, nothing is known to be turned off.
            let text = std::fs::read(dir.join(file)).unwrap_or_default();
            let settings: Value = serde_json::from_slice(&text).unwrap_or_default();
            let said = settings.get("skillOverrides").and_then(Value::as_object);
            for (name, how) in said.into_iter().flatten() {
                if let Some(how) = how.as_str() {
                    all.insert(name.clone(), how.to_string());
                }
            }
        }
    }
    all
}

/// Characters of a skill in the list. `None` if it is not in there.
fn in_list(agent: &str, listed: &Listed, path: &str) -> Option<usize> {
    let habit = habit(agent);
    if habit.hides && listed.hidden {
        return None;
    }
    let name = listed.name.chars().count();
    Some(match habit.skills {
        SkillList::Described { most } => name + listed.described.min(most),
        SkillList::Located => name + path.chars().count(),
    })
}

impl Engine {
    /// For each of these agents. In a project, what the user has everywhere
    /// counts too, because the agent reads both. Starts nothing.
    pub fn costs(
        &self,
        context: &ScopeContext,
        agents: &[&'static Agent],
    ) -> Result<Vec<AgentCost>, EngineError> {
        let user = self.user();
        let mut contexts = vec![&user];
        if context.scope == Scope::Project {
            contexts.push(context);
        }
        let mut dirs: BTreeMap<PathBuf, ()> = BTreeMap::new();
        for agent in agents {
            for context in &contexts {
                for dir in agent.dirs(context.scope) {
                    let path = context.env.resolve(context.scope, &context.base, dir);
                    dirs.insert(path, ());
                }
            }
        }
        let read = |(dir, ()): &(PathBuf, ())| -> Vec<(Found, Listed)> {
            let read = |found: Found| {
                let bytes = std::fs::read(&found.path).ok()?;
                let listed = Listed::read(&bytes, &found.folder);
                Some((found, listed))
            };
            in_folder(dir).into_iter().filter_map(read).collect()
        };
        let folders: BTreeMap<PathBuf, _> = parallel(dirs.into_iter().collect(), read)
            .into_iter()
            .map(|((dir, ()), found)| (dir, found))
            .collect();
        let measured = self.measured()?;
        let plugins = self.plugins(context).plugins;
        let lists: Vec<_> = contexts
            .iter()
            .map(|context| (context.scope, self.servers(context).servers))
            .collect();
        let turned_off = overrides(&contexts);

        let cost = |agent: &&'static Agent| {
            let mut skill_list = 0;
            let mut parts = Vec::new();
            // The project's first: its copy is the one to look at.
            let mut known = BTreeSet::new();
            for context in contexts.iter().rev() {
                for dir in agent.dirs(context.scope) {
                    let path = context.env.resolve(context.scope, &context.base, dir);
                    for (found, listed) in folders.get(&path).into_iter().flatten() {
                        let both = agent.precedence == Precedence::ShowsBoth;
                        let which = both.then_some(context.scope);
                        if !known.insert((listed.name.clone(), which)) {
                            continue;
                        }
                        let how = (agent.id == "claude-code")
                            .then(|| turned_off.get(&found.folder))
                            .flatten();
                        let shown = found.path.to_string_lossy();
                        let start = match how.map(String::as_str) {
                            Some("off") => continue,
                            Some("user-invocable-only") => 0,
                            Some("name-only") => listed.name.chars().count(),
                            _ => in_list(agent.id, listed, &shown).unwrap_or(0),
                        };
                        skill_list += start;
                        parts.push(Part {
                            kind: PartKind::Skill,
                            // What Prowess and its pages call it.
                            name: found.folder.clone(),
                            id: None,
                            scope: context.scope,
                            start: Some(tokens(start)),
                            whole: Some(tokens(listed.size)),
                            tools: None,
                            inside: 0,
                            servers: 0,
                        });
                    }
                }
            }
            let (more, listed) = plugin_parts(agent, &plugins);
            parts.extend(more);
            skill_list += listed;

            let mut servers: Vec<(Scope, &str, Option<Measured>)> = Vec::new();
            for (scope, list) in lists.iter().rev() {
                for copy in list {
                    let entry = &copy.entry;
                    let is_new = servers.iter().all(|(_, name, _)| *name != entry.name);
                    if copy.agent == agent.id && entry.enabled && is_new {
                        let link = entry.link.as_ref().ok();
                        let size = link.and_then(|link| measured(&entry.name, link));
                        servers.push((*scope, &entry.name, size));
                    }
                }
            }
            let all: usize = servers
                .iter()
                .filter_map(|(.., size)| Some((*size)?.tools))
                .sum();
            let habit = habit(agent.id);
            let by_name = matches!(habit.tools, ToolList::Names { from } if all >= from);
            parts.extend(servers.into_iter().map(|(scope, name, size)| Part {
                kind: PartKind::Server,
                name: name.into(),
                id: None,
                scope,
                start: size.map(|size| tokens(server_start(name, size, by_name))),
                whole: size.map(|size| tokens(size.whole + size.instructions)),
                tools: size.map(|size| size.tools),
                inside: 0,
                servers: 0,
            }));
            parts.sort_by(|a, b| (Reverse(a.start), &a.name).cmp(&(Reverse(b.start), &b.name)));
            let sources: BTreeSet<_> = [habit.skills_source, habit.tools_source]
                .into_iter()
                .flatten()
                .collect();
            let is_unsaid = |kind: PartKind, source: Option<&str>| {
                source.is_none() && parts.iter().any(|part| part.kind == kind)
            };
            let skill_limit = habit.skill_percent.map(|percent| WINDOW * percent / 100);
            let skill_list = tokens(skill_list);
            AgentCost {
                agent: agent.id,
                start: parts.iter().filter_map(|part| part.start).sum(),
                at_most: skill_limit.is_some_and(|limit| skill_list > limit)
                    || is_unsaid(PartKind::Skill, habit.skills_source)
                    || is_unsaid(PartKind::Plugin, habit.skills_source)
                    || is_unsaid(PartKind::Server, habit.tools_source),
                parts,
                sources: sources.into_iter().collect(),
                skill_limit,
                skill_list,
            }
        };
        let costs = parallel(agents.to_vec(), cost).into_iter();
        Ok(costs.map(|(_, cost)| cost).collect())
    }
}

fn server_start(name: &str, size: Measured, by_name: bool) -> usize {
    if by_name {
        // `mcp__server__tool` is what most of them call it.
        let around = name.chars().count() + "mcp____".len();
        size.names + size.tools * around + size.instructions.min(MOST_INSTRUCTIONS)
    } else {
        size.whole + size.instructions
    }
}

/// Also returns what they add to the list of skills, in characters.
fn plugin_parts(agent: &Agent, plugins: &[Plugin]) -> (Vec<Part>, usize) {
    let mut known = BTreeSet::new();
    let mut in_lists = 0;
    let own = plugins
        .iter()
        .filter(|plugin| plugin.agent == agent.id && plugin.enabled && known.insert(&plugin.id));
    let part = |plugin: &Plugin| {
        let inside = plugin
            .path
            .as_deref()
            .filter(|path| path.is_dir())
            .map(listed);
        // They are called `plugin:skill`.
        let around = plugin.name.chars().count() + 1;
        let folder = plugin.path.as_deref().unwrap_or(Path::new(""));
        let in_list = |one: &Listed| {
            let path = folder.join("skills").join(&one.name).join(SKILL_FILE);
            let size = in_list(agent.id, one, &path.to_string_lossy());
            size.map_or(0, |size| size + around)
        };
        let start = inside.as_ref().map(|inside| {
            let skills: usize = inside.skills.iter().map(in_list).sum();
            in_lists += skills;
            let subagents = inside.subagents.iter();
            let subagents = subagents.map(|one| one.name.chars().count() + around + one.described);
            skills + subagents.sum::<usize>()
        });
        let all = || {
            let inside = inside.as_ref()?;
            Some(inside.skills.iter().chain(&inside.subagents))
        };
        Part {
            kind: PartKind::Plugin,
            name: plugin.name.clone(),
            id: Some(plugin.id.clone()),
            scope: match plugin.reach {
                prowess_plugins::Reach::User => Scope::User,
                _ => Scope::Project,
            },
            start: start.map(tokens),
            whole: all().map(|all| tokens(all.map(|one| one.size).sum())),
            tools: None,
            inside: all().map_or(0, Iterator::count),
            servers: plugin.parts.servers.len(),
        }
    };
    let parts = own.map(part).collect();
    (parts, in_lists)
}
