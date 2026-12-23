// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! `prowess.toml`: what a project wants. People write it; Prowess changes only
//! the lines it has to, and keeps comments and order.
//!
//! ```toml
//! agents = ["claude-code", "codex"]
//!
//! [skills]
//! pdf = "anthropics/skills"
//! review = "owner/repository@^1.2"
//! ours = "./skills/ours"
//!
//! [servers]
//! docs = "https://mcp.example.com/mcp"
//!
//! [plugins]
//! claude-code = ["review-kit@claude-plugins-official"]
//! ```

use crate::context::{Engine, ScopeContext};
use crate::error::{EngineError, IoContext};
use crate::foreign::{self, Foreign};
use crate::fsx::write_atomic;
use crate::lockfile::{LockEntry, Lockfile};
use crate::ops::{Selection, lock_source, new_entry, usable};
use crate::plan::{Plan, Planner};
use crate::policy::{self, Policy};
use crate::resolve::{Sources, parse_request, requirements};
use crate::wanted_plugins::{self, Listed};
use prowess_agents::{Agent, Scope, find, place};
use prowess_core::is_valid_name;
use prowess_servers::{Link, is_server_name};
use prowess_source::{Origin, SourceSpec};
use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use toml_edit::{Array, DocumentMut, Item, Table, value};

/// Raised only if older versions of Prowess would misunderstand the file.
const FORMAT: i64 = 1;
pub(crate) const MANIFEST: &str = "prowess.toml";
const HEADER: &str = "# What the agents in this project need. `prowess install` installs it.\n";

#[derive(Debug, Clone, Default)]
pub struct Manifest {
    pub agents: Option<Vec<&'static Agent>>,
    pub skills: BTreeMap<String, SourceSpec>,
    /// See `wanted.rs`.
    pub servers: BTreeMap<String, Link>,
    /// There is a list of servers, even if it is empty.
    pub lists_servers: bool,
    /// See `wanted_plugins.rs`.
    pub plugins: Vec<Listed>,
    pub policy: Option<Policy>,
}

/// How the lockfile differs from the manifest.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Drift {
    /// Wanted, but not in the lockfile, or there with another source or version.
    pub changed: Vec<String>,
    /// In the lockfile for its own sake, but no longer wanted.
    pub extra: Vec<String>,
}

impl ScopeContext {
    /// Only projects have a manifest.
    pub fn manifest_path(&self) -> Option<PathBuf> {
        (self.scope == Scope::Project).then(|| self.base.join(MANIFEST))
    }

    pub fn manifest(&self) -> Result<Option<Manifest>, EngineError> {
        match self.read_manifest()? {
            Some((path, document)) => parse(&document)
                .map(Some)
                .map_err(|reason| EngineError::Manifest { path, reason }),
            None => Ok(None),
        }
    }

    pub(crate) fn read_manifest(&self) -> Result<Option<(PathBuf, DocumentMut)>, EngineError> {
        let Some(path) = self.manifest_path() else {
            return Ok(None);
        };
        let text = match std::fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error).at("read", &path),
        };
        match text.parse() {
            Ok(document) => Ok(Some((path, document))),
            Err(error) => Err(EngineError::Manifest {
                path,
                reason: toml_edit::TomlError::message(&error).into(),
            }),
        }
    }

    /// An empty list removes the project's choice.
    pub fn choose_agents(&self, agents: &[&'static Agent]) -> Result<(), EngineError> {
        let path = self.manifest_path().ok_or(EngineError::ProjectIsHome)?;
        let mut document = match self.read_manifest()? {
            Some((_, document)) => document,
            None => HEADER.parse().unwrap_or_default(),
        };
        if agents.is_empty() {
            document.remove("agents");
        } else {
            set_agents(&mut document, agents);
        }
        write_atomic(&path, document.to_string().as_bytes())
    }

    /// Carries a change of the lockfile over to the manifest, if there is one.
    pub(crate) fn update_manifest(
        &self,
        before: &Lockfile,
        after: &Lockfile,
    ) -> Result<(), EngineError> {
        let Some((path, mut document)) = self.read_manifest()? else {
            return Ok(());
        };
        if write_changes(&mut document, before, after) {
            write_atomic(&path, document.to_string().as_bytes())?;
        }
        Ok(())
    }
}

fn parse(document: &DocumentMut) -> Result<Manifest, String> {
    let mut manifest = Manifest::default();
    // First, as a newer file may have keys that are not known here.
    match document.get("format").map(|item| item.as_integer()) {
        None | Some(Some(FORMAT)) => {}
        Some(Some(newer)) if newer > FORMAT => {
            return Err(format!(
                "it has format {newer}, which needs a newer version of Prowess"
            ));
        }
        Some(_) => return Err(format!("`format` can only be {FORMAT}")),
    }
    for (key, item) in document.iter() {
        match key {
            "format" => {}
            "agents" => {
                let list = item.as_array().ok_or("`agents` is not a list")?;
                let ids = list.iter().map(|id| {
                    let id = id.as_str().unwrap_or_default();
                    find(id).ok_or_else(|| format!("`{id}` is not a supported agent"))
                });
                manifest.agents = Some(ids.collect::<Result<_, _>>()?);
            }
            "skills" => {
                let table = item.as_table_like().ok_or("`skills` is not a table")?;
                for (name, item) in table.iter() {
                    if !is_valid_name(name) {
                        return Err(format!(
                            "`{}` is not a valid skill name",
                            name.escape_debug()
                        ));
                    }
                    let source = item
                        .as_str()
                        .ok_or_else(|| format!("the source of `{name}` is not text"))?;
                    let spec = SourceSpec::parse(source).map_err(|error| error.to_string())?;
                    manifest.skills.insert(name.into(), spec);
                }
            }
            "servers" => {
                let table = item.as_table_like().ok_or("`servers` is not a table")?;
                manifest.lists_servers = true;
                for (name, item) in table.iter() {
                    let shown = name.escape_debug();
                    if !is_server_name(name) {
                        return Err(format!("`{shown}` is not a valid name for a server"));
                    }
                    let link = Link::from_toml(item)
                        .map_err(|reason| format!("the server `{shown}`: {reason}"))?;
                    manifest.servers.insert(name.into(), link);
                }
            }
            "plugins" => {
                let table = item.as_table_like().ok_or("`plugins` is not a table")?;
                manifest.plugins = wanted_plugins::read(table)?;
            }
            "policy" => manifest.policy = policy::from_manifest(&document.to_string())?,
            // A misspelled key would otherwise be ignored without a word.
            other => return Err(format!("`{}` is not a known key", other.escape_debug())),
        }
    }
    Ok(manifest)
}

fn set_agents(document: &mut DocumentMut, agents: &[&'static Agent]) {
    let ids: Array = agents.iter().map(|agent| agent.id).collect();
    document["agents"] = value(ids);
}

/// True if anything had to be written.
fn write_changes(document: &mut DocumentMut, before: &Lockfile, after: &Lockfile) -> bool {
    let direct = |lock: &Lockfile| -> BTreeMap<String, String> {
        let entries = lock.skills.values().filter(|entry| !entry.dependency);
        entries
            .map(|entry| (entry.name.clone(), source_text(entry)))
            .collect()
    };
    let (before, after) = (direct(before), direct(after));
    let known = parse(document).unwrap_or_default().skills;
    let skills = document
        .entry("skills")
        .or_insert(Item::Table(Table::new()));
    let Some(skills) = skills.as_table_like_mut() else {
        return false;
    };
    let mut changed = false;
    for name in before.keys().filter(|name| !after.contains_key(*name)) {
        changed |= skills.remove(name).is_some();
    }
    for (name, source) in &after {
        // Leave the user's own wording if it means the same.
        let same = known.get(name).is_some_and(|spec| {
            SourceSpec::parse(source).is_ok_and(|new| {
                plain(&new.origin) == plain(&spec.origin) && new.requested == spec.requested
            })
        });
        if before.get(name) != Some(source) && !same {
            skills.insert(name, value(source));
            changed = true;
        }
    }
    changed
}

fn plain(origin: &Origin) -> String {
    origin.id().replace("path:./", "path:")
}

/// The source as a person would write it.
fn source_text(entry: &LockEntry) -> String {
    let version = entry.requested.as_deref();
    let with = |source: &str, mark: char| {
        let version = version.map(|text| format!("{mark}{text}"));
        format!("{source}{}", version.unwrap_or_default())
    };
    match entry.source.split_once(':') {
        Some(("github", rest)) => with(rest, '@'),
        Some(("git", url)) => with(url, '#'),
        Some(("path", path)) if is_plain_relative(path) => format!("./{path}"),
        Some(("path", path)) => path.into(),
        _ => with(&entry.source, '@'),
    }
}

fn is_plain_relative(path: &str) -> bool {
    !path.starts_with(['.', '/', '\\']) && !Path::new(path).is_absolute()
}

impl Manifest {
    pub fn drift(&self, lock: &Lockfile, context: &ScopeContext) -> Drift {
        let same = |name: &String, spec: &SourceSpec| {
            lock.skills.get(name).is_some_and(|entry| {
                !entry.dependency
                    && entry.source == source_id(spec, context)
                    && parse_request(entry.requested.as_deref()).as_ref() == Ok(&spec.requested)
            })
        };
        let changed = self.skills.iter().filter(|(name, spec)| !same(name, spec));
        let extra = lock
            .skills
            .values()
            .filter(|entry| !entry.dependency && !self.skills.contains_key(&entry.name));
        Drift {
            changed: changed.map(|(name, _)| name.clone()).collect(),
            extra: extra.map(|entry| entry.name.clone()).collect(),
        }
    }
}

fn source_id(spec: &SourceSpec, context: &ScopeContext) -> String {
    let origin = match &spec.origin {
        Origin::Local(path) => Origin::Local(context.base.join(path)),
        other => other.clone(),
    };
    lock_source(&origin, context)
}

impl Engine {
    /// Creates the manifest from what is installed. Also returns the servers
    /// that are not on it, because they hold a key or are not understood.
    pub fn init_manifest(
        &self,
        context: &ScopeContext,
        agents: &[&'static Agent],
    ) -> Result<(PathBuf, Vec<String>), EngineError> {
        let path = context.manifest_path().ok_or(EngineError::ProjectIsHome)?;
        if path.exists() {
            return Err(EngineError::Manifest {
                path,
                reason: "it exists already".into(),
            });
        }
        self.write_new(context, agents, &Foreign::default(), &path)
    }

    /// The same, together with what the files of other tools ask for. What is
    /// installed here counts more.
    pub fn import_manifest(
        &self,
        context: &ScopeContext,
        agents: &[&'static Agent],
    ) -> Result<(PathBuf, Foreign), EngineError> {
        let path = context.manifest_path().ok_or(EngineError::ProjectIsHome)?;
        if path.exists() {
            return Err(EngineError::Manifest {
                path,
                reason: "it exists already".into(),
            });
        }
        let mut found = self.read_foreign(context)?;
        if found.files.is_empty() {
            return Err(EngineError::NothingForeign(foreign::names()));
        }
        let agents = if agents.is_empty() {
            found.agents.clone()
        } else {
            agents.to_vec()
        };
        let (path, left_out) = self.write_new(context, &agents, &found, &path)?;
        let why = "it holds a key, or is not understood";
        let more = left_out.into_iter().map(|name| format!("{name}: {why}"));
        found.left_out.extend(more);
        Ok((path, found))
    }

    fn write_new(
        &self,
        context: &ScopeContext,
        agents: &[&'static Agent],
        more: &Foreign,
        path: &Path,
    ) -> Result<(PathBuf, Vec<String>), EngineError> {
        let mut document = DocumentMut::new();
        if !agents.is_empty() {
            set_agents(&mut document, agents);
        }
        let mut skills = Table::new();
        for (name, source) in &more.skills {
            skills.insert(name, value(source));
        }
        document.insert("skills", Item::Table(skills));
        write_changes(&mut document, &Lockfile::default(), &context.lockfile()?);
        let (mut servers, mut left_out) = self.servers_to_list(context);
        for (name, link) in &more.servers {
            if servers.contains_key(name) || left_out.contains(name) {
                continue;
            }
            match link.to_toml() {
                Some(item) => drop(servers.insert(name, item)),
                None => left_out.push(name.clone()),
            }
        }
        if !servers.is_empty() {
            document.insert("servers", Item::Table(servers));
        }
        let plugins = self.project_plugins(context);
        if !plugins.is_empty() {
            document.insert("plugins", Item::Table(wanted_plugins::write(&plugins)));
        }
        write_atomic(path, format!("{HEADER}{document}").as_bytes())?;
        Ok((path.into(), left_out))
    }

    /// The agents to install for: the project's choice, the user's, or those
    /// found on this computer.
    pub fn agents_for(&self, context: &ScopeContext) -> Result<Vec<&'static Agent>, EngineError> {
        match context.manifest()?.and_then(|manifest| manifest.agents) {
            Some(agents) => Ok(agents),
            None => self.default_agents(),
        }
    }

    /// Makes the project match its manifest. Skills that are not in it are
    /// left alone, unless `prune` is set.
    pub fn plan_sync(
        &self,
        context: &ScopeContext,
        manifest: &Manifest,
        prune: bool,
        force: bool,
    ) -> Result<Plan, EngineError> {
        let lock = context.lockfile()?;
        let drift = manifest.drift(&lock, context);
        let mut agents = self.agents_for(context)?;
        agents.retain(|agent| agent.takes_skills());
        if agents.is_empty() && !drift.changed.is_empty() {
            return Err(EngineError::NoAgents);
        }
        let mut planner = Planner::new(context, "install from prowess.toml".into(), force)?;
        let mut sources = Sources::default();

        let stays = lock.skills.values().filter(|entry| {
            let dropped = prune && drift.extra.contains(&entry.name);
            !dropped && !drift.changed.contains(&entry.name) && entry.disabled.is_empty()
        });
        self.restore_into(context, &mut planner, stays.cloned().collect())?;
        for name in &drift.changed {
            let spec = &manifest.skills[name];
            let source = source_id(spec, context);
            let fetched = sources.get(self, context, &source, &spec.requested)?;
            let wanted = spec.skill.clone().unwrap_or_else(|| name.clone());
            let chosen = match fetched.select(&Selection::Named(vec![wanted])) {
                // A local path may be the skill itself, under any folder name.
                Err(EngineError::NoSuchSkill { .. }) if spec.skill.is_none() => {
                    fetched.select(&Selection::Only)?
                }
                other => other?,
            };
            let files = fetched.snapshot.load(&chosen[0].path)?;
            let skill = usable(&chosen[0].path, &files)?;
            if skill.name != *name {
                return Err(EngineError::Manifest {
                    path: context.base.join(MANIFEST),
                    reason: format!("the skill listed as `{name}` is called `{}`", skill.name),
                });
            }
            let old = planner.current(name).map(|entry| entry.targets.clone());
            let targets = place(&agents, context.scope, &old.unwrap_or_default());
            let mut entry = new_entry(&fetched, &chosen[0].path, &skill, &files, context);
            entry.agents = agents.iter().map(|agent| agent.id.to_string()).collect();
            entry.targets = targets;
            entry.requires = requirements(&skill, &entry)?;
            planner.put(entry, &files)?;
        }
        if prune {
            for name in &drift.extra {
                planner.remove(name)?;
            }
        }
        self.complete(context, &mut planner, &mut sources)?;
        planner.finish_strict()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use prowess_source::Requested;

    fn lock(entries: &[(&str, &str, Option<&str>)]) -> Lockfile {
        let entry = |(name, source, requested): &(&str, &str, Option<&str>)| LockEntry {
            name: (*name).into(),
            source: (*source).into(),
            requested: requested.map(String::from),
            ..LockEntry::default()
        };
        Lockfile {
            skills: entries
                .iter()
                .map(|e| (e.0.to_string(), entry(e)))
                .collect(),
        }
    }

    #[test]
    fn a_newer_format_is_not_guessed_at() {
        let read = |text: &str| parse(&text.parse().unwrap());
        assert!(read("format = 1\nagents = [\"claude\"]\n").is_ok());
        let newer = read("format = 2\nthings = 1\n").unwrap_err();
        assert!(newer.contains("newer version"), "{newer}");
        for bad in ["format = 0", "format = \"1\""] {
            assert!(read(bad).is_err());
        }
    }

    #[test]
    fn edits_keep_comments_and_wording() {
        let text = "# mine\nagents = [\"claude\"] # one\n\n[skills]\n# why\npdf = \"https://github.com/a/s\"\nold = \"x/y\"\n";
        let mut document: DocumentMut = text.parse().unwrap();
        let before = lock(&[("old", "github:x/y", None)]);
        let after = lock(&[
            ("pdf", "github:a/s", None),
            ("new", "github:o/r", Some("^1")),
            ("local", "path:skills/local", None),
            ("url", "git:https://h.x/r.git", Some("v1")),
        ]);
        assert!(write_changes(&mut document, &before, &after));
        let expected = text.replace("old = \"x/y\"\n", "")
            + "local = \"./skills/local\"\nnew = \"o/r@^1\"\nurl = \"https://h.x/r.git#v1\"\n";
        assert_eq!(document.to_string(), expected);
        assert!(!write_changes(&mut document, &after, &after));
        let read = parse(&document).unwrap();
        assert_eq!(
            read.skills["new"].requested,
            Requested::parse("^1").unwrap()
        );
        assert_eq!(read.agents.unwrap()[0].id, "claude-code");
    }

    #[test]
    fn mistakes_are_reported() {
        for bad in [
            "agent = []",
            "agents = [\"nope\"]",
            "skills = 1",
            "[skills]\n\"../x\" = \"o/r\"",
            "[skills]\nx = 1",
            "[skills]\nx = \"ext::sh\"",
            "servers = 1",
            "[servers]\n\"a b\" = \"https://a.example\"",
            "[servers]\na = \"npx a\"",
            "plugins = []",
        ] {
            assert!(parse(&bad.parse().unwrap()).is_err(), "{bad}");
        }
    }
}
