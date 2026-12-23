// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Skills, servers and plugins that are turned on and off together.
//!
//! A set is a list of names and has no state of its own: whether it is on is
//! seen from what is in it. So nothing goes wrong if an agent, or a person,
//! turns one thing on or off without us.

use crate::context::{Engine, ScopeContext};
use crate::error::{EngineError, IoContext};
use crate::fsx::write_atomic;
use crate::plan::{Action, Plan, Planner};
use crate::plugins::{PluginChange, PluginPlan};
use crate::policy::Violation;
use crate::servers::{ServerAction, ServerPlan};
use prowess_agents::{Agent, Scope};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::io::ErrorKind;
use std::path::PathBuf;

const LONGEST_NAME: usize = 40;

/// Something that can be in a set. Two agents can have plugins with one name.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Member {
    Skill { name: String },
    Server { name: String },
    Plugin { name: String, agent: String },
}

impl Member {
    pub fn name(&self) -> &str {
        match self {
            Self::Skill { name } | Self::Server { name } | Self::Plugin { name, .. } => name,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolSet {
    pub name: String,
    /// `None` for the whole user account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<PathBuf>,
    pub members: BTreeSet<Member>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Kept {
    version: u32,
    sets: Vec<ToolSet>,
}

/// A set, and how what is in it stands now.
#[derive(Debug, Clone, Serialize)]
pub struct SetState {
    pub name: String,
    pub members: Vec<MemberState>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MemberState {
    #[serde(flatten)]
    pub member: Member,
    /// `None` if it is not installed here any more.
    pub on: Option<bool>,
}

impl SetState {
    /// `None` if only a part is on, or nothing is left of it.
    pub fn is_on(&self) -> Option<bool> {
        let mut states = self.members.iter().filter_map(|member| member.on);
        let first = states.next()?;
        states.all(|on| on == first).then_some(first)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetChange {
    On,
    Off,
    /// On, and what only the other sets have goes off.
    Only,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Switched {
    #[serde(flatten)]
    pub member: Member,
    pub on: bool,
}

/// What would be turned on and off. Nothing has been changed yet.
#[derive(Debug)]
pub struct SetPlan {
    pub changes: Vec<Switched>,
    /// What stays as it is although it should not, and why.
    pub left: Vec<String>,
    skills: Plan,
    servers: Vec<ServerPlan>,
    plugins: Vec<PluginPlan>,
}

impl SetPlan {
    pub fn is_empty(&self) -> bool {
        self.changes.is_empty()
    }

    /// Skills with a critical finding that would be turned on.
    pub fn critical(&self) -> Vec<String> {
        self.skills.critical()
    }

    pub fn refused(&self) -> Vec<Violation> {
        self.skills.refused()
    }
}

/// What is installed in one place, with whether it is on.
fn present(engine: &Engine, context: &ScopeContext) -> Result<Vec<Switched>, EngineError> {
    let mut all = Vec::new();
    for (name, entry) in context.lockfile()?.skills {
        let on = entry.disabled.is_empty();
        all.push(Switched {
            member: Member::Skill { name },
            on,
        });
    }
    for copy in engine.servers(context).servers {
        all.push(Switched {
            member: Member::Server {
                name: copy.entry.name,
            },
            on: copy.entry.enabled,
        });
    }
    for plugin in engine.plugins(context).plugins {
        all.push(Switched {
            member: Member::Plugin {
                name: plugin.id,
                agent: plugin.agent.into(),
            },
            on: plugin.enabled,
        });
    }
    all.sort_by(|a, b| a.member.cmp(&b.member));
    // A server is on if one agent has it on.
    all.dedup_by(|next, kept| {
        let same = next.member == kept.member;
        kept.on |= same && next.on;
        same
    });
    Ok(all)
}

impl Engine {
    fn sets_path(&self) -> PathBuf {
        self.home.join("sets.json")
    }

    fn all_sets(&self) -> Result<Vec<ToolSet>, EngineError> {
        let path = self.sets_path();
        let bytes = match std::fs::read(&path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(error).at("read", &path),
        };
        let bad = |reason: String| EngineError::Settings {
            path: path.clone(),
            reason,
        };
        let kept: Kept = serde_json::from_slice(&bytes).map_err(|error| bad(error.to_string()))?;
        if kept.version != 1 {
            return Err(bad("it is from a newer version of Prowess".into()));
        }
        Ok(kept.sets)
    }

    /// Changes the list while nobody else does.
    fn change_sets<T>(
        &self,
        change: impl FnOnce(&mut Vec<ToolSet>) -> Result<T, EngineError>,
    ) -> Result<T, EngineError> {
        let _guard = self.user().acquire()?;
        let mut sets = self.all_sets()?;
        let done = change(&mut sets)?;
        sets.sort_by(|a, b| (&a.project, &a.name).cmp(&(&b.project, &b.name)));
        let path = self.sets_path();
        let text = serde_json::to_vec_pretty(&Kept { version: 1, sets });
        let text = text.map_err(std::io::Error::from).at("write", &path)?;
        write_atomic(&path, &text)?;
        Ok(done)
    }

    /// The sets of one place, and what is in them.
    pub fn sets(&self, context: &ScopeContext) -> Result<Vec<SetState>, EngineError> {
        let place = place_of(context);
        let mut sets = self.all_sets()?;
        sets.retain(|set| set.project == place);
        if sets.is_empty() {
            return Ok(Vec::new());
        }
        let here = present(self, context)?;
        let state = |member: Member| {
            let now = here.iter().find(|one| one.member == member);
            MemberState {
                on: now.map(|one| one.on),
                member,
            }
        };
        let show = |set: ToolSet| SetState {
            name: set.name,
            members: set.members.into_iter().map(state).collect(),
        };
        Ok(sets.into_iter().map(show).collect())
    }

    /// Everything that can be put into a set here, and whether it is on.
    pub fn set_choices(&self, context: &ScopeContext) -> Result<Vec<Switched>, EngineError> {
        present(self, context)
    }

    /// Makes a set, or gives the one called `before` a new name and content.
    pub fn save_set(
        &self,
        context: &ScopeContext,
        before: Option<&str>,
        name: &str,
        members: BTreeSet<Member>,
    ) -> Result<(), EngineError> {
        let name = name.trim();
        let long = name.chars().count() > LONGEST_NAME;
        if name.is_empty() || long || name.chars().any(char::is_control) {
            return Err(EngineError::BadSetName(name.into()));
        }
        let project = place_of(context);
        self.change_sets(|sets| {
            let is = |set: &ToolSet, name: &str| set.project == project && same(&set.name, name);
            let taken = sets.iter().any(|set| is(set, name));
            if taken && before.is_none_or(|before| !same(before, name)) {
                return Err(EngineError::SetExists(name.into()));
            }
            if let Some(before) = before {
                let count = sets.len();
                sets.retain(|set| !is(set, before));
                if sets.len() == count {
                    return Err(EngineError::NoSuchSet(before.into()));
                }
            }
            sets.push(ToolSet {
                name: name.into(),
                project: project.clone(),
                members,
            });
            Ok(())
        })
    }

    /// Forgets the set. What is in it stays as it is.
    pub fn delete_set(&self, context: &ScopeContext, name: &str) -> Result<(), EngineError> {
        let project = place_of(context);
        self.change_sets(|sets| {
            let count = sets.len();
            sets.retain(|set| set.project != project || !same(&set.name, name));
            if sets.len() == count {
                return Err(EngineError::NoSuchSet(name.into()));
            }
            Ok(())
        })
    }

    pub fn plan_set(
        &self,
        context: &ScopeContext,
        name: &str,
        change: SetChange,
    ) -> Result<SetPlan, EngineError> {
        let sets = self.sets(context)?;
        let set = sets.iter().find(|set| same(&set.name, name));
        let set = set.ok_or_else(|| EngineError::NoSuchSet(name.into()))?;
        let mut left = Vec::new();
        let mut wanted = Vec::new();
        for MemberState { member, on } in &set.members {
            if on.is_none() {
                left.push(format!("{} is not installed here", member.name()));
                continue;
            }
            wanted.push(Switched {
                member: member.clone(),
                on: change != SetChange::Off,
            });
        }
        if change == SetChange::Only {
            let others = sets.iter().flat_map(|set| &set.members);
            let others = others.filter(|one| one.on.is_some()).map(|one| &one.member);
            let ours: BTreeSet<_> = set.members.iter().map(|one| &one.member).collect();
            let others: BTreeSet<_> = others.filter(|one| !ours.contains(one)).collect();
            wanted.extend(others.into_iter().map(|member| Switched {
                member: member.clone(),
                on: false,
            }));
        }
        // What an agent has no room for goes first.
        wanted.sort_by_key(|one| one.on);
        self.switch(context, format!("set {}", set.name), wanted, left)
    }

    fn switch(
        &self,
        context: &ScopeContext,
        command: String,
        wanted: Vec<Switched>,
        mut left: Vec<String>,
    ) -> Result<SetPlan, EngineError> {
        let lock = context.lockfile()?;
        let mut skills = Planner::new(context, command, false)?;
        let mut servers = Vec::new();
        let mut plugins = Vec::new();
        let mut changes = Vec::new();
        for one in wanted {
            let mut because = |error: EngineError| {
                left.push(format!("{}: {error}", one.member.name()));
            };
            match &one.member {
                Member::Skill { name } if one.on => {
                    let Some(entry) = lock.skills.get(name) else {
                        continue;
                    };
                    if !entry.disabled.is_empty() {
                        let mut entry = entry.clone();
                        entry.targets = std::mem::take(&mut entry.disabled);
                        if let Err(error) = self.restore_into(context, &mut skills, vec![entry]) {
                            because(error);
                        }
                    }
                }
                Member::Skill { name } => {
                    if let Err(error) = skills.disable(name) {
                        because(error);
                    }
                }
                Member::Server { name } => {
                    match self.plan_server(context, name, action(one.on), &everyone()) {
                        Ok(plan) => {
                            let reasons = plan.skipped.iter();
                            left.extend(reasons.map(|skipped| {
                                format!("{name} in {}: {}", skipped.agent, skipped.reason)
                            }));
                            let refused = plan.refused();
                            if !refused.is_empty() {
                                left.extend(refused.iter().map(ToString::to_string));
                            } else if !plan.is_empty() {
                                servers.push(plan);
                                changes.push(one);
                            }
                        }
                        Err(error) => because(error),
                    }
                }
                Member::Plugin { name, agent } => {
                    let found = self.plugins(context).plugins;
                    let mut found = found.iter();
                    let now = found.find(|plugin| plugin.id == *name && plugin.agent == agent);
                    if now.is_none_or(|plugin| plugin.enabled == one.on) {
                        continue;
                    }
                    let change = if one.on {
                        PluginChange::Enable
                    } else {
                        PluginChange::Disable
                    };
                    match self.plan_plugin_change(context, agent, name, change) {
                        Ok(plan) => {
                            plugins.push(plan);
                            changes.push(one);
                        }
                        Err(error) => because(error),
                    }
                }
            }
        }
        let skills = skills.finish();
        left.extend(skills.skipped.iter().map(ToString::to_string));
        let switched = skills.items.iter();
        let switched = switched.filter(|item| item.action != Action::Unchanged);
        changes.extend(switched.map(|item| Switched {
            member: Member::Skill {
                name: item.name.clone(),
            },
            on: item.action != Action::Disable,
        }));
        changes.sort_by(|a, b| (a.on, &a.member).cmp(&(b.on, &b.member)));
        Ok(SetPlan {
            changes,
            left,
            skills,
            servers,
            plugins,
        })
    }

    /// Does all it can. Returns what did not work, and why.
    pub fn apply_set(
        &self,
        context: &ScopeContext,
        plan: SetPlan,
        allow_critical: bool,
    ) -> Result<Vec<String>, EngineError> {
        let mut failed = Vec::new();
        // First, because this is what a finding or a policy can stop.
        if !plan.skills.is_empty() {
            plan.skills.apply(context, allow_critical)?;
        }
        for server in &plan.servers {
            if let Err(error) = self.apply_server(context, server, false) {
                failed.push(format!("{}: {error}", server.name));
            }
        }
        for plugin in &plan.plugins {
            if let Err(error) = self.apply_plugin(context, plugin, false) {
                failed.push(format!("{}: {error}", plugin.name));
            }
        }
        Ok(failed)
    }
}

fn action(on: bool) -> ServerAction {
    if on {
        ServerAction::Enable
    } else {
        ServerAction::Disable
    }
}

fn everyone() -> Vec<&'static Agent> {
    prowess_agents::AGENTS.iter().collect()
}

fn place_of(context: &ScopeContext) -> Option<PathBuf> {
    (context.scope == Scope::Project).then(|| context.base.clone())
}

/// People do not remember which letters were large.
fn same(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.trim().to_lowercase()
}
