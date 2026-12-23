// Copyright (C) 2026 Waseem Anjum <https://fabwaseem.com>
// SPDX-License-Identifier: AGPL-3.0-only

//! Loading a setup: first a plan, then all of it. What is here already is
//! never replaced.

use super::{FILE, INSTRUCTIONS, LOCK, OwnSkill, SKILLS, SavedServer, Setup};
use crate::context::{Engine, ScopeContext};
use crate::error::{EngineError, IoContext};
use crate::fsx::{exists, remove_tree};
use crate::lockfile::{LockEntry, Lockfile};
use crate::ops::usable;
use crate::plan::{Plan, Planner};
use crate::plugins::{PluginChange, PluginPlan};
use crate::policy::{Subject, Violation};
use crate::servers::{ServerAction, ServerPlan};
use crate::sets::Member;
use crate::wanted_plugins::Listed;
use prowess_agents::{Agent, Scope, find, guide, place};
use prowess_core::{FileSet, Limits};
use prowess_source::{Origin, SourceSpec};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

/// What loading a setup would add. Nothing has been changed yet.
#[derive(Debug)]
pub struct SetupPlan {
    pub skills: Plan,
    pub servers: Vec<ServerPlan>,
    pub plugins: Vec<PluginPlan>,
    /// Files with instructions that are not here yet.
    pub instructions: Vec<String>,
    pub sets: Vec<String>,
    /// What was turned off on the other computer, and will be here.
    pub off: Vec<String>,
    /// How much of it is here already.
    pub here: usize,
    /// Agents of the other computer that this one does not have.
    pub absent: Vec<&'static str>,
    /// What is left out, and why.
    pub left: Vec<String>,
    /// Skills that only the setup has, and the folders they get.
    own: Vec<(PathBuf, FileSet)>,
    servers_off: Vec<(String, Vec<&'static Agent>)>,
    plugins_off: Vec<Listed>,
    texts: Vec<(String, String)>,
    new_sets: Vec<(String, BTreeSet<Member>)>,
}

impl SetupPlan {
    pub fn is_empty(&self) -> bool {
        self.skills.is_empty()
            && self.servers.is_empty()
            && self.plugins.is_empty()
            && self.texts.is_empty()
            && self.new_sets.is_empty()
    }

    /// Names of what has a critical finding.
    pub fn critical(&self) -> Vec<String> {
        let mut names = self.skills.critical();
        let servers = self.servers.iter().filter(|plan| plan.is_critical());
        names.extend(servers.map(|plan| plan.name.clone()));
        let plugins = self.plugins.iter().filter(|plan| plan.is_critical());
        names.extend(plugins.map(|plan| plan.name.clone()));
        names
    }

    /// Environment variables that the servers need and that are not set here.
    pub fn unset(&self) -> BTreeSet<&str> {
        let all = self.servers.iter().flat_map(|plan| &plan.unset);
        all.map(String::as_str).collect()
    }
}

/// Skills, as far as they are worked out.
struct Skills<'a> {
    planner: Planner<'a>,
    off: Vec<String>,
    left: Vec<String>,
    here: usize,
    own: Vec<(PathBuf, FileSet)>,
}

fn unreadable(reason: String) -> EngineError {
    EngineError::BadSetup(reason)
}

fn text_of(files: &FileSet, name: &str) -> Result<Option<String>, EngineError> {
    let Some(file) = files.get(name) else {
        return Ok(None);
    };
    let text = String::from_utf8(file.bytes.clone());
    let text = text.map_err(|_| unreadable(format!("{name} is not text")))?;
    Ok(Some(text))
}

/// What somebody shares is for the agents of whoever loads it, and turned on.
fn for_these(setup: &mut Setup, lock: &mut Lockfile, agents: &[&'static Agent]) {
    let ids: Vec<&'static str> = agents.iter().map(|agent| agent.id).collect();
    for entry in lock.skills.values_mut() {
        entry.agents = ids.iter().map(ToString::to_string).collect();
        entry.disabled.clear();
    }
    for skill in &mut setup.skills {
        skill.agents.clone_from(&ids);
        skill.off = false;
    }
    for server in &mut setup.servers {
        server.agents.clone_from(&ids);
        server.off.clear();
    }
    setup.plugins_off.clear();
}

impl Engine {
    /// Reads a setup from a folder, a file or a repository, and works out what
    /// of it can come here.
    pub fn plan_setup(&self, spec: &SourceSpec, cwd: &Path) -> Result<SetupPlan, EngineError> {
        let files = self.fetch(spec, cwd)?.snapshot.load_folder("")?;
        let text = text_of(&files, FILE)?;
        let text = text.ok_or_else(|| unreadable(format!("there is no {FILE} in it")))?;
        let mut setup = Setup::parse(&text).map_err(unreadable)?;
        let lock = text_of(&files, LOCK)?.unwrap_or_else(|| Lockfile::default().render());
        let mut lock = Lockfile::parse(&lock, Scope::User).map_err(unreadable)?;

        let context = self.user();
        let agents = if setup.shared {
            let agents = self.default_agents()?;
            for_these(&mut setup, &mut lock, &agents);
            agents
        } else {
            self.detected_agents()
        };
        let is_here = |id: &str| agents.iter().any(|agent| agent.id == id);
        let absent = setup.agents.iter().copied().filter(|id| !is_here(id));

        let mut skills = Skills {
            planner: Planner::new(&context, "load a setup".into(), false)?,
            off: Vec::new(),
            left: Vec::new(),
            here: 0,
            own: Vec::new(),
        };
        self.add_fetched(&context, &mut skills, lock, &agents);
        for own in &setup.skills {
            self.add_own(&context, &mut skills, own, &files, &agents)?;
        }
        let Skills {
            planner,
            off,
            left,
            here,
            own,
        } = skills;
        let mut plan = SetupPlan {
            skills: planner.finish(),
            servers: Vec::new(),
            plugins: Vec::new(),
            instructions: Vec::new(),
            sets: Vec::new(),
            off,
            here,
            absent: absent.collect(),
            left,
            own,
            servers_off: Vec::new(),
            plugins_off: Vec::new(),
            texts: Vec::new(),
            new_sets: Vec::new(),
        };
        let skipped = plan.skills.skipped.iter().map(ToString::to_string);
        plan.left.extend(skipped);
        // Trying again one by one can tell the same twice.
        let mut told = BTreeSet::new();
        plan.left.retain(|line| told.insert(line.clone()));
        // One that is not allowed does not keep the others out.
        let refused = plan.skills.refused();
        plan.leave(&refused);
        for violation in refused {
            if let Subject::Skill(name) = &violation.subject {
                plan.skills.leave_out(name);
            }
        }
        let comes = |name: &str| plan.skills.items.iter().any(|item| item.name == name);
        plan.off.retain(|name| comes(name));
        plan.own.retain(|(folder, _)| {
            let name = folder.file_name().unwrap_or_default();
            comes(&name.to_string_lossy())
        });

        for server in &setup.servers {
            self.add_server(&context, &mut plan, server, &agents)?;
        }
        self.add_plugins(&context, &mut plan, &setup);
        self.add_instructions(&context, &mut plan, &setup, &files, &agents)?;
        let known = self.sets(&context)?;
        for (name, members) in setup.sets {
            if known.iter().any(|set| set.name.eq_ignore_ascii_case(&name)) {
                plan.here += 1;
            } else {
                plan.sets.push(name.clone());
                plan.new_sets.push((name, members));
            }
        }
        Ok(plan)
    }

    /// Skills that come from where they came from before.
    fn add_fetched(
        &self,
        context: &ScopeContext,
        skills: &mut Skills<'_>,
        lock: Lockfile,
        agents: &[&'static Agent],
    ) {
        let mut entries = Vec::new();
        for mut entry in lock.skills.into_values() {
            let origin = Origin::from_id(&entry.source, &context.base);
            if origin.is_ok_and(|origin| origin.is_local()) {
                let name = &entry.name;
                skills.left.push(format!(
                    "skill {name}: its source is a folder of the other computer"
                ));
            } else if skills.fits(&mut entry, agents) {
                entries.push(entry);
            }
        }
        // All at once is much faster. Alone they do not keep each other out.
        if self
            .restore_into(context, &mut skills.planner, entries.clone())
            .is_ok()
        {
            skills.off.extend(turned_off(&entries));
            return;
        }
        for entry in entries {
            let name = entry.name.clone();
            let off = turned_off(std::slice::from_ref(&entry));
            match self.restore_into(context, &mut skills.planner, vec![entry]) {
                Ok(()) => skills.off.extend(off),
                Err(error) => {
                    skills.planner.forget(&name);
                    skills.left.push(format!("skill {name}: {error}"));
                }
            }
        }
    }

    /// A skill that is in the setup itself. It gets a folder of Prowess, and
    /// is installed from there like from any other.
    fn add_own(
        &self,
        context: &ScopeContext,
        skills: &mut Skills<'_>,
        own: &OwnSkill,
        files: &FileSet,
        agents: &[&'static Agent],
    ) -> Result<(), EngineError> {
        let name = &own.name;
        let prefix = format!("{SKILLS}/{name}/");
        let mut found = FileSet::new();
        for (path, file) in files.iter() {
            if let Some(rel) = path.strip_prefix(&prefix) {
                let bytes = file.bytes.clone();
                let added = found.insert(rel, bytes, file.executable, &Limits::default());
                added.map_err(|source| EngineError::Files {
                    name: name.clone(),
                    source,
                })?;
            }
        }
        let skill = match usable(name, &found) {
            Ok(skill) if skill.name == *name => skill,
            Ok(_) => {
                skills
                    .left
                    .push(format!("skill {name}: it calls itself something else"));
                return Ok(());
            }
            Err(error) => {
                skills.left.push(format!("skill {name}: {error}"));
                return Ok(());
            }
        };
        let folder = self.home.join(SKILLS).join(name);
        let mut entry = LockEntry {
            name: name.clone(),
            source: Origin::Local(folder.clone()).id(),
            version: skill.version(),
            checksum: found.checksum(),
            agents: own.agents.iter().map(ToString::to_string).collect(),
            ..LockEntry::default()
        };
        if own.off {
            entry.disabled.push(String::new());
        }
        if !skills.fits(&mut entry, agents) {
            return Ok(());
        }
        if exists(&folder) {
            let same = FileSet::from_dir(&folder, &Limits::default());
            if !same.is_ok_and(|same| same.checksum() == entry.checksum) {
                let folder = folder.display();
                skills.left.push(format!(
                    "skill {name}: {folder} has another one of that name"
                ));
                return Ok(());
            }
        } else {
            skills.own.push((folder, found.clone()));
        }
        skills.off.extend(turned_off(std::slice::from_ref(&entry)));
        debug_assert_eq!(context.scope, Scope::User);
        skills.planner.put(entry, &found)
    }

    fn add_server(
        &self,
        context: &ScopeContext,
        plan: &mut SetupPlan,
        server: &SavedServer,
        agents: &[&'static Agent],
    ) -> Result<(), EngineError> {
        let mut takers = agents.to_vec();
        takers.retain(|agent| server.agents.contains(&agent.id));
        let name = &server.name;
        if takers.is_empty() {
            plan.left
                .push(format!("server {name}: none of its agents is here"));
            return Ok(());
        }
        // One that is here but off is not turned on.
        let has = self.servers(context).servers;
        takers.retain(|agent| {
            let mut same = has.iter().filter(|copy| copy.agent == agent.id);
            !same.any(|copy| {
                // The key may have been filled in since.
                let link = copy.entry.link.as_ref().ok();
                let clean = link.and_then(|link| Some(link.carried(name).ok()?.0));
                let fits = link == Some(&server.link) || clean.as_ref() == Some(&server.link);
                copy.entry.name == *name && fits
            })
        });
        if takers.is_empty() {
            plan.here += 1;
            return Ok(());
        }
        let action = ServerAction::Put {
            link: server.link.clone(),
            replace: false,
        };
        let added = match self.plan_server(context, name, action, &takers) {
            Ok(added) => added,
            Err(error) => {
                plan.left.push(format!("server {name}: {error}"));
                return Ok(());
            }
        };
        let refused = added.refused();
        if !refused.is_empty() {
            plan.leave(&refused);
            return Ok(());
        }
        for skipped in &added.skipped {
            let who = find(skipped.agent).map_or(skipped.agent, |agent| agent.name);
            plan.left
                .push(format!("server {name} in {who}: {}", skipped.reason));
        }
        if added.is_empty() {
            return Ok(());
        }
        takers.retain(|agent| {
            let gets = |step: &crate::ServerStep| step.agents.contains(&agent.id);
            server.off.contains(&agent.id) && added.steps.iter().any(gets)
        });
        if !takers.is_empty() {
            plan.off.push(name.clone());
            plan.servers_off.push((name.clone(), takers));
        }
        plan.servers.push(added);
        Ok(())
    }

    fn add_plugins(&self, context: &ScopeContext, plan: &mut SetupPlan, setup: &Setup) {
        let missing = self.missing_plugins(context, &setup.plugins);
        let here = self.detected_agents();
        for one in &setup.plugins {
            let agent = here.iter().any(|agent| agent.id == one.agent);
            if !agent {
                plan.left
                    .push(format!("plugin {}: its agent is not here", one.id));
            } else if !missing.contains(one) {
                plan.here += 1;
            }
        }
        let wanted = self.plan_listed_plugins(context, &missing, false);
        let left = wanted.left_out.iter().map(|why| format!("plugin {why}"));
        plan.left.extend(left);
        for plugin in wanted.plans {
            let refused = plugin.refused();
            if !refused.is_empty() {
                plan.leave(&refused);
                continue;
            }
            let off = setup.plugins_off.iter();
            let mut off = off.filter(|one| one.agent == plugin.agent && one.id == plugin.id);
            if let Some(one) = off.next() {
                plan.off.push(plugin.name.clone());
                plan.plugins_off.push(one.clone());
            }
            plan.plugins.push(plugin);
        }
    }

    fn add_instructions(
        &self,
        context: &ScopeContext,
        plan: &mut SetupPlan,
        setup: &Setup,
        files: &FileSet,
        agents: &[&'static Agent],
    ) -> Result<(), EngineError> {
        for (name, kept) in &setup.instructions {
            let mut guides = agents.iter().filter_map(|agent| guide(agent.id));
            if !guides.any(|guide| guide.names(Scope::User).any(|known| known == name)) {
                plan.left.push(format!("{name}: no agent here reads it"));
                continue;
            }
            // Only from its own folder, whatever the file says.
            let inside = kept.starts_with(&format!("{INSTRUCTIONS}/"));
            let text = if inside { text_of(files, kept)? } else { None };
            let Some(text) = text else {
                plan.left.push(format!("{name}: its text is missing"));
                continue;
            };
            let now = self.instruction_text(context, name)?;
            match now.checksum {
                None => {
                    plan.instructions.push(name.clone());
                    plan.texts.push((name.clone(), text));
                }
                Some(_) if now.text.replace("\r\n", "\n") == text.replace("\r\n", "\n") => {
                    plan.here += 1
                }
                Some(_) => plan
                    .left
                    .push(format!("{name}: it says something else here")),
            }
        }
        Ok(())
    }

    /// Does all it can. Returns what did not work, and why.
    pub fn apply_setup(
        &self,
        plan: SetupPlan,
        allow_critical: bool,
    ) -> Result<Vec<String>, EngineError> {
        let critical = plan.critical();
        if !allow_critical && !critical.is_empty() {
            return Err(EngineError::Blocked(critical));
        }
        let context = self.user();
        let mut failed = Vec::new();
        let mut note = |name: &str, error: EngineError| failed.push(format!("{name}: {error}"));
        for (folder, files) in &plan.own {
            let above = self.home.join(SKILLS);
            fs::create_dir_all(&above).at("create", &above)?;
            if let Err(source) = files.write_to(folder) {
                // It was not there before, so half of it is not left behind.
                drop(remove_tree(folder));
                return Err(EngineError::Files {
                    name: folder.display().to_string(),
                    source,
                });
            }
        }
        if !plan.skills.is_empty() {
            plan.skills.apply(&context, allow_critical)?;
        }
        for server in &plan.servers {
            if let Err(error) = self.apply_server(&context, server, allow_critical) {
                note(&server.name, error);
            }
        }
        for (name, agents) in &plan.servers_off {
            let off = self.plan_server(&context, name, ServerAction::Disable, agents);
            if let Err(error) = off.and_then(|off| self.apply_server(&context, &off, true)) {
                note(name, error);
            }
        }
        for plugin in &plan.plugins {
            if let Err(error) = self.apply_plugin(&context, plugin, allow_critical) {
                note(&plugin.name, error);
            }
        }
        for one in &plan.plugins_off {
            let off = self.plan_plugin_change(&context, one.agent, &one.id, PluginChange::Disable);
            if let Err(error) = off.and_then(|off| self.apply_plugin(&context, &off, true)) {
                note(&one.id, error);
            }
        }
        for (name, text) in &plan.texts {
            if let Err(error) = self.save_instructions(&context, name, text, None, &[]) {
                note(name, error);
            }
        }
        for (name, members) in plan.new_sets {
            if let Err(error) = self.save_set(&context, None, &name, members) {
                note(&name, error);
            }
        }
        Ok(failed)
    }
}

impl SetupPlan {
    fn leave(&mut self, refused: &[Violation]) {
        self.left.extend(refused.iter().map(ToString::to_string));
    }
}

impl Skills<'_> {
    /// Gives the entry to the agents that are here. `false` if it is not to be
    /// installed.
    fn fits(&mut self, entry: &mut LockEntry, here: &[&'static Agent]) -> bool {
        let name = &entry.name;
        if let Some(old) = self.planner.current(name) {
            if old.checksum == entry.checksum {
                self.here += 1;
            } else {
                self.left
                    .push(format!("skill {name}: there is another version of it here"));
            }
            return false;
        }
        let ids = entry.agents.iter().filter_map(|id| find(id));
        let agents: BTreeMap<_, _> = ids.map(|agent| (agent.id, agent)).collect();
        let wanted =
            |agent: &&&'static Agent| agents.contains_key(agent.id) && agent.takes_skills();
        let agents: Vec<&Agent> = here.iter().filter(wanted).copied().collect();
        let targets = place(&agents, Scope::User, &[]);
        if targets.is_empty() {
            self.left
                .push(format!("skill {name}: none of its agents is here"));
            return false;
        }
        entry.agents = agents.iter().map(|agent| agent.id.into()).collect();
        if entry.disabled.is_empty() {
            entry.targets = targets;
        } else {
            entry.disabled = targets;
        }
        true
    }
}

fn turned_off(entries: &[LockEntry]) -> Vec<String> {
    let off = entries.iter().filter(|entry| !entry.disabled.is_empty());
    off.map(|entry| entry.name.clone()).collect()
}
