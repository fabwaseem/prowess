// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Explains why things may not work, most of all: which copy of a skill will
//! an agent actually load?

use crate::alike::alike;
use crate::context::{Engine, ScopeContext};
use crate::inventory::{TargetState, all_dirs};
use crate::links::is_dead;
use crate::ops::parallel;
use crate::plan::display_path;
use prowess_agents::{Agent, Precedence, Scope, detect, find_program};
use prowess_core::{Listed, SKILL_FILE, Skill};
use prowess_servers::Link;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum CheckLevel {
    Ok,
    Info,
    Warning,
    Error,
}

#[derive(Debug, Clone, Serialize)]
pub struct Check {
    pub level: CheckLevel,
    pub code: &'static str,
    pub message: String,
    pub fix: Option<String>,
    /// A link that leads nowhere, for [`Engine::delete_dead_link`].
    pub dead_link: Option<PathBuf>,
}

fn check(level: CheckLevel, code: &'static str, message: String, fix: Option<&str>) -> Check {
    Check {
        level,
        code,
        message,
        fix: fix.map(String::from),
        dead_link: None,
    }
}

fn check_server_copies(engine: &Engine, context: &ScopeContext, checks: &mut Vec<Check>) {
    let list = engine.servers(context);
    let label = context.label();
    let mut add = |level, code, message, fix| checks.push(check(level, code, message, fix));
    for (path, reason) in &list.unreadable {
        let message = format!("{}: {reason}", display_path(path));
        add(CheckLevel::Warning, "server-file", message, None);
    }
    // What was found the last time; this check asks nobody.
    let upkeep = engine.known_upkeep().ok();
    let mut seen: Vec<(&str, &Link)> = Vec::new();
    for copy in list.servers.iter().filter(|copy| copy.entry.enabled) {
        let (name, Ok(link)) = (copy.entry.name.as_str(), &copy.entry.link) else {
            continue;
        };
        if seen.contains(&(name, link)) {
            continue;
        }
        if seen.iter().any(|(other, _)| *other == name) {
            let message = format!("agents have different MCP servers called `{name}` ({label})");
            let fix = "`prowess server share` gives all of them the same";
            add(CheckLevel::Info, "server-differs", message, Some(fix));
        }
        seen.push((name, link));
        if let Some(known) = upkeep.as_ref().and_then(|upkeep| upkeep(link))
            && let Some(problem) = known.problem()
        {
            let message = format!("the MCP server `{name}`: {}", lower(problem));
            let level = if known.is_dangerous() {
                CheckLevel::Error
            } else {
                CheckLevel::Warning
            };
            add(level, "server-upkeep", message, Some(known.advice()));
        }
        if let Link::Local { command, .. } = link
            && !is_there(engine, command)
        {
            let message = format!(
                "the MCP server `{name}` needs the program `{command}`, which was not found"
            );
            let fix = "install it, then start the agent again";
            add(CheckLevel::Warning, "server-program", message, Some(fix));
        }
        let missing = |name: &&str| std::env::var_os(name).is_none();
        let unset: Vec<_> = link.variables().into_iter().filter(missing).collect();
        if !unset.is_empty() {
            let message = format!(
                "the MCP server `{name}` needs {}, not set here",
                unset.join(", ")
            );
            let fix = "set it before you start the agent, unless the agent knows it";
            add(CheckLevel::Info, "server-variable", message, Some(fix));
        }
    }
    if !seen.is_empty() {
        let message = format!("{label}: {} MCP servers", seen.len());
        add(CheckLevel::Ok, "servers", message, None);
    }
    // A file that cannot be read is reported by whoever needs it.
    if let Ok(Some(manifest)) = context.manifest() {
        let drift = engine.server_drift(context, &manifest);
        let wrong = [drift.missing, drift.changed].concat();
        if !wrong.is_empty() {
            let message = format!(
                "not as prowess.toml says: the MCP servers {}",
                wrong.join(", ")
            );
            let fix = "run `prowess install`";
            add(CheckLevel::Warning, "server-drift", message, Some(fix));
        }
    }
}

fn lower(text: &str) -> String {
    let own = text.starts_with("PyPI");
    let mut letters = text.chars();
    match letters.next() {
        Some(first) if !own => first.to_lowercase().chain(letters).collect(),
        _ => text.into(),
    }
}

/// Paths that depend on a variable or the project's folder are not judged.
fn is_there(engine: &Engine, command: &str) -> bool {
    if command.contains(['$', '%', '~']) {
        return true;
    }
    let path = Path::new(command);
    if command.contains(['/', '\\']) {
        return !path.is_absolute() || path.exists();
    }
    let named = |name: &str| engine.env.path.iter().any(|dir| dir.join(name).is_file());
    named(command) || find_program(&engine.env, command).is_some()
}

struct Copy {
    scope: Scope,
    path: PathBuf,
    /// `None` if the content could not be read.
    checksum: Option<String>,
}

/// Skill name to every folder with it that one agent can see.
type Copies = BTreeMap<String, Vec<(Scope, PathBuf)>>;

impl Engine {
    /// Checks the installation and repairs interrupted changes. `contexts`
    /// holds the user scope and, inside a project, the project scope.
    pub fn doctor(&self, contexts: &[ScopeContext]) -> Vec<Check> {
        std::thread::scope(|scope| {
            let git = scope.spawn(|| match self.git.version() {
                Ok(version) => check(CheckLevel::Ok, "git", version, None),
                Err(error) => check(CheckLevel::Error, "git", error.to_string(), None),
            });
            let checks = self.check_all(contexts);
            let git = git.join().unwrap_or_else(|e| std::panic::resume_unwind(e));
            std::iter::once(git).chain(checks).collect()
        })
    }

    fn check_all(&self, contexts: &[ScopeContext]) -> Vec<Check> {
        let mut checks = Vec::new();
        for context in contexts {
            self.check_scope(context, &mut checks);
            check_server_copies(self, context, &mut checks);
        }

        let found: Vec<_> = detect(&self.env)
            .into_iter()
            .filter(|d| d.found())
            .collect();
        if found.is_empty() {
            checks.push(check(
                CheckLevel::Warning,
                "agents",
                "no supported agent was found".into(),
                Some("name agents yourself with --agent"),
            ));
        } else {
            let names: Vec<_> = found.iter().map(|d| d.agent.name).collect();
            checks.push(check(
                CheckLevel::Ok,
                "agents",
                format!("found {}", names.join(", ")),
                None,
            ));
        }
        // Agents share folders, so each is read only once.
        let seen = found
            .iter()
            .map(|d| (d.agent, visible_copies(d.agent, contexts)));
        let seen: Vec<_> = seen.collect();
        let places = seen
            .iter()
            .flat_map(|(_, copies)| copies.values().flatten());
        let places: BTreeSet<_> = places.map(|(_, path)| path.clone()).collect();
        let checksums = parallel(places.into_iter().collect(), |path| {
            self.checksum(path).ok()
        });
        let checksums: BTreeMap<_, _> = checksums.into_iter().collect();
        for (agent, all) in seen {
            for (name, places) in all {
                let copies = places.into_iter().map(|(scope, path)| Copy {
                    scope,
                    checksum: checksums[&path].clone(),
                    path,
                });
                checks.extend(explain_copies(agent, &name, &copies.collect::<Vec<_>>()));
            }
        }
        let agents: Vec<_> = found.iter().map(|d| d.agent).collect();
        checks.extend(self.check_alike(&agents, contexts));
        checks
    }

    /// Skills that compete for the same requests.
    fn check_alike(&self, agents: &[&Agent], contexts: &[ScopeContext]) -> Vec<Check> {
        let mut pairs: BTreeMap<(String, String), Vec<&str>> = BTreeMap::new();
        let plugins: Vec<_> = contexts
            .last()
            .map(|context| self.plugins(context).plugins)
            .unwrap_or_default();
        for agent in agents {
            let mut skills: BTreeMap<String, String> = BTreeMap::new();
            let mut add = |root: &Path, before: &str| {
                for entry in std::fs::read_dir(root).into_iter().flatten().flatten() {
                    let Ok(bytes) = std::fs::read(entry.path().join(SKILL_FILE)) else {
                        continue;
                    };
                    // One that only a person starts competes with nobody.
                    let folder = entry.file_name().to_string_lossy().into_owned();
                    if let Ok(skill) = Skill::parse(&bytes)
                        && !Listed::read(&bytes, &folder).hidden
                    {
                        skills
                            .entry(format!("{before}{folder}"))
                            .or_insert(skill.description);
                    }
                }
            };
            for context in contexts {
                for dir in agent.dirs(context.scope) {
                    let root = context.env.resolve(context.scope, &context.base, dir);
                    add(&root, "");
                }
            }
            for plugin in &plugins {
                if let Some(path) = &plugin.path
                    && plugin.enabled
                    && plugin.agent == agent.id
                {
                    add(&path.join("skills"), &format!("{}:", plugin.name));
                }
            }
            let skills: Vec<_> = skills.into_iter().collect();
            for (first, second) in alike(&skills) {
                let pair = (skills[first].0.clone(), skills[second].0.clone());
                pairs.entry(pair).or_default().push(agent.name);
            }
        }
        let say = |((one, other), agents): ((String, String), Vec<&str>)| {
            let message = format!(
                "`{one}` and `{other}` are described almost alike, so an agent may start the wrong one ({})",
                agents.join(", ")
            );
            let fix = "turn off the one you do not need";
            check(CheckLevel::Info, "alike", message, Some(fix))
        };
        pairs.into_iter().map(say).collect()
    }

    fn check_scope(&self, context: &ScopeContext, checks: &mut Vec<Check>) {
        let label = context.label();
        match self.recover(context) {
            Ok(false) => {}
            Ok(true) => checks.push(check(
                CheckLevel::Info,
                "recovered",
                format!("repaired a change to this {label} that had been interrupted"),
                None,
            )),
            Err(error) => {
                checks.push(check(
                    CheckLevel::Error,
                    "recovery",
                    error.to_string(),
                    None,
                ));
                return;
            }
        }
        let status = match self.status(context) {
            Ok(status) => status,
            Err(error) => {
                checks.push(check(
                    CheckLevel::Error,
                    "lockfile",
                    error.to_string(),
                    None,
                ));
                return;
            }
        };
        let wrong: Vec<_> = status
            .iter()
            .filter(|t| t.state != TargetState::Ok)
            .collect();
        for target in &wrong {
            let path = display_path(&target.path);
            let (what, fix) = match target.state {
                TargetState::Missing => ("is missing", "run `prowess install` to restore it"),
                TargetState::Edited => (
                    "was edited",
                    "`prowess install --force` puts the original back",
                ),
                TargetState::Link => ("was replaced by a link", "remove the link, then restore"),
                _ => ("cannot be read", "check its permissions and links"),
            };
            checks.push(check(
                CheckLevel::Warning,
                "integrity",
                format!("{path} {what}"),
                Some(fix),
            ));
        }
        if wrong.is_empty() {
            let message = format!(
                "{label}: {} managed folders match the lockfile",
                status.len()
            );
            checks.push(check(CheckLevel::Ok, "integrity", message, None));
        }
        let lock = context.lockfile().unwrap_or_default();
        for dir in all_dirs(context.scope) {
            let path = context.env.resolve(context.scope, &context.base, dir);
            for entry in std::fs::read_dir(path).into_iter().flatten().flatten() {
                let path = entry.path();
                if is_dead(&path) {
                    // It works again once the skill is enabled.
                    let name = entry.file_name();
                    let waits = lock.skills.get(&*name.to_string_lossy());
                    if waits.is_some_and(|skill| !skill.disabled.is_empty()) {
                        continue;
                    }
                    checks.push(Check {
                        dead_link: Some(path.clone()),
                        ..check(
                            CheckLevel::Warning,
                            "broken-link",
                            format!(
                                "{} is a link to something that no longer exists",
                                display_path(&path)
                            ),
                            Some("delete the link, for example with `prowess doctor --fix`"),
                        )
                    });
                } else if let Ok(bytes) = std::fs::read(path.join(SKILL_FILE))
                    && let Err(error) = Skill::parse(&bytes)
                {
                    checks.push(check(
                        CheckLevel::Warning,
                        "unusable-skill",
                        format!("agents may ignore {}: {error}", display_path(&path)),
                        None,
                    ));
                }
            }
        }
    }
}

/// Only skills that are there more than once.
fn visible_copies(agent: &Agent, contexts: &[ScopeContext]) -> Copies {
    let mut paths = Copies::new();
    for context in contexts {
        for dir in agent.dirs(context.scope) {
            let root = context.env.resolve(context.scope, &context.base, dir);
            for entry in std::fs::read_dir(root).into_iter().flatten().flatten() {
                let path = entry.path();
                if let (Ok(name), true) = (
                    entry.file_name().into_string(),
                    path.join(SKILL_FILE).is_file(),
                ) {
                    let real = std::fs::canonicalize(&path).unwrap_or(path);
                    let known = paths.entry(name).or_default();
                    // Two links to one folder are one copy.
                    if !known.iter().any(|(_, other)| *other == real) {
                        known.push((context.scope, real));
                    }
                }
            }
        }
    }
    paths.retain(|_, places| places.len() > 1);
    paths
}

fn explain_copies(agent: &Agent, name: &str, copies: &[Copy]) -> Option<Check> {
    let differ = copies
        .iter()
        .any(|c| c.checksum.is_none() || c.checksum != copies[0].checksum);
    if !differ {
        return None; // Whichever copy is used, the result is the same.
    }
    let in_scope = |scope| copies.iter().filter(move |c| c.scope == scope);
    let list = |scope| {
        let paths: Vec<_> = in_scope(scope).map(|c| display_path(&c.path)).collect();
        paths.join(" and ")
    };
    let both = in_scope(Scope::User).count() > 0 && in_scope(Scope::Project).count() > 0;
    let agent_name = agent.name;
    let message = match (both, agent.precedence) {
        (true, Precedence::UserWins) => format!(
            "{agent_name} uses your personal `{name}` ({}) and ignores the different one in this project",
            list(Scope::User)
        ),
        (true, Precedence::ProjectWins) => format!(
            "{agent_name} uses this project's `{name}` ({}) and ignores your different personal one",
            list(Scope::Project)
        ),
        (true, Precedence::ShowsBoth) => {
            format!("{agent_name} shows two different skills called `{name}`, personal and project")
        }
        (true, Precedence::Unknown) => format!(
            "{agent_name} sees two different skills called `{name}`; its documentation does not say which wins"
        ),
        (false, _) => format!(
            "{agent_name} sees different copies of `{name}`: {}",
            list(copies[0].scope)
        ),
    };
    Some(check(
        CheckLevel::Warning,
        "shadowed",
        message,
        Some("keep one copy, or make them the same"),
    ))
}
